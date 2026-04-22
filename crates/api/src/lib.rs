//! HTTP application assembly.
//!
//! Constructs the route tree, wires middleware, aggregates OpenAPI, and
//! mounts Swagger UI. The binary crate (`app`) calls [`run`] with a parsed
//! [`config::Config`]; this crate is responsible for everything else.

pub mod bootstrap;
pub mod health;
pub mod middleware;
pub mod openapi;

pub use bootstrap::run;

use std::net::IpAddr;
use std::sync::Arc;

use actix_web::web;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

use crate::middleware::rate_limit::LocalizedRateLimit;

/// Per-route rate-limit configuration, sourced from environment variables.
#[derive(Debug, Clone)]
pub struct RateLimits {
    pub register_per_minute: u32,
    pub register_burst: u32,
    pub login_per_minute: u32,
    pub login_burst: u32,
}

impl Default for RateLimits {
    fn default() -> Self {
        Self {
            register_per_minute: 5,
            register_burst: 3,
            login_per_minute: 10,
            login_burst: 5,
        }
    }
}

/// Everything the `api` crate needs to build its route tree.
#[derive(Clone)]
pub struct ApiConfig {
    pub docs_enabled: bool,
    pub rate_limits: RateLimits,
    pub trusted_proxies: Arc<Vec<IpAddr>>,
}

/// Register every route and scope on the given service configuration.
///
/// The caller (`app` crate) registers `web::Data<...>` for services, then
/// passes this call to `App::configure`.
pub fn configure(cfg: &mut web::ServiceConfig, api_cfg: ApiConfig) {
    cfg.service(web::resource("/health").route(web::get().to(health::liveness)))
        .service(web::resource("/ready").route(web::get().to(health::readiness)))
        .service(auth_scope(&api_cfg))
        .service(users_scope());

    if api_cfg.docs_enabled {
        cfg.service(
            SwaggerUi::new("/docs/{_:.*}").url("/docs/openapi.json", openapi::ApiDoc::openapi()),
        );
    }
}

fn auth_scope(cfg: &ApiConfig) -> actix_web::Scope {
    let proxies = cfg.trusted_proxies.clone();
    let register_limit = LocalizedRateLimit::new(
        cfg.rate_limits.register_per_minute,
        cfg.rate_limits.register_burst,
        proxies.clone(),
    );
    let login_limit = LocalizedRateLimit::new(
        cfg.rate_limits.login_per_minute,
        cfg.rate_limits.login_burst,
        proxies,
    );

    web::scope("/auth")
        .service(
            web::resource("/register")
                .wrap(register_limit)
                .route(web::post().to(auth::handlers::register)),
        )
        .service(
            web::resource("/login")
                .wrap(login_limit)
                .route(web::post().to(auth::handlers::login)),
        )
        .service(web::resource("/refresh").route(web::post().to(auth::handlers::refresh)))
}

fn users_scope() -> actix_web::Scope {
    web::scope("/users")
        .service(web::resource("").route(web::get().to(users::handlers::list)))
        .service(
            web::resource("/me")
                .route(web::get().to(users::handlers::get_me))
                .route(web::patch().to(users::handlers::update_me))
                .route(web::delete().to(users::handlers::delete_me)),
        )
        .service(web::resource("/{id}").route(web::get().to(users::handlers::get_by_id)))
}
