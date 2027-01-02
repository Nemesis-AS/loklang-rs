use actix_web::{
    error,
    web::{self, Data, Json, Path},
    HttpResponse, Responder, Result as AResult,
};
use serde::Deserialize;
use serde_json::json;

use crate::db::{
    playlists::{
        create_playlist as insert_playlist,
        create_playlist_with_track as insert_playlist_with_track,
        delete_playlist as delete_playlist_from_db, get_playlist_by_id as get_playlist_from_db,
        get_playlists, insert_track_into_playlist, remove_track_from_playlist,
        update_playlist_info,
    },
    DbPool,
};
use crate::routes::Admin;

#[derive(Deserialize)]
struct CreatePlaylistBody {
    pub title: String,
    pub track_id: Option<String>,
}

#[derive(Deserialize)]
struct InsertTrackBody {
    pub track_id: String,
    pub after_track: Option<(String, i64)>,
}

#[derive(Deserialize)]
struct RemoveTrackQuery {
    position: i64,
}

async fn get_all_playlists(pool: Data<DbPool>) -> AResult<impl Responder> {
    let playlists = get_playlists(&**pool)
        .await
        .map_err(error::ErrorInternalServerError)?;

    Ok(HttpResponse::Ok().json(playlists))
}

async fn get_playlist_by_id(path: Path<String>, pool: Data<DbPool>) -> AResult<impl Responder> {
    let playlist_id = path.into_inner();

    let playlist = get_playlist_from_db(&**pool, &playlist_id)
        .await
        .map_err(error::ErrorInternalServerError)?;

    Ok(HttpResponse::Ok().json(playlist))
}

async fn create_playlist(
    _: Admin,
    data: Json<CreatePlaylistBody>,
    pool: Data<DbPool>,
) -> AResult<impl Responder> {
    let json = data.into_inner();

    let playlist_id = match json.track_id {
        Some(track_id) => insert_playlist_with_track(&**pool, &json.title, &track_id).await,
        None => insert_playlist(&**pool, &json.title).await,
    }
    .map_err(error::ErrorInternalServerError)?;

    Ok(HttpResponse::Ok().json(json!({ "id": playlist_id })))
}

async fn update_playlist(
    _: Admin,
    path: Path<String>,
    data: Json<CreatePlaylistBody>,
    pool: Data<DbPool>,
) -> AResult<impl Responder> {
    let playlist_id = path.into_inner();
    let json = data.into_inner();

    let updated_id = update_playlist_info(&**pool, &playlist_id, &json.title)
        .await
        .map_err(error::ErrorInternalServerError)?;

    Ok(HttpResponse::Ok().json(json!({ "id": updated_id })))
}

async fn delete_playlist(
    _: Admin,
    path: Path<String>,
    pool: Data<DbPool>,
) -> AResult<impl Responder> {
    let playlist_id = path.into_inner();

    let updated_id = delete_playlist_from_db(&**pool, &playlist_id)
        .await
        .map_err(error::ErrorInternalServerError)?;

    Ok(HttpResponse::Ok().json(json!({ "id": updated_id })))
}

async fn insert_track(
    _: Admin,
    path: Path<String>,
    data: Json<InsertTrackBody>,
    pool: Data<DbPool>,
) -> AResult<impl Responder> {
    let playlist_id = path.into_inner();
    let json = data.into_inner();

    insert_track_into_playlist(&**pool, &playlist_id, &json.track_id, json.after_track)
        .await
        .map_err(error::ErrorInternalServerError)?;

    Ok(HttpResponse::Ok().json(json!({ "id": playlist_id })))
}

async fn remove_track(
    _: Admin,
    path: Path<(String, String)>,
    query: web::Query<RemoveTrackQuery>,
    pool: Data<DbPool>,
) -> AResult<impl Responder> {
    let (playlist_id, track_id) = path.into_inner();

    remove_track_from_playlist(&**pool, &playlist_id, &track_id, query.position)
        .await
        .map_err(error::ErrorInternalServerError)?;

    Ok(HttpResponse::Ok().json(json!({ "id": playlist_id })))
}

pub fn register(config: &mut actix_web::web::ServiceConfig) {
    config
        .service(
            web::resource("")
                .route(web::get().to(get_all_playlists))
                .route(web::put().to(create_playlist)),
        )
        .service(
            web::resource("/{playlist_id}")
                .route(web::get().to(get_playlist_by_id))
                .route(web::patch().to(update_playlist))
                .route(web::put().to(insert_track))
                .route(web::delete().to(delete_playlist)),
        )
        .service(
            web::resource("/{playlist_id}/tracks/{track_id}").route(web::delete().to(remove_track)),
        );
}
