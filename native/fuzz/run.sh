#!/usr/bin/env bash
# Runs the lean parsers' fuzz targets (fuzz_targets/), each for SECONDS, every target when none is named:
#
#   native/fuzz/run.sh SECONDS [TARGET...]
#
# Each input gets RSS_MB of memory (2048) and INPUT_SECONDS of time (10): a parser that grows without bound or loops
# on one input fails its target, the input kept in artifacts/<target>/. A target starts from seeds/<target>/ when that
# exists, and writes what it finds to corpus/<target>/ (not tracked). Needs cargo-fuzz and the nightly toolchain
# rust-toolchain.toml here names. Runs every target, then exits 1 when any failed.
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
seconds="${1:?usage: run.sh SECONDS [TARGET...]}"
shift
rss_mb="${RSS_MB:-2048}"
input_seconds="${INPUT_SECONDS:-10}"
toolchain="$(sed -n 's/^channel *= *"\([^"]*\)".*/\1/p' "$here/rust-toolchain.toml")"

if [ "$#" -eq 0 ]; then
  for file in "$here"/fuzz_targets/*.rs; do
    target="$(basename "$file" .rs)"
    set -- "$@" "$target"
  done
fi

# cargo-fuzz finds the package it fuzzes beside its fuzz directory: native/'s.
cd "$here/.."
failed=""
for target in "$@"; do
  mkdir -p "$here/corpus/$target"
  seeds=""
  if [ -d "$here/seeds/$target" ]; then seeds="$here/seeds/$target"; fi
  echo "::group::fuzz $target (${seconds}s)"
  # Debug assertions and overflow checks (the release profile in Cargo.toml keeps them too), under AddressSanitizer. At
  # nice 19, as every build and fuzz run on a shared machine must (AGENTS.md).
  if ! nice -n 19 cargo "+$toolchain" fuzz run --fuzz-dir "$here" --debug-assertions --sanitizer address "$target" "$here/corpus/$target" ${seeds:+"$seeds"} -- \
    -max_total_time="$seconds" -rss_limit_mb="$rss_mb" -timeout="$input_seconds" -print_final_stats=1; then
    failed="$failed $target"
  fi
  echo "::endgroup::"
done

if [ -n "$failed" ]; then
  echo "fuzzing failed:$failed (inputs in $here/artifacts/)" >&2
  exit 1
fi
