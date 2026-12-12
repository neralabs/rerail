# Operational commands for working on Rerail. Every recipe wraps a script under scripts/ (or conformance/), so `npm`
# users can run the same thing without `just`.

# List the recipes.
default:
    @just --list --unsorted

# Install Rerail on this machine from npm and run its set-up (`npx @neralabs/rerail setup`); arguments go to `rerail setup`; --restore [dir] then restores a nuke-rerail backup's databases.
rerail *args:
    @node scripts/dev/rerail-setup.mjs {{ args }}

# Remove Rerail (npm install and dev bridge) from this machine, backing everything up to ~/.rerail-clean-YYYYMMDD[-HHMMSS], and stop this machine's checkout dev daemons (their state is kept; just rerail-dev restarts them): --dry-run | --yes.
nuke-rerail *args:
    @node scripts/dev/rerail-nuke.mjs {{ args }}

# Build Rerail's native rules engine for this checkout (installs rustup and the pinned toolchain if needed).
rerail-native:
    @bash scripts/dev/rerail-native.sh

# Resolve this checkout's dev identity, home and port without starting the daemon.
rerail-setup:
    @node scripts/dev/rerail-dev.mjs setup

# Build and (re)start this checkout's isolated dev daemon; --install-bridge registers this checkout's build with every coding agent; --restore [dir] restores a nuke-rerail backup's database into it.
rerail-dev *args:
    @node scripts/dev/rerail-dev.mjs up {{ args }}

# Delete this repository's session history, across all its worktrees, from this checkout's dev database; rules are kept.
rerail-reset:
    @node scripts/dev/rerail-dev.mjs reset

# Stop this checkout's dev daemon while preserving its state.
rerail-down:
    @node scripts/dev/rerail-dev.mjs down

# Show this checkout's dev daemon, home and endpoint.
rerail-status:
    @node scripts/dev/rerail-dev.mjs status

# Seed a dashboard browser-test scenario (no-packs, packs-no-session, mature, multi-repo, not-set-up, stopped) into a temp folder and run its daemon in the foreground for design review; --port N picks the port.
ui-scenario scenario *args:
    @node --import tsx scripts/dev/ui-scenario.ts {{ scenario }} {{ args }}

# Run the rerail CLI against this checkout's dev home.
[private]
rerail-command *args:
    @node scripts/dev/rerail-dev.mjs command {{ args }}

# Prove the installer end to end against a throwaway local registry (no real ~/.rerail or ~/.npmrc).
rerail-smoke:
    @bash scripts/dev/rerail-smoke.sh

# Install a package on throwaway Azure VMs (Linux and Windows, x64 and arm64) and check it as a user meets it: run --tarball <file> | --npm <spec> [--env <ids>] [--keep], list --on azure|github, sweep (az login first; macOS runs only in CI, on GitHub-hosted runners; docs/environment-matrix.md).
rerail-env-matrix *args:
    @node scripts/host/azure/matrix.mjs {{ args }}

# Review every rule pack rule's steer guidance in the browser: approve it or request changes, with comments (--refresh reruns the rules on their cases; decisions are kept in .rerail/guidance-review/).
rerail-guidance-review *args:
    @node --import tsx scripts/review/guidance-review.ts {{ args }}

# Language-pack rule conformance: --pack <name> [--rule <id>] [--fixtures] [--samples] [--write] | --check.
rerail-language-conformance *args:
    @node --import tsx conformance/languages/cli.ts {{ args }}

# Compare a reference native query-engine addon with this checkout's addon (RERAIL_QUERY_PARITY_REFERENCE_ADDON=/absolute/reference.node, or pass both sides).
rerail-query-parity *args:
    @node --import tsx benchmark/query-parity.ts {{ args }}

# Dashboard history load: seed a throwaway database with N audits, then time each history read, a poll, and /healthz under polling (--audits 4000).
rerail-dashboard-history *args:
    @node --import tsx benchmark/dashboard-history.ts {{ args }}

# Status line cost: run the built Claude Code status line against a stand-in daemon and report wall, CPU, peak memory and modules per run (--runs 20 --shell). Needs a fresh dist/ (npm run build:js).
rerail-status-line *args:
    @node --import tsx benchmark/status-line.ts {{ args }}

# Steer strategies on real harnesses: run the fixture task per host × strategy and report completion, steers, cost and compaction attribution (--hosts pi --strategies message,rewind --trials 3). Needs a fresh dist/ (npm run build:ts) and provider credentials.
rerail-steer-strategy *args:
    @node --import tsx benchmark/steer-strategy.ts {{ args }}

# Run checked-in parser fuzz regression tests (pass a filter substring to run one case or dialect).
fuzz-regressions filter="":
    @RERAIL_REGRESSION_FILTER={{ filter }} nice -n 19 scripts/dev/test-remote --os linux --arch arm64 --memory 16 -- cargo test -p rerail-tests-tape --lib --features test-hooks -- --exact code_rule_dsl::tape::corpus_parity::generated::fuzz_regressions::fuzz_regressions_pass --nocapture

# Run adversarial linear-scaling and budget-cancellation parser security tests.
fuzz-scaling:
    @nice -n 19 scripts/dev/test-remote --os linux --arch arm64 --memory 16 -- cargo test -p rerail-tests-tape --lib --features test-hooks -- code_rule_dsl::tape::corpus_parity::generated::fuzz_regressions:: --nocapture

# Show continuous parser fuzzing campaign status.
fuzz-status state="$HOME/.local/state/rerail/parser-fuzzing":
    @scripts/dev/fuzz-parsers --status --out "{{ state }}"

# List deduplicated parser fuzzing findings and crash/oom/timeout artifacts ready for TDD promotion.
fuzz-triage state="$HOME/.local/state/rerail/parser-fuzzing" *args="":
    @scripts/dev/fuzz-parsers --triage --out "{{ state }}" {{ args }}

# Report lean-parser fallback rates and coverage velocity across campaign targets.
fuzz-fallbacks state="$HOME/.local/state/rerail/parser-fuzzing" *args="":
    @scripts/dev/fuzz-parsers --fallbacks --out "{{ state }}" {{ args }}

# Replay all persisted fuzzing corpora and regressions under ASan + UBSan + overflow checks (pass --farm to run on Linux farm, --dry-run to inspect counts).
fuzz-asan-replay state="$HOME/.local/state/rerail/parser-fuzzing" *args="":
    @PYTHONPATH=scripts/dev nice -n 19 python3 -m parser_fuzz.asan_replay --out "{{ state }}" {{ args }}
