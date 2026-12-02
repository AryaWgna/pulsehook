# PulseHook — Self-Hosted Uptime & Webhook Monitor

> Built with **[Laravel for Rust](https://laravel.com/blog/introducing-laravel-for-rust)** (`laravel-rust`), **SQLite**, **Inertia v3**, **React 19**, **Flux UI**, and **Tailwind CSS v4** — crafted as a self-hosted infrastructure showcase for **[Arya Wiguna](https://arya-wiguna.my.id/)**.

---

## Highlights

- **Single-Binary Rust Full-Stack Architecture** — Powered by Laravel for Rust (Axum + Tokio + SQLx + Inertia), combining Laravel's expressive ORM, typed validation, migrations, queues, and scheduler with Rust's memory safety and low-footprint binary performance.
- **Zero-Config SQLite Storage** — Runs out of the box with WAL-mode SQLite (`storage/app/database.sqlite`), ideal for lightweight self-hosting on a small VPS or Docker host.
- **HTTP Uptime Telemetry** — Create HTTP/HTTPS monitors (`GET`, `HEAD`, `POST`) with configurable check intervals, expected status codes, timeout thresholds, latency sparkbars, 30-check heartbeat strips, and automatic incident opening & resolution.
- **Public Status Page & JSON API** — Zero-auth status page at `/status` with real-time operational banners, per-service uptime ratios, incident timeline, and a machine-readable `/api/status` feed.
- **Webhook Catcher, Inspector & 1-Click Replay** — Generate stateless `/hooks/{token}` endpoints (CSRF-free, accepts all HTTP verbs), inspect headers/query/pretty JSON payloads, verify **HMAC-SHA256** signatures (`X-Hub-Signature-256` / `X-Webhook-Signature`), simulate sample payloads, and replay captured deliveries to any target URL.
- **Background Alerting** — Dispatches queued Discord Embed, Slack Webhook, and Generic JSON notifications automatically on outage detection and recovery, plus a 1-click **Send Test Alert** button.
- **Full Authentication & Tenant Isolation** — Session auth (login, registration, password reset) with per-user ownership isolation across monitors, webhook endpoints, and alert channels.

---

## Architecture Overview

```text
                    +-------------------------------------------+
                    |        PulseHook (Laravel for Rust)       |
                    |  Axum HTTP + Inertia v3 + Flux React UI   |
                    +------+--------------+--------------+------+
                           |              |              |
           +---------------+      +-------+-------+      +---------------+
           v                      v               v                      v
  [Stateless Catcher]      [Uptime Engine]   [Alert Jobs]      [Public Status]
   ANY /hooks/{token}      monitors:check   SendMonitorAlert    GET /status
   HMAC-SHA256 verify      schedule:work    Discord / Slack     GET /api/status
   Replay to target URL    Incident sync    Generic Webhook     GET /up
           |                      |               |                      |
           +----------------------+-------+-------+----------------------+
                                          v
                           SQLite (WAL Mode) · Single File DB
                      monitors · monitor_checks · incidents · jobs
                      webhook_endpoints · webhook_requests · alert_channels
```

---

## Quick Start (Local Development)

### Prerequisites

- **Rust** (`>= 1.99`, installed via `rustup`)
- **Node.js** (`>= 22 LTS`)
- **Laravel CLI** (`laravel --version`) — optional, or use `cargo run -- <command>`

### Setup & Run

```powershell
# 1. Install frontend dependencies & build assets
npm install
npm run build

# 2. Configure environment & application key
cp .env.example .env
laravel key:generate

# 3. Run SQLite migrations and seed portfolio demo data
laravel migrate:fresh --seed

# 4. Start web server, queue worker, and Vite dev server
laravel dev
```

Open **http://localhost:8000** in your browser:

- **Landing Showcase**: `http://localhost:8000/`
- **Public Status Page**: `http://localhost:8000/status`
- **Public JSON Feed**: `http://localhost:8000/api/status`
- **Seeded Demo Account**:
  - Email: `demo@arya-wiguna.my.id`
  - Password: `password`

### Useful Commands

```powershell
# Run due uptime checks synchronously from CLI
laravel monitors:check --sync

# Run background scheduler locally (checks every minute)
laravel schedule:work

# Run automated Rust feature & domain tests
cargo test

# Typecheck & lint frontend
npm run types:check
npm run check
```

---

## Self-Hosting with Docker Compose

PulseHook ships with a multi-stage `Dockerfile` and `docker-compose.yml` running three lightweight services (`pulsehook` web server, `worker` queue consumer, and `scheduler` cron runner) sharing a persistent SQLite volume:

```bash
export APP_KEY="base64:$(openssl rand -base64 32)"
export APP_URL="https://pulsehook.arya-wiguna.my.id"
docker compose up -d --build
```

---

## Portfolio Card Summary (for arya-wiguna.my.id)

- **Title**: PulseHook — Self-Hosted Uptime & Webhook Monitor
- **Category**: Full-Stack Infrastructure / Observability
- **Stack**: `Laravel for Rust`, `Rust`, `SQLite`, `Inertia v3`, `React 19`, `Flux UI`, `Tailwind CSS v4`, `Docker`
- **Highlights**:
  - Built with the official **Laravel for Rust** (`laravel-rust`) full-stack framework
  - Real-time HTTP uptime monitoring, incident lifecycle tracking & public status page
  - Stateless webhook catcher (`/hooks/{token}`), HMAC-SHA256 verification & 1-click request replay
  - Background queue alerting for Discord, Slack & custom webhooks
- **Author**: [Arya Wiguna](https://arya-wiguna.my.id/)

## License

MIT
