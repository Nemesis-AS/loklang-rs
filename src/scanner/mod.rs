mod display;
mod parsers;
mod utils;
pub mod watcher;

use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    io,
    path::{Path, PathBuf},
};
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

pub type ScanError = Box<dyn std::error::Error + Send + Sync>;

async fn inventory(root: &str) -> Result<HashSet<PathBuf>, ScanError> {
    let root = PathBuf::from(root);
    tokio::task::spawn_blocking(move || {
        ensure_root(&root)?;
        let mut files = HashSet::new();
        for entry in WalkDir::new(root) {
            let entry = entry?;
            if entry.file_type().is_file() {
                files.insert(entry.into_path());
            }
        }
        Ok(files)
    })
    .await?
}

pub async fn reconcile(root: &str, pool: &DbPool) -> Result<(usize, u64), ScanError> {
    let files = inventory(root).await?;
    let active: Vec<String> =
        sqlx::query_scalar("SELECT filepath FROM tracks WHERE deleted_at IS NULL")
            .fetch_all(pool)
            .await?;
    let mut missing = Vec::new();
    for path in active {
        let file = Path::new(&path);
        if file.starts_with(root) && !files.contains(file) && !file.try_exists()? {
            missing.push(path);
        }
    }

    // Mark old paths first so checksum matching restores moved tracks with the same ID.
    let mut tx = pool.begin().await?;
    let mut removed = 0;
    for path in missing {
        if !Path::new(&path).try_exists()? {
            removed += remove_by_filepath(&mut tx, &path).await?;
        }
    }
    ensure_root(root)?;
    tx.commit().await?;

    for path in &files {
        scan_file(path, pool).await?;
    }
    ensure_root(root)?;
    Ok((files.len(), removed))
}

fn ensure_root(root: impl AsRef<Path>) -> io::Result<()> {
    if !root.as_ref().metadata()?.is_dir() {
        return Err(io::Error::other("Library root is not a directory"));
    }
    Ok(())
}

pub async fn scan_dir(root: &str, pool: &DbPool) -> Result<(), ScanError> {
    for path in inventory(root).await? {
        scan_file(path, pool).await?;
    }
    Ok(())
}

pub async fn scan_file(path: impl AsRef<Path>, pool: &DbPool) -> Result<(), ScanError> {
    let path = path.as_ref();
    let mime = mime_guess::from_path(path).first_or_octet_stream();
    let parse = match mime.essence_str() {
        "audio/flac" => parse_flac,
        "audio/mpeg" => parse_mp3,
        _ => return Ok(()),
    };
    let owned = path.to_owned();
    match tokio::task::spawn_blocking(move || parse(&owned)).await?? {
        Some(data) => {
            insert_track_from_metadata(pool, data).await?;
        }
        None => eprintln!("[scanner] Skipping unreadable metadata: {}", path.display()),
    }
    Ok(())
}

pub async fn soft_delete_track(path: &str, pool: &DbPool) -> Result<(), ScanError> {
    let mut conn = pool.acquire().await?;
    remove_by_filepath(&mut conn, path).await?;
    Ok(())
}
