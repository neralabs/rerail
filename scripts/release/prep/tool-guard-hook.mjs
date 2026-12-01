#!/usr/bin/env node
// The PreToolUse hook of the release-prep model step (tool-guard.mjs holds the rules; docs/release.md, "Release pull
// request"). It reads the hook's input on stdin and exits 2, which blocks the call, when toolRefusal refuses it or when
// the call cannot be checked. It is a file of its own that always runs the check: a CLI behind an "is this the main
// module" test would skip it, and exit 0, when the path it is started by holds a symbolic link (Node resolves the main
// module's path through them), and an exit 0 lets the call through. The roots come from the environment:
// RELEASE_PREP_WORKSPACE, RELEASE_PREP_OUT, RELEASE_PREP_STABLE_TREE and RELEASE_PREP_TRUSTED.
//
//   node scripts/release/prep/tool-guard-hook.mjs < <hook input JSON>
import { existsSync, readFileSync, realpathSync } from "node:fs";
import { posix } from "node:path";
import { toolRefusal } from "./tool-guard.mjs";

// POSIX paths, as the guard judges them: the hook runs on the Linux runner only.
const { basename, dirname, join, resolve } = posix;

/* v8 ignore start: the hook's CLI over toolRefusal, run by Claude Code and by a spawning test. */
/** `path` made absolute and resolved through its symbolic links, as far as it exists. */
function realPath(path) {
  const absolute = resolve(path);
  if (existsSync(absolute)) return realpathSync(absolute);
  const parent = dirname(absolute);
  return parent === absolute ? absolute : join(realPath(parent), basename(absolute));
}

const root = (name) => (process.env[name] ? realPath(process.env[name]) : "");

try {
  const { tool_name: tool, tool_input: input, agent_id: agent } = JSON.parse(readFileSync(0, "utf8"));
  const roots = { workspace: root("RELEASE_PREP_WORKSPACE"), out: root("RELEASE_PREP_OUT"), stable: root("RELEASE_PREP_STABLE_TREE"), trusted: root("RELEASE_PREP_TRUSTED") };
  const refusal = toolRefusal({ tool, input: input ?? {}, roots, real: realPath, subagent: agent !== undefined && agent !== null });
  if (refusal !== null) {
    process.stderr.write(`release-prep guard: ${tool} refused: ${refusal}\n`);
    process.exit(2);
  }
} catch (error) {
  process.stderr.write(`release-prep guard: refused, the call could not be checked: ${error.message}\n`);
  process.exit(2);
}
/* v8 ignore stop */
