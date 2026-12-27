use actix_web::{error, web, HttpResponse, Responder, Result as AResult};

use crate::db::artists::{
    get_all_artists as get_artists_from_db, get_artist_by_id as get_artist_from_db,
};
use crate::db::DbPool;

async fn get_all_artists(pool: web::Data<DbPool>) -> AResult<impl Responder> {
    let artists = get_artists_from_db(&**pool)
        .await
        .map_err(error::ErrorInternalServerError)?;

    Ok(HttpResponse::Ok().json(artists))
}

async fn get_artist_by_id(
    path: web::Path<String>,
    pool: web::Data<DbPool>,
) -> AResult<impl Responder> {
    let artist_id: String = path.into_inner();

    let artist = get_artist_from_db(&**pool, &artist_id)
        .await
        .map_err(error::ErrorInternalServerError)?;

    Ok(HttpResponse::Ok().json(artist))
}

pub fn register(config: &mut actix_web::web::ServiceConfig) {
    config.service(web::resource("").route(web::get().to(get_all_artists)));
    config.service(web::resource("/{artist_id}").route(web::get().to(get_artist_by_id)));
}
