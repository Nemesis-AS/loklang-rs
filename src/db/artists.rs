use sqlx::{prelude::FromRow, SqliteConnection};
use uuid::Uuid;

use crate::{scanner::AudioMetadata, utils::formatting};

#[derive(FromRow)]
pub struct Artist {
    pub id: String,
    #[sqlx(rename = "artist_name")]
    pub name: String,
    pub norm_name: String,
    pub sort_name: Option<String>,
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

pub async fn insert_artists_from_metadata(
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

            // @todo! Also add the artist to the album if not already added

            ids.push(artist_id);
        }
    }

    Ok(ids)
}
