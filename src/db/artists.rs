use serde::Serialize;
use sqlx::{prelude::FromRow, Acquire, Sqlite, SqliteConnection};
use uuid::Uuid;

use crate::{
    db::albums::{self, AlbumRes},
    scanner::AudioMetadata,
    utils::formatting,
};

#[derive(FromRow, Serialize)]
pub struct Artist {
    pub id: String,
    #[sqlx(rename = "artist_name")]
    pub name: String,
    pub norm_name: String,
    pub sort_name: Option<String>,
}

#[derive(FromRow, Serialize)]
pub struct ArtistRes {
    #[serde(flatten)]
    #[sqlx(flatten)]
    artist: Artist,
    #[sqlx(skip)]
    albums: Vec<AlbumRes>,
}

async fn find_artist_by_name(
    conn: &mut SqliteConnection,
    name: &str,
) -> Result<Option<Artist>, sqlx::Error> {
    let res: Option<Artist> = sqlx::query_as("SELECT * FROM artists WHERE norm_name = ?")
        .bind(name)
        .fetch_optional(&mut *conn)
        .await?;

    Ok(res)
}

pub async fn find_or_create_artist(
    conn: &mut SqliteConnection,
    name: &str,
    sort_name: Option<String>,
) -> Result<Option<String>, sqlx::Error> {
    let norm_name: String = formatting::normalize_name(&name);

    if !norm_name.is_empty() {
        let row = find_artist_by_name(conn, &norm_name).await?;

        if let Some(artist) = row {
            return Ok(Some(artist.id));
        } else {
            let artist_id: Uuid = Uuid::new_v4();

            sqlx::query(
                "INSERT INTO artists(id, artist_name, norm_name, sort_name) VALUES(?, ?, ?, ?)",
            )
            .bind(artist_id.to_string())
            .bind(&name)
            .bind(&norm_name)
            .bind(sort_name)
            .execute(&mut *conn)
            .await?;

            return Ok(Some(artist_id.to_string()));
        }
    }

    Ok(None)
}

pub async fn insert_track_artists_from_metadata(
    conn: &mut SqliteConnection,
    meta: &AudioMetadata,
    track_id: &str,
) -> Result<Vec<String>, sqlx::Error> {
    let mut ids: Vec<String> = Vec::new();

    for artist in meta.artists.clone() {
        let row = find_or_create_artist(&mut *conn, &artist, None).await?;

        if let Some(artist_id) = row {
            // Add artists <--> tracks record
            sqlx::query("INSERT INTO track_artists VALUES(?, ?)")
                .bind(track_id)
                .bind(&artist_id)
                .execute(&mut *conn)
                .await?;

            ids.push(artist_id);
        }
    }
    Ok(ids)
}

pub async fn insert_album_artists_from_metadata(
    conn: &mut SqliteConnection,
    meta: &AudioMetadata,
    album_id: &str,
) -> Result<Vec<String>, sqlx::Error> {
    let mut ids: Vec<String> = Vec::new();

    for artist in meta.album_artists.clone() {
        let row = find_or_create_artist(&mut *conn, &artist, None).await?;

        if let Some(artist_id) = row {
            // Add artists <--> albums record
            sqlx::query("INSERT OR IGNORE INTO album_artists VALUES(?, ?)")
                .bind(album_id)
                .bind(&artist_id)
                .execute(&mut *conn)
                .await?;

            ids.push(artist_id);
        }
    }

    Ok(ids)
}

pub async fn get_all_artists<'a, A>(acquire: A) -> Result<Vec<Artist>, sqlx::Error>
where
    A: Acquire<'a, Database = Sqlite>,
{
    let mut conn = acquire.acquire().await?;

    let artists: Vec<Artist> = sqlx::query_as("SELECT * FROM artists WHERE deleted_at IS NULL")
        .fetch_all(&mut *conn)
        .await?;

    Ok(artists)
}

pub async fn get_artist_by_id<'a, A>(
    acquire: A,
    artist_id: &str,
) -> Result<Option<ArtistRes>, sqlx::Error>
where
    A: Acquire<'a, Database = Sqlite>,
{
    let mut conn = acquire.acquire().await?;

    let artist: Option<ArtistRes> =
        sqlx::query_as("SELECT * FROM artists WHERE id = ? AND deleted_at IS NULL")
            .bind(artist_id)
            .fetch_optional(&mut *conn)
            .await?;

    let Some(mut artist) = artist else {
        return Ok(None);
    };

    let album_ids: Vec<String> = sqlx::query_scalar(
        "SELECT a.id \
         FROM albums AS a \
         WHERE a.deleted_at IS NULL \
         AND EXISTS (SELECT 1 FROM album_artists AS aa WHERE aa.album_id = a.id AND aa.artist_id = ?) \
         ORDER BY a.id",
    )
    .bind(artist_id)
    .fetch_all(&mut *conn)
    .await?;

    let mut albums: Vec<AlbumRes> = Vec::new();
    for album_id in album_ids {
        if let Some(album) = albums::get_album_by_id(&mut *conn, &album_id).await? {
            albums.push(album);
        }
    }

    artist.albums = albums;

    Ok(Some(artist))
}
