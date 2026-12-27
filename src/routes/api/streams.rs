use std::path::PathBuf;

use actix_files::NamedFile;
use actix_web::{error, web, HttpRequest, HttpResponse, Result as AResult};

use crate::db::{tracks::get_track_by_id, DbPool};

async fn get_audio_stream(
    path: web::Path<String>,
    pool: web::Data<DbPool>,
    req: HttpRequest,
) -> AResult<HttpResponse> {
    let track_id: String = path.into_inner();

    let track = get_track_by_id(&**pool, &track_id)
        .await
        .map_err(error::ErrorInternalServerError)?;

    if let Some(track) = track {
        let path: PathBuf = PathBuf::from(track.get_filepath());

        let audio_file = NamedFile::open(path).map_err(error::ErrorInternalServerError)?;

        Ok(audio_file.into_response(&req))
    } else {
        Ok(HttpResponse::NotFound().finish())
    }
}

pub fn register(config: &mut actix_web::web::ServiceConfig) {
    config.service(web::resource("/{stream_id}").route(web::get().to(get_audio_stream)));
}
