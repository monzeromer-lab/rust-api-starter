# Database operations

Day-to-day and emergency procedures for the Postgres instance backing your
deployment. See [CONFIGURATION.md](CONFIGURATION.md) for the environment
variables controlling pool size, URL, and migration behaviour.

## Migrations

Migrations live in `/migrations/` at the workspace root and are embedded
into the binary at compile time via `sqlx::migrate!`.

### Running migrations

**From the binary (default in development):**
```bash
MIGRATE_ON_STARTUP=true rust-api-starter
```
This applies any pending migrations, then starts the server.

**As a one-off job (recommended for production):**
```bash
MIGRATE_ON_STARTUP=true \
DATABASE_URL=postgres://... \
JWT_SECRET=... \
timeout 60 rust-api-starter --help   # binary applies migrations even when --help is requested? No.
```
Better: a tiny wrapper binary or the `sqlx-cli`:

```bash
cargo install sqlx-cli --no-default-features --features postgres,rustls
sqlx migrate run --source migrations
```

### Adding a migration

```bash
sqlx migrate add --source migrations create_orders
# edit migrations/<timestamp>_create_orders.sql
```

Migration filenames follow `YYYYMMDDHHMMSS_name.sql`. Always forward-only
— no down-migrations. If you need to revert, write a new migration that
undoes the change.

### Rollback procedure (emergency)

There is **no automatic rollback**. In an incident:

1. Stop or scale down the new version.
2. Deploy the previous version of the binary.
3. If the previous version cannot tolerate the new schema, write a
   forward migration that removes/renames the incompatible columns and
   deploy that.
4. If data was written under the new schema and is incompatible with the
   old version, restore the latest backup (see below) and replay any
   writes that happened after the backup.

Never run `DROP` against the production database without a tested backup.

### Offline query metadata (`.sqlx/`)

CI builds without a live database, so queries written against
`sqlx::query!` / `sqlx::query_as!` macros need pre-computed metadata.

Regenerate the cache whenever you add or change a query:

```bash
docker compose up -d postgres
export DATABASE_URL=postgres://postgres:postgres@localhost:5432/rust_api_starter
cargo sqlx prepare --workspace
git add .sqlx/
```

CI sets `SQLX_OFFLINE=true`, so it will read from the committed `.sqlx/`
directory and refuse to hit the network.

## Backups

Every production deployment should have automated backups. The template
does not include backup tooling — the approach depends on your Postgres
provider:

| Provider            | Backup method                                  |
|---------------------|------------------------------------------------|
| AWS RDS             | Automated snapshots + point-in-time recovery   |
| GCP Cloud SQL       | Scheduled backups in the console               |
| Supabase            | Daily backups on paid tiers                    |
| Self-hosted         | `pg_dump` on a cron + off-site storage         |

Minimal self-hosted backup (daily, retained 14 days):

```bash
# /etc/cron.daily/pg-backup
pg_dump --format=custom --no-owner "$DATABASE_URL" \
  | openssl enc -aes-256-cbc -pass file:/root/.pgpass.key \
  > "/var/backups/pg-$(date +%F).dump.enc"
find /var/backups -name 'pg-*.dump.enc' -mtime +14 -delete
```

Test your restore procedure at least quarterly. An untested backup is
not a backup.

## Connection strings for managed providers

| Provider         | URL shape                                                                     |
|------------------|-------------------------------------------------------------------------------|
| AWS RDS          | `postgres://user:pass@db.xxx.eu-west-1.rds.amazonaws.com:5432/dbname?sslmode=require` |
| GCP Cloud SQL    | `postgres://user:pass@/dbname?host=/cloudsql/project:region:instance`         |
| Supabase         | `postgres://postgres:pass@db.xxx.supabase.co:5432/postgres`                   |
| Neon             | `postgres://user:pass@xxx.neon.tech/dbname?sslmode=require`                   |
| Railway          | Provided automatically via `${{ Postgres.DATABASE_URL }}` reference variable. |
| Fly.io           | Provided automatically via `DATABASE_URL` secret after `fly postgres attach`. |
| Hetzner / DO     | Standard `postgres://user:pass@host:5432/dbname` with `?sslmode=require`.     |

Always require TLS (`sslmode=require` or `sslmode=verify-full` in prod).
SQLx with the `runtime-tokio-rustls` feature uses rustls under the hood.

## Pool sizing

The `DB_POOL_MAX_SIZE` environment variable controls the upper bound.
Rule of thumb:

- **Starter:** 10 (default) — good for < 1,000 RPS.
- **Medium traffic:** `cpu_cores * 2` to `cpu_cores * 4`.
- **High traffic:** benchmark before tuning; past ~50 connections per
  instance, switch to a connection pooler (PgBouncer) in front.

## Monitoring

Minimum signals to watch:

- Connection pool saturation (`sqlx::Error::PoolTimedOut` in logs).
- Migration job exit code after deploys.
- Replication lag (if using read replicas).
- Slow query log (`log_min_duration_statement = 500` in `postgresql.conf`).

`GET /ready` returns 503 if the pool cannot answer `SELECT 1` — wire
this to your load balancer so unhealthy pods stop taking traffic.
