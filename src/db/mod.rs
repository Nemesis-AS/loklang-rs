use sqlx::{
    migrate::Migrator,
    sqlite::{SqliteConnectOptions, SqlitePoolOptions},
    Pool, Sqlite,
};

pub mod albums;
pub mod app_state;
pub mod artists;
pub mod cleanup;
pub mod pictures;
pub mod playlists;
pub mod tracks;

static MIGRATOR: Migrator = sqlx::migrate!();

pub type DbPool = Pool<Sqlite>;

pub async fn init_db() -> Result<DbPool, sqlx::Error> {
    let db_url: String = std::env::var("DATABASE_URL").unwrap_or(String::from("./data/db.sqlite3"));

    let connection_opts = SqliteConnectOptions::new()
        .filename(&db_url)
        .create_if_missing(true)
        .foreign_keys(true);

    let pool: DbPool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(connection_opts)
        .await?;

    Ok(pool)
}

pub async fn run_migrations(pool: &DbPool) -> Result<(), sqlx::Error> {
    MIGRATOR.run(pool).await?;
    Ok(())
}
