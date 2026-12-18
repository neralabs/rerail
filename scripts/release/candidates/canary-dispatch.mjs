#!/usr/bin/env node
// Parses and dispatches multi-repo downstream consumer workflows for `release-canary.yml`.
//
//   parse
//     Reads `CANARY_DISPATCH_TARGETS` (comma- or newline-separated `<repo>/<workflow.yml>` entries), validates and
//     deduplicates targets and repositories preserving first-seen order, and writes `repos=<csv>` and `count=<n>` to
//     `$GITHUB_OUTPUT` (when set). With no target it warns (`::warning::` and a line in `$GITHUB_STEP_SUMMARY`) that
//     nothing is notified, naming the variable: no targets is a valid configuration, so the job stays green.
//
//   dispatch
//     Reads `CANARY_DISPATCH_TARGETS`, `GITHUB_REPOSITORY_OWNER`, and `VERSION`, and dispatches every target via
//     `gh api` (continuing through failures so one broken consumer never starves another). The workflow runs it only once
//     the release journeys passed on the canary (decision 0808). With `CANARY`, core's `canary` dist-tag as npm holds it
//     now, it dispatches nothing when that canary is newer than `VERSION`, saying so as a warning and in the step
//     summary: a re-run of an older run whose journeys failed at first must not send its canary after a newer run's.
//
//   withhold
//     For a canary the run published whose release journeys did not pass: says, as an error and in
//     `$GITHUB_STEP_SUMMARY`, that `VERSION` is on npm's `canary` tag but sent to no one downstream, because the journeys
//     came to `JOURNEYS` (their job's result), with the run (`RUN_URL`) and its journey review (`REVIEW_URL`, when the
//     run built one), and exits 1, so the run fails where everyone sees it.
import { execFileSync } from "node:child_process";
import { appendFileSync, realpathSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { compareVersions } from "../dist-tags.mjs";

const TARGET_PATTERN = /^[A-Za-z0-9._-]+\/[A-Za-z0-9._-]+\.ya?ml$/u;

/** What `parse` says when there is no target: nothing is notified, and the variable that would change it. */
export const NO_TARGETS_WARNING = "No downstream workflow is notified of this canary: CANARY_DISPATCH_TARGETS in the release-canary environment lists none.";

const USAGE = [
  "usage: node scripts/release/candidates/canary-dispatch.mjs <parse|dispatch|withhold>",
].join("\n");

/**
 * Why a notice of `version` is no longer sent, or null when it is: core's `canary` dist-tag, `canary` (empty when npm
 * has none), names a newer version, so a later run has published, and notified of, a newer canary since.
 */
export function overtakenNotice(version, canary) {
  if (!canary || compareVersions(version, canary) >= 0) return null;
  return `No downstream workflow is notified of ${version}: npm's canary is now ${canary}, a newer build, so this one is not sent after it. Run release-canary.yml again to test and send the newest.`;
}

/** What the journeys' job's result says of them, in a sentence's words. */
const JOURNEYS_CAME_TO = { failure: "failed", cancelled: "were cancelled", skipped: "did not run" };

/**
 * The step summary of a canary `version` that is published but sent to no one downstream, because its release journeys
 * came to `journeys` (their job's result), with the run's address and its journey review's, when it has one.
 */
export function withheldSummary({ version, journeys, runUrl, reviewUrl = "" }) {
  const outcome = JOURNEYS_CAME_TO[journeys] ?? `came to ${journeys || "nothing"}`;
  const review = /^https:\/\/[^\s()]+$/u.test(reviewUrl) ? ` [Journey review](${reviewUrl}).` : "";
  return `Canary \`${version}\` is published on npm under \`canary\`, but not sent downstream: the release journeys on it ${outcome}. [Journeys run](${runUrl}).${review}`;
}

function validateTargetSpec(spec) {
  if (!TARGET_PATTERN.test(spec) || spec.includes("..") || spec.startsWith("./")) {
    throw new Error(`Invalid CANARY_DISPATCH_TARGETS entry "${spec}": expected "<repo>/<workflow.yml>"`);
  }
  const [repo, workflow] = spec.split("/");
  return { repo, workflow, spec };
}

/**
 * Parses comma- and/or newline-separated `<repo>/<workflow.yml>` dispatch targets, validates each entry strictly,
 * and deduplicates both targets and repository names while preserving first-seen order.
 */
export function parseCanaryDispatchTargets(raw) {
  if (raw === null || raw === undefined) return { repos: [], targets: [] };
  if (typeof raw !== "string") {
    throw new Error("CANARY_DISPATCH_TARGETS must be a string");
  }

  const seenTargets = new Set();
  const seenRepos = new Set();
  const targets = [];
  const repos = [];

  for (const piece of raw.split(/[\r\n,]+/u)) {
    const entry = piece.trim();
    if (entry === "") continue;
    const target = validateTargetSpec(entry);
    if (seenTargets.has(target.spec)) continue;
    seenTargets.add(target.spec);
    targets.push(target);
    if (!seenRepos.has(target.repo)) {
      seenRepos.add(target.repo);
      repos.push(target.repo);
    }
  }

  return { repos, targets };
}

function defaultRun(command, args) {
  return execFileSync(command, args, {
    encoding: "utf8",
    stdio: ["ignore", "pipe", "pipe"],
  });
}

function formatError(error) {
  if (error && typeof error === "object") {
    const stderr = typeof error.stderr === "string"
      ? error.stderr.trim()
      : Buffer.isBuffer(error.stderr)
        ? error.stderr.toString("utf8").trim()
        : "";
    if (stderr !== "") return stderr;
    if (error instanceof Error) return error.message;
  }
  return String(error);
}

/**
 * Dispatches `workflow_dispatch` events for every target in `targets` (as `parseCanaryDispatchTargets` gives them)
 * under `owner` with `inputs[rerail_version]`. Attempts every target before throwing a combined error if any failed,
 * so one broken consumer never starves another. `summaryPath` is the step summary, or `""` for none.
 */
export function dispatchTargets({ owner, version, targets, run, log, errorLog, summaryPath }) {
  const dispatched = [];
  const failures = [];

  for (const target of targets) {
    const args = [
      "api",
      "--method",
      "POST",
      `repos/${owner}/${target.repo}/actions/workflows/${target.workflow}/dispatches`,
      "-f",
      "ref=main",
      "-f",
      `inputs[rerail_version]=${version}`,
    ];
    try {
      run("gh", args);
      dispatched.push(target);
      log(`Dispatched ${owner}/${target.repo}/${target.workflow} for ${version}`);
      if (summaryPath !== "") {
        appendFileSync(summaryPath, `Dispatched \`${owner}/${target.repo}/${target.workflow}\` for \`${version}\`.\n`);
      }
    } catch (error) {
      const message = formatError(error);
      failures.push({ target, message });
      errorLog(`::error::Failed to dispatch ${owner}/${target.repo}/${target.workflow} for ${version}: ${message}`);
      if (summaryPath !== "") {
        appendFileSync(summaryPath, `Failed to dispatch \`${owner}/${target.repo}/${target.workflow}\` for \`${version}\`: ${message}\n`);
      }
    }
  }

  if (failures.length > 0) {
    const details = failures
      .map(({ target, message }) => `- ${owner}/${target.repo}/${target.workflow}: ${message}`)
      .join("\n");
    throw new Error(`Failed to dispatch ${failures.length} of ${targets.length} canary target(s):\n${details}`);
  }

  return { dispatched, failures };
}

/** Runs `parse` or `dispatch`; `io` carries env, printers, and command runner. Returns the process exit code. */
export function main(
  argv,
  io = {
    env: process.env,
    print: (line) => console.log(line),
    error: (line) => console.error(line),
    run: defaultRun,
  },
) {
  const [command] = argv;
  const { env, print, error, run } = io;
  const parsed = parseCanaryDispatchTargets(env.CANARY_DISPATCH_TARGETS);

  if (command === "parse") {
    if (env.GITHUB_OUTPUT) {
      appendFileSync(env.GITHUB_OUTPUT, `repos=${parsed.repos.join(",")}\ncount=${parsed.targets.length}\n`);
    }
    if (parsed.targets.length === 0) {
      print(`::warning::${NO_TARGETS_WARNING}`);
      if (env.GITHUB_STEP_SUMMARY) appendFileSync(env.GITHUB_STEP_SUMMARY, `${NO_TARGETS_WARNING}\n`);
    }
    return 0;
  }

  if (command === "withhold") {
    const summary = withheldSummary({ version: env.VERSION, journeys: env.JOURNEYS, runUrl: env.RUN_URL, reviewUrl: env.REVIEW_URL ?? "" });
    print(`::error::${summary}`);
    if (env.GITHUB_STEP_SUMMARY) appendFileSync(env.GITHUB_STEP_SUMMARY, `${summary}\n`);
    return 1;
  }

  if (command === "dispatch") {
    const overtaken = overtakenNotice(env.VERSION, env.CANARY);
    if (overtaken !== null) {
      print(`::warning::${overtaken}`);
      if (env.GITHUB_STEP_SUMMARY) appendFileSync(env.GITHUB_STEP_SUMMARY, `${overtaken}\n`);
      return 0;
    }
    dispatchTargets({
      owner: env.GITHUB_REPOSITORY_OWNER,
      version: env.VERSION,
      targets: parsed.targets,
      run,
      log: print,
      errorLog: error,
      summaryPath: env.GITHUB_STEP_SUMMARY ?? "",
    });
    return 0;
  }

  const reason = command === undefined ? "a command is required" : `unknown command ${command}`;
  error(`${reason}\n${USAGE}`);
  return 2;
}

function startedOnThisFile() {
  if (process.argv[1] === undefined) return false;
  try {
    return realpathSync(fileURLToPath(import.meta.url)) === realpathSync(process.argv[1]);
  } catch {
    return false;
  }
}

if (startedOnThisFile()) {
  try {
    process.exitCode = main(process.argv.slice(2));
  } catch (error) {
    console.error(`::error::${error instanceof Error ? error.message : String(error)}`);
    process.exitCode = 1;
  }
}
