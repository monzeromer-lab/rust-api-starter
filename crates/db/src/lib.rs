//! Database layer: SQLx connection pool, migration runner, and shared
//! repository infrastructure (transaction type aliases, executor trait).
//!
//! Domain crates define their own repository traits and implement them
//! against Sqlx structs from this crate.

pub mod migrations;
pub mod pool;
pub mod repository;

pub use pool::{create_pool, run_migrations, PgPool, PoolError};
pub use repository::{begin, with_transaction, DbExecutor, PgTransaction};

/// Re-export the SQLx Postgres connection used internally, so domain crates
/// can build query macros against it without depending on `sqlx` directly.
pub use sqlx::postgres::Postgres;
pub use sqlx::{Executor, Transaction};
