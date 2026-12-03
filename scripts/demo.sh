#!/usr/bin/env bash
# MineDefender Phase 1 — the whole customer journey of R116 against a running compose
# stack, driven with curl and a cookie jar, printed so it reads as a demo.
#
#   docker compose up --build -d && scripts/demo.sh
#
# The journey (one PASS/FAIL line per step; exit 1 if any step failed):
#   health of every service → the landing page shows the three plans → sign-up → log in
#   → checkout plan 0 (Hosted) → pay: on the portal's own TEST-PAYMENT page (payment mode
#     `stub`, /pay/test/{id}) or on the payment SIMULATOR's page (mode `sim`) → return
#   → activate (the confirmation page, then its CSRF'd POST; the proxy settings read once
#     from /api/me/container?reveal=true)
#   → the customer's container becomes healthy, and so does their private site container
#     (hosting's `site.status`) → a request through the hosted proxy
#   WITHOUT credentials is refused (407, A-14) → WITH credentials it is refused (403,
#   default deny, R8) → egress and capture are switched on from the dashboard (R40, R41)
#   → the same request is permitted (200) → the dashboard lists the class
#   → THE PRIVATE SITE: login lands on /md/{handle}/, the root page carries the session's CSRF
#     token in its md-csrf meta, a PUT without X-CSRF-Token is refused (403), a PUT with it
#     switches egress off (the proxy refuses) and on (the proxy permits), a handle that is not
#     the customer's is a 404, GET /account/data/site.json is 200 → upgrade:
#   checkout plan 1 (LocalDefender) → pay → return → export the migration bundle (the key
#   is shown once, A-15; bundle and key saved under tmp/demo/, mode 0600) → import it into
#   `localdefender-box`, the fresh LocalDefender → its audit chain verifies and ends with
#   `restore` (R81) → confirm the migration → the hosted container is purged (`hosting.purge`,
#   R5) → the account shows the subscription as migrated.
#
# Nothing here prints a management token, a mailbox id, a pseudonym or the proxy password
# in full (hard rule 4); the bundle and the key are written only to DEMO_DIR.
#
# Configuration (every value has a default matching docker-compose.yml):
#   PORTAL_URL        http://localhost:8000   the portal as the browser sees it
#   PAYMENTS_MODE     auto                    stub | sim | auto. auto = `stub` when GET /plans
#                                             shows "Test payments are on: no money moves."
#   PAYMENTS_URL      http://localhost:8103   the payment simulator as the browser sees it (sim only)
#   HOSTING_URL       http://localhost:8104   hosting (health; the final purged check)
#   HOSTING_TOKEN     compose dev value       bearer for that purged check
#   MAILBOX_URL       http://localhost:8100   health only
#   LAYER1_URL        http://localhost:8101   health only
#   INFER_URL         http://localhost:8102   health only
#   STAFF_BOX_URL     http://localhost:8080   localdefender-a management, health only
#   BOX_MGMT_URL      http://localhost:8081   localdefender-box management (the import target)
#   BOX_MGMT_TOKEN    compose dev value       its management token
#   PROXY_HOST        (what the portal says)  override the host of the customer's proxy
#   TARGET_URL        http://example.com/     plain-HTTP URL fetched through the customer's proxy
#   TARGET_CLASS      host of TARGET_URL      the class the box files it under
#   INVITE_CODE       alpha-invite-1          sent with sign-up (ignored in open mode)
#   DEMO_EMAIL        demo-<epoch>@example.test
#   DEMO_PASSWORD     random, 12+ characters
#   DEMO_DIR          <repo>/tmp/demo         where the bundle and the key are saved
#   WAIT_SECS         180                     for health, container readiness and status polls
# If hosting reports no site at all (`site.status` absent: MD_SITE_ENABLED=false, as in
# scripts/run-native.sh) the private-site steps print SKIP and do not count as failures.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
PORTAL_URL="${PORTAL_URL:-http://localhost:8000}"
PAYMENTS_URL="${PAYMENTS_URL:-http://localhost:8103}"
PAYMENTS_MODE="${PAYMENTS_MODE:-auto}"
HOSTING_URL="${HOSTING_URL:-http://localhost:8104}"
HOSTING_TOKEN="${HOSTING_TOKEN:-dev-hosting-token-change-me}"
MAILBOX_URL="${MAILBOX_URL:-http://localhost:8100}"
LAYER1_URL="${LAYER1_URL:-http://localhost:8101}"
INFER_URL="${INFER_URL:-http://localhost:8102}"
STAFF_BOX_URL="${STAFF_BOX_URL:-http://localhost:8080}"
BOX_MGMT_URL="${BOX_MGMT_URL:-http://localhost:8081}"
BOX_MGMT_TOKEN="${BOX_MGMT_TOKEN:-dev-mgmt-token-box-change-me}"
PROXY_HOST_OVERRIDE="${PROXY_HOST:-}"
TARGET_URL="${TARGET_URL:-http://example.com/}"
TARGET_CLASS="${TARGET_CLASS:-$(printf '%s' "$TARGET_URL" | sed -E 's#^[a-zA-Z]+://([^/:?]+).*#\1#')}"
INVITE_CODE="${INVITE_CODE:-alpha-invite-1}"
DEMO_EMAIL="${DEMO_EMAIL:-demo-$(date +%s)@example.test}"
DEMO_PASSWORD="${DEMO_PASSWORD:-demo-pw-$(od -An -N8 -tx1 /dev/urandom | tr -d ' \n')}"
DEMO_DIR="${DEMO_DIR:-$ROOT/tmp/demo}"
WAIT_SECS="${WAIT_SECS:-180}"

# Everything written here is private to the operator (the key opens the customer's data).
umask 077
mkdir -p "$DEMO_DIR"
chmod 700 "$DEMO_DIR"
JAR="$DEMO_DIR/cookies.txt"
HDRS="$DEMO_DIR/.last-headers"
: > "$JAR"

failures=0
pass() { printf 'PASS  %s\n' "$1"; }
skip() { printf 'SKIP  %s\n' "$1"; }
fail() { printf 'FAIL  %s\n' "$1"; failures=$((failures + 1)); }
note() { printf '      %s\n' "$1"; }
# die: a step the rest of the journey depends on failed — stop here, non-zero.
die()  { fail "$1"; echo; echo "demo: aborted — later steps depend on this one (${failures} FAIL)"; exit 1; }

# ---------------------------------------------------------------------------
# JSON: jq if present, else python3 -I. json_get <json> <path>; paths like
# .status, .proxy.port, .[0].event_type, ."example.com".connections.
json_get() {
  local json="$1" path="$2"
  if command -v jq >/dev/null 2>&1; then
    printf '%s' "$json" | jq -r "$path" 2>/dev/null || true
  elif command -v python3 >/dev/null 2>&1; then
    printf '%s' "$json" | python3 -I -c '
import json, re, sys
path = sys.argv[1]
try:
    v = json.load(sys.stdin)
    for idx, quoted, plain in re.findall(r"\[(\d+)\]|\"([^\"]+)\"|([^.\[\]\"]+)", path):
        if idx != "":
            v = v[int(idx)]
        else:
            v = v[quoted or plain]
    if isinstance(v, bool):
        print("true" if v else "false")
    elif v is None:
        print("null")
    elif isinstance(v, (dict, list)):
        print(json.dumps(v))
    else:
        print(v)
except Exception:
    pass
' "$path" 2>/dev/null || true
  else
    echo "demo: needs jq or python3" >&2
    exit 2
  fi
}

# build_import_body <keyfile> <bundlefile> <outfile> — { "migration_key", "bundle" }.
build_import_body() {
  if command -v jq >/dev/null 2>&1; then
    jq -n --rawfile k "$1" --slurpfile b "$2" '{ migration_key: ($k | rtrimstr("\n")), bundle: $b[0] }' > "$3"
  else
    python3 -I -c '
import json, sys
key = open(sys.argv[1]).read().strip()
bundle = json.load(open(sys.argv[2]))
json.dump({"migration_key": key, "bundle": bundle}, open(sys.argv[3], "w"))
' "$1" "$2" "$3"
  fi
}

# ---------------------------------------------------------------------------
# HTTP. req <jar|nojar> <METHOD> <url> [curl args…] → RESP_CODE, RESP_BODY, RESP_LOCATION.
# Redirects are never followed: the 303 targets are part of what the demo checks.
RESP_CODE=""; RESP_BODY=""; RESP_LOCATION=""
req() {
  local jar="$1" method="$2" url="$3"; shift 3
  local -a cookie=()
  [ "$jar" = "jar" ] && cookie=(-b "$JAR" -c "$JAR")
  : > "$HDRS"
  RESP_BODY="$(curl -sS --max-time 60 -X "$method" "${cookie[@]}" -D "$HDRS" "$@" "$url" 2>/dev/null || true)"
  RESP_CODE="$(sed -n 's/^HTTP\/[0-9.]* \([0-9]\{3\}\).*/\1/p' "$HDRS" | tail -1)"
  RESP_LOCATION="$(sed -n 's/^[Ll]ocation: *//p' "$HDRS" | tail -1 | tr -d '\r')"
}
pget()  { req jar GET  "$@"; }
ppost() { req jar POST "$@"; }

# Helpers used inside $(…) assignments end in `|| true`: under `set -e -o pipefail` a grep
# that matches nothing would otherwise end the script silently instead of a FAIL line.
csrf_of()    { printf '%s' "$1" | grep -o 'name="csrf" value="[^"]*"' | head -1 | sed 's/.*value="//; s/"$//' || true; }
strip_tags() { sed -e 's/<[^>]*>/ /g' -e 's/&amp;/\&/g' -e 's/&lt;/</g' -e 's/&gt;/>/g' | tr -s ' \n\t' ' ' | sed 's/^ //; s/ $//' || true; }
mask()       { local s="$1"; printf '%s…(%d chars)' "${s:0:3}" "${#s}"; }
# snippet — a one-line, tag-free excerpt of a response body for a FAIL line: an error page's
# own message when it has one, else the first 160 characters of the text.
snippet() {
  local body err
  body="$(cat)"
  err="$(printf '%s' "$body" | grep -o 'class="err">[^<]*' | head -1 | sed 's/class="err">//' || true)"
  if [ -n "$err" ]; then
    printf '%s' "$err"
  else
    printf '%s' "$body" | tr -d '\n\r' | sed -e 's#<style>.*</style>##' -e 's/<[^>]*>/ /g' | tr -s ' ' | cut -c1-160
  fi
}
# plan_lines <landing html> — one line per plan card: "name (tier): price — tag. summary".
plan_lines() {
  printf '%s' "$1" | grep -o '<div class="card">.*' | sed 's#<div class="card">#\n#g' | sed '/^ *$/d' | head -3 \
    | sed -E 's#<h3>([^<]*)<span class="tag">([^<]*)</span></h3>#\1 (\2): #; s#<div class="price">([^<]*)<span class="tag">([^<]*)</span></div>#\1 — \2. #' \
    | sed -e 's/<[^>]*>/ /g' -e 's/&amp;/\&/g' | tr -s ' \t' ' ' | cut -c1-120 || true
}

box() { # box <METHOD> <path> [curl args…] — localdefender-box management API
  req nojar "$1" "${BOX_MGMT_URL}$2" -H "Authorization: Bearer ${BOX_MGMT_TOKEN}" "${@:3}"
}

# proxied_code [curl args…] — status of TARGET_URL fetched THROUGH the customer's proxy.
# no_proxy / NO_PROXY would make curl bypass -x for localhost targets, so they are cleared.
proxied_code() {
  env -u no_proxy -u NO_PROXY curl -s -o /dev/null -w '%{http_code}' --max-time 30 \
    -x "http://${PROXY_HOST}:${PROXY_PORT}" "$@" "$TARGET_URL" || true
}

wait_healthy() { # wait_healthy <name> <url>
  local name="$1" url="$2" i
  for ((i = 0; i < WAIT_SECS; i++)); do
    if curl -fsS --max-time 5 "$url" 2>/dev/null | grep -q '"status":"ok"'; then return 0; fi
    sleep 1
  done
  echo "      $name not healthy after ${WAIT_SECS}s: $url" >&2
  return 1
}

# Mode sim: checkout → the payment SIMULATOR's page → pay (simulated) → its 303 to the return URL.
pay_session_sim() {
  local plan="$1" label="$2" confirm_csrf="$3"
  STEP="${label} checkout plan ${plan}: POST /checkout/${plan} (CSRF) redirects to the payment simulator"
  ppost "$PORTAL_URL/checkout/$plan" --data-urlencode "csrf=$confirm_csrf"
  SESSION_ID="$(printf '%s' "$RESP_LOCATION" | grep -o 'cs_sim_[0-9a-fA-F-]*' | head -1 || true)"
  if [ "$RESP_CODE" = "303" ] && [ -n "$SESSION_ID" ]; then
    pass "$STEP"; note "303 → $RESP_LOCATION"
  else
    die "$STEP (got ${RESP_CODE:-no response}, location ${RESP_LOCATION:-none})"
  fi

  STEP="${label} the simulator's checkout page renders (plainly titled a SIMULATOR; amount and plan)"
  req nojar GET "$PAYMENTS_URL/checkout/$SESSION_ID"
  if [ "$RESP_CODE" = "200" ] && printf '%s' "$RESP_BODY" | grep -qi 'simulator' && printf '%s' "$RESP_BODY" | grep -q 'Pay (simulated)'; then
    pass "$STEP"
    note "page says: $(printf '%s' "$RESP_BODY" | grep -o '<h1>[^<]*' | sed 's/<h1>//' | head -1)"
    note "$(printf '%s' "$RESP_BODY" | strip_tags | grep -o '[0-9]\+\.[0-9][0-9] [A-Z]\{3\}[^.]*' | head -1 | cut -c1-120)"
  else
    die "$STEP (got ${RESP_CODE:-no response})"
  fi

  STEP="${label} pay (simulated): POST /checkout/{id}/pay delivers the signed webhook and 303s back to the portal"
  req nojar POST "$PAYMENTS_URL/checkout/$SESSION_ID/pay"
  if [ "$RESP_CODE" = "303" ] && printf '%s' "$RESP_LOCATION" | grep -q '/checkout/return?session_id='; then
    pass "$STEP"; note "303 → $RESP_LOCATION"
  else
    die "$STEP (got ${RESP_CODE:-no response}, location ${RESP_LOCATION:-none})"
  fi
}

# Mode stub: checkout → the portal's own test-payment page /pay/test/{id} → Pay (test) → 303 to
# the return URL. No other service is involved; no card field exists.
pay_session_stub() {
  local plan="$1" label="$2" confirm_csrf="$3" page_csrf test_path
  STEP="${label} checkout plan ${plan}: POST /checkout/${plan} (CSRF) redirects to the portal's own test-payment page /pay/test/{id}"
  ppost "$PORTAL_URL/checkout/$plan" --data-urlencode "csrf=$confirm_csrf"
  SESSION_ID="$(printf '%s' "$RESP_LOCATION" | grep -o '/pay/test/[0-9a-f]\{64\}' | head -1 | sed 's#.*/##' || true)"
  if [ "$RESP_CODE" = "303" ] && [ -n "$SESSION_ID" ]; then
    pass "$STEP"; note "303 → $RESP_LOCATION"
  else
    die "$STEP (got ${RESP_CODE:-no response}, location ${RESP_LOCATION:-none})"
  fi
  test_path="/pay/test/$SESSION_ID"

  STEP="${label} the test-payment page renders: banner \"Test payments are on: no money moves.\", a Pay (test) button, no card field"
  pget "$PORTAL_URL$test_path"
  page_csrf="$(csrf_of "$RESP_BODY")"
  if [ "$RESP_CODE" = "200" ] && printf '%s' "$RESP_BODY" | grep -q 'Test payments are on: no money moves' \
     && printf '%s' "$RESP_BODY" | grep -q 'Pay (test)' && ! printf '%s' "$RESP_BODY" | grep -qi 'card number' && [ -n "$page_csrf" ]; then
    pass "$STEP"
    note "page says: $(printf '%s' "$RESP_BODY" | grep -o '<h1>[^<]*' | sed 's/<h1>//' | head -1)"
  else
    die "$STEP (got ${RESP_CODE:-no response}: $(printf '%s' "$RESP_BODY" | snippet))"
  fi

  STEP="${label} pay (test): POST /pay/test/{id}/pay (CSRF) 303s to the portal's return URL"
  ppost "$PORTAL_URL$test_path/pay" --data-urlencode "csrf=$page_csrf"
  if [ "$RESP_CODE" = "303" ] && printf '%s' "$RESP_LOCATION" | grep -q "/checkout/return?session_id=$SESSION_ID"; then
    pass "$STEP"; note "303 → $RESP_LOCATION"
  else
    die "$STEP (got ${RESP_CODE:-no response}, location ${RESP_LOCATION:-none})"
  fi
}

# pay_session <plan> <label> → SESSION_ID; runs checkout → (simulator|test-payment) page → pay → return.
# Each sub-step is its own PASS/FAIL line; a missing session id aborts.
SESSION_ID=""
pay_session() {
  local plan="$1" label="$2"
  local confirm_csrf
  STEP="${label} checkout plan ${plan}: GET /checkout/${plan} shows the confirmation page (plan, placeholder price, CSRF form); nothing is created yet"
  pget "$PORTAL_URL/checkout/$plan"
  confirm_csrf="$(csrf_of "$RESP_BODY")"
  if [ "$RESP_CODE" = "200" ] && printf '%s' "$RESP_BODY" | grep -q 'Continue to payment' && [ -n "$confirm_csrf" ]; then
    pass "$STEP"
  else
    die "$STEP (got ${RESP_CODE:-no response}: $(printf '%s' "$RESP_BODY" | snippet))"
  fi

  if [ "$MODE" = "stub" ]; then
    pay_session_stub "$plan" "$label" "$confirm_csrf"
  else
    pay_session_sim "$plan" "$label" "$confirm_csrf"
  fi

  STEP="${label} return: GET /checkout/return?session_id=… finds the session paid and 303s to /activate"
  pget "$PORTAL_URL/checkout/return?session_id=$SESSION_ID"
  if [ "$RESP_CODE" = "303" ] && [ "$RESP_LOCATION" = "/activate" ]; then
    pass "$STEP"
  else
    die "$STEP (got ${RESP_CODE:-no response}, location ${RESP_LOCATION:-none})"
  fi
}

# detect_payment_mode — `stub` or `sim`: $PAYMENTS_MODE, or auto-detected from the public /plans page,
# which carries the test-payments banner exactly when the portal runs with MD_PAYMENTS_MODE=stub.
detect_payment_mode() {
  case "$PAYMENTS_MODE" in
    stub|sim) printf '%s' "$PAYMENTS_MODE"; return 0 ;;
    auto) ;;
    *) echo "demo: PAYMENTS_MODE must be auto, stub or sim" >&2; exit 2 ;;
  esac
  local body
  body="$(curl -sS --max-time 30 "$PORTAL_URL/plans" 2>/dev/null || true)"
  if printf '%s' "$body" | grep -q 'Test payments are on: no money moves'; then printf 'stub'; else printf 'sim'; fi
}
MODE="$(detect_payment_mode)"

echo "MineDefender Phase 1 — customer journey demo (R116)"
if [ "$MODE" = "stub" ]; then
  echo "portal $PORTAL_URL · payments: portal test payments (stub, no money moves) · new LocalDefender $BOX_MGMT_URL"
else
  echo "portal $PORTAL_URL · payments simulator $PAYMENTS_URL · new LocalDefender $BOX_MGMT_URL"
fi
echo "customer $DEMO_EMAIL · target $TARGET_URL (class $TARGET_CLASS) · files in $DEMO_DIR"
echo

# ---------------------------------------------------------------------------
STEP="1. every service is healthy: mailbox, layer1, inference-sim, localdefender-a, localdefender-box, hosting, portal (and payments-sim in mode sim; payment mode here: $MODE)"
all_healthy() {
  wait_healthy mailbox "$MAILBOX_URL/healthz" \
    && wait_healthy layer1 "$LAYER1_URL/healthz" \
    && wait_healthy inference-sim "$INFER_URL/healthz" \
    && wait_healthy localdefender-a "$STAFF_BOX_URL/healthz" \
    && wait_healthy localdefender-box "$BOX_MGMT_URL/healthz" \
    && { [ "$MODE" = "stub" ] || wait_healthy payments-sim "$PAYMENTS_URL/healthz"; } \
    && wait_healthy hosting "$HOSTING_URL/healthz" \
    && wait_healthy portal "$PORTAL_URL/healthz"
}
if all_healthy; then pass "$STEP"; else die "$STEP"; fi

STEP="2. the landing page shows the three plans with placeholder prices (Q118)"
req nojar GET "$PORTAL_URL/"
cards="$(printf '%s' "$RESP_BODY" | grep -o 'class="card"' | wc -l | tr -d ' ' || true)"
if [ "$RESP_CODE" = "200" ] && [ "$cards" -ge 3 ] \
   && printf '%s' "$RESP_BODY" | grep -q '>Hosted<' \
   && printf '%s' "$RESP_BODY" | grep -q '>LocalDefender<' \
   && printf '%s' "$RESP_BODY" | grep -q '>LocalDefender Plus<' \
   && printf '%s' "$RESP_BODY" | grep -q 'placeholder price (Q118)'; then
  pass "$STEP"
  note "hero: $(printf '%s' "$RESP_BODY" | grep -o '<h1>[^<]*' | sed 's/<h1>//' | head -1)"
  while IFS= read -r line; do note "plan: $line"; done < <(plan_lines "$RESP_BODY")
else
  die "$STEP (got ${RESP_CODE:-no response}, $cards plan cards)"
fi

STEP="3. sign-up (email, password, invite code, plan 0) creates the account and sends the new customer to checkout"
ppost "$PORTAL_URL/signup" \
  --data-urlencode "email=$DEMO_EMAIL" --data-urlencode "password=$DEMO_PASSWORD" \
  --data-urlencode "invite_code=$INVITE_CODE" --data-urlencode "plan=0"
if [ "$RESP_CODE" = "303" ] && [ "$RESP_LOCATION" = "/checkout/0" ]; then
  pass "$STEP"; note "303 → $RESP_LOCATION (session cookie set)"
else
  die "$STEP (got ${RESP_CODE:-no response}; page says: $(printf '%s' "$RESP_BODY" | snippet))"
fi

STEP="4. log in with the new credentials; the account page carries the per-session CSRF token"
: > "$JAR"   # a fresh browser: the sign-up session is dropped, the login makes a new one
ppost "$PORTAL_URL/login" --data-urlencode "email=$DEMO_EMAIL" --data-urlencode "password=$DEMO_PASSWORD"
login_code="$RESP_CODE"; login_loc="$RESP_LOCATION"
pget "$PORTAL_URL/account"
CSRF="$(csrf_of "$RESP_BODY")"
if [ "$login_code" = "303" ] && [ "$RESP_CODE" = "200" ] && [ -n "$CSRF" ]; then
  pass "$STEP"; note "login 303 → $login_loc; /account 200; csrf token $(mask "$CSRF")"
  note "account: $(printf '%s' "$RESP_BODY" | strip_tags | grep -o 'Email[^·]*' | head -1 | cut -c1-100)"
else
  die "$STEP (login ${login_code:-?} → ${login_loc:-?}, /account ${RESP_CODE:-?}, csrf ${CSRF:+found}${CSRF:-missing})"
fi

pay_session 0 "5."

STEP="6. activate: GET /activate shows the confirmation page (\"Create my hosted LocalDefender\", CSRF form); no container exists yet"
pget "$PORTAL_URL/activate"
ACTIVATE_CSRF="$(csrf_of "$RESP_BODY")"
if [ "$RESP_CODE" = "200" ] && printf '%s' "$RESP_BODY" | grep -q 'Create my hosted LocalDefender' && [ -n "$ACTIVATE_CSRF" ]; then
  pass "$STEP"
else
  die "$STEP (got ${RESP_CODE:-no response}: $(printf '%s' "$RESP_BODY" | snippet))"
fi

STEP="6b. activate: POST /activate (CSRF) creates the container now (R116) and shows the proxy settings once, password included (A-14)"
ppost "$PORTAL_URL/activate" --data-urlencode "csrf=$ACTIVATE_CSRF"
activate_code="$RESP_CODE"; activate_page="$RESP_BODY"
pget "$PORTAL_URL/api/me/container?reveal=true"
PROXY_HOST="${PROXY_HOST_OVERRIDE:-$(json_get "$RESP_BODY" .proxy.host)}"
PROXY_PORT="$(json_get "$RESP_BODY" .proxy.port)"
PROXY_USER="$(json_get "$RESP_BODY" .proxy.username)"
PROXY_PASS="$(json_get "$RESP_BODY" .proxy.password)"
HOSTING_CUSTOMER_ID="$(json_get "$RESP_BODY" .hosting_customer_id)"
cstatus="$(json_get "$RESP_BODY" .status)"
if [ "$activate_code" = "200" ] && printf '%s' "$activate_page" | grep -q 'password' \
   && [ "$RESP_CODE" = "200" ] && [ -n "$PROXY_HOST" ] && [ -n "$PROXY_PORT" ] && [ "$PROXY_PORT" != "null" ] \
   && [ -n "$PROXY_USER" ] && [ -n "$PROXY_PASS" ] && [ "$PROXY_PASS" != "null" ]; then
  pass "$STEP"
  note "activation page: $(printf '%s' "$activate_page" | strip_tags | grep -o 'Write the password down now[^.]*\.' | head -1)"
  note "proxy settings: host $PROXY_HOST port $PROXY_PORT username $PROXY_USER password $(mask "$PROXY_PASS") · container status $cstatus"
else
  die "$STEP (/activate ${activate_code:-?}, /api/me/container ${RESP_CODE:-?}: $(printf '%s' "$RESP_BODY" | snippet))"
fi

STEP="7. the customer's container becomes healthy (hosting polls the runtime; within ${WAIT_SECS}s)"
last=""; ok=1
for ((i = 0; i < WAIT_SECS; i++)); do
  pget "$PORTAL_URL/api/me/container"
  s="$(json_get "$RESP_BODY" .status)"
  if [ "$s" != "$last" ]; then note "status: ${s:-?}"; last="$s"; fi
  if [ "$s" = "healthy" ]; then ok=0; break; fi
  if [ "$s" = "error" ]; then break; fi
  sleep 1
done
if [ "$ok" = "0" ]; then pass "$STEP"; else die "$STEP (last status ${last:-none}; hosting log: docker compose logs hosting)"; fi

STEP="7b. both containers are healthy: hosting reports the box and the private site (site.status) as healthy (within ${WAIT_SECS}s)"
SITE_STATE="absent"; box_state=""
for ((i = 0; i < WAIT_SECS; i++)); do
  req nojar GET "$HOSTING_URL/v1/customers/$HOSTING_CUSTOMER_ID" -H "Authorization: Bearer ${HOSTING_TOKEN}"
  SITE_STATE="$(json_get "$RESP_BODY" .site.status)"; box_state="$(json_get "$RESP_BODY" .status)"
  if [ "$SITE_STATE" = "absent" ] || { [ "$SITE_STATE" = "healthy" ] && [ "$box_state" = "healthy" ]; }; then break; fi
  sleep 1
done
if [ "$SITE_STATE" = "absent" ]; then
  skip "$STEP — hosting reports no site (MD_SITE_ENABLED=false); the private-site steps are skipped"
elif [ "$SITE_STATE" = "healthy" ] && [ "$box_state" = "healthy" ]; then
  pass "$STEP"; note "box $box_state · site $SITE_STATE"
else
  fail "$STEP (box ${box_state:-?}, site ${SITE_STATE:-?}; docker compose logs hosting)"
fi

STEP="8. a request through the hosted proxy WITHOUT credentials is refused: 407 Proxy Authentication Required (A-14)"
code="$(proxied_code)"
if [ "$code" = "407" ]; then pass "$STEP"; else fail "$STEP (got ${code})"; fi

STEP="9. WITH the customer's credentials the request is refused by default deny: 403 (R8) — and the class is noticed (R41)"
# --proxy-user is curl's http://user:pass@host:port, safe for any password characters.
code="$(proxied_code --proxy-user "${PROXY_USER}:${PROXY_PASS}")"
if [ "$code" = "403" ]; then pass "$STEP"; else fail "$STEP (got ${code})"; fi

STEP="10. the dashboard announces the new class ${TARGET_CLASS} with its enable actions (R40, R41)"
pget "$PORTAL_URL/app"
if [ "$RESP_CODE" = "200" ] && printf '%s' "$RESP_BODY" | grep -q "$TARGET_CLASS" && printf '%s' "$RESP_BODY" | grep -q 'enable_egress'; then
  pass "$STEP"
  note "notice: $(printf '%s' "$RESP_BODY" | strip_tags | grep -o "new class ${TARGET_CLASS}[^)]*)" | head -1)"
else
  fail "$STEP (got ${RESP_CODE:-no response}; class listed: $(printf '%s' "$RESP_BODY" | grep -c "$TARGET_CLASS"))"
fi

STEP="11. enable egress and capture for ${TARGET_CLASS} from the dashboard (POST /app/switch/{class} → box PUT /v1/switchboard, R7)"
ppost "$PORTAL_URL/app/switch/$TARGET_CLASS" --data-urlencode "csrf=$CSRF" --data-urlencode "switch=egress" --data-urlencode "value=on"
c1="$RESP_CODE"
ppost "$PORTAL_URL/app/switch/$TARGET_CLASS" --data-urlencode "csrf=$CSRF" --data-urlencode "switch=capture" --data-urlencode "value=on"
c2="$RESP_CODE"
if [ "$c1" = "303" ] && [ "$c2" = "303" ]; then pass "$STEP"; else fail "$STEP (egress ${c1:-?}, capture ${c2:-?})"; fi

STEP="12. the same request through the proxy is now permitted (200)"
code="$(proxied_code --proxy-user "${PROXY_USER}:${PROXY_PASS}")"
if [ "$code" = "200" ]; then pass "$STEP"; else fail "$STEP (got ${code})"; fi

STEP="13. the dashboard lists ${TARGET_CLASS} in the switchboard with egress and capture on"
pget "$PORTAL_URL/app"
row="$(printf '%s' "$RESP_BODY" | grep -o "<tr><td><code>${TARGET_CLASS}</code></td>.*" | sed 's#</tr>.*##' | strip_tags | cut -c1-140 || true)"
if [ "$RESP_CODE" = "200" ] && [ -n "$row" ] && printf '%s' "$RESP_BODY" | grep -q "action=\"/app/switch/${TARGET_CLASS}\""; then
  pass "$STEP"; note "switchboard row: $row"
else
  fail "$STEP (got ${RESP_CODE:-no response}; row: ${row:-not found})"
fi

# ---------------------------------------------------------------------------
# The private site (contracts/site/README.md): browser → portal /md/{handle}/ → hosting → the
# customer's site container → the box. Skipped when hosting runs without sites.
SITE_PATH="/md/${PROXY_USER}"
if [ "$SITE_STATE" = "absent" ]; then
  skip "13b-13h. the private site (login lands on ${SITE_PATH}/, CSRF meta, PUT with and without the token, another handle 404, site.json) — no site container"
else
  STEP="13b. a fresh login now lands on the private site ${SITE_PATH}/ (not on the device guide)"
  : > "$JAR"
  ppost "$PORTAL_URL/login" --data-urlencode "email=$DEMO_EMAIL" --data-urlencode "password=$DEMO_PASSWORD"
  if [ "$RESP_CODE" = "303" ] && [ "$RESP_LOCATION" = "${SITE_PATH}/" ]; then
    pass "$STEP"; note "login 303 → $RESP_LOCATION"
  else
    fail "$STEP (got ${RESP_CODE:-no response}, location ${RESP_LOCATION:-none})"
  fi
  pget "$PORTAL_URL/account"
  CSRF="$(csrf_of "$RESP_BODY")"   # the new session's token

  STEP="13c. GET ${SITE_PATH}/ is the site's page and carries the session's CSRF token in <meta name=\"md-csrf\"> (no placeholder left, no inline script)"
  pget "$PORTAL_URL${SITE_PATH}/"
  if [ "$RESP_CODE" = "200" ] && [ -n "$CSRF" ] \
     && printf '%s' "$RESP_BODY" | grep -q "<meta name=\"md-csrf\" content=\"${CSRF}\">" \
     && ! printf '%s' "$RESP_BODY" | grep -q '__MD_CSRF__' && ! printf '%s' "$RESP_BODY" | grep -q '<script>'; then
    pass "$STEP"; note "csrf token $(mask "$CSRF") is in the page"
  else
    fail "$STEP (got ${RESP_CODE:-no response}; meta present: $(printf '%s' "$RESP_BODY" | grep -c 'name="md-csrf"'))"
  fi

  STEP="13d. a write WITHOUT the X-CSRF-Token header is refused: PUT ${SITE_PATH}/api/md/switchboard/${TARGET_CLASS} → 403"
  req jar PUT "$PORTAL_URL${SITE_PATH}/api/md/switchboard/${TARGET_CLASS}" -H 'Content-Type: application/json' --data '{"egress":false}'
  if [ "$RESP_CODE" = "403" ]; then pass "$STEP"; else fail "$STEP (got ${RESP_CODE:-no response})"; fi
  code="$(proxied_code --proxy-user "${PROXY_USER}:${PROXY_PASS}")"
  if [ "$code" = "200" ]; then note "and nothing changed: the proxy still permits ${TARGET_CLASS} (200)"; else fail "13d. the refused write changed something: proxy now answers ${code}"; fi

  STEP="13e. a PUT WITH the header switches egress for ${TARGET_CLASS} off (200) and the proxy refuses (403) — the site passes it to the box"
  req jar PUT "$PORTAL_URL${SITE_PATH}/api/md/switchboard/${TARGET_CLASS}" -H 'Content-Type: application/json' -H "X-CSRF-Token: ${CSRF}" --data '{"egress":false}'
  put_off="$RESP_CODE"; code="$(proxied_code --proxy-user "${PROXY_USER}:${PROXY_PASS}")"
  if [ "$put_off" = "200" ] && [ "$code" = "403" ]; then pass "$STEP"; else fail "$STEP (PUT ${put_off:-?}, proxied ${code:-?})"; fi

  STEP="13f. a PUT with the header switches egress on again (200) and the proxied request now succeeds (200)"
  req jar PUT "$PORTAL_URL${SITE_PATH}/api/md/switchboard/${TARGET_CLASS}" -H 'Content-Type: application/json' -H "X-CSRF-Token: ${CSRF}" --data '{"egress":true}'
  put_on="$RESP_CODE"; code="$(proxied_code --proxy-user "${PROXY_USER}:${PROXY_PASS}")"
  if [ "$put_on" = "200" ] && [ "$code" = "200" ]; then pass "$STEP"; else fail "$STEP (PUT ${put_on:-?}, proxied ${code:-?})"; fi

  STEP="13g. a handle that is not the customer's (someone else's, or nobody's) is a 404 on the portal"
  pget "$PORTAL_URL/md/md-0000000000000000/"
  if [ "$RESP_CODE" = "404" ]; then pass "$STEP"; else fail "$STEP (got ${RESP_CODE:-no response})"; fi

  STEP="13h. GET /account/data/site.json is 200 and holds the site's own data (preferences, devices)"
  pget "$PORTAL_URL/account/data/site.json"
  if [ "$RESP_CODE" = "200" ] && [ "$(json_get "$RESP_BODY" '.preferences.notify_new_class')" != "" ] && [ "$(json_get "$RESP_BODY" '.devices')" != "" ]; then
    pass "$STEP"; note "site.json: $(printf '%s' "$RESP_BODY" | tr -d '\n' | cut -c1-120)"
  else
    fail "$STEP (got ${RESP_CODE:-no response}: $(printf '%s' "$RESP_BODY" | snippet))"
  fi
fi

pay_session 1 "14. upgrade:"

STEP="15. the account offers the migration: a LocalDefender subscription is active and a hosted container exists"
pget "$PORTAL_URL/account"
CSRF="$(csrf_of "$RESP_BODY")"
if [ "$RESP_CODE" = "200" ] && printf '%s' "$RESP_BODY" | grep -q 'Migrate my data to my LocalDefender' && [ -n "$CSRF" ]; then
  pass "$STEP"
  while IFS= read -r line; do note "subscription: $line"; done < <(
    printf '%s' "$RESP_BODY" | grep -o '<tr><td>[^<]*(plan [0-9])</td><td><code>[a-z_]*</code>' | strip_tags | head -3)
else
  die "$STEP (got ${RESP_CODE:-no response})"
fi

STEP="16. export: POST /account/migrate/export returns the encrypted bundle and the migration key — shown once (A-15, R26)"
ppost "$PORTAL_URL/account/migrate/export" -H 'Accept: application/json' --data-urlencode "csrf=$CSRF"
BUNDLE_ID="$(json_get "$RESP_BODY" .bundle_id)"
MIG_KEY="$(json_get "$RESP_BODY" .migration_key)"
size="$(json_get "$RESP_BODY" .size_bytes)"
alg="$(json_get "$RESP_BODY" .bundle.alg)"
if [ "$RESP_CODE" = "200" ] && [ -n "$BUNDLE_ID" ] && [ "$BUNDLE_ID" != "null" ] && [ -n "$MIG_KEY" ] && [ "$MIG_KEY" != "null" ]; then
  BUNDLE_FILE="$DEMO_DIR/bundle-$BUNDLE_ID.json"
  KEY_FILE="$DEMO_DIR/migration-key-$BUNDLE_ID.txt"
  json_get "$RESP_BODY" .bundle > "$BUNDLE_FILE"
  printf '%s\n' "$MIG_KEY" > "$KEY_FILE"
  chmod 600 "$BUNDLE_FILE" "$KEY_FILE"
  pass "$STEP"
  note "bundle $BUNDLE_ID · $alg · $size bytes · key $(mask "$MIG_KEY")"
  note "saved: $BUNDLE_FILE and $KEY_FILE (mode 0600)"
else
  die "$STEP (got ${RESP_CODE:-no response}: $(printf '%s' "$RESP_BODY" | snippet))"
fi

STEP="17. the new LocalDefender (localdefender-box) is a fresh box awaiting the import (GET /v1/identity → awaiting_import: true)"
box GET /v1/identity
awaiting="$(json_get "$RESP_BODY" .awaiting_import)"
if [ "$RESP_CODE" = "200" ] && [ "$awaiting" = "true" ]; then
  pass "$STEP"
else
  fail "$STEP (got ${RESP_CODE:-no response}, awaiting_import=${awaiting:-?}). If the box was already imported into, reset it: docker compose rm -sfv localdefender-box && docker volume rm minedefender-phase1_localdefender-box-data && docker compose up -d localdefender-box"
fi

STEP="18. import the bundle with the key into localdefender-box (POST /v1/account/import): the chain continues from a restore entry (R81)"
IMPORT_BODY="$DEMO_DIR/.import-$BUNDLE_ID.json"
build_import_body "$KEY_FILE" "$BUNDLE_FILE" "$IMPORT_BODY" || true
box POST /v1/account/import -H 'Content-Type: application/json' --data @"$IMPORT_BODY"
rm -f "$IMPORT_BODY"
restore_seq="$(json_get "$RESP_BODY" .restore_seq)"
before="$(json_get "$RESP_BODY" .chain_length_before)"
after="$(json_get "$RESP_BODY" .chain_length)"
if [ "$RESP_CODE" = "200" ] && [ -n "$restore_seq" ] && [ "$restore_seq" != "null" ]; then
  pass "$STEP"; note "chain length before $before → after $after; restore event seq $restore_seq; bundle $(json_get "$RESP_BODY" .bundle_id)"
else
  fail "$STEP (got ${RESP_CODE:-no response}: $(printf '%s' "$RESP_BODY" | snippet))"
fi

STEP="19. the imported chain verifies (GET /v1/audit/verify ok) and its last event is restore"
box GET /v1/audit/verify
vok="$(json_get "$RESP_BODY" .ok)"; vlen="$(json_get "$RESP_BODY" .length)"
box GET /v1/audit/head
head_len="$(json_get "$RESP_BODY" .chain_length)"
box GET "/v1/audit/events?from=${head_len:-1}&limit=1"
last_type="$(json_get "$RESP_BODY" '.[0].event_type')"
if [ "$vok" = "true" ] && [ "$last_type" = "restore" ]; then
  pass "$STEP"; note "verify ok, length $vlen; event #$head_len is $last_type"
  box GET /v1/switchboard
  note "the box's switchboard after import: ${TARGET_CLASS} egress $(json_get "$RESP_BODY" ".\"${TARGET_CLASS}\".egress") capture $(json_get "$RESP_BODY" ".\"${TARGET_CLASS}\".capture") (same switches as the hosted container)"
else
  fail "$STEP (verify ok=${vok:-?}, last event ${last_type:-?})"
fi

STEP="20. confirm the migration: POST /account/migrate/confirm purges the hosted copy (audited hosting.purge, R5)"
ppost "$PORTAL_URL/account/migrate/confirm" --data-urlencode "csrf=$CSRF"
if [ "$RESP_CODE" = "303" ] && printf '%s' "$RESP_LOCATION" | grep -q 'notice=migrated'; then
  pass "$STEP"; note "303 → $RESP_LOCATION"
else
  fail "$STEP (got ${RESP_CODE:-no response}, location ${RESP_LOCATION:-none})"
fi

STEP="21. the hosted container is purged: hosting reports purged; the portal has no live container any more"
req nojar GET "$HOSTING_URL/v1/customers/$HOSTING_CUSTOMER_ID" -H "Authorization: Bearer ${HOSTING_TOKEN}"
hstatus="$(json_get "$RESP_BODY" .status)"; purged_at="$(json_get "$RESP_BODY" .purged_at)"
pget "$PORTAL_URL/api/me/container"
pstatus="$(json_get "$RESP_BODY" .status)"; perr="$(json_get "$RESP_BODY" .error)"
if [ "$hstatus" = "purged" ] && { [ "$pstatus" = "purged" ] || [ "$perr" = "no_container" ]; }; then
  pass "$STEP"; note "hosting: status purged at $purged_at · portal /api/me/container: ${pstatus:-$perr}"
else
  fail "$STEP (hosting status ${hstatus:-unreachable}, portal ${pstatus:-$perr})"
fi

STEP="22. the account shows the hosted subscription as migrated and the container as purged"
pget "$PORTAL_URL/account?notice=migrated"
if [ "$RESP_CODE" = "200" ] && printf '%s' "$RESP_BODY" | grep -q '<code>migrated</code>' && printf '%s' "$RESP_BODY" | grep -q '<code>purged</code>'; then
  pass "$STEP"
  note "account says: $(printf '%s' "$RESP_BODY" | strip_tags | grep -o 'Your hosted data was migrated[^.]*\.' | head -1)"
else
  fail "$STEP (got ${RESP_CODE:-no response}; migrated: $(printf '%s' "$RESP_BODY" | grep -c '<code>migrated</code>'), purged: $(printf '%s' "$RESP_BODY" | grep -c '<code>purged</code>'))"
fi

# ---------------------------------------------------------------------------
echo
if [ "$failures" -eq 0 ]; then
  echo "demo: all steps passed — the customer's data now lives on the LocalDefender; the hosted copy is gone."
  echo "      bundle and key: $DEMO_DIR (delete them when done)"
  exit 0
else
  echo "demo: ${failures} step(s) FAILED"
  exit 1
fi
