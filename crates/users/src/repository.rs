//! Data-access layer for the users domain.

use async_trait::async_trait;
use db::PgPool;
use uuid::Uuid;

use crate::models::{ListQuery, UserResponse};

#[async_trait]
pub trait UsersRepository: Send + Sync {
    async fn list(&self, q: &ListQuery) -> sqlx::Result<Vec<UserResponse>>;
    async fn count(&self) -> sqlx::Result<i64>;
    async fn find_by_id(&self, id: Uuid) -> sqlx::Result<Option<UserResponse>>;
    async fn update_display_name(
        &self,
        id: Uuid,
        display_name: Option<&str>,
    ) -> sqlx::Result<Option<UserResponse>>;
    async fn delete(&self, id: Uuid) -> sqlx::Result<bool>;
}

#[derive(Clone)]
pub struct SqlxUsersRepository {
    pool: PgPool,
}

impl SqlxUsersRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl UsersRepository for SqlxUsersRepository {
    async fn list(&self, q: &ListQuery) -> sqlx::Result<Vec<UserResponse>> {
        sqlx::query_as!(
            UserResponse,
            r#"
            SELECT id, email, role, display_name, created_at, updated_at
            FROM users
            ORDER BY created_at DESC
            OFFSET $1 LIMIT $2
            "#,
            q.offset(),
            q.limit(),
        )
        .fetch_all(&self.pool)
        .await
    }

    async fn count(&self) -> sqlx::Result<i64> {
        let row = sqlx::query!(r#"SELECT COUNT(*)::BIGINT AS "c!" FROM users"#)
            .fetch_one(&self.pool)
            .await?;
        Ok(row.c)
    }

    async fn find_by_id(&self, id: Uuid) -> sqlx::Result<Option<UserResponse>> {
        sqlx::query_as!(
            UserResponse,
            r#"
            SELECT id, email, role, display_name, created_at, updated_at
            FROM users
            WHERE id = $1
            "#,
            id,
        )
        .fetch_optional(&self.pool)
        .await
    }

    async fn update_display_name(
        &self,
        id: Uuid,
        display_name: Option<&str>,
    ) -> sqlx::Result<Option<UserResponse>> {
        sqlx::query_as!(
            UserResponse,
            r#"
            UPDATE users
            SET display_name = $2, updated_at = now()
            WHERE id = $1
            RETURNING id, email, role, display_name, created_at, updated_at
            "#,
            id,
            display_name,
        )
        .fetch_optional(&self.pool)
        .await
    }

    async fn delete(&self, id: Uuid) -> sqlx::Result<bool> {
        let result = sqlx::query!(r#"DELETE FROM users WHERE id = $1"#, id)
            .execute(&self.pool)
            .await?;
        Ok(result.rows_affected() > 0)
    }
}
