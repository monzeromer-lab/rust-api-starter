# FAQ

## Why Actix Web and not Axum?

Actix Web is mature, battle-tested, and the author uses it in production client work. The layering pattern here would work in Axum with minor middleware differences.

## Why SQLx and not Diesel or SeaORM?

SQLx gives compile-time SQL validation and is async-native. No ORM abstraction gives you faster query iteration than writing the SQL directly. The tradeoff is that compile-time validation needs a live database or prepared `.sqlx/` cache — this template uses the runtime form to stay buildable without DB access.

## Why a workspace with 7 crates for a starter template?

Because the starter is meant to grow into real projects. A single-crate template works until the project has 50 files, then every change triggers a full rebuild. The workspace layout keeps incremental builds fast and forces the layered architecture from day one.

## Can I remove crates I don't need?

Yes. If your project doesn't need the `users` reference domain, delete `crates/users/`, remove it from the workspace members in the root `Cargo.toml`, and remove the `users::configure` call from the `api` crate. The workspace is designed to be customized.

## Why Fluent and not a simple key-value JSON approach?

Fluent handles plurals, gender, and interpolation correctly across languages in a way that `serde_json::Value` lookups do not. For English and Arabic specifically, Arabic has six plural forms (zero, one, two, few, many, other) and grammatical gender — a naive dictionary approach produces broken text.

## Does i18n slow down the hot path?

No. Fluent bundles are compiled once at startup. Per-request lookup is a HashMap access plus message formatting — under 100μs on typical hardware. The middleware that parses `Accept-Language` runs in constant time.

## Why is the OpenAPI description English-only?

Because API docs are read by developers, and developer fluency in English is a reasonable base assumption for a backend template. Translating rustdoc and OpenAPI triples the maintenance surface for minimal user benefit.

## How do I add admin endpoints?

Add routes that take `AdminOnly` as a handler argument. Example in `crates/users/src/handlers.rs::list` — the `AdminOnly` extractor returns 403 automatically for non-admins.

## Can I use MySQL / SQLite instead of Postgres?

Not out of the box. Switching requires replacing SQLx's `postgres` feature with `mysql` or `sqlite`, rewriting migrations (some SQL is Postgres-specific — `gen_random_uuid()`, `UUID` type), and removing Postgres-specific types in `db/src/pool.rs`. Multi-database support is on the v3.0 roadmap.

## How do I issue long-lived service tokens?

Not supported by the built-in `/auth/login`. Two options: (1) issue JWTs directly using `JwtService::issue_access` from a CLI tool you add; (2) add an API-key table and extractor that maps keys to user IDs. Both are outside the template's v2.0 scope.
