//! Bootstrap: assembles every service and runs the HTTP server.
//!
//! Called by the `app` binary crate with a fully-parsed [`Config`]. Owns
//! responsibility for:
//!
//! - Loading and installing the global [`I18n`] registry from the configured
//!   `LOCALES_DIR`.
//! - Opening and migrating the Postgres pool.
//! - Constructing the domain services.
//! - Building the Actix `App` with all middleware and routes.
//! - Listening until SIGTERM / SIGINT triggers graceful shutdown.

use std::sync::Arc;
use std::time::Duration;

use actix_cors::Cors;
use actix_web::{http, web, App, HttpServer};
use anyhow::{Context, Result};
use auth::{AuthRepository, AuthService, JwtService, SqlxAuthRepository};
use common::{init_i18n, I18n};
use config::Config;
use tracing_actix_web::TracingLogger;
use users::{SqlxUsersRepository, UsersRepository, UsersService};

use crate::middleware::{I18nMiddleware, RequestIdMiddleware, SecurityHeaders};
use crate::{ApiConfig, RateLimits};

/// Run the HTTP server. Returns only when the server has stopped.
pub async fn run(cfg: Config) -> Result<()> {
    tracing::info!("starting rust-api-starter: {}", cfg.redacted_summary());

    let i18n = I18n::load_from_dir(
        &cfg.i18n.locales_dir,
        cfg.i18n.default_locale.clone(),
        cfg.i18n.supported_locales.clone(),
    )
    .with_context(|| {
        format!(
            "failed to load i18n resources from {:?}",
            cfg.i18n.locales_dir
        )
    })?;
    init_i18n(i18n);
    tracing::info!(
        default = %cfg.i18n.default_locale,
        supported = ?cfg.i18n.supported_locales,
        "i18n ready"
    );

    let pool = db::create_pool(&cfg.database.url, cfg.database.pool_max_size).await?;
    if cfg.database.migrate_on_startup {
        db::run_migrations(&pool).await?;
    }

    let jwt = JwtService::new(&cfg.auth.jwt_secret, cfg.auth.access_ttl);
    let auth_repo: Arc<dyn AuthRepository> = Arc::new(SqlxAuthRepository::new(pool.clone()));
    let auth_service = AuthService::new(auth_repo, jwt.clone(), cfg.auth.refresh_ttl);

    let users_repo: Arc<dyn UsersRepository> = Arc::new(SqlxUsersRepository::new(pool.clone()));
    let users_service = UsersService::new(users_repo);

    let pool_data = web::Data::new(pool);
    let auth_data = web::Data::new(auth_service);
    let users_data = web::Data::new(users_service);
    let jwt_data = web::Data::new(jwt);

    let i18n_supported = cfg.i18n.supported_locales.clone();
    let i18n_default = cfg.i18n.default_locale.clone();
    let docs_enabled = cfg.docs.enabled;
    let cors_origins = cfg.cors.allowed_origins.clone();
    let trusted_proxies = Arc::new(cfg.trusted_proxies.clone());
    let rate_limits = RateLimits {
        register_per_minute: cfg.rate_limit.register_per_minute,
        register_burst: cfg.rate_limit.register_burst,
        login_per_minute: cfg.rate_limit.login_per_minute,
        login_burst: cfg.rate_limit.login_burst,
    };
    let bind = (cfg.server.host.clone(), cfg.server.port);

    tracing::info!(host = %bind.0, port = bind.1, "http server listening");

    let api_cfg = ApiConfig {
        docs_enabled,
        rate_limits,
        trusted_proxies: trusted_proxies.clone(),
    };

    HttpServer::new(move || {
        let cors = build_cors(&cors_origins);
        App::new()
            .app_data(pool_data.clone())
            .app_data(auth_data.clone())
            .app_data(users_data.clone())
            .app_data(jwt_data.clone())
            .app_data(web::JsonConfig::default().limit(256 * 1024))
            .wrap(RequestIdMiddleware)
            .wrap(TracingLogger::default())
            .wrap(I18nMiddleware::new(
                i18n_supported.clone(),
                i18n_default.clone(),
            ))
            .wrap(SecurityHeaders)
            .wrap(cors)
            .configure(|scfg| crate::configure(scfg, api_cfg.clone()))
    })
    .bind(bind)?
    .shutdown_timeout(Duration::from_secs(30).as_secs())
    .run()
    .await?;

    Ok(())
}

fn build_cors(origins: &[String]) -> Cors {
    let mut cors = Cors::default()
        .allowed_methods(["GET", "POST", "PATCH", "DELETE", "OPTIONS"])
        .allowed_headers([
            http::header::AUTHORIZATION,
            http::header::ACCEPT,
            http::header::ACCEPT_LANGUAGE,
            http::header::CONTENT_TYPE,
        ])
        .expose_headers([http::header::CONTENT_LANGUAGE])
        .max_age(3600);
    if origins.is_empty() {
        return cors;
    }
    for origin in origins {
        if origin == "*" {
            cors = cors.allow_any_origin();
        } else {
            cors = cors.allowed_origin(origin);
        }
    }
    cors
}
