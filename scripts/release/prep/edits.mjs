// The edit set of a release-prep run (docs/release.md, "Release pull request"): the agent's commit on the Release
// pull request kept as exact text edits against the Release commit's tree, so it is made again after release-pr.yml
// rebuilds the branch from main, without a model call when nothing relevant merged. An edit is `{ path, old, new }`
// (`old` occurs exactly once), `{ path, create }`, `{ path, delete: true }`, or `{ lead, was }`, which sets the lead of
// CHANGELOG.md's first section whatever its dated heading says, while that lead is still `was`, the Release commit's
// lead the edit was made against: a lead written on main since (docs/release.md, "Release notes") makes it stale, so
// the lead agent decides again rather than the stored lead replacing it. An older set's `{ lead }`, with no `was`, is
// stale too. deriveEdits turns the agent's final tree into edits, applyEdits applies them to a fresh Release commit,
// skipping and reporting each stale one, publishedEdits drops the edits to sections a newly promoted stable release
// published, and runDigest names a set with the status that came with it in the status comment. Pure: callers pass
// file readers.
import { createHash } from "node:crypto";
import semver from "semver";
import { changelogLead, firstChangelogSection } from "../core.mjs";
import { repeatedHeadings } from "../release-notes.mjs";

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

/** A changelog release prep edits: CHANGELOG.md or a pack's. */
const CHANGELOG_PATH = /^(?:packs\/[^/]+\/)?CHANGELOG\.md$/u;

/**
 * Whether an edit that turns the changelog at `path` from `before` into `after` (null: none) leaves a section holding a
 * `### ` heading more times than `before` did (repeatedHeadings): a stored edit that added a heading with its bullet,
 * when the section had none, does so once the rebuilt Release commit has that heading of its own. Never for another
 * file.
 */
export function addsRepeatedHeading(path, before, after) {
  if (!CHANGELOG_PATH.test(path) || after === null) return false;
  const key = ({ section, heading }) => `${section}\n${heading}`;
  const held = new Map(repeatedHeadings(before ?? "").map((repeat) => [key(repeat), repeat.lines.length]));
  return repeatedHeadings(after).some((repeat) => repeat.lines.length > (held.get(key(repeat)) ?? 1));
}

/**
 * Applies `edits` in order, each to the content the edits before it left, to the files `read(path)` returns (null for
 * none). An edit that does not apply is stale: an `old` occurring other than exactly once, a `create` of a file that
 * exists, an edit or `delete` of one that does not, a lead with no CHANGELOG.md section or whose section's lead is not
 * its `was` (none counting as no match), an edit of no known shape, or one `rejects(path, before, after)` refuses (the
 * plan step's: addsRepeatedHeading), its file's content before and after it.
 * Returns `files`, each file whose content ends other than `read` gives (null: deleted), and the `applied` and `stale`
 * edits.
 */
export function applyEdits(read, edits, rejects = () => false) {
  const files = new Map();
  const [applied, stale] = [[], []];
  const current = (path) => (files.has(path) ? files.get(path) : read(path));
  for (const edit of edits) {
    const path = editPath(edit);
    const content = path === undefined ? STALE : applyEdit(current(path), edit);
    if (content === STALE || rejects(path, current(path), content)) stale.push(edit);
    else {
      files.set(path, content);
      applied.push(edit);
    }
  }
  return { files: changedOnly(files, read), applied, stale };
}

/** Each `## ` heading of a changelog's `text`: its `index` in `text` and the `version` it names (its first word). */
const sectionHeadings = (text) => [...text.matchAll(/^## (\S*)/gmu)].map((match) => ({ index: match.index, version: match[1] }));

/** The version of the section of `headings` (sectionHeadings) that holds the character at `index`, or null above the first. */
const sectionAt = (headings, index) => headings.findLast((heading) => heading.index <= index)?.version ?? null;

/**
 * How many characters of `a` its whole lines in common with `b` take up, first at the start (`start`) and then at the
 * end without overlapping them (`end`). Whole lines, not characters: an added `### ` block shares the `##` of the `## `
 * heading it is anchored on, and a character count would place it inside that heading's section.
 */
function commonEnds(a, b) {
  const [x, y] = [linesOf(a), linesOf(b)];
  const head = commonLength(x, y);
  const tail = commonLength(x.slice(head).reverse(), y.slice(head).reverse());
  const length = (lines) => lines.reduce((sum, line) => sum + line.length, 0);
  return { start: length(x.slice(0, head)), end: length(x.slice(x.length - tail)) };
}

/**
 * The versions of the sections of `text` that the replacement `edit` changes where its `old` sits at `at`: those that
 * hold a character it replaces, or, for a pure insertion, the one that holds the character it follows (text inserted
 * right above a `## ` heading ends the section before it).
 */
function sectionsChanged(text, edit, at) {
  const headings = sectionHeadings(text);
  const { start, end } = commonEnds(edit.old, edit.new);
  const [from, to] = [at + start, at + edit.old.length - end];
  if (from >= to) return [sectionAt(headings, from - 1)];
  return [...new Set([sectionAt(headings, from), ...headings.filter(({ index }) => index > from && index < to).map(({ version }) => version)])];
}

/** Whether a section named `version` (sectionHeadings) is the `stable` release's or an older one's: `Unreleased` and the like are not. */
const publishedBy = (version, stable) => version !== null && semver.valid(version) !== null && semver.lte(version, stable);

/** Each index `part` occurs at in `text`, overlapping occurrences included. */
function occurrences(text, part) {
  const found = [];
  for (let at = text.indexOf(part); at !== -1; at = text.indexOf(part, at + 1)) found.push(at);
  return found;
}

/**
 * The previous run's `edits` once the stable release moved to `stable`, split into those the plan step applies (`kept`,
 * in order) and those it drops (`dropped`: `{ edit, versions }` each, the published sections it changes): an edit of
 * CHANGELOG.md that, wherever its `old` occurs in the text the kept edits before it leave of `read("CHANGELOG.md")`,
 * changes a section of `stable` or an older release (sectionsChanged). Those notes are the stable release's now: an
 * edit made while they were still release candidates above the old stable no longer belongs in the Release pull
 * request. Every other edit is kept: one whose `old` occurs nowhere goes stale as before, a `{ lead }` sets the first
 * section's, and an edit of any other file changes no release's notes.
 */
export function publishedEdits(read, edits, stable) {
  let text = read(CHANGELOG);
  const [kept, dropped] = [[], []];
  for (const edit of edits) {
    const at = editPath(edit) === CHANGELOG && text !== null && isReplacement(edit) ? occurrences(text, edit.old) : [];
    const changed = at.map((index) => sectionsChanged(text, edit, index).filter((version) => publishedBy(version, stable)));
    if (at.length > 0 && changed.every((versions) => versions.length > 0)) {
      dropped.push({ edit, versions: [...new Set(changed.flat())] });
      continue;
    }
    kept.push(edit);
    if (editPath(edit) === CHANGELOG) {
      const content = applyEdit(text, edit);
      if (content !== STALE) text = content;
    }
  }
  return { kept, dropped };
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
