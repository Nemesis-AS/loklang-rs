use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::RwLock,
    time::Duration,
};

use actix_web::{
    http::StatusCode,
    web::{self, Data},
    HttpResponse,
};
use serde::{Deserialize, Serialize};
use tokio::{
    sync::{mpsc, oneshot, watch},
    task::JoinHandle,
};
use uuid::Uuid;

use crate::{
    db::DbPool, error::ApiError, maintenance, routes::Admin, scanner::watcher::LibraryWatcher,
    startup::StartupConfig,
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    root: String,
    rescan_hours: i64,
    retention_hours: i64,
}

#[derive(Clone, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct LibraryConfig {
    pub root: String,
    rescan_hours: i64,
    retention_hours: i64,
    revision: i64,
    #[serde(skip)]
    root_pending: bool,
}

fn readable_directory(path: &Path) -> io::Result<PathBuf> {
    if !path.is_absolute() {
        return Err(io::Error::other("Expected an absolute directory"));
    }
    let path = path.canonicalize()?;
    fs::read_dir(&path)?.next().transpose()?;
    Ok(path)
}

async fn validate_root(root: String) -> Result<String, ApiError> {
    tokio::task::spawn_blocking(move || {
        readable_directory(Path::new(&root))
            .ok()
            .and_then(|path| path.into_os_string().into_string().ok())
            .ok_or_else(|| {
                ApiError::bad_request("Enter an absolute music folder that Loklang can read.")
            })
    })
    .await
    .map_err(ApiError::internal)?
}

impl Settings {
    async fn validate(self) -> Result<Self, ApiError> {
        if !(1..=8760).contains(&self.rescan_hours) || !(1..=8760).contains(&self.retention_hours) {
            return Err(ApiError::bad_request(
                "Rescan and retention must each be between 1 and 8760 hours.",
            ));
        }
        Ok(Self {
            root: validate_root(self.root).await?,
            ..self
        })
    }
}

pub async fn load(pool: &DbPool) -> Result<Option<LibraryConfig>, ApiError> {
    Ok(sqlx::query_as("SELECT * FROM library_config WHERE id = 1")
        .fetch_optional(pool)
        .await?)
}

pub async fn insert(pool: &DbPool, settings: Settings) -> Result<LibraryConfig, ApiError> {
    let settings = settings.validate().await?;
    sqlx::query_as(
        "INSERT INTO library_config (id, root, rescan_hours, retention_hours, revision, root_pending)
         VALUES (1, ?, ?, ?, 1, EXISTS(SELECT 1 FROM tracks WHERE deleted_at IS NULL)) ON CONFLICT(id) DO NOTHING RETURNING *",
    )
    .bind(settings.root)
    .bind(settings.rescan_hours)
    .bind(settings.retention_hours)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| {
        ApiError::conflict("Library setup is complete. Use Save and restart to change settings.")
    })
}

pub async fn replace(
    pool: &DbPool,
    settings: Settings,
    revision: i64,
) -> Result<LibraryConfig, ApiError> {
    let settings = settings.validate().await?;
    sqlx::query_as(
        "UPDATE library_config SET root_pending = root_pending OR root <> ?, root = ?, rescan_hours = ?,
         retention_hours = ?, revision = revision + 1 WHERE id = 1 AND revision = ? RETURNING *",
    )
    .bind(&settings.root)
    .bind(&settings.root)
    .bind(settings.rescan_hours)
    .bind(settings.retention_hours)
    .bind(revision)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| ApiError::conflict("Settings changed. Reload the page and try again."))
}

#[derive(Clone, Copy, Serialize)]
#[serde(tag = "status", rename_all = "lowercase")]
pub enum ScanStatus {
    Pending,
    Scanning,
    Ready,
    Failed { message: &'static str },
}

#[derive(Clone, Copy, Serialize)]
#[serde(tag = "status", rename_all = "lowercase")]
pub enum RestartStatus {
    Pending,
    Succeeded,
    Failed { message: &'static str },
}

pub enum Command {
    Initialize(Settings, oneshot::Sender<Result<LibraryConfig, ApiError>>),
    Restart {
        id: Uuid,
        settings: Settings,
        revision: i64,
    },
}

struct State {
    config: Option<LibraryConfig>,
    scan: ScanStatus,
    restart: Option<(Uuid, RestartStatus)>,
}

pub struct Library {
    state: RwLock<State>,
    commands: mpsc::Sender<Command>,
}

impl Library {
    pub fn new(config: Option<LibraryConfig>, commands: mpsc::Sender<Command>) -> Self {
        Self {
            state: RwLock::new(State {
                config,
                scan: ScanStatus::Pending,
                restart: None,
            }),
            commands,
        }
    }

    pub fn configured(&self) -> bool {
        self.state.read().unwrap().config.is_some()
    }

    pub fn root(&self) -> Option<String> {
        self.state
            .read()
            .unwrap()
            .config
            .as_ref()
            .map(|config| config.root.clone())
    }

    pub fn requires_reconciliation(&self) -> bool {
        self.state
            .read()
            .unwrap()
            .config
            .as_ref()
            .is_some_and(|config| config.root_pending)
    }

    pub fn config(&self) -> Option<LibraryConfig> {
        self.state.read().unwrap().config.clone()
    }

    pub fn scan_status(&self, status: ScanStatus) {
        self.state.write().unwrap().scan = status;
    }

    fn ready(&self) {
        let mut state = self.state.write().unwrap();
        if let Some(config) = &mut state.config {
            config.root_pending = false;
        }
        state.scan = ScanStatus::Ready;
    }

    pub fn complete_restart(&self, id: Uuid, status: RestartStatus) {
        self.state.write().unwrap().restart = Some((id, status));
    }

    pub fn start(&self, config: LibraryConfig, pool: DbPool, library: Data<Self>) -> Worker {
        {
            let mut state = self.state.write().unwrap();
            state.config = Some(config.clone());
            state.scan = ScanStatus::Scanning;
        }
        let (stop, stopped) = watch::channel(false);
        let (ready, first_scan) = watch::channel(false);
        let watcher_stop = stopped.clone();
        let watcher = LibraryWatcher::create(&config.root, pool.clone());
        let task = tokio::spawn(async move {
            let scan = maintenance::run(config, pool, library, stopped, ready);
            tokio::join!(watcher.run(watcher_stop, first_scan), scan);
        });
        Worker { stop, task }
    }
}

pub struct Worker {
    stop: watch::Sender<bool>,
    task: JoinHandle<()>,
}

impl Worker {
    pub async fn stop(self) {
        let _ = self.stop.send(true);
        if let Err(error) = self.task.await {
            eprintln!("[library] Worker stopped unexpectedly: {error}");
        }
    }
}

impl LibraryConfig {
    pub fn rescan_interval(&self) -> Duration {
        Duration::from_secs(self.rescan_hours as u64 * 3600)
    }

    pub fn retention(&self) -> Duration {
        Duration::from_secs(self.retention_hours as u64 * 3600)
    }

    pub async fn mark_ready(&self, pool: &DbPool, library: &Library) -> Result<(), sqlx::Error> {
        if self.root_pending && library.requires_reconciliation() {
            sqlx::query("UPDATE library_config SET root_pending = 0 WHERE id = 1 AND revision = ?")
                .bind(self.revision)
                .execute(pool)
                .await?;
        }
        library.ready();
        Ok(())
    }
}

pub async fn status(library: Data<Library>) -> HttpResponse {
    let scan = library.state.read().unwrap().scan;
    HttpResponse::Ok().json(scan)
}

pub async fn get(_: Admin, library: Data<Library>) -> HttpResponse {
    HttpResponse::Ok().json(serde_json::json!({ "config": library.config() }))
}

pub async fn initialize(
    _: Admin,
    library: Data<Library>,
    settings: web::Json<Settings>,
) -> Result<HttpResponse, ApiError> {
    let settings = settings.into_inner().validate().await?;
    let (send, receive) = oneshot::channel();
    library
        .commands
        .send(Command::Initialize(settings, send))
        .await
        .map_err(ApiError::internal)?;
    let config = receive.await.map_err(ApiError::internal)??;
    Ok(HttpResponse::Created().json(serde_json::json!({ "config": config })))
}

#[derive(Deserialize)]
pub struct RestartRequest {
    revision: i64,
    #[serde(flatten)]
    settings: Settings,
}

pub async fn restart(
    _: Admin,
    library: Data<Library>,
    input: web::Json<RestartRequest>,
) -> Result<HttpResponse, ApiError> {
    let RestartRequest { revision, settings } = input.into_inner();
    let settings = settings.validate().await?;
    let id = Uuid::new_v4();
    let permit = library
        .commands
        .try_reserve()
        .map_err(|_| ApiError::conflict("Another request is in progress. Try again shortly."))?;
    let mut state = library.state.write().unwrap();
    if matches!(state.restart, Some((_, RestartStatus::Pending))) {
        return Err(ApiError::conflict("A restart is already in progress."));
    }
    if state.config.as_ref().map(|config| config.revision) != Some(revision) {
        return Err(ApiError::conflict(
            "Settings changed. Reload the page and try again.",
        ));
    }
    state.restart = Some((id, RestartStatus::Pending));
    permit.send(Command::Restart {
        id,
        settings,
        revision,
    });
    Ok(HttpResponse::Accepted().json(serde_json::json!({ "id": id })))
}

pub async fn restart_status(
    _: Admin,
    library: Data<Library>,
    id: web::Path<Uuid>,
) -> Result<HttpResponse, ApiError> {
    let restart = library.state.read().unwrap().restart;
    let (_, status) = restart
        .filter(|(operation, _)| operation == id.as_ref())
        .ok_or_else(|| {
            ApiError::new(
                StatusCode::NOT_FOUND,
                "unknown_restart",
                "This restart is no longer available.",
            )
        })?;
    Ok(HttpResponse::Ok().json(status))
}

#[derive(Deserialize)]
pub struct FolderQuery {
    path: Option<PathBuf>,
}

#[derive(Serialize)]
struct Folder {
    name: String,
    path: PathBuf,
}

fn folder(path: PathBuf) -> Option<Folder> {
    let name = path
        .file_name()
        .unwrap_or(path.as_os_str())
        .to_str()?
        .to_string();
    path.to_str()?;
    Some(Folder { name, path })
}

fn list_folders(
    roots: &[PathBuf],
    requested: Option<PathBuf>,
) -> Result<serde_json::Value, ApiError> {
    let roots: Vec<_> = roots
        .iter()
        .filter_map(|root| readable_directory(root).ok())
        .collect();
    let Some(requested) = requested else {
        let folders: Vec<_> = roots.into_iter().filter_map(folder).collect();
        return Ok(serde_json::json!({ "folders": folders, "parent": null }));
    };
    let path = readable_directory(&requested)
        .map_err(|_| ApiError::bad_request("Loklang cannot read that folder."))?;
    if !roots.iter().any(|root| path.starts_with(root)) {
        return Err(ApiError::forbidden(
            "That folder is outside the configured browse roots.",
        ));
    }
    let mut folders: Vec<_> = fs::read_dir(&path)
        .map_err(|_| ApiError::bad_request("Loklang cannot read that folder."))?
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .filter_map(|entry| folder(entry.path()))
        .collect();
    folders.sort_by(|left, right| left.name.cmp(&right.name));
    let parent = path
        .parent()
        .filter(|parent| roots.iter().any(|root| parent.starts_with(root)));
    Ok(serde_json::json!({ "folders": folders, "parent": parent }))
}

pub async fn folders(
    _: Admin,
    config: Data<StartupConfig>,
    query: web::Query<FolderQuery>,
) -> Result<HttpResponse, ApiError> {
    let folders = tokio::task::spawn_blocking(move || {
        list_folders(&config.browse_roots, query.into_inner().path)
    })
    .await
    .map_err(ApiError::internal)??;
    Ok(HttpResponse::Ok().json(folders))
}

#[tokio::test]
async fn initial_configuration_gates_existing_tracks_until_reconciled() {
    for existing in [false, true] {
        let pool = sqlx::sqlite::SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .unwrap();
        crate::db::run_migrations(&pool).await.unwrap();
        if existing {
            sqlx::query("INSERT INTO tracks(id,filepath,title,checksum) VALUES('a','old','a','x')")
                .execute(&pool)
                .await
                .unwrap();
        }
        let config = insert(
            &pool,
            Settings {
                root: std::env::temp_dir().to_str().unwrap().to_owned(),
                rescan_hours: 1,
                retention_hours: 1,
            },
        )
        .await
        .unwrap();
        let library = Library::new(load(&pool).await.unwrap(), mpsc::channel(1).0);
        assert_eq!(library.requires_reconciliation(), existing);
        config.mark_ready(&pool, &library).await.unwrap();
        assert!(!library.requires_reconciliation());
        assert!(!load(&pool).await.unwrap().unwrap().root_pending);
    }
}
