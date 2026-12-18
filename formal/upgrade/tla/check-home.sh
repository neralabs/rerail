#!/usr/bin/env bash
# check-home.sh [guarded|stale|stale-row]; uses the same TLC environment as check.sh.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
case "${1:-guarded}" in
  guarded) config=HomeSync.cfg ;;
  stale) config=HomeSync-stale.cfg ;;
  stale-row) config=HomeSync-stale-row.cfg ;;
  *) echo 'expected guarded, stale or stale-row' >&2; exit 2 ;;
esac
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
cp "$here/HomeSync.tla" "$here/$config" "$work/"
jar="${TLA2TOOLS:-$here/tla2tools.jar}"
cd "$work"
trace=()
[[ -n "${TLC_TRACE:-}" ]] && trace=(-dumpTrace json "$TLC_TRACE")
nice -n 19 java -XX:+UseParallelGC -Xmx"${TLC_HEAP:-2g}" -cp "$jar" tlc2.TLC \
  -workers "${TLC_WORKERS:-2}" -deadlock -cleanup "${trace[@]}" -config "$config" HomeSync
