#!/usr/bin/env node
// The plan step of a release-prep run (docs/release.md, "Release-prep pull request"): decides what the run checks and
// merges main into the prep branch, so the model step starts from a tree that already holds main's changes.
// It writes <out-dir>/plan.json, which the model step reads, and the GitHub outputs `kind`, `since`, `stable`,
// `base` and `prep` (the prep pull request it started from, or empty). The push job runs it again in its own checkout
// and gives push.mjs that plan.json, never the agent job's; the agent job's `base` and `prep` let push.mjs tell when
// the prep pull request changed between the jobs.
//
// Running the CLI switches the checkout to a local release-prep/main, and may leave a merge of main in progress (the
// push step's commit concludes it). It needs origin/main, origin/release-prep/main (when the prep pull request is
// open) and the history back to the watermark fetched: no shallow clone. gh and npm must be available.
// RELEASE_PREP_HEAD names the commit on main the run checks through and merges (default origin/main): the workflow
// passes the triggering commit to both its jobs, so they reach the same merged tree. It must be on origin/main.
//
//   node scripts/release/prep/plan.mjs <out-dir>
import { execFileSync } from "node:child_process";
import { appendFileSync, mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { mergedPullRequests, PREP_BRANCH, readStableMark, readWatermark, RELEASE_BRANCH, runKind } from "./rules.mjs";

/** Where the prep branch comes from: "merge" into the open prep pull request's branch, else "fresh" from main; null when skipped. */
const branchBase = (kind, startedFrom) => (kind === "skip" ? null : startedFrom?.state === "OPEN" ? "merge" : "fresh");

/**
 * What a run does, from what the CLI gathered: the watermark and last stable version the prep pull request recorded,
 * main's `head`, `log` (first-parent `%H\t%s` since the watermark), each merged pull request's head branch, whether a
 * full run was asked for, the npm `stable` version, and the `conflicts` the CLI's merge of main found (empty when it
 * did not merge). A merge conflict only matters to a run that has work, so a skipped run stays skipped. `startedFrom`
 * is the prep pull request the run read: an open one is merged into (`base` "merge"); a merged or closed one, or none,
 * starts a fresh branch from main (`base` "fresh"); a skipped run has no base. A head branch that is not this
 * repository's (a fork's) never counts as the prep or Release branch: the CLI passes it as `fork:<name>`.
 */
export function planRun({ watermark, head, log, heads, full, stable, lastStable, conflicts, startedFrom = null }) {
  const merged = mergedPullRequests(log).map(({ number }) => ({ number, head: heads.get(number) }));
  const prs = merged.filter((pr) => pr.head !== PREP_BRANCH && pr.head !== RELEASE_BRANCH).map((pr) => pr.number);
  // Without a recorded stable version the run cannot tell whether it moved, so it checks everything.
  const kind = runKind({ merged, full: full || watermark === null, stableMoved: lastStable !== stable });
  return { kind: kind !== "skip" && conflicts.length > 0 ? "conflict" : kind, since: watermark ?? "", prs, stable, conflicts: kind === "skip" ? [] : conflicts, base: branchBase(kind, startedFrom) };
}

/* v8 ignore start: the CLI shell over planRun, exercised by running it against the repository. */
const run = (command, args) => execFileSync(command, args, { encoding: "utf8", stdio: ["ignore", "pipe", "inherit"] }).trim();
const git = (...args) => run("git", args);
const gh = (...args) => JSON.parse(run("gh", args));

/** Whether `attempt` succeeds (a command that exits non-zero is false). */
function succeeds(attempt) {
  try {
    attempt();
    return true;
  } catch {
    return false;
  }
}

/** The prep pull request a run starts from: the open one, else the last merged one, else null. A fork's is never one. */
function startingPull() {
  const pulls = (state) => gh("pr", "list", "--head", PREP_BRANCH, "--state", state, "--limit", "20", "--json", "number,body,state,isCrossRepository").filter((pull) => !pull.isCrossRepository);
  return pulls("open")[0] ?? pulls("merged")[0] ?? null;
}

/** A pull request's head branch as `planRun` reads it: a fork's is prefixed, so it is never the prep or Release branch. */
function headBranch(number) {
  const { headRefName, isCrossRepository } = gh("pr", "view", String(number), "--json", "headRefName,isCrossRepository");
  return isCrossRepository ? `fork:${headRefName}` : headRefName;
}

/** The npm `latest` of core. */
function npmStable() {
  const { latest } = JSON.parse(run("npm", ["view", "@neralabs/rerail", "dist-tags", "--json"]));
  if (typeof latest !== "string" || latest === "") throw new Error("npm has no `latest` dist-tag for @neralabs/rerail");
  return latest;
}

/** The commit on main the run checks through: RELEASE_PREP_HEAD, which must be on origin/main, else origin/main. */
function mainHead() {
  const main = git("rev-parse", "refs/remotes/origin/main");
  const asked = process.env.RELEASE_PREP_HEAD;
  if (asked === undefined || asked === "") return main;
  const head = git("rev-parse", "--verify", `${asked}^{commit}`);
  if (!succeeds(() => git("merge-base", "--is-ancestor", head, main))) throw new Error(`RELEASE_PREP_HEAD ${asked} is not on origin/main`);
  return head;
}

/** What `planRun` takes, gathered from GitHub, npm and git. */
function gatherInput() {
  const pull = startingPull();
  const watermark = pull === null ? null : readWatermark(pull.body);
  const head = mainHead();
  const log = watermark === null ? "" : git("log", "--first-parent", "--format=%H%x09%s", `${watermark}..${head}`);
  const heads = new Map(mergedPullRequests(log).map(({ number }) => [number, headBranch(number)]));
  return {
    pull,
    input: {
      watermark,
      head,
      log,
      heads,
      full: process.env.RELEASE_PREP_FULL === "true",
      stable: npmStable(),
      lastStable: pull === null ? null : readStableMark(pull.body),
      conflicts: [],
      startedFrom: pull === null ? null : { number: pull.number, state: pull.state },
    },
  };
}

/**
 * Puts the checkout on a local prep branch holding main's `head`. "merge": the open prep pull request's branch with
 * `head` merged in; returns the files that conflict (the merge is then aborted), else none. "fresh": a new branch at
 * `head`; a leftover origin/release-prep/main is never overwritten.
 */
function mergeMain(base, head) {
  const remote = `origin/${PREP_BRANCH}`;
  const remoteExists = succeeds(() => git("rev-parse", "--verify", "--quiet", `refs/remotes/${remote}`));
  if (base === "fresh") {
    if (remoteExists) throw new Error(`${remote} exists but no prep pull request is open: delete the branch ${PREP_BRANCH} on the remote`);
    git("switch", "--no-track", "-C", PREP_BRANCH, head);
    return [];
  }
  if (!remoteExists) throw new Error(`the prep pull request is open but ${remote} is not fetched`);
  git("switch", "--no-track", "-C", PREP_BRANCH, remote);
  try {
    git("merge", "--no-commit", "--no-ff", head);
    return [];
  } catch (error) {
    const conflicts = git("diff", "--name-only", "--diff-filter=U").split("\n").filter((path) => path !== "");
    if (conflicts.length === 0) throw error;
    git("merge", "--abort");
    return conflicts;
  }
}

function main(outDir) {
  const { pull, input } = gatherInput();
  let plan = planRun(input);
  if (plan.kind !== "skip") plan = planRun({ ...input, conflicts: mergeMain(plan.base, input.head) });
  const mergedTree = plan.kind === "incremental" || plan.kind === "full" ? git("write-tree") : null;
  mkdirSync(outDir, { recursive: true });
  const startedFrom = { number: pull?.number ?? null, state: pull?.state ?? null };
  writeFileSync(join(outDir, "plan.json"), `${JSON.stringify({ ...plan, head: input.head, mergedTree, startedFrom }, null, 2)}\n`);
  const outputs = `kind=${plan.kind}\nsince=${plan.since}\nstable=${plan.stable}\nbase=${plan.base ?? ""}\nprep=${startedFrom.number ?? ""}\n`;
  if (process.env.GITHUB_OUTPUT !== undefined) appendFileSync(process.env.GITHUB_OUTPUT, outputs);
  else process.stdout.write(outputs);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const outDir = process.argv[2];
  if (outDir === undefined) throw new Error("usage: node scripts/release/prep/plan.mjs <out-dir>");
  main(outDir);
}
/* v8 ignore stop */
