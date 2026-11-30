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
// Nothing is pushed, and the step exits 0, when no Release pull request is open; when its head is not the one the
// agent job's plan read (RELEASE_PREP_AGENT_HEAD, unset in a local run, which skips that check); when a commit by
// someone else is on top of the Release commit (the status comment then says so); and when the lease fails because
// the branch moved during the run (a rebuild, or a person's push): the next run redoes the work.
//
// When the branch already holds the commit this run makes (the same tree and subject on the same Release commit), it
// is not pushed again, and the status comment is edited only when its text changed. The status comment's digest covers
// the applied edit set and the agent's status.md (runDigest), the two files the workflow keeps for the next run.
//
// Git commits as whoever is configured: the workflow sets the app bot's identity. RELEASE_PREP_REMOTE is the remote
// name or URL to push to (default origin). RELEASE_PREP_AGENT_STABLE is the stable version the agent job's plan read,
// which the status comment records; on GitHub Actions it and RELEASE_PREP_AGENT_HEAD must be set (npm's `latest` is
// read only in a local run). It writes the applied edit set to <out-dir>/edits.json for the workflow to
// keep. gh and npm must be available.
//
//   node scripts/release/prep/push.mjs <out-dir> <agent-dir>
import { execFileSync } from "node:child_process";
import { lstatSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { applyEdits, editPath, runDigest } from "./edits.mjs";
import { headCommits, npmStable, openReleasePull, statusComments } from "./release-pull.mjs";
import { agentCommitSubject, packageJsonRefusal, prepPathRefusal, readDigest, readPushLinesMark, readStableMark, readWatermark, RELEASE_BRANCH, shown, withDigest, withPushLinesMark, withStableMark, withWatermark } from "./rules.mjs";

/** The one ref the push step writes: the Release branch, set to the agent's commit. */
export const PUSH_REFSPEC = `HEAD:refs/heads/${RELEASE_BRANCH}`;

/** The push's lease: the Release branch must still be at `head`, the full sha the push step read. */
export function leaseFlag(head) {
  if (!/^[0-9a-f]{40}$/u.test(head)) throw new Error(`the lease needs the full sha of the head the push step read, not ${JSON.stringify(head)}`);
  return `--force-with-lease=${RELEASE_BRANCH}:${head}`;
}

/** The status comment's first line (docs/release.md, "Release pull request"). */
export const HAND_EDIT_NOTE = "Edits made by hand on this pull request are replaced at the next rebuild; make lasting changes through a pull request to `main`.";

/** The checks of each edit shape, by its keys in order: `{ lead }`, `{ path, old, new }`, `{ path, create }` and `{ path, delete: true }`. */
const SHAPES = new Map([
  ["lead", (edit) => typeof edit.lead === "string"],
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

/** `result` less every file, applied edit and stale edit at a path in its `refused`. */
function withoutRefused({ files, applied, stale, refused }) {
  const kept = (edit) => !refused.has(editPath(edit));
  return { files: new Map([...files].filter(([path]) => !refused.has(path))), applied: applied.filter(kept), stale: stale.filter(kept), refused };
}

/**
 * What the push step makes of the agent's `edits` (each of a known shape) on the Release commit, whose files `read`
 * gives (null where absent) and whose object types `typeAt` gives. A path release prep does not edit, or that cannot be
 * a regular file there, is refused before anything is read; the rest are applied with `applyEdits`; then a package.json
 * changed beyond its keywords and repository is refused. Every edit to a refused path is dropped. Returns the `files`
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

/**
 * The status comment of a run that pushed: the hand-edit note, the agent's `status` (untrusted: made inert), the push
 * step's own section with its `lines`, and the markers naming the `watermark` the run checked through, the `stable`
 * version it saw, the `digest` of the edit set it pushed and the lines (for the next run to carry). It stays within
 * BODY_LIMIT: a longer status is cut, and the push step's section says so (that line is not kept for the next run).
 */
export function statusBody({ status, lines, watermark, stable, digest }) {
  const text = agentStatus(status);
  const kept = within([...new Set(lines.map(inertLine))], LINES_LIMIT);
  const render = (model, shown) => {
    const body = withDigest(withStableMark(withWatermark(withNeedsYou(`${HAND_EDIT_NOTE}\n\n${model}`, shown).trimEnd(), watermark), stable), digest);
    return kept.length === 0 ? body : withPushLinesMark(body, Buffer.from(JSON.stringify(kept)).toString("base64url"));
  };
  const whole = render(text, kept);
  if (whole.length <= BODY_LIMIT) return whole;
  const notes = [...kept, `- The status the agent wrote was longer than ${BODY_LIMIT} characters, so it was cut`];
  return render(cut(text, BODY_LIMIT - render("", notes).length - 16), notes);
}

const FOREIGN = "- A commit by someone else is on top of the Release commit, so release prep pushed nothing; it runs again at the next rebuild";

/**
 * The status comment when a commit by someone else is on top of the Release commit: the `open` status comment's body
 * with a line saying so in the push step's section, its markers as they were; with none open, a new comment carrying
 * the markers of `previous` (the last merged Release pull request's status comment, or null), so the next run reads
 * what it would have.
 */
export function foreignBody(open, previous) {
  if (open !== null) return withNeedsYou(open, [FOREIGN]);
  let body = `${HAND_EDIT_NOTE}\n\n${PUSH_HEADING}\n\n${FOREIGN}`;
  if (previous === null) return body;
  for (const [read, write] of [[readWatermark, withWatermark], [readStableMark, withStableMark], [readDigest, withDigest]]) {
    const value = read(previous);
    if (value !== null) body = write(body, value);
  }
  return body;
}

/**
 * Whether the Release pull request's `head`, as the push step reads it, is not the one the agent job's plan read
 * (`agentHead`, RELEASE_PREP_AGENT_HEAD; empty when that plan found no Release pull request): the agent's edit set is
 * then for another branch, and the run pushes nothing. A local run leaves it unset (undefined), which skips the check.
 */
export const movedSinceAgent = (agentHead, head) => agentHead !== undefined && agentHead !== head;

/**
 * The agent job's plan outputs the push step takes from `env`: `head` (RELEASE_PREP_AGENT_HEAD) and `stable`
 * (RELEASE_PREP_AGENT_STABLE). On GitHub Actions both must be set, so a workflow that forgets one fails closed; a local
 * run may leave them unset (undefined).
 */
export function agentInputs(env) {
  const { RELEASE_PREP_AGENT_HEAD: head, RELEASE_PREP_AGENT_STABLE: stable } = env;
  if (env.GITHUB_ACTIONS === "true") {
    const missing = Object.entries({ RELEASE_PREP_AGENT_HEAD: head, RELEASE_PREP_AGENT_STABLE: stable }).find(([, value]) => value === undefined);
    if (missing !== undefined) throw new Error(`${missing[0]} must be set from the agent job's plan outputs on GitHub Actions`);
  }
  return { head, stable };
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

/** A reader of the type of the object at a path in `commit`'s tree: "blob", "tree" or "commit", null where there is none. */
const typeIn = (commit) => (path) => (gitOk(["cat-file", "-e", `${commit}:${path}`]) ? git(["cat-file", "-t", `${commit}:${path}`]) : null);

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
 * Pushes HEAD with the lease on the Release pull request's head, unless that head is this commit already (a re-run on
 * `release: edited` or a dispatch); false when the lease failed.
 */
function pushUnlessUnchanged(commits, subject) {
  if (!alreadyPushed(commits, subject)) return push(commits.head);
  notice("release prep: the Release pull request already holds this run's commit, so it was not pushed again");
  return true;
}

/**
 * Applies the agent's edit set to the Release commit, commits, pushes with the lease (unless the branch already holds
 * that commit), keeps the applied set and writes the status comment.
 */
function pushEditSet(outDir, agentDir, { pull, commits, comments, agentStable }) {
  const { edits, malformed } = readEditSet(agentFile(agentDir, "edits.json"));
  const status = agentFile(agentDir, "status.md");
  const stable = pushStable(agentStable, () => npmStable(run));
  const subject = agentCommitSubject(commits.watermark);
  const scratch = mkdtempSync(join(tmpdir(), "release-prep-"));
  try {
    const result = stagedEdits(join(scratch, "index"), commits.release, edits);
    commit(join(scratch, "index"), commits.release, subject);
    const digest = runDigest({ edits: result.applied, status });
    const lines = carriedLines({ lines: needsYouLines({ ...result, malformed }), previous: comments.open?.body ?? null, digest });
    const body = statusBody({ status, lines, watermark: commits.watermark, stable, digest });
    if (!pushUnlessUnchanged(commits, subject)) return notice(`release prep: ${RELEASE_BRANCH} moved since this run read it, so nothing was pushed; the next run redoes the work`);
    writeFileSync(join(outDir, "edits.json"), `${JSON.stringify(result.applied, null, 2)}\n`);
    writeStatusComment(outDir, pull.number, comments.open, body);
  } finally {
    rmSync(scratch, { recursive: true, force: true });
  }
}

/** Writes the status comment of a run that found a commit by someone else on top of the Release commit, and pushes nothing. */
function foreignRun(outDir, pull, comments) {
  writeStatusComment(outDir, pull.number, comments.open, foreignBody(comments.open?.body ?? null, comments.markers?.body ?? null));
  notice("release prep: a commit by someone else is on top of the Release commit, so nothing was pushed; the next rebuild runs it again");
}

/** Whether the Release pull request `pull`'s head moved since the agent job's plan read it (`agentHead`), saying so in the log. */
function staleAgentRun(pull, agentHead) {
  if (!movedSinceAgent(agentHead, pull.headRefOid)) return false;
  notice(`release prep: the Release pull request's head is ${pull.headRefOid}, not ${agentHead || "none"} as the agent job read it, so nothing was pushed; the next run redoes the work`);
  return true;
}

function main(outDir, agentDir) {
  const agent = agentInputs(process.env);
  process.chdir(git(["rev-parse", "--show-toplevel"]));
  const pull = openReleasePull(gh);
  if (pull === null) return notice("release prep: no Release pull request is open, so nothing to push");
  if (staleAgentRun(pull, agent.head)) return;
  const commits = headCommits({ git: (args) => git(args), gitOk, fetch: fetchHead }, pull.headRefOid);
  const comments = statusComments(gh, pull);
  mkdirSync(outDir, { recursive: true });
  if (commits.kind === "foreign") return foreignRun(outDir, pull, comments);
  if (agentDir === undefined) throw new Error("usage: node scripts/release/prep/push.mjs <out-dir> <agent-dir>");
  pushEditSet(outDir, agentDir, { pull, commits, comments, agentStable: agent.stable });
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const [outDir, agentDir] = process.argv.slice(2);
  if (outDir === undefined) throw new Error("usage: node scripts/release/prep/push.mjs <out-dir> <agent-dir>");
  main(resolve(outDir), agentDir === undefined ? undefined : resolve(agentDir));
}
/* v8 ignore stop */
