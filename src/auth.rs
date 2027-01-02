use std::{
    collections::HashMap,
    net::IpAddr,
    sync::Mutex,
    time::{Duration, Instant},
};

use actix_web::{
    cookie::{time::Duration as CookieDuration, Cookie, SameSite},
    web::{self, Data},
    HttpRequest, HttpResponse,
};
use argon2::{
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Algorithm, Argon2, Params, Version,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;
use tokio::sync::Semaphore;
use uuid::Uuid;

use crate::{db::DbPool, error::ApiError, library::Library};

pub mod users;

const SESSION_COOKIE: &str = "loklang_session";
const SESSION_SECONDS: i64 = 7 * 24 * 60 * 60;
const RATE_WINDOW: Duration = Duration::from_secs(60);
const SETUP_LIFETIME: Duration = Duration::from_secs(30 * 60);
static PASSWORD_WORK: Semaphore = Semaphore::const_new(4);

#[derive(Clone, Copy, Debug, Deserialize, Serialize, sqlx::Type, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
#[sqlx(rename_all = "lowercase")]
pub enum Role {
    Admin,
    Member,
}

#[derive(Clone, Serialize, sqlx::FromRow)]
pub struct User {
    #[serde(skip)]
    pub id: i64,
    pub username: String,
    pub role: Role,
}

type AttemptKey = (Option<IpAddr>, bool);

fn client_ip(req: &HttpRequest) -> Option<IpAddr> {
    let peer = req.peer_addr()?.ip();
    let proxy = req
        .app_data::<Data<crate::startup::StartupConfig>>()
        .and_then(|config| config.trusted_proxy);
    if proxy == Some(peer) {
        let mut headers = req.headers().get_all("x-real-ip");
        if let (Some(value), None) = (headers.next(), headers.next()) {
            if let Some(ip) = value.to_str().ok().and_then(|s| s.parse().ok()) {
                return Some(ip);
            }
        }
    }
    Some(peer)
}

pub struct Auth {
    pub origin: String,
    secure: bool,
    setup: Option<(String, Instant)>,
    dummy_hash: String,
    attempts: Mutex<HashMap<AttemptKey, (Instant, u32)>>,
}

impl Auth {
    pub async fn new(pool: &DbPool, origin: String) -> Result<Self, ApiError> {
        let setup = if has_users(pool).await? {
            None
        } else {
            Some((Uuid::new_v4().simple().to_string(), Instant::now()))
        };
        Ok(Self {
            secure: origin.starts_with("https://"),
            origin,
            setup,
            dummy_hash: hash_password(Uuid::new_v4().to_string()).await?,
            attempts: Mutex::new(HashMap::new()),
        })
    }

    pub fn print_setup_code(&self) {
        if let Some((code, _)) = &self.setup {
            println!("First-admin setup code (valid for 30 minutes): {code}");
        }
    }

    fn rate_limit(
        &self,
        req: &HttpRequest,
        setup: bool,
    ) -> Result<(AttemptKey, Instant), ApiError> {
        let now = Instant::now();
        let mut attempts = self.attempts.lock().unwrap();
        attempts.retain(|_, (start, _)| now.duration_since(*start) < RATE_WINDOW);
        let key = (client_ip(req), setup);
        if attempts.len() >= 4096 && !attempts.contains_key(&key) {
            return Err(ApiError::rate_limited());
        }
        let (start, count) = attempts.entry(key).or_insert((now, 0));
        if *count >= 12 {
            return Err(ApiError::rate_limited());
        }
        *count += 1;
        Ok((key, *start))
    }

    fn refund_success(&self, (key, window): (AttemptKey, Instant)) {
        let mut attempts = self.attempts.lock().unwrap();
        if let Some((start, count)) = attempts.get_mut(&key) {
            if *start == window {
                *count -= 1;
                if *count == 0 {
                    attempts.remove(&key);
                }
            }
        }
    }

    pub fn verify_origin(&self, req: &HttpRequest) -> Result<(), ApiError> {
        let mut values = req.headers().get_all("origin");
        let origin = values.next().and_then(|value| value.to_str().ok());
        if values.next().is_none() && origin == Some(self.origin.as_str()) {
            Ok(())
        } else {
            Err(ApiError::forbidden("Request origin is not allowed."))
        }
    }

    fn cookie(&self, token: String, max_age: i64) -> Cookie<'static> {
        Cookie::build(SESSION_COOKIE, token)
            .path("/")
            .http_only(true)
            .same_site(SameSite::Lax)
            .secure(self.secure)
            .max_age(CookieDuration::seconds(max_age))
            .finish()
    }
}

pub async fn has_users(pool: &DbPool) -> Result<bool, ApiError> {
    Ok(sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM users)")
        .fetch_one(pool)
        .await?)
}

fn session_token(req: &HttpRequest) -> Option<String> {
    let cookie = req.cookie(SESSION_COOKIE)?;
    let token = cookie.value();
    (token.len() == 64 && token.bytes().all(|byte| byte.is_ascii_hexdigit()))
        .then(|| token.to_owned())
}

fn token_hash(token: &str) -> String {
    format!("{:x}", Sha256::digest(token.as_bytes()))
}

pub async fn current_user<'e>(
    req: &HttpRequest,
    db: impl sqlx::Executor<'e, Database = sqlx::Sqlite>,
) -> Result<Option<User>, ApiError> {
    let Some(token) = session_token(req) else {
        return Ok(None);
    };
    Ok(sqlx::query_as(
        "SELECT users.id, users.username, users.role FROM sessions JOIN users ON users.id = sessions.user_id
         WHERE sessions.token_hash = ? AND sessions.expires_at > unixepoch() AND users.enabled",
    )
    .bind(token_hash(&token))
    .fetch_optional(db)
    .await?)
}

fn password_algorithm() -> Argon2<'static> {
    Argon2::new(
        Algorithm::Argon2id,
        Version::V0x13,
        Params::new(19 * 1024, 2, 1, None).expect("valid Argon2 parameters"),
    )
}

async fn hash_password(password: String) -> Result<String, ApiError> {
    let permit = PASSWORD_WORK
        .try_acquire()
        .map_err(|_| ApiError::rate_limited())?;
    tokio::task::spawn_blocking(move || {
        let _permit = permit;
        let salt = SaltString::encode_b64(Uuid::new_v4().as_bytes()).map_err(ApiError::internal)?;
        password_algorithm()
            .hash_password(password.as_bytes(), &salt)
            .map(|hash| hash.to_string())
            .map_err(ApiError::internal)
    })
    .await
    .map_err(ApiError::internal)?
}

async fn verify_password(password: String, hash: String) -> Result<bool, ApiError> {
    let permit = PASSWORD_WORK
        .try_acquire()
        .map_err(|_| ApiError::rate_limited())?;
    tokio::task::spawn_blocking(move || {
        let _permit = permit;
        let hash = PasswordHash::new(&hash).map_err(ApiError::internal)?;
        Ok(password_algorithm()
            .verify_password(password.as_bytes(), &hash)
            .is_ok())
    })
    .await
    .map_err(ApiError::internal)?
}

async fn create_session(
    tx: &mut sqlx::SqliteConnection,
    req: &HttpRequest,
    user_id: i64,
) -> Result<String, ApiError> {
    sqlx::query("DELETE FROM sessions WHERE expires_at <= unixepoch()")
        .execute(&mut *tx)
        .await?;
    if let Some(old_token) = session_token(req) {
        sqlx::query("DELETE FROM sessions WHERE token_hash = ?")
            .bind(token_hash(&old_token))
            .execute(&mut *tx)
            .await?;
    }
    let token = format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple());
    sqlx::query("INSERT INTO sessions VALUES (?, ?, unixepoch() + ?)")
        .bind(token_hash(&token))
        .bind(user_id)
        .bind(SESSION_SECONDS)
        .execute(tx)
        .await?;
    Ok(token)
}

#[derive(Deserialize)]
pub struct Credentials {
    username: String,
    password: String,
}

#[derive(Deserialize)]
pub struct SetupRequest {
    code: String,
    #[serde(flatten)]
    credentials: Credentials,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Session {
    user: User,
    needs_library_setup: bool,
}

pub async fn session(req: HttpRequest, library: Data<Library>) -> Result<HttpResponse, ApiError> {
    let user = crate::routes::user(&req)?;
    Ok(HttpResponse::Ok().json(Session {
        needs_library_setup: user.role == Role::Admin && !library.configured(),
        user,
    }))
}

pub async fn login(
    req: HttpRequest,
    input: web::Json<Credentials>,
    pool: Data<DbPool>,
    auth: Data<Auth>,
    library: Data<Library>,
) -> Result<HttpResponse, ApiError> {
    let attempt = auth.rate_limit(&req, false)?;
    let Credentials { username, password } = input.into_inner();
    if username.len() > 32 || password.len() > 512 {
        return Err(ApiError::invalid_login());
    }
    let account = sqlx::query_as::<_, (i64, i64, String)>(
        "SELECT id, session_version, password_hash FROM users WHERE username = ? AND enabled",
    )
    .bind(username.trim())
    .fetch_optional(pool.get_ref())
    .await?;
    let hash = account
        .as_ref()
        .map(|entry| &entry.2)
        .unwrap_or(&auth.dummy_hash);
    let valid = verify_password(password, hash.to_owned()).await?;
    let Some((id, version, _)) = account.filter(|_| valid) else {
        return Err(ApiError::invalid_login());
    };
    // Revocation during password verification must also cancel this pending login.
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    let user = sqlx::query_as::<_, User>(
        "SELECT id, username, role FROM users
         WHERE id = ? AND username = ? AND enabled AND session_version = ?",
    )
    .bind(id)
    .bind(username.trim())
    .bind(version)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(ApiError::invalid_login)?;
    let token = create_session(&mut tx, &req, id).await?;
    tx.commit().await?;
    auth.refund_success(attempt);
    Ok(HttpResponse::Ok()
        .cookie(auth.cookie(token, SESSION_SECONDS))
        .json(Session {
            needs_library_setup: user.role == Role::Admin && !library.configured(),
            user,
        }))
}

fn validate_username(username: &str) -> Result<String, ApiError> {
    let username = username.trim().to_owned();
    if !(3..=32).contains(&username.len())
        || !username
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"_.-".contains(&byte))
    {
        return Err(ApiError::bad_request(
            "Use 3–32 letters, numbers, dots, underscores, or hyphens for the username.",
        ));
    }
    Ok(username)
}

async fn new_password(password: String) -> Result<String, ApiError> {
    if !(15..=128).contains(&password.chars().count()) {
        return Err(ApiError::bad_request(
            "Use a password with 15–128 characters.",
        ));
    }
    hash_password(password).await
}

pub async fn setup(
    req: HttpRequest,
    input: web::Json<SetupRequest>,
    pool: Data<DbPool>,
    auth: Data<Auth>,
) -> Result<HttpResponse, ApiError> {
    auth.rate_limit(&req, true)?;
    let input = input.into_inner();
    let Some((code, issued)) = &auth.setup else {
        return Err(ApiError::conflict("The first admin already exists."));
    };
    if issued.elapsed() >= SETUP_LIFETIME {
        return Err(ApiError::bad_request(
            "The setup code expired. Restart Loklang for a new code.",
        ));
    }
    if !bool::from(code.as_bytes().ct_eq(input.code.trim().as_bytes())) {
        return Err(ApiError::bad_request("The setup code is incorrect."));
    }
    let Credentials { username, password } = input.credentials;
    let username = validate_username(&username)?;
    let hash = new_password(password).await?;
    let mut tx = pool.begin().await?;
    let id = sqlx::query_scalar(
        "INSERT INTO users (username, password_hash, role)
         SELECT ?, ?, 'admin' WHERE NOT EXISTS (SELECT 1 FROM users) RETURNING id",
    )
    .bind(&username)
    .bind(hash)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| ApiError::conflict("The first admin already exists."))?;
    let token = create_session(&mut tx, &req, id).await?;
    tx.commit().await?;
    Ok(HttpResponse::Created()
        .cookie(auth.cookie(token, SESSION_SECONDS))
        .json(Session {
            user: User {
                id,
                username,
                role: Role::Admin,
            },
            needs_library_setup: true,
        }))
}

pub async fn logout(
    req: HttpRequest,
    pool: Data<DbPool>,
    auth: Data<Auth>,
) -> Result<HttpResponse, ApiError> {
    if let Some(token) = session_token(&req) {
        sqlx::query("DELETE FROM sessions WHERE token_hash = ?")
            .bind(token_hash(&token))
            .execute(pool.get_ref())
            .await?;
    }
    Ok(HttpResponse::NoContent()
        .cookie(auth.cookie(String::new(), 0))
        .finish())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::startup::StartupConfig;
    use actix_web::test::TestRequest;

    #[actix_web::test]
    async fn login_limits_isolate_proxy_clients_and_refund_successes() {
        let pool = DbPool::connect("sqlite::memory:").await.unwrap();
        crate::db::run_migrations(&pool).await.unwrap();
        let auth = Auth::new(&pool, "https://example.org".into())
            .await
            .unwrap();
        let request = |peer: &str, client: &'static str| {
            TestRequest::default()
                .app_data(Data::new(StartupConfig {
                    trusted_proxy: Some("127.0.0.1".parse().unwrap()),
                    address: "127.0.0.1:8080".parse().unwrap(),
                    origin: auth.origin.clone(),
                    browse_roots: vec![],
                }))
                .peer_addr(peer.parse().unwrap())
                .insert_header(("X-Real-IP", client))
                .to_http_request()
        };
        let a = request("127.0.0.1:1234", "192.0.2.1");
        let b = request("127.0.0.1:1234", "192.0.2.2");
        for _ in 0..12 {
            auth.rate_limit(&a, false).unwrap();
            auth.refund_success(auth.rate_limit(&b, false).unwrap());
        }
        assert!(auth.rate_limit(&a, false).is_err());
        assert!(auth.rate_limit(&b, false).is_ok());
        let direct = request("192.0.2.1:1234", "192.0.2.2");
        assert!(auth.rate_limit(&direct, false).is_err());
    }
}
