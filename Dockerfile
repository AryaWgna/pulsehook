# Stage 1: Build Inertia + React + Tailwind frontend assets
FROM node:22-bookworm-slim AS frontend
WORKDIR /app

COPY package.json package-lock.json ./
RUN npm ci

COPY resources ./resources
COPY public ./public
COPY tsconfig.json vite.config.ts ./
RUN npm run build

# Stage 2: Build Laravel for Rust release binary
FROM rust:1-bookworm AS backend
WORKDIR /app

RUN apt-get update && apt-get install -y --no-install-recommends pkg-config ca-certificates && rm -rf /var/lib/apt/lists/*

COPY Cargo.toml Cargo.lock build.rs ./
COPY src ./src
COPY database ./database
COPY resources/views ./resources/views
COPY --from=frontend /app/public ./public

RUN cargo build --release --bin pulsehook

# Stage 3: Minimal self-hosted runtime image
FROM debian:bookworm-slim AS runtime
WORKDIR /app

RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl && rm -rf /var/lib/apt/lists/*

COPY --from=backend /app/target/release/pulsehook /usr/local/bin/pulsehook
COPY --from=frontend /app/public ./public
COPY resources/views ./resources/views
COPY .env.example ./.env.example
COPY docker/entrypoint.sh /usr/local/bin/entrypoint.sh

RUN sed -i 's/\r$//' /usr/local/bin/entrypoint.sh && chmod +x /usr/local/bin/entrypoint.sh \
    && mkdir -p /app/storage/app /app/storage/logs

ENV APP_NAME=PulseHook \
    APP_ENV=production \
    APP_DEBUG=false \
    PORT=8000 \
    DB_CONNECTION=sqlite \
    DATABASE_URL=sqlite://storage/app/database.sqlite?mode=rwc \
    QUEUE_CONNECTION=database \
    SESSION_DRIVER=database \
    CACHE_STORE=database \
    RUN_BACKGROUND_WORKERS=true \
    SEED_DEMO=true

EXPOSE 8000

HEALTHCHECK --interval=30s --timeout=5s --start-period=15s --retries=3 \
    CMD sh -c 'curl -fsS "http://127.0.0.1:${PORT:-8000}/up" || exit 1'

CMD ["/usr/local/bin/entrypoint.sh"]
