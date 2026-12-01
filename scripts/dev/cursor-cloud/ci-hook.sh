#!/bin/sh
# A Cursor hook of the Cursor cloud CI test (docs/cursor-cloud-agents-prd.md, "Pre-merge test plan"), which
# ci-build.sh writes into the Build's .cursor/hooks.json: a cloud agent reads its hooks once, as its VM boots, so they
# must be in the Build, before the test's agent sets up the Rerail under test (ci-vm.sh).
#
#   ci-hook.sh rerail   Rerail's Cursor hook, as that set-up installed it
#   ci-hook.sh log      the CI's payload logger (scripts/dev/cursor-cloud/log-hook.sh)
#
# On any VM whose CI set-up has not finished (~/rerail-cloud-ci/ready), which is every cloud agent but the CI's, it
# reads the payload and allows everything.
ready="$HOME/rerail-cloud-ci/ready"
case "$1" in
  rerail)
    hook="$HOME/.rerail/current/dist/hosts/cursor/cursor-hook.js"
    node="$(sed -n "s/^NODE='\(.*\)'$/\1/p" "$HOME/.rerail/bin/rerail" 2>/dev/null)"
    if [ -f "$ready" ] && [ -f "$hook" ] && [ -x "$node" ]; then exec "$node" "$hook"; fi
    ;;
  log)
    if [ -f "$ready" ] && [ -f scripts/dev/cursor-cloud/log-hook.sh ]; then exec sh scripts/dev/cursor-cloud/log-hook.sh; fi
    ;;
esac
cat >/dev/null
echo '{}'
