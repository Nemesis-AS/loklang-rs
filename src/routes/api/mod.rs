mod albums;
mod artists;
mod pictures;
mod tracks;
mod streams;

use actix_web::web;

use albums::register as register_albums;
use artists::register as register_artists;
use pictures::register as register_pictures;
use tracks::register as register_tracks;
use streams::register as register_streams;

pub fn register(config: &mut actix_web::web::ServiceConfig) {
    config.service(web::scope("/tracks").configure(register_tracks));
    config.service(web::scope("/albums").configure(register_albums));
    config.service(web::scope("/artists").configure(register_artists));
    config.service(web::scope("/pictures").configure(register_pictures));
    config.service(web::scope("/stream").configure(register_streams));
}
