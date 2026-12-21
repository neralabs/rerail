#!/usr/bin/env bash
# run-all.sh OUT JOBS: focused checks, with explicit expected counterexamples.
# Each line is: name pass|violate:Invariant team|home runner-arguments...
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
mkdir -p "$1"
out="$(cd "$1" && pwd)" jobs="$2"
export here out
# shellcheck disable=SC2016 # Variables intentionally expand in the child bash.
grep -v '^[[:space:]]*\(#\|$\)' "$jobs" | xargs -P "${PARALLEL:-2}" -L 1 bash -c '
  set -euo pipefail
  name="$0" expected="$1" runner="$2"; shift 2
  case "$runner" in
    team) script=check.sh ;;
    home) script=check-home.sh ;;
    *) echo "unknown runner $runner" >&2; exit 2 ;;
  esac
  rm -f "$out/$name.json" "$out/$name.steps"
  rc=0
  TLC_TRACE="$out/$name.json" bash "$here/$script" "$@" > "$out/$name.txt" 2>&1 || rc=$?
  if [[ -s "$out/$name.json" ]]; then
    python3 "$here/trace.py" "$out/$name.json" --final > "$out/$name.steps"
  fi
  case "$expected" in
    pass) [[ "$rc" = 0 ]] && grep -q "Model checking completed. No error has been found." "$out/$name.txt" ;;
    violate:*) grep -qF "Error: Invariant ${expected#violate:} is violated." "$out/$name.txt" ;;
    *) echo "unknown expectation $expected" >&2; exit 2 ;;
  esac || { echo "FAIL $name (exit $rc)"; cat "$out/$name.txt"; exit 1; }
  echo "OK $name ($expected): $(grep -E "^[0-9,]+ states generated" "$out/$name.txt")"
'
