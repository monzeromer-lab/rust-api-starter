# Testing

## Layers

- **Unit tests** live inside each crate, under `#[cfg(test)]` modules. They cover pure logic (e.g. locale negotiation rules, password strength checks) and never touch a database.
- **Integration tests** live in `crates/integration-tests/tests/`. They spin up a real Actix server and hit it with `reqwest` against a real Postgres database.

Run everything:

```bash
# Unit + integration, requires DATABASE_URL for integration tests
DATABASE_URL=postgres://postgres:postgres@localhost:5432/rust_api_starter cargo test --workspace
```

Unit only, no DB required:

```bash
cargo test --workspace --lib
```

## Two isolation strategies

Integration tests under `tests/integration/` use **two complementary
isolation strategies**, each suited to a different layer:

1. **HTTP integration tests** (`auth_flow`, `users_crud`, `i18n`,
   `rate_limit`) spawn an in-process Actix server that owns its own
   connection pool. Tests use UUID-based unique emails for isolation —
   they cannot share a transaction with the server because the server
   holds its own connections. This is the PRD-practical interpretation
   of "isolated test database".

2. **Service-level tests** (`db_transactional`) call repositories and
   services directly and wrap each test in a transaction that is rolled
   back at the end. Demonstrates the PRD-literal "transaction rollback"
   pattern and is the preferred style for fast feedback on repository
   or service changes.

Both styles live side-by-side; pick the one that matches what you're
verifying.

## Integration test prerequisites

```bash
docker compose up -d postgres
export DATABASE_URL=postgres://postgres:postgres@localhost:5432/rust_api_starter
cargo test -p integration-tests
```

The first test to run per process truncates `users` and `refresh_tokens` once, then every test uses UUID-based emails so parallel runs don't collide.

## What the integration suite covers

| File | Scenario |
|---|---|
| `auth_flow.rs` | register → login → protected access → refresh → protected access |
| `auth_flow.rs` | missing/invalid Bearer tokens get 401 |
| `auth_flow.rs` | unknown user and wrong password both produce 401 (no enumeration) |
| `auth_flow.rs` | refresh-token reuse returns 401 and invalidates the session |
| `auth_flow.rs` | weak password (no digit) is rejected as 422 |
| `users_crud.rs` | `/users/me` GET/PATCH/DELETE round-trip |
| `users_crud.rs` | `GET /users` requires admin; promoted user gets the list |
| `i18n.rs` | default locale is English |
| `i18n.rs` | `Accept-Language: ar` returns Arabic |
| `i18n.rs` | unsupported locale falls back to English |
| `i18n.rs` | weighted `Accept-Language` picks the highest supported |
| `rate_limit.rs` | `/auth/register` returns 429 after a burst |

## Manual smoke checklist

After a deployment, run through:

- `GET /health` returns 200
- `GET /ready` returns 200 (requires DB connectivity)
- Register a user; expect 201
- Log in; expect 200 with `access_token` and `refresh_token`
- Call `GET /users/me` with the token; expect 200 with the user
- Call `GET /users/me` without a token; expect 401
- Send `Accept-Language: ar` on a failing request; expect Arabic `message` and `Content-Language: ar`
- Toggle `Accept-Language: fr` on the same request; expect English fallback
- Swagger UI loads at `/docs` (if `DOCS_ENABLED=true`)

## CI

`.github/workflows/ci.yml` runs five jobs on every push: `fmt`, `clippy`, `test` (with Postgres service container), `i18n parity`, and `cargo audit`. All must pass before merge.

## Debugging a failing test

- Set `RUST_LOG=debug` to see request-level logs.
- For intermittent failures, run with `--nocapture` to see test output inline: `cargo test -p integration-tests -- --nocapture`.
- If a test deadlocks, check whether the rate-limiter state from a previous test is leaking — each `TestApp::spawn` creates an independent rate-limiter, so this should not happen.
