use std::{fs, io::ErrorKind, path::PathBuf, time::Duration};

use notify::{RecursiveMode, Watcher};
use tokio::sync::mpsc;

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

    pub async fn run(mut self) {
        loop {
            if let Err(err) = self.watch().await {
                eprintln!("[watcher] {err}. Retrying in one minute");
            }
            tokio::time::sleep(Duration::from_secs(60)).await;
        }
    }

    async fn watch(&mut self) -> notify::Result<()> {
        let (tx, mut event_rx) = mpsc::channel(100);

        let mut watcher = notify::recommended_watcher(move |event| {
            let _ = tx.blocking_send(event);
        })?;

        watcher.watch(&self.root_dir, RecursiveMode::Recursive)?;

        loop {
            tokio::select! {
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

                item = self.rx.recv() => {
                    match item {
                        Some(path) => {
                            if let Err(err) = self.handle_event(path).await { eprintln!("[watcher] {err}"); }
                        }
                        None => break,
                    }
                }
            }
        }
        Ok(())
    }

    async fn handle_event(self: &Self, path_str: String) -> Result<(), ScanError> {
        println!("Handling Path: {}", path_str);

        match fs::metadata(&path_str) {
            Ok(meta) => {
                if meta.is_dir() {
                    scan_dir(&path_str, &self.pool).await?;
                } else if meta.is_file() {
                    scan_file(&path_str, &self.pool).await?;
                } else {
                    println!("[warning] Unknown file type encountered: {}", path_str);
                }
            }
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
