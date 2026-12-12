#!/usr/bin/env bash
set -uo pipefail

LOG_DIR="${LOG_DIR:-${RUNNER_TEMP:-/tmp}}"
OUT="$LOG_DIR/failure-summary.txt"
MAX_LINES=60
STEPS="${STEPS:-checkout:Check-out toolchain:Toolchain fmt:Format clippy:Clippy build:Build test:Test c_abi:C-header deny:cargo-deny}"

compiler_errors() {
  grep -E '(^|: )error(\[[^]]*\])?: ' "$1" | awk '!seen[$0]++'
}

failed_tests() {
  awk '
    /^---- .* stdout ----$/ { print "FAILED " $2; inside = 1; n = 0; next }
    /^(failures:|test result:)/ { inside = 0 }
    inside && NF > 0 && $0 !~ /^note: / && n < 5 { print "  " $0; n++ }
  ' "$1"
  grep -E '^test result: FAILED|^error: [0-9]+ targets? failed' "$1"
}

extract() {
  local id="$1"
  local log="$LOG_DIR/$id.log"
  local lines=""
  if [ ! -s "$log" ]; then
    echo "(no output captured)"
    return
  fi
  case "$id" in
    fmt) lines="$(grep -v '^$' "$log")" ;;
    clippy | build) lines="$(compiler_errors "$log")" ;;
    test) lines="$(compiler_errors "$log"; failed_tests "$log")" ;;
    c_abi) lines="$(grep -E "error|warning|smoke:" "$log")" ;;
    ndk) lines="$(compiler_errors "$log")" ;;
    gradle) lines="$(grep -E -A3 "^e: |error:|What went wrong" "$log" | grep -v "^--$")" ;;
    deny) lines="$(grep -E -A3 '^error(\[[^]]*\])?:' "$log" | grep -v '^--$')" ;;
  esac
  if [ -z "$lines" ]; then
    lines="$(tail -n 15 "$log")"
  fi
  printf '%s\n' "$lines"
}

failed=()
for entry in $STEPS; do
  var="OUTCOME_${entry%%:*}"
  var="${var^^}"
  if [ "${!var:-}" = "failure" ]; then
    failed+=("$entry")
  fi
done

workspace="${GITHUB_WORKSPACE:-/nonexistent}/"
{
  if [ "${#failed[@]}" -eq 0 ]; then
    echo "No checked step failed; another step did. See the job log."
  else
    budget=$(((MAX_LINES - ${#failed[@]}) / ${#failed[@]}))
    for entry in "${failed[@]}"; do
      echo "== Failed step: ${entry#*:} =="
      extract "${entry%%:*}" | sed -e "s#${workspace}##g" | head -n "$budget"
    done
  fi
} | head -n "$MAX_LINES" > "$OUT"

{
  echo "### CI failure summary"
  echo
  echo '```text'
  cat "$OUT"
  echo '```'
} >> "${GITHUB_STEP_SUMMARY:-/dev/null}"

text="$(cat "$OUT")"
text="${text//'%'/'%25'}"
text="${text//$'\r'/'%0D'}"
echo "::error title=failure-summary::${text//$'\n'/'%0A'}"
exit 0
