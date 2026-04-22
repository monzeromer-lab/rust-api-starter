//! DTOs for the users domain.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;
use uuid::Uuid;
use validator::Validate;

/// Public view of a user. Never exposes `password_hash`.
#[derive(Debug, Clone, Serialize, FromRow, ToSchema)]
pub struct UserResponse {
    pub id: Uuid,
    #[schema(example = "ada@example.com")]
    pub email: String,
    #[schema(example = "user")]
    pub role: String,
    #[schema(example = "Ada Lovelace")]
    pub display_name: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Profile-update payload for `PATCH /users/me`.
#[derive(Debug, Clone, Deserialize, Validate, ToSchema)]
pub struct UpdateProfileRequest {
    #[validate(length(min = 1, max = 100))]
    #[schema(example = "Ada Lovelace")]
    pub display_name: Option<String>,
}

/// Query parameters for `GET /users`.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct ListQuery {
    #[schema(example = 1)]
    pub page: Option<u32>,
    #[schema(example = 20)]
    pub page_size: Option<u32>,
}

impl ListQuery {
    /// Normalised page number (1-based, never zero).
    pub fn page(&self) -> u32 {
        self.page.unwrap_or(1).max(1)
    }
    /// Normalised page size (clamped to `1..=100`).
    pub fn page_size(&self) -> u32 {
        self.page_size.unwrap_or(20).clamp(1, 100)
    }
    /// Offset for `OFFSET $1` in SQL.
    pub fn offset(&self) -> i64 {
        ((self.page() - 1) as i64) * (self.page_size() as i64)
    }
    /// Limit for `LIMIT $2` in SQL.
    pub fn limit(&self) -> i64 {
        self.page_size() as i64
    }
}

/// Paginated response for list endpoints.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct ListResponse {
    pub items: Vec<UserResponse>,
    pub page: u32,
    pub page_size: u32,
    pub total: i64,
}
