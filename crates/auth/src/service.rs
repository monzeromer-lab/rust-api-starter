use std::sync::Arc;
use std::time::Duration;

use chrono::Utc;
use common::{error::AuthErrorReason, AppError};
use rand::rngs::OsRng;
use rand::RngCore;
use uuid::Uuid;

use crate::jwt::JwtService;
use crate::models::{AuthTokens, LoginRequest, RefreshRequest, RegisterRequest, RegisteredUser};
use crate::password::{check_password_strength, hash_password, verify_password};
use crate::repository::{hash_refresh_token, AuthRepository};

/// Business logic for authentication flows.
///
/// Locale-agnostic: returns [`AppError`] without a locale attached. Handlers
/// should attach the request's locale via [`AppError::with_locale`] before
/// returning.
pub struct AuthService {
    repo: Arc<dyn AuthRepository>,
    jwt: JwtService,
    refresh_ttl: Duration,
}

impl AuthService {
    /// Construct an auth service from an injected repository + JWT service.
    ///
    /// Tests pass an in-memory mock repository; production wires
    /// [`SqlxAuthRepository`](crate::SqlxAuthRepository).
    pub fn new(repo: Arc<dyn AuthRepository>, jwt: JwtService, refresh_ttl: Duration) -> Self {
        Self {
            repo,
            jwt,
            refresh_ttl,
        }
    }

    /// Hash the password, check email uniqueness, and persist the new user.
    ///
    /// Returns `AppError::Conflict` if the email already exists (case-insensitive),
    /// `AppError::Validation` if the password is too weak (no digit).
    pub async fn register(&self, req: RegisterRequest) -> Result<RegisteredUser, AppError> {
        check_password_strength(&req.password)?;

        if self
            .repo
            .find_user_by_email(&req.email)
            .await
            .map_err(map_sqlx_error)?
            .is_some()
        {
            return Err(AppError::conflict("User"));
        }

        let hash = hash_password(&req.password)?;
        let user = self
            .repo
            .insert_user(&req.email, &hash, req.display_name.as_deref(), "user")
            .await
            .map_err(map_sqlx_error)?;

        Ok(RegisteredUser {
            id: user.id,
            email: user.email,
        })
    }

    /// Verify credentials and issue an access/refresh token pair.
    ///
    /// Returns `AppError::Unauthorized` for both unknown emails and wrong
    /// passwords, with a timing-equalising dummy hash check in the "unknown
    /// user" path to prevent user enumeration.
    pub async fn login(&self, req: LoginRequest) -> Result<AuthTokens, AppError> {
        // Constant-ish-time check: always compute against a hash even if user absent.
        // Uses a stable dummy hash to avoid timing-based user enumeration.
        let user = self
            .repo
            .find_user_by_email(&req.email)
            .await
            .map_err(map_sqlx_error)?;

        let user = match user {
            Some(u) => u,
            None => {
                // Run a verify against a dummy hash to keep timing similar.
                let _ = verify_password(&req.password, DUMMY_HASH);
                return Err(AppError::unauthorized(AuthErrorReason::InvalidCredentials));
            }
        };

        if !verify_password(&req.password, &user.password_hash) {
            return Err(AppError::unauthorized(AuthErrorReason::InvalidCredentials));
        }

        self.issue_tokens(&user.id, &user.role).await
    }

    /// Exchange a refresh token for a new pair.
    ///
    /// Detects reuse (a token presented after it has already been used): on
    /// detection, revokes **all** outstanding refresh tokens for the user
    /// and returns `AppError::Unauthorized`.
    pub async fn refresh(&self, req: RefreshRequest) -> Result<AuthTokens, AppError> {
        let hash = hash_refresh_token(&req.refresh_token);
        let stored = self
            .repo
            .find_refresh_token(&hash)
            .await
            .map_err(map_sqlx_error)?
            .ok_or_else(|| AppError::unauthorized(AuthErrorReason::TokenInvalid))?;

        if stored.used_at.is_some() {
            // Reuse detected: previously used token is being presented again.
            // Invalidate all outstanding tokens for this user.
            tracing::warn!(user_id = %stored.user_id, "refresh token reuse detected");
            let _ = self.repo.revoke_all_user_tokens(stored.user_id).await;
            return Err(AppError::unauthorized(AuthErrorReason::RefreshReused));
        }

        if stored.expires_at < Utc::now() {
            return Err(AppError::unauthorized(AuthErrorReason::TokenExpired));
        }

        let marked = self
            .repo
            .mark_refresh_token_used(stored.id)
            .await
            .map_err(map_sqlx_error)?;
        if !marked {
            // Raced with another consumer of the same token.
            return Err(AppError::unauthorized(AuthErrorReason::RefreshReused));
        }

        let user = self
            .repo
            .find_user_by_id(stored.user_id)
            .await
            .map_err(map_sqlx_error)?
            .ok_or_else(|| AppError::unauthorized(AuthErrorReason::TokenInvalid))?;

        self.issue_tokens(&user.id, &user.role).await
    }

    async fn issue_tokens(&self, user_id: &Uuid, role: &str) -> Result<AuthTokens, AppError> {
        let access_token = self.jwt.issue_access(user_id, role).map_err(|e| {
            tracing::error!(error = %e, "jwt issuance failed");
            AppError::internal()
        })?;

        let refresh_plain = generate_refresh_token();
        let refresh_hash = hash_refresh_token(&refresh_plain);
        let ttl = chrono::Duration::from_std(self.refresh_ttl).map_err(|e| {
            tracing::error!(error = %e, "refresh_ttl out of range for chrono::Duration");
            AppError::internal()
        })?;
        let expires_at = Utc::now() + ttl;

        self.repo
            .insert_refresh_token(*user_id, &refresh_hash, expires_at)
            .await
            .map_err(map_sqlx_error)?;

        Ok(AuthTokens::new(
            access_token,
            refresh_plain,
            self.jwt.access_ttl().as_secs(),
            self.refresh_ttl.as_secs(),
        ))
    }

    /// Access the inner [`JwtService`]. Useful in tests and when building
    /// related services (e.g. API-key issuance) that share the same signing key.
    pub fn jwt(&self) -> &JwtService {
        &self.jwt
    }
}

fn map_sqlx_error(e: sqlx::Error) -> AppError {
    tracing::error!(error = %e, "sqlx error");
    AppError::internal()
}

fn generate_refresh_token() -> String {
    let mut bytes = [0u8; 32];
    OsRng.fill_bytes(&mut bytes);
    hex::encode(bytes)
}

// A stable argon2id hash of a random value, used as timing ballast on
// login attempts for unknown emails.
const DUMMY_HASH: &str = "$argon2id$v=19$m=19456,t=2,p=1$c29tZXNhbHQAAAAAAAAAAA$w6XJCKjW0lX9sVPr5z5OtCIEWJQ+6/t0zrS7MjQxG3Q";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::User;
    use crate::password::hash_password;
    use crate::repository::StoredRefreshToken;
    use async_trait::async_trait;
    use chrono::{DateTime, Utc};
    use common::ErrorKind;
    use std::collections::HashMap;
    use std::sync::Mutex;

    /// In-memory auth repository for unit tests — no Postgres required.
    #[derive(Default)]
    struct MockRepo {
        users: Mutex<HashMap<Uuid, User>>,
        tokens: Mutex<Vec<StoredRefreshToken>>,
    }

    #[async_trait]
    impl AuthRepository for MockRepo {
        async fn find_user_by_email(&self, email: &str) -> sqlx::Result<Option<User>> {
            Ok(self
                .users
                .lock()
                .unwrap()
                .values()
                .find(|u| u.email.eq_ignore_ascii_case(email))
                .cloned())
        }

        async fn find_user_by_id(&self, id: Uuid) -> sqlx::Result<Option<User>> {
            Ok(self.users.lock().unwrap().get(&id).cloned())
        }

        async fn insert_user(
            &self,
            email: &str,
            password_hash: &str,
            display_name: Option<&str>,
            role: &str,
        ) -> sqlx::Result<User> {
            let user = User {
                id: Uuid::new_v4(),
                email: email.to_string(),
                password_hash: password_hash.to_string(),
                role: role.to_string(),
                display_name: display_name.map(str::to_string),
                created_at: Utc::now(),
                updated_at: Utc::now(),
            };
            self.users.lock().unwrap().insert(user.id, user.clone());
            Ok(user)
        }

        async fn insert_refresh_token(
            &self,
            user_id: Uuid,
            token_hash: &str,
            expires_at: DateTime<Utc>,
        ) -> sqlx::Result<Uuid> {
            let id = Uuid::new_v4();
            self.tokens.lock().unwrap().push(StoredRefreshToken {
                id,
                user_id,
                expires_at,
                used_at: None,
            });
            let _ = token_hash;
            Ok(id)
        }

        async fn find_refresh_token(
            &self,
            token_hash: &str,
        ) -> sqlx::Result<Option<StoredRefreshToken>> {
            // We look up by id (stored in hash for the mock's purposes, see issue_tokens).
            let id = Uuid::parse_str(token_hash).ok();
            Ok(id.and_then(|id| {
                self.tokens
                    .lock()
                    .unwrap()
                    .iter()
                    .find(|t| t.id == id)
                    .map(|t| StoredRefreshToken {
                        id: t.id,
                        user_id: t.user_id,
                        expires_at: t.expires_at,
                        used_at: t.used_at,
                    })
            }))
        }

        async fn mark_refresh_token_used(&self, id: Uuid) -> sqlx::Result<bool> {
            let mut tokens = self.tokens.lock().unwrap();
            for t in tokens.iter_mut() {
                if t.id == id && t.used_at.is_none() {
                    t.used_at = Some(Utc::now());
                    return Ok(true);
                }
            }
            Ok(false)
        }

        async fn revoke_all_user_tokens(&self, user_id: Uuid) -> sqlx::Result<u64> {
            let mut tokens = self.tokens.lock().unwrap();
            let mut n = 0_u64;
            for t in tokens.iter_mut() {
                if t.user_id == user_id && t.used_at.is_none() {
                    t.used_at = Some(Utc::now());
                    n += 1;
                }
            }
            Ok(n)
        }
    }

    fn service() -> AuthService {
        let repo: Arc<dyn AuthRepository> = Arc::new(MockRepo::default());
        let jwt = JwtService::new(
            "unit-test-secret-at-least-thirty-two-characters-long",
            Duration::from_secs(300),
        );
        AuthService::new(repo, jwt, Duration::from_secs(3600))
    }

    fn match_kind(err: &AppError, expected_code: &str) {
        assert_eq!(err.code(), expected_code, "unexpected AppError code");
    }

    #[tokio::test]
    async fn register_rejects_weak_password() {
        let svc = service();
        let err = svc
            .register(RegisterRequest {
                email: "ada@example.com".into(),
                password: "nodigitshere".into(),
                display_name: None,
            })
            .await
            .expect_err("should reject");
        assert!(matches!(err.kind(), ErrorKind::Validation { .. }));
    }

    #[tokio::test]
    async fn register_rejects_duplicate_email() {
        let svc = service();
        svc.register(RegisterRequest {
            email: "ada@example.com".into(),
            password: "strongpass9".into(),
            display_name: None,
        })
        .await
        .unwrap();

        let err = svc
            .register(RegisterRequest {
                email: "ADA@example.com".into(),
                password: "otherpass9".into(),
                display_name: None,
            })
            .await
            .expect_err("should reject duplicate");
        match_kind(&err, "conflict");
    }

    #[tokio::test]
    async fn login_unknown_email_returns_unauthorized() {
        let svc = service();
        let err = svc
            .login(LoginRequest {
                email: "nobody@example.com".into(),
                password: "whatever".into(),
            })
            .await
            .expect_err("should reject");
        match_kind(&err, "unauthorized");
    }

    #[tokio::test]
    async fn login_wrong_password_returns_unauthorized() {
        let svc = service();
        svc.register(RegisterRequest {
            email: "ada@example.com".into(),
            password: "strongpass9".into(),
            display_name: None,
        })
        .await
        .unwrap();
        let err = svc
            .login(LoginRequest {
                email: "ada@example.com".into(),
                password: "wrong".into(),
            })
            .await
            .expect_err("should reject");
        match_kind(&err, "unauthorized");
    }

    #[tokio::test]
    async fn password_strength_rejects_no_digit() {
        assert!(check_password_strength("nodigitshere").is_err());
        assert!(check_password_strength("hasdigits1").is_ok());
    }

    #[test]
    fn refresh_token_hashing_is_stable() {
        let plain = "test-token";
        let h1 = hash_refresh_token(plain);
        let h2 = hash_refresh_token(plain);
        assert_eq!(h1, h2);
        assert_eq!(h1.len(), 64); // hex-encoded SHA-256
    }

    #[test]
    fn password_hashing_roundtrips() {
        let hash = hash_password("some-password-9").unwrap();
        assert!(verify_password("some-password-9", &hash));
        assert!(!verify_password("wrong", &hash));
    }
}
