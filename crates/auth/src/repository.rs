//! Data-access layer for the auth domain.
//!
//! [`AuthRepository`] is the trait services depend on; [`SqlxAuthRepository`]
//! is the concrete implementation backed by Postgres. Tests substitute their
//! own implementation.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use db::PgPool;
use uuid::Uuid;

use crate::models::User;

pub struct StoredRefreshToken {
    pub id: Uuid,
    pub user_id: Uuid,
    pub expires_at: DateTime<Utc>,
    pub used_at: Option<DateTime<Utc>>,
}

/// All Postgres operations the auth service needs.
#[async_trait]
pub trait AuthRepository: Send + Sync {
    async fn find_user_by_email(&self, email: &str) -> sqlx::Result<Option<User>>;
    async fn find_user_by_id(&self, id: Uuid) -> sqlx::Result<Option<User>>;
    async fn insert_user(
        &self,
        email: &str,
        password_hash: &str,
        display_name: Option<&str>,
        role: &str,
    ) -> sqlx::Result<User>;
    async fn insert_refresh_token(
        &self,
        user_id: Uuid,
        token_hash: &str,
        expires_at: DateTime<Utc>,
    ) -> sqlx::Result<Uuid>;
    async fn find_refresh_token(
        &self,
        token_hash: &str,
    ) -> sqlx::Result<Option<StoredRefreshToken>>;
    async fn mark_refresh_token_used(&self, id: Uuid) -> sqlx::Result<bool>;
    async fn revoke_all_user_tokens(&self, user_id: Uuid) -> sqlx::Result<u64>;
}

#[derive(Clone)]
pub struct SqlxAuthRepository {
    pool: PgPool,
}

impl SqlxAuthRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub fn pool(&self) -> &PgPool {
        &self.pool
    }
}

#[async_trait]
impl AuthRepository for SqlxAuthRepository {
    async fn find_user_by_email(&self, email: &str) -> sqlx::Result<Option<User>> {
        sqlx::query_as!(
            User,
            r#"
            SELECT id, email, password_hash, role, display_name, created_at, updated_at
            FROM users
            WHERE LOWER(email) = LOWER($1)
            "#,
            email,
        )
        .fetch_optional(&self.pool)
        .await
    }

    async fn find_user_by_id(&self, id: Uuid) -> sqlx::Result<Option<User>> {
        sqlx::query_as!(
            User,
            r#"
            SELECT id, email, password_hash, role, display_name, created_at, updated_at
            FROM users
            WHERE id = $1
            "#,
            id,
        )
        .fetch_optional(&self.pool)
        .await
    }

    async fn insert_user(
        &self,
        email: &str,
        password_hash: &str,
        display_name: Option<&str>,
        role: &str,
    ) -> sqlx::Result<User> {
        sqlx::query_as!(
            User,
            r#"
            INSERT INTO users (email, password_hash, display_name, role)
            VALUES ($1, $2, $3, $4)
            RETURNING id, email, password_hash, role, display_name, created_at, updated_at
            "#,
            email,
            password_hash,
            display_name,
            role,
        )
        .fetch_one(&self.pool)
        .await
    }

    async fn insert_refresh_token(
        &self,
        user_id: Uuid,
        token_hash: &str,
        expires_at: DateTime<Utc>,
    ) -> sqlx::Result<Uuid> {
        let row = sqlx::query!(
            r#"
            INSERT INTO refresh_tokens (user_id, token_hash, expires_at)
            VALUES ($1, $2, $3)
            RETURNING id
            "#,
            user_id,
            token_hash,
            expires_at,
        )
        .fetch_one(&self.pool)
        .await?;
        Ok(row.id)
    }

    async fn find_refresh_token(
        &self,
        token_hash: &str,
    ) -> sqlx::Result<Option<StoredRefreshToken>> {
        let row = sqlx::query!(
            r#"
            SELECT id, user_id, expires_at, used_at
            FROM refresh_tokens
            WHERE token_hash = $1
            "#,
            token_hash,
        )
        .fetch_optional(&self.pool)
        .await?;
        Ok(row.map(|r| StoredRefreshToken {
            id: r.id,
            user_id: r.user_id,
            expires_at: r.expires_at,
            used_at: r.used_at,
        }))
    }

    async fn mark_refresh_token_used(&self, id: Uuid) -> sqlx::Result<bool> {
        let result = sqlx::query!(
            r#"
            UPDATE refresh_tokens SET used_at = now()
            WHERE id = $1 AND used_at IS NULL
            "#,
            id,
        )
        .execute(&self.pool)
        .await?;
        Ok(result.rows_affected() > 0)
    }

    async fn revoke_all_user_tokens(&self, user_id: Uuid) -> sqlx::Result<u64> {
        let result = sqlx::query!(
            r#"
            UPDATE refresh_tokens SET used_at = now()
            WHERE user_id = $1 AND used_at IS NULL
            "#,
            user_id,
        )
        .execute(&self.pool)
        .await?;
        Ok(result.rows_affected())
    }
}

/// SHA-256 of the plaintext token, hex-encoded. Storing a hash rather than
/// the token itself means a database leak does not immediately yield usable
/// sessions.
pub fn hash_refresh_token(plain: &str) -> String {
    use sha2::{Digest, Sha256};
    let digest = Sha256::digest(plain.as_bytes());
    hex::encode(digest)
}
