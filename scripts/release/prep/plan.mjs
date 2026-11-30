#!/usr/bin/env node
// The plan step of a release-prep run (docs/release.md, "Release pull request"), in the agent job, which holds no write
// token. It reads the open Release pull request, the status comment the app's bot keeps on it, the previous run's edit
// set and the stable release, decides what kind of run this is, and checks the Release commit out detached with the
// previous edit set applied to the work tree, so the model starts from the agent's last commit made again.
// It writes <out-dir>/plan.json, which the model step and export.mjs read, and the GitHub outputs `kind`, `head`,
// `release` and `stable` (each empty when there is none). The push job never reads this plan: push.mjs reads the
// Release pull request itself, treats the run as stale when its head is not this plan's `head`, and records this
// plan's `stable` (RELEASE_PREP_AGENT_STABLE), so a promotion during the run still gets its full pass.
//
// Kinds: "skip" (no open Release pull request), "foreign" (a commit by someone else is on top of the Release commit;
// the push step says so in the status comment), "reproduce" (nothing relevant merged since the last run: the previous
// edit set is the output, without a model call), "incremental" and "full".
//
// RELEASE_PREP_PREVIOUS and RELEASE_PREP_PREVIOUS_STATUS name the previous run's edit set and status.md as the workflow
// downloaded them (absent or unreadable: none). Neither is used unless the digest of both is the status comment's: then
// the edit set is applied and the status is copied to <out-dir>/previous-status.md, which the model and export.mjs read.
// RELEASE_PREP_FULL=true asks for a full pass (workflow_dispatch's `full`). It needs the history of main back to the
// last watermark (no shallow clone), origin/main fetched, and gh and npm.
//
//   node scripts/release/prep/plan.mjs <out-dir>
import { execFileSync } from "node:child_process";
import { appendFileSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { applyEdits, runDigest } from "./edits.mjs";
import { headCommits, npmStable, openReleasePull, statusComments } from "./release-pull.mjs";
import { mergedPullRequests, planKind, prepPathRefusal, readDigest, readStableMark, readWatermark, relevantPullRequests } from "./rules.mjs";

/**
 * The previous run's `{ edits, status }` from the text of the two files the workflow downloaded (null: none), when the
 * edit set is a JSON array and the digest of both is `digest`, the status comment's; else null, and the run is a full
 * pass that reuses neither.
 */
export function previousRun({ edits: text, status, digest }) {
  const edits = jsonArray(text);
  return edits !== null && status !== null && runDigest({ edits, status }) === digest ? { edits, status } : null;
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
 * whether a `full` pass was asked for, the `previous` edit set (null: none) and its `previousDigest`, the pull requests
 * `merged` on main since the watermark (each with its head branch and changed files), and the previous edits `stale`
 * on the Release commit. A `since` of null (none recorded, or not an ancestor of the watermark) makes the run full.
 */
export function planRun({ commits, since, lastStable, stable, full, previous, previousDigest, merged, stale }) {
  if (commits === null) return { kind: "skip" };
  if (commits.kind === "foreign") return { kind: "foreign", head: commits.head };
  const prs = relevantPullRequests(merged).map(({ number }) => number);
  // Without a watermark to start from, the merges since the last run are unknown, so the run checks everything.
  const kind = planKind({ full: full || since === null, previous: previous !== null, stableMoved: lastStable !== stable, prs, stale });
  const { head, release, watermark } = commits;
  return { kind, since: since ?? "", watermark, head, release, prs, stable, stale, previousDigest: previous === null ? "" : previousDigest };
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

/** A pull request's head branch as `relevantPullRequests` reads it: a fork's is prefixed, so it is never the Release branch. */
function headBranch(number) {
  const { headRefName, isCrossRepository } = gh(["pr", "view", String(number), "--json", "headRefName,isCrossRepository"]);
  return isCrossRepository ? `fork:${headRefName}` : headRefName;
}

/** The pull requests merged on main from `since` (exclusive) through `watermark`, each with its head branch and changed files. */
function mergedSince(since, watermark) {
  if (since === null) return [];
  const log = git(["log", "--first-parent", "--format=%H%x09%s", `${since}..${watermark}`]);
  return mergedPullRequests(log).map((pr) => ({
    ...pr,
    head: headBranch(pr.number),
    // Against the first parent, not with diff-tree, which lists nothing for a merge commit.
    files: run("git", ["diff", "--name-only", "-z", "--no-renames", `${pr.sha}^1`, pr.sha, "--"]).split("\0").filter((path) => path !== ""),
  }));
}

/** The status comment's watermark when it is on the way to `watermark`, else null (the run is then full). */
const usableSince = (since, watermark) => (since !== null && gitOk(["merge-base", "--is-ancestor", since, watermark]) ? since : null);

/** Writes `files` (path to text, null: deleted) into the work tree. Each is a path release prep edits, as push.mjs applied it. */
function writeFiles(files) {
  for (const [path, content] of files) {
    const refusal = prepPathRefusal(path);
    if (refusal !== null) throw new Error(`the previous edit set changes a path release prep does not edit: ${refusal}`);
    if (content === null) rmSync(path, { force: true });
    else {
      mkdirSync(dirname(path), { recursive: true });
      writeFileSync(path, content);
    }
  }
}

/** The text of the downloaded file the environment variable `name` names, or null with none. */
const downloaded = (name) => (process.env[name] ? readable(process.env[name]) : null);

/**
 * The plan of a run with an open Release pull request `pull` whose commits are `commits`; checks the Release commit out
 * with the previous edit set applied, and leaves the previous run's status in <out-dir>/previous-status.md when it was
 * verified with that edit set.
 */
function releasePlan(outDir, pull, commits) {
  const { markers } = statusComments(gh, pull);
  const body = markers?.body ?? "";
  const since = usableSince(readWatermark(body), commits.watermark);
  const previousDigest = readDigest(body);
  const verified = previousRun({ edits: downloaded("RELEASE_PREP_PREVIOUS"), status: downloaded("RELEASE_PREP_PREVIOUS_STATUS"), digest: previousDigest });
  const previous = verified?.edits ?? null;
  if (verified !== null) writeFileSync(join(outDir, "previous-status.md"), verified.status);
  git(["checkout", "--quiet", "--detach", commits.release]);
  const { files, stale } = previous === null ? { files: new Map(), stale: [] } : applyEdits(textIn(commits.release), previous);
  writeFiles(files);
  const input = { commits, since, lastStable: readStableMark(body), stable: npmStable(run), full: process.env.RELEASE_PREP_FULL === "true", previous, previousDigest, merged: mergedSince(since, commits.watermark), stale };
  return { ...planRun(input), mergedTree: git(["rev-parse", `${commits.release}^{tree}`]) };
}

function main(outDir) {
  process.chdir(git(["rev-parse", "--show-toplevel"]));
  const pull = openReleasePull(gh);
  const commits = pull === null ? null : headCommits({ git, gitOk, fetch: (head) => git(["fetch", "--quiet", "--no-tags", "origin", head]) }, pull.headRefOid);
  mkdirSync(outDir, { recursive: true });
  const plan = commits?.kind === "release" ? releasePlan(outDir, pull, commits) : planRun({ commits });
  writeFileSync(join(outDir, "plan.json"), `${JSON.stringify(plan, null, 2)}\n`);
  const outputs = `kind=${plan.kind}\nhead=${plan.head ?? ""}\nrelease=${plan.release ?? ""}\nstable=${plan.stable ?? ""}\n`;
  if (process.env.GITHUB_OUTPUT !== undefined) appendFileSync(process.env.GITHUB_OUTPUT, outputs);
  else process.stdout.write(outputs);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const outDir = process.argv[2];
  if (outDir === undefined) throw new Error("usage: node scripts/release/prep/plan.mjs <out-dir>");
  main(resolve(outDir));
}
/* v8 ignore stop */
