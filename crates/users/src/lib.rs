//! Users domain: reference CRUD implementation.
//!
//! Acts both as a functional users API and an exemplar of the handler/service/
//! repository three-layer pattern that new domains should copy.

pub mod handlers;
pub mod models;
pub mod repository;
pub mod service;

pub use models::{ListQuery, ListResponse, UpdateProfileRequest, UserResponse};
pub use repository::{SqlxUsersRepository, UsersRepository};
pub use service::UsersService;

/// Register user routes at `/users` on the given Actix service configuration.
pub fn configure_routes(cfg: &mut actix_web::web::ServiceConfig) {
    cfg.service(
        actix_web::web::scope("/users")
            .route("", actix_web::web::get().to(handlers::list))
            .route("/me", actix_web::web::get().to(handlers::get_me))
            .route("/me", actix_web::web::patch().to(handlers::update_me))
            .route("/me", actix_web::web::delete().to(handlers::delete_me))
            .route("/{id}", actix_web::web::get().to(handlers::get_by_id)),
    );
}
