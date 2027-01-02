use actix_web::{
    http::StatusCode,
    web::{self, Data},
    HttpRequest, HttpResponse,
};
use serde::{Deserialize, Serialize};
use sqlx::{Sqlite, SqliteConnection, Transaction};

use super::{current_user, new_password, validate_username, Role};
use crate::{db::DbPool, error::ApiError, routes::Admin};

#[cfg(test)]
mod tests;

pub fn register(config: &mut web::ServiceConfig) {
    config.service(
        web::scope("/admin/users")
            .route("", web::get().to(list))
            .route("", web::post().to(create))
            .route("/{id}", web::patch().to(edit))
            .route("/{id}", web::delete().to(remove))
            .route("/{id}/sessions", web::delete().to(sign_out)),
    );
}

#[derive(Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
struct ManagedUser {
    id: i64,
    username: String,
    role: Role,
    enabled: bool,
    is_current: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CreateUser {
    username: String,
    password: String,
    role: Role,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Changes {
    username: Option<String>,
    password: Option<String>,
    role: Option<Role>,
    enabled: Option<bool>,
}

fn missing() -> ApiError {
    ApiError::new(StatusCode::NOT_FOUND, "user_not_found", "User not found.")
}

fn write_error(error: sqlx::Error) -> ApiError {
    if error
        .as_database_error()
        .is_some_and(|err| err.is_unique_violation())
    {
        ApiError::conflict("That username is already in use.")
    } else {
        error.into()
    }
}

// The actor must still be an active admin after acquiring the write lock.
// Blocking self-removal, disabling and demotion then guarantees at least one
// active admin survives, even if two admins target each other concurrently.
async fn begin_write(
    pool: &DbPool,
    req: &HttpRequest,
) -> Result<Transaction<'static, Sqlite>, ApiError> {
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    let actor = current_user(req, &mut *tx)
        .await?
        .ok_or_else(|| ApiError::unauthenticated(false))?;
    if actor.role != Role::Admin {
        return Err(ApiError::forbidden("This action requires an admin."));
    }
    Ok(tx)
}

async fn list(Admin(actor): Admin, pool: Data<DbPool>) -> Result<HttpResponse, ApiError> {
    let users = sqlx::query_as::<_, ManagedUser>(
        "SELECT id, username, role, enabled, id = ? AS is_current FROM users ORDER BY username",
    )
    .bind(actor)
    .fetch_all(pool.get_ref())
    .await?;
    Ok(HttpResponse::Ok().json(users))
}

async fn create(
    _: Admin,
    req: HttpRequest,
    pool: Data<DbPool>,
    input: web::Json<CreateUser>,
) -> Result<HttpResponse, ApiError> {
    let input = input.into_inner();
    let username = validate_username(&input.username)?;
    let hash = new_password(input.password).await?;
    let mut tx = begin_write(&pool, &req).await?;
    let user = sqlx::query_as::<_, ManagedUser>(
        "INSERT INTO users (username, password_hash, role) VALUES (?, ?, ?)
         RETURNING id, username, role, enabled, 0 AS is_current",
    )
    .bind(username)
    .bind(hash)
    .bind(input.role)
    .fetch_one(&mut *tx)
    .await
    .map_err(write_error)?;
    tx.commit().await?;
    Ok(HttpResponse::Created().json(user))
}

async fn edit(
    Admin(actor): Admin,
    req: HttpRequest,
    pool: Data<DbPool>,
    id: web::Path<i64>,
    input: web::Json<Changes>,
) -> Result<HttpResponse, ApiError> {
    let id = id.into_inner();
    let Changes {
        username,
        password,
        role,
        enabled,
    } = input.into_inner();
    if actor == id && (role == Some(Role::Member) || enabled == Some(false)) {
        return Err(ApiError::conflict(
            "You cannot disable or demote your own account.",
        ));
    }
    let username = username.as_deref().map(validate_username).transpose()?;
    let hash = match password {
        Some(password) => Some(new_password(password).await?),
        None => None,
    };
    let mut tx = begin_write(&pool, &req).await?;
    let old_role: Role = sqlx::query_scalar("SELECT role FROM users WHERE id = ?")
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(missing)?;
    let user = sqlx::query_as::<_, ManagedUser>(
        "UPDATE users SET username = coalesce(?, username), password_hash = coalesce(?, password_hash),
         role = coalesce(?, role), enabled = coalesce(?, enabled)
         WHERE id = ? RETURNING id, username, role, enabled, id = ? AS is_current",
    ).bind(username).bind(&hash).bind(role).bind(enabled).bind(id).bind(actor)
    .fetch_one(&mut *tx).await.map_err(write_error)?;
    if hash.is_some() || user.role != old_role || !user.enabled {
        revoke(&mut tx, id).await?;
    }
    tx.commit().await?;
    Ok(HttpResponse::Ok().json(user))
}

async fn revoke(tx: &mut SqliteConnection, id: i64) -> Result<(), ApiError> {
    let result = sqlx::query("UPDATE users SET session_version = session_version + 1 WHERE id = ?")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    if result.rows_affected() == 0 {
        return Err(missing());
    }
    sqlx::query("DELETE FROM sessions WHERE user_id = ?")
        .bind(id)
        .execute(tx)
        .await?;
    Ok(())
}

async fn sign_out(
    _: Admin,
    req: HttpRequest,
    pool: Data<DbPool>,
    id: web::Path<i64>,
) -> Result<HttpResponse, ApiError> {
    let mut tx = begin_write(&pool, &req).await?;
    revoke(&mut tx, id.into_inner()).await?;
    tx.commit().await?;
    Ok(HttpResponse::NoContent().finish())
}

async fn remove(
    Admin(actor): Admin,
    req: HttpRequest,
    pool: Data<DbPool>,
    id: web::Path<i64>,
) -> Result<HttpResponse, ApiError> {
    let id = id.into_inner();
    if actor == id {
        return Err(ApiError::conflict("You cannot remove your own account."));
    }
    let mut tx = begin_write(&pool, &req).await?;
    let result = sqlx::query("DELETE FROM users WHERE id = ?")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    if result.rows_affected() == 0 {
        return Err(missing());
    }
    tx.commit().await?;
    Ok(HttpResponse::NoContent().finish())
}
