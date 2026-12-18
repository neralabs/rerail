#!/usr/bin/env bash
# Runs the upgrade path's property tests (test/upgrade/) over seeds past the fast tier's, for SECONDS, in rounds of
# ROUND seeds (default 20) starting at FIRST (default 1000):
#
#   scripts/dev/upgrade-fuzz/run.sh SECONDS [FILE...]
#
# Each round runs every file named (every test/upgrade/*.test.ts when none is) with RERAIL_UPGRADE_SEEDS set to the
# round's seeds; a failing round's output is kept in OUT (default tmp/upgrade-fuzz/), named by its seeds, and the run
# goes on to the next round. Exits 1 when any round failed. A failure names its seed: rerun it alone with
# `RERAIL_UPGRADE_SEEDS=<seed>-<seed> npx vitest run <file>`. At nice 19, as every long run on a shared machine.
set -uo pipefail

seconds="${1:?usage: run.sh SECONDS [FILE...]}"
shift
cd "$(dirname "${BASH_SOURCE[0]}")/../../.."
if [ "$#" -eq 0 ]; then set -- test/upgrade/*.test.ts; fi
round="${ROUND:-20}"
first="${FIRST:-1000}"
out="${OUT:-tmp/upgrade-fuzz}"
mkdir -p "$out"
deadline=$(( $(date +%s) + seconds ))
failed=0
rounds=0
while [ "$(date +%s)" -lt "$deadline" ]; do
  last=$(( first + round - 1 ))
  log="$out/seeds-$first-$last.log"
  if RERAIL_UPGRADE_SEEDS="$first-$last" nice -n 19 npx vitest run --reporter=dot "$@" > "$log" 2>&1; then
    rm -f "$log"
  else
    failed=$(( failed + 1 ))
    echo "seeds $first-$last failed: $log"
    grep -E "^ FAIL |seed [0-9]+" "$log" | head -20 || true
  fi
  rounds=$(( rounds + 1 ))
  first=$(( last + 1 ))
done
echo "ran $rounds rounds of $round seeds (through seed $(( first - 1 ))); $failed failed"
[ "$failed" -eq 0 ]
