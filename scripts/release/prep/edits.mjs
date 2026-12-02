// The edit set of a release-prep run (docs/release.md, "Release pull request"): the agent's commit on the Release
// pull request kept as exact text edits against the Release commit's tree, so it is made again after release-pr.yml
// rebuilds the branch from main, without a model call when nothing relevant merged. An edit is `{ path, old, new }`
// (`old` occurs exactly once), `{ path, create }`, `{ path, delete: true }`, or `{ lead, was }`, which sets the lead of
// CHANGELOG.md's first section whatever its dated heading says, while that lead is still `was`, the Release commit's
// lead the edit was made against: a lead written on main since (docs/release.md, "Release notes") makes it stale, so
// the lead agent decides again rather than the stored lead replacing it. An older set's `{ lead }`, with no `was`, is
// stale too. deriveEdits turns the agent's final tree into edits, applyEdits applies them to a fresh Release commit,
// skipping and reporting each stale one, and runDigest names a set with the status that came with it in the status
// comment. Pure: callers pass file readers.
import { createHash } from "node:crypto";
import { changelogLead, firstChangelogSection } from "../core.mjs";

/** The file the lead edit sets the lead of. */
const CHANGELOG = "CHANGELOG.md";

/** Whether `part` occurs exactly once in `text`, overlapping occurrences counted (as the release-prep skill counts them). */
function occursOnce(text, part) {
  const first = text.indexOf(part);
  return first !== -1 && text.indexOf(part, first + 1) === -1;
}

/** The lead of `text`'s first changelog section as CI reads it (core.mjs), or null with no section (or no text). */
export function leadOf(text) {
  if (text === null) return null;
  const section = firstChangelogSection(text);
  return section === null ? null : changelogLead(section.body);
}

const opensEntries = (line) => line.startsWith("- ") || line.startsWith("### ");

/**
 * `text` with the lead of its first `## ` section set to `lead`, written as a blank line, the lead and a blank line
 * after the heading, or one blank line when `lead` is empty; null when `text` has no section. The lead is every line
 * between the heading and the section's first entry or `### ` heading, as `changelogLead` reads it.
 */
function withLead(text, lead) {
  const lines = text.split("\n");
  const heading = lines.findIndex((line) => line.startsWith("## "));
  if (heading === -1) return null;
  const next = lines.findIndex((line, index) => index > heading && line.startsWith("## "));
  const end = next === -1 ? lines.length : next;
  const entries = lines.slice(heading + 1, end).findIndex(opensEntries);
  const stop = entries === -1 ? end : heading + 1 + entries;
  const written = lead === "" ? [""] : ["", lead, ""];
  return [...lines.slice(0, heading + 1), ...written, ...lines.slice(stop)].join("\n");
}

const STALE = Symbol("stale");

/** The file an edit changes (CHANGELOG.md for a lead, so the task file's rules refuse it as an edit of that file), or undefined for an edit of no known shape. */
export const editPath = (edit) => (typeof edit?.lead === "string" ? CHANGELOG : typeof edit?.path === "string" ? edit.path : undefined);

const isReplacement = (edit) => typeof edit.old === "string" && edit.old !== "" && typeof edit.new === "string";

/** `now` with `edit.old` replaced by `edit.new`, or STALE unless `old` occurs exactly once. */
function replaced(now, edit) {
  if (!isReplacement(edit) || !occursOnce(now, edit.old)) return STALE;
  const at = now.indexOf(edit.old);
  return now.slice(0, at) + edit.new + now.slice(at + edit.old.length);
}

/** `now` with its first section's lead set to `edit.lead`, or STALE unless that lead is `edit.was` now. */
const led = (now, edit) => (typeof edit.was === "string" && leadOf(now) === edit.was ? withLead(now, edit.lead) : STALE);
const created = (now, content) => (now === null && typeof content === "string" ? content : STALE);

/** The content `edit` leaves of a file whose content is `now` (null: no file), null for none, or STALE. */
function applyEdit(now, edit) {
  if (typeof edit.lead === "string") return led(now, edit);
  if (edit.create !== undefined) return created(now, edit.create);
  if (now === null) return STALE;
  return edit.delete === true ? null : replaced(now, edit);
}

/** `files` less each file whose content ended as `read` gives it (made and deleted again, or edited back). */
function changedOnly(files, read) {
  for (const [path, content] of files) if (content === read(path)) files.delete(path);
  return files;
}

/**
 * Applies `edits` in order, each to the content the edits before it left, to the files `read(path)` returns (null for
 * none). An edit that does not apply is stale: an `old` occurring other than exactly once, a `create` of a file that
 * exists, an edit or `delete` of one that does not, a lead with no CHANGELOG.md section or whose section's lead is not
 * its `was` (none counting as no match), or an edit of no known shape.
 * Returns `files`, each file whose content ends other than `read` gives (null: deleted), and the `applied` and `stale`
 * edits.
 */
export function applyEdits(read, edits) {
  const files = new Map();
  const [applied, stale] = [[], []];
  const current = (path) => (files.has(path) ? files.get(path) : read(path));
  for (const edit of edits) {
    const path = editPath(edit);
    const content = path === undefined ? STALE : applyEdit(current(path), edit);
    if (content === STALE) stale.push(edit);
    else {
      files.set(path, content);
      applied.push(edit);
    }
  }
  return { files: changedOnly(files, read), applied, stale };
}

/**
 * The push set of the edits `kept` on the commit `base`, whose files `read(path)` returns (null for none), for Reviewer's
 * push job (its docs/task.md, "Export command"): `{ base, files }`, each file whose content the edits change as its
 * whole new content (`{ path, content }`) or its removal (`{ path, delete: true }`), none for an edit that leaves a file
 * as it was; and applyEdits's `applied` and `stale` edits. A stale edit is in neither the push set nor the kept set.
 */
export function pushSet(base, read, kept) {
  const { files, applied, stale } = applyEdits(read, kept);
  return { base, files: [...files].map(([path, content]) => (content === null ? { path, delete: true } : { path, content })), applied, stale };
}

/** `text`'s lines, each with its `\n`, so they join back to `text` exactly (a missing final newline included). */
const linesOf = (text) => (text === "" ? [] : text.split(/(?<=\n)/u));

/** The longest common subsequence table of lines `a` and `b`: `table[i][j]` for `a.slice(i)` and `b.slice(j)`. */
function lcsTable(a, b) {
  const table = Array.from({ length: a.length + 1 }, () => new Uint32Array(b.length + 1));
  for (let i = a.length - 1; i >= 0; i -= 1) {
    for (let j = b.length - 1; j >= 0; j -= 1) table[i][j] = a[i] === b[j] ? table[i + 1][j + 1] + 1 : Math.max(table[i + 1][j], table[i][j + 1]);
  }
  return table;
}

/** How many lines `a` and `b` open with in common. */
function commonLength(a, b) {
  let length = 0;
  while (length < Math.min(a.length, b.length) && a[length] === b[length]) length += 1;
  return length;
}

const sameLine = (x, y, i, j) => i < x.length && j < y.length && x[i] === y[j];
const takesInsertion = (table, x, y, i, j) => j < y.length && (i === x.length || table[i][j + 1] >= table[i + 1][j]);

/** The hunks of an LCS diff of lines `x` into lines `y`, their line numbers offset by `start`. */
function diffHunks(x, y, start) {
  const table = lcsTable(x, y);
  const found = [];
  let [i, j, open] = [0, 0, null];
  while (i < x.length || j < y.length) {
    if (sameLine(x, y, i, j)) {
      [i, j, open] = [i + 1, j + 1, null];
      continue;
    }
    if (open === null) found.push((open = { from: start + i, to: start + i, lines: [] }));
    if (takesInsertion(table, x, y, i, j)) open.lines.push(y[(j += 1) - 1]);
    else [open.to, i] = [open.to + 1, i + 1];
  }
  return found;
}

/**
 * The hunks that turn lines `a` into lines `b`, top to bottom: `{ from, to, lines }` replaces `a.slice(from, to)` with
 * `lines`. A line-based LCS diff of what lies between the lines both open and end with.
 */
function hunks(a, b) {
  const start = commonLength(a, b);
  const end = commonLength(a.slice(start).reverse(), b.slice(start).reverse());
  return diffHunks(a.slice(start, a.length - end), b.slice(start, b.length - end), start);
}

/**
 * The `{ path, old, new }` edit of `hunk` on `lines`: `old` is the hunk's removed lines plus the fewest whole lines
 * around them (those before tried first) for `old` to occur exactly once in `lines`, so a pure insertion anchors on an
 * adjacent unchanged line.
 */
function anchoredEdit(path, lines, { from, to, lines: added }) {
  const text = lines.join("");
  for (let context = 0; context <= lines.length; context += 1) {
    for (let before = Math.min(context, from); before >= 0 && to + context - before <= lines.length; before -= 1) {
      const [start, end] = [from - before, to + context - before];
      const old = lines.slice(start, end).join("");
      if (old !== "" && occursOnce(text, old)) return { path, old, new: [...lines.slice(start, from), ...added, ...lines.slice(to, end)].join("") };
    }
  }
  throw new Error(`${path}: no unique anchor in a non-empty file`);
}

/** The `{ path, old, new }` edits that turn non-empty `before` into `after`, each anchored as the ones before it leave the text. */
function lineEdits(path, before, after) {
  const lines = linesOf(before);
  const edits = [];
  let shift = 0;
  for (const hunk of hunks(linesOf(before), linesOf(after))) {
    const [from, to] = [hunk.from + shift, hunk.to + shift];
    edits.push(anchoredEdit(path, lines, { from, to, lines: hunk.lines }));
    lines.splice(from, to - from, ...hunk.lines);
    shift += hunk.lines.length - (to - from);
  }
  return edits;
}

/** The `{ lead, was }` edit when `path` is CHANGELOG.md and its first section's lead changed from `was`, else null. */
function leadEdit(path, before, after) {
  if (path !== CHANGELOG) return null;
  const [was, now] = [leadOf(before), leadOf(after)];
  return was === null || now === null || was === now ? null : { lead: now, was };
}

/** The edits that turn one file's `before` content into its `after` content (null: no file). */
function fileEdits(path, before, after) {
  if (before === after) return [];
  if (after === null) return [{ path, delete: true }];
  if (before === null) return [{ path, create: after }];
  if (before === "") return [{ path, delete: true }, { path, create: after }];
  const lead = leadEdit(path, before, after);
  return lead === null ? lineEdits(path, before, after) : [lead, ...lineEdits(path, withLead(before, lead.lead), after)];
}

/**
 * The edits that turn the files `before(path)` returns into those `after(path)` returns, for each of `paths` (the
 * changed files), so that `applyEdits(before, deriveEdits(before, after, paths))` gives `after`. Each hunk of a line diff
 * is one `{ path, old, new }`, anchored on text unique where it applies; a file absent before is `{ create }`, absent
 * after `{ delete: true }`. A change to the lead of CHANGELOG.md's first section is one `{ lead, was }` edit, `was` the
 * lead `before` holds, and the file's other hunks are taken against the text it leaves, so a later heading date never
 * makes the lead stale, and a lead written on main since does.
 */
export const deriveEdits = (before, after, paths) => [...new Set(paths)].flatMap((path) => fileEdits(path, before(path), after(path)));

/** `value` as JSON with every object's keys sorted, recursively, and no whitespace. */
function canonicalJson(value) {
  if (Array.isArray(value)) return `[${value.map(canonicalJson).join(",")}]`;
  if (value === null || typeof value !== "object") return JSON.stringify(value);
  const keys = Object.keys(value).filter((key) => value[key] !== undefined).sort();
  return `{${keys.map((key) => `${JSON.stringify(key)}:${canonicalJson(value[key])}`).join(",")}}`;
}

/**
 * The sha256, in hex, of the canonical JSON of a run's `edits` and its `status` text: the digest the status comment
 * records. The next run reuses neither file unless both are what this digest names.
 */
export const runDigest = ({ edits, status }) => createHash("sha256").update(canonicalJson({ edits, status })).digest("hex");

/**
 * The checks of each edit shape, by its keys in order: `{ lead, was }`, `{ path, old, new }`, `{ path, create }` and
 * `{ path, delete: true }`; and `{ lead }`, an older set's lead or the lead agent's (apply.mjs gives it the work tree's
 * lead as its `was`), which a stored set applies as stale (edits.mjs).
 */
const SHAPES = new Map([
  ["lead", (edit) => typeof edit.lead === "string"],
  ["lead,was", (edit) => typeof edit.lead === "string" && typeof edit.was === "string"],
  ["new,old,path", (edit) => typeof edit.old === "string" && edit.old !== "" && typeof edit.new === "string"],
  ["create,path", (edit) => typeof edit.create === "string"],
  ["delete,path", (edit) => edit.delete === true],
]);

const isRecord = (value) => value !== null && typeof value === "object" && !Array.isArray(value);
const hasPath = (edit) => !Object.hasOwn(edit, "path") || (typeof edit.path === "string" && edit.path !== "");

/** Whether `edit` is of one of the edit set's shapes, with nothing else in it. */
export function knownEdit(edit) {
  const check = isRecord(edit) ? SHAPES.get(Object.keys(edit).sort().join(",")) : undefined;
  return check !== undefined && hasPath(edit) && check(edit);
}

/** The value of JSON `text`, or undefined when it is not JSON. */
function parsed(text) {
  try {
    return JSON.parse(text);
  } catch {
    return undefined;
  }
}

/** The "Needs you" line naming the malformed edits, 1-based `numbers`, of a set of `total` edits. */
function malformedLine(numbers, total) {
  const named = numbers.slice(0, 10).join(", ");
  const rest = numbers.length > 10 ? ` and ${numbers.length - 10} more` : "";
  const [verb, noun] = numbers.length === 1 ? ["has", "was"] : ["have", "were"];
  return `- The agent's edit set was malformed: ${numbers.length} of its ${total} edits ${verb} no known shape and ${noun} dropped (edit${numbers.length === 1 ? "" : "s"} ${named}${rest})`;
}

const NOT_AN_ARRAY = "- The agent's edit set was malformed: it is not a JSON array, so none of it was applied";

/**
 * The agent job's edit set from the `text` of its edits.json: `edits`, each of a known shape, and `malformed`, the
 * "Needs you" lines naming what was dropped: the whole set when it is not a JSON array, else each edit of no known shape.
 */
export function readEditSet(text) {
  const value = parsed(text);
  if (!Array.isArray(value)) return { edits: [], malformed: [NOT_AN_ARRAY] };
  const bad = value.flatMap((edit, index) => (knownEdit(edit) ? [] : [index + 1]));
  return { edits: value.filter(knownEdit), malformed: bad.length === 0 ? [] : [malformedLine(bad, value.length)] };
}
