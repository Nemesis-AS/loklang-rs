use crate::{utils::static_resolver::handle_embedded_file, Asset};
use actix_web::{
    get,
    web::{Path, ServiceConfig},
    HttpResponse, Responder,
};

// View Routes
#[get("/")]
pub async fn index() -> HttpResponse {
    handle_embedded_file("index.html")
}

#[get("/{_:.*}")]
pub async fn dist(path: Path<String>) -> impl Responder {
    let requested = path.as_str().trim_start_matches('/');

    if Asset::get(requested).is_some() {
        return handle_embedded_file(requested);
    }

    if requested.starts_with("_app/") || requested.contains('.') {
        return handle_embedded_file(requested); // will return 404
    }

    handle_embedded_file("index.html")
}

pub fn register(config: &mut ServiceConfig) {
    config.service(index).service(dist);
}
