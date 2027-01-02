pub mod api;
pub mod views;

use std::{
    future::{ready, Ready},
    sync::atomic::{AtomicBool, Ordering},
};

use actix_web::{
    body::{EitherBody, MessageBody},
    dev::{ServiceRequest, ServiceResponse},
    http::{header, Method, StatusCode},
    middleware::Next,
    web::{self, scope, Data, ServiceConfig},
    FromRequest, HttpMessage, HttpRequest, HttpResponse, ResponseError,
};

use crate::{
    auth::{self, Auth, Role, User},
    db::DbPool,
    error::ApiError,
    library::{self, Library},
};

pub fn register(config: &mut ServiceConfig) {
    config.service(
        scope("/api/v1")
            .service(
                scope("/auth")
                    .route("/login", web::post().to(auth::login))
                    .route("/session", web::get().to(auth::session))
                    .route("/logout", web::post().to(auth::logout)),
            )
            .route("/setup/admin", web::post().to(auth::setup))
            .route("/library/status", web::get().to(library::status))
            .configure(auth::users::register)
            .service(
                scope("/admin/library-config")
                    .route("", web::get().to(library::get))
                    .route("", web::put().to(library::initialize))
                    .route("/folders", web::get().to(library::folders))
                    .route("/restart", web::post().to(library::restart))
                    .route("/restart/{id}", web::get().to(library::restart_status)),
            )
            .configure(api::register)
            .default_service(web::to(HttpResponse::NotFound)),
    );
    config.service(scope("").configure(views::register));
}

pub struct AcceptingRequests(pub AtomicBool);

pub fn user(req: &HttpRequest) -> Result<User, ApiError> {
    req.extensions()
        .get::<User>()
        .cloned()
        .ok_or_else(|| ApiError::unauthenticated(false))
}

pub struct Admin(pub i64);

impl FromRequest for Admin {
    type Error = ApiError;
    type Future = Ready<Result<Self, Self::Error>>;

    fn from_request(req: &HttpRequest, _: &mut actix_web::dev::Payload) -> Self::Future {
        ready(user(req).and_then(|user| {
            if user.role == Role::Admin {
                Ok(Self(user.id))
            } else {
                Err(ApiError::forbidden("This action requires an admin."))
            }
        }))
    }
}

fn redirect(path: &'static str) -> HttpResponse {
    HttpResponse::SeeOther()
        .insert_header((header::LOCATION, path))
        .insert_header((header::CACHE_CONTROL, "no-store"))
        .finish()
}

fn shell_asset(path: &str) -> bool {
    path == "/favicon.png" || path.starts_with("/_app/")
}

fn unavailable(code: &'static str, message: &'static str) -> ApiError {
    ApiError::new(StatusCode::SERVICE_UNAVAILABLE, code, message)
}

async fn authorize(req: &ServiceRequest) -> Result<Option<HttpResponse>, ApiError> {
    let ready = req.app_data::<Data<AcceptingRequests>>().unwrap();
    if !ready.0.load(Ordering::Acquire) {
        return Err(unavailable("restarting", "Loklang is restarting."));
    }
    let path = req.path();
    let read = matches!(*req.method(), Method::GET | Method::HEAD);
    let api = path == "/api/v1" || path.starts_with("/api/v1/");
    if read && shell_asset(path) {
        return Ok(None);
    }
    if !read {
        req.app_data::<Data<Auth>>()
            .unwrap()
            .verify_origin(req.request())?;
    }
    let pool = req.app_data::<Data<DbPool>>().unwrap();
    if *req.method() == Method::POST {
        match path {
            "/api/v1/auth/login" => {
                return if auth::has_users(pool).await? {
                    Ok(None)
                } else {
                    Err(ApiError::unauthenticated(true))
                };
            }
            "/api/v1/setup/admin" => {
                return if auth::has_users(pool).await? {
                    Err(ApiError::conflict("The first admin already exists."))
                } else {
                    Ok(None)
                };
            }
            _ => {}
        }
    }

    let Some(user) = auth::current_user(req.request(), pool.get_ref()).await? else {
        let setup = !auth::has_users(pool).await?;
        if api || !read {
            return Err(ApiError::unauthenticated(setup));
        }
        let entry = if setup { "/setup" } else { "/login" };
        return Ok((path != entry).then(|| redirect(entry)));
    };
    let admin = user.role == Role::Admin;
    req.extensions_mut().insert(user);
    let library = req.app_data::<Data<Library>>().unwrap();
    if api {
        if path.starts_with("/api/v1/admin/")
            || path.starts_with("/api/v1/auth/")
            || path == "/api/v1/library/status"
        {
            return Ok(None);
        }
        if !library.configured() {
            return Err(ApiError::conflict(
                "The music folder has not been configured.",
            ));
        }
        if library.requires_reconciliation() {
            return Err(unavailable(
                "library_reconciling",
                "The music folder is being scanned.",
            ));
        }
    } else {
        if path.starts_with("/admin/") && !admin {
            return Err(ApiError::forbidden("This page requires an admin."));
        }
        if admin && !library.configured() && path != "/admin/settings" {
            return Ok(Some(redirect("/admin/settings")));
        }
        if matches!(path, "/login" | "/setup") {
            return Ok(Some(redirect("/")));
        }
    }
    Ok(None)
}

pub async fn guard(
    req: ServiceRequest,
    next: Next<impl MessageBody>,
) -> actix_web::Result<ServiceResponse<EitherBody<impl MessageBody>>> {
    match authorize(&req).await {
        Ok(Some(response)) => Ok(req.into_response(response).map_into_right_body()),
        Err(error) => Ok(req
            .into_response(error.error_response())
            .map_into_right_body()),
        Ok(None) => {
            let cacheable_asset = shell_asset(req.path());
            let mut response = next.call(req).await?;
            if !cacheable_asset {
                response.headers_mut().insert(
                    header::CACHE_CONTROL,
                    header::HeaderValue::from_static("no-store"),
                );
            }
            Ok(response.map_into_left_body())
        }
    }
}
