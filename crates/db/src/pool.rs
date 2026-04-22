use std::time::Duration;

use sqlx::postgres::PgPoolOptions;
use thiserror::Error;

pub type PgPool = sqlx::PgPool;

#[derive(Debug, Error)]
pub enum PoolError {
    #[error("failed to connect to database: {0}")]
    Connect(#[source] sqlx::Error),

    #[error("failed to run migrations: {0}")]
    Migrate(#[source] sqlx::migrate::MigrateError),
}

/// Create a PostgreSQL connection pool with production defaults.
///
/// Connection acquisition retries with exponential backoff on transient
/// failures (up to `max_retries` attempts). This protects against flappy
/// networks and momentary database restarts without masking genuine outages.
pub async fn create_pool(database_url: &str, max_size: u32) -> Result<PgPool, PoolError> {
    let pool = PgPoolOptions::new()
        .max_connections(max_size)
        // Per-acquire timeout; applies to every checkout, not just startup.
        .acquire_timeout(Duration::from_secs(10))
        // Recycle idle connections periodically to recover from silent DB drops.
        .idle_timeout(Some(Duration::from_secs(10 * 60)))
        .max_lifetime(Some(Duration::from_secs(30 * 60)))
        // Retry test-before-use on checkout so a dead connection never reaches a handler.
        .test_before_acquire(true);

    let pool = connect_with_backoff(pool, database_url, 5).await?;

    tracing::info!(max_connections = max_size, "postgres pool ready");
    Ok(pool)
}

async fn connect_with_backoff(
    options: PgPoolOptions,
    url: &str,
    max_retries: u32,
) -> Result<PgPool, PoolError> {
    let mut attempt = 0_u32;
    let mut backoff = Duration::from_millis(500);
    loop {
        match options.clone().connect(url).await {
            Ok(pool) => return Ok(pool),
            Err(err) if attempt < max_retries && is_transient(&err) => {
                attempt += 1;
                tracing::warn!(
                    attempt,
                    backoff_ms = backoff.as_millis() as u64,
                    error = %err,
                    "database connection failed; retrying",
                );
                tokio::time::sleep(backoff).await;
                backoff = (backoff * 2).min(Duration::from_secs(30));
            }
            Err(err) => return Err(PoolError::Connect(err)),
        }
    }
}

fn is_transient(err: &sqlx::Error) -> bool {
    matches!(
        err,
        sqlx::Error::Io(_) | sqlx::Error::PoolTimedOut | sqlx::Error::PoolClosed
    )
}

/// Run all pending migrations from the workspace-level `migrations/` directory.
///
/// Delegates to [`crate::migrations::run`].
pub async fn run_migrations(pool: &PgPool) -> Result<(), PoolError> {
    crate::migrations::run(pool).await
}
