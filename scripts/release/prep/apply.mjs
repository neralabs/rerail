#!/usr/bin/env node
// The applier of the release-prep skill (.claude/skills/release-prep/SKILL.md): the orchestrator writes the work tree
// only through it, one subagent's edit set at a time. It reads <edits.json>, a subagent's `{ "edits": [...] }` file,
// applies the edits to the files in the work tree, TASK_WORK (the current directory in a local run: the Release
// commit's tree with the run's edits so far), and prints `{ applied, stale, refused }` as JSON. The set applies whole
// or not at all: an edit of no known shape, a path
// the task file (.github/release-prep.md, read from this script's own checkout, the trusted copy) does not let release
// prep edit or that is not a regular file, a package.json change beyond the keys it lists (rules.mjs, as Reviewer's
// push job refuses them), or one stale edit (edits.mjs) and nothing is written. It exits 0 either way;
// the skill sends a refused set back to the subagent that made it. It stages nothing: export.mjs diffs the work tree.
// With <undo.json>, a set that applied also leaves there the edit set that turns its files back (deriveEdits), which
// this CLI applies like any other: the skill reverts a set whose text keeps failing its checks, without undoing the
// sets applied after it to other parts of the same files. Relative file arguments are read against the work tree too.
// With a run folder, TASK_OUT under Reviewer's task workflow or RELEASE_PREP_OUT in a local run, both files must be in
// it (outsideRunFolder): the undo file is written, and only the run's own files may be.
//
//   node scripts/release/prep/apply.mjs <edits.json> [<undo.json>]
import { lstatSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, posix, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { deriveEdits, knownEdit, leadOf } from "./edits.mjs";
import { editSetRefusals } from "./rules.mjs";
import { releasePrepTask } from "./task-file.mjs";

/** Whether `path` is `root` or under it. */
const within = (path, root) => path === root || path.startsWith(`${root}/`);

/** The value of JSON `text`, or undefined when it is not JSON. */
function parsed(text) {
  try {
    return JSON.parse(text);
  } catch {
    return undefined;
  }
}

const NOT_A_SET = 'the file is not a JSON object `{ "edits": [...] }`';
const SHAPELESS = "has no known shape: `{ path, old, new }`, `{ path, create }`, `{ path, delete: true }`, `{ lead }` or `{ lead, was }`";

/**
 * `edits` with each `{ lead }` given the lead of CHANGELOG.md's first section that `read` gives now as its `was`: the
 * lead agent decides on the work tree as it is, so its lead replaces that one. With no section it stays as it is,
 * stale.
 */
function withCurrentLead(edits, read) {
  const current = leadOf(read("CHANGELOG.md"));
  return edits.map((edit) => (current !== null && typeof edit.lead === "string" && !Object.hasOwn(edit, "was") ? { ...edit, was: current } : edit));
}

/** The edits of a set's `text`, or the reasons it is refused before any edit is read: not a set, or edits of no known shape. */
function readSet(text) {
  const edits = parsed(text)?.edits;
  if (!Array.isArray(edits)) return { refused: [{ reason: NOT_A_SET }] };
  const shapeless = edits.flatMap((edit, index) => (knownEdit(edit) ? [] : [{ edit: index + 1, reason: SHAPELESS }]));
  return shapeless.length === 0 ? { edits } : { refused: shapeless };
}

/**
 * What applying a subagent's edit set, the `text` of its `{ "edits": [...] }` file, does to the files `read` gives
 * (null where absent), whose types `typeAt` gives ("blob" for a regular file, "tree" for a directory, null where
 * absent, anything else refused): `files` to write (path to text, null: delete) and `applied`, the number of edits
 * applied, only when nothing is `stale` (`applyEdits`) or `refused` (`{ path, reason }`, or `{ edit, reason }` with the
 * 1-based number of an edit of no known shape); else no files and 0. A `{ lead }` with no `was` sets the lead the
 * work tree holds now (withCurrentLead). `undo` is the edit set that turns the files written back into what `read`
 * gives, empty when nothing is written.
 */
export function applySet({ text, read, typeAt, task = releasePrepTask() }) {
  const { edits, refused: unread } = readSet(text);
  if (unread !== undefined) return { files: new Map(), applied: 0, stale: [], refused: unread, undo: [] };
  const result = editSetRefusals({ edits: withCurrentLead(edits, read), read, typeAt, task });
  const refused = [...result.refused].map(([path, reason]) => ({ path, reason }));
  if (result.stale.length > 0 || refused.length > 0) return { files: new Map(), applied: 0, stale: result.stale, refused, undo: [] };
  const written = (path) => (result.files.has(path) ? result.files.get(path) : read(path));
  return { files: result.files, applied: result.applied.length, stale: [], refused, undo: deriveEdits(written, read, [...result.files.keys()]) };
}

/**
 * The first of `paths` (resolved) outside the run's folder `out`, or undefined; with no `out`, none is. Resolved as
 * POSIX paths, as Reviewer's task guard judges the same arguments: apply.mjs runs on the Linux runner.
 */
export const outsideRunFolder = (paths, out) => (out === undefined || out === "" ? undefined : paths.find((path) => !within(posix.resolve(path), posix.resolve(out))));

/* v8 ignore start: the CLI shell over applySet, run from another folder by "the model commands under the task workflow". */
/**
 * The work tree, TASK_WORK under Reviewer's task workflow, whose model commands never rely on their working directory
 * (Reviewer's docs/task.md); the current directory in a local run.
 */
const work = process.env.TASK_WORK || process.cwd();

/** `path`, relative to the work tree, as an absolute path. */
const at = (path) => resolve(work, path);

/** The type of what is at `path` in the work tree, named as git names objects: "blob", "tree", or null where there is nothing. */
function typeAt(path) {
  const stat = lstatSync(at(path), { throwIfNoEntry: false });
  if (stat === undefined) return null;
  if (stat.isFile()) return "blob";
  if (stat.isDirectory()) return "tree";
  return stat.isSymbolicLink() ? "link" : "special file";
}

const read = (path) => (typeAt(path) === "blob" ? readFileSync(at(path), "utf8") : null);

/** Writes `files` (path to text, null: deleted) to the work tree. */
function write(files) {
  for (const [path, content] of files) {
    if (content === null) rmSync(at(path));
    else {
      mkdirSync(dirname(at(path)), { recursive: true });
      writeFileSync(at(path), content);
    }
  }
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const [file, undoFile] = process.argv.slice(2).map(at);
  if (file === undefined) throw new Error("usage: node scripts/release/prep/apply.mjs <edits.json> [<undo.json>]");
  const outside = outsideRunFolder([file, undoFile].filter((path) => path !== undefined), process.env.TASK_OUT || process.env.RELEASE_PREP_OUT);
  if (outside !== undefined) throw new Error(`${outside} is not in the run's folder, TASK_OUT (RELEASE_PREP_OUT in a local run)`);
  const text = typeAt(file) === "blob" ? readFileSync(file, "utf8") : "";
  const { files, undo, ...result } = applySet({ text, read, typeAt });
  if (undoFile !== undefined && files.size > 0) writeFileSync(undoFile, `${JSON.stringify({ edits: undo }, null, 2)}\n`);
  write(files);
  console.log(JSON.stringify(result, null, 2));
}
/* v8 ignore stop */
