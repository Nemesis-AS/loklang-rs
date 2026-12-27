use sqlx::{prelude::FromRow, SqliteConnection};
use uuid::Uuid;

use crate::{scanner::AudioMetadata, utils::formatting::normalize_name};

#[derive(FromRow)]
pub struct Album {
    pub id: String,
    pub title: String,
    pub norm_name: String,
    pub picture_id: Option<String>,
    pub total_tracks: Option<u32>,
    pub total_discs: Option<u32>,
}

impl Album {
    pub fn from_audio_metadata(meta: &AudioMetadata, picture_id: Option<String>) -> Option<Self> {
        let norm_album: String = normalize_name(&meta.album);

        if !norm_album.is_empty() {
            let id: Uuid = Uuid::new_v4();

            Some(Self {
                id: id.to_string(),
                title: meta.album.clone(),
                norm_name: norm_album,
                picture_id: picture_id,
                total_discs: meta.disc_total,
                total_tracks: meta.track_total,
            })
        } else {
            None
        }
    }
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
            sqlx::query("INSERT INTO albums (id, title, norm_name, picture_id, total_tracks, total_discs) VALUES (?, ?, ?, ?, ?, ?)")
                .bind(&album.id)
                .bind(album.title)
                .bind(album.norm_name)
                .bind(album.picture_id)
                .bind(album.total_tracks)
                .bind(album.total_discs)
                .execute(&mut *conn)
                .await?;

            return Ok(Some(album.id));
        }
    }

    Ok(None)
}
