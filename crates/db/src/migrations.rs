//! Migration runner. The migration files are embedded into the binary at
//! compile time via [`sqlx::migrate!`], so the binary is self-contained at
//! runtime and does not need to read the `migrations/` directory from disk.

use crate::pool::PgPool;
use crate::pool::PoolError;

/// Run all pending migrations against the given pool.
///
/// Migrations are embedded from the workspace-level `migrations/` directory
/// at compile time. Idempotent: safe to call on every startup.
pub async fn run(pool: &PgPool) -> Result<(), PoolError> {
    sqlx::migrate!("../../migrations")
        .run(pool)
        .await
        .map_err(PoolError::Migrate)?;
    tracing::info!("migrations applied");
    Ok(())
}
