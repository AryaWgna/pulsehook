#!/bin/sh
set -eu

mkdir -p /app/storage/app /app/storage/logs

if [ -z "${APP_KEY:-}" ]; then
    APP_KEY="base64:$(head -c 32 /dev/urandom | base64 | tr -d '\n')"
    export APP_KEY
fi

pulsehook migrate --force

if [ "${SEED_DEMO:-false}" = "true" ]; then
    pulsehook db:seed --force || true
fi

if [ "${RUN_BACKGROUND_WORKERS:-true}" = "true" ]; then
    pulsehook queue:work --sleep=5 --tries=3 &
    pulsehook schedule:work &
fi

exec pulsehook serve --host 0.0.0.0 --port "${PORT:-8000}"
