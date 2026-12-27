use crate::db::{
    albums::{get_album_by_id as get_album_from_db, get_all_albums as get_albums_from_db},
    DbPool,
};
use actix_web::{error, web, HttpResponse, Responder, Result as AResult};

async fn get_all_albums(pool: web::Data<DbPool>) -> AResult<impl Responder> {
    let albums = get_albums_from_db(&**pool)
        .await
        .map_err(error::ErrorInternalServerError)?;

    Ok(HttpResponse::Ok().json(albums))
}

async fn get_album_by_id(
    path: web::Path<String>,
    pool: web::Data<DbPool>,
) -> AResult<impl Responder> {
    let album_id: String = path.into_inner();

    let album = get_album_from_db(&**pool, &album_id)
        .await
        .map_err(error::ErrorInternalServerError)?;

    Ok(HttpResponse::Ok().json(album))
}

pub fn register(config: &mut actix_web::web::ServiceConfig) {
    config.service(web::resource("").route(web::get().to(get_all_albums)));
    config.service(web::resource("/{album_id}").route(web::get().to(get_album_by_id)));
}
