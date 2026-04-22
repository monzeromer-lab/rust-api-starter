# Architecture

This document orients a new contributor or reviewer who has just cloned the repo. It focuses on the **why** behind decisions; the **what** is readable in the code itself.

## Crate graph

```
app    ──────────►  api  ──┬──►  auth   ──┐
                           │              │
                           ├──►  users  ──┤
                           │              │
                           ├──────────────┼──►  db   ──►  common
                           │              │
                           └──►  config ──┘
```

Every arrow points to a lower-level dependency; the graph is acyclic and enforced at compile time. Changing `users` never forces a rebuild of `auth`. Changing `common` rebuilds everything — so keep `common` stable.

## Layer responsibilities

| Crate    | Contains                                                             |
|----------|----------------------------------------------------------------------|
| `common` | `AppError`, i18n runtime, `RequestLocale` extractor, validation glue |
| `config` | Env-var parsing, typed `Config` struct                               |
| `db`     | SQLx pool, migration runner                                          |
| `auth`   | JWT service, password hashing, auth handlers, `AuthenticatedUser`    |
| `users`  | Reference CRUD: handlers → service → repository                      |
| `api`    | Route assembly, OpenAPI aggregation, middleware, Swagger UI          |
| `app`    | `main.rs`: configuration, telemetry, server startup                  |

## Three-layer pattern inside domain crates

Each domain crate (`auth`, `users`, plus any you add) is structured as:

```
src/
├── lib.rs          # public re-exports, route registration
├── handlers.rs     # HTTP layer: extract, call service, return
├── service.rs      # business logic, locale-agnostic AppError
├── repository.rs   # SQLx queries
└── models.rs       # DTOs and DB rows
```

The layers don't skip — handlers never touch SQLx, repositories never make authorization decisions. Read any `service.rs` and you'll see every business rule in one place.

## Error handling

`common::AppError` is the one error type returned by every handler. It wraps an `ErrorKind` enum (one variant per HTTP response class: 401, 403, 404, 409, 422, 429, 500) plus an optional `locale`. Handlers attach the locale via `.with_locale(&locale.0)` before returning so that `ResponseError::error_response` can render a localized message through the global `I18n` instance.

The response shape is stable:

```json
{
  "error": {
    "code": "not_found",
    "message": "User غير موجود",
    "locale": "ar",
    "fields": [...],         // only present for 422 validation errors
    "retry_after": 12        // only present for 429
  }
}
```

`code` is a stable English identifier, safe for client-side `switch` statements. `message` is localized. `locale` records which locale was served so the client can detect mismatches.

## i18n flow

1. `I18nMiddleware` parses `Accept-Language`, resolves to a supported locale, attaches `RequestLocale` to request extensions.
2. The handler extracts `RequestLocale` via the `FromRequest` impl.
3. Handler calls a service. Services return `AppError` with `locale = None`.
4. Handler attaches the request's locale: `.map_err(|e| e.with_locale(&loc.0))?`.
5. On response, `AppError::error_response` looks up the Fluent bundle for that locale and formats the message.

No translation files are loaded on the hot path — bundles are compiled once at startup and kept in a lock-free `HashMap<LanguageIdentifier, Arc<FluentBundle>>`.

## Authentication flow

1. `POST /auth/register` → hash password with argon2id, insert, return 201.
2. `POST /auth/login` → verify password, issue JWT + refresh token, store SHA-256 hash of refresh.
3. `POST /auth/refresh` → look up by hash, check `used_at`, mark used, issue new pair.
4. Protected route → `AuthenticatedUser` extractor decodes Bearer token, parses UUID, attaches identity.

Refresh reuse detection: if a token with a non-null `used_at` is presented again, all outstanding tokens for that user are revoked and the caller gets 401.

## Testing strategy

- **Unit tests** live inside each crate with `#[cfg(test)]`. Cover pure logic in `service.rs`.
- **Integration tests** live in `crates/integration-tests/tests/`. Spin up a real Actix server on a random port, hit it with `reqwest`, use a real Postgres.
- Tests share a single Postgres database; isolation comes from unique UUID-based emails.

CI runs both on every push. A separate `i18n parity` job ensures every locale has the same set of keys.

## Extensibility

Adding a new domain crate is a four-step operation — see [ADDING_A_DOMAIN.md](ADDING_A_DOMAIN.md). The architecture is designed so the work of adding `orders` or `inventory` is indistinguishable from copying `users/` and changing names.
