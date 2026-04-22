//! Type-safe configuration loaded from environment variables.
//!
//! Call [`Config::from_env`] once at application startup. Missing or invalid
//! required variables produce a [`ConfigError`] describing what's wrong.

use std::env;
use std::net::IpAddr;
use std::path::PathBuf;
use std::time::Duration;

use serde::Deserialize;
use thiserror::Error;
use unic_langid::LanguageIdentifier;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AppEnv {
    Development,
    Test,
    Production,
}

impl AppEnv {
    pub fn is_prod(&self) -> bool {
        matches!(self, AppEnv::Production)
    }
    pub fn is_dev(&self) -> bool {
        matches!(self, AppEnv::Development)
    }
}

impl std::str::FromStr for AppEnv {
    type Err = ConfigError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_ascii_lowercase().as_str() {
            "dev" | "development" => Ok(AppEnv::Development),
            "test" | "testing" => Ok(AppEnv::Test),
            "prod" | "production" => Ok(AppEnv::Production),
            other => Err(ConfigError::Invalid {
                var: "APP_ENV",
                reason: format!("unknown value '{other}'"),
            }),
        }
    }
}

#[derive(Debug, Clone)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
}

#[derive(Debug, Clone)]
pub struct DatabaseConfig {
    pub url: String,
    pub pool_max_size: u32,
    pub migrate_on_startup: bool,
}

#[derive(Debug, Clone)]
pub struct AuthConfig {
    pub jwt_secret: String,
    pub access_ttl: Duration,
    pub refresh_ttl: Duration,
}

#[derive(Debug, Clone)]
pub struct DocsConfig {
    pub enabled: bool,
}

#[derive(Debug, Clone)]
pub struct I18nConfig {
    pub default_locale: LanguageIdentifier,
    pub supported_locales: Vec<LanguageIdentifier>,
    pub locales_dir: PathBuf,
}

#[derive(Debug, Clone)]
pub struct CorsConfig {
    pub allowed_origins: Vec<String>,
}

/// Per-route rate-limit configuration.
#[derive(Debug, Clone)]
pub struct RateLimitConfig {
    pub register_per_minute: u32,
    pub register_burst: u32,
    pub login_per_minute: u32,
    pub login_burst: u32,
}

impl Default for RateLimitConfig {
    fn default() -> Self {
        Self {
            register_per_minute: 5,
            register_burst: 3,
            login_per_minute: 10,
            login_burst: 5,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Config {
    pub app_env: AppEnv,
    pub server: ServerConfig,
    pub database: DatabaseConfig,
    pub auth: AuthConfig,
    pub docs: DocsConfig,
    pub i18n: I18nConfig,
    pub cors: CorsConfig,
    pub rate_limit: RateLimitConfig,
    pub trusted_proxies: Vec<IpAddr>,
}

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("required environment variable not set: {0}")]
    Missing(&'static str),

    #[error("invalid environment variable {var}: {reason}")]
    Invalid { var: &'static str, reason: String },
}

impl Config {
    /// Load configuration from the process environment. In development, loads
    /// `.env` from the current directory first (no-op if absent). Validates
    /// required values before returning.
    pub fn from_env() -> Result<Self, ConfigError> {
        let _ = dotenvy::dotenv();

        let app_env = optional_str("APP_ENV")?
            .map(|s| s.parse::<AppEnv>())
            .transpose()?
            .unwrap_or(AppEnv::Development);

        let host = optional_str("HOST")?.unwrap_or_else(|| "0.0.0.0".into());
        let port = optional_u16("PORT")?.unwrap_or(8080);

        let database_url = required_str("DATABASE_URL")?;
        let pool_max_size = optional_u32("DB_POOL_MAX_SIZE")?.unwrap_or(10);
        let migrate_default = !app_env.is_prod();
        let migrate_on_startup = optional_bool("MIGRATE_ON_STARTUP")?.unwrap_or(migrate_default);

        let jwt_secret = required_str("JWT_SECRET")?;
        if jwt_secret.len() < 32 {
            return Err(ConfigError::Invalid {
                var: "JWT_SECRET",
                reason: "must be at least 32 characters".into(),
            });
        }
        let access_ttl =
            Duration::from_secs(optional_u64("JWT_ACCESS_TTL_SECONDS")?.unwrap_or(15 * 60));
        let refresh_ttl =
            Duration::from_secs(optional_u64("JWT_REFRESH_TTL_SECONDS")?.unwrap_or(7 * 86_400));

        let docs_enabled = optional_bool("DOCS_ENABLED")?.unwrap_or(true);

        let default_locale: LanguageIdentifier = optional_str("DEFAULT_LOCALE")?
            .unwrap_or_else(|| "en".into())
            .parse()
            .map_err(|e| ConfigError::Invalid {
                var: "DEFAULT_LOCALE",
                reason: format!("{e}"),
            })?;
        let supported_raw = optional_str("SUPPORTED_LOCALES")?.unwrap_or_else(|| "en,ar".into());
        let mut supported_locales = Vec::new();
        for token in supported_raw
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            let id: LanguageIdentifier = token.parse().map_err(|e| ConfigError::Invalid {
                var: "SUPPORTED_LOCALES",
                reason: format!("{token}: {e}"),
            })?;
            supported_locales.push(id);
        }
        if !supported_locales.contains(&default_locale) {
            supported_locales.insert(0, default_locale.clone());
        }
        let locales_dir = optional_str("LOCALES_DIR")?
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("locales"));

        let cors_origins = optional_str("CORS_ALLOWED_ORIGINS")?
            .map(|s| {
                s.split(',')
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_string)
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();

        let trusted_proxies_raw = optional_str("TRUSTED_PROXIES")?.unwrap_or_default();
        let mut trusted_proxies: Vec<IpAddr> = Vec::new();
        for token in trusted_proxies_raw
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            let ip: IpAddr = token.parse().map_err(|e| ConfigError::Invalid {
                var: "TRUSTED_PROXIES",
                reason: format!("{token}: {e}"),
            })?;
            trusted_proxies.push(ip);
        }

        let rate_limit = RateLimitConfig {
            register_per_minute: optional_u32("RATE_LIMIT_REGISTER_PER_MINUTE")?.unwrap_or(5),
            register_burst: optional_u32("RATE_LIMIT_REGISTER_BURST")?.unwrap_or(3),
            login_per_minute: optional_u32("RATE_LIMIT_LOGIN_PER_MINUTE")?.unwrap_or(10),
            login_burst: optional_u32("RATE_LIMIT_LOGIN_BURST")?.unwrap_or(5),
        };

        Ok(Config {
            app_env,
            server: ServerConfig { host, port },
            database: DatabaseConfig {
                url: database_url,
                pool_max_size,
                migrate_on_startup,
            },
            auth: AuthConfig {
                jwt_secret,
                access_ttl,
                refresh_ttl,
            },
            docs: DocsConfig {
                enabled: docs_enabled,
            },
            i18n: I18nConfig {
                default_locale,
                supported_locales,
                locales_dir,
            },
            cors: CorsConfig {
                allowed_origins: cors_origins,
            },
            rate_limit,
            trusted_proxies,
        })
    }

    /// Summary for startup logging. Secrets are redacted.
    pub fn redacted_summary(&self) -> String {
        format!(
            "app_env={:?} host={} port={} db_pool_max={} migrate_on_startup={} \
             default_locale={} supported_locales={:?} docs_enabled={} access_ttl={:?} refresh_ttl={:?}",
            self.app_env,
            self.server.host,
            self.server.port,
            self.database.pool_max_size,
            self.database.migrate_on_startup,
            self.i18n.default_locale,
            self.i18n.supported_locales,
            self.docs.enabled,
            self.auth.access_ttl,
            self.auth.refresh_ttl,
        )
    }
}

fn required_str(var: &'static str) -> Result<String, ConfigError> {
    match env::var(var) {
        Ok(v) if !v.is_empty() => Ok(v),
        _ => Err(ConfigError::Missing(var)),
    }
}

fn optional_str(var: &'static str) -> Result<Option<String>, ConfigError> {
    match env::var(var) {
        Ok(v) if !v.is_empty() => Ok(Some(v)),
        _ => Ok(None),
    }
}

fn optional_u16(var: &'static str) -> Result<Option<u16>, ConfigError> {
    optional_str(var)?
        .map(|s| {
            s.parse::<u16>().map_err(|e| ConfigError::Invalid {
                var,
                reason: e.to_string(),
            })
        })
        .transpose()
}

fn optional_u32(var: &'static str) -> Result<Option<u32>, ConfigError> {
    optional_str(var)?
        .map(|s| {
            s.parse::<u32>().map_err(|e| ConfigError::Invalid {
                var,
                reason: e.to_string(),
            })
        })
        .transpose()
}

fn optional_u64(var: &'static str) -> Result<Option<u64>, ConfigError> {
    optional_str(var)?
        .map(|s| {
            s.parse::<u64>().map_err(|e| ConfigError::Invalid {
                var,
                reason: e.to_string(),
            })
        })
        .transpose()
}

fn optional_bool(var: &'static str) -> Result<Option<bool>, ConfigError> {
    optional_str(var)?
        .map(|s| match s.to_ascii_lowercase().as_str() {
            "1" | "true" | "yes" | "on" => Ok(true),
            "0" | "false" | "no" | "off" => Ok(false),
            other => Err(ConfigError::Invalid {
                var,
                reason: format!("expected boolean, got '{other}'"),
            }),
        })
        .transpose()
}
