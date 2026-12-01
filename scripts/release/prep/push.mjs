#!/usr/bin/env node
// The push step of a release-prep run (docs/release.md, "Release pull request"): the only step that holds a write
// token. It applies the agent job's edit set to the Release commit's tree, keeping only edits to regular files at paths
// release prep may edit (rules.mjs), commits the agent's commit on top of the Release commit, pushes it to the Release
// branch with a lease on the head it read, and creates or edits the status comment. It never edits the pull request's
// description, which every rebuild rewrites.
//
// It runs in the push job, in a fresh checkout the agent job never touched, and reads the Release pull request, its
// commits and its status comment itself: it never takes them from the agent job. <agent-dir> holds the agent job's
// untrusted output, each a regular file within a size limit: edits.json (export.mjs's edit set) and status.md. The edit
// set is applied in a temporary index, from blobs it writes, so nothing the agent names is written to the work tree,
// and every git command runs with hooks and the file-system monitor off.
//
// Nothing is pushed, and the step exits 0, when no Release pull request is open; when a commit by someone else is on
// top of the Release commit (the status comment then says so); when the agent job's plan found a full pass due and not
// asked for ("needs-full": the status comment says why, as the plan's reason has it, and names the command, its markers
// as they were); and when the branch moved during the run (a newer rebuild, or a person's push): its head is not the
// one the agent job's plan read (RELEASE_PREP_AGENT_HEAD, unset in a local run, which skips that check), or the lease
// fails. A moved branch loses nothing the run did: the step still keeps an edit set for the next run, which the
// concurrency group has queued, and writes the status comment with that set's digest, the watermark the run checked
// through and a line saying the edits are not on the branch yet. The set is the agent job's as it came (it applied on
// the agent's tree; the old Release commit may be gone), less every edit the Release commit on the branch now refuses
// as a push would (stale edits stay, for the next run to redo): read before the push when the head had moved already,
// and after a failed lease at the head the remote that refused the push names (none kept when it names the leased
// head), after fetching main, which that Release commit may be built on. None is kept when the set was malformed or a
// commit by someone else is on top. Its watermark is the agent job's while that is on the way to the Release commit
// read now and not behind the recorded one; the recorded one when the agent's is past that commit and the recorded one
// at or behind it; else none is kept and no comment written (keptWatermark). A kept set reaches the branch only through
// the next push, with every refusal.
//
// A run that pushed, or kept its set when the branch moved, records the watermark it checked through only when the
// export step found every pull request it was to check fully checked (RELEASE_PREP_AGENT_PRS_COMPLETE,
// recordedWatermark): otherwise it keeps its edit set but records the watermark the status comment records, so the next
// run checks those pull requests again, and its section says so for this run only. With no recorded watermark on the
// way to the run's, the plan step listed no pull request to check, so a "false" is refused: the push step throws before
// pushing, and a moved run keeps nothing.
//
// When the branch already holds the commit this run makes (the same tree and subject on the same Release commit), it is
// not pushed again, and the status comment is edited only when its text changed. The status comment's digest covers the
// kept edit set and the agent's status.md (runDigest), the two files the workflow keeps for the next run, and its pull
// request marker names the open Release pull request that set was made for: after that one merges, the next one's run
// starts from an empty set rather than this one, already on main (plan.mjs, runStart). A comment the step writes for
// a run that kept no set, with none open, carries the merged one's markers under that one's number.
//
// The push step's section of a status comment it writes for a kept set opens with one line saying how far the last
// check of every entry since the stable release is behind (entriesLine): its entries-checked marker names the watermark
// of the last full pass or entries run that checked every entry and pushed its set or kept it, and is carried as it was
// by every other run; a new stable release drops it (entriesChecked). How far behind it is, in relevant pull requests
// merged since, is the agent job's plan step's count (RELEASE_PREP_AGENT_ENTRIES_BEHIND), shown as it came: this step
// never counts them.
//
// Git commits as whoever is configured: the workflow sets the app bot's identity. RELEASE_PREP_REMOTE is the remote
// name or URL to push to (default origin). The agent job's plan outputs come in RELEASE_PREP_AGENT_PULL (the Release
// pull request it planned on: when that is not the open one, it merged or closed during the run, and the step keeps
// nothing and writes no comment, plannedPullRefusal), _HEAD, _STABLE (the stable version the status comment records),
// _KIND, _REASON, _WATERMARK, _ENTRIES_BEHIND, _ENTRIES_COMPLETE (whether the export step found every entry checked)
// and _PRS_COMPLETE (whether it found every pull request checked), untrusted: agentRun, sameWatermark, checkDueReason,
// keptWatermark and recordedWatermark check them against what this step reads, a "full" or "entries" kind against the
// dispatch's own `full` and `entries` inputs (RELEASE_PREP_FULL and RELEASE_PREP_ENTRIES, askedPasses), and
// agentInputs and agentRun check the count and each completeness are one (or empty). On GitHub Actions all eleven must
// be set; a local run may leave them unset, which reads npm's `latest` and pushes as a model run does. It writes the
// kept edit set to <out-dir>/edits.json for the workflow to keep. gh and npm must be available.
//
//   node scripts/release/prep/push.mjs <out-dir> <agent-dir>
import { execFileSync } from "node:child_process";
import { lstatSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { applyEdits, editPath, runDigest } from "./edits.mjs";
import { headCommits, npmStable, openReleasePull, statusComments } from "./release-pull.mjs";
import {
  agentCommitSubject,
  HAND_EDIT_NOTE,
  packageJsonRefusal,
  prepPathRefusal,
  carriedEntriesMark,
  readDigest,
  readEntriesMark,
  readPullMark,
  readPushLinesMark,
  readStableMark,
  readWatermark,
  RELEASE_BRANCH,
  shown,
  withDigest,
  withEntriesMark,
  withPullMark,
  withPushLinesMark,
  withStableMark,
  withWatermark,
} from "./rules.mjs";

/** The one ref the push step writes: the Release branch, set to the agent's commit. */
export const PUSH_REFSPEC = `HEAD:refs/heads/${RELEASE_BRANCH}`;

/** The push's lease: the Release branch must still be at `head`, the full sha the push step read. */
export function leaseFlag(head) {
  if (!/^[0-9a-f]{40}$/u.test(head)) throw new Error(`the lease needs the full sha of the head the push step read, not ${JSON.stringify(head)}`);
  return `--force-with-lease=${RELEASE_BRANCH}:${head}`;
}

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

/** Why release prep may not change the package.json at `path` from `before` to `after` (null when absent), or null; null for any other file. */
function packageJsonChangeRefusal(path, before, after) {
  if (!/(?:^|\/)package\.json$/u.test(path)) return null;
  if (before === null) return `\`${shown(path)}\` is new: release prep edits only the keywords and repository of an existing package.json`;
  if (after === null) return `\`${shown(path)}\` was deleted: release prep edits only the keywords and repository of a package.json`;
  try {
    return packageJsonRefusal(before, after);
  } catch (error) {
    return `\`${shown(path)}\` is not JSON release prep can check: ${error.message}`;
  }
}

/** The proper ancestors of `path`, shortest first: `a` and `a/b` for `a/b/c.md`. */
const ancestors = (path) => path.split("/").slice(0, -1).map((_, index, segments) => segments.slice(0, index + 1).join("/"));

/**
 * Why `path` cannot be a regular file in the Release commit's tree, from `typeAt` (the type of the object at a path
 * there: "blob", "tree" or "commit", null where there is none), or null: an ancestor that is a file, link or submodule
 * stands in the way, or the path is a directory or submodule itself.
 */
function treeRefusal(path, typeAt) {
  const blocked = ancestors(path).find((ancestor) => ![null, "tree"].includes(typeAt(ancestor)));
  if (blocked !== undefined) return `\`${shown(path)}\` is under \`${shown(blocked)}\`, which is not a directory in the Release commit`;
  const type = typeAt(path);
  return type === null || type === "blob" ? null : `\`${shown(path)}\` is a ${type} in the Release commit, not a file`;
}

/**
 * Adds to `refused` each path of `files` (path to text, null: deleted) that is not refused already and would be both a
 * file and a directory: a file the edit set writes that is a proper ancestor of another file it writes, and that other
 * file. Git cannot hold both, so neither is staged.
 */
function refuseFileAndDirectory(files, refused) {
  const written = new Set([...files].filter(([path, content]) => content !== null && !refused.has(path)).map(([path]) => path));
  for (const path of written) {
    const parent = ancestors(path).find((ancestor) => written.has(ancestor));
    if (parent === undefined) continue;
    if (!refused.has(parent)) refused.set(parent, `\`${shown(parent)}\` is written as a file while the edit set also writes \`${shown(path)}\` under it`);
    // `parent` is `path`'s shortest written ancestor, so `path` was never one itself: no reason is set for it yet.
    refused.set(path, `\`${shown(path)}\` is under \`${shown(parent)}\`, which the edit set also writes as a file`);
  }
}

/** `result` less every file, applied edit and stale edit at a path in its `refused`. */
function withoutRefused({ files, applied, stale, refused }) {
  const kept = (edit) => !refused.has(editPath(edit));
  return { files: new Map([...files].filter(([path]) => !refused.has(path))), applied: applied.filter(kept), stale: stale.filter(kept), refused };
}

/**
 * What the push step makes of the agent's `edits` (each of a known shape) on the Release commit, whose files `read`
 * gives (null where absent) and whose object types `typeAt` gives. A path release prep does not edit, or that cannot be
 * a regular file there, is refused before anything is read; the rest are applied with `applyEdits`; then a package.json
 * changed beyond its keywords and repository is refused, and so is each pair of paths it would write as a file and as a
 * directory at once (`refuseFileAndDirectory`). Every edit to a refused path is dropped. Returns the `files`
 * the commit changes (null: deleted), the edits `applied` to them (the edit set that makes the commit again), the
 * `stale` edits of kept paths, and `refused`, each path with its reason. A `{ lead }` is an edit to CHANGELOG.md.
 */
export function pushEdits({ edits, read, typeAt }) {
  const refused = new Map();
  for (const path of new Set(edits.map(editPath))) {
    const reason = prepPathRefusal(path) ?? treeRefusal(path, typeAt);
    if (reason !== null) refused.set(path, reason);
  }
  const { files, applied, stale } = applyEdits(read, edits.filter((edit) => !refused.has(editPath(edit))));
  for (const [path, content] of files) {
    const reason = packageJsonChangeRefusal(path, read(path), content);
    if (reason !== null) refused.set(path, reason);
  }
  refuseFileAndDirectory(files, refused);
  return withoutRefused({ files, applied, stale, refused });
}

/** The mode of a regular file, the only kind release prep writes; "000000" is a path that is absent. */
const REGULAR = "100644";
const ABSENT = "000000";

/** Why release prep may not make the change `entry` is, from its modes, or null: a link, submodule or executable is refused. */
function modeRefusal({ path, oldMode, newMode }) {
  const [mode, tense] = newMode === ABSENT || newMode === REGULAR ? [oldMode, "had"] : [newMode, "has"];
  return mode === ABSENT || mode === REGULAR ? null : `\`${shown(path)}\` ${tense} mode ${mode}: release prep edits only regular files (${REGULAR})`;
}

/** `result` (`pushEdits`) with each staged entry (`changedEntries`) that is or was not a regular file refused, and every edit to it dropped. */
export function withModeRefusals(result, entries) {
  const refused = new Map(result.refused);
  for (const entry of entries) {
    const reason = modeRefusal(entry);
    if (reason !== null) refused.set(entry.path, reason);
  }
  return withoutRefused({ ...result, refused });
}

/** The entries of `git diff --raw -z --no-renames` output, a header and a path each: the path with its old and new mode. */
export function changedEntries(raw) {
  const fields = raw.split("\0");
  return Array.from({ length: Math.floor(fields.length / 2) }, (_, index) => {
    const [header, path] = [fields[2 * index], fields[2 * index + 1]];
    if (!header.startsWith(":")) throw new Error(`not a git diff --raw header: ${header}`);
    const [oldMode, newMode] = header.slice(1).split(" ");
    return { path, oldMode, newMode };
  });
}

const LEAD = Symbol("lead");

/** The "Needs you" line for `count` stale edits to `target` (a path, or LEAD). */
function staleLine(target, count) {
  const what = target === LEAD ? "the lead of `CHANGELOG.md`" : `\`${shown(target)}\``;
  return count === 1 ? `- The agent's edit to ${what} no longer applies to the Release commit and was dropped` : `- ${count} of the agent's edits to ${what} no longer apply to the Release commit and were dropped`;
}

/**
 * The "Needs you" lines of a push: each `refused` path with its reason, each file with `stale` edits (never their
 * text), and the `malformed` set's lines (`readEditSet`).
 */
export function needsYouLines({ refused, stale, malformed }) {
  const counts = new Map();
  for (const edit of stale) {
    const target = typeof edit.lead === "string" ? LEAD : editPath(edit);
    counts.set(target, (counts.get(target) ?? 0) + 1);
  }
  const dropped = [...refused].map(([path, reason]) => `- The agent's edit to \`${shown(path)}\` was dropped: ${reason}`);
  return [...dropped, ...[...counts].map(([target, count]) => staleLine(target, count)), ...malformed].map((line) => inert(line).replace(/[\t\r\n]/gu, " "));
}

/** The heading of the push step's own section, written after the agent's text: never the agent's own "Needs you". */
const PUSH_HEADING = "## Needs you (push step)";
const PUSH_SECTION = /^## Needs you \(push step\)[ \t]*\r?$/mu;
const MARKER = /^<!-- release-prep-/mu;

/** Where the lines of `body`'s push section start and end (the next heading or marker), or null with none. */
function pushSection(body) {
  const heading = PUSH_SECTION.exec(body);
  if (heading === null) return null;
  const start = heading.index + heading[0].length;
  const after = body.slice(start);
  return { start, end: start + Math.min(...[/^## /mu, MARKER].map((pattern) => pattern.exec(after)?.index ?? after.length)) };
}

/** `body` with a push section holding `lines` added before its markers. */
function addPushSection(body, lines) {
  const at = MARKER.exec(body)?.index ?? body.length;
  const before = body.slice(0, at).trimEnd();
  return `${before === "" ? "" : `${before}\n\n`}${PUSH_HEADING}\n\n${lines.join("\n")}\n${at < body.length ? `\n${body.slice(at)}` : ""}`;
}

/**
 * `body` with `lines` added at the end of its "## Needs you (push step)" section, before the next heading or the run's
 * markers; with no such section, one is added before the markers. A line the section already holds is not added again.
 * The agent's text cannot open this section (`agentStatus` escapes the heading), so its lines never land in the agent's.
 */
export function withNeedsYou(body, lines) {
  const section = pushSection(body);
  const held = section === null ? "" : body.slice(section.start, section.end);
  const added = [...new Set(lines)].filter((line) => !held.split(/\r?\n/u).includes(line));
  if (added.length === 0) return body;
  if (section === null) return addPushSection(body, added);
  const rest = body.slice(section.end);
  return `${body.slice(0, section.start)}\n\n${[held.trim(), ...added].filter((line) => line !== "").join("\n")}\n${rest === "" ? "" : `\n${rest}`}`;
}

/** The longest status comment the push step writes: GitHub refuses one over 65,536 characters, after the push. */
const BODY_LIMIT = 60_000;
/** The share of BODY_LIMIT the push step's lines may take: once shown, and once more, base64url-encoded, in their marker. */
const LINES_LIMIT = 12_000;
/** Control characters other than tab, carriage return and newline. */
const CONTROLS = /[\u0000-\u0008\u000B\u000C\u000E-\u001F\u007F-\u009F]/gu;

/**
 * Untrusted `text` made inert in the status comment: without control characters other than tab, carriage return and
 * newline; every `<` shown as text, so it can neither hold a marker nor open HTML (a comment, a `<details>`) that hides
 * what follows it; and every `@` followed by a zero-width space, so it mentions no one. Made inert twice, text is the
 * same, so a line carried from run to run stays the same line.
 */
const inert = (text) => text.replace(CONTROLS, "").replaceAll("<", "&lt;").replace(/@(?!​)/gu, "@​");

/** One line of the push step's section: inert and on one line. */
const inertLine = (line) => inert(line).replace(/[\t\r\n]/gu, " ");

/** `lines` from the first while they fit in `limit` characters, with a last line counting the rest. */
function within(lines, limit) {
  const fit = [];
  for (const line of lines) {
    if ([...fit, line].join("\n").length > limit) return [...fit, `- ${lines.length - fit.length} more lines like these were left out`];
    fit.push(line);
  }
  return fit;
}

/** `text` with a code block it leaves open closed. */
const closedFences = (text) => ((text.match(/^ {0,3}```/gmu) ?? []).length % 2 === 1 ? `${text.trimEnd()}\n\`\`\`` : text);

/** `text` cut to at most `length` characters, at a line end where it can, its code blocks closed. */
function cut(text, length) {
  const kept = text.slice(0, length);
  return closedFences(kept.lastIndexOf("\n") > 0 ? kept.slice(0, kept.lastIndexOf("\n")) : kept);
}

/**
 * The agent's `status` made inert, without the hand-edit note (the comment opens with it), with a line that would open
 * the push step's section escaped, and with its code blocks closed.
 */
const agentStatus = (status) =>
  closedFences(
    inert(status)
      .split("\n")
      .filter((line) => line.trim() !== HAND_EDIT_NOTE)
      .map((line) => (PUSH_SECTION.test(line) ? `\\${line}` : line))
      .join("\n")
      .replace(/^\n+/u, ""),
  );

/** The push step's lines the status comment `body` keeps in its marker, or none: inert, whatever the marker holds. */
export function readPushLines(body) {
  const encoded = readPushLinesMark(body);
  if (encoded === null) return [];
  try {
    const lines = JSON.parse(Buffer.from(encoded, "base64url").toString("utf8"));
    return Array.isArray(lines) ? lines.filter((line) => typeof line === "string").map(inertLine) : [];
  } catch {
    return [];
  }
}

/**
 * The lines of this push's section: the push step's `lines`, after the lines the `previous` status comment kept
 * (null: none) while this push's edit set and status are the ones that comment's digest names (a reproduce run, or the
 * same edits and status made again): a refusal or stale edit stays in view until either changes.
 */
export const carriedLines = ({ lines, previous, digest }) => (previous === null || readDigest(previous) !== digest ? lines : [...new Set([...readPushLines(previous), ...lines.map(inertLine)])]);

/** The command that checks every entry since the stable release again, with what merged since the last run. */
const ENTRIES_COMMAND = "run `gh workflow run release-prep.yml -f entries=true` before merging.";

/**
 * The first line of the push step's section: how far the entries-checked marker `checked` (`entriesChecked`, null:
 * none) is behind the run's `watermark`, with `behind`, the relevant pull requests merged since the marker as the plan
 * step counted them (`behindShown`; null: no count for this watermark, and the line names none). With none behind,
 * every entry is as checked as at the watermark: what merged since could change none of them.
 */
export function entriesLine({ checked, watermark, behind }) {
  if (checked === null) return `- No run has checked every entry since the stable release; ${ENTRIES_COMMAND}`;
  if (checked === watermark || behind === 0) return "- Every entry was checked through this commit.";
  if (behind === null) return `- Every entry was last checked through ${checked.slice(0, 10)}; ${ENTRIES_COMMAND}`;
  const merged = behind === 1 ? "1 pull request" : `${behind} pull requests`;
  return `- Every entry was last checked through ${checked.slice(0, 10)} (${merged} merged since that could change one); ${ENTRIES_COMMAND}`;
}

/**
 * The status comment of a run that kept an edit set: the hand-edit note, the agent's `status` (untrusted: made inert),
 * the push step's own section with the entries line first, its `lines` and then its `notes`, and the markers naming the
 * `watermark` the run checked through, the `stable` version it saw, the `digest` of the edit set it kept, the number of
 * the Release pull request that set was made for (`pull`, none when null), the entries-checked commit (`checked`, none
 * when null) and the lines (for the next run to carry; never the entries line or the notes, which hold for this run
 * only). The entries line is `entriesLine` of `checked` and `behind` (null: no count) at `entriesAt`, the watermark
 * when it is the Release commit's parent now; with `entriesAt` null it names no count and never says "this commit". It
 * stays within BODY_LIMIT: a longer status is cut, and the push step's section says so in a note.
 */
export function statusBody({ status, lines, notes = [], watermark, stable, digest, pull = null, checked = null, behind = null, entriesAt = watermark }) {
  const text = agentStatus(status);
  const kept = within([...new Set(lines.map(inertLine))], LINES_LIMIT);
  const shownNotes = notes.map(inertLine).filter((note) => !kept.includes(note));
  const first = [entriesLine({ checked, watermark: entriesAt, behind: entriesAt === null ? null : behind })];
  const render = (model, shown) => {
    const digested = withDigest(withStableMark(withWatermark(withNeedsYou(`${HAND_EDIT_NOTE}\n\n${model}`, [...first, ...shown]).trimEnd(), watermark), stable), digest);
    const marked = pull === null ? digested : withPullMark(digested, pull);
    const body = checked === null ? marked : withEntriesMark(marked, checked);
    return kept.length === 0 ? body : withPushLinesMark(body, Buffer.from(JSON.stringify(kept)).toString("base64url"));
  };
  const whole = render(text, [...kept, ...shownNotes]);
  if (whole.length <= BODY_LIMIT) return whole;
  const cutNotes = [...kept, ...shownNotes, `- The status the agent wrote was longer than ${BODY_LIMIT} characters, so it was cut`];
  return render(cut(text, BODY_LIMIT - render("", cutNotes).length - 16), cutNotes);
}

/** The note of a run whose branch moved under it: it kept its edit set, which the next run puts back. */
const MOVED = "- The branch moved during this run, so these edits are not on it yet; the next run puts them back.";

/**
 * The status comment of a run that kept the edit set `stored` with the agent's `status` for the open Release pull
 * request `pull` (its number): `statusBody` with the digest of both, the push step's `lines` after those the `previous`
 * status comment carries (`carriedLines`), the entries line of `checked` and `behind` at `entriesAt`, and its `notes`,
 * which hold for this run only, after, when the branch `moved` under the run, the note saying its edits are not on the
 * branch yet.
 */
export function keptRunBody({ stored, status, lines, previous, watermark, stable, moved, notes = [], pull = null, checked = null, behind = null, entriesAt = watermark }) {
  const digest = runDigest({ edits: stored, status });
  return statusBody({ status, lines: carriedLines({ lines, previous, digest }), notes: [...(moved ? [MOVED] : []), ...notes], watermark, stable, digest, pull, checked, behind, entriesAt });
}

/** The kinds of run that check every entry since the stable release. */
const ENTRY_PASSES = ["full", "entries"];

/**
 * The commit the entries-checked marker names after a run of `kind` that kept an edit set at `watermark`: that
 * watermark when the run, a full pass or an entries run, checked every entry (`complete`, as the export step found)
 * through the agent job's own `agentWatermark`, never one it did not check; else the marker the `previous` status
 * comment carries (null: none), while that comment's stable mark is the `stable` this run records (the entries since a
 * new stable release were never all checked) and the marker is on the way to `watermark` (`isAncestor(a, b)`: `a` is
 * `b` or an ancestor of it).
 */
export function entriesChecked({ kind, watermark, agentWatermark, previous, stable, isAncestor, complete }) {
  if (ENTRY_PASSES.includes(kind) && complete && watermark === agentWatermark) return watermark;
  return carriedEntriesMark(previous, { stable, watermark, isAncestor });
}

/**
 * The count of relevant pull requests behind the entries-checked marker the status comment shows for a run that records
 * `watermark`: the agent job's plan step's (`entriesBehind`, checked by `agentInputs`) when it counted to that
 * watermark, else null (none counted, a moved run that kept the recorded watermark, or a local run). Display only:
 * the push step never counts them itself.
 */
export const behindShown = ({ entriesBehind, watermark: agentWatermark }, watermark) => (entriesBehind && agentWatermark === watermark ? Number(entriesBehind) : null);

/**
 * The edit set a run keeps when the Release pull request's head moved before the push step read it, from the `text` of
 * the agent job's edits.json, against the Release commit the push step read now, whose files `read` gives, whose object
 * types `typeAt` gives and whose file modes `modeAt` gives (null where absent): `edits`, the agent's edits in the order
 * they came, less every edit of a path refused as a push refuses it (a path release prep does not edit, one that cannot
 * be a regular file there, a package.json changed beyond its keywords and repository, or a path that is a link, an
 * executable or any file but a regular one there), and `lines` naming each refusal. A stale edit is kept: it is no
 * refusal, and the next run redoes it. Null, keeping none, when the set was malformed (`readEditSet`).
 */
export function movedEditSet({ text, read, typeAt, modeAt }) {
  const { edits, malformed } = readEditSet(text);
  if (malformed.length > 0) return null;
  const { refused } = pushEdits({ edits, read, typeAt });
  for (const path of new Set(edits.map(editPath))) {
    const reason = refused.has(path) ? null : modeRefusal({ path, oldMode: modeAt(path) ?? ABSENT, newMode: REGULAR });
    if (reason !== null) refused.set(path, reason);
  }
  return { edits: edits.filter((edit) => !refused.has(editPath(edit))), lines: needsYouLines({ refused, stale: [], malformed: [] }) };
}

const FULL_SHA = /^[0-9a-f]{40}$/u;

/**
 * The watermark the status comment records for a run whose head moved, as `{ watermark }`, or `{ none }` saying why it
 * keeps no edit set: the agent job's (untrusted) `watermark` when it is a full sha on the way to `current`, the Release
 * commit's parent the push step read now, and not behind the `previous` watermark marker (null: none); the recorded
 * one when the agent's is past `current` and the recorded one is at or behind it, so the next run checks again what
 * the agent's set checked. Never the recorded one when it is ahead of the agent's, or off its way: the agent's set
 * (an old run's, its push job re-run) would then be recorded as checked through commits it never saw. `isAncestor(a,
 * b)` says whether `a` is `b` or an ancestor of it (`git merge-base --is-ancestor`), asked only about full shas.
 */
export function keptWatermark({ watermark, current, previous, isAncestor }) {
  if (!FULL_SHA.test(watermark ?? "")) return { none: "the agent's watermark is not a commit's full sha" };
  if (previous !== null && !isAncestor(previous, watermark)) return { none: unrecordedReason(watermark, previous, isAncestor) };
  if (isAncestor(watermark, current)) return { watermark };
  return previous === null ? { none: unboundReason(watermark, current, isAncestor) } : { watermark: previous };
}

/** Why the agent's `watermark` cannot be recorded against the recorded one, `previous`, which is not at or behind it. */
const unrecordedReason = (watermark, previous, isAncestor) =>
  isAncestor(watermark, previous) ? "the agent's watermark is behind the one the status comment records" : "the agent's watermark is not on the way to the one the status comment records";

/** Why the agent's `watermark`, not on the way to `current`, cannot be recorded with none recorded to fall back on. */
const unboundReason = (watermark, current, isAncestor) =>
  isAncestor(current, watermark) ? "the agent's watermark is past the Release commit's parent and none is recorded" : "the agent's watermark is not on the way to the Release commit";

/**
 * The watermark the status comment records for a run that keeps an edit set at `watermark`, the one it checked through
 * (the Release commit's parent, or keptWatermark's on a moved run), as `{ watermark, notes }`, or `{ none }` saying why
 * it records none. With every pull request the run was to check fully checked (`prsComplete`, the export step's
 * `prs-complete`: "true"; "" on a run that checks none; undefined in a local run), `watermark`. When the export step
 * says "false", the `previous` watermark the status comment records (null: none), so the next run checks those pull
 * requests again, with a note among `notes` saying so for this run only (keptRunBody). That needs a recorded watermark
 * on the way to `watermark` (`isAncestor(a, b)`: `a` is `b` or an ancestor of it): with none, the plan step listed no
 * pull request to check, so "false" is inconsistent, and nothing is recorded.
 */
export function recordedWatermark({ watermark, previous, prsComplete, isAncestor }) {
  if (prsComplete !== "false") return { watermark, notes: [] };
  if (previous === null || !isAncestor(previous, watermark)) return { none: "the agent job says a pull request was not fully checked, but the status comment records no watermark on the way to this one to keep" };
  return { watermark: previous, notes: [`- Some pull requests merged since ${previous.slice(0, 10)} were not fully checked; the next run checks them again.`] };
}

/** An entries line of the push step's section (`entriesLine`). */
const ENTRIES_LINE = /^- (?:Every entry was |No run has checked every entry since the stable release; )/u;

/**
 * `body` with the entries line of its push step's section, if any, shown with no count and never as "this commit": the
 * head has moved since that line was written, so it names only the entries-checked marker `body` holds, or none.
 */
function uncountedEntriesLine(body) {
  const section = pushSection(body);
  if (section === null) return body;
  const line = entriesLine({ checked: readEntriesMark(body), watermark: null, behind: null });
  const held = body.slice(section.start, section.end).split("\n").map((text) => (ENTRIES_LINE.test(text) ? line : text));
  return `${body.slice(0, section.start)}${held.join("\n")}${body.slice(section.end)}`;
}

/**
 * The status comment of a run that pushed nothing and kept no edit set, saying why in `line`: the `open` status
 * comment's body with its entries line shown with no count (`uncountedEntriesLine`) and the line in the push step's
 * section, its markers as they were; with none open, a new comment carrying the markers of `previous` (the last merged
 * Release pull request's status comment, or null), so the next run reads what it would have, and the number of the
 * pull request whose edit set its digest names: `previous`'s pull request marker, or `previousPull`, the merged pull
 * request it was read from, never the open one, so the next run starts afresh (plan.mjs, runStart). With no markers to
 * carry, the hand-edit note it opens with still makes it the status comment the next run edits (`statusComment`).
 */
function unpushedBody(open, previous, previousPull, line) {
  if (open !== null) return withNeedsYou(uncountedEntriesLine(open), [line]);
  let body = `${HAND_EDIT_NOTE}\n\n${PUSH_HEADING}\n\n${line}`;
  if (previous === null) return body;
  for (const [read, write] of [[readWatermark, withWatermark], [readStableMark, withStableMark], [readDigest, withDigest], [readEntriesMark, withEntriesMark]]) {
    const value = read(previous);
    if (value !== null) body = write(body, value);
  }
  const pull = readPullMark(previous) ?? previousPull;
  return pull === null ? body : withPullMark(body, pull);
}

const FOREIGN = "- A commit by someone else is on top of the Release commit, so release prep pushed nothing; it runs again at the next rebuild";

/** The status comment when a commit by someone else is on top of the Release commit (`unpushedBody`). */
export const foreignBody = (open, previous, previousPull = null) => unpushedBody(open, previous, previousPull, FOREIGN);

/** Why a full pass is due, by the plan's reason: no stored edit set the digest names, or no usable watermark. */
const DUE = {
  "no-previous": "no stored edit set matches this comment",
  "no-watermark": "this comment records no commit on `main` the last run checked through that is on the way to this Release commit",
};

/**
 * The status comment when a full pass is due and was not asked for (`unpushedBody`): why, as the plan's `reason` says
 * (DUE), and the command that runs one. Every marker stays as it was, so the next run finds the pass due too.
 */
export const needsFullBody = (open, previous, previousPull = null, reason = "no-previous") =>
  unpushedBody(open, previous, previousPull, `- A full pass is due (${DUE[reason]}), so release prep pushed nothing. Run \`gh workflow run release-prep.yml -f full=true\`.`);

/**
 * Whether the Release pull request's `head`, as the push step reads it, is not the one the agent job's plan read
 * (`agentHead`, RELEASE_PREP_AGENT_HEAD; empty when that plan found no Release pull request): the agent's edit set is
 * then for another branch, and the run pushes nothing. A local run leaves it unset (undefined), which skips the check.
 */
export const movedSinceAgent = (agentHead, head) => agentHead !== undefined && agentHead !== head;

/**
 * Why the push step keeps nothing and writes no comment, or null: the agent job's plan ran on Release pull request
 * `agentPull` (RELEASE_PREP_AGENT_PULL; empty: none), not on `number`, the open one. That one merged or closed during
 * the run, its edits never reached it, and they do not apply to this one, whose own rebuild's run is queued. A local
 * run that names none (undefined) goes on.
 */
export function plannedPullRefusal(agentPull, number) {
  if (agentPull === undefined || agentPull === String(number)) return null;
  const planned = agentPull === "" ? "no Release pull request" : `#${agentPull}, which has since merged or closed`;
  return `release prep: this run planned on ${planned}, so its edits do not apply to #${number}; nothing was pushed or kept, and #${number}'s own run checks it`;
}

/** The agent job's plan outputs the push step takes, by the environment variable each comes in. */
const AGENT_INPUTS = {
  pull: "RELEASE_PREP_AGENT_PULL",
  head: "RELEASE_PREP_AGENT_HEAD",
  stable: "RELEASE_PREP_AGENT_STABLE",
  kind: "RELEASE_PREP_AGENT_KIND",
  reason: "RELEASE_PREP_AGENT_REASON",
  watermark: "RELEASE_PREP_AGENT_WATERMARK",
  entriesBehind: "RELEASE_PREP_AGENT_ENTRIES_BEHIND",
  entriesComplete: "RELEASE_PREP_AGENT_ENTRIES_COMPLETE",
  prsComplete: "RELEASE_PREP_AGENT_PRS_COMPLETE",
};

/**
 * The agent job's plan outputs the push step takes from `env` (AGENT_INPUTS), untrusted: `pull` must be a pull request
 * number or empty, `head` a full sha or empty, and `agentRun`, `sameWatermark`, `keptWatermark` and `pushStable` check
 * the rest. On GitHub Actions every one must be set, so a workflow that forgets one fails closed; a local run may leave
 * them unset (undefined).
 */
export function agentInputs(env) {
  const inputs = Object.fromEntries(Object.entries(AGENT_INPUTS).map(([key, name]) => [key, env[name]]));
  const missing = Object.entries(AGENT_INPUTS).find(([key]) => inputs[key] === undefined);
  if (env.GITHUB_ACTIONS === "true" && missing !== undefined) throw new Error(`${missing[1]} must be set from the agent job's plan outputs on GitHub Actions`);
  // Empty when the plan found no Release pull request; checked here, before a notice names them.
  if (!/^(?:[1-9]\d{0,8})?$/u.test(inputs.pull ?? "")) throw new Error(`RELEASE_PREP_AGENT_PULL is not a pull request number: ${JSON.stringify(inputs.pull)}`);
  if (!/^(?:[0-9a-f]{40})?$/u.test(inputs.head ?? "")) throw new Error(`RELEASE_PREP_AGENT_HEAD is not a full commit sha: ${JSON.stringify(inputs.head)}`);
  // Empty when the plan counted none; shown in the status comment, so checked here.
  if (!/^(?:0|[1-9]\d{0,6})?$/u.test(inputs.entriesBehind ?? "")) throw new Error(`RELEASE_PREP_AGENT_ENTRIES_BEHIND is not a count of pull requests: ${JSON.stringify(inputs.entriesBehind)}`);
  return inputs;
}

/** The kinds of run on a Release commit, as plan.mjs names them; each but "needs-full" pushes an edit set. */
const RUN_KINDS = ["reproduce", "incremental", "entries", "full", "needs-full"];

/** The reasons the plan may give a run of `kind`: why a full pass is due for "needs-full" (DUE), none for any other. */
const fullPassReasons = (kind) => (kind === "needs-full" ? Object.keys(DUE) : [""]);

/**
 * The passes the dispatch asked for, from `env`: its `full` and `entries` inputs (RELEASE_PREP_FULL and
 * RELEASE_PREP_ENTRIES), only "true" counting. The push job reads them from the dispatch, not from the agent job. On
 * GitHub Actions both must be set (a rebuild sets them empty), so a workflow that forgets one fails closed.
 */
export function askedPasses(env) {
  const missing = ["RELEASE_PREP_FULL", "RELEASE_PREP_ENTRIES"].find((name) => env[name] === undefined);
  if (env.GITHUB_ACTIONS === "true" && missing !== undefined) throw new Error(`${missing} must be set from the dispatch's inputs on GitHub Actions`);
  return { full: env.RELEASE_PREP_FULL === "true", entries: env.RELEASE_PREP_ENTRIES === "true" };
}

/** Whether a run of `kind` checks every entry, which advances the entries-checked marker, without the dispatch (`askedPasses`) asking for it. */
const unasked = (kind, asked) => (kind === "full" && !asked.full) || (kind === "entries" && (!asked.entries || asked.full));

/**
 * The agent job's `kind` and `reason` (`agentInputs`), checked, or an error that pushes nothing: the kind is one of
 * RUN_KINDS, and `reason` is "no-previous" or "no-watermark" for "needs-full" (checkDueReason checks the second against
 * what the push step reads) and empty for every other kind. A "full" or "entries" kind must be what the dispatch
 * `asked` (`askedPasses`; "full" wins over "entries"), since it advances the entries-checked marker. A local run that
 * sets no kind pushes as a model run does.
 */
export function agentRun({ kind, reason, entriesComplete, prsComplete }, asked) {
  if (kind === undefined) return { kind, reason: "" };
  if (!RUN_KINDS.includes(kind)) throw new Error(`RELEASE_PREP_AGENT_KIND is not a kind of run on a Release commit: ${JSON.stringify(kind)}`);
  if (unasked(kind, asked)) throw new Error(`RELEASE_PREP_AGENT_KIND is ${kind}, which the dispatch did not ask for`);
  if (!fullPassReasons(kind).includes(reason)) throw new Error(`RELEASE_PREP_AGENT_REASON does not fit a ${kind} run: ${JSON.stringify(reason)}`);
  checkComplete(kind, entriesComplete);
  checkPrsComplete(kind, prsComplete);
  return { kind, reason };
}

/** The kinds of run whose model checks pull requests, whose export step says whether it checked them all. */
const MODEL_RUNS = ["incremental", "entries", "full"];

/**
 * Throws, pushing nothing, unless the export step's `prsComplete` (undefined in a local run) fits a run of `kind`:
 * "true" or "false" on a model run, which needs it (recordedWatermark); empty on any other, which checks no pull
 * request.
 */
function checkPrsComplete(kind, prsComplete) {
  const fits = MODEL_RUNS.includes(kind) ? ["true", "false"] : [""];
  if (prsComplete !== undefined && !fits.includes(prsComplete)) throw new Error(`RELEASE_PREP_AGENT_PRS_COMPLETE does not fit a ${kind} run: ${JSON.stringify(prsComplete)}`);
}

/**
 * Throws, pushing nothing, unless the export step's `entriesComplete` (undefined in a local run) fits a run of `kind`:
 * "true" or "false" on a run that checks every entry, which needs it; else empty too.
 */
function checkComplete(kind, entriesComplete) {
  const fits = ENTRY_PASSES.includes(kind) ? ["true", "false"] : ["true", "false", ""];
  if (entriesComplete !== undefined && !fits.includes(entriesComplete)) throw new Error(`RELEASE_PREP_AGENT_ENTRIES_COMPLETE does not fit a ${kind} run: ${JSON.stringify(entriesComplete)}`);
}

/**
 * Throws, pushing nothing, when the agent job's `reason` for a full pass due is "no-watermark" while the status
 * comment the push step reads records a watermark, `since` (null: none), on the way to `watermark`, the Release
 * commit's parent: the status comment would say something the push step can see is false. `isAncestor(a, b)` says
 * whether `a` is `b` or an ancestor of it.
 */
export function checkDueReason(reason, { since, watermark, isAncestor }) {
  if (reason === "no-watermark" && since !== null && isAncestor(since, watermark)) throw new Error(`RELEASE_PREP_AGENT_REASON is no-watermark, but the status comment records ${since}, on the way to ${watermark}`);
}

/**
 * Throws, pushing nothing, unless the agent job's `watermark` is `current`, the Release commit's parent the push step
 * read on the head the agent job planned on; a local run that sets none skips the check.
 */
export function sameWatermark(watermark, current) {
  if (watermark !== undefined && watermark !== current) throw new Error(`RELEASE_PREP_AGENT_WATERMARK is not ${current}, the Release commit's parent: ${JSON.stringify(watermark)}`);
}

const STABLE_VERSION = /^\d+\.\d+\.\d+(?:-[0-9A-Za-z.]+)?$/u;

/**
 * The stable version the status comment records: the one the agent job's plan read (`agentStable`), so a promotion
 * during the run is not recorded as seen before a full pass checked it; npm's (`npm()`) only in a local run that sets none.
 */
export function pushStable(agentStable, npm) {
  if (agentStable === undefined) return npm();
  if (!STABLE_VERSION.test(agentStable)) throw new Error(`RELEASE_PREP_AGENT_STABLE is not a version: ${JSON.stringify(agentStable)}`);
  return agentStable;
}

/**
 * Whether the Release pull request's `head` is already the agent's commit this run made: not the `release` commit
 * itself, with the same tree and subject. The push is then skipped, so a re-run churns no CI.
 */
export const unchangedPush = ({ head, release, headTree, headSubject, tree, subject }) => head !== release && headTree === tree && headSubject === subject;

/** Whether `git push` output says the Release branch moved on the remote since the push step read it: the lease failed. */
export const leaseRejected = (stderr) => /! \[rejected\][^\n]*\((?:stale info|fetch first|non-fast-forward)\)|! \[remote rejected\][^\n]*\((?:cannot lock ref|incorrect old value)/u.test(stderr);

/**
 * The head the Release branch moved to, from the `git ls-remote <remote> refs/heads/<Release branch>` output of the
 * remote that refused the push, or null when it gives no evidence of a move: no such branch (`output` empty), a value
 * that is not a full sha, or the head the push leased on, `leased`. GitHub's own record of the pull request's head can
 * lag a push, so the remote is asked, not GitHub.
 */
export function movedHeadAfterLease(output, leased) {
  const line = output.split("\n").find((candidate) => candidate.endsWith(`\trefs/heads/${RELEASE_BRANCH}`));
  const head = line?.split("\t")[0] ?? "";
  return /^[0-9a-f]{40}$/u.test(head) && head !== leased ? head : null;
}

/* v8 ignore start: the CLI shell over pushEdits, exercised by running it against a throwaway repository. */
/** Hooks and a file-system monitor are commands the checkout names: off, since the edits are untrusted. */
const GIT_HARDENING = ["-c", "core.hooksPath=/dev/null", "-c", "core.fsmonitor=false"];
/** The most a file read from git may hold, in bytes. */
const READ_LIMIT = 256 * 1024 * 1024;

/** The one way this file runs git: with GIT_HARDENING. */
const gitExec = (args, options = {}) => execFileSync("git", [...GIT_HARDENING, ...args], { encoding: "utf8", stdio: ["ignore", "pipe", "inherit"], maxBuffer: READ_LIMIT, ...options });
const git = (args, options) => gitExec(args, options).trim();
const run = (command, args) => execFileSync(command, args, { encoding: "utf8", stdio: ["ignore", "pipe", "inherit"], maxBuffer: READ_LIMIT }).trim();
const gh = (args) => JSON.parse(run("gh", args));

/** Whether `git args` exits 0, its output discarded: a check, such as whether a path or ref exists. */
function gitOk(args) {
  try {
    gitExec(args, { stdio: "ignore" });
    return true;
  } catch {
    return false;
  }
}

/** A notice in the run's log; on GitHub Actions, an annotation on the run. */
const notice = (message) => console.log(process.env.GITHUB_ACTIONS === "true" ? `::notice::${message}` : message);

/** The remote the push step fetches from and pushes to: a name, or a URL that may hold a token. */
const remote = () => process.env.RELEASE_PREP_REMOTE || "origin";

/** Fetches `head` from the remote. Its error leaves out the command line, which holds the remote, maybe a URL with a token in it. */
function fetchHead(head) {
  try {
    gitExec(["fetch", "--quiet", "--no-tags", remote(), head]);
  } catch (error) {
    throw new Error(`git fetch of the Release pull request's head ${head} failed with exit code ${error.status}`);
  }
}

/**
 * Fetches main from the remote into refs/remotes/origin/main, which headCommits checks the Release commit is built on:
 * a moved head's Release commit may be newer than this checkout. Its error leaves out the command line, which holds
 * the remote.
 */
function fetchMain() {
  try {
    gitExec(["fetch", "--quiet", "--no-tags", remote(), "refs/heads/main:refs/remotes/origin/main"]);
  } catch (error) {
    throw new Error(`git fetch of main failed with exit code ${error.status}`);
  }
}

/** The remote's `git ls-remote` line for the Release branch. Its error leaves out the command line, which holds the remote. */
function remoteHeadLine() {
  try {
    return gitExec(["ls-remote", remote(), `refs/heads/${RELEASE_BRANCH}`]);
  } catch (error) {
    throw new Error(`git ls-remote of ${RELEASE_BRANCH} failed with exit code ${error.status}`);
  }
}

/** A reader of the type of the object at a path in `commit`'s tree: "blob", "tree" or "commit", null where there is none. */
const typeIn = (commit) => (path) => (gitOk(["cat-file", "-e", `${commit}:${path}`]) ? git(["cat-file", "-t", `${commit}:${path}`]) : null);

/** A reader of the mode of the entry at a path in `commit`'s tree (`100644` for a regular file), null where there is none. */
const modeIn = (commit) => (path) => gitExec(["--literal-pathspecs", "ls-tree", "-z", commit, "--", path]).split(" ")[0] || null;

/** A reader of the text of a file in `commit`, untrimmed, or null where the path is no file there. */
const textIn = (commit) => (path) => (typeIn(commit)(path) === "blob" ? gitExec(["show", "--no-textconv", `${commit}:${path}`]) : null);

/** The most the agent job's files may hold, in bytes. */
const AGENT_FILE_LIMITS = { "edits.json": 5 * 1024 * 1024, "status.md": 1024 * 1024 };

/** The text of the agent job's file `name` in `agentDir`; throws, pushing nothing, unless it is a regular file within its limit. */
function agentFile(agentDir, name) {
  const path = join(agentDir, name);
  const stat = lstatSync(path, { throwIfNoEntry: false });
  if (!stat?.isFile() || stat.size > AGENT_FILE_LIMITS[name]) throw new Error(`the agent job's ${name} is not a regular file of at most ${AGENT_FILE_LIMITS[name]} bytes; nothing was pushed`);
  return readFileSync(path, "utf8");
}

const NO_BLOB = "0".repeat(40);

/**
 * Stages `files` (path to text, null: deleted) over `release`'s tree in the index at `index`, writing a blob for each,
 * as a regular file; returns the entries the index then differs from `release` in (`changedEntries`).
 */
function stage(index, release, files) {
  const env = { ...process.env, GIT_INDEX_FILE: index };
  gitExec(["read-tree", release], { env });
  const blob = (content) => git(["hash-object", "-w", "--stdin"], { input: content, stdio: ["pipe", "pipe", "inherit"] });
  const entries = [...files].map(([path, content]) => (content === null ? `0 ${NO_BLOB}\t${path}\0` : `${REGULAR} ${blob(content)}\t${path}\0`)).join("");
  if (entries !== "") gitExec(["update-index", "-z", "--index-info"], { env, input: entries, stdio: ["pipe", "pipe", "inherit"] });
  return changedEntries(gitExec(["diff", "--cached", "--raw", "-z", "--no-renames", release], { env }));
}

/** Stages what `edits` make of `release` with every refusal applied: `pushEdits`, then the mode rules over what was staged. */
function stagedEdits(index, release, edits) {
  const result = pushEdits({ edits, read: textIn(release), typeAt: typeIn(release) });
  const checked = withModeRefusals(result, stage(index, release, result.files));
  const staged = stage(index, release, checked.files).map(({ path }) => path).sort();
  const expected = [...checked.files.keys()].sort();
  if (JSON.stringify(staged) !== JSON.stringify(expected)) throw new Error(`the agent's commit would change ${staged.join(", ")}, not only ${expected.join(", ")}; nothing was pushed`);
  return checked;
}

/** Commits the index at `index` on `release` as the agent's commit, an empty one included, leaving HEAD detached at it. */
function commit(index, release, subject) {
  git(["update-ref", "--no-deref", "HEAD", release]);
  gitExec(["commit", "--quiet", "--allow-empty", "--no-verify", "-m", subject], { env: { ...process.env, GIT_INDEX_FILE: index } });
  if (git(["rev-parse", "HEAD^"]) !== release) throw new Error("the agent's commit is not on the Release commit; nothing was pushed");
}

/**
 * Pushes the agent's commit with the lease on `head`; false when the lease failed. Its error leaves out the command line,
 * which holds the remote: RELEASE_PREP_REMOTE may be a URL with a token in it (git's own output shows it without).
 */
function push(head) {
  try {
    gitExec(["push", leaseFlag(head), remote(), PUSH_REFSPEC], { stdio: ["ignore", "inherit", "pipe"], env: { ...process.env, LC_ALL: "C" } });
    return true;
  } catch (error) {
    process.stderr.write(error.stderr ?? "");
    if (leaseRejected(error.stderr ?? "")) return false;
    throw new Error(`git push of ${RELEASE_BRANCH} failed with exit code ${error.status}`);
  }
}

/** Edits the `open` status comment to `body`, or creates one on pull request `number` with none open; nothing when it already says `body`. */
function writeStatusComment(outDir, number, open, body) {
  if (open?.body === body) return notice("release prep: the status comment already says this");
  const file = join(outDir, "status-comment.json");
  writeFileSync(file, JSON.stringify({ body }));
  if (open === null) return run("gh", ["api", "--method", "POST", `repos/{owner}/{repo}/issues/${number}/comments`, "--input", file]);
  if (!Number.isSafeInteger(open.id)) throw new Error(`the status comment's id is not a number: ${JSON.stringify(open.id)}`);
  return run("gh", ["api", "--method", "PATCH", `repos/{owner}/{repo}/issues/comments/${open.id}`, "--input", file]);
}

/** Whether HEAD, the commit this run made, is what the Release pull request's head already is (`unchangedPush`). */
function alreadyPushed(commits, subject) {
  const tree = (commit) => git(["rev-parse", `${commit}^{tree}`]);
  return unchangedPush({ ...commits, headTree: tree(commits.head), headSubject: git(["log", "-1", "--format=%s", commits.head]), tree: tree("HEAD"), subject });
}

/**
 * Pushes HEAD with the lease on the Release pull request's head, unless that head is this commit already (a re-run or
 * a dispatch); false when the lease failed.
 */
function pushUnlessUnchanged(commits, subject) {
  if (!alreadyPushed(commits, subject)) return push(commits.head);
  notice("release prep: the Release pull request already holds this run's commit, so it was not pushed again");
  return true;
}

/** Whether `a` is `b` or an ancestor of it. */
const isAncestor = (a, b) => gitOk(["merge-base", "--is-ancestor", a, b]);

/**
 * The entries-checked marker a run of the agent job's `agent` kind records at `watermark` (`entriesChecked`, from the
 * markers the status comment `comments` holds), and `behind`, the plan step's count of the pull requests since it
 * (`behindShown`).
 */
function entriesCheck({ comments, agent }, watermark, stable) {
  const complete = agent.entriesComplete === "true";
  const checked = entriesChecked({ kind: agent.kind, watermark, agentWatermark: agent.watermark, previous: comments.markers?.body ?? null, stable, isAncestor, complete });
  return { checked, behind: behindShown(agent, watermark) };
}

/**
 * Keeps the edit set `stored` for the next run in <out-dir>/edits.json, then writes the status comment (`keptRunBody`
 * with `comment`, the entries check among it, marked as made for `pull`): the set first, so it is kept even when
 * writing the comment fails.
 */
function keepRun(outDir, { pull, comments }, stored, comment) {
  writeFileSync(join(outDir, "edits.json"), `${JSON.stringify(stored, null, 2)}\n`);
  writeStatusComment(outDir, pull.number, comments.open, keptRunBody({ ...comment, stored, previous: comments.open?.body ?? null, pull: pull.number }));
}

/**
 * Applies the agent's edit set to the Release commit, commits, pushes with the lease (unless the branch already holds
 * that commit), keeps the applied set and writes the status comment with the `recorded` watermark (recordedWatermark);
 * false, keeping nothing, when the lease failed. The entries line counts only at the Release commit's parent: a
 * recorded watermark behind it, kept for pull requests not fully checked, names no count and carries the marker.
 */
function pushEditSet(outDir, agentDir, { pull, commits, comments, stable, agent, recorded }) {
  const { edits, malformed } = readEditSet(agentFile(agentDir, "edits.json"));
  const status = agentFile(agentDir, "status.md");
  const subject = agentCommitSubject(commits.watermark);
  const scratch = mkdtempSync(join(tmpdir(), "release-prep-"));
  try {
    const result = stagedEdits(join(scratch, "index"), commits.release, edits);
    commit(join(scratch, "index"), commits.release, subject);
    if (!pushUnlessUnchanged(commits, subject)) return false;
    const { watermark, notes } = recorded;
    const entries = { ...entriesCheck({ comments, agent }, watermark, stable), entriesAt: watermark === commits.watermark ? watermark : null };
    keepRun(outDir, { pull, comments }, result.applied, { status, lines: needsYouLines({ ...result, malformed }), watermark, stable, moved: false, notes, ...entries });
    return true;
  } finally {
    rmSync(scratch, { recursive: true, force: true });
  }
}

/**
 * After a failed lease on `commits.head`: asks the remote that refused the push where the branch is now
 * (`movedHeadAfterLease`), and keeps what `movedRun` keeps against the Release commit there; nothing when the remote
 * shows no move.
 */
function leaseFailedRun(outDir, agentDir, { pull, commits, agent }) {
  notice(`release prep: ${RELEASE_BRANCH} moved since this run read it, so nothing was pushed`);
  const head = movedHeadAfterLease(remoteHeadLine(), commits.head);
  if (head === null) return notice(`release prep: the remote shows ${RELEASE_BRANCH} at no other commit than ${commits.head}, so no edit set is kept`);
  movedRun(outDir, agentDir, { pull: { ...pull, headRefOid: head }, comments: statusComments(gh, pull), agent });
}

/** Writes the status comment of a run that found a commit by someone else on top of the Release commit, and pushes nothing. */
function foreignRun(outDir, pull, comments) {
  writeStatusComment(outDir, pull.number, comments.open, foreignBody(comments.open?.body ?? null, comments.markers?.body ?? null, comments.markersPull));
  notice("release prep: a commit by someone else is on top of the Release commit, so nothing was pushed; the next rebuild runs it again");
}

/** Writes the status comment of a run that found a full pass due, for `reason`, and not asked for, and pushes nothing. */
function needsFullRun(outDir, pull, comments, reason) {
  writeStatusComment(outDir, pull.number, comments.open, needsFullBody(comments.open?.body ?? null, comments.markers?.body ?? null, comments.markersPull, reason));
  notice("release prep: a full pass is due, so nothing was pushed; run `gh workflow run release-prep.yml -f full=true`");
}

/**
 * What a run whose head moved keeps of the agent's edit set, checked against the Release commit the push step read now
 * (`movedEditSet`), with the watermark it records (`keptWatermark`, then `recordedWatermark`, which keeps the recorded
 * one when a pull request was not fully checked, with its `notes`); or why it keeps none. It fetches main first: the
 * moved head's Release commit may be built on a main newer than this checkout.
 */
function movedKeep(agentDir, { pull, comments, agent }) {
  fetchMain();
  const commits = headCommits({ git: (args) => git(args), gitOk, fetch: fetchHead }, pull.headRefOid);
  if (commits.kind === "foreign") return { none: "a commit by someone else is on top now" };
  const kept = movedEditSet({ text: agentFile(agentDir, "edits.json"), read: textIn(commits.release), typeAt: typeIn(commits.release), modeAt: modeIn(commits.release) });
  if (kept === null) return { none: "the agent's edit set was malformed" };
  const previous = readWatermark(comments.markers?.body ?? "");
  const checked = keptWatermark({ watermark: agent.watermark, current: commits.watermark, previous, isAncestor });
  if (checked.none !== undefined) return { none: checked.none };
  const { watermark, notes, none } = recordedWatermark({ watermark: checked.watermark, previous, prsComplete: agent.prsComplete, isAncestor });
  return none === undefined ? { kept, watermark, notes, current: commits.watermark } : { none };
}

/**
 * The run whose Release pull request `pull` has a head other than the one the agent job's plan read: it pushes nothing,
 * and for a kind that pushes an edit set keeps what `movedKeep` keeps of the agent's.
 */
function movedRun(outDir, agentDir, { pull, comments, agent }) {
  const moved = `release prep: the Release pull request's head is ${pull.headRefOid}, not ${agent.head || "none"} as the agent job read it, so nothing was pushed`;
  if (["foreign", "needs-full"].includes(agent.kind) || agentDir === undefined) return notice(`${moved}; the next run redoes the work`);
  agentRun(agent, agent.asked);
  const { none, kept, watermark, notes, current } = movedKeep(agentDir, { pull, comments, agent });
  if (none !== undefined) return notice(`${moved}; ${none}, so no edit set is kept and the next run redoes the work`);
  const stable = pushStable(agent.stable, () => npmStable(run));
  // The entries line counts only at the Release commit's parent now: a watermark behind it names no count.
  const entries = { ...entriesCheck({ comments, agent }, watermark, stable), entriesAt: watermark === current ? watermark : null };
  keepRun(outDir, { pull, comments }, kept.edits, { status: agentFile(agentDir, "status.md"), lines: kept.lines, watermark, stable, moved: true, notes, ...entries });
  notice(`${moved}; the agent's edit set is kept for the next run`);
}

function main(outDir, agentDir) {
  const agent = { ...agentInputs(process.env), asked: askedPasses(process.env) };
  process.chdir(git(["rev-parse", "--show-toplevel"]));
  const pull = openReleasePull(gh);
  if (pull === null) return notice("release prep: no Release pull request is open, so nothing to push");
  const refusal = plannedPullRefusal(agent.pull, pull.number);
  if (refusal !== null) return notice(refusal);
  const comments = statusComments(gh, pull);
  mkdirSync(outDir, { recursive: true });
  if (movedSinceAgent(agent.head, pull.headRefOid)) return movedRun(outDir, agentDir, { pull, comments, agent });
  headRun(outDir, agentDir, { pull, comments, agent });
}

/** The run on the Release pull request `pull` whose head is the one the agent job's plan read. */
function headRun(outDir, agentDir, { pull, comments, agent }) {
  const commits = headCommits({ git: (args) => git(args), gitOk, fetch: fetchHead }, pull.headRefOid);
  if (commits.kind === "foreign") return foreignRun(outDir, pull, comments);
  const checked = agentRun(agent, agent.asked);
  sameWatermark(agent.watermark, commits.watermark);
  checkDueReason(checked.reason, { since: readWatermark(comments.markers?.body ?? ""), watermark: commits.watermark, isAncestor });
  if (checked.kind === "needs-full") return needsFullRun(outDir, pull, comments, checked.reason);
  if (agentDir === undefined) throw new Error("usage: node scripts/release/prep/push.mjs <out-dir> <agent-dir>");
  const recorded = recordedWatermark({ watermark: commits.watermark, previous: readWatermark(comments.markers?.body ?? ""), prsComplete: agent.prsComplete, isAncestor });
  if (recorded.none !== undefined) throw new Error(`release prep: ${recorded.none}; nothing was pushed`);
  if (!pushEditSet(outDir, agentDir, { pull, commits, comments, stable: pushStable(agent.stable, () => npmStable(run)), agent, recorded })) leaseFailedRun(outDir, agentDir, { pull, commits, agent });
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const [outDir, agentDir] = process.argv.slice(2);
  if (outDir === undefined) throw new Error("usage: node scripts/release/prep/push.mjs <out-dir> <agent-dir>");
  main(resolve(outDir), agentDir === undefined ? undefined : resolve(agentDir));
}
/* v8 ignore stop */
