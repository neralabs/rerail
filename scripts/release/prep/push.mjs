#!/usr/bin/env node
// The push step of a release-prep run (docs/release.md, "Release-prep pull request"): the only step that holds a write
// token. It applies the agent's edits to the prep branch, keeping only the regular files at paths release prep may edit
// (rules.mjs) and restoring every other entry to the plan step's merged tree, pushes the prep branch and nothing else,
// fast-forward only, and creates or edits the draft prep pull request.
//
// It runs in the push job, in a fresh checkout the agent job never touched, after this job's own plan step
// (`plan.mjs <out-dir>`) left it on the local prep branch, maybe mid-merge of main. <out-dir>/plan.json is that plan
// step's, so it is trusted (and still checked against git). <agent-dir> holds the agent job's untrusted output:
// agent.patch (its edits against the merged tree, `git add -A && git diff --cached --binary <mergedTree>`) and
// pr-body.md, each a regular file within a size limit. The patch is applied with `git apply --index --3way`. Nothing
// is pushed, and the open prep pull request says why, when the patch no longer applies (the prep branch moved since),
// when git refuses it, or when the agent job's plan started from another base or prep pull request than this job's
// (RELEASE_PREP_AGENT_BASE and RELEASE_PREP_AGENT_PR, its plan step's `base` and `prep` outputs; unset in a local run,
// which skips that check). Every module is imported before the patch is applied, and every git command runs with
// hooks and the file-system monitor off, so nothing the patch writes runs.
//
// Git commits as whoever is configured: the workflow sets the app bot's identity. RELEASE_PREP_REMOTE is the remote
// name or URL to push to (default origin); RELEASE_PREP_HEAD, as plan.mjs read it, is the commit on main the run checks
// through (default origin/main). gh must be available.
//
//   node scripts/release/prep/push.mjs <out-dir> <agent-dir>
import { execFileSync } from "node:child_process";
import { lstatSync, readFileSync, writeFileSync } from "node:fs";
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

/** The mode of a regular file, the only kind release prep writes; "000000" is a path that is absent. */
const REGULAR = "100644";
const ABSENT = "000000";

/** Why release prep may not make the change `entry` is, from its modes, or null: a link, submodule or executable is refused. */
function modeRefusal({ path, oldMode, newMode }) {
  const [mode, tense] = newMode === ABSENT || newMode === REGULAR ? [oldMode, "had"] : [newMode, "has"];
  return mode === ABSENT || mode === REGULAR ? null : `\`${path}\` ${tense} mode ${mode}: release prep edits only regular files (${REGULAR})`;
}

/** Whether the agent job's plan (`agent`: its `base` and `prep` outputs) started from another branch than this job's. */
const movedSinceAgent = (agent, base, startedFrom) => agent !== null && (agent.base !== base || agent.prep !== String(startedFrom.number ?? ""));

/**
 * What the push step does with the entries the run `changed` against the plan step's merged tree (`changedEntries`):
 * keep each release prep may edit, and restore every other one, with the reason. An entry that is or was not a regular
 * file is refused first, then a path release prep does not edit; a package.json is kept only when its keywords or
 * repository alone changed: `readBefore` and `readAfter` give its text in the merged tree and in the commit (null where
 * it is absent). The run is "stale", pushing nothing, when `agent` (the agent job's plan outputs `base` and `prep`, or
 * null for a local run) differs from this job's `base` and `startedFrom` pull request: the agent edited another branch.
 * `startedFrom`'s state is read again just before the push: when the run merged main into it (`base` other than
 * "fresh") and it has since merged or closed, the run is "superseded" and pushes nothing. Otherwise it is "push" when a
 * path is kept or a merge of main is in progress (`merging`: the commit concludes it), else "nothing".
 */
export function pushPlan({ changed, readBefore, readAfter, startedFrom, base, merging = false, agent = null }) {
  if (movedSinceAgent(agent, base, startedFrom)) return { action: "stale", keep: [], restore: [] };
  if (superseded(base, startedFrom.state)) return { action: "superseded", keep: [], restore: [] };
  const packageJson = (path) => (/(?:^|\/)package\.json$/u.test(path) ? packageJsonChangeRefusal(path, readBefore(path), readAfter(path)) : null);
  const refusal = (entry) => modeRefusal(entry) ?? prepPathRefusal(entry.path) ?? packageJson(entry.path);
  const decided = changed.map((entry) => ({ path: entry.path, reason: refusal(entry) }));
  const keep = decided.filter(({ reason }) => reason === null).map(({ path }) => path);
  const restore = decided.filter(({ reason }) => reason !== null);
  return { action: keep.length > 0 || merging ? "push" : "nothing", keep, restore };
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

/** The longest description the push step writes: GitHub refuses one over 65,536 characters, after the push. */
const BODY_LIMIT = 60_000;
/** The share of BODY_LIMIT the list of dropped edits may take. */
const DROPPED_LIMIT = 20_000;
/** Control characters other than tab, carriage return and newline: the description is the agent job's, so untrusted. */
const CONTROLS = /[\u0000-\u0008\u000B\u000C\u000E-\u001F\u007F-\u009F]/gu;

/** `lines` from the first while they fit in `limit` characters, with a last line counting the rest. */
function within(lines, limit) {
  const fit = [];
  for (const line of lines) {
    if ([...fit, line].join("\n").length > limit) return [...fit, `- ${lines.length - fit.length} more of the run's edits were dropped for the same kind of reason`];
    fit.push(line);
  }
  return fit;
}

/** `text` cut to at most `length` characters, at a line end where it can: an HTML comment left open is dropped, a code block closed. */
function cut(text, length) {
  const kept = text.slice(0, length);
  const atLine = kept.lastIndexOf("\n") > 0 ? kept.slice(0, kept.lastIndexOf("\n")) : kept;
  const open = atLine.lastIndexOf("<!--");
  const shown = open > atLine.lastIndexOf("-->") ? atLine.slice(0, open) : atLine;
  return (shown.match(/^ {0,3}```/gmu) ?? []).length % 2 === 1 ? `${shown}\n\`\`\`` : shown;
}

/**
 * The prep pull request's description: the model step's `body`, without control characters, with each path the push
 * step `restore`d listed under "Needs you" with its reason, and the markers naming main's `head` the run checked
 * through and the `stable` version. It stays within BODY_LIMIT: a longer `body` is cut, and "Needs you" says so.
 */
export function prepBody({ body, restore, head, stable }) {
  const text = body.replace(CONTROLS, "");
  const dropped = within(restore.map(({ path, reason }) => `- The run's edit to \`${path}\` was dropped: ${reason}`), DROPPED_LIMIT);
  const render = (model, lines) => withStableMark(withWatermark(withNeedsYou(model, lines).trimEnd(), head), stable);
  const whole = render(text, dropped);
  if (whole.length <= BODY_LIMIT) return whole;
  const notes = [...dropped, `- The description the run wrote was longer than ${BODY_LIMIT} characters, so it was cut`];
  return render(cut(text, BODY_LIMIT - render("", notes).length - 16), notes);
}

/** The open prep pull request's `body` naming the files main's merge `conflicts` in, its markers as they were. */
export const conflictBody = (body, conflicts) =>
  withNeedsYou(body, [`- main conflicts with this branch in: ${conflicts.map((path) => `\`${path}\``).join(", ")}; merge main into ${PREP_BRANCH} by hand`]);

/** The open prep pull request's `body` saying git refused the run's patch, its markers as they were. */
export const refusedBody = (body) => withNeedsYou(body, ["- git refused this run's patch"]);

/** The open prep pull request's `body` saying the run's edits no longer apply, its markers as they were. */
export const staleBody = (body) => withNeedsYou(body, ["- This run's edits no longer apply; the next run redoes them"]);

/**
 * The `gh api` fields that remove `reviewRequests` (from `gh pr view --json reviewRequests`): users by login, teams by
 * slug without the organization. Empty when nothing was requested.
 */
export function reviewerRemovalFields(reviewRequests) {
  const field = (request) => {
    if (request.__typename === "User") return `reviewers[]=${request.login}`;
    if (request.__typename === "Team") return `team_reviewers[]=${request.slug.split("/").pop()}`;
    throw new Error(`a review request of type ${request.__typename} was not expected: remove it from the prep pull request by hand`);
  };
  return reviewRequests.flatMap((request) => ["-f", field(request)]);
}

/** Whether `git push` output says the branch moved on the remote (someone pushed during the run), not another refusal. */
export const rejectedAsBehind = (stderr) => /! \[rejected\][^\n]*\((?:fetch first|non-fast-forward)\)/u.test(stderr);

/* v8 ignore start: the CLI shell over pushPlan, exercised by running it against a throwaway repository. */
/** Hooks and a file-system monitor are commands the checkout names: off, since the applied patch is untrusted. */
const GIT_HARDENING = ["-c", "core.hooksPath=/dev/null", "-c", "core.fsmonitor=false"];

/** The one way this file runs git: with GIT_HARDENING. */
const gitExec = (args, options = {}) => execFileSync("git", [...GIT_HARDENING, ...args], { encoding: "utf8", stdio: ["ignore", "pipe", "inherit"], ...options });
const git = (...args) => gitExec(args).trim();
const run = (command, args) => execFileSync(command, args, { encoding: "utf8", stdio: ["ignore", "pipe", "inherit"] }).trim();
const gh = (...args) => JSON.parse(run("gh", args));

/** A notice in the run's log; on GitHub Actions, an annotation on the run. */
const notice = (message) => console.log(process.env.GITHUB_ACTIONS === "true" ? `::notice::${message}` : message);
/** A warning in the run's log; on GitHub Actions, an annotation on the run. */
const warn = (message) => console.error(process.env.GITHUB_ACTIONS === "true" ? `::warning::${message}` : message);

/** Whether `git args` exits 0, its output discarded: a check, such as whether a path or ref exists. */
function gitSucceeds(...args) {
  try {
    gitExec(args, { stdio: "ignore" });
    return true;
  } catch {
    return false;
  }
}

/** The open prep pull request on this repository's prep branch, or null. A fork's is never one. */
const openPrepPull = () => gh("pr", "list", "--head", PREP_BRANCH, "--state", "open", "--limit", "20", "--json", "number,body,isCrossRepository").find((pull) => !pull.isCrossRepository) ?? null;

/** A reader of the text at a path in `treeish` (a tree, or ":0" for the index), null where the path is absent. */
const textIn = (treeish) => (path) => (gitSucceeds("cat-file", "-e", `${treeish}:${path}`) ? git("cat-file", "blob", `${treeish}:${path}`) : null);

/** The entries the index differs in from `tree`, a rename read as a deletion and an addition, so both are checked. */
const stagedEntries = (tree) => changedEntries(gitExec(["diff", "--cached", "--raw", "-z", "--no-renames", tree]));

/** The commit on main the run checks through: RELEASE_PREP_HEAD, as plan.mjs read it, else origin/main. */
const mainHead = () => (process.env.RELEASE_PREP_HEAD ? git("rev-parse", "--verify", `${process.env.RELEASE_PREP_HEAD}^{commit}`) : git("rev-parse", "refs/remotes/origin/main"));

/** The tree the plan step's merge of main gave (with a merge in progress), else HEAD's: what `plan.mergedTree` must be. */
const startTree = (merging) => (merging ? git("merge-tree", "--write-tree", "HEAD", "MERGE_HEAD").split("\n")[0] : git("rev-parse", "HEAD^{tree}"));

/** Whether the checkout holds main's `head`: as the merge in progress, or already in HEAD's history. */
const holdsMain = (head, merging) => (merging ? git("rev-parse", "MERGE_HEAD") === head : gitSucceeds("merge-base", "--is-ancestor", head, "HEAD"));

/**
 * Throws unless the checkout is where the plan step left it, and plan.json agrees with git: `head` is main's head the
 * run checks through, HEAD is the branch the run started from (that head, or origin/release-prep/main as the plan step
 * fetched it) holding it, in the merge in progress or already, and `mergedTree` is that start's tree.
 */
function checkStart(plan, merging) {
  const head = mainHead();
  const start = plan.base === "fresh" ? head : git("rev-parse", `refs/remotes/origin/${PREP_BRANCH}`);
  const asPlanned = plan.head === head && git("rev-parse", "HEAD") === start && plan.mergedTree === startTree(merging);
  if (!asPlanned || !holdsMain(plan.head, merging)) throw new Error(`the checkout or plan.json is not as the plan step left it (HEAD ${start}, main ${head}, tree ${plan.mergedTree}): the push step pushes nothing`);
}

/**
 * Applies the agent's patch to the index and the working tree: "applied" (an empty patch too), "stale" when it no
 * longer applies (git apply exits 1), else "refused".
 */
function applyPatch(patch) {
  if (readFileSync(patch, "utf8").trim() === "") return "applied";
  try {
    gitExec(["apply", "--index", "--3way", patch], { stdio: ["ignore", "inherit", "inherit"] });
    return "applied";
  } catch (error) {
    if (error.status === 1) return "stale";
    warn(`release prep: git refused this run's patch (git apply exit code ${error.status}); nothing was pushed`);
    return "refused";
  }
}

/** The most the agent job's files may hold, in bytes. */
const AGENT_FILE_LIMITS = { "agent.patch": 5 * 1024 * 1024, "pr-body.md": 1024 * 1024 };

/** The agent job's files in `agentDir` by name, or null (with a warning) when one is not a regular file within its limit. */
function agentFiles(agentDir) {
  const paths = Object.fromEntries(Object.keys(AGENT_FILE_LIMITS).map((name) => [name, join(agentDir, name)]));
  const bad = Object.entries(AGENT_FILE_LIMITS).find(([name, limit]) => {
    const stat = lstatSync(paths[name], { throwIfNoEntry: false });
    return !stat?.isFile() || stat.size > limit;
  });
  if (bad === undefined) return paths;
  warn(`release prep: the agent job's ${bad[0]} is not a regular file of at most ${bad[1]} bytes; nothing was pushed`);
  return null;
}

/** The agent job's plan outputs `base` and `prep`, from RELEASE_PREP_AGENT_BASE and RELEASE_PREP_AGENT_PR; null when both are unset. */
function agentPlan() {
  const { RELEASE_PREP_AGENT_BASE: base, RELEASE_PREP_AGENT_PR: prep } = process.env;
  if (base === undefined && prep === undefined) return null;
  if (base === undefined || prep === undefined) throw new Error("set both RELEASE_PREP_AGENT_BASE and RELEASE_PREP_AGENT_PR, or neither");
  return { base, prep };
}

/** Puts each path in `restore` back as `tree` has it, removing one `tree` lacks, then checks only `keep` still differs. */
function restorePaths(tree, { keep, restore }) {
  const inTree = new Map(restore.map(({ path }) => [path, gitSucceeds("cat-file", "-e", `${tree}:${path}`)]));
  for (const { path } of restore.filter(({ path }) => !inTree.get(path))) git("--literal-pathspecs", "rm", "-f", "--quiet", "--", path);
  for (const { path } of restore.filter(({ path }) => inTree.get(path))) git("--literal-pathspecs", "checkout", tree, "--", path);
  const left = stagedEntries(tree).map(({ path }) => path);
  if (JSON.stringify([...left].sort()) !== JSON.stringify([...keep].sort())) throw new Error(`after restoring, the commit would change ${left.join(", ")}, not only ${keep.join(", ")}`);
}

/**
 * Pushes the prep branch; false when the remote refused it as behind (someone pushed during the run). Its error leaves
 * out the command line, which holds the remote: RELEASE_PREP_REMOTE may be a URL with a token in it (git's own output
 * shows the URL without its credentials).
 */
function push() {
  try {
    gitExec(["push", process.env.RELEASE_PREP_REMOTE || "origin", PUSH_REFSPEC], { stdio: ["ignore", "inherit", "pipe"], env: { ...process.env, LC_ALL: "C" } });
    return true;
  } catch (error) {
    process.stderr.write(error.stderr ?? "");
    if (rejectedAsBehind(error.stderr ?? "")) return false;
    throw new Error(`git push of ${PREP_BRANCH} failed with exit code ${error.status}`);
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

/** Pushes nothing, and edits only the open prep pull request's description with `edit`; with none open, says `none`. */
function editOpenBody(outDir, edit, none) {
  const pull = openPrepPull();
  if (pull === null) return notice(none);
  const bodyFile = join(outDir, "pr-body.pushed.md");
  writeFileSync(bodyFile, edit(pull.body));
  run("gh", ["pr", "edit", String(pull.number), "--body-file", bodyFile]);
}

/**
 * What the push step does with the agent job's `files` (null when refused), its patch applied to the checkout the plan
 * step left: "refused" or "stale" when the patch cannot be used, else `pushPlan`'s decision.
 */
function decide(plan, files) {
  if (typeof plan.mergedTree !== "string") throw new Error(`plan.json of a ${plan.kind} run has no mergedTree`);
  if (files === null) return { action: "refused", keep: [], restore: [] };
  const merging = gitSucceeds("rev-parse", "--quiet", "--verify", "MERGE_HEAD");
  checkStart(plan, merging);
  const applied = applyPatch(files["agent.patch"]);
  if (applied !== "applied") return { action: applied, keep: [], restore: [] };
  const state = plan.base === "merge" ? gh("pr", "view", String(plan.startedFrom.number), "--json", "state").state : plan.startedFrom.state;
  const input = { changed: stagedEntries(plan.mergedTree), readBefore: textIn(plan.mergedTree), readAfter: textIn(":0"), startedFrom: { ...plan.startedFrom, state } };
  return pushPlan({ ...input, base: plan.base, merging, agent: agentPlan() });
}

/** What a run that pushes nothing does, by `pushPlan`'s action: it says why in the open prep pull request, or in the log. */
const halts = (outDir, plan) => ({
  stale: () => editOpenBody(outDir, staleBody, "release prep: this run's edits no longer apply, and no prep pull request is open; nothing was pushed"),
  refused: () => editOpenBody(outDir, refusedBody, "release prep: git refused this run's patch, and no prep pull request is open; nothing was pushed"),
  superseded: () => notice(`release prep: prep pull request #${plan.startedFrom.number} merged or closed during this run, so it pushes nothing; the next run starts a fresh branch`),
});

/** An incremental or full run: commits what release prep may edit, pushes the prep branch and creates or edits its pull request. */
function prepRun(outDir, agentDir, plan) {
  const files = agentFiles(agentDir);
  const decision = decide(plan, files);
  const halt = halts(outDir, plan)[decision.action];
  if (halt !== undefined) return halt();
  const body = readFileSync(files["pr-body.md"], "utf8");
  restorePaths(plan.mergedTree, decision);
  if (decision.action === "push") git("commit", "--quiet", "-m", commitMessage(plan.head));
  const title = prepTitle(nextCoreVersion(JSON.parse(readFileSync("package.json", "utf8")).version, readFileSync("CHANGELOG.md", "utf8")));
  const bodyFile = join(outDir, "pr-body.pushed.md");
  writeFileSync(bodyFile, `${prepBody({ body, restore: decision.restore, head: plan.head, stable: plan.stable })}\n`);
  if (decision.action === "push" && !push()) return notice(`release prep: ${PREP_BRANCH} moved on the remote during this run, so nothing was pushed; the next run merges it`);
  publish(title, bodyFile, { create: decision.action === "push" });
}

function main(outDir, agentDir) {
  const plan = JSON.parse(readFileSync(join(outDir, "plan.json"), "utf8"));
  process.chdir(git("rev-parse", "--show-toplevel"));
  if (plan.kind === "skip") return notice("release prep: no pull request to check since the last run, so nothing to push");
  if (plan.kind === "conflict") return editOpenBody(outDir, (body) => conflictBody(body, plan.conflicts), `release prep: main conflicts with ${PREP_BRANCH} in ${plan.conflicts.join(", ")}, and no prep pull request is open`);
  if (agentDir === undefined) throw new Error(`a ${plan.kind} run needs the agent job's output: node scripts/release/prep/push.mjs <out-dir> <agent-dir>`);
  prepRun(outDir, agentDir, plan);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const [outDir, agentDir] = process.argv.slice(2);
  if (outDir === undefined) throw new Error("usage: node scripts/release/prep/push.mjs <out-dir> [<agent-dir>]");
  main(resolve(outDir), agentDir === undefined ? undefined : resolve(agentDir));
}
/* v8 ignore stop */
