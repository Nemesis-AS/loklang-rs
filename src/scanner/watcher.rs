use std::{fs, io::ErrorKind, path::PathBuf, time::Duration};

use notify::{RecursiveMode, Watcher};
use tokio::sync::{mpsc, watch};

use crate::{
    db::DbPool,
    scanner::{scan_dir, scan_file, soft_delete_track, ScanError},
    utils::DebounceQueue,
};

pub struct LibraryWatcher {
    root_dir: PathBuf,
    pool: DbPool,
    queue: DebounceQueue,
    rx: mpsc::UnboundedReceiver<String>,
}

impl LibraryWatcher {
    pub fn create(path: &str, pool: DbPool) -> Self {
        let (queue, rx) = DebounceQueue::new(Duration::from_millis(500));

        Self {
            root_dir: PathBuf::from(path),
            pool,
            queue,
            rx,
        }
    }

    pub async fn run(
        mut self,
        mut stop: watch::Receiver<bool>,
        mut initial_scan: watch::Receiver<bool>,
    ) {
        while !*stop.borrow() {
            if let Err(err) = self.watch(&mut stop, &mut initial_scan).await {
                eprintln!("[watcher] {err}. Retrying in one minute");
            }
            if *stop.borrow() {
                break;
            }
            tokio::select! {
                _ = stop.changed() => break,
                _ = tokio::time::sleep(Duration::from_secs(60)) => {}
            }
        }
    }

    async fn watch(
        &mut self,
        stop: &mut watch::Receiver<bool>,
        initial_scan: &mut watch::Receiver<bool>,
    ) -> notify::Result<()> {
        let (tx, mut event_rx) = mpsc::unbounded_channel();

        let mut watcher = notify::recommended_watcher(move |event| {
            let _ = tx.send(event);
        })?;

        watcher.watch(&self.root_dir, RecursiveMode::Recursive)?;

        loop {
            let reconciled = *initial_scan.borrow();
            tokio::select! {
                _ = stop.changed() => break,
                result = initial_scan.changed(), if !reconciled => {
                    if result.is_err() {
                        break;
                    }
                }
                event = event_rx.recv() => {
                    match event {
                        Some(Ok(event)) => {
                            println!("Event Received: {:?}", event);

                            for path in event.paths {
                                let _ = self.queue.push(
                                    path.to_string_lossy().into_owned()
                                );
                            }
                        }
                        Some(Err(err)) => {
                            println!("Watcher Error: {}", err);
                        }
                        None => break,
                    }
                }

                item = self.rx.recv(), if reconciled => {
                    match item {
                        Some(path) => {
                            if let Err(err) = self.handle_event(path, stop).await {
                                if !*stop.borrow() {
                                    eprintln!("[watcher] {err}");
                                }
                            }
                        }
                        None => break,
                    }
                }
            }
        }
        Ok(())
    }

    async fn handle_event(
        &self,
        path_str: String,
        stop: &watch::Receiver<bool>,
    ) -> Result<(), ScanError> {
        println!("Handling Path: {}", path_str);
        let path = PathBuf::from(&path_str);
        if !path.starts_with(&self.root_dir) {
            return Ok(());
        }
        match fs::canonicalize(&path) {
            Ok(path) if path.starts_with(&self.root_dir) => {
                let meta = fs::metadata(&path)?;
                if meta.is_dir() {
                    let path = path
                        .to_str()
                        .ok_or_else(|| std::io::Error::other("Invalid folder path"))?;
                    scan_dir(path, &self.pool, stop).await?;
                } else if meta.is_file() {
                    scan_file(path, &self.pool).await?;
                }
            }
            Ok(_) => {}
            Err(e) if e.kind() == ErrorKind::NotFound => {
                soft_delete_track(&path_str, &self.pool).await?;
            }
            Err(e) => println!(
                "[error] An error occurred while reading file: {}\n{}",
                path_str, e
            ),
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::sqlite::SqlitePoolOptions;

    #[tokio::test]
    async fn stopped_watcher_exits_without_waiting_for_retry() {
        let pool = SqlitePoolOptions::new()
            .connect_lazy("sqlite::memory:")
            .unwrap();
        let watcher =
            LibraryWatcher::create(concat!(env!("CARGO_MANIFEST_DIR"), "/migrations"), pool);
        let (stop, stopped) = watch::channel(false);
        let (_ready, initial_scan) = watch::channel(false);
        let running = watcher.run(stopped, initial_scan);
        tokio::pin!(running);
        tokio::select! {
            biased;
            _ = &mut running => panic!("Watcher stopped before cancellation"),
            _ = std::future::ready(()) => {}
        }
        stop.send(true).unwrap();
        tokio::time::timeout(Duration::from_secs(2), running)
            .await
            .expect("Watcher should stop without entering its retry delay");
    }
}
