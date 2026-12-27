mod display;
mod parsers;
mod utils;
pub mod watcher;

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use walkdir::WalkDir;

use crate::{
    db::{
        tracks::{insert_track_from_metadata, remove_by_filepath},
        DbPool,
    },
    scanner::parsers::{parse_flac, parse_mp3},
};

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct AudioMetadata {
    pub filepath: String,

    pub isrc: Option<String>,
    pub title: String,
    pub artists: Vec<String>,
    pub album: String,
    pub album_artists: Vec<String>,
    pub year: String,
    pub genre: Vec<String>,
    pub copyright: String,
    pub track_number: Option<u32>,
    pub disc_number: Option<u32>,
    pub track_total: Option<u32>,
    pub disc_total: Option<u32>,
    pub date: String,
    pub pictures: Vec<MetaPicture>,
    pub duration: u64,
    pub rating: Option<String>,

    pub checksum: String,
}

#[derive(Clone, Default, Debug, Serialize, Deserialize)]
pub struct MetaPicture {
    pub picture_type: u8,
    pub mime: String,
    pub description: String,
    pub data: Vec<u8>,
}

pub async fn scan_dir(root_dir: &str, pool: &DbPool) {
    for fileres in WalkDir::new(root_dir).into_iter() {
        let file = fileres.unwrap();

        if file.file_type().is_dir() {
            continue;
        }

        // let mime = mime_guess::from_path(file.path()).first_or_octet_stream();

        // if mime.type_() != "audio" {
        //     continue;
        // }

        // if let Some(data) = match mime.subtype().as_str() {
        //     "flac" => parse_flac(file.path()),
        //     "mpeg" => parse_mp3(file.path()),
        //     _ => None,
        // } {
        //     let res = insert_track_from_metadata(&pool, data).await;

        //     if let Err(err) = res {
        //         println!(
        //             "[error] Failed to insert track: {:#?}\n{}\n",
        //             file.path(),
        //             err
        //         );
        //     } else {
        //         println!("[info] Inserted track: {:#?}", file.file_name());
        //     }
        // };

        scan_file(&file.path().to_string_lossy(), pool).await;

        // println!("File: {:?}", file.path());
    }
}

pub async fn scan_file(file_path: &str, pool: &DbPool) {
    // Cases: Could be a new file, or an altered file. Handle metadata change correctly
    let path = PathBuf::from(file_path);

    let mime = mime_guess::from_path(&path).first_or_octet_stream();

    if mime.type_() != "audio" {
        return;
    }

    if let Some(data) = match mime.subtype().as_str() {
        "flac" => parse_flac(&path),
        "mpeg" => parse_mp3(&path),
        _ => None,
    } {
        let res = insert_track_from_metadata(&pool, data).await;

        if let Err(err) = res {
            println!("[error] Failed to insert track: {:#?}\n{}\n", path, err);
        } else {
            println!("[info] Inserted track: {:#?}", path.file_name().unwrap());
        }
    };
}

pub async fn soft_delete_track(file_path: &str, pool: &DbPool) {
    let mut conn = pool.acquire().await.unwrap();

    let res = remove_by_filepath(&mut *conn, file_path).await.unwrap();
    println!("Deleted track: {}", res);
}

// pub async fn watch_filesystem(root_dir: &str) {
//     let path: PathBuf = PathBuf::from(root_dir);

//     let (tx, rx) = mpsc::channel();

//     let mut watcher = notify::recommended_watcher(move |event| {
//         let _ = tx.send(event);
//     })
//     .unwrap();

//     watcher.watch(&path, RecursiveMode::Recursive).unwrap();

//     for event in rx {
//         match event {
//             Ok(event) => {
//                 println!("Event Received: {:?}", event);
//             }
//             Err(err) => {
//                 println!("Watcher Error: {}", err);
//             }
//         }
//     }
// }
