use std::collections::HashMap;

use serde::Serialize;
use sqlx::{prelude::FromRow, Acquire, Row, Sqlite, SqliteConnection};
use uuid::Uuid;

use crate::{db::tracks::TrackRes, scanner::AudioMetadata, utils::formatting::normalize_name};

#[derive(FromRow, Serialize)]
pub struct Album {
    pub id: String,
    pub title: String,
    pub norm_name: String,
    pub picture_id: Option<String>,
    pub total_tracks: Option<u32>,
    pub total_discs: Option<u32>,
    pub release_year: Option<String>,
}

impl Album {
    pub fn from_audio_metadata(meta: &AudioMetadata, picture_id: Option<String>) -> Option<Self> {
        let norm_album: String = normalize_name(&meta.album);

        if !norm_album.is_empty() {
            let id: Uuid = Uuid::new_v4();
            let release_year = meta.year.trim();

            Some(Self {
                id: id.to_string(),
                title: meta.album.clone(),
                norm_name: norm_album,
                picture_id: picture_id,
                total_discs: meta.disc_total,
                total_tracks: meta.track_total,
                release_year: (!release_year.is_empty()).then(|| release_year.to_string()),
            })
        } else {
            None
        }
    }
}

#[derive(FromRow, Serialize)]
pub struct AlbumWithArtists {
    #[serde(flatten)]
    #[sqlx(flatten)]
    album: Album,
    #[sqlx(skip)]
    artists: Vec<String>,
}

#[derive(FromRow, Serialize)]
pub struct AlbumRes {
    #[serde(flatten)]
    #[sqlx(flatten)]
    album: Album,
    #[sqlx(skip)]
    artists: Vec<String>,
    #[sqlx(skip)]
    tracks: Vec<TrackRes>,
}

async fn find_album_by_name(
    conn: &mut SqliteConnection,
    norm_name: &str,
) -> Result<Option<Album>, sqlx::Error> {
    let row: Option<Album> = sqlx::query_as("SELECT * FROM albums WHERE norm_name = ?")
        .bind(norm_name)
        .fetch_optional(&mut *conn)
        .await?;

    Ok(row)
}

pub async fn find_or_create_album(
    conn: &mut SqliteConnection,
    album: Album,
) -> Result<Option<String>, sqlx::Error> {
    if !album.norm_name.is_empty() {
        // Search db for album
        let row: Option<Album> = find_album_by_name(&mut *conn, &album.norm_name).await?;

        if let Some(alb) = row {
            return Ok(Some(alb.id));
        } else {
            // Create new album
            sqlx::query("INSERT INTO albums (id, title, norm_name, picture_id, total_tracks, total_discs, release_year) VALUES (?, ?, ?, ?, ?, ?, ?)")
                .bind(&album.id)
                .bind(album.title)
                .bind(album.norm_name)
                .bind(album.picture_id)
                .bind(album.total_tracks)
                .bind(album.total_discs)
                .bind(album.release_year)
                .execute(&mut *conn)
                .await?;

            return Ok(Some(album.id));
        }
    }

    Ok(None)
}

pub async fn get_all_albums<'a, A>(acquire: A) -> Result<Vec<AlbumWithArtists>, sqlx::Error>
where
    A: Acquire<'a, Database = Sqlite>,
{
    let mut conn = acquire.acquire().await?;

    let mut albums: Vec<AlbumWithArtists> =
        sqlx::query_as("SELECT * FROM albums WHERE deleted_at IS NULL")
            .fetch_all(&mut *conn)
            .await?;

    let artist_rows = sqlx::query(
        "SELECT aa.album_id, ar.artist_name \
         FROM album_artists AS aa \
         JOIN artists AS ar ON ar.id = aa.artist_id \
         WHERE ar.deleted_at IS NULL \
         ORDER BY ar.artist_name",
    )
    .fetch_all(&mut *conn)
    .await?;

    let mut artists_by_album: HashMap<String, Vec<String>> = HashMap::new();
    for row in artist_rows {
        let album_id: String = row.get(0);
        let artist_name: String = row.get(1);
        artists_by_album
            .entry(album_id)
            .or_default()
            .push(artist_name);
    }

    for album in &mut albums {
        if let Some(artists) = artists_by_album.remove(&album.album.id) {
            album.artists = artists;
        }
    }

    Ok(albums)
}

pub async fn get_album_by_id<'a, A>(
    acquire: A,
    album_id: &str,
) -> Result<Option<AlbumRes>, sqlx::Error>
where
    A: Acquire<'a, Database = Sqlite>,
{
    let mut conn = acquire.acquire().await?;

    let album: Option<AlbumRes> =
        sqlx::query_as("SELECT * FROM albums WHERE id = ? AND deleted_at IS NULL")
            .bind(album_id)
            .fetch_optional(&mut *conn)
            .await?;

    let Some(mut album) = album else {
        return Ok(None);
    };

    album.artists = sqlx::query_scalar(
        "SELECT ar.artist_name \
         FROM album_artists AS aa \
         JOIN artists AS ar ON ar.id = aa.artist_id \
         WHERE aa.album_id = ? AND ar.deleted_at IS NULL \
         ORDER BY ar.artist_name",
    )
    .bind(album_id)
    .fetch_all(&mut *conn)
    .await?;

    let mut tracks: Vec<TrackRes> = sqlx::query_as(
        "SELECT t.*, al.title AS album \
         FROM tracks AS t \
         LEFT JOIN albums AS al ON t.album_id = al.id \
         WHERE t.album_id = ? AND t.deleted_at IS NULL \
         ORDER BY COALESCE(t.disc_number, 1), t.track_number NULLS LAST, t.id",
    )
    .bind(album_id)
    .fetch_all(&mut *conn)
    .await?;

    let artist_rows = sqlx::query(
        "SELECT ta.track_id, ar.artist_name \
         FROM track_artists AS ta \
         JOIN artists AS ar ON ar.id = ta.artist_id \
         JOIN tracks AS t ON t.id = ta.track_id \
         WHERE t.album_id = ? AND t.deleted_at IS NULL AND ar.deleted_at IS NULL \
         ORDER BY ar.artist_name",
    )
    .bind(album_id)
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

    album.tracks = tracks;

    Ok(Some(album))
}

// pub async fn search_albums()
