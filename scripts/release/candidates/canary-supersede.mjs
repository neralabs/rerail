#!/usr/bin/env node
// Lets one run of release-canary.yml at a time go past its first job, and a newer run supersede an older one that has
// not started publishing (decision 0806).
//
//   gate
//     Reads GITHUB_REPOSITORY, GITHUB_RUN_ID and GITHUB_EVENT_NAME, and lists the runs of this run's workflow on `main`
//     of this repository, nightly or manual, that are not completed and are ahead of this one: their gate job (GATE_JOB)
//     started before this run's, the lower run id first in the same second. That orders runs by when they reach the
//     gate, so a re-run of an older run queues behind a newer run already past it, and two gates never wait for each
//     other. For each run ahead, it cancels the run when that run has started no job that publishes (PUBLISHING_JOBS)
//     and this run may supersede it, and then waits until it has completed; a run it may not cancel it waits for. A
//     manual run (`workflow_dispatch`) supersedes any run, a nightly one (`schedule`) only a nightly one: its plan may
//     find nothing to publish, and a manual run publishes regardless, so a nightly run never cancels one. So a run's
//     plan reads npm only after every run ahead has published or stopped (a run ahead re-run meanwhile has a gate of its
//     own, behind this one, so it waits no longer for that run): no two runs plan the same canary number
//     (nextCanaryNumber), and an earlier run's downstream notice never follows a later one's. Reads and cancels through
//     `gh api` (GH_TOKEN, with `actions: write`), every 30 s while it waits.
import { execFileSync } from "node:child_process";
import { realpathSync } from "node:fs";
import { setTimeout as sleep } from "node:timers/promises";
import { fileURLToPath } from "node:url";

/** The name of release-canary.yml's first job, which runs this gate. */
export const GATE_JOB = "Wait for or supersede older runs";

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
 * What a run of event `event` does about run `ahead` (`{ event }`) that has `jobs`: `wait` when that run has started
 * publishing or is one this run may not supersede (a manual run, for a nightly one), else `cancel`.
 */
export function gateAction(event, ahead, jobs) {
  if (publishing(jobs)) return "wait";
  return event === "workflow_dispatch" || ahead.event === "schedule" ? "cancel" : "wait";
}

/** When run `jobs` started its gate job (an ISO time, which sorts as text), or undefined when it has not yet. */
const gateStart = (jobs) => jobs.find((job) => job.name === GATE_JOB && job.status !== "queued")?.started_at;

/**
 * Cancels each run of the workflow ahead of this one that is not completed and gateAction lets this run supersede, then
 * waits until every one of them has completed. `io.gh(path, method?)` calls the GitHub API and resolves to its JSON
 * (null for no body), `io.sleep(ms)` waits, `io.print` logs.
 */
export async function gate({ repository, runId, event }, io) {
  const run = await io.gh(`repos/${repository}/actions/runs/${runId}`);
  const jobsOf = async (id) => (await io.gh(`repos/${repository}/actions/runs/${id}/jobs?per_page=100`)).jobs;
  const own = gateStart(await jobsOf(run.id));
  const { workflow_runs: runs } = await io.gh(`repos/${repository}/actions/workflows/${run.workflow_id}/runs?branch=main&per_page=100`);
  const ahead = [];
  for (const other of runs) {
    if (other.id === run.id || other.status === "completed" || other.head_repository?.full_name !== repository) continue;
    if (other.event !== "schedule" && other.event !== "workflow_dispatch") continue;
    const jobs = await jobsOf(other.id);
    const start = gateStart(jobs);
    if (start === undefined || start > own || (start === own && other.id > run.id)) continue;
    ahead.push({ other, jobs, attempt: other.run_attempt });
  }
  const label = (other) => `run ${other.run_number} (${other.event}, ${other.html_url})`;
  for (const { other, jobs } of ahead) {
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
  // A run re-run since keeps its id with a new attempt, which runs a gate of its own, behind this one: so this one
  // stops waiting for it, or both would wait for each other.
  for (const { other, attempt } of ahead) {
    for (;;) {
      const now = await io.gh(`repos/${repository}/actions/runs/${other.id}`);
      if (now.status === "completed" || now.run_attempt !== attempt) break;
      await io.sleep(POLL_MS);
    }
    io.print(`${label(other)} has completed`);
  }
  if (ahead.length === 0) io.print("No run ahead of this one is in progress");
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
