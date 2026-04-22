//! DTOs and database rows for the auth domain.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::ToSchema;
use uuid::Uuid;
use validator::Validate;

/// User roles. The app's authorization model is intentionally minimal in
/// v2.0: everyone is either `user` or `admin`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    /// Default role for registered users.
    User,
    /// Privileged role. Required for cross-user operations like `GET /users`.
    Admin,
}

impl Role {
    /// String form matching the database `role` column values.
    pub fn as_str(&self) -> &'static str {
        match self {
            Role::User => "user",
            Role::Admin => "admin",
        }
    }

    /// Parse from a `role` column value. Unknown strings downgrade to `User`
    /// as a safe default — never elevates privileges.
    pub fn from_db(s: &str) -> Self {
        match s {
            "admin" => Role::Admin,
            _ => Role::User,
        }
    }
}

/// Complete user row as stored in Postgres. The `password_hash` field must
/// never leave the server — public projections (e.g. `users::UserResponse`)
/// omit it.
#[derive(Debug, Clone, FromRow)]
pub struct User {
    pub id: Uuid,
    pub email: String,
    pub password_hash: String,
    pub role: String,
    pub display_name: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl User {
    /// Typed view of the `role` column.
    pub fn role(&self) -> Role {
        Role::from_db(&self.role)
    }
}

/// Registration payload. Server validates length/format; services enforce
/// password complexity (at least one digit).
#[derive(Debug, Clone, Deserialize, Validate, ToSchema)]
pub struct RegisterRequest {
    #[validate(email)]
    #[schema(example = "ada@example.com")]
    pub email: String,
    #[validate(length(min = 8))]
    #[schema(example = "strong-pass-9")]
    pub password: String,
    #[validate(length(max = 100))]
    #[schema(example = "Ada Lovelace")]
    pub display_name: Option<String>,
}

/// Response for a successful registration. Returns only non-sensitive fields.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct RegisteredUser {
    pub id: Uuid,
    pub email: String,
}

/// Login payload.
#[derive(Debug, Clone, Deserialize, Validate, ToSchema)]
pub struct LoginRequest {
    #[validate(email)]
    #[schema(example = "ada@example.com")]
    pub email: String,
    #[validate(length(min = 1))]
    #[schema(example = "strong-pass-9")]
    pub password: String,
}

/// Refresh-token rotation payload.
#[derive(Debug, Clone, Deserialize, Validate, ToSchema)]
pub struct RefreshRequest {
    #[validate(length(min = 1))]
    #[schema(example = "3f2504e04f8911d39a0c0305e82c3301...")]
    pub refresh_token: String,
}

/// Access + refresh token pair returned by `/auth/login` and `/auth/refresh`.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct AuthTokens {
    /// Short-lived JWT used as `Authorization: Bearer <token>`.
    pub access_token: String,
    /// Long-lived opaque token, sent to `/auth/refresh` to rotate sessions.
    pub refresh_token: String,
    /// Seconds until the access token expires.
    pub access_token_expires_in: u64,
    /// Seconds until the refresh token expires.
    pub refresh_token_expires_in: u64,
    /// Always `"Bearer"` — for OAuth2-compatible clients.
    pub token_type: &'static str,
}

impl AuthTokens {
    pub fn new(access: String, refresh: String, access_ttl: u64, refresh_ttl: u64) -> Self {
        Self {
            access_token: access,
            refresh_token: refresh,
            access_token_expires_in: access_ttl,
            refresh_token_expires_in: refresh_ttl,
            token_type: "Bearer",
        }
    }
}
