use std::collections::HashMap;

use serde::Serialize;
use sqlx::{Acquire, FromRow, Row, Sqlite, SqliteConnection};
use uuid::Uuid;

use crate::db::tracks::TrackRes;

#[derive(FromRow, Serialize)]
pub struct Playlist {
    id: String,
    title: String,
    // created_at:
}

#[derive(FromRow, Serialize)]
pub struct PlaylistRes {
    #[sqlx(flatten)]
    #[serde(flatten)]
    playlist: Playlist,
    track_count: i64,
    // #[sqlx(skip)]
}

#[derive(FromRow, Serialize)]
pub struct PlaylistTrack {
    #[sqlx(flatten)]
    #[serde(flatten)]
    track: TrackRes,
    position: i64,
}

#[derive(FromRow, Serialize)]
pub struct PlaylistInfo {
    #[sqlx(flatten)]
    #[serde(flatten)]
    playlist: Playlist,
    #[sqlx(skip)]
    tracks: Vec<PlaylistTrack>,
}

pub async fn create_playlist<'a, A>(acquire: A, title: &str) -> Result<String, sqlx::Error>
where
    A: Acquire<'a, Database = Sqlite>,
{
    let mut tx = acquire.begin().await?;

    let id = create_playlist_exec(title, &mut *tx).await?;

    tx.commit().await?;

    Ok(id)
}

async fn create_playlist_exec(
    title: &str,
    conn: &mut SqliteConnection,
) -> Result<String, sqlx::Error> {
    let id = Uuid::new_v4();

    sqlx::query("INSERT INTO playlists(id, title) VALUES (?, ?)")
        .bind(id.to_string())
        .bind(title)
        .execute(&mut *conn)
        .await?;

    Ok(id.to_string())
}

pub async fn insert_track_into_playlist<'a, A>(
    acquire: A,
    playlist_id: &str,
    track_id: &str,
    after_track: Option<(String, i64)>,
) -> Result<(), sqlx::Error>
where
    A: Acquire<'a, Database = Sqlite>,
{
    let mut tx = acquire.begin().await?;

    insert_track_into_playlist_exec(playlist_id, track_id, after_track, &mut *tx).await?;

    tx.commit().await?;

    Ok(())
}

async fn insert_track_into_playlist_exec(
    playlist_id: &str,
    track_id: &str,
    after_track: Option<(String, i64)>,
    conn: &mut SqliteConnection,
) -> Result<(), sqlx::Error> {
    let new_position: i64;

    if let Some((after_track_id, after_position)) = after_track {
        let next_position: Option<i64> = sqlx::query_scalar(
            r#"
            SELECT MIN(position)
            FROM playlist_tracks
            WHERE playlist_id = ?
              AND position > ?
            "#,
        )
        .bind(playlist_id)
        .bind(after_position)
        .fetch_one(&mut *conn)
        .await?;

        new_position = match next_position {
            Some(next) => {
                if next - after_position <= 1 {
                    return Err(sqlx::Error::Protocol(
                        "Position gap exhausted; rebalance required.".into(),
                    ));
                }

                after_position + (next - after_position) / 2
            }
            None => after_position + 1024,
        };

        let exists: bool = sqlx::query_scalar(
            r#"
            SELECT EXISTS(
                SELECT 1
                FROM playlist_tracks
                WHERE playlist_id = ?
                  AND track_id = ?
                  AND position = ?
            )
            "#,
        )
        .bind(playlist_id)
        .bind(after_track_id)
        .bind(after_position)
        .fetch_one(&mut *conn)
        .await?;

        if !exists {
            return Err(sqlx::Error::RowNotFound);
        }
    } else {
        new_position = sqlx::query_scalar(
            r#"
            SELECT COALESCE(MAX(position) + 1024, 0)
            FROM playlist_tracks
            WHERE playlist_id = ?
            "#,
        )
        .bind(playlist_id)
        .fetch_one(&mut *conn)
        .await?;
    }

    sqlx::query(
        r#"
        INSERT INTO playlist_tracks (
            playlist_id,
            track_id,
            position
        )
        VALUES (?, ?, ?)
        "#,
    )
    .bind(playlist_id)
    .bind(track_id)
    .bind(new_position)
    .execute(&mut *conn)
    .await?;

    Ok(())
}

pub async fn create_playlist_with_track<'a, A>(
    acquire: A,
    title: &str,
    track_id: &str,
) -> Result<String, sqlx::Error>
where
    A: Acquire<'a, Database = Sqlite>,
{
    let mut tx = acquire.begin().await?;

    let playlist_id = create_playlist_exec(title, &mut *tx).await?;
    insert_track_into_playlist_exec(&playlist_id, track_id, None, &mut *tx).await?;

    tx.commit().await?;

    Ok(playlist_id)
}

pub async fn get_playlists<'a, A>(acquire: A) -> Result<Vec<PlaylistRes>, sqlx::Error>
where
    A: Acquire<'a, Database = Sqlite>,
{
    let mut conn = acquire.acquire().await?;

    let playlists: Vec<PlaylistRes> = sqlx::query_as("SELECT p.*, COUNT(pt.playlist_id) AS track_count FROM playlists AS p LEFT JOIN playlist_tracks AS pt ON pt.playlist_id = p.id GROUP BY p.id").fetch_all(&mut *conn).await?;

    Ok(playlists)
}

pub async fn get_playlist_by_id<'a, A>(
    acquire: A,
    playlist_id: &str,
) -> Result<Option<PlaylistInfo>, sqlx::Error>
where
    A: Acquire<'a, Database = Sqlite>,
{
    let mut conn = acquire.acquire().await?;

    let playlist: Option<PlaylistInfo> = sqlx::query_as("SELECT * FROM playlists WHERE id = ?")
        .bind(playlist_id)
        .fetch_optional(&mut *conn)
        .await?;

    let Some(mut playlist) = playlist else {
        return Ok(None);
    };

    let mut tracks: Vec<PlaylistTrack> = sqlx::query_as(
        "SELECT t.*, al.title AS album, pt.position AS position \
         FROM playlist_tracks AS pt \
         JOIN tracks AS t ON t.id = pt.track_id \
         LEFT JOIN albums AS al ON t.album_id = al.id \
         WHERE pt.playlist_id = ? AND t.deleted_at IS NULL \
         ORDER BY pt.position",
    )
    .bind(playlist_id)
    .fetch_all(&mut *conn)
    .await?;

    let artist_rows = sqlx::query(
        "SELECT DISTINCT ta.track_id, ar.id, ar.artist_name \
         FROM playlist_tracks AS pt \
         JOIN tracks AS t ON t.id = pt.track_id \
         JOIN track_artists AS ta ON ta.track_id = pt.track_id \
         JOIN artists AS ar ON ar.id = ta.artist_id \
         WHERE pt.playlist_id = ? AND t.deleted_at IS NULL AND ar.deleted_at IS NULL \
         ORDER BY ar.artist_name, ar.id",
    )
    .bind(playlist_id)
    .fetch_all(&mut *conn)
    .await?;

    let mut artists_by_track: HashMap<String, Vec<(String, String)>> = HashMap::new();
    for row in artist_rows {
        let track_id: String = row.get(0);
        artists_by_track
            .entry(track_id)
            .or_default()
            .push((row.get(1), row.get(2)));
    }

    for track in &mut tracks {
        if let Some(artists) = artists_by_track.get(track.track.id()) {
            track.track.set_artists(artists.clone());
        }
    }

    playlist.tracks = tracks;

    Ok(Some(playlist))
}

pub async fn remove_track_from_playlist<'a, A>(
    acquire: A,
    playlist_id: &str,
    track_id: &str,
    position: i64,
) -> Result<(), sqlx::Error>
where
    A: Acquire<'a, Database = Sqlite>,
{
    let mut conn = acquire.acquire().await?;

    sqlx::query(
        "DELETE FROM playlist_tracks WHERE playlist_id = ? AND track_id = ? AND position = ?",
    )
    .bind(playlist_id)
    .bind(track_id)
    .bind(position)
    .execute(&mut *conn)
    .await?;

    Ok(())
}

pub async fn move_playlist_track<'a, A>(
    acquire: A,
    playlist_id: &str,
    source: (i64, &str),
    target: (i64, &str),
) -> Result<(), sqlx::Error>
where
    A: Acquire<'a, Database = Sqlite>,
{
    let mut tx = acquire.begin().await?;
    let (first, last) = if source.0 <= target.0 {
        (source, target)
    } else {
        (target, source)
    };
    let rows: Vec<(i64, String)> = sqlx::query_as(
        "SELECT pt.position, pt.track_id FROM playlist_tracks pt \
         JOIN tracks t ON t.id = pt.track_id \
         WHERE pt.playlist_id = ? AND pt.position BETWEEN ? AND ? \
         AND t.deleted_at IS NULL ORDER BY pt.position",
    )
    .bind(playlist_id)
    .bind(first.0)
    .bind(last.0)
    .fetch_all(&mut *tx)
    .await?;

    fn entry((position, id): &(i64, String)) -> (i64, &str) {
        (*position, id.as_str())
    }
    if rows.first().map(entry) != Some(first) || rows.last().map(entry) != Some(last) {
        return Err(sqlx::Error::RowNotFound);
    }

    // Keep the unique position slots fixed, including gaps occupied by hidden tracks.
    let mut ids: Vec<_> = rows.iter().map(|(_, id)| id).collect();
    if source.0 < target.0 {
        ids.rotate_left(1);
    } else {
        ids.rotate_right(1);
    }
    for ((position, old_id), id) in rows.iter().zip(ids) {
        if id == old_id {
            continue;
        }
        sqlx::query(
            "UPDATE playlist_tracks SET track_id = ? WHERE playlist_id = ? AND position = ?",
        )
        .bind(id)
        .bind(playlist_id)
        .bind(*position)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await
}

pub async fn update_playlist_info<'a, A>(
    acquire: A,
    playlist_id: &str,
    playlist_title: &str,
) -> Result<String, sqlx::Error>
where
    A: Acquire<'a, Database = Sqlite>,
{
    let mut conn = acquire.acquire().await?;

    let result = sqlx::query("UPDATE playlists SET title = ? WHERE id = ?")
        .bind(playlist_title)
        .bind(playlist_id)
        .execute(&mut *conn)
        .await?;

    if result.rows_affected() == 0 {
        return Err(sqlx::Error::RowNotFound);
    }
    Ok(playlist_id.to_string())
}

pub async fn delete_playlist<'a, A>(acquire: A, playlist_id: &str) -> Result<String, sqlx::Error>
where
    A: Acquire<'a, Database = Sqlite>,
{
    let mut conn = acquire.acquire().await?;

    let result = sqlx::query("DELETE FROM playlists WHERE id = ?")
        .bind(playlist_id)
        .execute(&mut *conn)
        .await?;

    if result.rows_affected() == 0 {
        return Err(sqlx::Error::RowNotFound);
    }
    Ok(playlist_id.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::sqlite::SqlitePoolOptions;

    async fn playlist_pool() -> sqlx::SqlitePool {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .unwrap();
        crate::db::run_migrations(&pool).await.unwrap();
        sqlx::raw_sql(
            "INSERT INTO playlists (id, title) VALUES ('p', 'Songs'), ('q', 'Other');
             INSERT INTO tracks (id, filepath, title, checksum, deleted_at) VALUES
               ('a','a','A','a',NULL), ('b','b','B','b',NULL),
               ('c','c','C','c',NULL), ('x','x','Hidden','x',1);
             INSERT INTO playlist_tracks VALUES
               ('p','a',0), ('p','x',5), ('p','b',10), ('p','a',20), ('p','c',30),
               ('q','c',0);",
        )
        .execute(&pool)
        .await
        .unwrap();
        pool
    }

    async fn order(pool: &sqlx::SqlitePool) -> Vec<String> {
        sqlx::query_scalar(
            "SELECT track_id FROM playlist_tracks WHERE playlist_id = 'p' ORDER BY position",
        )
        .fetch_all(pool)
        .await
        .unwrap()
    }

    #[tokio::test]
    async fn move_preserves_duplicates_and_hidden_slots() {
        let pool = playlist_pool().await;
        move_playlist_track(&pool, "p", (0, "a"), (30, "c"))
            .await
            .unwrap();
        assert_eq!(order(&pool).await, ["b", "x", "a", "c", "a"]);
        move_playlist_track(&pool, "p", (30, "a"), (20, "c"))
            .await
            .unwrap();
        assert_eq!(order(&pool).await, ["b", "x", "a", "a", "c"]);
        move_playlist_track(&pool, "p", (10, "a"), (10, "a"))
            .await
            .unwrap();
        assert_eq!(order(&pool).await, ["b", "x", "a", "a", "c"]);
    }

    #[tokio::test]
    async fn stale_or_failed_moves_leave_order_intact() {
        let pool = playlist_pool().await;
        for (source, target) in [
            ((0, "b"), (30, "c")),
            ((0, "a"), (30, "b")),
            ((0, "a"), (5, "x")),
            ((0, "a"), (40, "c")),
        ] {
            assert!(matches!(
                move_playlist_track(&pool, "p", source, target).await,
                Err(sqlx::Error::RowNotFound)
            ));
        }
        sqlx::query(
            "CREATE TRIGGER fail_second_update BEFORE UPDATE ON playlist_tracks
             WHEN OLD.position = 10 BEGIN SELECT RAISE(ABORT, 'test'); END",
        )
        .execute(&pool)
        .await
        .unwrap();
        assert!(move_playlist_track(&pool, "p", (0, "a"), (30, "c"))
            .await
            .is_err());
        assert_eq!(order(&pool).await, ["a", "x", "b", "a", "c"]);
    }

    #[tokio::test]
    async fn deleting_playlist_preserves_library_and_other_playlists() {
        let pool = playlist_pool().await;
        update_playlist_info(&pool, "p", "Road trip").await.unwrap();
        let playlist = get_playlist_by_id(&pool, "p").await.unwrap().unwrap();
        assert_eq!(playlist.playlist.title, "Road trip");
        delete_playlist(&pool, "p").await.unwrap();
        assert!(order(&pool).await.is_empty());
        assert!(delete_playlist(&pool, "p").await.is_err());
        assert!(update_playlist_info(&pool, "p", "Gone").await.is_err());
        assert_eq!(
            get_playlist_by_id(&pool, "q")
                .await
                .unwrap()
                .unwrap()
                .tracks
                .len(),
            1
        );
        let count: i64 = sqlx::query_scalar("SELECT count(*) FROM tracks")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(count, 4);
    }

    #[tokio::test]
    async fn playlist_json_includes_position() {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .unwrap();

        for stmt in [
            "CREATE TABLE playlists (id TEXT PRIMARY KEY, title TEXT NOT NULL)",
            "CREATE TABLE albums (id TEXT PRIMARY KEY, title TEXT NOT NULL)",
            "CREATE TABLE tracks (id TEXT PRIMARY KEY, isrc TEXT, filepath TEXT NOT NULL, title TEXT NOT NULL, duration INTEGER NOT NULL, rating TEXT, album_id TEXT, picture_id TEXT, instrumental INTEGER NOT NULL, track_number INTEGER, disc_number INTEGER, checksum TEXT NOT NULL, deleted_at INTEGER)",
            "CREATE TABLE artists (id TEXT PRIMARY KEY, artist_name TEXT NOT NULL, deleted_at INTEGER)",
            "CREATE TABLE track_artists (track_id TEXT NOT NULL, artist_id TEXT NOT NULL)",
            "CREATE TABLE playlist_tracks (playlist_id TEXT NOT NULL, track_id TEXT NOT NULL, position INTEGER NOT NULL)",
        ] {
            sqlx::query(stmt).execute(&pool).await.unwrap();
        }

        sqlx::query("INSERT INTO playlists (id, title) VALUES ('p1', 'My Playlist')")
            .execute(&pool)
            .await
            .unwrap();
        sqlx::query("INSERT INTO albums (id, title) VALUES ('al1', 'Album')")
            .execute(&pool)
            .await
            .unwrap();
        sqlx::query("INSERT INTO tracks (id, filepath, title, duration, instrumental, checksum, album_id) VALUES ('t1', '/a.flac', 'Song', 120, 0, 'x', 'al1')")
            .execute(&pool)
            .await
            .unwrap();
        sqlx::query("INSERT INTO artists (id, artist_name) VALUES ('ar1', 'Artist')")
            .execute(&pool)
            .await
            .unwrap();
        sqlx::query("INSERT INTO track_artists (track_id, artist_id) VALUES ('t1', 'ar1')")
            .execute(&pool)
            .await
            .unwrap();
        sqlx::query("INSERT INTO playlist_tracks (playlist_id, track_id, position) VALUES ('p1', 't1', 1024), ('p1', 't1', 2048)")
            .execute(&pool)
            .await
            .unwrap();

        let playlist = get_playlist_by_id(&pool, "p1").await.unwrap().unwrap();
        let json = serde_json::to_value(&playlist).unwrap();
        println!("{}", serde_json::to_string_pretty(&json).unwrap());
        assert_eq!(json["tracks"][0]["position"], 1024);
        assert_eq!(json["tracks"][1]["position"], 2048);
        assert_eq!(json["tracks"][0]["title"], "Song");
        assert_eq!(json["tracks"][0]["album"], "Album");
        assert_eq!(json["tracks"][0]["artists"][0], "Artist");
        assert_eq!(json["tracks"][0]["artist_ids"][0], "ar1");
    }
}
