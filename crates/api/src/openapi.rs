//! Aggregated OpenAPI specification for the whole API.
//!
//! Adds a `bearer_auth` security scheme and stitches together path items and
//! component schemas from every domain crate.

use utoipa::{
    openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme},
    Modify, OpenApi,
};

pub struct SecurityAddon;

impl Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        let components = openapi
            .components
            .as_mut()
            .expect("OpenApi components must be present for SecurityAddon to run");
        components.add_security_scheme(
            "bearer_auth",
            SecurityScheme::Http(
                HttpBuilder::new()
                    .scheme(HttpAuthScheme::Bearer)
                    .bearer_format("JWT")
                    .description(Some("Access token obtained from /auth/login"))
                    .build(),
            ),
        );
    }
}

#[derive(OpenApi)]
#[openapi(
    info(
        title = "rust-api-starter",
        version = "2.0.0",
        description = "Production-ready Rust REST API template with built-in EN/AR i18n.",
    ),
    paths(
        auth::handlers::register,
        auth::handlers::login,
        auth::handlers::refresh,
        users::handlers::list,
        users::handlers::get_me,
        users::handlers::update_me,
        users::handlers::delete_me,
        users::handlers::get_by_id,
    ),
    components(schemas(
        auth::models::RegisterRequest,
        auth::models::RegisteredUser,
        auth::models::LoginRequest,
        auth::models::RefreshRequest,
        auth::models::AuthTokens,
        auth::models::Role,
        users::models::UserResponse,
        users::models::UpdateProfileRequest,
        users::models::ListQuery,
        users::models::ListResponse,
        common::ErrorResponse,
        common::ErrorBody,
        common::FieldError,
    )),
    tags(
        (name = "auth", description = "Authentication"),
        (name = "users", description = "User management"),
    ),
    modifiers(&SecurityAddon),
)]
pub struct ApiDoc;
