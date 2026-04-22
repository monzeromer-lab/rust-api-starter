# syntax=docker/dockerfile:1.7

# Stage 1: plan cacheable dependency build.
FROM lukemathwalker/cargo-chef:latest-rust-1 AS chef
WORKDIR /build

FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

# Stage 2: compile dependencies (cached independently of source changes).
FROM chef AS builder
COPY --from=planner /build/recipe.json recipe.json
RUN cargo chef cook --release --recipe-path recipe.json --bin rust-api-starter
COPY . .
RUN cargo build --release --bin rust-api-starter

# Stage 3: tiny, non-root runtime image.
FROM debian:bookworm-slim AS runtime
RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates curl \
 && rm -rf /var/lib/apt/lists/* \
 && useradd --system --uid 1000 --shell /usr/sbin/nologin app
USER app
WORKDIR /app
COPY --from=builder /build/target/release/rust-api-starter /usr/local/bin/rust-api-starter
COPY --chown=app:app locales /app/locales
ENV LOCALES_DIR=/app/locales \
    HOST=0.0.0.0 \
    PORT=8080
EXPOSE 8080
HEALTHCHECK --interval=30s --timeout=5s --start-period=15s --retries=3 \
    CMD curl -fsS http://127.0.0.1:8080/health || exit 1
ENTRYPOINT ["rust-api-starter"]
