mod albums;
mod artists;
mod pictures;
mod playlists;
mod streams;
mod tracks;

use actix_web::web;

use albums::register as register_albums;
use artists::register as register_artists;
use pictures::register as register_pictures;
use playlists::register as register_playlists;
use streams::register as register_streams;
use tracks::register as register_tracks;

pub fn register(config: &mut actix_web::web::ServiceConfig) {
    config.service(web::scope("/tracks").configure(register_tracks));
    config.service(web::scope("/albums").configure(register_albums));
    config.service(web::scope("/artists").configure(register_artists));
    config.service(web::scope("/pictures").configure(register_pictures));
    config.service(web::scope("/playlists").configure(register_playlists));
    config.service(web::scope("/stream").configure(register_streams));
}
