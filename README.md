# rust-api-starter

<p align="center">
  <img src="docs/images/banner.svg" alt="rust-api-starter — production-ready Rust REST API with EN + AR localization" />
</p>

A production-ready Rust REST API workspace with built-in internationalization (English + Arabic).

قالب API جاهز للإنتاج مبني بلغة Rust مع دعم متكامل للعربية والإنجليزية. — [README بالعربية](README.ar.md)

[![CI](https://github.com/monzeromer-lab/rust-api-starter/actions/workflows/ci.yml/badge.svg)](https://github.com/monzeromer-lab/rust-api-starter/actions/workflows/ci.yml)
[![Docker](https://github.com/monzeromer-lab/rust-api-starter/actions/workflows/docker.yml/badge.svg)](https://github.com/monzeromer-lab/rust-api-starter/actions/workflows/docker.yml)
[![Docs](https://github.com/monzeromer-lab/rust-api-starter/actions/workflows/docs.yml/badge.svg)](https://github.com/monzeromer-lab/rust-api-starter/actions/workflows/docs.yml)
![rustc 1.85+](https://img.shields.io/badge/rustc-1.85%2B-informational)
![Cargo workspace](https://img.shields.io/badge/cargo-workspace-orange)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](LICENSE-MIT)
[![GitHub release](https://img.shields.io/github/v/release/monzeromer-lab/rust-api-starter?include_prereleases)](https://github.com/monzeromer-lab/rust-api-starter/releases)

> **Live demo:** _coming at v2.0.0 release_ — `https://rust-api-starter-demo.<your-domain>/docs`

## Features

- **Cargo workspace, 7 focused crates** — strict acyclic dependency graph enforced at compile time.
- **First-class i18n** with Mozilla Fluent. English and Arabic ship by default; adding a language is one folder.
- **Authentication** — registration, login, JWT access tokens, rotating refresh tokens with reuse detection, argon2id password hashing.
- **Role-based access** — `user` and `admin` roles with a first-class `AdminOnly` extractor.
- **PostgreSQL + SQLx** — pool with exponential-backoff retry, compile-time query checking, transactions.
- **OpenAPI 3.0** — generated from Rust types via `utoipa`, served through Swagger UI at `/docs`.
- **Production hardening** — structured tracing with request IDs, security headers, configurable CORS, per-route rate limiting that respects `X-Forwarded-For` from trusted proxies, graceful shutdown.
- **Container-first** — multi-stage Dockerfile with `HEALTHCHECK`, docker-compose for dev and prod, opt-in hot-reload profile.
- **Integration tests** — real HTTP, real Postgres, covering auth, users CRUD, i18n, rate limits, and plural forms.

<p align="center">
  <img src="docs/images/swagger-en.png" alt="Swagger UI showing the /auth endpoints" width="900" />
</p>

## Quick start

```bash
git clone https://github.com/monzeromer-lab/rust-api-starter.git my-api
cd my-api
cp .env.example .env                  # set JWT_SECRET (>= 32 chars)
docker compose up --build
```

Then open <http://localhost:8080/docs> for Swagger UI.

### Locale switching in action

Register a user, log in, and try the same failing request with both locales:

```bash
# English (default)
curl -s -X POST http://localhost:8080/auth/register \
    -H 'content-type: application/json' \
    -d '{"email":"ada@example.com","password":"short"}'
# → { "error": { "code": "validation_failed", "message": "Validation failed", "locale": "en", ... } }

# Arabic — same shape, localized message
curl -s -X POST http://localhost:8080/auth/register \
    -H 'content-type: application/json' \
    -H 'accept-language: ar' \
    -d '{"email":"ada@example.com","password":"short"}'
# → { "error": { "code": "validation_failed", "message": "فشل التحقق من صحة البيانات", "locale": "ar", ... } }
```

<p align="center">
  <img src="docs/images/swagger-ar.png" alt="Swagger UI showing an Arabic error message with Accept-Language: ar" width="900" />
</p>

## Benchmarks

Reference numbers on a 4-core laptop (DB on localhost):

| Metric | Value |
|---|---|
| `/health` throughput | _run `benches/run.sh` to populate_ |
| `/users/me` (authed) p99 | _run `benches/run.sh` to populate_ |
| Cold start | _measured on clean release binary_ |
| i18n lookup per request | < 100 μs (Fluent bundles cached at startup) |

Run your own:

```bash
docker compose up -d
./benches/run.sh
```

## Documentation

| Topic | English | العربية |
|---|---|---|
| Getting started | [GETTING_STARTED.md](docs/GETTING_STARTED.md) | [GETTING_STARTED.ar.md](docs/GETTING_STARTED.ar.md) |
| Configuration reference | [CONFIGURATION.md](docs/CONFIGURATION.md) | [CONFIGURATION.ar.md](docs/CONFIGURATION.ar.md) |
| Deployment recipes | [DEPLOYMENT.md](docs/DEPLOYMENT.md) | [DEPLOYMENT.ar.md](docs/DEPLOYMENT.ar.md) |
| Database operations | [DATABASE.md](docs/DATABASE.md) | — |
| i18n: adding a language | [I18N_GUIDE.md](docs/I18N_GUIDE.md) | [I18N_GUIDE.ar.md](docs/I18N_GUIDE.ar.md) |
| Frequently asked questions | [FAQ.md](docs/FAQ.md) | [FAQ.ar.md](docs/FAQ.ar.md) |
| Architecture (developer) | [ARCHITECTURE.md](docs/ARCHITECTURE.md) | — |
| Adding a new domain (developer) | [ADDING_A_DOMAIN.md](docs/ADDING_A_DOMAIN.md) | — |
| Testing philosophy (developer) | [TESTING.md](docs/TESTING.md) | — |
| Security model (developer) | [SECURITY.md](docs/SECURITY.md) | — |
| Contributing (developer) | [CONTRIBUTING.md](docs/CONTRIBUTING.md) | — |

## Project layout

```
rust-api-starter/
├── crates/
│   ├── common/       # AppError, ErrorResponse, i18n infra, validation helpers
│   ├── config/       # env loading, type-safe Config (incl. rate limits, CORS, proxies)
│   ├── db/           # SQLx pool with backoff, migrations, transaction helpers
│   ├── auth/         # JWT, argon2id, refresh rotation, middleware, handlers
│   ├── users/        # reference CRUD domain
│   ├── api/          # route assembly, OpenAPI, Swagger UI, middleware, bootstrap
│   └── app/          # binary: main.rs (~25 lines)
├── tests/integration/ # workspace-level integration tests
├── migrations/       # SQL migrations (embedded in the binary at compile time)
├── locales/          # Fluent translation files (en, ar)
├── docs/             # user-facing and developer documentation
├── deploy/           # systemd + nginx reference assets
├── benches/          # performance benchmark script
├── .github/workflows # CI, Docker build + publish, GitHub Pages rustdoc
├── Dockerfile, docker-compose.yml, docker-compose.prod.yml
└── .env.example
```

## Contributing

See [docs/CONTRIBUTING.md](docs/CONTRIBUTING.md). Translations (especially non-English) are gladly welcomed — see [docs/I18N_GUIDE.md](docs/I18N_GUIDE.md).

## License

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE) at your option.
