#!/usr/bin/env node
// The plan step of a release-prep run (docs/release.md, "Release pull request"), in the agent job, which holds no write
// token. It reads the open Release pull request, the status comment the app's bot keeps on it, the previous run's edit
// set and the stable release, decides what kind of run this is, and checks the Release commit out detached with the
// previous edit set applied to the work tree, so the model starts from the agent's last commit made again. It writes
// <out-dir>/plan.json, which the model step reads, and the GitHub outputs `kind`, `pull` (the Release pull request's
// number, which the push step checks is still the open one), `head`, `release`, `stable`, `watermark`, `reason` (why a
// full pass is due: `no-previous` or `no-watermark`) and `entries-behind` (on a run that keeps an edit set, the
// relevant pull requests merged since the status comment's entries-checked marker, which the push step shows),
// `entries-total` (on a model run, how many entries since the stable release the work tree holds, entriesTotal, which
// the export step checks the findings against) and `prs` (plan.json's `prs`, the relevant pull requests merged since
// the watermark, comma-separated, which the export step checks the findings against), each empty when there is none.
// plan.json's `stableMoved` says the stable release moved since the last run, so the model checks the lead again. For a
// model run ("incremental", "entries" or "full") it also writes what the model would otherwise fetch, since the model
// runs no git, gh or npm (context.mjs): <out-dir>/context/ holds commits.md (every commit on main since the stable
// release), shipping-prs.md, diffs/<sha>.diff for each of those commits, prs/<n>.json for the pull requests the run
// checks (every one since stable on a full pass or an entries run), overlap/<n>.md for each pull request in `prs`,
// found by its commit on main's first parent (the entries since stable whose pull requests changed a file it changed
// later, no Markdown or lockfile, docs and tests only when they ship, which it may have made false) and unmatched.md
// (the bullets since stable tied to no pull request), entries.md (the entries since stable, numbered: entryList, which
// the baseline copies), copies.json (the entries with copies, which the notes check holds the same: copyGroups),
// checklist.md, npm.json (core's and each pack's dist-tags, keywords, repository and readme; null for a package npm
// says it does not have, while any other npm failure stops the step, npmViewResult) and release-changes.md; and, when
// RELEASE_PREP_STABLE_TREE names a folder, it checks the stable release's tag out there (a detached worktree).
// plan.json's `paths` name the work tree, the run's folder, the stable tree and the trusted copy the model runs scripts
// from (RELEASE_PREP_TRUSTED; the work tree when it is unset). The push job never reads this plan: push.mjs reads the
// Release pull request itself, pushes nothing when its head is not this plan's `head` (it then keeps the edit set for
// the next run), records this plan's `stable` (RELEASE_PREP_AGENT_STABLE), so a promotion during the run is still seen
// as one at the next run, and checks this plan's `kind`, `reason` and `watermark` (RELEASE_PREP_AGENT_KIND, _REASON and
// _WATERMARK) against what it read.
//
// Kinds (rules.mjs, planKind): "skip" (no open Release pull request); "foreign" (a commit by someone else is on top of
// the Release commit; the push step says so in the status comment); "needs-full" (a full pass is due, with no previous
// edit set or watermark to start from, and was not asked for: the push step pushes nothing and the status comment names
// the command); "reproduce" (nothing relevant merged since the last run, no previous edit stale, the stable release
// unchanged, no fresh start after a merge and no version to promote: the previous edit set is the output, without a
// model call); "incremental" (otherwise); "entries" (workflow_dispatch's `entries`, with a previous edit set: an
// incremental run that also checks every entry since the stable release, before the Release pull request is merged);
// and "full" (workflow_dispatch's `full`, which wins over `entries`: a full pass runs only by hand).
//
// RELEASE_PREP_PREVIOUS and RELEASE_PREP_PREVIOUS_STATUS name the previous run's edit set and status.md as the workflow
// downloaded them (absent or unreadable: none). Neither is used unless the digest of both is the status comment's: then
// the edit set is applied and the status is copied to <out-dir>/previous-status.md, which the model and export.mjs
// read. Nor is either used when the status comment's set was made for another Release pull request, one that merged
// (runStart): the run then starts afresh from an empty set, already on main, and the model writes the new lead. An edit
// of a path release prep does not edit, or one the work tree cannot take (a symbolic link on the way, an ancestor that
// is not a directory), is dropped rather than stopping the run, and plan.json's `refusedPrevious` names each, for the
// status to report. A full pass (RELEASE_PREP_FULL) reads no previous edit set or status at all. RELEASE_PREP_FULL=true
// asks for a full pass (workflow_dispatch's `full`), RELEASE_PREP_ENTRIES=true for an entries run (workflow_dispatch's
// `entries`), and RELEASE_PREP_PROMOTE names a version being promoted whose lead the model checks too
// (workflow_dispatch's `promote`; plan.json's `promote`). RELEASE_PREP_SINCE, a commit sha on main, is for a run by
// hand only (refused on Actions, and with RELEASE_PREP_FULL): the run reads no status comment, takes it as the
// watermark of the last run and the stable release as unmoved, and starts fresh from an empty edit set (localSince). It needs the history of main back to the last watermark (no
// shallow clone), origin/main and the core tags fetched, and gh and npm.
//
//   node scripts/release/prep/plan.mjs <out-dir>
import { execFileSync } from "node:child_process";
import { appendFileSync, existsSync, lstatSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { applyEdits, editPath, runDigest } from "./edits.mjs";
import { headCommits, mergedSince, npmStable, openReleasePull, statusComments } from "./release-pull.mjs";
import { carriedEntriesMark, planKind, prepPathRefusal, readDigest, readPullMark, readStableMark, readWatermark, relevantPullRequests, shown } from "./rules.mjs";
import { releasePrepTask } from "./task-file.mjs";
import { BEFORE_MERGING } from "./before-merging.mjs";
import { capped, commitList, copyGroups, entryList, firstParentCommits, overlapContext, prContext, shippingLines } from "./context.mjs";

/**
 * The previous run's `{ edits, status }` from the text of the two files the workflow downloaded (null: none), when the
 * edit set is a JSON array and the digest of both is `digest`, the status comment's; else null, and a full pass is due.
 * A `full` pass reads neither: it starts from the Release commit alone.
 */
export function previousRun({ edits: text, status, digest, full = false }) {
  if (full) return null;
  const edits = jsonArray(text);
  return edits !== null && status !== null && runDigest({ edits, status }) === digest ? { edits, status } : null;
}

/**
 * What a run starts from (`{ previous, status, fresh }`), from the status comment `body` it reads its markers from
 * (null: none) on Release pull request `bodyPull`, the open Release pull request `openPull`, and the text of the two
 * files the workflow downloaded (`previousRun`). The comment's pull request marker (readPullMark; none: `bodyPull`, the
 * comment's own) names the pull request its digest's edit set was made for. When that is not the open one, the set is
 * the merged one's, already on main, which applying again would add a second time (a pure insertion never goes stale,
 * nor a lead made against none, which would lead the new section with the merged one's): the run starts `fresh` from an
 * empty edit set, verified, and no previous status, keeping the comment's watermark, stable mark and entries-checked
 * marker. A full pass reads none of it.
 */
export function runStart({ body, bodyPull, openPull, edits, status, full }) {
  if (!full && body !== null && (readPullMark(body) ?? bodyPull) !== openPull) return { previous: [], status: null, fresh: true };
  const verified = previousRun({ edits, status, digest: readDigest(body ?? ""), full });
  return { previous: verified?.edits ?? null, status: verified?.status ?? null, fresh: false };
}

/**
 * The commit a run by hand starts an incremental pass from (RELEASE_PREP_SINCE, `since`; "" for none: null), read in
 * place of the status comment's watermark: with it the plan step reads no status comment and starts `fresh`, from an
 * empty edit set and no previous status, as after a Release pull request merged (docs/release.md, "Run release prep
 * locally"). It throws on Actions (`actions`), where only the status comment's watermark counts; with a `full` pass,
 * which reads no watermark; and unless `since` is a full commit sha on the way to `watermark` (`isAncestor(a, b)`).
 */
export function localSince({ since, actions, full, watermark, isAncestor }) {
  if (since === "") return null;
  if (actions) throw new Error("RELEASE_PREP_SINCE is for a run by hand: on Actions a run starts from the status comment's watermark");
  if (full) throw new Error("RELEASE_PREP_SINCE starts an incremental run, and RELEASE_PREP_FULL a full pass, which reads no watermark: set one");
  if (!/^[0-9a-f]{40}$/u.test(since) || !isAncestor(since, watermark)) {
    throw new Error(`RELEASE_PREP_SINCE is not a full commit sha on the way to the watermark ${watermark}: ${JSON.stringify(since)}`);
  }
  return since;
}

/** The JSON array `text` holds, or null when it holds none (null text included). */
function jsonArray(text) {
  try {
    const value = JSON.parse(text ?? "");
    return Array.isArray(value) ? value : null;
  } catch {
    return null;
  }
}

/**
 * What a run does, from what the CLI gathered: the Release pull request's `commits` (`releaseCommits`, null with none
 * open), the `since` watermark and `lastStable` version the status comment recorded (null without), npm's `stable`,
 * whether a `full` pass or an `entries` check was asked for, the `previous` edit set (null: none) and its
 * `previousDigest`, the pull requests `merged` on main since the watermark (each with its commit on main's first
 * parent, head branch and changed files), the previous edits `stale` on the Release commit, whether the run starts
 * `fresh` after a Release pull request merged (runStart), the version a dispatch asks to `promote` ("" for none) and
 * `shipped(sha)`, whether a commit on main is in the stable release already. A pull request `shipped` says so of is
 * left out of `prs` on every kind of run: it shipped, so it is out of what the run checks since stable, and the plan
 * step finds no commit of it since stable to give its agent context (overlapContext), which would leave it never fully
 * checked and the watermark kept behind it for good once a promotion moved the stable release past that watermark.
 * A `since` of null (none recorded, or not an ancestor of the watermark) counts as no previous edit set: the merges
 * since the last run are unknown, so a full pass is due. `reason` says why one is due ("needs-full" only):
 * "no-previous" with no previous edit set, else "no-watermark". `prCommits` names the commit on main of each pull
 * request in `prs`, by its number.
 */
export function planRun({ commits, since, lastStable, stable, full, entries = false, previous, previousDigest, merged, stale, fresh = false, promote = "", shipped = () => false }) {
  if (commits === null) return { kind: "skip", reason: "" };
  if (commits.kind === "foreign") return { kind: "foreign", head: commits.head, reason: "" };
  const relevant = relevantPullRequests(merged).filter(({ sha }) => !shipped(sha));
  const prs = relevant.map(({ number }) => number);
  const stableMoved = lastStable !== stable;
  const kind = planKind({ full, entries, previous: previous !== null && since !== null, stableMoved, prs, stale, fresh, promote });
  const { head, release, watermark } = commits;
  const reason = dueReason(kind, previous);
  const prCommits = Object.fromEntries(relevant.map(({ number, sha }) => [number, sha]));
  return { kind, reason, since: since ?? "", watermark, head, release, prs, prCommits, stable, stableMoved, stale, previousDigest: previous === null ? "" : previousDigest };
}

/** Why a full pass is due on a run of `kind` (planRun): none unless it is "needs-full". */
const dueReason = (kind, previous) => (kind !== "needs-full" ? "" : previous === null ? "no-previous" : "no-watermark");

/** The kinds of run that keep an edit set, whose push writes the entries line. */
const KEEPING = ["reproduce", "incremental", "entries", "full"];

/**
 * The plan's `entries-behind` output: on a run of `kind` that keeps an edit set, with an entries-checked marker
 * `checked` that still counts (null: none, `carriedEntriesMark`), the number of relevant pull requests merged since it,
 * which `count()` reads; else empty, counting nothing. A full pass or an entries run counts too: one that left an entry
 * not checked carries the marker. The push step shows the count as it comes. A count that fails is empty, after
 * `warn(message)`: the push step then names none, and a failed read never stops the run.
 */
export function entriesBehind({ kind, checked, count, warn }) {
  if (checked === null || !KEEPING.includes(kind)) return "";
  try {
    return String(count());
  } catch (error) {
    warn(`release prep: could not count the pull requests merged since the last check of every entry (${error.message}), so the status comment names no count`);
    return "";
  }
}

/** `path`'s leading paths, shortest first, `path` itself last: `a`, `a/b` and `a/b/c.md` for `a/b/c.md`. */
const leadingPaths = (path) => path.split("/").map((_, index, segments) => segments.slice(0, index + 1).join("/"));

/**
 * The first of `path`'s leading paths, `path` itself included, that `lstat` (null where nothing is) finds a symbolic
 * link, or undefined: a previous edit written there would land outside the path it names.
 */
export const linkOnTheWay = (path, lstat) => leadingPaths(path).find((leading) => lstat(leading)?.isSymbolicLink() === true);

/**
 * Why a previous edit of `path`, a path release prep edits, cannot be written in the work tree, which `lstat` reads
 * (null where nothing is), or null: a symbolic link on the way, an ancestor that is not a directory, or a path that is
 * there but is not a regular file.
 */
function workTreeRefusal(path, lstat) {
  const link = linkOnTheWay(path, lstat);
  if (link !== undefined) return `\`${shown(path)}\` is reached through the symbolic link \`${shown(link)}\`: release prep edits only regular files`;
  const blocked = leadingPaths(path).slice(0, -1).find((leading) => lstat(leading)?.isDirectory() === false);
  if (blocked !== undefined) return `\`${shown(path)}\` is under \`${shown(blocked)}\`, which is not a directory in the work tree`;
  return lstat(path)?.isFile() === false ? `\`${shown(path)}\` is not a regular file in the work tree` : null;
}

/**
 * The previous run's `edits` split into those the plan applies (`kept`, in order) and those it drops (`refused`, one `{
 * path, reason }` per path): an edit of a path the task file `task` does not let release prep edit, or one the work tree, which `lstat` reads,
 * cannot take (`workTreeRefusal`). It drops them rather than stopping, so a previous set never blocks a run, a full
 * pass included. An edit of no known shape is kept: applyEdits finds it stale.
 */
export function previousRefusals(edits, lstat, task = releasePrepTask()) {
  const reasons = new Map();
  for (const path of new Set(edits.map(editPath))) {
    const reason = path === undefined ? null : (prepPathRefusal(path, task) ?? workTreeRefusal(path, lstat));
    if (reason !== null) reasons.set(path, reason);
  }
  return { kept: edits.filter((edit) => !reasons.has(editPath(edit))), refused: [...reasons].map(([path, reason]) => ({ path, reason })) };
}

/** The error code a failed `npm view --json` printed on stdout (`{ "error": { "code" } }`), or null. */
function jsonErrorCode(stdout) {
  try {
    return JSON.parse(stdout)?.error?.code ?? null;
  } catch {
    return null;
  }
}

/**
 * Whether a failed `npm view`'s `stdout` and `stderr` say the package is not in the registry: an E404, as the code line
 * on stderr or the JSON error on stdout, or npm's older "is not in this registry". Nothing else is: a 5xx, a timeout or
 * a network error says nothing of whether the package is published.
 */
const notPublished = ({ stdout, stderr }) => /^npm (?:error|ERR!) code E404[ \t]*$/mu.test(stderr) || jsonErrorCode(stdout) === "E404" || /is not in (?:this|the npm) registry/u.test(stderr);

/** The first line of `text` that holds anything, trimmed and cut to 300 characters, or "no output". */
const firstLine = (text) => (text.split("\n").map((line) => line.trim()).find((line) => line !== "") ?? "no output").slice(0, 300);

/**
 * npm's view of package `name` (context/npm.json) from a run of `npm view <name> ... --json`: whether it `failed`, and
 * its `stdout` and `stderr`. Null only when npm says the package is not in the registry (`notPublished`: a pack not
 * published yet); any other failure, or output that is not JSON, throws naming the package, so the plan step stops and
 * the next run tries again rather than telling the model npm has nothing.
 */
export function npmViewResult(name, { failed, stdout, stderr }) {
  if (failed) {
    if (notPublished({ stdout, stderr })) return null;
    throw new Error(`npm view ${name} failed: ${firstLine(stderr)}`);
  }
  try {
    return JSON.parse(stdout);
  } catch (error) {
    throw new Error(`npm view ${name} printed no JSON: ${error.message}`);
  }
}

/* v8 ignore start: the CLI shell over planRun, exercised by running it against a throwaway repository. */
/** The most a file read from git may hold, in bytes. */
const READ_LIMIT = 256 * 1024 * 1024;
const output = (command, args) => execFileSync(command, args, { encoding: "utf8", stdio: ["ignore", "pipe", "inherit"], maxBuffer: READ_LIMIT });
const run = (command, args) => output(command, args).trim();
const git = (args) => run("git", args);
const gh = (args) => JSON.parse(run("gh", args));

/** Whether `git args` exits 0, its output discarded. */
function gitOk(args) {
  try {
    execFileSync("git", args, { stdio: "ignore" });
    return true;
  } catch {
    return false;
  }
}

/** A reader of the text of a file in `commit`, untrimmed, or null where the path is no file there. */
const textIn = (commit) => (path) => (gitOk(["cat-file", "-e", `${commit}:${path}`]) && git(["cat-file", "-t", `${commit}:${path}`]) === "blob" ? output("git", ["show", "--no-textconv", `${commit}:${path}`]) : null);

/** The text of the file at `path`, or null when it cannot be read. */
function readable(path) {
  try {
    return readFileSync(path, "utf8");
  } catch {
    return null;
  }
}

/** The status comment's watermark when it is on the way to `watermark`, else null (the run is then full). */
const usableSince = (since, watermark) => (since !== null && gitOk(["merge-base", "--is-ancestor", since, watermark]) ? since : null);

/** Writes `files` (path to text, null: deleted) into the work tree: the edits `previousRefusals` kept. */
function writeFiles(files) {
  for (const [path, content] of files) {
    if (content === null) rmSync(path, { force: true });
    else {
      mkdirSync(dirname(path), { recursive: true });
      writeFileSync(path, content);
    }
  }
}

/** `gh`, answering a call it was asked before from its first answer: the merges since the watermark and since the entries-checked marker overlap. */
function memoized(gh) {
  const said = new Map();
  return (args) => {
    const key = JSON.stringify(args);
    if (!said.has(key)) said.set(key, gh(args));
    return said.get(key);
  };
}

/** The text of the downloaded file the environment variable `name` names, or null with none. */
const downloaded = (name) => (process.env[name] ? readable(process.env[name]) : null);

/** `lstat` of a path in the work tree, null where nothing is. */
const workTreeStat = (path) => lstatSync(path, { throwIfNoEntry: false }) ?? null;

/**
 * What a run with an open Release pull request `pull` whose commits are `commits` starts from: the status comment's
 * `body` ("" with none), the watermark `since` (null: none usable), the previous run (`start`, runStart) and
 * `lastStable(stable)`, the stable release the last run saw. A run by hand from RELEASE_PREP_SINCE (`local`, localSince)
 * reads no status comment: it starts fresh from `local`, and takes the stable release as unmoved.
 */
function runOrigin(pull, commits, full, local) {
  if (local !== null) return { body: "", since: local, start: { previous: [], status: null, fresh: true }, lastStable: (stable) => stable };
  const { markers, markersPull } = statusComments(gh, pull);
  const body = markers?.body ?? "";
  const start = runStart({ body: markers?.body ?? null, bodyPull: markersPull, openPull: pull.number, edits: downloaded("RELEASE_PREP_PREVIOUS"), status: downloaded("RELEASE_PREP_PREVIOUS_STATUS"), full });
  return { body, since: usableSince(readWatermark(body), commits.watermark), start, lastStable: () => readStableMark(body) };
}

/**
 * The plan of a run with an open Release pull request `pull` whose commits are `commits`, with the version a dispatch
 * asks to `promote` ("" for none); checks the Release commit out with the previous edit set applied (runStart: an
 * empty one after a Release pull request merged), less the edits `previousRefusals` drops (plan.json's
 * `refusedPrevious`), and leaves the previous run's status in <out-dir>/previous-status.md when it was verified with
 * that edit set. A full pass starts from the Release commit alone: it reads no previous edit set or status.
 */
function releasePlan(outDir, pull, commits, promote) {
  const full = process.env.RELEASE_PREP_FULL === "true";
  const entries = process.env.RELEASE_PREP_ENTRIES === "true";
  const isAncestor = (a, b) => gitOk(["merge-base", "--is-ancestor", a, b]);
  const local = localSince({ since: process.env.RELEASE_PREP_SINCE ?? "", actions: process.env.GITHUB_ACTIONS === "true", full, watermark: commits.watermark, isAncestor });
  const { body, since, start, lastStable } = runOrigin(pull, commits, full, local);
  const { previous, fresh } = start;
  const previousDigest = fresh ? "" : readDigest(body);
  if (start.status !== null) writeFileSync(join(outDir, "previous-status.md"), start.status);
  git(["checkout", "--quiet", "--detach", commits.release]);
  const { kept, refused } = previousRefusals(previous ?? [], workTreeStat);
  const { files, stale } = applyEdits(textIn(commits.release), kept);
  writeFiles(files);
  const viewed = memoized(gh);
  const merged = since === null ? [] : mergedSince({ git, gh: viewed }, since, commits.watermark);
  const stable = npmStable(run);
  // In the stable release already: the commit is the stable tag's or an ancestor of it.
  const shipped = (sha) => gitOk(["merge-base", "--is-ancestor", sha, `refs/tags/v${stable}`]);
  const planned = planRun({ commits, since, lastStable: lastStable(stable), stable, full, entries, previous, previousDigest, merged, stale, fresh, promote, shipped });
  const checked = carriedEntriesMark(body, { stable, watermark: commits.watermark, isAncestor });
  const count = () => relevantPullRequests(mergedSince({ git, gh: viewed }, checked, commits.watermark)).length;
  const warn = (message) => console.log(process.env.GITHUB_ACTIONS === "true" ? `::warning::${message}` : message);
  return { ...planned, entriesBehind: entriesBehind({ kind: planned.kind, checked, count, warn }), refusedPrevious: refused, mergedTree: git(["rev-parse", `${commits.release}^{tree}`]) };
}

/** The most characters one commit's diff in context/diffs/ keeps. */
const DIFF_LIMIT = 400_000;

/** The pull request numbers shipping-prs.md names. */
const shippingNumbers = (lines) => lines.map((line) => Number(/^- #(\d+) /u.exec(line)[1]));

/** The first core release tag that has `sha`, or "" with none. */
const firstTag = (sha) => run("git", ["tag", "--contains", sha, "--list", "v*", "--sort=creatordate"]).split("\n")[0] ?? "";

/** How long one `npm view` may take, in milliseconds; past it, the plan step stops (npmViewResult). */
const NPM_VIEW_TIMEOUT = 120_000;

/** npm's view of `name` (dist-tags, keywords, repository, readme): null where npm has none, and a throw when npm could not say (npmViewResult). */
function npmView(name) {
  const args = ["view", name, "dist-tags", "keywords", "repository", "readme", "--json"];
  let stdout;
  try {
    // stderr is kept, not shown: an unpublished pack is an npm 404, which is expected, and npmViewResult tells it apart.
    stdout = execFileSync("npm", args, { encoding: "utf8", stdio: ["ignore", "pipe", "pipe"], maxBuffer: READ_LIMIT, timeout: NPM_VIEW_TIMEOUT });
  } catch (error) {
    // A timeout or a failure to start leaves stderr empty: its message says what happened.
    return npmViewResult(name, { failed: true, stdout: String(error.stdout ?? ""), stderr: String(error.stderr || error.message) });
  }
  return npmViewResult(name, { failed: false, stdout, stderr: "" });
}

/** The npm names of core and each pack. */
function packageNames() {
  const packs = readdirSync("packs", { withFileTypes: true }).filter((entry) => entry.isDirectory() && existsSync(join("packs", entry.name, "package.json")));
  return ["@neralabs/rerail", ...packs.map((entry) => JSON.parse(readFileSync(join("packs", entry.name, "package.json"), "utf8")).name)];
}

/**
 * Writes context/commits.md, shipping-prs.md and diffs/ for the commits on main since the stable release; returns those
 * commits (firstParentCommits, full shas, a rename's two paths listed) and shipping-prs.md's lines.
 */
function writeHistory(context, plan) {
  const commits = firstParentCommits(output("git", ["log", "--first-parent", "--no-renames", "--name-only", "--format=@%H%x09%s", `v${plan.stable}..${plan.watermark}`]));
  const fresh = new Set(plan.since === "" ? [] : run("git", ["rev-list", "--first-parent", `${plan.since}..${plan.watermark}`]).split("\n"));
  const short = commits.map((commit) => ({ ...commit, sha: commit.sha.slice(0, 10), full: commit.sha }));
  writeFileSync(join(context, "commits.md"), commitList(short.map((commit) => ({ ...commit, tag: firstTag(commit.full), fresh: fresh.has(commit.full) }))));
  for (const { sha, full } of short) {
    const message = output("git", ["log", "-1", "--format=%B", full]);
    writeFileSync(join(context, "diffs", `${sha}.diff`), capped(`${message}\n${output("git", ["diff", "--no-renames", `${full}^1`, full, "--"])}`, DIFF_LIMIT));
  }
  const lines = shippingLines(short);
  writeFileSync(join(context, "shipping-prs.md"), `# Pull requests merged since the stable release, and what each ships\n\n${lines.join("\n")}\n`);
  return { commits, lines };
}

/**
 * The changelogs whose bullets are the entries since the stable release, as overlapContext reads them: `text` in the
 * Release commit, where entries are matched, and `edited` in the work tree (the Release commit with the previous
 * edits), as agents read them. Core's down to the stable release, and each pack changelog the Release commit changed
 * (`releaseChanges`) down to the version npm's `latest` has for that pack (all of it with none).
 */
function sinceStable(plan, releaseChanges, npm) {
  const packs = releaseChanges.flatMap((path) => {
    const id = /^packs\/([^/]+)\/CHANGELOG\.md$/u.exec(path)?.[1];
    const manifest = id === undefined ? null : readable(join("packs", id, "package.json"));
    if (manifest === null) return [];
    const { name } = JSON.parse(manifest);
    return [{ path, pack: name, until: npm[name]?.["dist-tags"]?.latest ?? null }];
  });
  const released = textIn(plan.release);
  return [{ path: "CHANGELOG.md", pack: null, until: plan.stable }, ...packs].map((changelog) => ({ ...changelog, text: released(changelog.path) ?? "", edited: readable(changelog.path) ?? "" }));
}

/**
 * Writes context/overlap/<n>.md for each pull request in the plan's `prs`, found in `commits` by its commit on main's
 * first parent (the plan's `prCommits`, which named it a merge), and context/unmatched.md (overlapContext): the entries
 * since the stable release each may have made false, and the bullets tied to no pull request.
 */
function writeOverlap(context, plan, commits, changelogs) {
  const range = `v${plan.stable}..${plan.watermark}`;
  const entryLog = output("git", ["log", "--first-parent", "--reverse", "--name-status", "--find-renames", "--format=@%H%x09%s", range, "--", ".changelog", ".changeset"]);
  const { overlap, unmatched } = overlapContext({ entryLog, textAt: (sha, path) => textIn(sha)(path), commits, changelogs, prs: plan.prs.map((number) => ({ number, sha: plan.prCommits[number] })) });
  for (const { number, text } of overlap) writeFileSync(join(context, "overlap", `${number}.md`), text);
  writeFileSync(join(context, "unmatched.md"), unmatched);
}

/**
 * Writes <out-dir>/context/ for a model run (plan.mjs's header), the folders the skill writes into, and the stable
 * release's tree at `stableTree` when one is named; returns how many entries since the stable release the work tree
 * holds (entriesTotal: the lines of context/entries.md, entryList), plan.json's `entriesTotal`.
 */
function writeContext(outDir, plan, stableTree) {
  const context = join(outDir, "context");
  for (const folder of [join(context, "diffs"), join(context, "prs"), join(context, "overlap"), ...["findings", "edits", "undo", "stale"].map((name) => join(outDir, name))]) mkdirSync(folder, { recursive: true });
  const { commits, lines: shipping } = writeHistory(context, plan);
  for (const number of new Set([...(ENTRY_PASSES.has(plan.kind) ? shippingNumbers(shipping) : []), ...plan.prs])) {
    const pr = prContext(gh(["pr", "view", String(number), "--json", "number,title,body,files,mergeCommit"]));
    writeFileSync(join(context, "prs", `${number}.json`), `${JSON.stringify(pr, null, 2)}\n`);
  }
  writeFileSync(join(context, "checklist.md"), `# The Release pull request's "Before merging" checklist\n\n${BEFORE_MERGING.map((item) => `- ${item}`).join("\n")}\n`);
  const npm = Object.fromEntries(packageNames().map((name) => [name, npmView(name)]));
  writeFileSync(join(context, "npm.json"), `${JSON.stringify(npm, null, 2)}\n`);
  const releaseChanges = run("git", ["diff", "--name-only", "--no-renames", plan.watermark, plan.release, "--"]).split("\n");
  writeFileSync(join(context, "release-changes.md"), `# Files the Release commit changed on main\n\n${releaseChanges.map((path) => `- ${path}`).join("\n")}\n`);
  const changelogs = sinceStable(plan, releaseChanges, npm);
  writeOverlap(context, plan, commits, changelogs);
  const entries = entryList(changelogs);
  writeFileSync(join(context, "entries.md"), `# The entries since the stable release, numbered as the baseline lists them\n\n${entries.map((line) => `${line}\n`).join("")}`);
  writeFileSync(join(context, "copies.json"), `${JSON.stringify(copyGroups(changelogs), null, 2)}\n`);
  if (stableTree !== "") git(["worktree", "add", "--quiet", "--detach", stableTree, `v${plan.stable}`]);
  return entries.length;
}

/** Whether a run of `kind` starts the model. */
const MODEL_RUNS = new Set(["incremental", "entries", "full"]);

/** The kinds of run whose entry agents check every entry since the stable release, with every pull request's context. */
const ENTRY_PASSES = new Set(["entries", "full"]);

/** A folder an environment variable names, resolved, or `fallback` when it names none. */
const namedFolder = (name, fallback) => (process.env[name] ? resolve(process.env[name]) : fallback);

/** plan.json's `paths` for a run of `kind`: the stable tree is checked out only for a model run. */
const planPaths = (kind, outDir) => ({
  workspace: process.cwd(),
  out: outDir,
  stable: MODEL_RUNS.has(kind) ? namedFolder("RELEASE_PREP_STABLE_TREE", "") : "",
  trusted: namedFolder("RELEASE_PREP_TRUSTED", process.cwd()),
});

/** Writes `plan`'s outputs: to GITHUB_OUTPUT on Actions, else to stdout; a list, `prs`, comma-separated. */
function writeOutputs(plan) {
  const names = { kind: "kind", pull: "pull", head: "head", release: "release", stable: "stable", watermark: "watermark", reason: "reason", "entries-behind": "entriesBehind", "entries-total": "entriesTotal", prs: "prs" };
  const asOutput = (value) => (Array.isArray(value) ? value.join(",") : (value ?? ""));
  const outputs = Object.entries(names).map(([name, key]) => `${name}=${asOutput(plan[key])}\n`).join("");
  if (process.env.GITHUB_OUTPUT === undefined) process.stdout.write(outputs);
  else appendFileSync(process.env.GITHUB_OUTPUT, outputs);
}

/** The version RELEASE_PREP_PROMOTE names, or "" with none; anything but a version stops the run. */
function promoted() {
  const version = process.env.RELEASE_PREP_PROMOTE ?? "";
  if (version !== "" && !/^\d+\.\d+\.\d+$/u.test(version)) throw new Error(`RELEASE_PREP_PROMOTE is not a version: ${JSON.stringify(version)}`);
  return version;
}

function main(outDir) {
  process.chdir(git(["rev-parse", "--show-toplevel"]));
  const pull = openReleasePull(gh);
  const commits = pull === null ? null : headCommits({ git, gitOk, fetch: (head) => git(["fetch", "--quiet", "--no-tags", "origin", head]) }, pull.headRefOid);
  mkdirSync(outDir, { recursive: true });
  const promote = promoted();
  const planned = commits?.kind === "release" ? releasePlan(outDir, pull, commits, promote) : planRun({ commits });
  const plan = { ...planned, pull: pull?.number ?? "", promote, paths: planPaths(planned.kind, outDir) };
  if (MODEL_RUNS.has(plan.kind)) plan.entriesTotal = writeContext(outDir, plan, plan.paths.stable);
  writeFileSync(join(outDir, "plan.json"), `${JSON.stringify(plan, null, 2)}\n`);
  writeOutputs(plan);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const outDir = process.argv[2];
  if (outDir === undefined) throw new Error("usage: node scripts/release/prep/plan.mjs <out-dir>");
  main(resolve(outDir));
}
/* v8 ignore stop */
