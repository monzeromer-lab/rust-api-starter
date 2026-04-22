//! Service-level tests with **transaction-rollback isolation**.
//!
//! Each `#[actix_web::test]` opens a Postgres transaction, runs queries
//! through it, and rolls back at the end — so nothing is committed, no
//! rows leak between tests, and the test database stays bit-identical
//! between runs.
//!
//! This pattern works for tests that call the repository/service layer
//! directly. HTTP integration tests can't use it because the server
//! acquires its own connection from the pool; those tests live in the
//! other `integration/*.rs` files and isolate via unique UUID-based emails.

use std::sync::Arc;
use std::time::Duration;

use auth::{AuthRepository, AuthService, JwtService, RegisterRequest, SqlxAuthRepository};
use db::PgPool;
use integration_tests::database_url;
use sqlx::Executor;
use users::{SqlxUsersRepository, UsersRepository, UsersService};

/// Open a pool with a single connection and wrap the whole test in a
/// transaction. The connection's work is rolled back on drop, leaving the
/// database untouched. Call `tx.execute("ROLLBACK").await` is implicit —
/// we just never commit.
async fn pool_in_rollback() -> PgPool {
    use sqlx::postgres::PgPoolOptions;

    let url = database_url();
    // max_connections = 1 ensures every query inside the test goes through
    // the same session, so a `BEGIN` issued on the first query covers the
    // whole test.
    let pool = PgPoolOptions::new()
        .max_connections(1)
        .connect(&url)
        .await
        .expect("pool");
    db::run_migrations(&pool).await.expect("migrations");

    // Kick off an explicit transaction on the sole connection. Every
    // subsequent operation on `pool` runs inside it; dropping the pool
    // drops the connection, which rolls back the transaction.
    let mut conn = pool.acquire().await.expect("acquire");
    conn.execute("BEGIN").await.expect("BEGIN");
    // Intentionally leak the connection back into the pool while the
    // transaction is open — the connection stays in the idle set and will
    // be reused by subsequent queries because max_connections = 1.
    drop(conn);
    pool
}

fn unique_email() -> String {
    format!("tx-{}@example.test", uuid::Uuid::new_v4())
}

#[actix_web::test]
async fn register_and_fetch_inside_transaction() {
    let pool = pool_in_rollback().await;
    let repo: Arc<dyn AuthRepository> = Arc::new(SqlxAuthRepository::new(pool.clone()));
    let jwt = JwtService::new(
        "unit-test-secret-at-least-thirty-two-characters-long",
        Duration::from_secs(300),
    );
    let auth_service = AuthService::new(repo, jwt, Duration::from_secs(3600));

    let email = unique_email();
    let registered = auth_service
        .register(RegisterRequest {
            email: email.clone(),
            password: "strong-pass-9".into(),
            display_name: None,
        })
        .await
        .expect("register");

    let users_repo: Arc<dyn UsersRepository> = Arc::new(SqlxUsersRepository::new(pool.clone()));
    let users = UsersService::new(users_repo);
    let fetched = users.get(registered.id).await.expect("fetch");
    assert_eq!(fetched.email, email);

    // Pool drops at scope end → connection returns to pool → eventually dropped → rollback.
    // Verification that data is gone after rollback happens in the next test
    // (uniqueness constraint wouldn't fire if rollback were skipped).
}

#[actix_web::test]
async fn rollback_leaves_no_trace() {
    // Same email twice across separate pools: should both succeed,
    // because the first pool's transaction rolled back.
    let email = unique_email();

    for attempt in 0..2 {
        let pool = pool_in_rollback().await;
        let repo: Arc<dyn AuthRepository> = Arc::new(SqlxAuthRepository::new(pool.clone()));
        let jwt = JwtService::new(
            "unit-test-secret-at-least-thirty-two-characters-long",
            Duration::from_secs(300),
        );
        let auth = AuthService::new(repo, jwt, Duration::from_secs(3600));
        auth.register(RegisterRequest {
            email: email.clone(),
            password: "strong-pass-9".into(),
            display_name: None,
        })
        .await
        .unwrap_or_else(|e| panic!("attempt {attempt}: register failed: {e:?}"));
    }
}

#[actix_web::test]
async fn explicit_transaction_rollback_leaves_no_trace() {
    // Demonstrates the explicit `db::begin` + `tx.rollback()` pattern. We
    // insert inside the transaction and then roll back; verify the row is
    // gone afterwards.
    let pool = PgPool::connect(&database_url()).await.expect("pool");
    db::run_migrations(&pool).await.expect("migrations");

    let email = unique_email();

    let mut tx = db::begin(&pool).await.expect("begin");
    sqlx::query!(
        "INSERT INTO users (email, password_hash) VALUES ($1, $2)",
        email,
        "hash"
    )
    .execute(&mut *tx)
    .await
    .expect("insert");
    tx.rollback().await.expect("rollback");

    let row = sqlx::query!("SELECT id FROM users WHERE email = $1", email)
        .fetch_optional(&pool)
        .await
        .expect("select");
    assert!(row.is_none(), "rolled-back row should be absent");
}
