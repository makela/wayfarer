//! The site's SQLite database (`DATABASE_URL`), for what the site keeps; so
//! far its subscribers, see `subscribers.rs`. The tables are in `migrations/`,
//! and opening the database brings them up to date.

use sqlx::SqlitePool;
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions};
use std::str::FromStr;

/// The database in development, in the working directory; git ignores it.
pub const DEFAULT_URL: &str = "sqlite://taichiwayfarer.db";

/// Opens the database at `url`, e.g. `sqlite:///var/lib/x/taichiwayfarer.db`,
/// creating it if needed.
pub async fn open(url: &str) -> Result<SqlitePool, sqlx::Error> {
    let options = SqliteConnectOptions::from_str(url)?
        .create_if_missing(true)
        // The server and the subscribers command may use it at once.
        .journal_mode(SqliteJournalMode::Wal)
        .busy_timeout(std::time::Duration::from_secs(10))
        .foreign_keys(true)
        // A deleted subscriber's address is overwritten, not only freed,
        // as the privacy page promises.
        .pragma("secure_delete", "ON");
    migrate(SqlitePoolOptions::new().connect_with(options).await?).await
}

/// An empty database in memory, for tests.
pub async fn in_memory() -> Result<SqlitePool, sqlx::Error> {
    let options = SqliteConnectOptions::from_str("sqlite::memory:")?.foreign_keys(true);
    // One connection: each would have a database of its own.
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(options)
        .await?;
    migrate(pool).await
}

async fn migrate(pool: SqlitePool) -> Result<SqlitePool, sqlx::Error> {
    sqlx::migrate!().run(&pool).await?;
    Ok(pool)
}

#[cfg(test)]
mod tests {
    #[tokio::test]
    async fn deleted_rows_are_overwritten() -> Result<(), Box<dyn std::error::Error>> {
        let dir = std::env::temp_dir().join(format!("wayfarer-db-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir)?;
        let url = format!("sqlite://{}/test.db", dir.display());
        let pool = super::open(&url).await?;
        let on: i64 = sqlx::query_scalar("PRAGMA secure_delete")
            .fetch_one(&pool)
            .await?;
        pool.close().await;
        std::fs::remove_dir_all(&dir)?;
        assert_eq!(on, 1);
        Ok(())
    }
}
