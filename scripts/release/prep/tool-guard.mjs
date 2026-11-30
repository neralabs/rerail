#!/usr/bin/env node
// The guard every tool call of the release-prep model step passes first (docs/release.md, "Release pull request"): a
// PreToolUse hook the workflow's settings run from the job's trusted copy, before Claude Code's own permission rules.
// The rules alone are not the boundary: Claude Code runs a built-in set of read-only Bash commands (`echo`, `cat`,
// read-only `git`) without asking in every mode, so `echo $AWS_BEARER_TOKEN_BEDROCK` would pass them, and the status
// the model writes is posted publicly. The guard lets through:
//   - Bash: exactly the three scripts the skill runs, from the trusted copy, each argument a plain path or sha:
//     apply.mjs on files in the run's folder, notes-check.mjs, and core-changelog-check.mjs on the work tree;
//   - Read, Grep and Glob: the work tree, the run's folder and the stable release's tree;
//   - Write, Edit and NotebookEdit: only the model's own files in the run's folder (WRITABLE): never plan.json, the
//     context or the previous status, which the steps after the model read, and never the work tree, which changes
//     only through apply.mjs;
//   - the tools that only start or talk to subagents, find deferred tools or keep a task list (INERT);
// and refuses every other tool, WebFetch and WebSearch among them, whatever name a tool that runs commands or reaches
// the network comes under. The roots come from the step's environment: RELEASE_PREP_WORKSPACE,
// RELEASE_PREP_OUT, RELEASE_PREP_STABLE_TREE and RELEASE_PREP_TRUSTED. A refusal exits 2, which blocks the call; the
// workflow runs the guard as `node … || exit 2`, so a guard that cannot start blocks it too.
//
//   node scripts/release/prep/tool-guard.mjs < <hook input JSON>
import { existsSync, readFileSync, realpathSync } from "node:fs";
import { basename, dirname, isAbsolute, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

/** Whether `path` is `root` or under it. An empty root holds nothing. */
export const within = (path, root) => root !== "" && (path === root || path.startsWith(`${root}/`));

/** The files the model writes in the run's folder: its baseline, status and subagent files, nothing the plan step wrote. */
const WRITABLE = { files: ["baseline.md", "status.md"], folders: ["findings", "edits", "undo", "stale"] };

/** Whether `path` is one of the model's own files in the run's folder `out`; with `folders`, only under those. */
function writable(path, out, folders = WRITABLE.folders, files = WRITABLE.files) {
  if (!within(path, out) || path === out) return false;
  const rest = path.slice(out.length + 1);
  return files.includes(rest) || folders.some((folder) => rest.startsWith(`${folder}/`) && rest.length > folder.length + 1);
}

const SHA = /^[0-9a-f]{40}$/u;
/** An argument the guard lets a script take: path characters only, so nothing in it is shell syntax. */
const PLAIN = /^[A-Za-z0-9._/-]+$/u;

/** Why the Bash `command` may not run, or null: it must be one of the skill's three scripts with plain arguments. */
function bashRefusal(command, { workspace, out, trusted }, real) {
  const words = String(command ?? "").split(" ");
  if (words.some((word) => !PLAIN.test(word))) return "the command holds something other than a script and plain arguments";
  const [node, script, ...args] = words;
  // apply.mjs reads a set from edits/ (or undo/, to revert one) and writes its undo set only in undo/.
  const set = (path, folders) => path.endsWith(".json") && writable(real(path), out, folders, []);
  const forms = {
    [`${trusted}/scripts/release/prep/apply.mjs`]: () => (args.length === 1 || args.length === 2) && set(args[0], ["edits", "undo"]) && (args.length === 1 || set(args[1], ["undo"])),
    [`${trusted}/scripts/release/prep/notes-check.mjs`]: () => args.length === 1 && SHA.test(args[0]),
    [`${trusted}/scripts/release/core-changelog-check.mjs`]: () => args.length === 2 && SHA.test(args[0]) && real(args[1]) === workspace,
  };
  if (node !== "node" || !Object.hasOwn(forms, script)) return `only these run: node ${Object.keys(forms).join(", node ")}`;
  return forms[script]() ? null : `${basename(script)} takes other arguments here; see the release-prep skill`;
}

/**
 * Why a path a file tool names is refused before it is resolved, or null: the tools expand `~` to the home folder and
 * may expand a variable, where the guard would resolve the text as it is, so only a plain absolute path is checked.
 */
function unplainPath(path) {
  const text = String(path);
  if (text.startsWith("~") || text.includes("$")) return "a path may not start with `~` or hold `$`";
  return isAbsolute(text) ? null : "a path must be absolute";
}

/** Whether a Glob or Grep pattern stays under the directory it searches: not absolute, no `~`, `$` or `..`. */
const relativePattern = (pattern) => {
  if (pattern === undefined) return true;
  const text = String(pattern);
  return !isAbsolute(text) && !text.startsWith("~") && !text.includes("$") && !text.split("/").includes("..");
};

/** Why reading `path` (default: the work tree) is refused, or null. */
function readRefusal(path, { workspace, out, stable }, real) {
  const unplain = path === undefined ? null : unplainPath(path);
  if (unplain !== null) return unplain;
  const target = real(path ?? workspace);
  return [workspace, out, stable].some((root) => within(target, root)) ? null : "reads only the work tree, the run's folder and the stable release's tree";
}

/** Why a Read, Grep or Glob call with `input` is refused, or null. */
function searchRefusal(tool, input, roots, real) {
  if (!relativePattern(input.glob) || (tool === "Glob" && !relativePattern(input.pattern))) return "a search pattern may not be absolute or hold `..`";
  return readRefusal(input.file_path ?? input.path, roots, real);
}

/** Why a file-writing call with `input` is refused, or null. */
function writeRefusal(input, roots, real) {
  const path = input.file_path ?? input.notebook_path ?? "";
  const unplain = unplainPath(path);
  if (unplain !== null) return unplain;
  return writable(real(path), roots.out) ? null : "writes only the run's baseline.md, status.md, findings/, edits/, undo/ and stale/; the work tree changes only through apply.mjs";
}

/** Tools that run nothing and read nothing outside the session: left to the permission rules. */
const INERT = new Set(["Agent", "Task", "SendMessage", "ToolSearch", "TodoWrite", "Skill"]);

/** The check of each tool the guard lets through with conditions; INERT tools pass, and every other tool is refused. */
const CHECKS = {
  Bash: (_, input, roots, real) => bashRefusal(input.command, roots, real),
  Read: searchRefusal,
  Grep: searchRefusal,
  Glob: searchRefusal,
  Write: (_, input, roots, real) => writeRefusal(input, roots, real),
  Edit: (_, input, roots, real) => writeRefusal(input, roots, real),
  MultiEdit: (_, input, roots, real) => writeRefusal(input, roots, real),
  NotebookEdit: (_, input, roots, real) => writeRefusal(input, roots, real),
};

/**
 * Why the tool call `tool` with `input` may not run, or null. `roots` are the absolute, resolved work tree, run's
 * folder, stable tree and trusted copy; `real(path)` resolves a path through its symbolic links. Any empty root but the
 * stable tree refuses everything.
 */
export function toolRefusal({ tool, input, roots, real }) {
  if ([roots.workspace, roots.out, roots.trusted].includes("")) return "the guard has no roots: RELEASE_PREP_WORKSPACE, RELEASE_PREP_OUT and RELEASE_PREP_TRUSTED must be set";
  // Resolved here, whatever `real` does, so a `..` never walks out of a root.
  const place = (path) => real(resolve(path));
  if (INERT.has(tool)) return null;
  return Object.hasOwn(CHECKS, tool) ? CHECKS[tool](tool, input, roots, place) : `${tool} is not a tool the release-prep run uses`;
}

/* v8 ignore start: the hook's CLI over toolRefusal, run by Claude Code in the release-prep model step. */
/** `path` made absolute and resolved through its symbolic links, as far as it exists. */
function realPath(path) {
  const absolute = resolve(path);
  if (existsSync(absolute)) return realpathSync(absolute);
  const parent = dirname(absolute);
  return parent === absolute ? absolute : join(realPath(parent), basename(absolute));
}

const root = (name) => (process.env[name] ? realPath(process.env[name]) : "");

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  try {
    const { tool_name: tool, tool_input: input } = JSON.parse(readFileSync(0, "utf8"));
    const roots = { workspace: root("RELEASE_PREP_WORKSPACE"), out: root("RELEASE_PREP_OUT"), stable: root("RELEASE_PREP_STABLE_TREE"), trusted: root("RELEASE_PREP_TRUSTED") };
    const refusal = toolRefusal({ tool, input: input ?? {}, roots, real: realPath });
    if (refusal !== null) {
      process.stderr.write(`release-prep guard: ${tool} refused: ${refusal}\n`);
      process.exit(2);
    }
  } catch (error) {
    process.stderr.write(`release-prep guard: refused, the call could not be checked: ${error.message}\n`);
    process.exit(2);
  }
}
/* v8 ignore stop */
