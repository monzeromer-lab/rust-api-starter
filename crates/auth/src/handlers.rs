//! HTTP layer for auth endpoints. Extracts inputs, delegates to the service,
//! serializes responses. No business logic lives here.

use actix_web::{web, HttpResponse};
use common::{validation::from_validation_errors, AppError, RequestLocale};
use validator::Validate;

use crate::models::{LoginRequest, RefreshRequest, RegisterRequest};
use crate::service::AuthService;

/// Register a new user account.
///
/// Creates a user with the given email and password. Password is hashed with
/// argon2id before storage; the plaintext is never persisted. The endpoint
/// does not auto-login — clients should call `/auth/login` next.
#[utoipa::path(
    post,
    path = "/auth/register",
    tag = "auth",
    summary = "Register a new user account",
    request_body(
        content = RegisterRequest,
        example = json!({
            "email": "ada@example.com",
            "password": "strong-pass-9",
            "display_name": "Ada Lovelace"
        })
    ),
    responses(
        (status = 201, description = "Account created", body = crate::models::RegisteredUser),
        (status = 409, description = "Email already registered", body = common::ErrorResponse),
        (status = 422, description = "Validation failed (weak password, invalid email)", body = common::ErrorResponse),
        (status = 429, description = "Too many registration attempts from this IP", body = common::ErrorResponse),
    ),
)]
pub async fn register(
    locale: RequestLocale,
    body: web::Json<RegisterRequest>,
    service: web::Data<AuthService>,
) -> Result<HttpResponse, AppError> {
    let req = body.into_inner();
    req.validate()
        .map_err(|e| from_validation_errors(e).with_locale(&locale.0))?;
    let created = service
        .register(req)
        .await
        .map_err(|e| e.with_locale(&locale.0))?;
    Ok(HttpResponse::Created().json(created))
}

/// Exchange credentials for an access token and refresh token pair.
///
/// Access tokens are short-lived (default 15 minutes). Refresh tokens are
/// single-use with rotation — each `/auth/refresh` invalidates the presented
/// token and issues a new one.
#[utoipa::path(
    post,
    path = "/auth/login",
    tag = "auth",
    summary = "Log in with email + password",
    request_body(
        content = LoginRequest,
        example = json!({
            "email": "ada@example.com",
            "password": "strong-pass-9"
        })
    ),
    responses(
        (status = 200, description = "Login successful", body = crate::models::AuthTokens),
        (status = 401, description = "Invalid email or password (no user enumeration)", body = common::ErrorResponse),
        (status = 422, description = "Validation failed", body = common::ErrorResponse),
        (status = 429, description = "Too many login attempts from this IP", body = common::ErrorResponse),
    ),
)]
pub async fn login(
    locale: RequestLocale,
    body: web::Json<LoginRequest>,
    service: web::Data<AuthService>,
) -> Result<HttpResponse, AppError> {
    let req = body.into_inner();
    req.validate()
        .map_err(|e| from_validation_errors(e).with_locale(&locale.0))?;
    let tokens = service
        .login(req)
        .await
        .map_err(|e| e.with_locale(&locale.0))?;
    Ok(HttpResponse::Ok().json(tokens))
}

/// Rotate the refresh token and mint a new access token.
///
/// The presented refresh token is marked used and invalidated; a new
/// access + refresh pair is returned. Re-presenting a used refresh token
/// triggers a security event: all outstanding refresh tokens for the user
/// are revoked.
#[utoipa::path(
    post,
    path = "/auth/refresh",
    tag = "auth",
    summary = "Rotate the refresh token",
    request_body(
        content = RefreshRequest,
        example = json!({
            "refresh_token": "3f2504e04f8911d39a0c0305e82c3301"
        })
    ),
    responses(
        (status = 200, description = "Tokens rotated", body = crate::models::AuthTokens),
        (status = 401, description = "Token invalid, expired, or reused", body = common::ErrorResponse),
        (status = 422, description = "Validation failed", body = common::ErrorResponse),
    ),
)]
pub async fn refresh(
    locale: RequestLocale,
    body: web::Json<RefreshRequest>,
    service: web::Data<AuthService>,
) -> Result<HttpResponse, AppError> {
    let req = body.into_inner();
    req.validate()
        .map_err(|e| from_validation_errors(e).with_locale(&locale.0))?;
    let tokens = service
        .refresh(req)
        .await
        .map_err(|e| e.with_locale(&locale.0))?;
    Ok(HttpResponse::Ok().json(tokens))
}
