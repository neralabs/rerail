#!/usr/bin/env bash
# The environment of a Cursor cloud agent working in the Rerail checkout itself, for .github/workflows/cursor-cloud.yml
# (docs/cursor-cloud-agents-prd.md, "Pre-merge test plan"). .cursor/environment.json runs it:
#
#   scripts/dev/cursor-cloud/ci-vm.sh install   # in the Build: Node 24 and the npm dependencies
#   scripts/dev/cursor-cloud/ci-vm.sh start     # at every boot: build this commit, set it up, start the daemon
#
# `start` builds Rerail from the checkout the agent starts on, packs it as a release would (core and this machine's
# engine package; the engine is the last release's, from `npm run engine:pull`), and sets it up through install.sh's
# local registry, so the agent runs exactly that commit. It also adds a hook that logs every payload Cursor sends
# (log-hook.sh) and a rule the test's prompt breaks on purpose. How long each step took goes to times.txt, each mode's
# whole output to <mode>.log. Cursor lets the agent run while `start` still runs, so `start` ends by writing `ready`,
# or `failed` with the step that failed, and the test's prompt waits for one of them.
set -euo pipefail

REPO="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
STATE="$HOME/rerail-cloud-ci"
TIMES="$STATE/times.txt"
mkdir -p "$STATE"
cd "$REPO"

step() { # <name> <command>...
  local name="$1" began=$SECONDS status=0 outcome=""
  shift
  echo "==> $name"
  # As a job, so `set -e` still stops the step at its first failing command; inside `||` bash would ignore it.
  "$@" &
  wait "$!" || status=$?
  [ "$status" -eq 0 ] || outcome=", failed with exit $status"
  echo "$(date -u +%H:%M:%S) ${name}: $((SECONDS - began)) s$outcome" >>"$TIMES"
  if [ "$status" -ne 0 ]; then
    echo "$name (exit $status)" >"$STATE/failed"
    exit "$status"
  fi
}

# Set-up needs Node 24, and the cloud image's is older (nvm's v22). Node 24 goes into a folder of its own, first on this
# script's PATH: unpacked over nvm's v22, its npm mixed with the old one's files and failed with no message. Rerail
# runs the Node set-up ran with by its full path, so the agent's own shell needs none of this.
NODE24="$STATE/node24"
node24() {
  node -e 'process.exit(+process.versions.node.split(".")[0] < 24 ? 1 : 0)' 2>/dev/null && return 0
  rm -rf "$NODE24" && mkdir -p "$NODE24"
  curl -fsSL "https://nodejs.org/dist/v24.22.3/node-v24.22.3-linux-$(uname -m | sed 's/x86_64/x64/;s/aarch64/arm64/').tar.xz" |
    tar -xJ -C "$NODE24" --strip-components=1
}
node24_on_path() {
  if [ -x "$NODE24/bin/node" ]; then export PATH="$NODE24/bin:$PATH"; fi
  hash -r
}

# The package ships model/model.safetensors, which Git LFS stores. Where the clone has only its pointer and LFS can't
# fetch it, the same version's release has the file.
lfs_model() {
  if ! head -c 64 model/model.safetensors | grep -q 'git-lfs'; then return 0; fi
  if { command -v git-lfs >/dev/null || sudo apt-get install -y -qq git-lfs >/dev/null 2>&1; } \
    && git lfs install --local >/dev/null && git lfs pull --include model/model.safetensors \
    && ! head -c 64 model/model.safetensors | grep -q 'git-lfs'; then
    echo "model: from Git LFS" >>"$TIMES"
    return 0
  fi
  local scratch version
  scratch="$(mktemp -d)"
  version="$(node -p 'require("./package.json").version')"
  (cd "$scratch" && npm pack "@neralabs/rerail@$version" --silent >/dev/null && tar -xzf ./*.tgz package/model/model.safetensors)
  cp "$scratch/package/model/model.safetensors" model/model.safetensors
  git update-index --assume-unchanged model/model.safetensors
  rm -rf "$scratch"
  echo "model: from the $version release (no Git LFS)" >>"$TIMES"
}

# npm ci again only where the lockfile differs from the one the Build installed.
dependencies() {
  local lock
  lock="$(sha256sum package-lock.json | cut -d' ' -f1)"
  if [ -d node_modules ] && [ "$(cat "$STATE/installed-lock" 2>/dev/null)" = "$lock" ]; then return 0; fi
  npm ci --no-audit --no-fund
  echo "$lock" >"$STATE/installed-lock"
}

pack() {
  local bundle="$STATE/bundle"
  rm -rf "$bundle"
  node scripts/release/engine/packages.mjs pack --out "$bundle"
  RERAIL_ENGINE_PACKAGES="$bundle" npm pack --pack-destination "$bundle" >/dev/null
  ls -l "$bundle" >>"$TIMES"
}

# The logger first, so Rerail's own entries join it in .cursor/hooks.json (kept out of Git by rerail start).
logger_and_rule() {
  node -e '
    const fs = require("node:fs");
    const events = ["sessionStart", "sessionEnd", "beforeSubmitPrompt", "afterAgentResponse", "afterAgentThought",
      "preToolUse", "postToolUse", "postToolUseFailure", "beforeShellExecution", "afterShellExecution",
      "beforeReadFile", "afterFileEdit", "subagentStart", "subagentStop", "preCompact", "stop"];
    const command = { command: "sh scripts/dev/cursor-cloud/log-hook.sh" };
    fs.mkdirSync(".cursor", { recursive: true });
    fs.writeFileSync(".cursor/hooks.json", JSON.stringify({ version: 1, hooks: Object.fromEntries(events.map(e => [e, [command]])) }, null, 2) + "\n");
  '
  mkdir -p .rerail/rules
  cat >.rerail/rules/cloud-ci-marker.json <<'EOF'
{"format":"rerail.policy/v1","id":"cloud-ci-marker","revision":1,"mode":"steer","description":"No CLOUD_CI_MARKER in TypeScript.","scope":{"include":["**/*.ts"],"exclude":[]},"clauses":[{"id":"match","forbid":{"regex":{"source":"file.content","pattern":"CLOUD_CI_MARKER"}},"violation":{"code":"MATCH","anchor":"witness.span","message":"No CLOUD_CI_MARKER in TypeScript."}}]}
EOF
  # log-hook.sh's fallback artifacts folder, should the VM have no /opt/cursor/artifacts: out of `git status`.
  local exclude
  exclude="$(git rev-parse --git-path info/exclude)"
  mkdir -p "$(dirname "$exclude")"
  grep -qxF 'artifacts/' "$exclude" 2>/dev/null || printf 'artifacts/\n' >>"$exclude"
}

mode="${1:-}"
case "$mode" in
  install | start) exec > >(tee -a "$STATE/$mode.log") 2>&1 ;;
  *)
    echo "usage: $0 install|start" >&2
    exit 64
    ;;
esac

if [ "$mode" = install ]; then
  : >"$TIMES"
  echo "--- install $(date -u +%FT%TZ) at $(git rev-parse HEAD)" >>"$TIMES"
  step "node 24" node24
  node24_on_path
  step "npm ci" dependencies
  exit 0
fi

rm -f "$STATE/ready" "$STATE/failed"
echo "--- boot $(date -u +%FT%TZ) at $(git rev-parse HEAD)" >>"$TIMES"
step "node 24" node24
node24_on_path
step "model" lfs_model
step "npm ci" dependencies
step "build:js" npm run build:js
step "engine:pull" npm run engine:pull
step "pack" pack
step "logger and rule" logger_and_rule
step "set-up and start" env RERAIL_PR_BUNDLE="$STATE/bundle" RERAIL_PACKS=complexity@0.1.9 scripts/dev/cursor-cloud/install.sh
date -u +%FT%TZ >"$STATE/ready"
