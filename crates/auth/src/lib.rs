//! Authentication domain.
//!
//! Exposes the JWT service, password hasher, repository, business-logic
//! service, HTTP handlers, and request extractors used to identify and
//! authorize users.

pub mod handlers;
pub mod jwt;
pub mod middleware;
pub mod models;
pub mod password;
pub mod repository;
pub mod service;

pub use jwt::{Claims, JwtError, JwtService};
pub use middleware::{AdminOnly, AuthenticatedUser};
pub use models::{
    AuthTokens, LoginRequest, RefreshRequest, RegisterRequest, RegisteredUser, Role, User,
};
pub use repository::{AuthRepository, SqlxAuthRepository, StoredRefreshToken};
pub use service::AuthService;

/// Register auth routes at `/auth` on the given Actix service configuration.
pub fn configure_routes(cfg: &mut actix_web::web::ServiceConfig) {
    cfg.service(
        actix_web::web::scope("/auth")
            .route("/register", actix_web::web::post().to(handlers::register))
            .route("/login", actix_web::web::post().to(handlers::login))
            .route("/refresh", actix_web::web::post().to(handlers::refresh)),
    );
}
