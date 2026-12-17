#!/usr/bin/env node
// Lets one run of release-canary.yml at a time go past its first job, and a newer run supersede an older one that has
// not started publishing (decision 0806).
//
//   gate
//     Reads GITHUB_REPOSITORY, GITHUB_RUN_ID and GITHUB_EVENT_NAME, and lists the runs of this run's workflow that are
//     older (a lower run number) and not completed. For each, it cancels the run when that run has started no job that
//     publishes (PUBLISHING_JOBS) and this run may supersede it, and then waits until it has completed; a run it may not
//     cancel it waits for. A manual run (`workflow_dispatch`) supersedes any older run, a nightly one (`schedule`) only an
//     older nightly one: its plan may find nothing to publish, and a manual run publishes regardless, so a nightly run
//     never cancels one. So a run's plan reads npm only after every older run has published or stopped: no two runs
//     plan the same canary number (nextCanaryNumber), and an older run's downstream notice never follows a newer one's.
//     Reads and cancels through `gh api` (GH_TOKEN, with `actions: write`), every 30 s while it waits.
import { execFileSync } from "node:child_process";
import { realpathSync } from "node:fs";
import { setTimeout as sleep } from "node:timers/promises";
import { fileURLToPath } from "node:url";

/** The names of release-canary.yml's jobs that publish to npm: a run that has started one is never cancelled. */
export const PUBLISHING_JOBS = Object.freeze(["Publish canary to npmjs", "Publish pack canaries to npmjs"]);

/** How often the gate reads an older run again while it waits for it to complete. */
const POLL_MS = 30_000;

const USAGE = "usage: node scripts/release/candidates/canary-supersede.mjs gate";

/** Whether a job (a `GET .../runs/{id}/jobs` entry) has started: running, waiting on its environment, or done. */
const started = (job) => job.status === "in_progress" || job.status === "waiting" || (job.status === "completed" && job.conclusion !== "skipped");

/** Whether run `jobs` (its jobs, as the API lists them) has started a job that publishes. */
export const publishing = (jobs) => jobs.some((job) => PUBLISHING_JOBS.includes(job.name) && started(job));

/**
 * What a run of event `event` does about older run `older` (`{ event }`) that has `jobs`: `wait` when that run has
 * started publishing or is one this run may not supersede (a manual run, for a nightly one), else `cancel`.
 */
export function gateAction(event, older, jobs) {
  if (publishing(jobs)) return "wait";
  return event === "workflow_dispatch" || older.event === "schedule" ? "cancel" : "wait";
}

/**
 * Cancels each older run of the workflow that is not completed and gateAction lets this run supersede, then waits until
 * every one of them has completed. `io.gh(path, method?)` calls the GitHub API and resolves to its JSON (null for no
 * body), `io.sleep(ms)` waits, `io.print` logs.
 */
export async function gate({ repository, runId, event }, io) {
  const run = await io.gh(`repos/${repository}/actions/runs/${runId}`);
  const { workflow_runs: runs } = await io.gh(`repos/${repository}/actions/workflows/${run.workflow_id}/runs?per_page=100`);
  const older = runs.filter((other) => other.run_number < run.run_number && other.status !== "completed").sort((a, b) => a.run_number - b.run_number);
  const label = (other) => `run ${other.run_number} (${other.event}, ${other.html_url})`;
  for (const other of older) {
    const { jobs } = await io.gh(`repos/${repository}/actions/runs/${other.id}/jobs?per_page=100`);
    if (gateAction(event, other, jobs) === "cancel") {
      io.print(`Cancelling ${label(other)}: it has not started publishing, and this run supersedes it`);
      try {
        await io.gh(`repos/${repository}/actions/runs/${other.id}/cancel`, "POST");
      } catch (error) {
        // GitHub refuses to cancel a run that completed since it was listed.
        if ((await io.gh(`repos/${repository}/actions/runs/${other.id}`)).status !== "completed") throw error;
      }
    } else {
      io.print(`Waiting for ${label(other)}: ${publishing(jobs) ? "it has started publishing" : "a nightly run never cancels a manual one"}`);
    }
  }
  for (const other of older) {
    while ((await io.gh(`repos/${repository}/actions/runs/${other.id}`)).status !== "completed") await io.sleep(POLL_MS);
    io.print(`${label(other)} has completed`);
  }
  if (older.length === 0) io.print("No older run is in progress");
}

function ghApi(path, method = "GET") {
  const output = execFileSync("gh", ["api", "--method", method, path], { encoding: "utf8", stdio: ["ignore", "pipe", "inherit"] });
  return output.trim() === "" ? null : JSON.parse(output);
}

/** Runs `gate`; `io` carries the environment, the GitHub API caller, the pause and the printer. Resolves to the exit code. */
export async function main(argv, io = { env: process.env, gh: async (path, method) => ghApi(path, method), sleep, print: (line) => console.log(line) }) {
  if (argv.length !== 1 || argv[0] !== "gate") {
    io.print(USAGE);
    return 2;
  }
  const { GITHUB_REPOSITORY: repository, GITHUB_RUN_ID: runId, GITHUB_EVENT_NAME: event } = io.env;
  await gate({ repository, runId, event }, io);
  return 0;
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
  process.exitCode = await main(process.argv.slice(2));
}
