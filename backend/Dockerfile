# syntax=docker/dockerfile:1

# ---- Base: Rust toolchain + cargo-chef for dependency layer caching ----
FROM rust:1.95-slim-trixie AS chef
RUN cargo install cargo-chef --locked --version 0.1.78
WORKDIR /app

# ---- Plan: compute a recipe of dependencies only ----
FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

# ---- Build: compile dependencies (cached), then the app ----
FROM chef AS builder
# Compile-time-checked queries use the committed .sqlx/ data; no database needed to build.
ENV SQLX_OFFLINE=true
COPY --from=planner /app/recipe.json recipe.json
RUN cargo chef cook --release --recipe-path recipe.json
COPY . .
RUN cargo build --release --locked --bin lava-up

# ---- Dev: toolchain image for `docker compose up` and in-container tests ----
# The source is bind-mounted at /app; target/ and the cargo registry live in
# named volumes (see docker-compose.yml), so incremental build output stays
# inside Docker instead of on the host. Not used for production.
FROM chef AS dev
RUN apt-get update \
    && apt-get install -y --no-install-recommends curl \
    && rm -rf /var/lib/apt/lists/* \
    && rustup component add clippy rustfmt \
    && cargo install sqlx-cli --locked --version 0.9.1 --no-default-features --features rustls,postgres \
    && cargo install cargo-audit --locked --version 0.23.0 \
    && rm -rf /usr/local/cargo/registry
# GNU ld runs out of memory linking the test binaries in parallel; mold links
# them with a fraction of the memory and time.
RUN apt-get update \
    && apt-get install -y --no-install-recommends mold \
    && rm -rf /var/lib/apt/lists/*
ENV SQLX_OFFLINE=true \
    RUSTFLAGS="-C link-arg=-fuse-ld=mold" \
    APP_HOST=0.0.0.0 \
    APP_PORT=8080
EXPOSE 8080
CMD ["cargo", "run", "--bin", "lava-up", "--", "serve"]

# ---- Runtime: small image, non-root user ----
FROM debian:trixie-slim AS runtime
# curl: health check. postgresql-client-18: pg_dump for the OneDrive backup job
# (Week 23k); it must match the server's major version, and Debian ships 17,
# so it comes from the official PostgreSQL (PGDG) repository.
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && install -d /usr/share/postgresql-common/pgdg \
    && curl -fsSL -o /usr/share/postgresql-common/pgdg/apt.postgresql.org.asc \
        https://www.postgresql.org/media/keys/ACCC4CF8.asc \
    && echo "deb [signed-by=/usr/share/postgresql-common/pgdg/apt.postgresql.org.asc] https://apt.postgresql.org/pub/repos/apt trixie-pgdg main" \
        > /etc/apt/sources.list.d/pgdg.list \
    && apt-get update \
    && apt-get install -y --no-install-recommends postgresql-client-18 \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 --no-create-home lavaup

COPY --from=builder /app/target/release/lava-up /usr/local/bin/lava-up

USER lavaup
ENV APP_HOST=0.0.0.0 \
    APP_PORT=8080
EXPOSE 8080

HEALTHCHECK --interval=10s --timeout=3s --start-period=10s --retries=3 \
    CMD curl -fsS http://127.0.0.1:8080/ || exit 1

ENTRYPOINT ["/usr/local/bin/lava-up"]
