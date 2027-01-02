use super::*;
use crate::{
    auth::{self, Auth, SESSION_COOKIE},
    db,
    library::Library,
    routes,
};
use actix_web::{
    cookie::Cookie,
    http::Method,
    middleware,
    test::{self, TestRequest},
    App,
};
use serde_json::{json, Value};
use std::sync::atomic::AtomicBool;

const ORIGIN: &str = "https://example.org";
const USERS: &str = "/api/v1/admin/users";

async fn database() -> Data<DbPool> {
    let pool = sqlx::sqlite::SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .unwrap();
    db::run_migrations(&pool).await.unwrap();
    sqlx::query(
        "INSERT INTO users(username, role, password_hash)
        VALUES ('admin','admin','fixture'), ('other','admin','fixture')",
    )
    .execute(&pool)
    .await
    .unwrap();
    Data::new(pool)
}

async fn session(pool: &DbPool, id: i64) -> Cookie<'static> {
    let mut tx = pool.begin().await.unwrap();
    let token = auth::create_session(&mut tx, &TestRequest::default().to_http_request(), id)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    Cookie::new(SESSION_COOKIE, token)
}

#[actix_web::test]
async fn upgrade_preserves_accounts_and_sessions() {
    let pool = sqlx::sqlite::SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .unwrap();
    sqlx::raw_sql(include_str!("../../../migrations/20270102170000_auth.sql"))
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO users VALUES (9, 'existing', 'fixture', 'admin')")
        .execute(&pool)
        .await
        .unwrap();
    let req = TestRequest::default()
        .cookie(session(&pool, 9).await)
        .to_http_request();
    sqlx::raw_sql(include_str!(
        "../../../migrations/20270102170200_user_management.sql"
    ))
    .execute(&pool)
    .await
    .unwrap();
    let user = current_user(&req, &pool).await.unwrap().unwrap();
    assert_eq!(user.id, 9);
    assert_eq!(user.username, "existing");
    assert_eq!(user.role, Role::Admin);
    sqlx::query("DELETE FROM users WHERE id = 9")
        .execute(&pool)
        .await
        .unwrap();
    let remaining: i64 = sqlx::query_scalar("SELECT count(*) FROM sessions")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(remaining, 0);
}

#[actix_web::test]
async fn competing_admin_deletions_leave_one_admin() {
    let pool = database().await;
    let first = TestRequest::default()
        .cookie(session(&pool, 1).await)
        .to_http_request();
    let second = TestRequest::default()
        .cookie(session(&pool, 2).await)
        .to_http_request();
    let (a, b) = tokio::join!(
        remove(Admin(1), first, pool.clone(), web::Path::from(2)),
        remove(Admin(2), second, pool.clone(), web::Path::from(1)),
    );
    assert_ne!(a.is_ok(), b.is_ok());
    let count: i64 =
        sqlx::query_scalar("SELECT count(*) FROM users WHERE enabled AND role='admin'")
            .fetch_one(pool.get_ref())
            .await
            .unwrap();
    assert_eq!(count, 1);
}

#[actix_web::test]
async fn manage_accounts_through_guarded_routes() {
    let pool = database().await;
    let admin = session(&pool, 1).await;
    let app = test::init_service(
        App::new()
            .app_data(pool.clone())
            .app_data(Data::new(Auth::new(&pool, ORIGIN.into()).await.unwrap()))
            .app_data(Data::new(Library::new(
                None,
                tokio::sync::mpsc::channel(1).0,
            )))
            .app_data(Data::new(routes::AcceptingRequests(AtomicBool::new(true))))
            .wrap(middleware::from_fn(routes::guard))
            .configure(routes::register),
    )
    .await;
    let request = |method, path: &str, cookie: &Cookie<'static>, body: Value| {
        let req = TestRequest::default()
            .method(method)
            .uri(path)
            .insert_header(("Origin", ORIGIN))
            .cookie(cookie.clone())
            .set_json(body)
            .to_request();
        test::call_service(&app, req)
    };
    let users =
        |method, suffix: &str, body| request(method, &format!("{USERS}{suffix}"), &admin, body);
    let patch = |path: &str, body| users(Method::PATCH, path, body);
    let delete = |path: &str| users(Method::DELETE, path, Value::Null);

    let anonymous = test::call_service(&app, TestRequest::get().uri(USERS).to_request()).await;
    assert_eq!(anonymous.status(), 401);
    let list: Value = test::read_body_json(users(Method::GET, "", Value::Null).await).await;
    assert_eq!(
        list[0],
        json!({"id":1,"username":"admin","role":"admin","enabled":true,"isCurrent":true})
    );
    assert_eq!(patch("/1", json!({"role":"member"})).await.status(), 409);
    assert_eq!(patch("/1", json!({"enabled":false})).await.status(), 409);
    assert_eq!(delete("/1").await.status(), 409);
    assert_eq!(
        patch("/1", json!({"username":"renamed"})).await.status(),
        200
    );
    assert_eq!(
        patch("/2", json!({"username":"RENAMED"})).await.status(),
        409
    );
    assert_eq!(patch("/2", json!({"username":"x!"})).await.status(), 400);
    assert_eq!(patch("/2", json!({"password":"short"})).await.status(), 400);

    let credentials =
        json!({"username":"member","password":"a long test password","role":"member"});
    let created = users(Method::POST, "", credentials.clone()).await;
    assert_eq!(created.status(), 201);
    let member: Value = test::read_body_json(created).await;
    assert_eq!(
        member,
        json!({"id":3,"username":"member","role":"member","enabled":true,"isCurrent":false})
    );
    let login = || {
        request(
            Method::POST,
            "/api/v1/auth/login",
            &Cookie::new("unused", ""),
            credentials.clone(),
        )
    };
    let logged_in = login().await;
    assert_eq!(logged_in.status(), 200);
    let cookie = logged_in
        .response()
        .cookies()
        .find(|c| c.name() == SESSION_COOKIE)
        .unwrap()
        .into_owned();
    let get = |cookie: &Cookie<'static>| request(Method::GET, USERS, cookie, Value::Null);
    assert_eq!(get(&cookie).await.status(), 403);
    let second = session(&pool, 3).await;
    assert_eq!(delete("/3/sessions").await.status(), 204);
    assert_eq!(get(&cookie).await.status(), 401);
    assert_eq!(get(&second).await.status(), 401);

    let cookie = session(&pool, 3).await;
    assert_eq!(patch("/3", json!({"enabled":false})).await.status(), 200);
    assert_eq!(login().await.status(), 401);
    assert_eq!(patch("/3", json!({"enabled":true})).await.status(), 200);
    assert_eq!(get(&cookie).await.status(), 401);
    assert_eq!(login().await.status(), 200);
    let cookie = session(&pool, 3).await;
    assert_eq!(patch("/3", json!({"role":"admin"})).await.status(), 200);
    assert_eq!(get(&cookie).await.status(), 401);
    let cookie = session(&pool, 3).await;
    assert_eq!(delete("/3").await.status(), 204);
    assert_eq!(get(&cookie).await.status(), 401);
    assert_eq!(delete("/3").await.status(), 404);
    let new_id: i64 = sqlx::query_scalar(
        "INSERT INTO users(username,role,password_hash)
        VALUES ('member','member','fixture') RETURNING id",
    )
    .fetch_one(pool.get_ref())
    .await
    .unwrap();
    assert!(new_id > 3);
    assert_eq!(
        patch("/1", json!({"password":"another long password"}))
            .await
            .status(),
        200
    );
    assert_eq!(get(&admin).await.status(), 401);
}
