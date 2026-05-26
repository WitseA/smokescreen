# Multi-stage build: SvelteKit static build + Rust server -> minimal runtime image.

# ---------- Stage 1: build the SvelteKit static SPA ----------
FROM node:20-slim AS web-build
WORKDIR /web
COPY web/package.json web/package-lock.json* ./
RUN npm ci
COPY web/ .
RUN npm run build

# ---------- Stage 2: build the Rust server ----------
FROM rust:1.85-slim-bookworm AS server-build
WORKDIR /server

# System deps for native crates (openssl is pulled in by some transitive deps, pkg-config keeps build scripts happy).
RUN apt-get update && apt-get install -y --no-install-recommends \
    pkg-config libssl-dev ca-certificates \
    && rm -rf /var/lib/apt/lists/*

# Dependency-only layer for cache efficiency: copy manifests, fake src, build, then copy real src.
COPY server/Cargo.toml server/Cargo.lock* ./
RUN mkdir src && echo "fn main() {}" > src/main.rs && cargo build --release && rm -rf src target/release/deps/smokescreen_server*

COPY server/ .
RUN cargo build --release

# ---------- Stage 3: tiny runtime ----------
FROM debian:bookworm-slim AS runtime
RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY --from=server-build /server/target/release/smokescreen-server /app/smokescreen-server
COPY --from=server-build /server/migrations /app/migrations
COPY --from=web-build /web/build /app/web/build

ENV WEB_BUILD_DIR=/app/web/build
ENV BIND=0.0.0.0
ENV PORT=8080
EXPOSE 8080

CMD ["/app/smokescreen-server"]
