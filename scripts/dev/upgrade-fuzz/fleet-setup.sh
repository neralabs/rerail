#!/usr/bin/env bash
# Prepares a fleet workspace for the upgrade path's long runs: the checkout's npm dependencies, the engine built for
# this platform, and Rerail 0.2.7 from npm in ~/r027 (the release the upgrade starts from). Safe to run again.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../../.."
export GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.hooksPath GIT_CONFIG_VALUE_0=/tmp/hooks
nice -n 19 npm ci --ignore-scripts --no-audit --no-fund
ls native/rerail_engine.*.node >/dev/null 2>&1 || nice -n 19 npx napi build --platform --release --manifest-path native/Cargo.toml --output-dir native
mkdir -p ~/r027
[ -x ~/r027/node_modules/.bin/rerail ] || nice -n 19 npm install --prefix ~/r027 --no-audit --no-fund @neralabs/rerail@0.2.7
~/r027/node_modules/.bin/rerail --version
