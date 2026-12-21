#!/usr/bin/env bash
# check-home.sh CASE; home sync and reader-capability checks share the TLC environment.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
model=HomeSync
case "${1:-guarded}" in
  guarded) config=HomeSync.cfg ;;
  stale) config=HomeSync-stale.cfg ;;
  stale-row) config=HomeSync-stale-row.cfg ;;
  reader-capability) model=ReaderCapability; config=ReaderCapability.cfg ;;
  reader-version-only) model=ReaderCapability; config=ReaderCapability-version-only.cfg ;;
  reader-deny-all) model=ReaderCapability; config=ReaderCapability-deny-all.cfg ;;
  *) echo 'unknown home check case' >&2; exit 2 ;;
esac
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
cp "$here/$model.tla" "$here/$config" "$work/"
jar="${TLA2TOOLS:-$here/tla2tools.jar}"
cd "$work"
trace=()
[[ -n "${TLC_TRACE:-}" ]] && trace=(-dumpTrace json "$TLC_TRACE")
nice -n 19 java -XX:+UseParallelGC -Xmx"${TLC_HEAP:-2g}" -cp "$jar" tlc2.TLC \
  -workers "${TLC_WORKERS:-2}" -deadlock -cleanup "${trace[@]}" -config "$config" "$model"
