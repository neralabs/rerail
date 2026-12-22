#!/usr/bin/env bash
# Runs the upgrade path's property tests (test/upgrade/) over seeds past the fast tier's, for SECONDS, in rounds of
# ROUND seeds (default 20, or 1 when RERAIL_UPGRADE_CRASH_POINTS=all) starting at FIRST (default 1000):
#
#   scripts/dev/upgrade-fuzz/run.sh SECONDS [FILE...]
#
# Each round runs every file named (every test/upgrade/*.test.ts when none is) with RERAIL_UPGRADE_SEEDS set to the
# round's seeds, bounded to the remaining SECONDS budget with process-group cleanup so a long round cannot outlive
# the deadline. A failing round's output is kept in OUT (default tmp/upgrade-fuzz/), named by its seeds, and the run
# goes on to the next round. Exits 1 when any round failed. A failure names its seed: rerun it alone with
# `RERAIL_UPGRADE_SEEDS=<seed>-<seed> npx vitest run <file>`. At nice 19, as every long run on a shared machine.
set -uo pipefail

seconds="${1:?usage: run.sh SECONDS [FILE...]}"
shift
cd "$(dirname "${BASH_SOURCE[0]}")/../../.."
if [ "$#" -eq 0 ]; then set -- test/upgrade/*.test.ts; fi
default_round=20
if [ "${RERAIL_UPGRADE_CRASH_POINTS:-}" = "all" ]; then
  default_round=1
  : "${RERAIL_UPGRADE_CRASH_BUDGET_MS:=300000}"
  export RERAIL_UPGRADE_CRASH_BUDGET_MS
fi
round="${ROUND:-$default_round}"
first="${FIRST:-1000}"
out="${OUT:-tmp/upgrade-fuzz}"
mkdir -p "$out"
deadline=$(( $(date +%s) + seconds ))
failed=0
rounds=0

run_with_timeout() {
  local limit="$1"
  shift
  if command -v timeout >/dev/null 2>&1; then
    # GNU coreutils timeout runs the command in its own process group by default and escalates to SIGKILL after 30s.
    timeout --signal=TERM --kill-after=30s "$limit" "$@"
    return $?
  fi
  # Portable fallback (macOS without GNU coreutils): isolate the child process group and terminate the entire tree.
  node -e '
    const { spawn } = require("node:child_process");
    const limitMs = Number(process.argv[1]) * 1000;
    const child = spawn(process.argv[2], process.argv.slice(3), { stdio: "inherit", detached: true });
    for (const sig of ["SIGTERM", "SIGINT"]) {
      process.on(sig, () => { try { process.kill(-child.pid, sig); } catch {} });
    }
    let timedOut = false;
    let killTimer;
    const termTimer = setTimeout(() => {
      timedOut = true;
      try { process.kill(-child.pid, "SIGTERM"); } catch {}
      killTimer = setTimeout(() => { try { process.kill(-child.pid, "SIGKILL"); } catch {} }, 30_000);
      killTimer.unref();
    }, limitMs);
    termTimer.unref();
    child.on("exit", (code, signal) => {
      clearTimeout(termTimer);
      if (killTimer) clearTimeout(killTimer);
      const sigNum = signal ? (require("node:os").constants.signals[signal] ?? 0) : 0;
      process.exit(timedOut ? 124 : code !== null ? code : 128 + sigNum);
    });
  ' "$limit" "$@"
}

while :; do
  now="$(date +%s)"
  remaining=$(( deadline - now ))
  if [ "$remaining" -le 0 ]; then break; fi
  last=$(( first + round - 1 ))
  log="$out/seeds-$first-$last.log"
  run_with_timeout "$remaining" env RERAIL_UPGRADE_SEEDS="$first-$last" nice -n 19 npx vitest run --reporter=dot "$@" > "$log" 2>&1
  rc=$?
  if [ "$rc" -eq 0 ]; then
    rm -f "$log"
    rounds=$(( rounds + 1 ))
    first=$(( last + 1 ))
  elif { [ "$rc" -eq 124 ] || [ "$rc" -eq 137 ]; } && [ "$(date +%s)" -ge "$deadline" ] && [ "$rounds" -gt 0 ]; then
    if grep -qE "^ FAIL |AssertionError" "$log"; then
      failed=$(( failed + 1 ))
      echo "seeds $first-$last failed before deadline: $log"
      grep -E "^ FAIL |seed [0-9]+" "$log" | head -20 || true
    else
      partial_log="$out/seeds-$first-$last-partial.log"
      mv "$log" "$partial_log"
      echo "stopped seeds $first-$last at budget deadline (${seconds}s); partial log: $partial_log"
    fi
    break
  else
    failed=$(( failed + 1 ))
    echo "seeds $first-$last failed (exit $rc): $log"
    grep -E "^ FAIL |seed [0-9]+" "$log" | head -20 || true
    rounds=$(( rounds + 1 ))
    first=$(( last + 1 ))
  fi
done
echo "ran $rounds rounds of $round seeds (through seed $(( first - 1 ))); $failed failed"
[ "$failed" -eq 0 ]
