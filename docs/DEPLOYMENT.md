# Deployment recipes

The template produces a single binary, a single Docker image, and a handful of YAML files. This document shows how to take those artifacts from your machine to a running production API in three common scenarios.

## Before you deploy

- Generate a production `JWT_SECRET`: `openssl rand -hex 32`.
- Pick a Postgres provider. Managed options are recommended.
- Decide whether to expose Swagger UI (`DOCS_ENABLED=false` is the conservative default for a public API).
- Disable `MIGRATE_ON_STARTUP` and run migrations as a one-off job. Schema changes shouldn't race multiple app instances on boot.

## Recipe 1: VPS with Docker Compose

Target: a single VPS (DigitalOcean Droplet, Hetzner Cloud, Contabo, Linode).

```bash
ssh user@your-server
git clone https://github.com/yourname/my-api.git && cd my-api

# Create a production .env
cat > .env.prod <<'EOF'
POSTGRES_PASSWORD=<random>
JWT_SECRET=<openssl rand -hex 32>
TRUSTED_PROXIES=   # set if behind Cloudflare / load balancer
EOF

docker compose -f docker-compose.yml -f docker-compose.prod.yml --env-file .env.prod up -d
```

Put an nginx or Caddy reverse proxy in front for TLS. Example Caddyfile:

```
api.example.com {
  reverse_proxy localhost:8080
}
```

Caddy handles Let's Encrypt certificates automatically.

## Recipe 2: Fly.io

```bash
fly launch --no-deploy     # initializes fly.toml from the Dockerfile
fly postgres create
fly postgres attach <app-db>
fly secrets set JWT_SECRET=$(openssl rand -hex 32) APP_ENV=production DOCS_ENABLED=false
fly deploy
```

Fly's health checks work against `/health` out of the box. Add `checks.http.path = "/ready"` in `fly.toml` for a more thorough readiness probe.

## Recipe 3: Railway / Render / Heroku-style PaaS

Any platform that deploys containers works. The general steps:

1. Point the platform at your repo.
2. Set environment variables (see [CONFIGURATION.md](CONFIGURATION.md)).
3. Attach a managed Postgres add-on and map its URL to `DATABASE_URL`.
4. Expose port 8080.

The Dockerfile is multi-stage with a non-root runtime, so it works inside every major PaaS without modification.

## Database migrations

Migrations are embedded in the binary via `sqlx::migrate!`. Running the binary with `MIGRATE_ON_STARTUP=true` applies pending migrations. In production, prefer:

```bash
# One-off job, not wired into the long-running app
MIGRATE_ON_STARTUP=true docker run --rm --env-file .env.prod myregistry/rust-api-starter
```

Then run the app with `MIGRATE_ON_STARTUP=false`.

## Zero-downtime updates

- Use a rolling deploy (most platforms do this by default).
- The server listens for SIGTERM and drains in-flight requests up to `shutdown_timeout` (30s by default).
- Keep backwards-compatible migrations during the overlap window.

## Observability

- Logs are JSON in production (controlled by `APP_ENV`). Ship to Loki, Datadog, CloudWatch, or stdout depending on your platform.
- Each request has an `X-Request-Id` response header (added by `tracing-actix-web`) and appears in structured logs.
- Expose `/health` for load-balancer checks and `/ready` for readiness probes.
