use actix_web::web::Data;
use std::time::Duration;
use time::OffsetDateTime;
use tokio::sync::watch;
use tokio::time::{sleep_until, Instant};

use crate::{
    db::{app_state, cleanup, DbPool},
    library::{Library, LibraryConfig, ScanStatus},
    scanner::{self, ScanError},
};

#[cfg(test)]
const LIBRARY_RESCAN_INTERVAL: Duration = Duration::from_secs(24 * 60 * 60);
#[cfg(test)]
const DELETED_TRACK_RETENTION: Duration = Duration::from_secs(24 * 60 * 60);
const CLEANUP_INTERVAL: Duration = Duration::from_secs(60 * 60);
const SCAN_RETRY: Duration = Duration::from_secs(60 * 60);

fn now() -> i64 {
    OffsetDateTime::now_utc().unix_timestamp()
}

fn remaining(last: Option<i64>, current: i64, interval: Duration) -> Duration {
    let Some(last) = last else {
        return Duration::ZERO;
    };
    interval.saturating_sub(Duration::from_secs(
        current.saturating_sub(last).max(0) as u64
    ))
}

async fn rescan(
    root: &str,
    pool: &DbPool,
    force: bool,
    interval: Duration,
    stop: Option<&watch::Receiver<bool>>,
) -> Result<Duration, ScanError> {
    if !force {
        let wait = remaining(app_state::last_library_rescan(pool).await?, now(), interval);
        if !wait.is_zero() {
            return Ok(wait);
        }
    }
    let (files, missing) = scanner::reconcile(root, pool, stop).await?;
    app_state::mark_library_rescanned(pool).await?;
    println!("[maintenance] Checked {files} files, marked {missing} tracks missing");
    Ok(interval)
}

struct Schedule {
    scan_at: Instant,
    cleanup_at: Option<Instant>,
    rescan_interval: Duration,
    retention: Duration,
}

struct ScanRuntime<'a> {
    config: &'a LibraryConfig,
    library: &'a Library,
    ready: &'a watch::Sender<bool>,
    stop: &'a watch::Receiver<bool>,
}

impl Schedule {
    async fn run_due(
        &mut self,
        root: &str,
        pool: &DbPool,
        runtime: Option<ScanRuntime<'_>>,
    ) -> Instant {
        if self.scan_at <= Instant::now() {
            if let Some(runtime) = &runtime {
                runtime.library.scan_status(ScanStatus::Scanning);
            }
            let result = async {
                let wait = rescan(
                    root,
                    pool,
                    self.cleanup_at.is_none(),
                    self.rescan_interval,
                    runtime.as_ref().map(|runtime| runtime.stop),
                )
                .await?;
                if let Some(runtime) = &runtime {
                    runtime.config.mark_ready(pool, runtime.library).await?;
                    let _ = runtime.ready.send(true);
                }
                Ok::<_, ScanError>(wait)
            }
            .await;
            if runtime
                .as_ref()
                .is_some_and(|runtime| *runtime.stop.borrow())
            {
                return Instant::now();
            }
            match result {
                Ok(wait) => {
                    self.scan_at = Instant::now() + wait;
                    self.cleanup_at.get_or_insert_with(Instant::now);
                }
                Err(err) => {
                    eprintln!("[maintenance] Rescan failed: {err}");
                    self.scan_at = Instant::now() + SCAN_RETRY;
                    if let Some(runtime) = runtime {
                        runtime.library.scan_status(ScanStatus::Failed {
                            message: "The library scan failed. Check the music folder and the server log. Loklang will retry.",
                        });
                    }
                }
            }
        }
        // A missing cleanup deadline means startup reconciliation is still pending.
        let Some(cleanup_at) = &mut self.cleanup_at else {
            return self.scan_at;
        };
        if *cleanup_at <= Instant::now() {
            let cutoff = now() - self.retention.as_secs() as i64;
            match cleanup::purge_expired(pool, cutoff).await {
                Ok(count) => println!("[maintenance] Purged {count} expired tracks"),
                Err(err) => eprintln!("[maintenance] Cleanup failed: {err}"),
            }
            *cleanup_at = Instant::now() + CLEANUP_INTERVAL;
        }
        self.scan_at.min(*cleanup_at)
    }
}

pub async fn run(
    config: LibraryConfig,
    pool: DbPool,
    library: Data<Library>,
    mut stop: watch::Receiver<bool>,
    ready: watch::Sender<bool>,
) {
    let mut schedule = Schedule {
        scan_at: Instant::now(),
        cleanup_at: None,
        rescan_interval: config.rescan_interval(),
        retention: config.retention(),
    };
    while !*stop.borrow() {
        let next = schedule
            .run_due(
                &config.root,
                &pool,
                Some(ScanRuntime {
                    config: &config,
                    library: &library,
                    ready: &ready,
                    stop: &stop,
                }),
            )
            .await;
        tokio::select! {
            _ = stop.changed() => break,
            _ = sleep_until(next) => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{run_migrations, tracks};
    use sqlx::sqlite::SqlitePoolOptions;
    use std::fs;

    async fn database() -> DbPool {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .unwrap();
        run_migrations(&pool).await.unwrap();
        pool
    }

    #[tokio::test]
    async fn cleanup_waits_for_startup_and_repeats_hourly() -> Result<(), ScanError> {
        let pool = database().await;
        let dir = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        let root = dir.to_str().unwrap();
        let mut schedule = Schedule {
            scan_at: Instant::now(),
            cleanup_at: None,
            rescan_interval: LIBRARY_RESCAN_INTERVAL,
            retention: DELETED_TRACK_RETENTION,
        };
        app_state::mark_library_rescanned(&pool).await?;
        let insert = "INSERT INTO tracks(id, filepath, title, checksum, deleted_at) VALUES('id','missing','test','x',1)";
        sqlx::query(insert).execute(&pool).await?;
        let start = Instant::now();
        let retry = schedule.run_due(root, &pool, None).await;
        assert!(retry >= start + Duration::from_secs(3600));
        assert!(schedule.cleanup_at.is_none());
        let count = || sqlx::query_scalar::<_, i64>("SELECT count(*) FROM tracks").fetch_one(&pool);
        assert_eq!(count().await?, 1);

        fs::create_dir(&dir)?;
        schedule.scan_at = Instant::now();
        let start = Instant::now();
        let next = schedule.run_due(root, &pool, None).await;
        assert_eq!(count().await?, 0);
        assert_eq!(Some(next), schedule.cleanup_at);
        assert!(next >= start + Duration::from_secs(3600));
        assert!(schedule.scan_at >= start + Duration::from_secs(86400));
        sqlx::query(insert).execute(&pool).await?;
        schedule.run_due(root, &pool, None).await;
        assert_eq!(count().await?, 1);
        schedule.cleanup_at = Some(Instant::now());
        schedule.run_due(root, &pool, None).await;
        assert_eq!(count().await?, 0);
        fs::remove_dir(dir)?;
        Ok(())
    }

    #[test]
    fn schedule_uses_last_completion() {
        assert_eq!(
            remaining(None, 100, LIBRARY_RESCAN_INTERVAL),
            Duration::ZERO
        );
        assert_eq!(
            remaining(Some(100), 100, LIBRARY_RESCAN_INTERVAL),
            LIBRARY_RESCAN_INTERVAL
        );
        assert_eq!(
            remaining(Some(100), 86499, LIBRARY_RESCAN_INTERVAL),
            Duration::from_secs(1)
        );
        assert_eq!(
            remaining(Some(100), 86500, LIBRARY_RESCAN_INTERVAL),
            Duration::ZERO
        );
        assert_eq!(
            remaining(Some(100), 86501, LIBRARY_RESCAN_INTERVAL),
            Duration::ZERO
        );
    }

    #[tokio::test]
    async fn startup_reconciles_moves_and_preserves_first_deletion() -> Result<(), ScanError> {
        let pool = database().await;
        let dir = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        let root = dir.to_str().unwrap();
        assert_eq!(app_state::last_library_rescan(&pool).await?, None);
        assert!(rescan(root, &pool, true, LIBRARY_RESCAN_INTERVAL, None)
            .await
            .is_err());
        assert_eq!(app_state::last_library_rescan(&pool).await?, None);
        fs::create_dir(&dir)?;
        let old = dir.join("before.mp3");
        let new = dir.join("after.mp3");
        // Empty MPEG frames for a metadata-only fixture.
        let mut frame = [0u8; 417];
        frame[..4].copy_from_slice(&[0xff, 0xfb, 0x90, 0x00]);
        fs::write(&old, frame.repeat(10))?;
        fs::write(dir.join("broken.flac"), b"invalid")?;
        rescan(root, &pool, true, LIBRARY_RESCAN_INTERVAL, None).await?;
        let id: String = sqlx::query_scalar("SELECT id FROM tracks")
            .fetch_one(&pool)
            .await?;
        assert!(app_state::last_library_rescan(&pool).await?.is_some());
        fs::rename(&old, &new)?;
        rescan(root, &pool, false, LIBRARY_RESCAN_INTERVAL, None).await?;
        let path: String = sqlx::query_scalar("SELECT filepath FROM tracks")
            .fetch_one(&pool)
            .await?;
        assert_eq!(path, old.to_str().unwrap());
        rescan(root, &pool, true, LIBRARY_RESCAN_INTERVAL, None).await?;
        let moved: (String, String) =
            sqlx::query_as("SELECT id, filepath FROM tracks WHERE deleted_at IS NULL")
                .fetch_one(&pool)
                .await?;
        assert_eq!(moved, (id, new.to_str().unwrap().to_owned()));
        fs::remove_file(&new)?;
        sqlx::query("UPDATE app_state SET value = '1'")
            .execute(&pool)
            .await?;
        rescan(root, &pool, false, LIBRARY_RESCAN_INTERVAL, None).await?;
        assert!(app_state::last_library_rescan(&pool).await?.unwrap() > 1);
        let deleted: i64 = sqlx::query_scalar("SELECT deleted_at FROM tracks")
            .fetch_one(&pool)
            .await?;
        assert!(deleted > 0);
        sqlx::query("UPDATE tracks SET deleted_at = 1")
            .execute(&pool)
            .await?;
        let mut conn = pool.acquire().await?;
        assert_eq!(
            tracks::remove_by_filepath(&mut conn, new.to_str().unwrap()).await?,
            0
        );
        drop(conn);
        fs::remove_file(dir.join("broken.flac"))?;
        fs::remove_dir(&dir)?;
        sqlx::query("UPDATE app_state SET value = '2'")
            .execute(&pool)
            .await?;
        assert!(rescan(root, &pool, true, LIBRARY_RESCAN_INTERVAL, None)
            .await
            .is_err());
        assert_eq!(app_state::last_library_rescan(&pool).await?, Some(2));
        Ok(())
    }

    #[tokio::test]
    async fn purge_respects_references_cutoff_and_rollback() -> Result<(), ScanError> {
        let pool = database().await;
        sqlx::raw_sql(
            "
            INSERT INTO pictures(id,image_data,content_hash) VALUES
                ('cover',X'00','1'),('shared',X'01','2'),('unrelated',X'02','3');
            INSERT INTO albums(id,title,norm_name,picture_id) VALUES
                ('old','old','old','cover'), ('keep','keep','keep','shared');
            INSERT INTO artists(id,artist_name,norm_name) VALUES
                ('solo','a','a'), ('band','b','b'), ('guest','c','c');
            INSERT INTO tracks(id,filepath,title,checksum,album_id,picture_id,deleted_at) VALUES
                ('a','a','a','a','old','shared',99),
                ('b','b','b','b','keep',NULL,98),
                ('c','c','c','c','keep',NULL,100),
                ('d','d','d','d',NULL,NULL,101),
                ('e','e','e','e',NULL,NULL,NULL);
            INSERT INTO track_artists VALUES ('a','solo'),('b','guest');
            INSERT INTO album_artists VALUES ('old','band'), ('keep','guest');
            INSERT INTO lyrics(id,track_id,lyric_data) VALUES ('l','a','test');
            INSERT INTO playlists(id,title) VALUES ('p','p');
            INSERT INTO playlist_tracks VALUES ('p','a',1);
            CREATE TRIGGER fail_cleanup BEFORE DELETE ON pictures BEGIN
                SELECT RAISE(ABORT, 'test rollback');
            END;
        ",
        )
        .execute(&pool)
        .await?;
        assert!(cleanup::purge_expired(&pool, 100).await.is_err());
        let count: i64 = sqlx::query_scalar("SELECT count(*) FROM tracks")
            .fetch_one(&pool)
            .await?;
        assert_eq!(count, 5);
        sqlx::query("DROP TRIGGER fail_cleanup")
            .execute(&pool)
            .await?;
        assert_eq!(cleanup::purge_expired(&pool, 100).await?, 2);
        assert_eq!(cleanup::purge_expired(&pool, 100).await?, 0);
        let retained: (String, String, String, String) = sqlx::query_as(
            "SELECT (SELECT group_concat(id) FROM (SELECT id FROM tracks ORDER BY id)),
                    (SELECT group_concat(id) FROM albums),
                    (SELECT group_concat(id) FROM artists),
                    (SELECT group_concat(id) FROM (SELECT id FROM pictures ORDER BY id))",
        )
        .fetch_one(&pool)
        .await?;
        assert_eq!(
            retained,
            (
                "c,d,e".into(),
                "keep".into(),
                "guest".into(),
                "shared,unrelated".into()
            )
        );
        let links: (i64, i64, i64, i64) = sqlx::query_as(
            "SELECT (SELECT count(*) FROM playlists), (SELECT count(*) FROM playlist_tracks),
                    (SELECT count(*) FROM lyrics), (SELECT count(*) FROM track_artists)",
        )
        .fetch_one(&pool)
        .await?;
        assert_eq!(links, (1, 0, 0, 0));
        Ok(())
    }
}
