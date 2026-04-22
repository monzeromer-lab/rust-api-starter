//! Shared repository infrastructure.
//!
//! Domain crates define their own repository traits (e.g. `AuthRepository`,
//! `UsersRepository`) and implement them via Sqlx-backed structs. This crate
//! provides the shared building blocks:
//!
//! - [`PgTransaction`]: type alias for a Postgres transaction handle.
//! - [`with_transaction`]: run a closure inside a transaction, auto-commit
//!   on success, auto-rollback on error.
//! - [`DbExecutor`]: blanket-impl trait that lets repository methods be
//!   generic over `&PgPool` or `&mut PgTransaction`, so the same method can
//!   be called either standalone or inside a caller's transaction.

use std::future::Future;

use sqlx::Postgres;

use crate::pool::PgPool;

/// Alias for a Postgres transaction bound to the pool's lifetime.
pub type PgTransaction<'a> = sqlx::Transaction<'a, Postgres>;

/// Blanket-impl trait for anything SQLx can execute against. Methods that
/// should work both standalone and inside a caller-supplied transaction
/// can be generic `for<'c, E: DbExecutor<'c>>`.
pub trait DbExecutor<'c>: sqlx::Executor<'c, Database = Postgres> {}
impl<'c, T> DbExecutor<'c> for T where T: sqlx::Executor<'c, Database = Postgres> {}

/// Begin a transaction on the given pool. Prefer [`with_transaction`] when
/// possible — it handles commit/rollback automatically.
pub async fn begin(pool: &PgPool) -> sqlx::Result<PgTransaction<'static>> {
    pool.begin().await
}

/// Run `f` inside a transaction. Commits on `Ok`, rolls back on `Err`. The
/// closure receives `&mut PgTransaction` so it can pass it to repository
/// methods that accept generic executors.
pub async fn with_transaction<F, Fut, T, E>(pool: &PgPool, f: F) -> Result<T, E>
where
    F: for<'a> FnOnce(&'a mut PgTransaction<'static>) -> Fut,
    Fut: Future<Output = Result<T, E>>,
    E: From<sqlx::Error>,
{
    let mut tx = pool.begin().await.map_err(E::from)?;
    match f(&mut tx).await {
        Ok(value) => {
            tx.commit().await.map_err(E::from)?;
            Ok(value)
        }
        Err(e) => {
            // Best-effort rollback. If rollback also fails, we still surface
            // the original error, which is the more informative one.
            let _ = tx.rollback().await;
            Err(e)
        }
    }
}
