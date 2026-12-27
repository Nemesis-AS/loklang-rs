use actix_web::{error, web, HttpResponse, Responder, Result as AResult};
use serde_json::json;

use crate::db::{
    tracks::{get_all_tracks as get_tracks_from_db, get_track_by_id as get_track_from_db},
    DbPool,
};

async fn get_all_tracks(pool: web::Data<DbPool>) -> AResult<impl Responder> {
    let tracks = get_tracks_from_db(&**pool)
        .await
        .map_err(error::ErrorInternalServerError)?;

    Ok(HttpResponse::Ok().json(tracks))
}

async fn get_track_by_id(
    path: web::Path<String>,
    pool: web::Data<DbPool>,
) -> actix_web::Result<impl Responder> {
    let track_id: String = path.into_inner();

    let track = get_track_from_db(&**pool, &track_id)
        .await
        .map_err(error::ErrorInternalServerError)?;

    if let Some(track) = track {
        Ok(HttpResponse::Ok().json(track))
    } else {
        Ok(HttpResponse::Ok().json(json!({"message": "Track not found"})))
    }
}

pub fn register(config: &mut actix_web::web::ServiceConfig) {
    config.service(web::resource("").route(web::get().to(get_all_tracks)));
    config.service(web::resource("/{track_id}").route(web::get().to(get_track_by_id)));
}
