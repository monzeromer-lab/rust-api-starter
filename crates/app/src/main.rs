//! Binary entry point. Loads configuration, initializes telemetry, and hands
//! control to [`api::run`]. Everything else (pool, migrations, services,
//! middleware, routing) lives in the `api` crate.

use anyhow::{Context, Result};
use config::{AppEnv, Config};
use tracing_subscriber::{fmt, prelude::*, EnvFilter};

#[actix_web::main]
async fn main() -> Result<()> {
    let _ = dotenvy::dotenv();
    let cfg = Config::from_env().context("failed to load configuration")?;
    init_tracing(&cfg.app_env);
    api::run(cfg).await
}

fn init_tracing(env: &AppEnv) {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    let registry = tracing_subscriber::registry().with(filter);
    if env.is_prod() {
        registry.with(fmt::layer().json()).init();
    } else {
        registry.with(fmt::layer().pretty()).init();
    }
}
