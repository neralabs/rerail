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
//     `gh api` (continuing through failures so one broken consumer never starves another). Dispatches nothing, with a
//     notice, when npm's `canary` of core already holds a build newer than `VERSION`: runs overlap (decision 0806), and
//     a newer run's notice must not be followed by an older one's. A registry that cannot be read fails the step before
//     anything is dispatched; re-run the job.
import { execFileSync } from "node:child_process";
import { appendFileSync, readFileSync, realpathSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { CANARY_TAG, compareVersions, readPublicDistTags } from "../dist-tags.mjs";

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..", "..");

const TARGET_PATTERN = /^[A-Za-z0-9._-]+\/[A-Za-z0-9._-]+\.ya?ml$/u;

/** What `parse` says when there is no target: nothing is notified, and the variable that would change it. */
export const NO_TARGETS_WARNING = "No downstream workflow is notified of this canary: CANARY_DISPATCH_TARGETS in the release-canary environment lists none.";

const USAGE = [
  "usage: node scripts/release/candidates/canary-dispatch.mjs <parse|dispatch>",
].join("\n");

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

/**
 * Why a run notifies nobody of core `version`: npm's `canary` of core (`distTags`, its dist-tags) holds a newer build,
 * which a newer run published. That run notifies of it once its own checks pass; this one never does, even when that
 * run fails to. Null when `version` is not older than it.
 */
export function supersededReason(version, distTags) {
  const canary = distTags[CANARY_TAG];
  if (typeof canary !== "string" || compareVersions(version, canary) >= 0) return null;
  return `Notifying nobody of ${version}: ${CANARY_TAG} already holds the newer ${canary}; its run notifies of it once its checks pass.`;
}

/**
 * Runs `parse` or `dispatch`; `io` carries env, printers, command runner, npm's dist-tag reader and the repository
 * root (whose package.json names core). Resolves to the process exit code.
 */
export async function main(
  argv,
  io = {
    env: process.env,
    print: (line) => console.log(line),
    error: (line) => console.error(line),
    run: defaultRun,
    readDistTags: readPublicDistTags,
    root: ROOT,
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

  if (command === "dispatch") {
    const core = JSON.parse(readFileSync(join(io.root, "package.json"), "utf8")).name;
    const superseded = supersededReason(env.VERSION, await io.readDistTags(core));
    if (superseded !== null) {
      print(`::notice::${superseded}`);
      if (env.GITHUB_STEP_SUMMARY) appendFileSync(env.GITHUB_STEP_SUMMARY, `${superseded}\n`);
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
    process.exitCode = await main(process.argv.slice(2));
  } catch (error) {
    console.error(`::error::${error instanceof Error ? error.message : String(error)}`);
    process.exitCode = 1;
  }
}
