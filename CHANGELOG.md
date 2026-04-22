# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project
adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [2.0.0] — 2026-04

### Added

- Cargo workspace restructure: seven focused crates (`common`, `config`,
  `db`, `auth`, `users`, `api`, `app`) with a strict acyclic dependency graph.
- First-class internationalization via Mozilla Fluent for user-facing
  messages, shipping with English (default) and Arabic translations.
- `Accept-Language` negotiation middleware that attaches a `RequestLocale`
  to each request and sets `Content-Language` on every response.
- `AppError` with locale-aware rendering and a stable JSON error shape
  `{ "error": { "code", "message", "locale" } }`.
- Refresh-token rotation with reuse detection; tokens stored as SHA-256
  hashes rather than plaintext.
- `utoipa`-generated OpenAPI specification aggregated across domain crates
  and served through Swagger UI at `/docs`.
- Security headers middleware and configurable CORS with a restrictive
  default.
- Per-route rate limiting on `/auth/register` and `/auth/login`.
- Multi-stage `Dockerfile`, `docker-compose.yml`, and a production
  override file.
- Integration test suite covering the full auth flow, users CRUD, i18n
  negotiation, and rate limiting.

### Migrated from 1.x

- **Breaking**: project is now a Cargo workspace. A single-crate layout is
  no longer supported; integrators should adopt the new crate boundaries.
- **Breaking**: error response shape now includes a `locale` field and a
  `fields` array for validation failures.
