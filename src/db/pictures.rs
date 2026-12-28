use md5::Digest;
use sqlx::{prelude::FromRow, Acquire, Sqlite, SqliteConnection};
use uuid::Uuid;

use crate::scanner::MetaPicture;

#[derive(FromRow)]
pub struct Picture {
    pub id: String,
    pub mime: Option<String>,
    pub image_data: Vec<u8>,
    #[allow(dead_code)]
    pub content_hash: String,
}

async fn find_picture_by_hash(
    conn: &mut SqliteConnection,
    hash: &str,
) -> Result<Option<Picture>, sqlx::Error> {
    let row: Option<Picture> = sqlx::query_as("SELECT * FROM pictures WHERE content_hash = ?")
        .bind(hash)
        .fetch_optional(&mut *conn)
        .await?;

    Ok(row)
}

pub async fn find_or_create(
    conn: &mut SqliteConnection,
    pictures: &Vec<MetaPicture>,
) -> Result<Option<String>, sqlx::Error> {
    for pic in pictures {
        if pic.picture_type == 3 {
            let mut hasher = md5::Md5::new();
            hasher.update(&pic.data);
            let content_hash: String = hex::encode(hasher.finalize());

            let row: Option<Picture> = find_picture_by_hash(&mut *conn, &content_hash).await?;

            if let Some(picture) = row {
                return Ok(Some(picture.id));
            } else {
                let pic_id = Uuid::new_v4();

                sqlx::query("INSERT INTO pictures VALUES (?, ?, ?, ?)")
                    .bind(pic_id.to_string())
                    .bind(&pic.mime)
                    .bind(&pic.data)
                    .bind(content_hash.to_ascii_lowercase())
                    .execute(&mut *conn)
                    .await?;

                return Ok(Some(pic_id.to_string()));
            }
        }
    }

    Ok(None)
}

pub async fn get_picture_by_id<'a, A>(
    acquire: A,
    picture_id: &str,
) -> Result<Option<Picture>, sqlx::Error>
where
    A: Acquire<'a, Database = Sqlite>,
{
    let mut conn = acquire.acquire().await?;

    let picture: Option<Picture> =
        sqlx::query_as("SELECT * FROM pictures WHERE id = ?")
            .bind(picture_id)
            .fetch_optional(&mut *conn)
            .await?;

    Ok(picture)
}
