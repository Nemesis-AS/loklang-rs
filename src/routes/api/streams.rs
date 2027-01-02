use std::path::PathBuf;

use actix_files::NamedFile;
use actix_web::{error, web, HttpRequest, HttpResponse, Result as AResult};

use crate::{
    db::{tracks::get_track_by_id, DbPool},
    library::Library,
};

async fn get_audio_stream(
    path: web::Path<String>,
    pool: web::Data<DbPool>,
    library: web::Data<Library>,
    req: HttpRequest,
) -> AResult<HttpResponse> {
    let track_id: String = path.into_inner();

    let track = get_track_by_id(&**pool, &track_id)
        .await
        .map_err(error::ErrorInternalServerError)?;

    if let Some(track) = track {
        let path: PathBuf = PathBuf::from(track.get_filepath());

        let root = library
            .root()
            .ok_or_else(|| error::ErrorNotFound("Track not found"))?;
        let audio_file = web::block(move || {
            let path = path.canonicalize()?;
            if !path.starts_with(root) {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::NotFound,
                    "Track not found",
                ));
            }
            NamedFile::open(path)
        })
        .await
        .map_err(error::ErrorInternalServerError)?
        .map_err(|_| error::ErrorNotFound("Track not found"))?;

        Ok(audio_file.into_response(&req))
    } else {
        Ok(HttpResponse::NotFound().finish())
    }
}

pub fn register(config: &mut actix_web::web::ServiceConfig) {
    config.service(web::resource("/{stream_id}").route(web::get().to(get_audio_stream)));
}
