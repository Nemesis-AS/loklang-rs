use super::DbPool;

pub async fn last_library_rescan(pool: &DbPool) -> Result<Option<i64>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT CAST(value AS INTEGER) FROM app_state WHERE key = 'last_library_rescan'",
    )
    .fetch_optional(pool)
    .await
}

pub async fn mark_library_rescanned(pool: &DbPool) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO app_state(key, value) VALUES ('last_library_rescan', unixepoch())
         ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at",
    )
    .execute(pool)
    .await?;
    Ok(())
}
