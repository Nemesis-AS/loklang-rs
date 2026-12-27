mod db;
// mod metadata;
// mod routes;
mod scanner;
mod utils;

// use actix_web::{web::Data, App, HttpServer};

// use actix_cors::Cors;

// use configparser::ini::Ini;

// use r2d2::Pool;
// use r2d2_sqlite::{self, SqliteConnectionManager};

// use routes::register;

// use std::path::PathBuf;
use std::{fs::create_dir_all, thread};

use scanner::scan_dir;

// use rust_embed::Embed;

// use crate::db::run_migrations;
use crate::{db::DbPool, scanner::watcher::LibraryWatcher};

// #[derive(Embed)]
// #[folder = "static/"]
// pub struct Asset;

// fn setup_db(pool: &DbPool, config: &HashMap<String, Option<String>>) {
//     // db::create_tables(pool).await;
//     let def_path: Option<String> = Some(String::from("D:\\Music\\Test"));
//     let config_path: String = config.get("rootdir").unwrap_or(&def_path).clone().unwrap();

//     let path: PathBuf = PathBuf::from(config_path);
//     let info: Vec<metadata::AudioMetadata> = utils::scan_dir(path);

//     db::insert::insert_metadata(pool, info);
// }

// fn load_config() -> HashMap<String, Option<String>> {
//     let config_path: PathBuf = PathBuf::from("./config.ini");

//     if let Ok(_) = std::fs::metadata(&config_path) {
//         let mut ini: Ini = Ini::new();
//         let map: HashMap<String, HashMap<String, Option<String>>> = ini.load(config_path).unwrap();
//         let config: &HashMap<String, Option<String>> = map.get("config").unwrap();

//         if config.is_empty() {
//             return HashMap::new();
//         } else {
//             return config.clone();
//         }
//     }

//     // If the config file does not exist, create it with default values
//     let mut ini: Ini = Ini::new();
//     ini.set("config", "port", Some(String::from("8000")));
//     ini.set("config", "rootdir", Some(String::from("D:\\Music\\Test")));
//     ini.write(config_path).unwrap();

//     HashMap::new()
// }

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    create_dir_all("./data")?;

    // let manager = SqliteConnectionManager::file("data/db.sqlite");
    // let pool = Pool::new(manager).unwrap();

    let pool: DbPool = db::init_db()
        .await
        .expect("[error] Failed to initialize DB Pool");

    db::run_migrations(&pool).await.unwrap();

    // let config = load_config();
    // run_migrations(&pool)
    //     .await
    //     .expect("[Error] Failed to run migrations");

    let base_path = "D:\\Music\\Test";

    let watcher = LibraryWatcher::create(base_path, pool.clone());

    let handle = thread::spawn(async move || {
        watcher.run().await;
    });

    scan_dir(base_path, &pool).await; // /Ravator - Sajna Ve (2025) [96kHz 24bit]

    handle.join().unwrap().await;

    // watch_filesystem("D:/Music/Test").await;

    // let mut conn = pool.acquire().await.unwrap();
    // let res = find_artist_by_name(&mut *conn, "fred again")
    //     .await
    //     .unwrap();
    // if let Some(artist) = res {
    //     println!("Found artist: {}", artist.id);
    // } else {
    //     println!("Could not find artist");
    // }

    // println!("Config: {}")

    // Add metadata to DB
    // setup_db(&pool, &config);

    // let port: u16 = config
    //     .get("port")
    //     .unwrap_or(&Some(String::from("8000")))
    //     .clone()
    //     .unwrap()
    //     .parse()
    //     .unwrap();

    // const PORT: u16 = 8080;

    // println!("Started server at PORT {}!", PORT);
    // HttpServer::new(move || {
    //     let cors: Cors = Cors::permissive();

    //     App::new()
    //         .wrap(cors)
    //         .app_data(Data::new(pool.clone()))
    //         .configure(register)
    // })
    // .bind(("0.0.0.0", PORT))?
    // .run()
    // .await?;

    Ok(())
}
