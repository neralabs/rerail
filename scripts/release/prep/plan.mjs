#!/usr/bin/env node
// The plan step of a release-prep run (docs/release.md, "Release-prep pull request"): decides what the run checks and
// merges origin/main into the prep branch, so the model step starts from a tree that already holds main's changes.
// It writes <out-dir>/plan.json, which the model and push steps read, and the GitHub outputs `kind`, `since`, `stable`.
//
//   node scripts/release/prep/plan.mjs <out-dir>   (origin/main and origin/release-prep/main fetched; gh and npm available)
import { execFileSync } from "node:child_process";
import { appendFileSync, mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { mergedPullRequests, PREP_BRANCH, readStableMark, readWatermark, RELEASE_BRANCH, runKind } from "./rules.mjs";

/**
 * What a run does, from what the CLI gathered: the watermark and last stable version the prep pull request recorded,
 * main's `head`, `log` (first-parent `%H\t%s` since the watermark), each merged pull request's head branch, whether a
 * full run was asked for, the npm `stable` version, and the `conflicts` the CLI's merge of main found (empty when it
 * did not merge). A merge conflict only matters to a run that has work, so a skipped run stays skipped.
 */
export function planRun({ watermark, head, log, heads, full, stable, lastStable, conflicts }) {
  const merged = mergedPullRequests(log).map(({ number }) => ({ number, head: heads.get(number) }));
  const prs = merged.filter((pr) => pr.head !== PREP_BRANCH && pr.head !== RELEASE_BRANCH).map((pr) => pr.number);
  // Without a recorded stable version the run cannot tell whether it moved, so it checks everything.
  const kind = runKind({ merged, full: full || watermark === null, stableMoved: lastStable !== stable });
  return { kind: kind !== "skip" && conflicts.length > 0 ? "conflict" : kind, since: watermark ?? "", prs, stable, conflicts: kind === "skip" ? [] : conflicts };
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

/** The prep pull request a run starts from: the open one, else the last merged one, else null. */
function startingPull() {
  const pulls = (state, ...more) => gh("pr", "list", "--head", PREP_BRANCH, "--state", state, "--json", "number,body,state", ...more);
  return pulls("open")[0] ?? pulls("merged", "--limit", "1")[0] ?? null;
}

/** What `planRun` takes, gathered from GitHub, npm and git. */
function gatherInput() {
  const pull = startingPull();
  const watermark = pull === null ? null : readWatermark(pull.body);
  const log = watermark === null ? "" : git("log", "--first-parent", "--format=%H%x09%s", `${watermark}..origin/main`);
  const heads = new Map(mergedPullRequests(log).map(({ number }) => [number, gh("pr", "view", String(number), "--json", "headRefName").headRefName]));
  return {
    pull,
    input: {
      watermark,
      head: git("rev-parse", "origin/main"),
      log,
      heads,
      full: process.env.RELEASE_PREP_FULL === "true",
      stable: JSON.parse(run("npm", ["view", "@neralabs/rerail", "dist-tags", "--json"])).latest,
      lastStable: pull === null ? null : readStableMark(pull.body),
      conflicts: [],
    },
  };
}

/** Merges origin/main into a local prep branch: the files that conflict (the merge is then aborted), else none. */
function mergeMain() {
  if (!succeeds(() => git("rev-parse", "--verify", "--quiet", `refs/remotes/origin/${PREP_BRANCH}`))) {
    git("switch", "-C", PREP_BRANCH, "origin/main");
    return [];
  }
  git("switch", "-C", PREP_BRANCH, `origin/${PREP_BRANCH}`);
  try {
    git("merge", "--no-commit", "--no-ff", "origin/main");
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
  if (plan.kind !== "skip") plan = planRun({ ...input, conflicts: mergeMain() });
  const mergedTree = plan.kind === "incremental" || plan.kind === "full" ? git("write-tree") : null;
  mkdirSync(outDir, { recursive: true });
  const startedFrom = { number: pull?.number ?? null, state: pull?.state ?? null };
  writeFileSync(join(outDir, "plan.json"), `${JSON.stringify({ ...plan, head: input.head, mergedTree, startedFrom }, null, 2)}\n`);
  const outputs = `kind=${plan.kind}\nsince=${plan.since}\nstable=${plan.stable}\n`;
  if (process.env.GITHUB_OUTPUT !== undefined) appendFileSync(process.env.GITHUB_OUTPUT, outputs);
  else process.stdout.write(outputs);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const outDir = process.argv[2];
  if (outDir === undefined) throw new Error("usage: node scripts/release/prep/plan.mjs <out-dir>");
  main(outDir);
}
/* v8 ignore stop */
