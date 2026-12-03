#!/usr/bin/env bash
# Verification gate: the single check to run after any change.
# Steps, in order, stopping at the first failure:
#   build, clippy, test (incl. md-acceptance), site-test (node), compose-config.
# Log:     tmp/verify/<UTC timestamp>.log
# Verdict: tmp/verify/latest.json  (status PASS|FAIL, failed_step, exit_code, steps, times, commit)
# Exit code: 0 on PASS, non-zero on FAIL. No sudo, nothing written outside the repo.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

OUT="$ROOT/tmp/verify"
mkdir -p "$OUT"
TS="$(date -u +%Y%m%dT%H%M%SZ)"
LOG="$OUT/$TS.log"
JSON="$OUT/latest.json"
START_ISO="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
COMMIT="$(git rev-parse --verify -q HEAD 2>/dev/null || echo no-commit)"

STEP_NAMES=(build clippy test site-test compose-config)
declare -A STATUS SECS
for s in "${STEP_NAMES[@]}"; do STATUS[$s]="NOT_RUN"; SECS[$s]=0; done
FAILED_STEP=""
FAILED_CODE=0

write_json() {
  local overall="$1" end_iso first=1 s
  end_iso="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
  {
    printf '{\n'
    printf '  "status": "%s",\n' "$overall"
    if [ -n "$FAILED_STEP" ]; then printf '  "failed_step": "%s",\n' "$FAILED_STEP"; else printf '  "failed_step": null,\n'; fi
    printf '  "exit_code": %d,\n' "$FAILED_CODE"
    printf '  "start": "%s",\n  "end": "%s",\n' "$START_ISO" "$end_iso"
    printf '  "commit": "%s",\n' "$COMMIT"
    printf '  "log": "tmp/verify/%s.log",\n' "$TS"
    printf '  "steps": [\n'
    for s in "${STEP_NAMES[@]}"; do
      [ $first -eq 1 ] || printf ',\n'
      first=0
      printf '    {"name": "%s", "status": "%s", "seconds": %d}' "$s" "${STATUS[$s]}" "${SECS[$s]}"
    done
    printf '\n  ]\n}\n'
  } > "$JSON.tmp"
  mv "$JSON.tmp" "$JSON"
}

# run_step NAME REQUIRED_TOOL_CHECK_CMD -- COMMAND...
run_step() {
  local name="$1" check="$2"; shift 3
  if [ -n "$check" ] && ! eval "$check" >/dev/null 2>&1; then
    STATUS[$name]="SKIPPED"
    echo "=== [$name] SKIPPED (tool check failed: $check)" | tee -a "$LOG"
    return 0
  fi
  echo "=== [$name] $* ($(date -u +%H:%M:%SZ))" | tee -a "$LOG"
  local t0=$SECONDS rc=0
  "$@" >>"$LOG" 2>&1 || rc=$?
  SECS[$name]=$((SECONDS - t0))
  if [ $rc -eq 0 ]; then
    STATUS[$name]="PASS"
    echo "=== [$name] PASS in ${SECS[$name]}s" | tee -a "$LOG"
  else
    STATUS[$name]="FAIL"
    FAILED_STEP="$name"; FAILED_CODE=$rc
    echo "=== [$name] FAIL exit $rc after ${SECS[$name]}s (see $LOG)" | tee -a "$LOG"
    write_json FAIL
    exit "$rc"
  fi
}

: > "$LOG"
echo "verify.sh start $START_ISO commit=$COMMIT" | tee -a "$LOG"
write_json RUNNING

run_step build          ""                              -- cargo build --workspace --locked
run_step clippy         "cargo clippy --version"        -- cargo clippy --workspace --all-targets --locked -- -D warnings
run_step test           ""                              -- cargo test --workspace --locked
run_step site-test      "command -v node"               -- node backend/site/test/run.js
run_step compose-config ""                              -- docker compose config --quiet

write_json PASS
echo "verify.sh PASS (verdict: tmp/verify/latest.json, log: $LOG)" | tee -a "$LOG"
