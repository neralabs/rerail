#!/usr/bin/env bash
#
# `just rerail-smoke`: prove the installer end to end without the real npm registry.
#
# Publishes this checkout's package, and the engine package it takes this machine's engine
# from, to a throwaway Verdaccio on localhost that, like @neralabs/rerail on npm before launch,
# serves @neralabs/* only to a logged-in user.
# Runs the real `just rerail` installer (scripts/dev/rerail-setup.mjs) against it inside a
# sandbox HOME that carries fake coding-agent directories, first logged out (it must stop
# with a request to npm login) and then logged in, exercises the installed rerail launcher
# (status, daemon stop/start, update check, update to a newer published version, a
# just nuke-rerail -> just rerail --restore round trip, install --remove deleting the
# installation and keeping the database in the Rerail home, set-up again bringing it back, and install --remove
# --delete-data leaving nothing Rerail wrote in its home), and tears everything down. The real ~/.rerail, ~/.npmrc, and coding-agent
# configs are never read or written; the package's own dependencies still come from
# npmjs. KEEP=1 leaves the sandbox for inspection.
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
MIN_NODE_MAJOR=24
PACKAGE="@neralabs/rerail"
VERDACCIO="verdaccio@6"

info() { printf '\033[34m==>\033[0m %s\n' "$*"; }
fail() { printf '\033[31m!!\033[0m %s\n' "$*" >&2; exit 1; }

# Every coding-agent plugin manifest in a tarball must carry the package version stamped at pack time.
assert_plugin_versions() {
  local tarball="$1" expected="$2" harness actual
  for harness in claude codex cursor; do
    actual="$(tar -xzOf "$tarball" "package/.$harness-plugin/plugin.json" | "$NODE" -e 'let s = ""; process.stdin.on("data", (d) => (s += d)).on("end", () => console.log(JSON.parse(s).version));')"
    [ "$actual" = "$expected" ] || fail "$tarball .$harness-plugin/plugin.json version is $actual, not $expected"
  done
}

free_port() {
  "$NODE" -e 'const s = require("node:net").createServer(); s.listen(0, "127.0.0.1", () => { process.stdout.write(String(s.address().port)); s.close(); });'
}

NODE="$(command -v node)" || fail "node not found. Install Node.js $MIN_NODE_MAJOR or newer."
NPM="$(command -v npm)" || fail "npm not found."
NPX="$(command -v npx)" || fail "npx not found."
CURL="$(command -v curl)" || fail "curl not found."
node_major="$("$NODE" -p 'process.versions.node.split(".")[0]')"
[ "$node_major" -ge "$MIN_NODE_MAJOR" ] || fail "Node $node_major is too old; Rerail needs $MIN_NODE_MAJOR+."

# 1. A publishable build: the native engine (native/, packed as its own engine package) plus dist/
#    (runtime, hook bundles, UI). An existing complete build is packed as it is; run `npm run build`
#    first to pack fresh sources.
if [ ! -f "$REPO_ROOT/dist/cli/cli.js" ] || ! ls "$REPO_ROOT"/native/*.node >/dev/null 2>&1; then
  info "No complete build in this checkout; running npm run build"
  (cd "$REPO_ROOT" && "$NPM" run build)
fi

# 2. Scratch space. Everything below lives here and dies with it.
SMOKE="$(mktemp -d "${TMPDIR:-/tmp}/rerail-smoke.XXXXXX")"
SANDBOX_HOME="$SMOKE/home"
PROJECT="$SANDBOX_HOME/proj"
RERAIL_DIR="$SANDBOX_HOME/.rerail"
LAUNCHER="$RERAIL_DIR/bin/rerail"
VERDACCIO_PID=""

# Sandbox commands see only the scratch HOME: coding-agent detection, ~/.npmrc, npm's cache, the
# checkout dev-daemon registry (XDG_STATE_HOME, read by nuke-rerail), and Rerail's home (RERAIL_HOME)
# and with it the one database, rerail.sqlite, all resolve there. Inherited Rerail and npm settings that
# could point the sandbox elsewhere are dropped; RERAIL_STORAGE_ROOT is pinned so no inherited value can
# reach a real project's session files, and the device keystore never touches the system keychain.
# BROWSER=none: set-up shows the dashboard link without opening a browser on this machine.
sandbox() {
  env -u RERAIL_CONTENT_STORE_PATH -u RERAIL_DEV -u RERAIL_MODEL_PATH -u RERAIL_ENGINE_SOCKET \
    -u RERAIL_ENGINE_PATH -u RERAIL_TAG -u RERAIL_REGISTRY -u RERAIL_AUTOSTART \
    -u NPM_CONFIG_REGISTRY -u npm_config_registry -u NPM_CONFIG_GLOBALCONFIG -u npm_config_globalconfig \
    HOME="$SANDBOX_HOME" RERAIL_HOME="$RERAIL_DIR" XDG_STATE_HOME="$SMOKE/state" BROWSER=none \
    RERAIL_STORAGE_ROOT="$PROJECT/.rerail/sessions" RERAIL_DEVICE_SECRET_STORE=file \
    NPM_CONFIG_USERCONFIG="$SANDBOX_HOME/.npmrc" NPM_CONFIG_CACHE="$SMOKE/npm-cache" "$@"
}

cleanup() {
  local rc=$?
  set +e
  [ -x "$LAUNCHER" ] && sandbox "$LAUNCHER" daemon stop >/dev/null 2>&1
  if [ -n "$VERDACCIO_PID" ]; then
    # npx wraps the server in a child; the job ran in its own process group so one signal reaches both.
    kill -- "-$VERDACCIO_PID" 2>/dev/null || kill "$VERDACCIO_PID" 2>/dev/null
    wait "$VERDACCIO_PID" 2>/dev/null
  fi
  if [ "$rc" -ne 0 ] && [ "${KEEP:-0}" != "1" ]; then
    for log in "$SMOKE/verdaccio.log" "$RERAIL_DIR/daemon.log"; do
      [ -s "$log" ] && { printf '\n--- %s (last 20 lines) ---\n' "$log" >&2; tail -n 20 "$log" >&2; }
    done
    printf '\nRe-run with KEEP=1 to keep the sandbox.\n' >&2
  fi
  if [ "${KEEP:-0}" = "1" ]; then info "KEEP=1: leaving $SMOKE in place"; else rm -rf "$SMOKE"; fi
  exit "$rc"
}
trap cleanup EXIT

# 3. A local registry. The port is whatever the kernel hands out for 127.0.0.1:0. One user exists,
#    registration is closed, and @neralabs/* is readable only when logged in, as on npm before launch.
PORT="$(free_port)"
REGISTRY="http://127.0.0.1:$PORT"
REGISTRY_USER="rerail-smoke"
REGISTRY_PASSWORD="$("$NODE" -e 'process.stdout.write(require("node:crypto").randomBytes(18).toString("hex"))')"
REGISTRY_PASSWORD="$REGISTRY_PASSWORD" REGISTRY_USER="$REGISTRY_USER" "$NODE" -e '
  const sha = require("node:crypto").createHash("sha1").update(process.env.REGISTRY_PASSWORD).digest("base64");
  require("node:fs").writeFileSync(process.argv[1], `${process.env.REGISTRY_USER}:{SHA}${sha}\n`);
' "$SMOKE/htpasswd"
cat > "$SMOKE/verdaccio.yaml" <<EOF
storage: $SMOKE/storage
auth:
  htpasswd:
    file: $SMOKE/htpasswd
    max_users: -1
uplinks: {}
packages:
  "@neralabs/*":
    access: \$authenticated
    publish: \$authenticated
  "**":
    access: \$all
    publish: \$all
max_body_size: 1gb
log: { type: stdout, level: warn }
EOF

info "Starting Verdaccio on $REGISTRY"
set -m
"$NPX" --yes "$VERDACCIO" --config "$SMOKE/verdaccio.yaml" --listen "127.0.0.1:$PORT" > "$SMOKE/verdaccio.log" 2>&1 &
VERDACCIO_PID=$!
set +m
for ((attempt = 0; attempt < 120; attempt++)); do
  "$CURL" -sf "$REGISTRY/-/ping" >/dev/null 2>&1 && break
  kill -0 "$VERDACCIO_PID" 2>/dev/null || fail "Verdaccio exited before answering; see $SMOKE/verdaccio.log"
  sleep 1
done
"$CURL" -sf "$REGISTRY/-/ping" >/dev/null 2>&1 || fail "Verdaccio did not answer $REGISTRY/-/ping within 120s"

# An auth token for the user, exactly what `npm login` obtains and stores (an existing user logs in with Basic auth).
REGISTRY_TOKEN="$(REGISTRY_USER="$REGISTRY_USER" REGISTRY_PASSWORD="$REGISTRY_PASSWORD" "$NODE" --input-type=module -e '
  const { REGISTRY_USER: name, REGISTRY_PASSWORD: password } = process.env;
  const response = await fetch(`${process.argv[1]}/-/user/org.couchdb.user:${name}`, {
    method: "PUT",
    headers: { "content-type": "application/json", authorization: `Basic ${Buffer.from(`${name}:${password}`).toString("base64")}` },
    body: JSON.stringify({ name: process.env.REGISTRY_USER, password: process.env.REGISTRY_PASSWORD }),
  });
  const body = await response.json();
  if (!response.ok || typeof body.token !== "string") throw new Error(`login failed: ${response.status} ${JSON.stringify(body)}`);
  process.stdout.write(body.token);
' "$REGISTRY")"
# The publisher's own throwaway userconfig; the sandbox .npmrc is the installing user's.
printf '//127.0.0.1:%s/:_authToken=%s\n' "$PORT" "$REGISTRY_TOKEN" > "$SMOKE/npmrc"

# 4. Publish this checkout's packages there: an engine package for each engine in native/ (this
#    machine's, in a checkout that built its own), then core packed against them, so it pins each
#    one's version and integrity as a release pins all six. Core's tarball is otherwise what the
#    release workflow would ship: package.json "files" decides what goes in.
publish() { # <tarball> [npm publish option]...
  "$NPM" publish "$@" --registry "$REGISTRY" --userconfig "$SMOKE/npmrc" --loglevel=warn >/dev/null
}
# Every engine package in a folder scripts/release/engine/packages.mjs packed. A release publishes them
# before core too: a core whose engine package the registry lacks installs with exit code 0 and no engine.
publish_engines() { # <folder>
  local tarball
  for tarball in "$1"/*.tgz; do publish "$tarball" --tag latest; done
}
info "Packing and publishing $PACKAGE and its engine package to $REGISTRY"
"$NODE" "$REPO_ROOT/scripts/release/engine/packages.mjs" pack --out "$SMOKE/engines" >"$SMOKE/engines.log" 2>&1 \
  || { cat "$SMOKE/engines.log" >&2; fail "could not pack the engine package"; }
publish_engines "$SMOKE/engines"
stamped_before="$(cd "$REPO_ROOT" && cat package.json .claude-plugin/plugin.json .codex-plugin/plugin.json .cursor-plugin/plugin.json)"
# --json keeps the prepack/postpack banners out of the filename npm reports on stdout.
TARBALL="$(cd "$REPO_ROOT" && RERAIL_ENGINE_PACKAGES="$SMOKE/engines" "$NPM" pack --json --pack-destination "$SMOKE" 2>/dev/null \
  | "$NODE" -e 'let s = ""; process.stdin.on("data", (d) => (s += d)).on("end", () => console.log(JSON.parse(s)[0].filename));')"
[ -f "$SMOKE/$TARBALL" ] || fail "npm pack produced no tarball"
[ "$(cd "$REPO_ROOT" && cat package.json .claude-plugin/plugin.json .codex-plugin/plugin.json .cursor-plugin/plugin.json)" = "$stamped_before" ] \
  || fail "npm pack left package.json or the plugin manifests stamped"
FIRST_VERSION="$("$NODE" -p 'require(process.argv[1]).version' "$REPO_ROOT/package.json")"
assert_plugin_versions "$SMOKE/$TARBALL" "$FIRST_VERSION"
# A prerelease package.json version needs an explicit dist-tag. The first release is on latest (the
# updater's channel) and next (which the installer is asked for, to exercise --tag).
publish "$SMOKE/$TARBALL" --tag latest
"$NPM" dist-tag add "$PACKAGE@$FIRST_VERSION" next --registry "$REGISTRY" --userconfig "$SMOKE/npmrc" --loglevel=warn >/dev/null

# 5. A sandbox HOME: every coding agent Rerail registers with looks present. Its .npmrc starts empty,
#    a machine whose npm is not logged in.
mkdir -p "$SANDBOX_HOME/.omp/agent" "$SANDBOX_HOME/.pi/agent" "$SANDBOX_HOME/.claude" "$SANDBOX_HOME/.codex" "$SANDBOX_HOME/.cursor" \
  "$PROJECT" "$SMOKE/npm-cache" "$SMOKE/state"
# A real pre-existing user status must survive registration and removal.
printf '%s\n' '{"statusLine":{"type":"command","command":"printf user-status","padding":3}}' > "$SANDBOX_HOME/.claude/settings.json"
: > "$SANDBOX_HOME/.npmrc"
cd "$PROJECT"

info "just rerail while npm is not logged in stops with a request to npm login"
if sandbox env RERAIL_REGISTRY="$REGISTRY/" "$NODE" "$REPO_ROOT/scripts/dev/rerail-setup.mjs" --tag next </dev/null >"$SMOKE/logged-out.log" 2>&1; then
  fail "just rerail installed $PACKAGE without an npm login"
fi
cat "$SMOKE/logged-out.log"
grep -qF 'Run `npm login`' "$SMOKE/logged-out.log" || fail "the logged-out installer did not ask for npm login"
[ ! -e "$RERAIL_DIR" ] || fail "the logged-out installer created $RERAIL_DIR"

# `npm login --scope=@neralabs --registry=$REGISTRY` writes exactly these two lines. A global registry
# would send the package's own dependencies to the throwaway registry, which has no uplink.
printf '@neralabs:registry=%s/\n//127.0.0.1:%s/:_authToken=%s\n' "$REGISTRY" "$PORT" "$REGISTRY_TOKEN" > "$SANDBOX_HOME/.npmrc"

# Set-up without a TTY is the coding agent's lane; "skip" installs and connects the coding agents and
# turns Rerail on nowhere, so no daemon starts. The smoke then starts one on a sandbox-only port: the
# default port belongs to whatever real Rerail is running here. cwd is $PROJECT, inside the sandbox
# HOME, so its repository identity and session files stay in the sandbox.
DAEMON_PORT="$(free_port)"
# Set-up asks once per computer whether Rerail may read coding agent sessions, and stops there until it is
# answered. The sandbox says yes beforehand (what set-up writes on an `allow` answer), so `--answer skip` reaches
# its summary and `--answer start` starts the daemon on the sandbox port; a set-up stopped at the question would
# leave --restore to start one on the default port. The question itself is covered by test/cli/setup-json.test.ts.
approve_sessions() {
  mkdir -p "$RERAIL_DIR"
  printf '%s\n' '{"sessions":{"approvedAt":"2026-10-20T00:00:00.000Z"}}' > "$RERAIL_DIR/consent.json"
}
approve_sessions
info "Running the just rerail installer (--tag next) against the local registry"
sandbox env RERAIL_REGISTRY="$REGISTRY/" \
  "$NODE" "$REPO_ROOT/scripts/dev/rerail-setup.mjs" --tag next --answer skip </dev/null \
  | tee "$SMOKE/setup.log"
grep -qF "$PACKAGE@next is $FIRST_VERSION" "$SMOKE/setup.log" || fail "the installer did not resolve $PACKAGE@next to $FIRST_VERSION"

[ -L "$RERAIL_DIR/current" ] || fail "setup did not create $RERAIL_DIR/current"
[ -x "$LAUNCHER" ] || fail "setup did not write the launcher $LAUNCHER"
CLAUDE_COMMAND="$SANDBOX_HOME/.claude/commands/rerail.md"
[ -f "$CLAUDE_COMMAND" ] || fail "setup did not create $CLAUDE_COMMAND"
grep -qF "Rerail is installed · not on in any repo yet" "$SMOKE/setup.log" || fail "setup did not end on the skip summary"
if [ -e "$RERAIL_DIR/daemon.json" ]; then fail "setup started a daemon although Rerail is on nowhere"; fi

info "rerail daemon start --port $DAEMON_PORT"
sandbox "$LAUNCHER" daemon start --port "$DAEMON_PORT"

info "rerail status"
status_output="$(sandbox "$LAUNCHER" status)"
printf '%s\n' "$status_output"
case "$status_output" in *"running at http://127.0.0.1:$DAEMON_PORT"*) ;; *) fail "rerail status does not show the daemon running" ;; esac
case "$status_output" in *"Engine: ok"*) ;; *) fail "the daemon has no working native kernel" ;; esac
case "$status_output" in *"Database: "*"${SMOKE##*/}/home/.rerail/rerail.sqlite"*) ;; *) fail "the daemon reads a database outside the sandbox Rerail home" ;; esac

info "Rerail is off until started: the hook does nothing and the HUD draws no Rerail line"
sandbox "$NODE" -e 'process.stdout.write(JSON.stringify({hook_event_name:"SessionStart",session_id:"installer-smoke-off",cwd:process.cwd(),source:"startup"}))' \
  | sandbox "$NODE" "$RERAIL_DIR/current/dist/hosts/claude/claude-hook.js" >/dev/null
status_output="$(sandbox "$NODE" -e 'process.stdout.write(JSON.stringify({session_id:"installer-smoke-off",cwd:process.cwd()}))' \
  | sandbox "$NODE" "$RERAIL_DIR/current/dist/hosts/claude/claude-status.js")"
[ -z "$status_output" ] || fail "the HUD in a repository that was never started draws a Rerail line: $status_output"

info "rerail start (the set-up's start answer, as a coding agent relays it)"
start_output="$(sandbox "$LAUNCHER" start --answer start)"
printf '%s\n' "$start_output"
# The project is an empty folder: no rule pack fits it, so set-up starts Rerail with none.
case "$start_output" in *"Rerail is on in proj · no rule packs on yet"*"#rules"*) ;; *) fail "rerail start did not set up and start the project" ;; esac

info "Exercising the installed Claude hook, composed HUD, and exact-session command"
sandbox "$NODE" -e 'process.stdout.write(JSON.stringify({hook_event_name:"SessionStart",session_id:"installer-smoke",cwd:process.cwd(),source:"startup"}))' \
  | sandbox "$NODE" "$RERAIL_DIR/current/dist/hosts/claude/claude-hook.js" >/dev/null
# NO_COLOR keeps the `R E R A I L` mark plain: in colour, each letter carries its own escape codes.
status_output="$(sandbox "$NODE" -e 'process.stdout.write(JSON.stringify({session_id:"installer-smoke",cwd:process.cwd()}))' \
  | sandbox env NO_COLOR=1 "$NODE" "$RERAIL_DIR/current/dist/hosts/claude/claude-status.js")"
# A fresh session shows the rule count only: `steered N×` appears once Rerail has steered in it.
case "$status_output" in
  *steered*) fail "installed HUD shows a steer count for a session Rerail has not steered" ;;
  *user-status*"R E R A I L"*" rules"*) ;;
  *) fail "installed HUD did not preserve the user status and render the session's rule count" ;;
esac
session_output="$(sandbox "$LAUNCHER" session claude-code installer-smoke)"
case "$session_output" in
  *"sessionId=installer-smoke&host=claude-code#sessions"*) ;;
  *) fail "installed session command did not navigate to the originating session" ;;
esac

info "rerail update check"
update_output="$(sandbox "$LAUNCHER" update check)"
printf '%s\n' "$update_output"
case "$update_output" in *"Update available: no"*) ;; *) fail "update check did not report 'Update available: no'" ;; esac

# A newer release on latest: the same tarball and engine packages with the patch version bumped. An engine
# package packed at the new version has a new integrity, so core's pins move with it, in package.json and
# in the shrinkwrap: a pin on another version or integrity installs with exit code 0 and no engine.
NEXT_VERSION="$("$NODE" -p 'const [a, b, c] = process.argv[1].split("-")[0].split(".").map(Number); `${a}.${b}.${c + 1}`' "$FIRST_VERSION")"
info "Publishing $PACKAGE@$NEXT_VERSION and its engine package to $REGISTRY"
mkdir -p "$SMOKE/next"
tar -xzf "$SMOKE/$TARBALL" -C "$SMOKE/next"
"$NODE" --input-type=module -e '
  import { readFileSync, writeFileSync } from "node:fs";
  import { join } from "node:path";
  import { pathToFileURL } from "node:url";
  const [repo, root, out, version] = process.argv.slice(1);
  const release = (script) => import(pathToFileURL(join(repo, "scripts", "release", script)).href);
  const { packEnginePackages, withEnginePins, withoutEnginePins } = await release("engine/packages.mjs");
  const { SHRINKWRAP_FILE, shrinkwrapFrom } = await release("shrinkwrap.mjs");
  const read = (file) => JSON.parse(readFileSync(join(root, file), "utf8"));
  const write = (file, value) => writeFileSync(join(root, file), `${JSON.stringify(value, null, 2)}\n`);
  const core = { ...withoutEnginePins(read("package.json")), version };
  write("package.json", core);
  const { manifest } = packEnginePackages({ root, native: join(repo, "native"), out });
  // The shipped shrinkwrap without the engine packages of the first version: the lockfile the next is written from.
  const shipped = read(SHRINKWRAP_FILE);
  const lock = { ...shipped, packages: { ...shipped.packages, "": withoutEnginePins(shipped.packages[""]) } };
  write(SHRINKWRAP_FILE, shrinkwrapFrom(core, lock, manifest));
  write("package.json", withEnginePins(core, manifest));
' "$REPO_ROOT" "$SMOKE/next/package" "$SMOKE/next-engines" "$NEXT_VERSION" >"$SMOKE/next-engines.log" 2>&1 \
  || { cat "$SMOKE/next-engines.log" >&2; fail "could not pack $PACKAGE@$NEXT_VERSION and its engine package"; }
"$NODE" "$REPO_ROOT/scripts/build/stamp-plugin-versions.mjs" stamp "$SMOKE/next/package"
COPYFILE_DISABLE=1 tar -czf "$SMOKE/next.tgz" -C "$SMOKE/next" package
assert_plugin_versions "$SMOKE/next.tgz" "$NEXT_VERSION"
publish_engines "$SMOKE/next-engines"
publish "$SMOKE/next.tgz"

info "rerail update check (expects $NEXT_VERSION)"
update_output="$(sandbox "$LAUNCHER" update check)"
printf '%s\n' "$update_output"
case "$update_output" in *"Available on latest: $NEXT_VERSION"*"Update available: yes"*) ;; *) fail "update check did not offer $NEXT_VERSION" ;; esac

# A command the connected coding agents lack, as after updating from a version without it: the update brings it back.
SHOW_ME_COMMAND="$SANDBOX_HOME/.claude/commands/rerail-show-me.md"
SHOW_ME_SKILL="$SANDBOX_HOME/.codex/skills/rerail-show-me/SKILL.md"
rm "$SHOW_ME_COMMAND" "$SHOW_ME_SKILL"
info "rerail update"
update_output="$(sandbox "$LAUNCHER" update)"
printf '%s\n' "$update_output"
case "$update_output" in *"Activated Rerail $NEXT_VERSION"*) ;; *) fail "rerail update did not activate $NEXT_VERSION" ;; esac
case "$update_output" in *"Refreshed Rerail in "*) ;; *) fail "rerail update did not refresh the connected coding agents" ;; esac
[ -f "$SHOW_ME_COMMAND" ] || fail "rerail update did not reinstall $SHOW_ME_COMMAND"
[ -f "$SHOW_ME_SKILL" ] || fail "rerail update did not reinstall $SHOW_ME_SKILL"
if compgen -G "$SANDBOX_HOME/.claude/commands/*.bak" >/dev/null; then fail "rerail update backed up command files Rerail generated"; fi
status_output="$(sandbox "$LAUNCHER" update status)"
printf '%s\n' "$status_output"
case "$status_output" in *"Current: $NEXT_VERSION"*"Previous: $FIRST_VERSION"*) ;; *) fail "update status does not show $NEXT_VERSION current over $FIRST_VERSION" ;; esac
active_version="$(sandbox "$NODE" -p 'require(process.argv[1]).version' "$RERAIL_DIR/current/package.json")"
[ "$active_version" = "$NEXT_VERSION" ] || fail "$RERAIL_DIR/current is $active_version, not $NEXT_VERSION"

# A just nuke-rerail -> just rerail --restore round trip: the sandbox machine loses every Rerail trace into a
# dated backup, reinstalls from the registry, and gets its database back.
MOCK_RULE="mock-cosine-prefer-generated-client"
DATABASE="$RERAIL_DIR/rerail.sqlite"
rule_count() {
  sandbox "$NODE" --no-warnings -e '
    const { DatabaseSync } = require("node:sqlite");
    const database = new DatabaseSync(process.argv[1], { readOnly: true });
    const all = database.prepare("SELECT count(*) AS n FROM library_rules").get().n;
    const mock = database.prepare("SELECT count(*) AS n FROM library_rules WHERE rule_id = ?").get(process.argv[2]).n;
    console.log(`${all} ${mock}`);
  ' "$DATABASE" "$MOCK_RULE"
}
info "rerail seed (a rule the round trip must keep)"
sandbox "$LAUNCHER" seed >/dev/null
read -r RULES_BEFORE MOCK_BEFORE <<<"$(rule_count)"
[ "$MOCK_BEFORE" -gt 0 ] || fail "rerail seed did not write $MOCK_RULE to $DATABASE"

info "just nuke-rerail --dry-run changes nothing"
sandbox "$NODE" "$REPO_ROOT/scripts/dev/rerail-nuke.mjs" --dry-run </dev/null | tee "$SMOKE/nuke-dry-run.log"
[ -x "$LAUNCHER" ] || fail "nuke-rerail --dry-run removed $LAUNCHER"
if compgen -G "$SANDBOX_HOME/.rerail-clean-*" >/dev/null; then fail "nuke-rerail --dry-run created a backup"; fi
if grep -qF "Stop the dev daemon of" "$SMOKE/nuke-dry-run.log"; then fail "the sandboxed nuke-rerail planned to stop a real checkout's dev daemon"; fi

info "just nuke-rerail --yes"
sandbox "$NODE" "$REPO_ROOT/scripts/dev/rerail-nuke.mjs" --yes </dev/null | tee "$SMOKE/nuke.log"
[ ! -e "$RERAIL_DIR" ] || fail "nuke-rerail left $RERAIL_DIR behind"
[ ! -e "$CLAUDE_COMMAND" ] || fail "nuke-rerail left $CLAUDE_COMMAND behind"
[ ! -e "$SANDBOX_HOME/.omp/agent/extensions/rerail" ] || fail "nuke-rerail left the OMP extension link behind"
backups=("$SANDBOX_HOME"/.rerail-clean-*)
BACKUP="${backups[${#backups[@]}-1]}"
for backed_up in rerail-home/rerail.sqlite rerail-home/harness.sqlite configs/.claude_settings.json claude-commands/rerail.md; do
  [ -e "$BACKUP/$backed_up" ] || fail "nuke-rerail did not back up $backed_up in $BACKUP"
done
sandbox "$NODE" -e '
  const fs = require("node:fs"), assert = require("node:assert/strict"), home = process.env.HOME;
  const settings = JSON.parse(fs.readFileSync(`${home}/.claude/settings.json`, "utf8"));
  assert.deepEqual(settings.statusLine, { type: "command", command: "printf user-status", padding: 3 });
  for (const file of [".claude/settings.json", ".codex/hooks.json", ".cursor/hooks.json", ".omp/agent/mcp.json", ".pi/agent/settings.json"]) {
    const path = `${home}/${file}`;
    if (fs.existsSync(path)) assert.ok(!fs.readFileSync(path, "utf8").includes("/.rerail/"), `${file} still names the Rerail home`);
  }'

# nuke-rerail moved the whole Rerail home, the sessions approval with it.
approve_sessions
info "just rerail --restore (set-up starts Rerail in the project, which brings its daemon up on the sandbox port)"
sandbox env RERAIL_REGISTRY="$REGISTRY/" \
  "$NODE" "$REPO_ROOT/scripts/dev/rerail-setup.mjs" --restore --repo "$PROJECT" --answer start --port "$DAEMON_PORT" </dev/null \
  | tee "$SMOKE/restore.log"
grep -qF "Daemon healthy at http://127.0.0.1:$DAEMON_PORT" "$SMOKE/restore.log" || fail "the restored daemon is not healthy on port $DAEMON_PORT"
[ -f "$CLAUDE_COMMAND" ] || fail "just rerail --restore did not reinstall $CLAUDE_COMMAND"
read -r RULES_AFTER MOCK_AFTER <<<"$(rule_count)"
[ "$MOCK_AFTER" -gt 0 ] || fail "$MOCK_RULE did not survive nuke-rerail -> rerail --restore"
[ "$RULES_AFTER" -ge "$RULES_BEFORE" ] || fail "rerail --restore brought back $RULES_AFTER catalog rules, not $RULES_BEFORE"
status_output="$(sandbox "$LAUNCHER" status)"
case "$status_output" in *"running at http://127.0.0.1:$DAEMON_PORT"*) ;; *) fail "rerail status does not show the restored daemon running" ;; esac

# No terminal to ask at and no flag: the uninstall keeps the data where it is, and says so first.
info "rerail install --remove"
backups_before=$(compgen -G "$SANDBOX_HOME/.rerail-clean-*" | wc -l)
sandbox "$LAUNCHER" install --remove </dev/null | tee "$SMOKE/remove.log"
if [ -f "$CLAUDE_COMMAND" ]; then fail "install --remove left $CLAUDE_COMMAND behind"; fi
sandbox "$NODE" -e 'const fs=require("node:fs"), assert=require("node:assert/strict"); assert.deepEqual(JSON.parse(fs.readFileSync(process.env.HOME+"/.claude/settings.json","utf8")).statusLine,{type:"command",command:"printf user-status",padding:3});'
[ -e "$DATABASE" ] || fail "install --remove did not keep $DATABASE in place"
backups_after=$(compgen -G "$SANDBOX_HOME/.rerail-clean-*" | wc -l)
[ "$backups_after" -eq "$backups_before" ] || fail "install --remove moved the database into a .rerail-clean-* directory"
head -n 1 "$SMOKE/remove.log" | grep -qF "the uninstall keeps your data" || fail "install --remove did not say first that it keeps the data"
# The uninstall deletes the installation itself and says so; the Rerail home keeps rules and history.
for removed in .rerail/current .rerail/bin .rerail/versions .rerail/update-state.json .cache/rerail; do
  [ ! -e "$SANDBOX_HOME/$removed" ] && [ ! -L "$SANDBOX_HOME/$removed" ] || fail "install --remove left ~/$removed behind"
  # By the path below HOME: the CLI prints the resolved path, without the `//` a TMPDIR ending in `/` puts in $SMOKE.
  grep -q "^Removed .*/home/$removed (" "$SMOKE/remove.log" || fail "install --remove did not say it removed ~/$removed"
done
grep -q "^Kept your data in .*/home/\.rerail:$" "$SMOKE/remove.log" || fail "install --remove did not name where it kept the data"
grep -qF "To get your data back, set Rerail up again: npx @neralabs/rerail setup" "$SMOKE/remove.log" || fail "install --remove did not say what brings the data back"

# install --remove keeps the approval in the Rerail home; written again all the same, so set-up never stops at the
# question and starts a daemon on the default port.
approve_sessions
info "just rerail after install --remove (reinstalls, and opens the data the uninstall kept)"
sandbox env RERAIL_REGISTRY="$REGISTRY/" \
  "$NODE" "$REPO_ROOT/scripts/dev/rerail-setup.mjs" --repo "$PROJECT" --answer start --port "$DAEMON_PORT" </dev/null \
  | tee "$SMOKE/setup-after-remove.log"
grep -qF "Daemon healthy at http://127.0.0.1:$DAEMON_PORT" "$SMOKE/setup-after-remove.log" || fail "the daemon set up again after install --remove is not healthy"
read -r _ MOCK_KEPT <<<"$(rule_count)"
[ "$MOCK_KEPT" -gt 0 ] || fail "$MOCK_RULE did not survive install --remove -> just rerail"

# The full deletion: rules and history, every backup, the project's session ledgers, the cache and the Rerail home go.
info "rerail install --remove --delete-data --dry-run changes nothing"
sandbox "$LAUNCHER" install --remove --delete-data --dry-run | tee "$SMOKE/delete-dry-run.log"
[ -e "$DATABASE" ] || fail "install --remove --delete-data --dry-run deleted $DATABASE"
compgen -G "$SANDBOX_HOME/.rerail-clean-*" >/dev/null || fail "install --remove --delete-data --dry-run deleted the backups"
# By the path below HOME, as above.
grep -q "^Would delete .*/home/\.rerail (the Rerail home)\.$" "$SMOKE/delete-dry-run.log" || fail "install --remove --delete-data --dry-run did not plan to delete the Rerail home"

info "rerail install --remove --delete-data"
sandbox "$LAUNCHER" install --remove --delete-data | tee "$SMOKE/delete.log"
[ ! -e "$RERAIL_DIR" ] || fail "install --remove --delete-data left $RERAIL_DIR behind: $(ls -A "$RERAIL_DIR")"
if compgen -G "$SANDBOX_HOME/.rerail-clean-*" >/dev/null; then fail "install --remove --delete-data left a .rerail-clean-* backup"; fi
for deleted in .cache/rerail proj/.rerail/sessions .claude/commands/rerail.md; do
  [ ! -e "$SANDBOX_HOME/$deleted" ] || fail "install --remove --delete-data left ~/$deleted behind"
done
grep -q "^Deleted .*/home/\.rerail (the Rerail home)\.$" "$SMOKE/delete.log" || fail "install --remove --delete-data did not say it deleted the Rerail home"
# What it cannot reach is named with the command that deletes it: here, the copies of the person's Claude Code settings.
grep -q "^Kept .*/home/\.claude/settings\.json\..*\.bak (a copy of .*/home/\.claude/settings\.json from before Rerail changed it)\. Delete it with: rm -rf " "$SMOKE/delete.log" \
  || fail "install --remove --delete-data did not name the settings.json copies it kept"
grep -qF "Session ledgers in a checkout Rerail never recorded are not found." "$SMOKE/delete.log" || fail "install --remove --delete-data did not name the ledgers it cannot find"

info "rerail-smoke: PASS"
