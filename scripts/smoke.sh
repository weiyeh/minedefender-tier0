#!/usr/bin/env bash
# MineDefender Phase 1 — end-to-end smoke check against a running compose stack.
#
#   docker compose up --build -d && scripts/smoke.sh
#
# Walks one Tier 0 customer container (localdefender-a by default) through the
# default-deny → notice → enable → permitted path, checks the OreCart and the audit
# chain, and waits for the switch change to reach the Layer-1 consent projection.
# Prints PASS/FAIL per step and exits non-zero if any step failed.
#
# Configuration (every value has a default matching docker-compose.yml):
#   MGMT_HOST / MGMT_PORT      management API of the box under test   (localhost:8080)
#   PROXY_HOST / PROXY_PORT    proxy of the box under test            (localhost:13128)
#   LAYER1_HOST / LAYER1_PORT  layer1 internal side                   (localhost:8101)
#   MAILBOX_HOST / MAILBOX_PORT mailbox health only                   (localhost:8100)
#   INFER_HOST / INFER_PORT    inference-sim health only              (localhost:8102)
#   MGMT_TOKEN                 bearer for the management API (compose dev default)
#   LAYER1_TOKEN               bearer for layer1 /internal   (compose dev default)
#   TARGET_URL                 plain-HTTP URL fetched through the proxy (http://example.com/)
#   TARGET_CLASS               class the URL resolves to              (example.com)
#   WAIT_SECS                  how long to wait for health and for the projection (60)
set -euo pipefail

MGMT_HOST="${MGMT_HOST:-localhost}";     MGMT_PORT="${MGMT_PORT:-8080}"
PROXY_HOST="${PROXY_HOST:-localhost}";   PROXY_PORT="${PROXY_PORT:-13128}"
LAYER1_HOST="${LAYER1_HOST:-localhost}"; LAYER1_PORT="${LAYER1_PORT:-8101}"
MAILBOX_HOST="${MAILBOX_HOST:-localhost}"; MAILBOX_PORT="${MAILBOX_PORT:-8100}"
INFER_HOST="${INFER_HOST:-localhost}";   INFER_PORT="${INFER_PORT:-8102}"
MGMT_TOKEN="${MGMT_TOKEN:-dev-mgmt-token-a-change-me}"
LAYER1_TOKEN="${LAYER1_TOKEN:-dev-layer1-token-change-me}"
TARGET_URL="${TARGET_URL:-http://example.com/}"
TARGET_CLASS="${TARGET_CLASS:-example.com}"
WAIT_SECS="${WAIT_SECS:-60}"

MGMT="http://${MGMT_HOST}:${MGMT_PORT}"
LAYER1="http://${LAYER1_HOST}:${LAYER1_PORT}"
PROXY="http://${PROXY_HOST}:${PROXY_PORT}"

failures=0
pass() { printf 'PASS  %s\n' "$1"; }
fail() { printf 'FAIL  %s\n' "$1"; failures=$((failures + 1)); }
step() { if "$@"; then pass "$STEP"; else fail "$STEP"; fi; }

# json_get <json> <jq-path>   (jq if present, else python3; else empty)
json_get() {
  local json="$1" path="$2"
  if command -v jq >/dev/null 2>&1; then
    printf '%s' "$json" | jq -r "$path" 2>/dev/null || true
  elif command -v python3 >/dev/null 2>&1; then
    printf '%s' "$json" | python3 -I -c '
import json, sys
path = sys.argv[1].lstrip(".")
try:
    v = json.load(sys.stdin)
    for part in [p for p in path.split(".") if p]:
        if isinstance(v, list):
            v = v[int(part)]
        else:
            v = v[part]
    print(v if not isinstance(v, (dict, list)) else json.dumps(v))
except Exception:
    pass
' "$path" 2>/dev/null || true
  fi
}

mgmt() { # mgmt <method> <path> [body]
  local method="$1" path="$2" body="${3:-}"
  if [ -n "$body" ]; then
    curl -sS -X "$method" -H "Authorization: Bearer ${MGMT_TOKEN}" -H 'Content-Type: application/json' \
      --data "$body" "${MGMT}${path}"
  else
    curl -sS -X "$method" -H "Authorization: Bearer ${MGMT_TOKEN}" "${MGMT}${path}"
  fi
}

# proxied_code — status of TARGET_URL fetched THROUGH the box's proxy. The no_proxy /
# NO_PROXY environment variables would make curl bypass -x for localhost targets, so
# they are cleared for this one call.
proxied_code() {
  env -u no_proxy -u NO_PROXY curl -s -o /dev/null -w '%{http_code}' -x "$PROXY" "$TARGET_URL" || true
}

wait_healthy() { # wait_healthy <name> <url>
  local name="$1" url="$2" i
  for ((i = 0; i < WAIT_SECS; i++)); do
    if curl -fsS "$url" 2>/dev/null | grep -q '"status":"ok"'; then return 0; fi
    sleep 1
  done
  echo "      $name not healthy after ${WAIT_SECS}s: $url" >&2
  return 1
}

# ---------------------------------------------------------------------------
all_healthy() {
  wait_healthy mailbox "http://${MAILBOX_HOST}:${MAILBOX_PORT}/healthz" \
    && wait_healthy layer1 "${LAYER1}/healthz" \
    && wait_healthy inference-sim "http://${INFER_HOST}:${INFER_PORT}/healthz" \
    && wait_healthy localdefender "${MGMT}/healthz"
}

STEP="1. wait for health: mailbox, layer1, inference-sim, localdefender"
step all_healthy

STEP="2. read the box identity (GET /v1/identity) and the pseudonym"
identity="$(mgmt GET /v1/identity || true)"
pseudonym="$(json_get "$identity" '.pseudonym')"
mailbox_id="$(json_get "$identity" '.mailbox_id')"
if [ -n "$pseudonym" ] && [ "$pseudonym" != "null" ]; then
  pass "$STEP (pseudonym ${pseudonym:0:8}…, mailbox ${mailbox_id:-?})"
else
  fail "$STEP (response: ${identity:-<empty>})"
fi

STEP="3. first request through the proxy is refused (403, default-deny R8)"
code="$(proxied_code)"
if [ "$code" = "403" ]; then pass "$STEP"; else fail "$STEP (got ${code})"; fi

STEP="4. a notice for class ${TARGET_CLASS} is listed with an enable action (R40, R41)"
notices="$(mgmt GET /v1/notices || true)"
if printf '%s' "$notices" | grep -q "\"class\":\"${TARGET_CLASS}\"" && printf '%s' "$notices" | grep -q 'enable_egress'; then
  pass "$STEP"
else
  fail "$STEP (notices: ${notices:-<empty>})"
fi

STEP="5. enable egress and capture for class ${TARGET_CLASS} (PUT /v1/switchboard)"
sw="$(mgmt PUT "/v1/switchboard/${TARGET_CLASS}" '{"egress":true,"capture":true}' || true)"
if printf '%s' "$sw" | grep -q '"egress":true' && printf '%s' "$sw" | grep -q '"capture":true'; then
  pass "$STEP"
else
  fail "$STEP (response: ${sw:-<empty>})"
fi

STEP="6. the same request through the proxy is now permitted (200)"
code="$(proxied_code)"
if [ "$code" = "200" ]; then pass "$STEP"; else fail "$STEP (got ${code})"; fi

STEP="7. the OreCart summary shows one connection for ${TARGET_CLASS} (R21, capture on)"
summary="$(mgmt GET /v1/orecart/summary || true)"
count="$(json_get "$summary" ".\"${TARGET_CLASS}\".connections")"
[ -n "$count" ] && [ "$count" != "null" ] || count="$(json_get "$summary" ".classes.\"${TARGET_CLASS}\".connections")"
if [ "$count" = "1" ]; then pass "$STEP"; else fail "$STEP (summary: ${summary:-<empty>})"; fi

STEP="8. the audit chain verifies (GET /v1/audit/verify ok=true, R46)"
verify="$(mgmt GET /v1/audit/verify || true)"
if printf '%s' "$verify" | grep -q '"ok":true'; then pass "$STEP"; else fail "$STEP (response: ${verify:-<empty>})"; fi

STEP="9. layer1 consent projection shows class ${TARGET_CLASS} for the pseudonym (R25, within ${WAIT_SECS}s)"
ok=1
if [ -n "$pseudonym" ] && [ "$pseudonym" != "null" ]; then
  for ((i = 0; i < WAIT_SECS; i++)); do
    proj="$(curl -sS -H "Authorization: Bearer ${LAYER1_TOKEN}" "${LAYER1}/internal/consent/${pseudonym}" || true)"
    if printf '%s' "$proj" | grep -q "\"${TARGET_CLASS}\""; then ok=0; break; fi
    sleep 1
  done
fi
if [ "$ok" = "0" ]; then pass "$STEP"; else fail "$STEP (last response: ${proj:-<empty>})"; fi

STEP="10. the inference simulator answers a privacy question (I4, no identity in the prompt)"
ask="$(mgmt POST /v1/education/ask '{"question":"what can a tracker see?"}' || true)"
if printf '%s' "$ask" | grep -qi 'metadata'; then pass "$STEP"; else fail "$STEP (response: ${ask:-<empty>})"; fi

# ---------------------------------------------------------------------------
echo
if [ "$failures" -eq 0 ]; then
  echo "smoke: all steps passed"
  exit 0
else
  echo "smoke: ${failures} step(s) FAILED"
  exit 1
fi
