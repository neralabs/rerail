#!/usr/bin/env bash
# The set-up of the Cursor cloud agent test, .github/workflows/cursor-cloud.yml (docs/cursor-cloud-agents-prd.md,
# "Pre-merge test plan"), on an agent's VM working in this checkout:
#
#   scripts/dev/cursor-cloud/ci-vm.sh start [--candidate <version> --packs <pack@version>]
#
# The test's agent runs it as its first command (run-agent.mjs): booted from a Build, the VM never ran the
# environment's `start` on the agent's branch (2026-11-30), so the environment has none. Without --candidate
# (build_start), it builds Rerail from the checkout, packs it as a release would (core and this machine's engine
# package; the engine is the last release's, from `npm run engine:pull`), and sets it up through install.sh's local
# registry, so the agent runs exactly that commit. With --candidate (candidate_start, the release journeys' Cursor Cloud
# journey), it sets up a published release candidate from npmjs as a user does: install.sh with no bundle installs
# `latest`, then, when that is not the candidate, `rerail update --channel next`, the path a release-candidate tester
# takes. Both go through npm's signatures (`npm audit signatures`), which a local registry would leave unchecked, since
# it publishes no keys; the version set up goes to times.txt for check-run.mjs. Either way it adds a rule the test's
# prompt breaks on purpose. The hooks come from the Build
# (ci-build.sh), since a cloud agent reads .cursor/hooks.json only as its VM boots: they run ci-hook.sh, which does
# nothing until this ends by writing `ready` (or `failed`, with the step that failed). How long each step took goes
# to times.txt, the whole output to start.log.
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

pack() {
  local bundle="$STATE/bundle"
  rm -rf "$bundle"
  node scripts/release/engine/packages.mjs pack --out "$bundle"
  RERAIL_ENGINE_PACKAGES="$bundle" npm pack --pack-destination "$bundle" >/dev/null
  ls -l "$bundle" >>"$TIMES"
}

# The rule the test's edits break, a worktree rule (.rerail/rules is out of Git).
rule() {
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

# install.sh sets up npm's `latest`, as a person does, and `candidate` then updates it to `next`: the path a
# release-candidate tester takes. Once `next` has moved past the candidate (a newer one published while this one awaits
# its approval), that path no longer reaches it, so install.sh sets up the candidate itself.
setup_candidate() {
  local next
  next="$(npm view @neralabs/rerail dist-tags.next 2>/dev/null || true)"
  if [ "$next" = "$CANDIDATE" ]; then
    env RERAIL_PACKS="$PACKS" scripts/dev/cursor-cloud/install.sh
  else
    echo "next is ${next:-unknown}, not the candidate $CANDIDATE: setting the candidate up itself" >&2
    env RERAIL_CORE="$CANDIDATE" RERAIL_PACKS="$PACKS" scripts/dev/cursor-cloud/install.sh
  fi
}

# The candidate set up from npmjs: install.sh gave `latest` or the candidate; a candidate on `next` is one update away. The version the
# VM runs goes to times.txt, where check-run.mjs compares it with the candidate.
candidate() {
  local rerail="$HOME/.rerail/bin/rerail" version
  # `rerail version` prints "rerail <version>".
  if [ "$("$rerail" version | head -n 1)" != "rerail $CANDIDATE" ]; then
    "$rerail" update --channel next
    # The environment's `start` runs `rerail start --cursor-cloud` at each boot; after an update the VM's next boot runs
    # the candidate's, which writes the checkout's files (`.cursor/commands/`) as the candidate has them, not `latest`.
    "$rerail" start --cursor-cloud --repo "$(pwd)"
  fi
  version="$("$rerail" version | head -n 1)"
  echo "version: $version" >>"$TIMES"
}

# Each mode's steps: check-run.mjs reads the `step "…"` names inside each function to know what a finished set-up ran.
build_start() {
  step "node 24" node24
  node24_on_path
  step "model" lfs_model
  step "npm ci" npm ci --no-audit --no-fund
  step "build:js" npm run build:js
  step "engine:pull" npm run engine:pull
  step "pack" pack
  step "rule" rule
  step "set-up and start" env RERAIL_PR_BUNDLE="$STATE/bundle" RERAIL_PACKS=complexity@0.1.9 scripts/dev/cursor-cloud/install.sh
}

candidate_start() {
  step "node 24" node24
  node24_on_path
  step "rule" rule
  step "set-up and start" setup_candidate
  step "candidate" candidate
}

usage() {
  echo "usage: $0 start [--candidate <version> --packs <pack@version>]" >&2
  exit 64
}

[ "${1:-}" = start ] || usage
shift
CANDIDATE=""
PACKS=""
while [ "$#" -gt 0 ]; do
  case "$1" in
    --candidate) CANDIDATE="${2:-}"; shift 2 || usage ;;
    --packs) PACKS="${2:-}"; shift 2 || usage ;;
    *) usage ;;
  esac
done
# Spliced into the agent's shell command by run-agent.mjs, which checks the same shapes.
if [ -n "$CANDIDATE$PACKS" ]; then
  [[ "$CANDIDATE" =~ ^[0-9A-Za-z.+-]+$ && "$PACKS" =~ ^[a-z0-9-]+@[0-9A-Za-z.+-]+$ ]] || usage
fi
exec > >(tee -a "$STATE/start.log") 2>&1

rm -f "$STATE/ready" "$STATE/failed"
if [ -n "$CANDIDATE" ]; then
  echo "--- boot $(date -u +%FT%TZ) at $(git rev-parse HEAD) (candidate $CANDIDATE)" >>"$TIMES"
  candidate_start
else
  echo "--- boot $(date -u +%FT%TZ) at $(git rev-parse HEAD)" >>"$TIMES"
  build_start
fi
# Remove the home-dir copies set-up wrote so turn 3's `/rerail` proves the project `.cursor/commands/` files work on their own.
rm -f "$HOME/.cursor/commands"/rerail*.md
# Record what `rerail start --cursor-cloud` wrote under .cursor/commands/ and excluded in Git, for check-run.mjs.
{
  echo "--- commands ---"
  ls -1 .cursor/commands 2>/dev/null | sort || true
  echo "--- exclude ---"
  exclude="$(git rev-parse --git-path info/exclude)"
  [ -f "$exclude" ] && grep -E '^\.cursor/(hooks\.json|commands/)' "$exclude" | sort || true
} >"$STATE/cloud-commands.txt"
# What set-up left in `git status` (nothing, check-run.mjs checks), before the agent edits.
git status --short >"$STATE/git-status.txt"
echo "$(date -u +%H:%M:%S) ready" >>"$TIMES"
date -u +%FT%TZ >"$STATE/ready"
