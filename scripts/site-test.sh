#!/usr/bin/env bash
# MineDefender Phase 1 — operator-run verification of the REAL customer-site image
# (backend/site/: PocketBase + hooks + htmx) against contracts/site/README.md.
#
#   scripts/site-test.sh               build the `site`, `localdefender` and `mailbox` Docker targets
#                                      (tagged :site-test, nothing else is retagged), then run
#   scripts/site-test.sh --no-build    use existing images (minedefender/md-*:phase1 unless
#                                      SITE_IMAGE / BOX_IMAGE / MAILBOX_IMAGE say otherwise)
#   scripts/site-test.sh --keep        do not remove the throwaway containers/network/volumes
#
# What it does: creates a throwaway network with a mailbox, ONE md-localdefender box and ONE site
# container (generated tokens; the site's port is published on 127.0.0.1 with an ephemeral port
# for this test only, production publishes none), makes the box see a class, and checks with
# curl every route of contract section 4.1-4.3 (status code and a body assertion each), the
# authentication of section 3, the hardening claims of the README (PocketBase admin UI and raw
# collections API unusable), the audit chain of the box after a switch change, the limits (51st
# device, 64 KiB body), the box-down behaviour (502 box_unavailable) and that neither token ever
# appears in `docker logs` of the site. One PASS/FAIL line per check; exit 1 if any failed.
#
# Safety: every container, volume and the network it creates carries the unique prefix
# `md-sitetest-<pid>-<epoch>` and is removed by name on exit (trap); it never lists, stops or
# removes anything it did not create.
#
# This script was written without Docker on the author's machine: it has never been run. Read
# the first FAIL line before suspecting the product, the script may be wrong too.
#
# Needs: docker, curl, and jq or python3 (JSON). Environment: SITE_IMAGE, BOX_IMAGE,
# MAILBOX_IMAGE, DOCKER (the docker command), READY_SECS (default 120).
set -uo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DOCKER="${DOCKER:-docker}"
READY_SECS="${READY_SECS:-120}"
BUILD=1
KEEP=0
for arg in "$@"; do
  case "$arg" in
    --no-build) BUILD=0 ;;
    --keep) KEEP=1 ;;
    -h|--help) sed -n '2,28p' "$0"; exit 0 ;;
    *) echo "site-test: unknown argument $arg" >&2; exit 2 ;;
  esac
done

if [ "$BUILD" = "1" ]; then
  SITE_IMAGE="${SITE_IMAGE:-minedefender/md-site:site-test}"
  BOX_IMAGE="${BOX_IMAGE:-minedefender/md-localdefender:site-test}"
  MAILBOX_IMAGE="${MAILBOX_IMAGE:-minedefender/md-mailbox:site-test}"
else
  SITE_IMAGE="${SITE_IMAGE:-minedefender/md-site:phase1}"
  BOX_IMAGE="${BOX_IMAGE:-minedefender/md-localdefender:phase1}"
  MAILBOX_IMAGE="${MAILBOX_IMAGE:-minedefender/md-mailbox:phase1}"
fi

PREFIX="md-sitetest-$$-$(date +%s)"
NET="$PREFIX-net"
C_MAILBOX="$PREFIX-mailbox"; C_BOX="$PREFIX-box"; C_SITE="$PREFIX-site"
V_MAILBOX="$PREFIX-mailbox-data"; V_BOX="$PREFIX-box-data"; V_SITE="$PREFIX-site-data"
WORK="$(mktemp -d)"

pass=0; failures=0
ok()   { printf 'PASS  %s\n' "$1"; pass=$((pass + 1)); }
bad()  { printf 'FAIL  %s\n' "$1"; failures=$((failures + 1)); }
note() { printf '      %s\n' "$1"; }
die()  { bad "$1"; echo; echo "site-test: aborted — later checks need this ($failures FAIL)"; exit 1; }

cleanup() {
  local rc=$?
  if [ "$KEEP" = "1" ]; then
    echo "site-test: --keep: left $C_SITE $C_BOX $C_MAILBOX, network $NET and volumes $V_SITE $V_BOX $V_MAILBOX in place"
  else
    # By exact name only: nothing this script did not create can match.
    for c in "$C_SITE" "$C_BOX" "$C_MAILBOX"; do "$DOCKER" rm -fv "$c" >/dev/null 2>&1 || true; done
    for v in "$V_SITE" "$V_BOX" "$V_MAILBOX"; do "$DOCKER" volume rm -f "$v" >/dev/null 2>&1 || true; done
    "$DOCKER" network rm "$NET" >/dev/null 2>&1 || true
  fi
  rm -rf "$WORK"
  exit "$rc"
}
trap cleanup EXIT
trap 'exit 130' INT TERM

# ---------------------------------------------------------------------------
# JSON helpers (jq, else python3 -I). json_get <json> <path>, paths like .a.b, .[0].x, .items.
json_get() {
  local json="$1" path="$2"
  if command -v jq >/dev/null 2>&1; then
    printf '%s' "$json" | jq -r "$path" 2>/dev/null || true
  else
    printf '%s' "$json" | python3 -I -c '
import json, re, sys
try:
    v = json.load(sys.stdin)
    for idx, plain in re.findall(r"\[(\d+)\]|([^.\[\]]+)", sys.argv[1]):
        v = v[int(idx)] if idx != "" else v[plain]
    print("true" if v is True else "false" if v is False else "null" if v is None else json.dumps(v) if isinstance(v, (dict, list)) else v)
except Exception:
    pass
' "$path" 2>/dev/null || true
  fi
}
# json_len <json> <path> — length of the array/object at <path>, empty if not one.
json_len() {
  if command -v jq >/dev/null 2>&1; then
    printf '%s' "$1" | jq -r "$2 | length" 2>/dev/null || true
  else
    printf '%s' "$1" | python3 -I -c '
import json, re, sys
try:
    v = json.load(sys.stdin)
    for idx, plain in re.findall(r"\[(\d+)\]|([^.\[\]]+)", sys.argv[1]):
        v = v[int(idx)] if idx != "" else v[plain]
    print(len(v))
except Exception:
    pass
' "$2" 2>/dev/null || true
  fi
}

command -v curl >/dev/null 2>&1 || { echo "site-test: curl is required" >&2; exit 2; }
command -v jq >/dev/null 2>&1 || command -v python3 >/dev/null 2>&1 || { echo "site-test: jq or python3 is required" >&2; exit 2; }
"$DOCKER" info >/dev/null 2>&1 || { echo "site-test: cannot talk to the Docker daemon ($DOCKER info failed)" >&2; exit 2; }

rand_hex() { od -An -N"${1:-16}" -tx1 /dev/urandom | tr -d ' \n'; }
SITE_TOKEN="$(head -c 32 /dev/urandom | base64 | tr '+/' '-_' | tr -d '=\n')"
BOX_TOKEN="box-$(rand_hex 16)"
LAYER1_TOKEN="l1-$(rand_hex 8)"
ADMIN_TOKEN="adm-$(rand_hex 8)"
SETUP_CODE="site-test-$(rand_hex 6)"

echo "MineDefender Phase 1 — real site image check (contracts/site/README.md)"
echo "prefix $PREFIX · site image $SITE_IMAGE · box image $BOX_IMAGE · mailbox image $MAILBOX_IMAGE"
echo

# ---------------------------------------------------------------------------
# Images.
if [ "$BUILD" = "1" ]; then
  for pair in "site:$SITE_IMAGE" "localdefender:$BOX_IMAGE" "mailbox:$MAILBOX_IMAGE"; do
    target="${pair%%:*}"; image="${pair#*:}"
    if "$DOCKER" build -q -f "$ROOT/docker/Dockerfile" --target "$target" -t "$image" "$ROOT" >"$WORK/build-$target.log" 2>&1; then
      ok "image: Dockerfile target $target built as $image"
    else
      tail -15 "$WORK/build-$target.log" | sed 's/^/      /'
      die "image: Dockerfile target $target did not build (output above)"
    fi
  done
else
  for image in "$SITE_IMAGE" "$BOX_IMAGE" "$MAILBOX_IMAGE"; do
    if "$DOCKER" image inspect "$image" >/dev/null 2>&1; then ok "image: $image exists"; else die "image: $image does not exist (build it or drop --no-build)"; fi
  done
fi

# ---------------------------------------------------------------------------
# The throwaway world: network, mailbox, one box, one site.
NOPROXY=(-e HTTP_PROXY= -e HTTPS_PROXY= -e http_proxy= -e https_proxy= -e NO_PROXY='*' -e no_proxy='*')
wait_healthy() { # wait_healthy <container> — Docker's HEALTHCHECK says healthy
  local c="$1" i st
  for ((i = 0; i < READY_SECS; i++)); do
    st="$("$DOCKER" inspect -f '{{if .State.Health}}{{.State.Health.Status}}{{else}}none{{end}}' "$c" 2>/dev/null || echo missing)"
    [ "$st" = "healthy" ] && return 0
    [ "$st" = "missing" ] && return 1
    sleep 1
  done
  return 1
}

"$DOCKER" network create "$NET" >/dev/null 2>&1 || die "setup: cannot create the network $NET"
"$DOCKER" run -d --name "$C_MAILBOX" --network "$NET" "${NOPROXY[@]}" \
  -e MD_BIND=0.0.0.0:8100 -e MD_DATA_DIR=/data -e MD_SETUP_CODES="$SETUP_CODE" \
  -e MD_LAYER1_TOKEN="$LAYER1_TOKEN" -e MD_ADMIN_TOKEN="$ADMIN_TOKEN" \
  -e MD_TOKEN_TTL_SECS=3600 -e MD_TOKEN_GRACE_SECS=60 \
  -v "$V_MAILBOX:/data" "$MAILBOX_IMAGE" >/dev/null 2>&1 || die "setup: the mailbox container did not start"
wait_healthy "$C_MAILBOX" && ok "setup: mailbox healthy" || die "setup: the mailbox did not become healthy in ${READY_SECS}s"

"$DOCKER" run -d --name "$C_BOX" --network "$NET" "${NOPROXY[@]}" -p 127.0.0.1::8080 \
  -e MD_PROXY_BIND=0.0.0.0:3128 -e MD_MGMT_BIND=0.0.0.0:8080 -e MD_MGMT_TOKEN="$BOX_TOKEN" \
  -e MD_MGMT_ALLOWED_CIDRS=10.0.0.0/8,172.16.0.0/12,192.168.0.0/16,127.0.0.0/8 \
  -e MD_DATA_DIR=/data -e MD_MAILBOX_URL="http://$C_MAILBOX:8100" -e MD_SETUP_CODE="$SETUP_CODE" \
  -e MD_INFERENCE_URL=http://127.0.0.1:1 -e MD_EGRESS_DEFAULT=deny \
  -e MD_CATALOGUE_PATH=/app/assets/catalogue.json -e MD_LESSONS_PATH=/app/assets/lessons.json \
  -v "$V_BOX:/data" "$BOX_IMAGE" >/dev/null 2>&1 || die "setup: the box container did not start"
wait_healthy "$C_BOX" && ok "setup: md-localdefender box healthy" || die "setup: the box did not become healthy in ${READY_SECS}s (docker logs $C_BOX)"
BOX_PORT="$("$DOCKER" port "$C_BOX" 8080/tcp | head -1 | sed 's/.*://')"
BOX="http://127.0.0.1:$BOX_PORT"

"$DOCKER" run -d --name "$C_SITE" --network "$NET" "${NOPROXY[@]}" -p 127.0.0.1::8090 \
  -e MD_BOX_URL="http://$C_BOX:8080" -e MD_MGMT_TOKEN="$BOX_TOKEN" -e MD_SITE_TOKEN="$SITE_TOKEN" \
  -v "$V_SITE:/pb_data" "$SITE_IMAGE" >/dev/null 2>&1 || die "setup: the site container did not start"
wait_healthy "$C_SITE" && ok "setup: site container healthy (its HEALTHCHECK, GET /api/health)" || die "setup: the site did not become healthy in ${READY_SECS}s (docker logs $C_SITE)"
SITE_PORT="$("$DOCKER" port "$C_SITE" 8090/tcp | head -1 | sed 's/.*://')"
SITE="http://127.0.0.1:$SITE_PORT"
note "site $SITE · box $BOX (both on loopback, ephemeral ports, for this test only)"

# ---------------------------------------------------------------------------
# HTTP helpers. call <METHOD> <path> [curl args…] → CODE, BODY, CTYPE.
# NOTOKEN=1 sends no token; USE_TOKEN=<t> sends another one.
CODE=""; BODY=""; CTYPE=""
call() {
  local method="$1" path="$2"; shift 2
  local -a hdr=()
  [ "${NOTOKEN:-0}" = "1" ] || hdr=(-H "X-MD-Site-Token: ${USE_TOKEN:-$SITE_TOKEN}")
  : > "$WORK/h"
  BODY="$(curl -sS --max-time 30 --path-as-is -X "$method" ${hdr[@]+"${hdr[@]}"} -D "$WORK/h" "$@" "$SITE$path" 2>/dev/null || true)"
  CODE="$(sed -n 's/^HTTP\/[0-9.]* \([0-9]\{3\}\).*/\1/p' "$WORK/h" | tail -1)"
  CTYPE="$(sed -n 's/^[Cc]ontent-[Tt]ype: *//p' "$WORK/h" | tail -1 | tr -d '\r')"
}
JSON=(-H 'Content-Type: application/json')
FORM=(-H 'Content-Type: application/x-www-form-urlencoded')
box_call() { # box_call <METHOD> <path> → BOX_CODE, BOX_BODY (the box's own management API)
  BOX_BODY="$(curl -sS --max-time 30 -X "$1" -H "Authorization: Bearer $BOX_TOKEN" -w '\n%{http_code}' "$BOX$2" 2>/dev/null || true)"
  BOX_CODE="${BOX_BODY##*$'\n'}"; BOX_BODY="${BOX_BODY%$'\n'*}"
}

# check <label> <want code> [body needle (fixed string)] [content-type needle]
check() {
  local label="$1" want="$2" needle="${3:-}" ctn="${4:-}" why=""
  [ "$CODE" = "$want" ] || why="status ${CODE:-none}, expected $want"
  if [ -z "$why" ] && [ -n "$needle" ] && ! printf '%s' "$BODY" | grep -qF -- "$needle"; then why="body lacks: $needle"; fi
  if [ -z "$why" ] && [ -n "$ctn" ] && ! printf '%s' "$CTYPE" | grep -qi -- "$ctn"; then why="content-type ${CTYPE:-none}, expected $ctn"; fi
  if [ -z "$why" ]; then ok "$label"; else bad "$label ($why; body: $(printf '%s' "$BODY" | tr -d '\n\r' | cut -c1-120))"; fi
}
# check_json <label> <jq-path> <want value> — BODY's value at path equals want.
check_json() {
  local got; got="$(json_get "$BODY" "$2")"
  if [ "$got" = "$3" ]; then ok "$1"; else bad "$1 (got ${got:-nothing}, expected $3; body: $(printf '%s' "$BODY" | tr -d '\n\r' | cut -c1-120))"; fi
}

# check_len <label> <path> <want> — the array/object at path in BODY has want elements.
check_len() {
  local got; got="$(json_len "$BODY" "$2")"
  if [ "$got" = "$3" ]; then ok "$1"; else bad "$1 (got ${got:-nothing}, expected $3; body: $(printf '%s' "$BODY" | tr -d '\n\r' | cut -c1-120))"; fi
}

# Make the box see a class: a request to a host through its proxy (default deny: refused, noticed).
CLASS="site-test.example"
"$DOCKER" exec "$C_BOX" curl -sS -o /dev/null --max-time 10 -x http://127.0.0.1:3128 "http://$CLASS/" >/dev/null 2>&1 || true
for ((i = 0; i < 30; i++)); do
  box_call GET /v1/switchboard
  printf '%s' "$BOX_BODY" | grep -qF "\"$CLASS\"" && break
  sleep 1
done
if printf '%s' "$BOX_BODY" | grep -qF "\"$CLASS\""; then ok "setup: the box knows class $CLASS (refused, noticed)"; else die "setup: the box did not record class $CLASS (is curl in the box image? docker logs $C_BOX)"; fi
box_call GET /v1/audit/verify; AUDIT0="$(json_get "$BOX_BODY" .length)"
note "box audit length before the checks: ${AUDIT0:-?}"

echo
echo "--- section 3: authentication ---"
NOTOKEN=1 call GET /api/health;                      check "GET /api/health without a token -> 200" 200
for path in / /ui/status /api/md/status /assets/site.js /api/md/export; do
  NOTOKEN=1 call GET "$path";                        check "GET $path without a token -> 401 unauthorized" 401 '"error":"unauthorized"'
done
USE_TOKEN="wrong-token" call GET /;                  check "GET / with a wrong token -> 401" 401 '"error":"unauthorized"'
USE_TOKEN="${SITE_TOKEN}x" call GET /api/md/status;  check "GET /api/md/status with the token plus a byte -> 401" 401
NOTOKEN=1 call PUT /api/md/preferences "${JSON[@]}" --data '{"display_name":"x"}'
check "PUT /api/md/preferences without a token -> 401 (and changes nothing)" 401
call GET /api/md/preferences;                        check_json "preferences were not changed by the refused PUT" .display_name ""
NOTOKEN=1 call GET /_/;                              check "GET /_/ (admin UI) without a token -> 401" 401
NOTOKEN=1 call GET /api/collections/preferences/records; check "GET /api/collections/preferences/records without a token -> 401" 401
NOTOKEN=1 call GET /api/settings;                    check "GET /api/settings without a token -> 401" 401

echo
echo "--- PocketBase's own surfaces are unusable even with a valid token ---"
call GET /api/collections/preferences/records
if [[ "$CODE" =~ ^4 ]] || { [ "$CODE" = "200" ] && ! printf '%s' "$BODY" | grep -q '"items":\[{'; }; then
  ok "GET /api/collections/preferences/records with a valid token -> $CODE, no records (rules are superuser-only)"
else bad "GET /api/collections/preferences/records with a valid token returned $CODE: $(printf '%s' "$BODY" | cut -c1-120)"; fi
call GET /api/collections/devices/records
if [[ "$CODE" =~ ^4 ]] || { [ "$CODE" = "200" ] && ! printf '%s' "$BODY" | grep -q '"items":\[{'; }; then
  ok "GET /api/collections/devices/records with a valid token -> $CODE, no records"
else bad "GET /api/collections/devices/records with a valid token returned $CODE: $(printf '%s' "$BODY" | cut -c1-120)"; fi
call GET /_/
if [[ "$CODE" =~ ^4 ]] || { [[ "$CODE" =~ ^2 ]] && ! printf '%s' "$BODY" | grep -qF -e "$SITE_TOKEN" -e "$BOX_TOKEN"; }; then
  ok "GET /_/ with a valid token -> $CODE and no secret in the body (hosting never relays /_/ either, section 6)"
else bad "GET /_/ with a valid token returned $CODE: $(printf '%s' "$BODY" | cut -c1-120)"; fi
call POST /api/collections/devices/records "${JSON[@]}" --data '{"name":"x","kind":"tv"}'
if [[ "$CODE" =~ ^4 ]]; then ok "POST /api/collections/devices/records with a valid token -> $CODE (cannot create records past the hooks)"; else bad "POST /api/collections/devices/records with a valid token returned $CODE"; fi
call GET /api/md/devices;                            check_len "the refused raw write created no device" .devices 0

echo
echo "--- section 4.1: page and assets ---"
call GET /;                                          check "GET / -> 200 text/html with the md-csrf placeholder" 200 '<meta name="md-csrf" content="__MD_CSRF__">' 'text/html'
if printf '%s' "$BODY" | grep -Eqi '(src|href|action)="(https?:)?//'; then bad "GET / has an absolute or protocol-relative URL (all URLs must be relative)"; else ok "GET / has only relative URLs"; fi
if printf '%s' "$BODY" | grep -oi '<script[^>]*>' | grep -vqi 'src='; then bad "GET / has an inline <script>"; else ok "GET / has no inline <script> (every script has src=)"; fi
if printf '%s' "$BODY" | grep -Eqi '[[:space:]]on[a-z]+="'; then bad "GET / has an inline event handler attribute"; else ok "GET / has no inline event handler attribute"; fi
call GET /assets/site.js;                            check "GET /assets/site.js -> 200 javascript" 200 '' 'javascript'
call GET /assets/site.css;                           check "GET /assets/site.css -> 200 text/css" 200 '' 'text/css'
call GET /assets/htmx.min.js;                        check "GET /assets/htmx.min.js -> 200 javascript" 200 'htmx' 'javascript'
call GET /assets/other.js;                           check "GET /assets/other.js (not one of the three) -> 404" 404
call GET '/assets/..%2fsite.js';                     check "GET /assets/..%2fsite.js -> 404" 404
call GET '/assets/%2e%2e%2f%2e%2e%2fetc%2fpasswd';   check "GET /assets/%2e%2e%2f%2e%2e%2fetc%2fpasswd -> 404" 404
call GET /nothing;                                   check "GET /nothing -> 404 not_found" 404 '"error":"not_found"'

echo
echo "--- section 4.2: JSON API ---"
call GET /api/md/status
check "GET /api/md/status -> 200 box_reachable:true" 200 '"box_reachable":true'
check_json "  status audit.ok is true" .audit.ok true
cls="$(json_get "$BODY" .classes)"; [ "${cls:-0}" -ge 1 ] 2>/dev/null && ok "  status classes >= 1 (is $cls)" || bad "  status classes is ${cls:-?}, expected >= 1"
call GET /api/md/switchboard;                        check "GET /api/md/switchboard -> 200, the box's body (has $CLASS)" 200 "\"$CLASS\"" 'json'
call GET /api/md/notices;                            check "GET /api/md/notices -> 200 with the pending notice" 200 "$CLASS" 'json'
NOTICE_ID="$(json_get "$BODY" '.[0].id')"
call GET /api/md/tracker;                            check "GET /api/md/tracker -> 200" 200 '' 'json'
call GET /api/md/activity;                           check "GET /api/md/activity (default limit) -> 200" 200 '' 'json'
call GET '/api/md/activity?limit=5';                 check "GET /api/md/activity?limit=5 -> 200" 200
call GET '/api/md/activity?limit=0';                 check "GET /api/md/activity?limit=0 -> 422 invalid_limit" 422 'invalid_limit'
call GET '/api/md/activity?limit=101';               check "GET /api/md/activity?limit=101 -> 422 invalid_limit" 422 'invalid_limit'
call GET '/api/md/activity?limit=x';                 check "GET /api/md/activity?limit=x -> 422 invalid_limit" 422 'invalid_limit'

call GET /api/md/coverage;                           check "GET /api/md/coverage -> 200" 200 '"recorded"' 'json'
fixed_ok=1
if command -v jq >/dev/null 2>&1; then
  all="$(printf '%s' "$BODY" | jq -r '(.recorded + .not_recorded + .not_covered)[]' 2>/dev/null)"
else
  all="$(printf '%s' "$BODY" | python3 -I -c 'import json,sys; d=json.load(sys.stdin); print("\n".join(d["recorded"]+d["not_recorded"]+d["not_covered"]))' 2>/dev/null)"
fi
for s in \
  "Which server was contacted (its name and port)." \
  "When the connection started and ended." \
  "How many bytes went each way." \
  "Nothing inside the connection: no page contents, messages, searches, passwords or form entries." \
  "Not the address of the page you opened, only the server's name." \
  "Nothing at all for a class whose capture switch is off." \
  "Devices you have not pointed at your private proxy." \
  "A phone's traffic over mobile data; the proxy setting applies to Wi-Fi only." \
  "Apps and devices that ignore the proxy setting, such as many smart TVs and games consoles."; do
  printf '%s\n' "$all" | grep -qxF -- "$s" || { fixed_ok=0; note "missing statement: $s"; }
done
[ "$fixed_ok" = "1" ] && ok "  coverage carries the nine fixed statements of section 5 verbatim" || bad "  coverage lacks a fixed statement (listed above)"

echo "  switchboard:"
call PUT "/api/md/switchboard/$CLASS" "${JSON[@]}" --data '{"refine_and_sell":true}'
check "PUT switchboard {refine_and_sell:true} -> 422 not_available_on_hosted (R1)" 422 'not_available_on_hosted'
call PUT "/api/md/switchboard/$CLASS" "${JSON[@]}" --data '{"egress":true,"refine_and_sell":true}'
check "PUT switchboard {egress:true,refine_and_sell:true} -> 422 not_available_on_hosted" 422 'not_available_on_hosted'
box_call GET /v1/audit/verify; AUDIT1="$(json_get "$BOX_BODY" .length)"
[ "$AUDIT1" = "$AUDIT0" ] && ok "  the refused refine_and_sell writes did not touch the box's audit chain (length $AUDIT1)" || bad "  the box's audit length moved from ${AUDIT0:-?} to ${AUDIT1:-?} after refused writes"
call PUT "/api/md/switchboard/$CLASS" "${JSON[@]}" --data '{}';                   check "PUT switchboard {} -> 422" 422
call PUT "/api/md/switchboard/$CLASS" "${JSON[@]}" --data '{"egress":"yes"}';     check "PUT switchboard {egress:\"yes\"} -> 422" 422
call PUT "/api/md/switchboard/A" "${JSON[@]}" --data '{"egress":true}';           check "PUT switchboard/A (uppercase class) -> 422 invalid_class" 422 'invalid_class'
call PUT "/api/md/switchboard/a..b" "${JSON[@]}" --data '{"egress":true}';        check "PUT switchboard/a..b -> 422 invalid_class" 422 'invalid_class'
call PUT "/api/md/switchboard/$CLASS" "${JSON[@]}" --data '{"egress":true}'
check "PUT switchboard/$CLASS {egress:true} -> 200 (the box's answer)" 200 '"egress":true'
box_call GET '/v1/audit/events?limit=1000'
if printf '%s' "$BOX_BODY" | grep -qF 'switch.changed' && printf '%s' "$BOX_BODY" | grep -qF "\"class\":\"$CLASS\""; then ok "  the box's GET /v1/audit/events holds the switch.changed event for $CLASS"; else bad "  the box's audit events show no switch.changed for $CLASS"; fi
box_call GET /v1/audit/verify
if [ "$(json_get "$BOX_BODY" .ok)" = "true" ] && [ "$(json_get "$BOX_BODY" .length)" -gt "${AUDIT0:-0}" ] 2>/dev/null; then ok "  the box's GET /v1/audit/verify is ok and the chain grew ($AUDIT0 -> $(json_get "$BOX_BODY" .length))"; else bad "  the box's audit verify: $BOX_BODY"; fi
box_call GET /v1/switchboard
printf '%s' "$BOX_BODY" | tr -d ' \n' | grep -qF '"egress":true' && ok "  the box's own switchboard shows egress on (the site only passed it on)" || bad "  the box's switchboard does not show egress on: $(printf '%s' "$BOX_BODY" | cut -c1-120)"
call GET /api/md/status;                             check_json "  /api/md/status audit.ok is still true after the change" .audit.ok true

box_call GET '/v1/audit/events?limit=1000'
if command -v jq >/dev/null 2>&1; then
  SEQ="$(printf '%s' "$BOX_BODY" | jq -r '[.[] | select(.event_type=="switch.changed")] | last | .seq' 2>/dev/null)"
else
  SEQ="$(printf '%s' "$BOX_BODY" | python3 -I -c 'import json,sys; e=[x for x in json.load(sys.stdin) if x["event_type"]=="switch.changed"]; print(e[-1]["seq"] if e else "")' 2>/dev/null)"
fi
echo "  notices and undo:"
if [ -n "$NOTICE_ID" ] && [ "$NOTICE_ID" != "null" ]; then
  call POST "/api/md/notices/$NOTICE_ID/enable_capture"
  if [ "$CODE" = "200" ] || [ "$CODE" = "404" ]; then ok "  notice action answered $CODE (the box's answer, passed through)"; else bad "  notice action answered ${CODE:-none}"; fi
else
  note "no notice id found in GET /api/md/notices; the notice action is checked only with malformed input"
fi
call POST "/api/md/notices/not-a-uuid/enable_capture";                                  check "POST notices/not-a-uuid/enable_capture -> 422 invalid_notice_id" 422 'invalid_notice_id'
call POST "/api/md/notices/00000000-0000-4000-8000-000000000000/enable_refine_and_sell"; check "POST notices/{uuid}/enable_refine_and_sell -> 422 invalid_action" 422 'invalid_action'
if [ -n "$SEQ" ] && [ "$SEQ" != "null" ]; then
  call POST "/api/md/activity/$SEQ/undo";            check "POST activity/$SEQ/undo -> 200 (the box undoes its own switch.changed)" 200
  box_call GET /v1/audit/verify
  [ "$(json_get "$BOX_BODY" .ok)" = "true" ] && ok "  the chain still verifies after the undo (length $(json_get "$BOX_BODY" .length))" || bad "  the chain does not verify after the undo: $BOX_BODY"
else
  bad "POST activity/{seq}/undo: could not find a switch.changed seq in the box's audit events"
fi
call POST /api/md/activity/abc/undo;                 check "POST activity/abc/undo -> 422 invalid_seq" 422 'invalid_seq'
call PUT "/api/md/switchboard/$CLASS" "${JSON[@]}" --data '{"egress":true}'; check "PUT switchboard/$CLASS {egress:true} again -> 200" 200

echo "  preferences:"
call GET /api/md/preferences;                        check "GET /api/md/preferences -> 200 defaults" 200 '"notify_new_class":true'
check_json "  default display_name is empty" .display_name ""
call PUT /api/md/preferences "${JSON[@]}" --data '{"display_name":"Sam","default_device":"mac","notify_new_class":false}'
check "PUT /api/md/preferences (full) -> 200 the stored object" 200 '"display_name":"Sam"'
call PUT /api/md/preferences "${JSON[@]}" --data '{"default_device":"android"}'
check "PUT /api/md/preferences (partial: only default_device) -> 200" 200 '"android"'
check_json "  partial update kept display_name" .display_name Sam
check_json "  partial update kept notify_new_class" .notify_new_class false
call GET /api/md/preferences;                        check_json "GET /api/md/preferences returns the stored default_device" .default_device android
call PUT /api/md/preferences "${JSON[@]}" --data "{\"display_name\":\"$(printf 'a%.0s' $(seq 1 65))\"}"; check "PUT preferences with a 65-character display_name -> 422 invalid_preferences" 422 'invalid_preferences'
call PUT /api/md/preferences "${JSON[@]}" --data '{"x":1}';                  check "PUT preferences with an unknown key -> 422 invalid_preferences" 422 'invalid_preferences'
call PUT /api/md/preferences "${JSON[@]}" --data '{"default_device":"linux"}'; check "PUT preferences default_device linux -> 422 invalid_preferences" 422 'invalid_preferences'

echo "  devices:"
call POST /api/md/devices "${JSON[@]}" --data '{"name":"Den TV","kind":"tv"}'
check "POST /api/md/devices -> 201 {id,name,kind,added_at}" 201 '"added_at"'
DEV_ID="$(json_get "$BODY" .id)"
call GET /api/md/devices;                            check "GET /api/md/devices -> 200 lists the device" 200 'Den TV'
call POST /api/md/devices "${JSON[@]}" --data '{"name":"","kind":"tv"}';           check "POST devices with an empty name -> 422 invalid_device" 422 'invalid_device'
call POST /api/md/devices "${JSON[@]}" --data '{"name":"x","kind":"fridge"}';       check "POST devices with kind fridge -> 422 invalid_device" 422 'invalid_device'
call DELETE "/api/md/devices/$DEV_ID";               check "DELETE /api/md/devices/{id} -> 204" 204
call DELETE "/api/md/devices/$DEV_ID";               check "DELETE the same id again -> 404 not_found" 404 'not_found'
call DELETE "/api/md/devices/.."
if [ "$CODE" = "404" ] || [ "$CODE" = "422" ]; then ok "DELETE /api/md/devices/.. -> $CODE (refused, nothing deleted)"; else bad "DELETE /api/md/devices/.. -> ${CODE:-none}"; fi
created=0; last=""
for ((i = 1; i <= 52; i++)); do
  call POST /api/md/devices "${JSON[@]}" --data "{\"name\":\"d$i\",\"kind\":\"other\"}"
  last="$CODE"
  [ "$CODE" = "201" ] && created=$((created + 1)) || break
done
if [ "$last" = "409" ] && [ "$created" = "50" ] && printf '%s' "$BODY" | grep -qF 'too_many_devices'; then ok "the 51st device -> 409 too_many_devices (50 were accepted)"; else bad "device limit: $created accepted, last answer ${last:-none}"; fi
call GET /api/md/export;                             check "GET /api/md/export -> 200 {preferences, devices}" 200 '"preferences"' 'json'
check_len "  export lists 50 devices" .devices 50
check_json "  export carries the stored display_name" .preferences.display_name Sam

echo
echo "--- section 4.3: HTML fragments ---"
for pair in status:md-status notices:md-notices switchboard:md-switchboard activity:md-activity tracker:md-tracker devices:md-devices preferences:md-preferences; do
  p="${pair%%:*}"; id="${pair#*:}"
  call GET "/ui/$p"; check "GET /ui/$p -> 200 text/html, root id $id" 200 "id=\"$id\"" 'text/html'
done
call PUT "/ui/switchboard/$CLASS" "${FORM[@]}" --data 'switch=capture&value=on'
check "PUT /ui/switchboard/{class} (switch=capture&value=on) -> 200 fragment md-switchboard" 200 'id="md-switchboard"' 'text/html'
box_call GET /v1/switchboard
printf '%s' "$BOX_BODY" | tr -d ' \n' | grep -qF '"capture":true' && ok "  the fragment write reached the box (capture on in the box's switchboard)" || bad "  the box does not show capture on after the fragment write"
call PUT "/ui/switchboard/$CLASS" "${FORM[@]}" --data 'switch=refine_and_sell&value=on'
check "PUT /ui/switchboard/{class} with switch=refine_and_sell -> 200 fragment (problem shown inside it, never switched on)" 200 'id="md-switchboard"'
box_call GET /v1/switchboard
printf '%s' "$BOX_BODY" | tr -d ' \n' | grep -qF '"refine_and_sell":true' && bad "  refine_and_sell is on in the box" || ok "  refine_and_sell is off in the box"
if [ -n "$NOTICE_ID" ] && [ "$NOTICE_ID" != "null" ]; then
  call POST "/ui/notices/$NOTICE_ID/enable_capture"; check "POST /ui/notices/{id}/enable_capture -> 200 fragment md-notices" 200 'id="md-notices"' 'text/html'
fi
call POST "/ui/activity/$SEQ/undo";                  check "POST /ui/activity/{seq}/undo -> 200 fragment md-activity" 200 'id="md-activity"' 'text/html'
call POST /ui/devices "${FORM[@]}" --data 'name=Mum%27s+phone&kind=phone'
check "POST /ui/devices -> 200 fragment md-devices (name escaped)" 200 'id="md-devices"' 'text/html'
# the list is full (50): the new one is refused inside the fragment; free one slot, then add
call GET /api/md/devices; D1="$(json_get "$BODY" '.devices[0].id')"
call DELETE "/ui/devices/$D1";                       check "DELETE /ui/devices/{id} -> 200 fragment md-devices" 200 'id="md-devices"' 'text/html'
call POST /ui/devices "${FORM[@]}" --data 'name=%3Cb%3EMum%27s+phone&kind=phone'
check "POST /ui/devices with markup in the name -> 200 fragment, escaped" 200 '&lt;b&gt;Mum&#39;s phone'
if printf '%s' "$BODY" | grep -qF '<b>Mum'; then bad "  the fragment contains an unescaped <b>"; else ok "  the fragment contains no unescaped markup from the customer"; fi
call PUT /ui/preferences "${FORM[@]}" --data 'display_name=Pat&default_device=windows&notify_new_class=on'
check "PUT /ui/preferences -> 200 fragment md-preferences" 200 'id="md-preferences"' 'text/html'
call GET /api/md/preferences;                        check_json "  the fragment write stored display_name" .display_name Pat

echo
echo "--- limits ---"
head -c 70000 /dev/zero | tr '\0' 'a' > "$WORK/big.txt"
{ printf '{"display_name":"'; cat "$WORK/big.txt"; printf '"}'; } > "$WORK/big.json"
call PUT /api/md/preferences "${JSON[@]}" --data-binary @"$WORK/big.json"
check "PUT /api/md/preferences with a 70 000-byte body -> 413 body_too_large" 413 'body_too_large'

echo
echo "--- the box goes away ---"
"$DOCKER" stop "$C_BOX" >/dev/null 2>&1 || die "cannot stop the box container"
sleep 2
call GET /api/md/status
check "box stopped: GET /api/md/status -> 200 box_reachable:false" 200 '"box_reachable":false'
check_json "  audit is null" .audit null
check_json "  classes is 0" .classes 0
check_json "  pending_notices is 0" .pending_notices 0
for pair in /api/md/switchboard /api/md/notices /api/md/tracker /api/md/activity; do
  call GET "$pair"; check "box stopped: GET $pair -> 502 box_unavailable" 502 'box_unavailable'
done
call PUT "/api/md/switchboard/$CLASS" "${JSON[@]}" --data '{"egress":false}'; check "box stopped: PUT switchboard -> 502 box_unavailable" 502 'box_unavailable'
call GET /ui/notices
check "box stopped: GET /ui/notices -> 200 fragment with a plain sentence (status 200 by contract)" 200 'id="md-notices"' 'text/html'
if printf '%s' "$BODY" | grep -qF -e "$C_BOX" -e "$BOX_TOKEN" -e "http://"; then bad "  the fragment leaks the box URL or a token"; else ok "  the fragment shows no box URL and no token"; fi
call GET /api/md/preferences;                        check "box stopped: GET /api/md/preferences still -> 200 (the site's own data)" 200

echo
echo "--- logs ---"
logs="$("$DOCKER" logs "$C_SITE" 2>&1 || true)"
n_site="$(printf '%s' "$logs" | grep -cF -- "$SITE_TOKEN" || true)"
n_box="$(printf '%s' "$logs" | grep -cF -- "$BOX_TOKEN" || true)"
if [ "${n_site:-0}" = "0" ] && [ "${n_box:-0}" = "0" ]; then ok "docker logs of the site contain neither the site token nor the box token ($(printf '%s' "$logs" | wc -l | tr -d ' ') lines)"; else bad "docker logs of the site contain a token (site token lines: $n_site, box token lines: $n_box)"; fi

echo
if [ "$failures" -eq 0 ]; then
  echo "site-test: $pass checks passed, none failed."
  exit 0
else
  echo "site-test: $failures FAILED, $pass passed."
  exit 1
fi
