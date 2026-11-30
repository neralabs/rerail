#!/usr/bin/env node
// The push step of a release-prep run (docs/release.md, "Release-prep pull request"): the only step that holds a write
// token. It commits the model step's edits to the prep branch, keeping only the paths release prep may edit
// (rules.mjs) and restoring every other path to the plan step's merged tree, pushes the prep branch and nothing else,
// fast-forward only, and creates or edits the draft prep pull request.
//
// It runs after the plan step (plan.mjs) and the model step, in the checkout the plan step left: on the local prep
// branch, maybe mid-merge of origin/main. It reads <out-dir>/plan.json and the model step's <out-dir>/pr-body.md. Git
// commits as whoever is configured: the workflow sets the app bot's identity. RELEASE_PREP_REMOTE names the remote to
// push to (default origin). gh must be available.
//
//   node scripts/release/prep/push.mjs <out-dir>
import { execFileSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { nextCoreVersion } from "../core.mjs";
import { packageJsonRefusal, PREP_BRANCH, prepPathRefusal, prepTitle, withStableMark, withWatermark } from "./rules.mjs";

/** The one ref the push step writes: the prep branch, set to the commit it made. */
export const PUSH_REFSPEC = `HEAD:refs/heads/${PREP_BRANCH}`;

/** The push step's commit message, naming the commit on main the run checked through. */
export const commitMessage = (head) => `Release prep through ${head.slice(0, 10)}`;

/** Whether the prep pull request a run merged main into has merged or closed since: the run's work is then moot. */
const superseded = (base, state) => base !== "fresh" && (state === "MERGED" || state === "CLOSED");

/** Why release prep may not change the package.json at `path` from `before` to `after` (null when absent), or null. */
function packageJsonChangeRefusal(path, before, after) {
  if (before === null) return `\`${path}\` is new: release prep edits only the keywords and repository of an existing package.json`;
  if (after === null) return `\`${path}\` was deleted: release prep edits only the keywords and repository of a package.json`;
  try {
    return packageJsonRefusal(before, after);
  } catch (error) {
    return `\`${path}\` is not JSON release prep can check: ${error.message}`;
  }
}

/**
 * What the push step does with the paths the run `changed` against the plan step's merged tree: keep each path release
 * prep may edit, and restore every other one, with the reason. A package.json is kept only when its keywords or
 * repository alone changed: `readBefore` and `readAfter` give its text in the merged tree and in the commit (null where
 * it is absent). `startedFrom` is the prep pull request the plan step read, with its state read again just before the
 * push: when the run merged main into it (`base` other than "fresh") and it has since merged or closed, the run is
 * "superseded" and pushes nothing. Otherwise it is "push" when a path is kept or a merge of main is in progress
 * (`merging`: the commit concludes it), else "nothing".
 */
export function pushPlan({ changed, readBefore, readAfter, startedFrom, base, merging = false }) {
  if (superseded(base, startedFrom.state)) return { action: "superseded", keep: [], restore: [] };
  const refusal = (path) => prepPathRefusal(path) ?? (/(?:^|\/)package\.json$/u.test(path) ? packageJsonChangeRefusal(path, readBefore(path), readAfter(path)) : null);
  const decided = changed.map((path) => ({ path, reason: refusal(path) }));
  const keep = decided.filter(({ reason }) => reason === null).map(({ path }) => path);
  const restore = decided.filter(({ reason }) => reason !== null);
  return { action: keep.length > 0 || merging ? "push" : "nothing", keep, restore };
}

const NEEDS_YOU = /^## Needs you[ \t]*\r?$/mu;
const MARKER = /^<!-- release-prep-/mu;

/** Where the lines of `body`'s "Needs you" section start and end (the next heading or marker), or null with none. */
function needsYouSection(body) {
  const heading = NEEDS_YOU.exec(body);
  if (heading === null) return null;
  const start = heading.index + heading[0].length;
  const after = body.slice(start);
  return { start, end: start + Math.min(...[/^## /mu, MARKER].map((pattern) => pattern.exec(after)?.index ?? after.length)) };
}

/** `body` with a "Needs you" section holding `lines` added before its markers. */
function addNeedsYou(body, lines) {
  const at = MARKER.exec(body)?.index ?? body.length;
  const before = body.slice(0, at).trimEnd();
  return `${before === "" ? "" : `${before}\n\n`}## Needs you\n\n${lines.join("\n")}\n${at < body.length ? `\n${body.slice(at)}` : ""}`;
}

/**
 * `body` with `lines` added at the end of its "## Needs you" section, before the next heading or the run's markers;
 * with no such section, one is added before the markers. A line the section already holds is not added again.
 */
export function withNeedsYou(body, lines) {
  const section = needsYouSection(body);
  const held = section === null ? "" : body.slice(section.start, section.end);
  const added = [...new Set(lines)].filter((line) => !held.split(/\r?\n/u).includes(line));
  if (added.length === 0) return body;
  if (section === null) return addNeedsYou(body, added);
  const rest = body.slice(section.end);
  return `${body.slice(0, section.start)}\n\n${[held.trim(), ...added].filter((line) => line !== "").join("\n")}\n${rest === "" ? "" : `\n${rest}`}`;
}

/**
 * The prep pull request's description: the model step's `body`, with each path the push step `restore`d listed under
 * "Needs you" with its reason, and the markers naming main's `head` the run checked through and the `stable` version.
 */
export function prepBody({ body, restore, head, stable }) {
  const lines = restore.map(({ path, reason }) => `- The run's edit to \`${path}\` was dropped: ${reason}`);
  return withStableMark(withWatermark(withNeedsYou(body, lines).trimEnd(), head), stable);
}

/** The open prep pull request's `body` naming the files main's merge `conflicts` in, its markers as they were. */
export const conflictBody = (body, conflicts) =>
  withNeedsYou(body, [`- main conflicts with this branch in: ${conflicts.map((path) => `\`${path}\``).join(", ")}; merge main into ${PREP_BRANCH} by hand`]);

/**
 * The `gh api` fields that remove `reviewRequests` (from `gh pr view --json reviewRequests`): users by login, teams by
 * slug without the organization. The API requires the user list, so an empty one is sent when only teams were asked.
 */
export function reviewerRemovalFields(reviewRequests) {
  if (reviewRequests.length === 0) return [];
  const field = (request) => {
    if (request.__typename === "User") return `reviewers[]=${request.login}`;
    if (request.__typename === "Team") return `team_reviewers[]=${request.slug.split("/").pop()}`;
    throw new Error(`a review request of type ${request.__typename} was not expected: remove it from the prep pull request by hand`);
  };
  const fields = reviewRequests.map(field);
  return [...(fields.some((name) => name.startsWith("reviewers[]")) ? [] : ["reviewers[]"]), ...fields].flatMap((name) => ["-f", name]);
}

/** Whether `git push` output says the branch moved on the remote (someone pushed during the run), not another refusal. */
export const rejectedAsBehind = (stderr) => /! \[rejected\][^\n]*\((?:fetch first|non-fast-forward)\)/u.test(stderr);

/* v8 ignore start: the CLI shell over pushPlan, exercised by running it against a throwaway repository. */
const output = (command, args) => execFileSync(command, args, { encoding: "utf8", stdio: ["ignore", "pipe", "inherit"] });
const run = (command, args) => output(command, args).trim();
const git = (...args) => run("git", args);
const gh = (...args) => JSON.parse(run("gh", args));

/** A notice in the run's log; on GitHub Actions, an annotation on the run. */
const notice = (message) => console.log(process.env.GITHUB_ACTIONS === "true" ? `::notice::${message}` : message);

/** Whether `git args` exits 0, its output discarded: a check, such as whether a path or ref exists. */
function gitSucceeds(...args) {
  try {
    execFileSync("git", args, { stdio: "ignore" });
    return true;
  } catch {
    return false;
  }
}

/** The open prep pull request on this repository's prep branch, or null. A fork's is never one. */
const openPrepPull = () => gh("pr", "list", "--head", PREP_BRANCH, "--state", "open", "--limit", "20", "--json", "number,body,isCrossRepository").find((pull) => !pull.isCrossRepository) ?? null;

/** A reader of the text at a path in `treeish` (a tree, or ":0" for the index), null where the path is absent. */
const textIn = (treeish) => (path) => (gitSucceeds("cat-file", "-e", `${treeish}:${path}`) ? git("cat-file", "blob", `${treeish}:${path}`) : null);

/** The paths the index differs in from `tree`, a rename read as a deletion and an addition, so both are checked. */
const stagedPaths = (tree) => output("git", ["diff", "--cached", "--name-only", "--no-renames", "-z", tree]).split("\0").filter((path) => path !== "");

/** The tree the plan step's merge of main gave (with a merge in progress), else HEAD's: what `plan.mergedTree` must be. */
const startTree = (merging) => (merging ? run("git", ["merge-tree", "--write-tree", "HEAD", "MERGE_HEAD"]).split("\n")[0] : git("rev-parse", "HEAD^{tree}"));

/** Whether the checkout holds main's `head`: as the merge in progress, or already in HEAD's history. */
const holdsMain = (head, merging) => (merging ? git("rev-parse", "MERGE_HEAD") === head : gitSucceeds("merge-base", "--is-ancestor", head, "HEAD"));

/**
 * Throws unless the checkout is where the plan step left it, and plan.json says so too (the model step could rewrite
 * it): `head` is origin/main, HEAD is the branch the run started from (main's head, or origin/release-prep/main as the
 * plan step fetched it) holding main's head, in the merge in progress or already, and `mergedTree` is that start's tree.
 * A commit the model step made, or a tree it named, would otherwise pass as the run's base.
 */
function checkStart(plan, merging) {
  const start = plan.base === "fresh" ? git("rev-parse", "refs/remotes/origin/main") : git("rev-parse", `refs/remotes/origin/${PREP_BRANCH}`);
  const asPlanned = plan.head === git("rev-parse", "refs/remotes/origin/main") && git("rev-parse", "HEAD") === start && plan.mergedTree === startTree(merging);
  if (!asPlanned || !holdsMain(plan.head, merging)) throw new Error(`the checkout or plan.json is not as the plan step left it (HEAD ${start}, main ${plan.head}, tree ${plan.mergedTree}): the push step pushes nothing`);
}

/** Puts each path in `restore` back as `tree` has it, removing one `tree` lacks, then checks only `keep` still differs. */
function restorePaths(tree, { keep, restore }) {
  const inTree = new Map(restore.map(({ path }) => [path, gitSucceeds("cat-file", "-e", `${tree}:${path}`)]));
  for (const { path } of restore.filter(({ path }) => !inTree.get(path))) git("--literal-pathspecs", "rm", "-f", "--quiet", "--", path);
  for (const { path } of restore.filter(({ path }) => inTree.get(path))) git("--literal-pathspecs", "checkout", tree, "--", path);
  const left = stagedPaths(tree);
  if (JSON.stringify([...left].sort()) !== JSON.stringify([...keep].sort())) throw new Error(`after restoring, the commit would change ${left.join(", ")}, not only ${keep.join(", ")}`);
}

/** Pushes the prep branch; false when the remote refused it as behind (someone pushed during the run). */
function push() {
  const remote = process.env.RELEASE_PREP_REMOTE || "origin";
  try {
    execFileSync("git", ["push", remote, PUSH_REFSPEC], { encoding: "utf8", stdio: ["ignore", "inherit", "pipe"], env: { ...process.env, LC_ALL: "C" } });
    return true;
  } catch (error) {
    process.stderr.write(error.stderr ?? "");
    if (rejectedAsBehind(error.stderr ?? "")) return false;
    throw error;
  }
}

/** Edits the open prep pull request, or creates it as a draft and removes the reviewers GitHub requested on its own. */
function publish(title, bodyFile, { create }) {
  const pull = openPrepPull();
  if (pull !== null) {
    run("gh", ["pr", "edit", String(pull.number), "--title", title, "--body-file", bodyFile]);
    return;
  }
  if (!create) return notice("release prep: no change to push and no open prep pull request, so nothing to do");
  const url = run("gh", ["pr", "create", "--draft", "--base", "main", "--head", PREP_BRANCH, "--title", title, "--body-file", bodyFile]);
  const number = url.match(/\/pull\/(\d+)\s*$/u)?.[1];
  if (number === undefined) throw new Error(`gh pr create printed no pull request URL: ${url}`);
  const fields = reviewerRemovalFields(gh("pr", "view", number, "--json", "reviewRequests").reviewRequests);
  if (fields.length > 0) run("gh", ["api", "-X", "DELETE", `repos/{owner}/{repo}/pulls/${number}/requested_reviewers`, ...fields]);
}

/** A conflicted run pushes nothing: it names the conflicting files in the open prep pull request's "Needs you". */
function reportConflict(outDir, conflicts) {
  const pull = openPrepPull();
  if (pull === null) return notice(`release prep: main conflicts with ${PREP_BRANCH} in ${conflicts.join(", ")}, and no prep pull request is open`);
  const bodyFile = join(outDir, "pr-body.pushed.md");
  writeFileSync(bodyFile, conflictBody(pull.body, conflicts));
  run("gh", ["pr", "edit", String(pull.number), "--body-file", bodyFile]);
}

/** What the push step does, from the checkout the model step left: every change staged, and `pushPlan`'s decision. */
function decide(plan) {
  if (typeof plan.mergedTree !== "string") throw new Error(`plan.json of a ${plan.kind} run has no mergedTree`);
  const merging = gitSucceeds("rev-parse", "--quiet", "--verify", "MERGE_HEAD");
  checkStart(plan, merging);
  git("add", "-A");
  const changed = stagedPaths(plan.mergedTree);
  const state = plan.base === "merge" ? gh("pr", "view", String(plan.startedFrom.number), "--json", "state").state : plan.startedFrom.state;
  return pushPlan({ changed, readBefore: textIn(plan.mergedTree), readAfter: textIn(":0"), startedFrom: { ...plan.startedFrom, state }, base: plan.base, merging });
}

/** An incremental or full run: commits what release prep may edit, pushes the prep branch and creates or edits its pull request. */
function prepRun(outDir, plan) {
  const body = readFileSync(join(outDir, "pr-body.md"), "utf8");
  const decision = decide(plan);
  if (decision.action === "superseded") return notice(`release prep: prep pull request #${plan.startedFrom.number} merged or closed during this run, so it pushes nothing; the next run starts a fresh branch`);
  restorePaths(plan.mergedTree, decision);
  if (decision.action === "push") git("commit", "--quiet", "-m", commitMessage(plan.head));
  const title = prepTitle(nextCoreVersion(JSON.parse(readFileSync("package.json", "utf8")).version, readFileSync("CHANGELOG.md", "utf8")));
  const bodyFile = join(outDir, "pr-body.pushed.md");
  writeFileSync(bodyFile, `${prepBody({ body, restore: decision.restore, head: plan.head, stable: plan.stable })}\n`);
  if (decision.action === "push" && !push()) return notice(`release prep: ${PREP_BRANCH} moved on the remote during this run, so nothing was pushed; the next run merges it`);
  publish(title, bodyFile, { create: decision.action === "push" });
}

function main(outDir) {
  const plan = JSON.parse(readFileSync(join(outDir, "plan.json"), "utf8"));
  process.chdir(git("rev-parse", "--show-toplevel"));
  if (plan.kind === "skip") return notice("release prep: no pull request to check since the last run, so nothing to push");
  if (plan.kind === "conflict") return reportConflict(outDir, plan.conflicts);
  prepRun(outDir, plan);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const outDir = process.argv[2];
  if (outDir === undefined) throw new Error("usage: node scripts/release/prep/push.mjs <out-dir>");
  main(resolve(outDir));
}
/* v8 ignore stop */
