# Adding a new domain crate

Suppose you need an `orders` domain. Here is the full recipe.

## 1. Create the crate

```bash
cargo new --lib crates/orders --name rust-api-starter-orders
```

Rename the library target so external imports are just `orders`:

```toml
# crates/orders/Cargo.toml
[package]
name = "rust-api-starter-orders"
edition.workspace = true
version.workspace = true
license.workspace = true
authors.workspace = true
repository.workspace = true

[lib]
name = "orders"
path = "src/lib.rs"

[dependencies]
common.workspace = true
db.workspace = true
auth.workspace = true
actix-web.workspace = true
sqlx.workspace = true
serde.workspace = true
tracing.workspace = true
uuid.workspace = true
chrono.workspace = true
validator.workspace = true
utoipa.workspace = true
```

## 2. Register in the workspace

Add `"crates/orders"` to the `members` array in the root `Cargo.toml`. Add the internal dep line to `[workspace.dependencies]`:

```toml
orders = { path = "crates/orders", package = "rust-api-starter-orders" }
```

## 3. Three-layer skeleton

Copy the shape of `crates/users/` — five files: `lib.rs`, `handlers.rs`, `service.rs`, `repository.rs`, `models.rs`.

Minimal `lib.rs`:

```rust
pub mod handlers;
pub mod models;
pub mod repository;
pub mod service;

pub use service::OrdersService;
pub use repository::OrdersRepository;
```

## 4. Wire into the api crate

In `crates/api/Cargo.toml`:

```toml
orders.workspace = true
```

In `crates/api/src/lib.rs`:

```rust
fn orders_scope() -> actix_web::Scope {
    web::scope("/orders")
        .service(web::resource("").route(web::post().to(orders::handlers::create)))
        .service(web::resource("/{id}").route(web::get().to(orders::handlers::get)))
}

pub fn configure(cfg: &mut web::ServiceConfig, docs_enabled: bool) {
    // ...
    cfg.service(auth_scope())
        .service(users_scope())
        .service(orders_scope());
    // ...
}
```

Add the new schemas to the OpenAPI aggregation in `crates/api/src/openapi.rs`.

## 5. Wire into main.rs

In `crates/app/src/main.rs`:

```rust
let orders_service = OrdersService::new(OrdersRepository::new(pool.clone()));
let orders_data = web::Data::new(orders_service);

// inside HttpServer::new(move || ...)
App::new()
    .app_data(orders_data.clone())
    // ...
```

## 6. Migration

Add a new SQL file under `migrations/`:

```sql
-- migrations/20260102000001_create_orders.sql
CREATE TABLE IF NOT EXISTS orders (
    id         UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id    UUID        NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    total      NUMERIC     NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
```

Migrations are embedded at compile time via `sqlx::migrate!` in the `db` crate, so no further wiring is needed.

## 7. Localize errors

Add keys to `locales/en/errors.ftl` and `locales/ar/errors.ftl` if your new errors introduce new codes. Reference them from `AppError::fluent_key`-style extensions only when needed — most domain errors reuse `error-not-found`, `error-conflict`, `error-forbidden`, etc.

## 8. Write tests

Add `crates/integration-tests/tests/orders_crud.rs` following the shape of `users_crud.rs`. Run:

```bash
cargo test -p integration-tests --test orders_crud
```

## 9. Document

Update `README.md` if the new domain is a major user-facing feature. Most domain additions don't require README changes — OpenAPI at `/docs` is the canonical reference.

---

That's it. The workspace graph, migration runner, i18n, auth middleware, and OpenAPI aggregation all absorb the new crate without changes to their own code.
