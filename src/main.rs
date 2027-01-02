mod auth;
mod db;
mod error;
mod library;
mod maintenance;
mod routes;
mod scanner;
mod server;
mod startup;
mod utils;

use std::{fs, io};

use rust_embed::Embed;

#[derive(Embed)]
#[folder = "static/"]
pub struct Asset;

#[actix_web::main]
async fn main() -> io::Result<()> {
    let config = startup::StartupConfig::load()?;
    fs::create_dir_all("./data")?;
    let pool = db::init_db().await.map_err(io::Error::other)?;
    db::run_migrations(&pool).await.map_err(io::Error::other)?;
    server::run(config, pool).await
}
