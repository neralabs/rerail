#!/usr/bin/env node
// The tracking issue of the nightly release journeys (journeys-nightly.yml), which test a build of main so that a
// journey main has broken is found before a release candidate is cut. One issue tracks a failure for as long as it
// lasts:
//   - the first night that fails opens it, with the failures, the passed count and the run;
//   - each later night that fails comments on it with the same and, when the journeys ran, rewrites its description
//     with that night's failures and journey review, so the description is never older than the latest night that
//     tested the journeys (a night whose build failed tested none, and only comments);
//   - the first night that passes comments so and closes it, and the next night that fails opens a new one.
// The issue is the open one this workflow's token opened (github-actions[bot]) whose body holds MARKER. It gets no
// assignee and no label: triage decides who takes it.
//
// Only the newest night writes. "Re-run failed jobs" on an older night tests that night's commit again, so once a
// later run of the workflow has reported on the branch (its job TRACK_JOB succeeded), an older run leaves the issue
// as it is: its pass would close an issue the later failure keeps open, and its failure would report a commit main
// has moved past.
//
//   track --build <version> --commit <sha> --run-url <url> --package <result> --journeys <result>
//         --results <folder> --jobs <job,...> [--review-url <url>] [--review-headline <text>]
//     <result> is the result of the run's build (package.yml) and of its journeys (journeys.yml): anything but
//     `success` is a failure, a build's before the journeys'. The workflow does not call this for a run someone
//     cancelled. <folder> holds each job's `journeys-results-<job>` folder, read as the run summary reads them
//     (summarizeRun in journeys-record.mjs). --review-url is the run's journey review (journeys/review/README.md),
//     the artifact journeys.yml uploads, and --review-headline its one line: each text links it when given, and an
//     empty one, a run that built no review, adds nothing.
//
// The GitHub API is called with GH_TOKEN (or GITHUB_TOKEN), which needs `issues: write` and `actions: read`, for
// GITHUB_REPOSITORY, at GITHUB_API_URL when set. GITHUB_RUN_ID names this run.
//
//   node scripts/release/candidates/nightly-issue.mjs track --build "$BUILD" --commit "$GITHUB_SHA" --run-url "$RUN_URL" \
//     --package "$PACKAGE" --journeys "$JOURNEYS" --results "$RUNNER_TEMP/results" --jobs scripted-linux,agent-linux
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { parseArgs } from "node:util";
import { countsLine, summarizeRun } from "./journeys-record.mjs";

export const TITLE = "Nightly release journeys fail on main";

/** The name of journeys-nightly.yml's job that runs this script; a run whose job of that name succeeded has reported. */
export const TRACK_JOB = "Tracking issue";

/** What marks the tracking issue's body, so the next night finds it whatever its title was edited to. */
export const MARKER = "<!-- nightly-release-journeys -->";

/** The account a workflow's own token acts as. */
const BOT = "github-actions[bot]";

/** How many failures an issue or a comment lists; the run's summary has them all. */
const LISTED = 20;

/** How much of an error's first line is shown. */
const ERROR_LENGTH = 300;

/**
 * `text` as an inline code span, delimited by more backticks than it holds. A span keeps GitHub from reading Markdown
 * or a mention in a test's name or an error: `@scope/package` outside one would notify a team of that name.
 */
function code(text) {
  // One line: a blank line, which two line endings of any kind make, ends the paragraph and the span with it.
  const line = text.replace(/[\r\n]/gu, " ");
  const longest = Math.max(0, ...[...line.matchAll(/`+/gu)].map(([run]) => run.length));
  const pad = line.startsWith("`") || line.endsWith("`") ? " " : "";
  return `${"`".repeat(longest + 1)}${pad}${line}${pad}${"`".repeat(longest + 1)}`;
}

const shortened = (text) => (text.length > ERROR_LENGTH ? `${text.slice(0, ERROR_LENGTH)}…` : text);

/** One failure as a list item: its job, its journey and test when it is one test's, and what went wrong. */
function failureItem({ job, file, test, error }) {
  const where = [file, test].filter((text) => text !== "").join(" › ");
  return where === "" ? `- ${job}: ${code(shortened(error))}` : `- ${job}: ${code(where)}\n  ${code(shortened(error))}`;
}

/**
 * A known bug's check that found the bug fixed, which fails the run until the check is made a plain test. The bug's
 * number is in a code span too: as a link, every night's comment would add a reference to the bug's own issue.
 */
function fixedItem({ job, file, test, bug }) {
  return `- ${job}: ${code(`${file} › ${test}`)}\n  ${code(bug)} no longer reproduces: make its check a plain test`;
}

/** The run's failures as a list, the first LISTED of them. */
function failureList(run) {
  const items = [...[...run.failures, ...run.unreported].map(failureItem), ...run.fixed.map(fixedItem)];
  const more = items.length - LISTED;
  return [...items.slice(0, LISTED), ...(more > 0 ? [`- and ${more} more, in the run's summary`] : [])];
}

const counts = (run) => countsLine(run.passed, run.failures.length + run.fixed.length, run.unreported.length);

function buildFailed(night) {
  return [`The nightly build of main at ${night.commit} failed, so no journey ran. [Run](${night.runUrl})`];
}

function journeysFailed(night) {
  return ["", `${counts(night.run)} [Run](${night.runUrl})`, ...reviewLines(night), "", ...failureList(night.run)];
}

/** The journey review's link and headline, as a paragraph of their own; none when the run built no review. */
function reviewLines({ review }) {
  if (review === undefined) return [];
  return ["", `[Journey review](${review.url})${review.headline === "" ? "" : `: ${review.headline.replace(/[\r\n]/gu, " ")}`}.`];
}

/**
 * The run's journey review, from --review-url and --review-headline, or undefined when there is none. Only an https
 * address with no space or parenthesis is linked: anything else would break the link's Markdown.
 */
export function journeyReview(url = "", headline = "") {
  return /^https:\/\/[^\s()]+$/u.test(url) ? { url, headline: headline.trim() } : undefined;
}

// The three texts below are everything the workflow writes on the issue. `night` is `{ build, commit, runUrl, runId,
// outcome, run, review }`: the build's version and commit, the run's address and id, what the night came to
// (nightOutcome), the journeys' results (summarizeRun) and the journey review (journeyReview), when the run built one.
// GitHub links the commit's full id, and shows its first seven characters.

/** The issue's description: the first failed night's when it opens it, then each later night's whose journeys failed. */
export function issueBody(night) {
  const what = night.outcome === "build-failed" ? buildFailed(night) : [`The release journeys failed on the latest nightly build of main, \`${night.build}\` (${night.commit}).`, ...journeysFailed(night)];
  return [...what, "", "Each night that fails, the nightly run comments here and brings this description up to that night; the first night that passes closes this issue.", "", MARKER].join("\n");
}

/** The comment of a later night that failed. */
export function failedComment(night) {
  return (night.outcome === "build-failed" ? buildFailed(night) : [`Failed again on \`${night.build}\` (${night.commit}).`, ...journeysFailed(night)]).join("\n");
}

/** The comment of the night that passed, after which the issue is closed; with the counts when every job's results were read. */
export function passedComment(night) {
  const tally = night.run.unreported.length === 0 ? `: ${counts(night.run)}` : ".";
  return [`Passed on \`${night.build}\` (${night.commit})${tally} [Run](${night.runUrl}). Closing.`, ...reviewLines(night)].join("\n");
}

/** What a night came to, from the results of the run's build and journeys: `passed`, `failed` or `build-failed`. */
export function nightOutcome(build, journeys) {
  if (build !== "success") return "build-failed";
  return journeys === "success" ? "passed" : "failed";
}

/** The answers a read is tried again after: GitHub gives them now and then, to the list of a run's jobs above all. */
const TRANSIENT = new Set([502, 503, 504]);
/** How many times a read is tried, and the first wait between two tries; each later wait is that much longer. */
const READ_ATTEMPTS = 3;
const RETRY_AFTER_MS = 2000;

/**
 * The JSON of the answer to one request; any answer but a 2xx throws. A read that gets a transient answer is tried
 * again. A write never is: one that answered 502 may have been made.
 */
async function answer(io, method, url, init) {
  for (let attempt = 1; ; attempt += 1) {
    const response = await io.fetch(url, init);
    if (response.ok) return response.json();
    // Read whether or not it is reported: a body left unread keeps its connection open. A body that cannot be read
    // changes nothing of what the status decides.
    const text = await response.text().catch((error) => `(its body could not be read: ${error.message})`);
    const again = method === "GET" && TRANSIENT.has(response.status) && attempt < READ_ATTEMPTS;
    if (!again) throw new Error(`${method} ${url} answered ${response.status} ${text}`);
    await io.wait(RETRY_AFTER_MS * attempt);
  }
}

/** A function that calls the repository's GitHub API and answers the response's JSON, as `answer` does. */
function github(io) {
  const repository = io.env.GITHUB_REPOSITORY;
  const token = io.env.GH_TOKEN || io.env.GITHUB_TOKEN;
  if (!repository || !token) throw new Error("GITHUB_REPOSITORY and GH_TOKEN (or GITHUB_TOKEN) must name the repository and a token that may write its issues");
  const headers = { accept: "application/vnd.github+json", "x-github-api-version": "2022-11-28", authorization: `Bearer ${token}`, "content-type": "application/json" };
  const api = `${io.env.GITHUB_API_URL || "https://api.github.com"}/repos/${repository}`;
  return (method, path, body) => answer(io, method, `${api}/${path}`, { method, headers, ...(body === undefined ? {} : { body: JSON.stringify(body) }) });
}

/** The open tracking issue, or undefined: the newest open issue the workflow's token opened whose body holds MARKER. */
async function openIssue(request) {
  const issues = await request("GET", `issues?state=open&creator=${encodeURIComponent(BOT)}&per_page=100`);
  // The filter is checked again here: the issues API also lists pull requests, and an issue anyone else opened with
  // the marker in it is not this workflow's to comment on or close.
  return issues.find((issue) => issue.pull_request === undefined && issue.user?.login === BOT && String(issue.body ?? "").includes(MARKER));
}

/** How many of a run's jobs are read at once: GitHub answers 502 to this list now and then, mostly on a larger page. */
const JOBS_PER_PAGE = 30;

/**
 * Whether the tracking job of run `id` succeeded, in any attempt of the run (`filter=all`; GitHub lists the latest
 * attempt's jobs otherwise): a night that reported stays reported when a later attempt's tracking job fails.
 */
async function reported(request, id) {
  for (let page = 1; ; page += 1) {
    const { jobs } = await request("GET", `actions/runs/${id}/jobs?filter=all&per_page=${JOBS_PER_PAGE}&page=${page}`);
    if (jobs.some((job) => job.name === TRACK_JOB && job.conclusion === "success")) return true;
    if (jobs.length < JOBS_PER_PAGE) return false;
  }
}

/**
 * The newer run of this run's workflow on its branch that has reported its night, or undefined. A re-run keeps its
 * run's number, so a newer number is a later night's (or a later run someone started by hand). A run has reported when
 * its tracking job succeeded: one that was cancelled, never started a job, or failed in that job said nothing of its
 * night, and one still running will report when it ends.
 */
async function newerReportedRun(request, runId) {
  const run = await request("GET", `actions/runs/${runId}`);
  const { workflow_runs: finished } = await request("GET", `actions/workflows/${run.workflow_id}/runs?branch=${encodeURIComponent(run.head_branch)}&status=completed&per_page=100`);
  for (const other of finished.filter((each) => each.run_number > run.run_number)) {
    if (await reported(request, other.id)) return { newer: other.run_number, own: run.run_number };
  }
  return undefined;
}

/** Opens, updates and comments on, or closes the tracking issue for `night`, and answers what it did. */
export async function track(night, request) {
  const later = await newerReportedRun(request, night.runId);
  if (later !== undefined) return `run ${later.newer} of this workflow has reported since this one (run ${later.own}) started, so its night is the newer one: the tracking issue is left as it is`;
  const issue = await openIssue(request);
  if (night.outcome === "passed") {
    if (issue === undefined) return "the journeys passed, and no tracking issue is open";
    await request("POST", `issues/${issue.number}/comments`, { body: passedComment(night) });
    await request("PATCH", `issues/${issue.number}`, { state: "closed", state_reason: "completed" });
    return `the journeys passed: closed #${issue.number}`;
  }
  if (issue === undefined) {
    const opened = await request("POST", "issues", { title: TITLE, body: issueBody(night) });
    return `opened #${opened.number}`;
  }
  // The description first: a comment whose write fails after it leaves the description current all the same.
  const described = night.outcome === "failed";
  if (described) await request("PATCH", `issues/${issue.number}`, { body: issueBody(night) });
  await request("POST", `issues/${issue.number}/comments`, { body: failedComment(night) });
  return described ? `updated #${issue.number}'s description and commented on it` : `commented on #${issue.number}`;
}

const OPTIONS = ["build", "commit", "run-url", "package", "journeys", "results", "jobs"];
/** Options a call may leave out or give empty: a run that built no review has no address for it. */
const OPTIONAL = ["review-url", "review-headline"];
const USAGE = `usage: node scripts/release/candidates/nightly-issue.mjs track ${OPTIONS.map((name) => `--${name} <…>`).join(" ")} ${OPTIONAL.map((name) => `[--${name} <…>]`).join(" ")}`;

class UsageError extends Error {}

function trackOptions(argv) {
  let values;
  try {
    ({ values } = parseArgs({ args: argv, options: Object.fromEntries([...OPTIONS, ...OPTIONAL].map((name) => [name, { type: "string" }])) }));
  } catch (error) {
    throw new UsageError(error instanceof Error ? error.message : String(error));
  }
  const missing = OPTIONS.filter((name) => values[name] === undefined || values[name] === "");
  if (missing.length > 0) throw new UsageError(`${missing.map((name) => `--${name}`).join(", ")} required`);
  return values;
}

/**
 * Runs `argv` and answers the exit code. `io` stands in for the GitHub API (`fetch`), the environment, the working
 * folder, the output and the wait between two tries of a read, so the tests reach no network and wait for nothing.
 */
export async function main(argv, io = {}) {
  const resolved = { fetch: io.fetch ?? globalThis.fetch, env: io.env ?? process.env, cwd: io.cwd ?? process.cwd(), print: io.print ?? ((line) => console.log(line)), wait: io.wait ?? ((ms) => new Promise((done) => setTimeout(done, ms))) };
  const [command, ...rest] = argv;
  try {
    if (command !== "track") throw new UsageError(command === undefined ? "a command is required" : `unknown command ${command}`);
    const found = trackOptions(rest);
    const jobs = found.jobs.split(",").map((job) => job.trim()).filter((job) => job !== "");
    const runId = resolved.env.GITHUB_RUN_ID;
    if (!runId) throw new Error("GITHUB_RUN_ID must name this workflow run");
    const night = { build: found.build, commit: found.commit, runUrl: found["run-url"], runId, outcome: nightOutcome(found.package, found.journeys), run: summarizeRun(resolve(resolved.cwd, found.results), jobs), review: journeyReview(found["review-url"], found["review-headline"]) };
    resolved.print(await track(night, github(resolved)));
    return 0;
  } catch (error) {
    if (!(error instanceof UsageError)) throw error;
    resolved.print(`${error.message}\n${USAGE}`);
    return 2;
  }
}

if (process.argv[1] !== undefined && import.meta.url === pathToFileURL(resolve(process.argv[1])).href) process.exitCode = await main(process.argv.slice(2));
