#!/bin/sh
# The `install` step of .cursor/environment.json, run in every Cursor Build of this repository (Builds come from the
# default branch only). It writes the checkout's .cursor/hooks.json for the Cursor cloud CI test: a cloud agent reads its
# hooks once, as its VM boots, so a hooks file the environment's `start` wrote would never be read. Each entry runs
# ci-hook.sh, which does nothing until that `start` has set up the Rerail under test, so other cloud agents on this
# repository run Cursor as before. The file stays out of Git (.git/info/exclude).
set -eu

node -e '
  const fs = require("node:fs");
  // The events Rerail registers (hooks/cursor.json) run its hook; every event Cursor runs in the cloud is logged.
  const rerail = ["sessionStart", "sessionEnd", "beforeSubmitPrompt", "afterAgentResponse", "preToolUse", "postToolUse",
    "postToolUseFailure", "stop"];
  const logged = [...rerail, "afterAgentThought", "beforeShellExecution", "afterShellExecution", "beforeReadFile",
    "afterFileEdit", "subagentStart", "subagentStop", "preCompact"];
  const hooks = Object.fromEntries(logged.map(event => [event, [
    { command: "sh scripts/dev/cursor-cloud/ci-hook.sh log" },
    ...(rerail.includes(event) ? [{ command: "sh scripts/dev/cursor-cloud/ci-hook.sh rerail" }] : []),
  ]]));
  fs.mkdirSync(".cursor", { recursive: true });
  fs.writeFileSync(".cursor/hooks.json", JSON.stringify({ version: 1, hooks }, null, 2) + "\n");
'

exclude="$(git rev-parse --git-path info/exclude)"
mkdir -p "$(dirname "$exclude")"
grep -qxF '.cursor/hooks.json' "$exclude" 2>/dev/null || printf '.cursor/hooks.json\n' >>"$exclude"
echo "wrote .cursor/hooks.json for the Cursor cloud CI test"
