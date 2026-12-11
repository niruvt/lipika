#!/usr/bin/env bash
# Writes a trimmed CI failure summary (at most 60 lines) for the failed steps:
# the step name, the first compiler errors in short form, and the names and
# messages of failed tests. Never copies a full log.
#
# Inputs:  OUTCOME_<STEP> variables and step logs $LOG_DIR/<step>.log.
# Outputs: $LOG_DIR/failure-summary.txt and the job summary.
set -uo pipefail

LOG_DIR="${LOG_DIR:-${RUNNER_TEMP:-/tmp}}"
OUT="$LOG_DIR/failure-summary.txt"
MAX_LINES=60
STEPS="fmt:Format clippy:Clippy build:Build test:Test deny:cargo-deny"

# Short-form compiler diagnostics: "file:line:col: error[E0308]: message".
compiler_errors() {
  grep -E '(^|: )error(\[[^]]*\])?: ' "$1" | awk '!seen[$0]++'
}

# Name of each failed test, followed by the first lines of its output.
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
    echo "No checked step failed; a setup step did. See the job log."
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

cat "$OUT"
exit 0
