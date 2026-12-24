// Writes test/support/shards/unit-test-times.generated.ts: how long each unit test file takes in CI, per platform,
// which the time-balanced sequencer (test/support/shards/time-balanced-sequencer.ts) splits the shards by. It reads the
// logs of CI's unit test jobs (`Unit tests (k/n)` on Linux, `Unit tests (Windows, k/n)`), where vitest prints each
// file's time (` ✓ test/… (12 tests) 3456ms`), and keeps each file's median over the runs. The first shard also runs a
// step after the suite (the coverage gate, the hook integration test); its time is kept as `firstShardExtraMs`, scaled
// to test-file time by how many files that shard's suite ran side by side. Files no longer in the checkout are left
// out. Needs the GitHub CLI, signed in. With no run ids it reads main's latest successful CI runs that ran unit tests
// (combining `workflow_dispatch` and `push` on main and the merge queue's runs whose tree reached main, newest first).
//   node scripts/generate/tests/unit-test-times.mjs [<run id>...]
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

const callGh = (args, options) => execFileSync("gh", ["api", ...args], {
  cwd: ROOT, encoding: "utf8", maxBuffer: 256 * 1024 * 1024, ...options,
});

export function jobLog(id, gh = callGh) {
  const path = `repos/{owner}/{repo}/actions/jobs/${id}/logs`;
  try {
    // Pipe stderr so an older gh's unknown flag error can be read without echoing it.
    return gh([path, "--allow-escape-sequences"], { stdio: "pipe" });
  } catch (error) {
    // Older versions of gh accept colour logs but don't know the flag. Other errors must still fail the read.
    if (!/^unknown flag: --allow-escape-sequences$/mu.test(error.stderr ?? "")) throw error;
    return gh([path]);
  }
}

/** Select successful unit jobs from all API pages. Keep the default page size: pages of 100 have failed. */
export function runJobs(run, gh = callGh) {
  const lines = gh(["--paginate", `repos/{owner}/{repo}/actions/runs/${run}/jobs`, "--jq", ".jobs[] | tojson"]);
  return lines.split("\n").filter(Boolean).map((line) => JSON.parse(line)).flatMap(({ id, name, conclusion }) => {
    if (conclusion !== "success") return [];
    const unit = unitJob(name);
    return unit === undefined ? [] : [{ id, unit }];
  });
}

function runsOf(query, gh) {
  const runs = JSON.parse(gh([`repos/{owner}/{repo}/actions/workflows/ci.yml/runs?${query}&status=success`]));
  return (runs.workflow_runs ?? []).map((run) => ({ id: String(run.id), createdAt: run.created_at ?? "", branch: run.head_branch ?? "", tree: run.head_commit?.tree_id }));
}

/** The branch prefix of the merge queue's draft pull requests (.mergify.yml), whose CI runs every unit test. */
const QUEUE_BRANCH = "mergify/merge-queue/";

/**
 * The merge queue's successful runs whose tree reached main: the queue squashes each pull request onto main, so the
 * commit it tested is not on main, but its tree is that of the commit that landed its batch. Since pushes to main
 * run no unit tests (ci.yml's `main-warm-only`), these are main's newest test times.
 */
function queueRunsOnMain(count, gh) {
  const queued = runsOf(`event=pull_request&actor=mergify%5Bbot%5D&per_page=${count}`, gh).filter((run) => run.branch.startsWith(QUEUE_BRANCH));
  if (queued.length === 0) return [];
  const trees = new Set(JSON.parse(gh(["repos/{owner}/{repo}/commits?sha=main&per_page=100"])).map((commit) => commit.commit?.tree?.sha));
  return queued.filter((run) => trees.has(run.tree));
}

/**
 * Recent successful CI runs of main's code that actually ran unit test jobs, merging `workflow_dispatch` and `push`
 * runs on main and the merge queue's runs whose tree reached main, sorted newest-first so warm-only `push: main` runs
 * are skipped without letting stale dispatches beat newer full runs.
 */
export function latestUnitRuns(count, gh = callGh) {
  const byId = new Map();
  const main = ["workflow_dispatch", "push"].flatMap((event) => runsOf(`branch=main&event=${event}&per_page=${count * 2}`, gh));
  for (const run of [...main, ...queueRunsOnMain(count * 4, gh)]) {
    if (!byId.has(run.id)) byId.set(run.id, run);
  }
  const candidates = [...byId.values()].sort((a, b) => b.createdAt.localeCompare(a.createdAt) || Number(b.id) - Number(a.id));
  const matched = [];
  for (const { id: run } of candidates) {
    const jobs = runJobs(run, gh);
    if (jobs.length === 0) continue;
    matched.push({ run, jobs });
    if (matched.length >= count) return matched;
  }
  return matched;
}

/** The successful unit test jobs of a run, each with its platform, shard and parsed log. */
function unitJobs(run, gh, prelisted) {
  const listed = prelisted ?? runJobs(run, gh);
  return listed.map(({ id, unit }) => ({ ...unit, log: parseUnitLog(jobLog(id, gh)) }));
}

function writeTimes(times, runs, jobCount) {
  writeFileSync(join(ROOT, OUTPUT), timesModule(times, runs));
  const counts = Object.entries(times).map(([platform, { files }]) => `${platform} ${Object.keys(files).length} files`);
  console.log(`wrote ${OUTPUT} from ${jobCount} jobs of runs ${runs.join(", ")}: ${counts.join(", ")}`);
}

export function main(ids, gh = callGh) {
  if (ids.some((id) => !/^\d+$/u.test(id))) throw new Error("expected numeric CI run IDs");
  let runs;
  let jobs;
  if (ids.length === 0) {
    const matched = latestUnitRuns(DEFAULT_RUNS, gh);
    runs = matched.map(({ run }) => run);
    jobs = matched.flatMap(({ run, jobs: prelisted }) => unitJobs(run, gh, prelisted));
    if (jobs.length === 0) {
      throw new Error("no successful unit test jobs in main's recent CI runs; dispatch a full run (`gh workflow run ci.yml --ref main`) or pass run IDs");
    }
  } else {
    runs = ids;
    jobs = runs.flatMap((run) => unitJobs(run, gh));
    if (jobs.length === 0) throw new Error(`no successful unit test jobs in runs ${runs.join(", ")}`);
  }
  const times = unitTestTimes(jobs, (path) => existsSync(join(ROOT, path)));
  writeTimes(times, runs, jobs.length);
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

if (process.argv[1] !== undefined && import.meta.url === pathToFileURL(process.argv[1]).href) main(process.argv.slice(2));
