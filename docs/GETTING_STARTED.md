# Getting started

This guide walks a new user from a fresh clone to a running, authenticated, localized API in under two minutes on a machine that already has Docker and Git.

## Prerequisites

- Git
- Docker + Docker Compose (v2)

That's it. You do not need Rust installed to run the template — only to develop on it.

## Clone and configure

```bash
git clone https://github.com/monzeromer-lab/rust-api-starter.git my-api
cd my-api
cp .env.example .env
```

Open `.env` and set `JWT_SECRET` to a random value of at least 32 characters. For development the defaults in `.env.example` are otherwise sufficient.

## Run

```bash
docker compose up --build
```

This starts a Postgres container, builds and starts the API. On first run the Rust build step takes a few minutes; subsequent runs reuse the layer cache.

When you see `http server listening`, open:

- Swagger UI: <http://localhost:8080/docs>
- Liveness probe: <http://localhost:8080/health>
- Readiness probe: <http://localhost:8080/ready>

## Smoke test

Register, log in, fetch the current user:

```bash
# Register
curl -X POST http://localhost:8080/auth/register \
  -H 'content-type: application/json' \
  -d '{"email":"ada@example.com","password":"strong-pass-9"}'

# Log in
ACCESS=$(curl -s -X POST http://localhost:8080/auth/login \
  -H 'content-type: application/json' \
  -d '{"email":"ada@example.com","password":"strong-pass-9"}' \
  | jq -r .access_token)

# Protected endpoint
curl http://localhost:8080/users/me -H "authorization: Bearer $ACCESS"
```

## Try the Arabic path

Every error and validation message is localized. Send `Accept-Language: ar` on any request:

```bash
curl -X POST http://localhost:8080/auth/register \
  -H 'content-type: application/json' \
  -H 'accept-language: ar' \
  -d '{"email":"ada@example.com","password":"x"}'
```

The response body contains an Arabic `message`, the `locale` field records which locale was served, and the `Content-Language` response header echoes the resolved locale.

## Development loop (without Docker)

If you prefer to run the API on the host and only the database in Docker:

```bash
docker compose up -d postgres
cargo run --bin rust-api-starter
```

`cargo watch -x run` gives you auto-reload if you have `cargo-watch` installed.

## Next steps

- Add your own domain crate — see [ADDING_A_DOMAIN.md](ADDING_A_DOMAIN.md).
- Deploy to a real server — see [DEPLOYMENT.md](DEPLOYMENT.md).
- Translate into a new language — see [I18N_GUIDE.md](I18N_GUIDE.md).
