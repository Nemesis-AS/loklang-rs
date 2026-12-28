use std::collections::HashMap;

use serde::Serialize;
use sqlx::{prelude::FromRow, Acquire, Row, Sqlite, SqliteConnection};
use time::OffsetDateTime;
use uuid::Uuid;

use crate::{
    db::{
        albums::{self, Album},
        artists::{insert_album_artists_from_metadata, insert_track_artists_from_metadata},
        pictures, DbPool,
    },
    scanner::AudioMetadata,
};

#[derive(FromRow, Serialize)]
pub struct Track {
    id: String,
    isrc: Option<String>,
    filepath: String,
    title: String,
    duration: u32,
    rating: Option<String>,
    album_id: Option<String>,
    picture_id: Option<String>,
    instrumental: bool,
    track_number: Option<u32>,
    disc_number: Option<u32>,
    checksum: String,
}

impl Track {
    pub fn from_audio_metadata(meta: AudioMetadata) -> Self {
        let id: Uuid = Uuid::new_v4();

        Self {
            id: id.to_string(),
            isrc: meta.isrc,
            filepath: meta.filepath,
            title: meta.title,
            duration: meta.duration as u32,
            rating: meta.rating,
            instrumental: false,
            track_number: meta.track_number,
            disc_number: meta.disc_number,
            album_id: None,
            picture_id: None,
            checksum: meta.checksum,
        }
    }
}

#[derive(FromRow, Serialize)]
pub struct TrackRes {
    #[serde(flatten)]
    #[sqlx(flatten)]
    track: Track,
    #[sqlx(skip)]
    artists: Vec<String>,
    album: String,
}

impl TrackRes {
    pub fn id(&self) -> &str {
        &self.track.id
    }

    pub fn get_filepath(self) -> String {
        self.track.filepath
    }

    pub fn set_artists(&mut self, artists: Vec<String>) {
        self.artists = artists;
    }
}

async fn find_by_checksum(
    conn: &mut SqliteConnection,
    checksum: &str,
) -> Option<(String, Option<i64>)> {
    let res = sqlx::query("SELECT id, deleted_at FROM tracks WHERE checksum = ?")
        .bind(checksum)
        .fetch_optional(conn)
        .await
        .expect("[error] failed to search db");

    if let Some(row) = res {
        Some((row.get(0), row.get(1)))
    } else {
        None
    }
}

async fn find_by_filepath(conn: &mut SqliteConnection, filepath: &str) -> Option<String> {
    let res = sqlx::query("SELECT id FROM tracks WHERE filepath = ?")
        .bind(filepath)
        .fetch_optional(conn)
        .await
        .expect("[error] failed to search db");

    if let Some(row) = res {
        Some(row.get(0))
    } else {
        None
    }
}

pub async fn insert_track_from_metadata(
    pool: &DbPool,
    track_data: AudioMetadata,
) -> Result<String, sqlx::Error> {
    let mut tx = pool.begin().await?;

    let t: AudioMetadata = track_data.clone();
    let mut track: Track = Track::from_audio_metadata(t);

    if let Some((track_id, deleted_at)) = find_by_checksum(&mut *tx, &track_data.checksum).await {
        // Update filepath, and preserve id

        if deleted_at.is_some() {
            sqlx::query("UPDATE tracks SET filepath = ?, deleted_at = NULL WHERE id = ?")
                .bind(track.filepath)
                .bind(&track_id)
                .execute(&mut *tx)
                .await?;

            tx.commit().await.unwrap();
        } else {
            tx.rollback().await.unwrap();
        }

        return Ok(track_id);
    }

    if let Some(track_id) = find_by_filepath(&mut *tx, &track_data.filepath).await {
        // Track exists, but data has changed
        track.id = track_id;
    }

    let pic_id = pictures::find_or_create(&mut *tx, &track_data.pictures).await?;
    track.picture_id = pic_id.clone();

    if let Some(alb) = Album::from_audio_metadata(&track_data, pic_id) {
        let album_id = albums::find_or_create_album(&mut *tx, alb).await?;
        track.album_id = album_id;
    }

    if let Some(album_id) = &track.album_id {
        insert_album_artists_from_metadata(&mut *tx, &track_data, album_id).await?;
    }

    let t_id = insert(&mut *tx, track).await?;

    insert_track_artists_from_metadata(&mut *tx, &track_data, &t_id).await?;

    tx.commit().await?;

    Ok(t_id)
}

async fn insert(conn: &mut SqliteConnection, track: Track) -> Result<String, sqlx::Error> {
    // Also inserting null for replacements. If a file is deleted and an updated file is put in the same path, this ensures that the new file shows up with the same id and is not marked as deleted
    sqlx::query("INSERT OR REPLACE INTO tracks (id, filepath, isrc, title, duration, rating, album_id, picture_id, instrumental, track_number, disc_number, checksum, deleted_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, NULL)")
        .bind(&track.id)
        .bind(track.filepath)
        .bind(track.isrc)
        .bind(track.title)
        .bind(track.duration)
        .bind(track.rating)
        .bind(track.album_id)
        .bind(track.picture_id)
        .bind(track.instrumental)
        .bind(track.track_number)
        .bind(track.disc_number)
        .bind(track.checksum)
        .execute(&mut *conn)
        .await?;

    Ok(track.id)
}

pub async fn remove_by_filepath(
    conn: &mut SqliteConnection,
    filepath: &str,
) -> Result<String, sqlx::Error> {
    let now = OffsetDateTime::now_utc();
    let timestamp = now.unix_timestamp();

    let row = sqlx::query("UPDATE tracks SET deleted_at = ? WHERE filepath = ? RETURNING id")
        .bind(timestamp)
        .bind(&filepath)
        .fetch_optional(&mut *conn)
        .await?;

    if let Some(val) = row {
        Ok(val.get(0))
    } else {
        Ok(String::new())
    }
}

pub async fn get_all_tracks<'a, A>(acquire: A) -> Result<Vec<TrackRes>, sqlx::Error>
where
    A: Acquire<'a, Database = Sqlite>,
{
    let mut conn = acquire.acquire().await?;

    // SELECT t.*, a.title AS album, COALESCE(p.image_data, ap.image_data) AS picture FROM tracks AS t LEFT JOIN albums AS a ON t.album_id = a.id LEFT JOIN pictures AS p ON t.picture_id = p.id LEFT JOIN pictures AS ap ON a.picture_id = ap.id WHERE t.deleted_at IS NULL

    let mut tracks: Vec<TrackRes> = sqlx::query_as("SELECT t.*, a.title AS album FROM tracks AS t LEFT JOIN albums AS a ON t.album_id = a.id WHERE t.deleted_at IS NULL")
        .fetch_all(&mut *conn)
        .await?;

    let artist_rows = sqlx::query(
        "SELECT ta.track_id, ar.artist_name FROM track_artists AS ta JOIN artists AS ar ON ar.id = ta.artist_id WHERE ar.deleted_at IS NULL ORDER BY ar.artist_name",
    )
    .fetch_all(&mut *conn)
    .await?;

    let mut artists_by_track: HashMap<String, Vec<String>> = HashMap::new();
    for row in artist_rows {
        let track_id: String = row.get(0);
        let artist_name: String = row.get(1);
        artists_by_track
            .entry(track_id)
            .or_default()
            .push(artist_name);
    }

    for track in &mut tracks {
        if let Some(artists) = artists_by_track.remove(track.id()) {
            track.set_artists(artists);
        }
    }

    Ok(tracks)
}

pub async fn get_track_by_id<'a, A>(
    acquire: A,
    track_id: &str,
) -> Result<Option<TrackRes>, sqlx::Error>
where
    A: Acquire<'a, Database = Sqlite>,
{
    let mut conn = acquire.acquire().await?;

    let track: Option<TrackRes> =
        sqlx::query_as("SELECT t.*, a.title AS album FROM tracks AS t LEFT JOIN albums AS a ON t.album_id = a.id WHERE t.id = ? AND t.deleted_at IS NULL")
            .bind(&track_id)
            .fetch_optional(&mut *conn)
            .await?;

    if let Some(mut track) = track {
        let artists: Vec<String> = sqlx::query("SELECT a.artist_name FROM track_artists AS ta JOIN artists AS a ON ta.artist_id = a.id WHERE ta.track_id = ?").bind(&track_id).fetch_all(&mut *conn).await?.iter().map(|row| row.get(0) ).collect();

        track.artists = artists;

        Ok(Some(track))
    } else {
        Ok(track)
    }
}
