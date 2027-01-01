use super::DbPool;

pub async fn purge_expired(pool: &DbPool, cutoff: i64) -> Result<u64, sqlx::Error> {
    // Hold the write lock from candidate selection through the last orphan check.
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    sqlx::query(
        "CREATE TEMP TABLE expired_tracks AS
         SELECT id, album_id, picture_id FROM tracks WHERE deleted_at < ?",
    )
    .bind(cutoff)
    .execute(&mut *tx)
    .await?;

    sqlx::raw_sql(
        "CREATE TEMP TABLE candidate_artists AS
           SELECT artist_id FROM track_artists WHERE track_id IN (SELECT id FROM expired_tracks)
           UNION
           SELECT artist_id FROM album_artists WHERE album_id IN (SELECT album_id FROM expired_tracks);
         CREATE TEMP TABLE candidate_pictures AS
           SELECT picture_id FROM expired_tracks
           UNION
           SELECT picture_id FROM albums WHERE id IN (SELECT album_id FROM expired_tracks);",
    )
    .execute(&mut *tx)
    .await?;

    let count = sqlx::query(
        "DELETE FROM tracks WHERE deleted_at < ? AND id IN (SELECT id FROM expired_tracks)",
    )
    .bind(cutoff)
    .execute(&mut *tx)
    .await?
    .rows_affected();

    sqlx::raw_sql(
        "DELETE FROM albums
           WHERE id IN (SELECT album_id FROM expired_tracks)
             AND NOT EXISTS (SELECT 1 FROM tracks WHERE album_id = albums.id);
         DELETE FROM artists
           WHERE id IN (SELECT artist_id FROM candidate_artists)
             AND NOT EXISTS (SELECT 1 FROM track_artists WHERE artist_id = artists.id)
             AND NOT EXISTS (SELECT 1 FROM album_artists WHERE artist_id = artists.id);
         DELETE FROM pictures
           WHERE id IN (SELECT picture_id FROM candidate_pictures)
             AND NOT EXISTS (SELECT 1 FROM albums WHERE picture_id = pictures.id)
             AND NOT EXISTS (SELECT 1 FROM tracks WHERE picture_id = pictures.id);
         DROP TABLE temp.candidate_pictures;
         DROP TABLE temp.candidate_artists;
         DROP TABLE temp.expired_tracks;",
    )
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(count)
}
