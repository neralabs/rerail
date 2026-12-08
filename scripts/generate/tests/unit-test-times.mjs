// Writes test/support/shards/unit-test-times.generated.ts: how long each unit test file takes in CI, per platform,
// which the time-balanced sequencer (test/support/shards/time-balanced-sequencer.ts) splits the shards by. It reads the
// logs of CI's unit test jobs (`Unit tests (k/n)` on Linux, `Unit tests (Windows, k/n)`), where vitest prints each
// file's time (` ✓ test/… (12 tests) 3456ms`), and keeps each file's median over the runs. The first shard also runs a
// step after the suite (the coverage gate, the hook integration test); its time is kept as `firstShardExtraMs`, scaled
// to test-file time by how many files that shard's suite ran side by side. Files no longer in the checkout are left
// out. Needs the GitHub CLI, signed in. With no run ids it reads the latest successful CI runs on main.
//   node scripts/generate/tests/unit-test-times.mjs [<run id>...]           # write the table locally
//   node scripts/generate/tests/unit-test-times.mjs --check [<run id>...]   # report drift without writing
import { execFileSync } from "node:child_process";
import { existsSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const ROOT = resolve(fileURLToPath(new URL("../../..", import.meta.url)));
const OUTPUT = "test/support/shards/unit-test-times.generated.ts";
/** How many of main's latest successful runs the times come from when no run is named. */
const DEFAULT_RUNS = 5;

/** A unit test job's name: `Unit tests (1/3)` on Linux, `Unit tests (Windows, 1/5)` on Windows. */
const UNIT_JOB = /^Unit tests \((?:(Windows), )?(\d+)\/(\d+)\)$/u;
const STEP = "##[group]Run ";
/** The line that ends the group in which the log echoes a step's whole command, under the step's header. */
const END_GROUP = "##[endgroup]";
/** What the step that runs the sharded suite passes vitest, on some line of its command. */
const SHARD_ARGUMENT = "--shard=";
/** vitest's line for one test file: its mark, its path, its test count, and (unless every test skipped) its time. */
const FILE_LINE = /^\s*[✓×❯↓]\s+(\S+\.(?:test|spec)\.[cm]?[jt]sx?)\s+\(\d+ tests?[^)]*\)(?:\s+(\d+(?:\.\d+)?)(ms|s))?\s*$/u;
/** vitest's summary line of a run's wall time. */
const DURATION_LINE = /^\s*Duration\s+(\d+(?:\.\d+)?)(ms|s)\b/u;
/** The timestamp the Actions log puts before each line. */
const TIMESTAMP = /^\d{4}-\d\d-\d\dT[\d:.]+Z /u;
/** The colours vitest prints, which the Actions log keeps. */
const COLOUR = /\u001b\[[\d;]*m/gu;

const milliseconds = (value, unit) => Number(value) * (unit === "s" ? 1000 : 1);

/** The platform (as `process.platform` names it) and shard of a unit test job, or undefined for any other job. */
export function unitJob(name) {
  const match = UNIT_JOB.exec(name);
  if (match === null) return undefined;
  return { platform: match[1] === "Windows" ? "win32" : "linux", shard: Number(match[2]) };
}

/** The log's lines without their timestamps and colours, cut into steps at each step's group header. */
function steps(log) {
  const cut = [[]];
  for (const raw of log.split(/\r?\n/u)) {
    const line = raw.replace(TIMESTAMP, "").replace(COLOUR, "");
    if (line.startsWith(STEP)) cut.push([]);
    cut.at(-1).push(line);
  }
  return cut;
}

/**
 * Whether a step runs the sharded suite: its command passes vitest `--shard=`. The step's header shows only the
 * command's first line, so the whole command is read, as the log echoes it up to the group's end.
 */
function runsSuite(lines) {
  if (lines[0]?.startsWith(STEP) !== true) return false;
  const end = lines.indexOf(END_GROUP);
  return lines.slice(0, end === -1 ? 1 : end).some((line) => line.includes(SHARD_ARGUMENT));
}

/** The wall time of the vitest runs in a step's lines. */
function vitestMs(lines) {
  return lines.reduce((sum, line) => {
    const duration = DURATION_LINE.exec(line);
    return duration === null ? sum : sum + milliseconds(duration[1], duration[2]);
  }, 0);
}

/**
 * What one unit test job's log says: each file's milliseconds in the sharded suite, the suite's wall time, and the
 * wall time of the vitest runs of the steps after it (zero when there are none).
 */
export function parseUnitLog(log) {
  const cut = steps(log);
  const suite = cut.findIndex(runsSuite);
  if (suite === -1) return { files: new Map(), suiteMs: 0, extraMs: 0 };
  const fileLines = cut[suite].map((line) => FILE_LINE.exec(line)).filter((match) => match !== null);
  return {
    files: new Map(fileLines.map((match) => [match[1], match[2] === undefined ? 0 : milliseconds(match[2], match[3])])),
    suiteMs: vitestMs(cut[suite]),
    extraMs: cut.slice(suite + 1).reduce((sum, lines) => sum + vitestMs(lines), 0),
  };
}

function median(values) {
  const sorted = [...values].sort((a, b) => a - b);
  const middle = Math.floor(sorted.length / 2);
  return sorted.length % 2 === 1 ? sorted[middle] : (sorted[middle - 1] + sorted[middle]) / 2;
}

/** Each file's median milliseconds over the jobs, for the files `exists` says the checkout still has. */
function fileMedians(jobs, exists) {
  const samples = new Map();
  for (const { log } of jobs) {
    for (const [path, ms] of log.files) samples.set(path, [...(samples.get(path) ?? []), ms]);
  }
  const paths = [...samples.keys()].filter(exists).sort();
  return Object.fromEntries(paths.map((path) => [path, Math.round(median(samples.get(path)))]));
}

/**
 * The median time of the steps the first shard runs after its suite, as test-file time: each scaled by how many files
 * that shard's suite ran side by side (its files' time over its wall time).
 */
function firstShardExtraMs(jobs) {
  const extras = jobs
    .filter(({ shard, log }) => shard === 1 && log.suiteMs > 0)
    .map(({ log }) => log.extraMs * ([...log.files.values()].reduce((sum, ms) => sum + ms, 0) / log.suiteMs));
  return extras.length === 0 ? 0 : Math.round(median(extras));
}

/**
 * The times file from parsed unit test jobs (`{ platform, shard, log }` with `log` from parseUnitLog), keeping only the
 * files `exists` says the checkout still has. Throws when a platform's jobs give no such file's time: a table without
 * them would weigh every file of that platform the same.
 */
export function unitTestTimes(jobs, exists) {
  const platforms = [...new Set(jobs.map((job) => job.platform))].sort();
  return Object.fromEntries(
    platforms.map((platform) => {
      const ofPlatform = jobs.filter((job) => job.platform === platform);
      const files = fileMedians(ofPlatform, exists);
      if (Object.keys(files).length === 0) {
        throw new Error(`the ${ofPlatform.length} ${platform} unit test jobs give no time for a test file this checkout has, in a step whose command passes vitest ${SHARD_ARGUMENT}`);
      }
      return [platform, { firstShardExtraMs: firstShardExtraMs(ofPlatform), files }];
    }),
  );
}

const gh = (args, options) => execFileSync("gh", ["api", ...args], {
  cwd: ROOT, encoding: "utf8", maxBuffer: 256 * 1024 * 1024, ...options,
});

/** Job logs contain terminal colours. Keep them in the captured output for the parser, not on the terminal. */
function jobLog(id) {
  const path = `repos/{owner}/{repo}/actions/jobs/${id}/logs`;
  try {
    return gh([path, "--allow-escape-sequences"], { stdio: "pipe" });
  } catch (error) {
    // Older versions of gh accept colour logs but don't know the flag. Other errors must still fail the read.
    if (!/^unknown flag: --allow-escape-sequences\r?$/mu.test(error.stderr ?? "")) throw error;
    return gh([path]);
  }
}

/** gh --paginate can put JSON objects next to each other without a separator. Skip strings when counting braces. */
function jobsPages(output) {
  const pages = [];
  let start = 0;
  let depth = 0;
  for (const { 0: token, index } of output.matchAll(/"(?:[^"\\]|\\.)*"|[{}]/gsu)) {
    if (token === "{") depth++;
    if (token !== "}") continue;
    depth--;
    if (depth !== 0) continue;
    const end = index + 1;
    pages.push(JSON.parse(output.slice(start, end)));
    start = end;
  }
  if (output.slice(start).trim() !== "") throw new SyntaxError("incomplete JSON in GitHub jobs listing");
  return pages;
}

/** Select successful unit jobs from all API pages. Keep the default page size: pages of 100 have failed. */
function runJobs(run) {
  const pages = jobsPages(gh(["--paginate", `repos/{owner}/{repo}/actions/runs/${run}/jobs`]));
  return pages.flatMap((page) => page.jobs).flatMap(({ id, name, conclusion }) => {
    if (conclusion !== "success") return [];
    const unit = unitJob(name);
    return unit === undefined ? [] : [{ id, name, unit }];
  });
}

function latestRuns(count) {
  const runs = JSON.parse(gh([`repos/{owner}/{repo}/actions/workflows/ci.yml/runs?branch=main&event=push&status=success&per_page=${count}`]));
  return runs.workflow_runs.map((run) => String(run.id));
}

/** A full set of shard numbers, using the run's matrix size even if CI's current size has changed. */
function fullMatrix(shards) {
  if (shards.length === 0) return false;
  const total = Number(shards[0][3]);
  return shards.length === total && new Set(shards.map((match) => Number(match[2]))).size === total
    && shards.every((match) => Number(match[3]) === total && Number(match[2]) >= 1 && Number(match[2]) <= total);
}

function requireFullRun(run, names) {
  const matches = names.map((name) => UNIT_JOB.exec(name)).filter(Boolean);
  if (!fullMatrix(matches.filter((match) => match[1] === undefined))
    || !fullMatrix(matches.filter((match) => match[1] === "Windows"))) {
    throw new Error(`run ${run} needs all successful Linux and Windows unit shards to check drift`);
  }
}

function readUnitJob(job, unit, check) {
  const log = parseUnitLog(jobLog(job.id));
  if (check && (log.files.size === 0 || log.suiteMs <= 0)) {
    throw new Error(`no sharded suite timings in job ${job.id} (${job.name})`);
  }
  return { ...unit, log };
}

/** The successful unit test jobs of a run, each with its platform, shard and parsed log. */
function unitJobs(run, check) {
  const jobs = runJobs(run);
  if (check) requireFullRun(run, jobs.map((job) => job.name));
  return jobs.map((job) => readUnitJob(job, job.unit, check));
}

async function checkTimes(times, runs, jobCount) {
  const { reportShardDrift } = await import("../../check/ci/unit-test-shard-drift.mjs");
  console.log(`Checked unit test times from ${jobCount} jobs of runs ${runs.join(", ")}`);
  if (!reportShardDrift(ROOT, times)) return;
  console.error(`Regenerate: node scripts/generate/tests/unit-test-times.mjs ${runs.join(" ")}`);
  process.exitCode = 1;
}

function writeTimes(times, runs, jobCount) {
  writeFileSync(join(ROOT, OUTPUT), timesModule(times, runs));
  const counts = Object.entries(times).map(([platform, { files }]) => `${platform} ${Object.keys(files).length} files`);
  console.log(`wrote ${OUTPUT} from ${jobCount} jobs of runs ${runs.join(", ")}: ${counts.join(", ")}`);
}

async function main(args) {
  const check = args[0] === "--check";
  const ids = check ? args.slice(1) : args;
  if (ids.some((id) => !/^\d+$/u.test(id))) throw new Error("expected numeric CI run IDs after optional --check");
  const runs = ids.length === 0 ? latestRuns(DEFAULT_RUNS) : ids;
  const jobs = runs.flatMap((run) => unitJobs(run, check));
  if (jobs.length === 0) throw new Error("no successful unit test jobs in the selected CI runs");
  const times = unitTestTimes(jobs, (path) => existsSync(join(ROOT, path)));
  await (check ? checkTimes : writeTimes)(times, runs, jobs.length);
}

/** The times file's text: a module of the times, saying which runs they come from. */
function timesModule(times, runs) {
  return [
    "// Generated by scripts/generate/tests/unit-test-times.mjs; do not edit.",
    "// Each unit test file's median milliseconds in CI's unit test jobs, per platform.",
    `// From CI runs ${runs.join(", ")}.`,
    'import type { TestTimes } from "./time-balanced-sequencer.js";',
    "",
    `export const UNIT_TEST_TIMES: TestTimes = ${JSON.stringify(times, null, 2)};`,
    "",
  ].join("\n");
}

if (process.argv[1] !== undefined && import.meta.url === pathToFileURL(process.argv[1]).href) await main(process.argv.slice(2));
