//! Shared harness for HTTP-level integration tests.
//!
//! Each test spawns an in-process Actix server bound to a random port,
//! connected to the Postgres instance pointed at by `DATABASE_URL`. Tests
//! use UUID-based emails for parallel isolation.

use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use actix_web::{web, App, HttpServer};
use auth::{AuthRepository, AuthService, JwtService, SqlxAuthRepository};
use common::{init_i18n, I18n};
use db::PgPool;
use once_cell::sync::OnceCell;
use unic_langid::{langid, LanguageIdentifier};
use users::{SqlxUsersRepository, UsersRepository, UsersService};

use api::middleware::{I18nMiddleware, RequestIdMiddleware, SecurityHeaders};
use api::{ApiConfig, RateLimits};

static I18N_INIT: OnceCell<()> = OnceCell::new();
static POOL_INIT: OnceCell<PgPool> = OnceCell::new();

fn locales_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("workspace root")
        .join("locales")
}

pub fn database_url() -> String {
    std::env::var("DATABASE_URL").expect(
        "DATABASE_URL must be set for integration tests — \
         start Postgres (docker-compose up -d postgres) and set DATABASE_URL",
    )
}

async fn shared_pool() -> PgPool {
    if let Some(p) = POOL_INIT.get() {
        return p.clone();
    }
    let url = database_url();
    let pool = db::create_pool(&url, 10).await.expect("pool");
    db::run_migrations(&pool).await.expect("migrations");
    let _ = sqlx::query("TRUNCATE TABLE refresh_tokens, users RESTART IDENTITY CASCADE")
        .execute(&pool)
        .await;
    let _ = POOL_INIT.set(pool.clone());
    pool
}

pub fn ensure_i18n() {
    I18N_INIT.get_or_init(|| {
        let i18n = I18n::load_from_dir(
            locales_dir(),
            langid!("en"),
            vec![langid!("en"), langid!("ar")],
        )
        .expect("load i18n for tests");
        init_i18n(i18n);
    });
}

pub struct TestApp {
    pub base_url: String,
    pub client: reqwest::Client,
    pub pool: PgPool,
}

impl TestApp {
    pub async fn spawn() -> Self {
        ensure_i18n();
        let pool = shared_pool().await;

        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let port = listener.local_addr().expect("local addr").port();
        let base_url = format!("http://127.0.0.1:{port}");

        let jwt = JwtService::new(
            "test-secret-that-is-at-least-thirty-two-characters-long",
            Duration::from_secs(900),
        );
        let auth_repo: Arc<dyn AuthRepository> = Arc::new(SqlxAuthRepository::new(pool.clone()));
        let auth_service = AuthService::new(auth_repo, jwt.clone(), Duration::from_secs(7 * 86400));
        let users_repo: Arc<dyn UsersRepository> = Arc::new(SqlxUsersRepository::new(pool.clone()));
        let users_service = UsersService::new(users_repo);

        let pool_data = web::Data::new(pool.clone());
        let auth_data = web::Data::new(auth_service);
        let users_data = web::Data::new(users_service);
        let jwt_data = web::Data::new(jwt);

        let supported = vec![langid!("en"), langid!("ar")];
        let default_locale: LanguageIdentifier = langid!("en");

        let api_cfg = ApiConfig {
            docs_enabled: false,
            rate_limits: RateLimits::default(),
            trusted_proxies: Arc::new(Vec::new()),
        };

        let server = HttpServer::new(move || {
            App::new()
                .app_data(pool_data.clone())
                .app_data(auth_data.clone())
                .app_data(users_data.clone())
                .app_data(jwt_data.clone())
                .wrap(RequestIdMiddleware)
                .wrap(I18nMiddleware::new(
                    supported.clone(),
                    default_locale.clone(),
                ))
                .wrap(SecurityHeaders)
                .configure(|scfg| api::configure(scfg, api_cfg.clone()))
        })
        .listen(listener)
        .expect("listen")
        .shutdown_timeout(1)
        .disable_signals()
        .workers(1)
        .run();

        actix_web::rt::spawn(server);

        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(10))
            .build()
            .expect("client");

        Self {
            base_url,
            client,
            pool,
        }
    }

    pub fn url(&self, path: &str) -> String {
        format!("{}{path}", self.base_url)
    }

    pub async fn register_and_login(&self, email: &str, password: &str) -> LoginHandle {
        let resp = self
            .client
            .post(self.url("/auth/register"))
            .json(&serde_json::json!({ "email": email, "password": password }))
            .send()
            .await
            .expect("register");
        assert_eq!(
            resp.status(),
            reqwest::StatusCode::CREATED,
            "register should succeed: {}",
            resp.text().await.unwrap_or_default()
        );

        let login = self
            .client
            .post(self.url("/auth/login"))
            .json(&serde_json::json!({ "email": email, "password": password }))
            .send()
            .await
            .expect("login");
        assert_eq!(login.status(), reqwest::StatusCode::OK);
        let body: serde_json::Value = login.json().await.expect("login body");
        LoginHandle {
            access_token: body["access_token"].as_str().unwrap().to_string(),
            refresh_token: body["refresh_token"].as_str().unwrap().to_string(),
        }
    }

    /// Promote a registered user to admin role (for tests that need admin access).
    pub async fn promote_to_admin(&self, email: &str) {
        sqlx::query("UPDATE users SET role = 'admin' WHERE email = $1")
            .bind(email)
            .execute(&self.pool)
            .await
            .expect("promote to admin");
    }
}

pub struct LoginHandle {
    pub access_token: String,
    pub refresh_token: String,
}

pub fn unique_email() -> String {
    format!("user-{}@example.test", uuid::Uuid::new_v4())
}
