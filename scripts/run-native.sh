#!/usr/bin/env bash
# MineDefender Phase 1 — run the whole slice natively (no Docker) from release binaries,
# with the same topology and dev values as docker-compose.yml, on localhost.
#
#   cargo build --release --workspace
#   scripts/run-native.sh start [DATA_ROOT]   # DATA_ROOT defaults to ./tmp/native-run
#   scripts/smoke.sh                          # the staff box (localdefender-a)
#   open http://localhost:8000                # the portal (landing page, sign-up, …)
#   scripts/run-native.sh stop  [DATA_ROOT]
#
# Services and ports (BIN_DIR overrides the binary directory, default ./target/release):
#   mailbox :8100 · layer1 :8101 · inference-sim :8102
#   localdefender-a   proxy :13128  mgmt :8080   the staff dogfood box (R114), setup code alpha-code-a
#   localdefender-box proxy :13129  mgmt :8081   a fresh box awaiting a migration bundle (MD_AWAIT_IMPORT)
#   payments-sim :8103 (only in MD_PAYMENTS_MODE=sim) · hosting :8104 · portal :8000   (R116)
#
# PAYMENTS: native mode defaults to MD_PAYMENTS_MODE=stub (test payments inside the portal at
# /pay/test/{id}; no money, no card, banner "Test payments are on: no money moves."), so the
# payments-sim binary is not needed and not started. MD_PAYMENTS_MODE=sim starts it as before.
# MD_PORTAL_PUBLIC_URL must be the URL your browser uses (default http://localhost:8000).
#
# NO PRIVATE SITE IN NATIVE MODE: hosting runs with MD_SITE_ENABLED=false because the fake
# runtime cannot run the site image (PocketBase); the private-site steps of scripts/demo.sh
# print SKIP. The site needs the compose stack (and scripts/site-test.sh for the image itself).
#
# THE NATIVE HOSTING CONTROLLER RUNS WITH MD_RUNTIME=fake: there is no Docker daemon in
# this path, so activating plan 0 in the portal provisions an in-memory fake record (host
# localhost, port 20000…, fake credentials) whose status walks creating → running → healthy
# on successive polls, but NO REAL CUSTOMER CONTAINER EXISTS — the dashboard shows the
# switchboard as unavailable and the proxied requests of scripts/demo.sh fail. The native
# path proves the portal ↔ payments-sim ↔ hosting wiring over real HTTP (sign-up, checkout,
# simulated payment, webhook, activation); the full journey needs the compose stack.
# Set MD_RUNTIME=docker only if a daemon is reachable AND the containers it creates can
# reach these loopback services, which is not the usual case.
#
# Every secret is the compose dev value; this is for development and the acceptance
# walk-through only. Sign-up mode is `open` here as in the dev compose (Q117).
set -euo pipefail

cmd="${1:-start}"
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DATA_ROOT="${2:-$ROOT/tmp/native-run}"
BIN="${BIN_DIR:-$ROOT/target/release}"
PIDFILE="$DATA_ROOT/pids"

# Dev values, identical to docker-compose.yml (override through the environment).
LAYER1_TOKEN="${MD_LAYER1_TOKEN:-dev-layer1-token-change-me}"
LAYER2_TOKEN="${MD_LAYER2_TOKEN:-dev-layer2-token-change-me}"
MGMT_TOKEN_A="${MD_MGMT_TOKEN_A:-dev-mgmt-token-a-change-me}"
MGMT_TOKEN_BOX="${MD_MGMT_TOKEN_BOX:-dev-mgmt-token-box-change-me}"
MAILBOX_ADMIN_TOKEN="${MD_ADMIN_TOKEN:-dev-mailbox-admin-token-change-me}"
HOSTING_TOKEN="${MD_HOSTING_TOKEN:-dev-hosting-token-change-me}"
PAYMENTS_API_KEY="${MD_PAYMENTS_API_KEY:-dev-payments-api-key-change-me}"
PAYMENTS_WEBHOOK_SECRET="${MD_PAYMENTS_WEBHOOK_SECRET:-dev-payments-webhook-secret-change-me}"
PORTAL_ADMIN_EMAIL="${MD_PORTAL_ADMIN_EMAIL:-admin@example.test}"
PORTAL_ADMIN_PASSWORD="${MD_PORTAL_ADMIN_PASSWORD:-dev-portal-admin-password-change-me}"
HOSTING_RUNTIME="${MD_RUNTIME:-fake}"
PAYMENTS_MODE="${MD_PAYMENTS_MODE:-stub}"
# The fake runtime cannot run a site image; with MD_RUNTIME=docker a site can be enabled.
SITE_ENABLED="${MD_SITE_ENABLED:-false}"
LOG_LEVEL="${RUST_LOG:-info}"

start() {
  mkdir -p "$DATA_ROOT"/{mailbox,layer1,localdefender-a,localdefender-box,hosting,portal,logs}
  : > "$PIDFILE"
  case "$PAYMENTS_MODE" in stub|sim) ;; *) echo "MD_PAYMENTS_MODE must be stub or sim" >&2; exit 2 ;; esac
  needed="md-mailbox md-layer1 md-inference-sim md-localdefender md-hosting md-portal"
  [ "$PAYMENTS_MODE" = "sim" ] && needed="$needed md-payments-sim"
  for b in $needed; do
    [ -x "$BIN/$b" ] || { echo "missing $BIN/$b — run: cargo build --release --workspace" >&2; exit 1; }
  done

  # The services only talk to each other on loopback: a developer's HTTP proxy settings
  # must never sit between them (the compose containers have no proxy environment either).
  unset http_proxy https_proxy HTTP_PROXY HTTPS_PROXY all_proxy ALL_PROXY

  MD_BIND=127.0.0.1:8100 MD_DATA_DIR="$DATA_ROOT/mailbox" \
  MD_SETUP_CODES=alpha-code-a,alpha-code-b \
  MD_LAYER1_TOKEN="$LAYER1_TOKEN" \
  MD_ADMIN_TOKEN="$MAILBOX_ADMIN_TOKEN" \
  RUST_LOG="$LOG_LEVEL" \
    "$BIN/md-mailbox" > "$DATA_ROOT/logs/mailbox.log" 2>&1 &
  echo $! >> "$PIDFILE"

  MD_BIND=127.0.0.1:8102 RUST_LOG="$LOG_LEVEL" \
    "$BIN/md-inference-sim" > "$DATA_ROOT/logs/inference-sim.log" 2>&1 &
  echo $! >> "$PIDFILE"

  # Layer-1 shares the mailbox's keys file (A-4): same directory as the mailbox volume.
  MD_BIND=127.0.0.1:8101 MD_DATA_DIR="$DATA_ROOT/mailbox" \
  MD_MAILBOX_URL=http://127.0.0.1:8100 \
  MD_LAYER1_TOKEN="$LAYER1_TOKEN" \
  MD_LAYER2_TOKEN="$LAYER2_TOKEN" \
  MD_LAYER1_KEYS_PATH="$DATA_ROOT/mailbox/layer1_keys.json" \
  MD_POLL_INTERVAL_MS=1000 RUST_LOG="$LOG_LEVEL" \
    "$BIN/md-layer1" > "$DATA_ROOT/logs/layer1.log" 2>&1 &
  echo $! >> "$PIDFILE"

  # The staff dogfood box (R114): the target of scripts/smoke.sh.
  MD_PROXY_BIND=127.0.0.1:13128 MD_MGMT_BIND=127.0.0.1:8080 \
  MD_MGMT_TOKEN="$MGMT_TOKEN_A" \
  MD_MGMT_ALLOWED_CIDRS=10.0.0.0/8,172.16.0.0/12,192.168.0.0/16,127.0.0.0/8 \
  MD_DATA_DIR="$DATA_ROOT/localdefender-a" \
  MD_MAILBOX_URL=http://127.0.0.1:8100 MD_SETUP_CODE=alpha-code-a \
  MD_INFERENCE_URL=http://127.0.0.1:8102 MD_EGRESS_DEFAULT=deny \
  MD_CATALOGUE_PATH="$ROOT/crates/md-localdefender/assets/catalogue.json" \
  MD_LESSONS_PATH="$ROOT/crates/md-localdefender/assets/lessons.json" \
  MD_ANCHOR_EVERY_EVENTS=100 MD_ANCHOR_MAX_INTERVAL_SECS=900 \
  MD_LOCAL_ANCHOR_PATH="$DATA_ROOT/localdefender-a/local-anchors.jsonl" \
  MD_TELEMETRY_INTERVAL_SECS=60 MD_TOKEN_ROTATE_SECS=1800 RUST_LOG="$LOG_LEVEL" \
    "$BIN/md-localdefender" > "$DATA_ROOT/logs/localdefender-a.log" 2>&1 &
  echo $! >> "$PIDFILE"

  # The customer's new LocalDefender (R81, R116): no setup code, no identity; it waits for
  # POST /v1/account/import on :8081 (503 on the proxy until then).
  MD_PROXY_BIND=127.0.0.1:13129 MD_MGMT_BIND=127.0.0.1:8081 \
  MD_MGMT_TOKEN="$MGMT_TOKEN_BOX" \
  MD_MGMT_ALLOWED_CIDRS=10.0.0.0/8,172.16.0.0/12,192.168.0.0/16,127.0.0.0/8 \
  MD_DATA_DIR="$DATA_ROOT/localdefender-box" \
  MD_MAILBOX_URL=http://127.0.0.1:8100 MD_AWAIT_IMPORT=true \
  MD_INFERENCE_URL=http://127.0.0.1:8102 MD_EGRESS_DEFAULT=deny \
  MD_CATALOGUE_PATH="$ROOT/crates/md-localdefender/assets/catalogue.json" \
  MD_LESSONS_PATH="$ROOT/crates/md-localdefender/assets/lessons.json" \
  MD_ANCHOR_EVERY_EVENTS=100 MD_ANCHOR_MAX_INTERVAL_SECS=900 \
  MD_LOCAL_ANCHOR_PATH="$DATA_ROOT/localdefender-box/local-anchors.jsonl" \
  MD_TELEMETRY_INTERVAL_SECS=60 MD_TOKEN_ROTATE_SECS=1800 RUST_LOG="$LOG_LEVEL" \
    "$BIN/md-localdefender" > "$DATA_ROOT/logs/localdefender-box.log" 2>&1 &
  echo $! >> "$PIDFILE"

  # The payment SIMULATOR (A-11), only in mode sim: the browser is sent to MD_PUBLIC_URL; the
  # webhook goes to the portal on loopback. (Mode stub needs no payments service.)
  if [ "$PAYMENTS_MODE" = "sim" ]; then
    MD_BIND=127.0.0.1:8103 MD_PUBLIC_URL="${MD_PAYMENTS_PUBLIC_URL:-http://localhost:8103}" \
    MD_PORTAL_WEBHOOK_URL=http://127.0.0.1:8000/webhooks/payments \
    MD_PAYMENTS_WEBHOOK_SECRET="$PAYMENTS_WEBHOOK_SECRET" \
    MD_API_KEY="$PAYMENTS_API_KEY" RUST_LOG="$LOG_LEVEL" \
      "$BIN/md-payments-sim" > "$DATA_ROOT/logs/payments-sim.log" 2>&1 &
    echo $! >> "$PIDFILE"
  fi

  # The hosting controller with the FAKE runtime (see the header): no containers are
  # created; provisioning records a fake box so the portal flow can be walked.
  MD_BIND=127.0.0.1:8104 MD_DATA_DIR="$DATA_ROOT/hosting" \
  MD_HOSTING_TOKEN="$HOSTING_TOKEN" \
  MD_MAILBOX_URL=http://127.0.0.1:8100 MD_MAILBOX_ADMIN_TOKEN="$MAILBOX_ADMIN_TOKEN" \
  MD_RUNTIME="$HOSTING_RUNTIME" MD_SITE_ENABLED="$SITE_ENABLED" \
  MD_LOCALDEFENDER_IMAGE=minedefender/md-localdefender:phase1 \
  MD_NETWORK=minedefender-phase1_default \
  MD_PUBLIC_HOST=localhost MD_PROXY_PORT_RANGE=20000-20099 \
  MD_INFERENCE_URL=http://127.0.0.1:8102 RUST_LOG="$LOG_LEVEL" \
    "$BIN/md-hosting" > "$DATA_ROOT/logs/hosting.log" 2>&1 &
  echo $! >> "$PIDFILE"

  # The portal: open mode is dev only (Q117); production default is invited (A-13).
  MD_BIND=127.0.0.1:8000 MD_DATA_DIR="$DATA_ROOT/portal" \
  MD_PUBLIC_URL="${MD_PORTAL_PUBLIC_URL:-http://localhost:8000}" \
  MD_SIGNUP_MODE="${MD_SIGNUP_MODE:-open}" \
  MD_INVITE_CODES=alpha-invite-1,alpha-invite-2 \
  MD_ADMIN_EMAIL="$PORTAL_ADMIN_EMAIL" MD_ADMIN_PASSWORD="$PORTAL_ADMIN_PASSWORD" \
  MD_HOSTING_URL=http://127.0.0.1:8104 MD_HOSTING_TOKEN="$HOSTING_TOKEN" \
  MD_PAYMENTS_MODE="$PAYMENTS_MODE" \
  MD_PAYMENTS_URL=http://127.0.0.1:8103 MD_PAYMENTS_API_KEY="$PAYMENTS_API_KEY" \
  MD_PAYMENTS_WEBHOOK_SECRET="$PAYMENTS_WEBHOOK_SECRET" \
  MD_COOKIE_SECURE=false RUST_LOG="$LOG_LEVEL" \
    "$BIN/md-portal" > "$DATA_ROOT/logs/portal.log" 2>&1 &
  echo $! >> "$PIDFILE"

  echo "started: mailbox :8100, layer1 :8101, inference-sim :8102,"
  echo "         localdefender-a proxy :13128 mgmt :8080, localdefender-box proxy :13129 mgmt :8081 (awaiting import),"
  echo "         payments: $PAYMENTS_MODE$([ "$PAYMENTS_MODE" = sim ] && echo " (payments-sim :8103)"), hosting :8104 (MD_RUNTIME=$HOSTING_RUNTIME, MD_SITE_ENABLED=$SITE_ENABLED), portal http://localhost:8000"
  echo "logs: $DATA_ROOT/logs — stop with: $0 stop $DATA_ROOT"
}

stop() {
  if [ -f "$PIDFILE" ]; then
    while read -r pid; do kill "$pid" 2>/dev/null || true; done < "$PIDFILE"
    rm -f "$PIDFILE"
    echo "stopped"
  else
    echo "nothing to stop (no $PIDFILE)"
  fi
}

case "$cmd" in
  start) start ;;
  stop) stop ;;
  *) echo "usage: $0 start|stop [DATA_ROOT]" >&2; exit 2 ;;
esac
