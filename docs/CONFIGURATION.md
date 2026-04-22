# Configuration reference

All configuration comes from environment variables. In development, a `.env` file at the workspace root is loaded automatically via `dotenvy` (no-op in other environments). The application fails fast at startup if required variables are missing or invalid.

## Required variables

| Variable       | Notes                                              |
|----------------|----------------------------------------------------|
| `DATABASE_URL` | Postgres connection string.                        |
| `JWT_SECRET`   | Must be ≥ 32 characters. Used for HS256 signing.   |

## Optional variables

| Variable                   | Default       | Notes                                                        |
|----------------------------|---------------|--------------------------------------------------------------|
| `APP_ENV`                  | `development` | `development`, `test`, or `production`.                      |
| `HOST`                     | `0.0.0.0`     | Bind address.                                                |
| `PORT`                     | `8080`        | TCP port.                                                    |
| `RUST_LOG`                 | `info`        | `tracing-subscriber` filter expression.                      |
| `DB_POOL_MAX_SIZE`         | `10`          | Max SQLx connections.                                        |
| `MIGRATE_ON_STARTUP`       | `true` in dev / `false` in prod | Run embedded migrations on boot.              |
| `JWT_ACCESS_TTL_SECONDS`   | `900`         | 15 minutes.                                                  |
| `JWT_REFRESH_TTL_SECONDS`  | `604800`      | 7 days.                                                      |
| `DOCS_ENABLED`             | `true`        | Serve Swagger UI at `/docs`.                                 |
| `DEFAULT_LOCALE`           | `en`          | Fallback locale.                                             |
| `SUPPORTED_LOCALES`        | `en,ar`       | Comma-separated BCP-47 tags.                                 |
| `LOCALES_DIR`              | `./locales`   | Directory containing `<locale>/<domain>.ftl` files.          |
| `CORS_ALLOWED_ORIGINS`     | _(empty)_     | Comma-separated origins, or `*`. Empty = no cross-origin.    |
| `TRUSTED_PROXIES`          | _(empty)_     | Comma-separated CIDRs/IPs. For future use with `X-Forwarded-For`. |

## Production recommendations

- Set `APP_ENV=production`, `RUST_LOG=info`, and `DOCS_ENABLED=false` unless you explicitly want the public Swagger UI.
- Run migrations in a dedicated job with `MIGRATE_ON_STARTUP=false` on the app itself.
- Generate `JWT_SECRET` with a cryptographically-secure source (`openssl rand -hex 32`).
- Keep `CORS_ALLOWED_ORIGINS` narrow.
- Use a managed Postgres (RDS, Cloud SQL, Hetzner, Supabase, etc.) unless you have operational capacity for self-hosted Postgres.
