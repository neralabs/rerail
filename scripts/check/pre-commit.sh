#!/bin/sh
# The checks of ci.yml's "Lint and type-check" job, run before each commit: the Justfile's format, the release notes
# this branch adds against the local `origin/main` (CI fetches the base first; this never touches the network), and
# `npm run check` with the UI token and DSL reference checks. They read the working tree, not only what is staged.
# CI runs them on the pull request merged into main, so a branch behind the local `origin/main` is checked as that
# merge, in a throwaway worktree (scripts/check/merged-checkout.mjs); a merge that would conflict, or that Git cannot
# make, is said, and the branch is checked alone. `scripts/dev/install-git-hooks.mjs` installs it; `git commit
# --no-verify` skips it.
set -eu
root="$(git rev-parse --show-toplevel)"
cd "$root"
# Compare the staged checkout records with their parents before switching to the merged checkout.
python3 scripts/check/check_no_new_caches.py --checkouts-only

# The throwaway worktree's folder is made here, so a Ctrl-C at any point leaves the clean-up something to remove.
scratch=""
cleanup() {
  [ -z "$scratch" ] || { cd "$root" && node scripts/check/merged-checkout.mjs remove "$scratch/checkout"; }
}
trap cleanup EXIT
trap 'exit 130' INT TERM
tmp="${TMPDIR:-/tmp}"
scratch="$(mktemp -d "${tmp%/}/rerail-pre-commit-XXXXXX")"
checkout="$(node scripts/check/merged-checkout.mjs prepare --scratch "$scratch")"
# The index and repository Git hands the hook belong to this checkout, not the throwaway one.
if [ "$checkout" != "$root" ]; then
  unset GIT_INDEX_FILE GIT_DIR GIT_WORK_TREE GIT_PREFIX
fi
cd "$checkout"

if command -v just >/dev/null 2>&1; then
  just --fmt --check --unstable
else
  echo "pre-commit: just is not installed, so the Justfile's format is not checked" >&2
fi
if git rev-parse --verify --quiet origin/main >/dev/null; then
  node scripts/release/core-changelog-check.mjs origin/main
else
  echo "pre-commit: there is no origin/main, so the release notes are not checked" >&2
fi
npm run --silent check
npm run --silent check:ui-tokens
npm run --silent check:reference
# The engine's `test-hooks` feature carries what its dev-dependencies turn on, so the CLI and the tests build
# their dependencies once (native/Cargo.toml).
python3 scripts/check/check_dev_features.py
# The crate split's graph (docs/final-shape/proposals/crate-split/incremental-plan.md, §5): no dependency up the
# order in tools/cratify/crate-order.tsv, no core crate on a provider, no new install hook outside the registry.
python3 scripts/check/check_crate_dag.py
# No process-global state (decision 0442): a commit that adds a static the list does not hold is refused.
python3 scripts/check/check_no_global_state.py
# A job pool per machine (decision 0442): parallel work outside the machine's pool reaches rayon's global one.
python3 scripts/check/check_machine_pool.py
# Nor kept beside its block in a thread's or the process's map (decision 0478, R7): a commit that adds one is refused.
python3 scripts/check/check_no_relation_maps.py
# Node ids' encodings are defined once (rerail_blocks::located, plan "Chunk node numbers"): a shift by 32 written by
# hand in a crate that handles ids is refused unless marked as bits that are no id.
python3 scripts/check/check_node_ids.py
# Cross-check changed crates containing `#[cfg(windows)]` code against `x86_64-pc-windows-msvc` locally so Windows
# compile errors never wait for a 20-minute CI runner.
node scripts/check/check-windows-rust.mjs --changed
# No address written where a device reads it (decision 0740, step 7): a rule of the engine's own, run by the engine
# built in this checkout (`$root`), on a commit that changes the engine's Rust.
python3 scripts/check/check_device_addresses.py --root "$root"
