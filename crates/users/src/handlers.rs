use actix_web::{web, HttpResponse};
use auth::{AdminOnly, AuthenticatedUser, Role};
use common::{validation::from_validation_errors, AppError, RequestLocale};
use uuid::Uuid;
use validator::Validate;

use crate::models::{ListQuery, UpdateProfileRequest};
use crate::service::UsersService;

/// Paginated list of all users. Admin-only.
#[utoipa::path(
    get,
    path = "/users",
    tag = "users",
    summary = "List all users (admin only)",
    params(
        ("page" = Option<u32>, Query, description = "1-based page number (default 1)"),
        ("page_size" = Option<u32>, Query, description = "Items per page (1–100, default 20)"),
    ),
    responses(
        (status = 200, description = "Paginated list of users", body = crate::models::ListResponse),
        (status = 401, description = "Authentication required", body = common::ErrorResponse),
        (status = 403, description = "Admin role required", body = common::ErrorResponse),
    ),
    security(("bearer_auth" = [])),
)]
pub async fn list(
    locale: RequestLocale,
    _admin: AdminOnly,
    query: web::Query<ListQuery>,
    service: web::Data<UsersService>,
) -> Result<HttpResponse, AppError> {
    let resp = service
        .list(query.into_inner())
        .await
        .map_err(|e| e.with_locale(&locale.0))?;
    Ok(HttpResponse::Ok().json(resp))
}

/// Return the currently-authenticated user's profile.
#[utoipa::path(
    get,
    path = "/users/me",
    tag = "users",
    summary = "Fetch the current user's profile",
    responses(
        (status = 200, description = "The authenticated user", body = crate::models::UserResponse),
        (status = 401, description = "Authentication required", body = common::ErrorResponse),
        (status = 404, description = "User no longer exists (e.g. deleted)", body = common::ErrorResponse),
    ),
    security(("bearer_auth" = [])),
)]
pub async fn get_me(
    locale: RequestLocale,
    user: AuthenticatedUser,
    service: web::Data<UsersService>,
) -> Result<HttpResponse, AppError> {
    let resp = service
        .get(user.id)
        .await
        .map_err(|e| e.with_locale(&locale.0))?;
    Ok(HttpResponse::Ok().json(resp))
}

/// Update the current user's profile.
#[utoipa::path(
    patch,
    path = "/users/me",
    tag = "users",
    summary = "Update the current user's profile",
    request_body(
        content = UpdateProfileRequest,
        example = json!({"display_name": "Ada Lovelace"})
    ),
    responses(
        (status = 200, description = "Profile updated", body = crate::models::UserResponse),
        (status = 401, description = "Authentication required", body = common::ErrorResponse),
        (status = 404, description = "User no longer exists", body = common::ErrorResponse),
        (status = 422, description = "Validation failed", body = common::ErrorResponse),
    ),
    security(("bearer_auth" = [])),
)]
pub async fn update_me(
    locale: RequestLocale,
    user: AuthenticatedUser,
    body: web::Json<UpdateProfileRequest>,
    service: web::Data<UsersService>,
) -> Result<HttpResponse, AppError> {
    let update = body.into_inner();
    update
        .validate()
        .map_err(|e| from_validation_errors(e).with_locale(&locale.0))?;
    let resp = service
        .update_profile(user.id, update)
        .await
        .map_err(|e| e.with_locale(&locale.0))?;
    Ok(HttpResponse::Ok().json(resp))
}

/// Permanently delete the current user's account. Cascades to any rows
/// referencing this user via foreign key.
#[utoipa::path(
    delete,
    path = "/users/me",
    tag = "users",
    summary = "Delete the current user's account",
    responses(
        (status = 204, description = "Account deleted"),
        (status = 401, description = "Authentication required", body = common::ErrorResponse),
        (status = 404, description = "Already deleted", body = common::ErrorResponse),
    ),
    security(("bearer_auth" = [])),
)]
pub async fn delete_me(
    locale: RequestLocale,
    user: AuthenticatedUser,
    service: web::Data<UsersService>,
) -> Result<HttpResponse, AppError> {
    service
        .delete(user.id)
        .await
        .map_err(|e| e.with_locale(&locale.0))?;
    Ok(HttpResponse::NoContent().finish())
}

/// Fetch a specific user by ID. Accessible to the user themselves or to any
/// admin.
#[utoipa::path(
    get,
    path = "/users/{id}",
    tag = "users",
    summary = "Fetch a user by ID (self or admin)",
    params(("id" = Uuid, Path, description = "User UUID", example = "3f2504e0-4f89-11d3-9a0c-0305e82c3301")),
    responses(
        (status = 200, description = "User detail", body = crate::models::UserResponse),
        (status = 401, description = "Authentication required", body = common::ErrorResponse),
        (status = 403, description = "Not self and not admin", body = common::ErrorResponse),
        (status = 404, description = "User not found", body = common::ErrorResponse),
    ),
    security(("bearer_auth" = [])),
)]
pub async fn get_by_id(
    locale: RequestLocale,
    user: AuthenticatedUser,
    path: web::Path<Uuid>,
    service: web::Data<UsersService>,
) -> Result<HttpResponse, AppError> {
    let target_id = path.into_inner();
    if user.id != target_id && !matches!(user.role, Role::Admin) {
        return Err(AppError::forbidden().with_locale(&locale.0));
    }
    let resp = service
        .get(target_id)
        .await
        .map_err(|e| e.with_locale(&locale.0))?;
    Ok(HttpResponse::Ok().json(resp))
}
