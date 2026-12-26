import { afterEach, describe, expect, it, vi } from "vitest";
import { jobLog, latestUnitRuns, main, parseUnitLog, readTimes, runJobs, unitJob, unitTestTimes } from "../../scripts/generate/tests/unit-test-times.mjs";

afterEach(() => {
  vi.restoreAllMocks();
});

/** A unit test job's log as the Actions API returns it: a timestamp before each line, vitest's colours kept. */
function actionsLog(lines) {
  return lines.map((line, index) => `2026-11-16T20:44:${String(10 + index).padStart(2, "0")}.4996469Z ${line}`).join("\n");
}

const SHARD_ONE = actionsLog([
  "##[group]Run npm ci",
  // A file line outside the suite step counts for nothing.
  " \u001b[32m✓\u001b[39m test/elsewhere.test.ts \u001b[2m(1 test)\u001b[22m 999ms",
  "##[group]Run npm test -- --shard=1/3",
  " \u001b[32m✓\u001b[39m test/cli/a.test.ts \u001b[2m(61 tests)\u001b[22m\u001b[33m 60000ms\u001b[39m",
  "     \u001b[33m\u001b[2m✓\u001b[22m\u001b[39m waits for a busy daemon \u001b[33m 18400ms\u001b[39m",
  " \u001b[32m✓\u001b[39m test/b.test.mjs \u001b[2m(4 tests | 1 skipped)\u001b[22m 20000ms",
  " \u001b[33m↓\u001b[39m test/skipped.test.ts \u001b[2m(3 tests | 3 skipped)\u001b[22m",
  "\u001b[2m Test Files \u001b[22m 3 passed (3)",
  "\u001b[2m   Duration \u001b[22m 40.00s\u001b[2m (tests 91%, import 7%, transform 2%)\u001b[22m",
  "##[group]Run npm run test:coverage:lint-config",
  " \u001b[32m✓\u001b[39m test/cli/a.test.ts \u001b[2m(61 tests)\u001b[22m 1ms",
  "\u001b[2m   Duration \u001b[22m 10.00s\u001b[2m (tests 98%)\u001b[22m",
  "Post job cleanup.",
]);

// Shard 1 on Windows as CI logs it now: the suite step's header shows only its command's first line, and the line that
// passes vitest `--shard=` comes later in the command, echoed under the header.
const WINDOWS_SHARD_ONE = actionsLog([
  '##[group]Run read -ra tests <<< "$TESTS"',
  '\u001b[36;1mread -ra tests <<< "$TESTS"\u001b[0m',
  '\u001b[36;1mnode_modules/.bin/vitest run --dir test --shard=1/5 "$@"\u001b[0m',
  "env:",
  "  TESTS: ",
  "  UNIT: all",
  "##[endgroup]",
  " \u001b[32m✓\u001b[39m test/engine/a.test.ts \u001b[2m(45 tests)\u001b[22m\u001b[33m 353000\u001b[2mms\u001b[22m\u001b[39m",
  "\u001b[2m   Duration \u001b[22m 300.00s\u001b[2m (tests 91%)\u001b[22m",
  "##[group]Run npx vitest run integration/claude-hook-rules.test.ts",
  " \u001b[32m✓\u001b[39m integration/claude-hook-rules.test.ts \u001b[2m(3 tests)\u001b[22m 50000ms",
  "\u001b[2m   Duration \u001b[22m 60.00s\u001b[2m (tests 98%)\u001b[22m",
]);

const JOB_LOG = "repos/{owner}/{repo}/actions/jobs/7/logs";

function jobsListing(...jobs) {
  return `${jobs.map((job) => JSON.stringify(job)).join("\n")}\n`;
}

/**
 * A first shard's log of a run that select-tests gave some files: the suite ran `file` alone, with `tests` tests, then
 * the coverage gate.
 */
function selectionLog(file, ms, tests = 2) {
  return actionsLog([
    '##[group]Run read -ra tests <<< "$TESTS"',
    'npm test -- "${some[@]}" --shard=1/1 "${tests[@]}"',
    "env:",
    `  TESTS: ${file}`,
    "  UNIT: some",
    "##[endgroup]",
    ` \u001b[32m✓\u001b[39m ${file} \u001b[2m(${tests} tests)\u001b[22m ${ms}ms`,
    "\u001b[2m   Duration \u001b[22m 1.00s",
    "##[group]Run npm run test:coverage:lint-config",
    "\u001b[2m   Duration \u001b[22m 9.00s",
  ]);
}

/** A times file as the generator writes it. */
const timesFile = (times) => `export const UNIT_TEST_TIMES: TestTimes = ${JSON.stringify(times, null, 2)};\n`;

/** Whether `path` asks for ci.yml's successful pull request runs by the merge queue's bot, at any page size, and no less. */
function queueRuns(path) {
  const [where, query] = path.split("?");
  const parameters = new URLSearchParams(query);
  const asked = ["event", "actor", "status"].map((name) => parameters.get(name));
  return where === "repos/{owner}/{repo}/actions/workflows/ci.yml/runs" && asked.join(" ") === "pull_request mergify[bot] success"
    && [...parameters.keys()].sort().join(" ") === "actor event per_page status";
}

describe("unit-test-times", () => {
  it("allows escape sequences when reading a job log", () => {
    const gh = vi.fn().mockReturnValue("log");

    expect(jobLog(7, gh)).toBe("log");
    expect(gh).toHaveBeenCalledExactlyOnceWith([JOB_LOG, "--allow-escape-sequences"], { stdio: "pipe" });
  });

  it("retries a job log without the flag when gh reports it as unknown", () => {
    const gh = vi.fn().mockImplementationOnce(() => {
      throw { stderr: "unknown flag: --allow-escape-sequences\n\nUsage:  gh api <endpoint> [flags]\n" };
    }).mockReturnValueOnce("log");

    expect(jobLog(7, gh)).toBe("log");
    expect(gh.mock.calls).toEqual([
      [[JOB_LOG, "--allow-escape-sequences"], { stdio: "pipe" }],
      [[JOB_LOG]],
    ]);
  });

  it("rethrows a job log HTTP 403 without retrying", () => {
    expect.assertions(2);
    const forbidden = { stderr: "gh: HTTP 403" };
    const gh = vi.fn(() => { throw forbidden; });

    try {
      jobLog(7, gh);
    } catch (error) {
      expect(error).toBe(forbidden);
    }
    expect(gh).toHaveBeenCalledTimes(1);
  });

  it("lists jobs with gh pagination and a one-record-per-line projection", () => {
    const gh = vi.fn().mockReturnValue(jobsListing(
      { id: 7, name: "Unit tests (1/1)", conclusion: "success" },
      { id: 9, name: "Unit tests (Windows, 1/1)", conclusion: "success" },
    ));

    expect(runJobs(42, gh)).toEqual([
      { id: 7, unit: { platform: "linux", shard: 1 } },
      { id: 9, unit: { platform: "win32", shard: 1 } },
    ]);
    expect(gh).toHaveBeenCalledExactlyOnceWith([
      "--paginate", "repos/{owner}/{repo}/actions/runs/42/jobs", "--jq", ".jobs[] | tojson",
    ]);
  });

  it("keeps only successful unit jobs", () => {
    const gh = () => jobsListing(
      { id: 7, name: "Unit tests (1/2)", conclusion: "success" },
      { id: 8, name: "Unit tests (2/2)", conclusion: "failure" },
      { id: 9, name: "Build", conclusion: "success" },
    );

    expect(runJobs(42, gh)).toEqual([{ id: 7, unit: { platform: "linux", shard: 1 } }]);
  });

  it("rejects a nonnumeric run ID before calling gh", () => {
    const gh = vi.fn().mockReturnValue("");

    expect(() => main(["42", "43/jobs"], gh)).toThrow("expected numeric CI run IDs");
    expect(gh).not.toHaveBeenCalled();
  });

  it("orders workflow_dispatch and push runs newest-first, skips warm-only pushes without unit jobs, and names the escape hatch when none match", () => {
    const gh = vi.fn((args) => {
      const path = args[0] === "--paginate" ? args[1] : args[0];
      if (path.includes("event=workflow_dispatch")) {
        return JSON.stringify({ workflow_runs: [{ id: 101, created_at: "2026-12-20T01:00:00Z" }] });
      }
      if (path.includes("event=push")) {
        return JSON.stringify({
          workflow_runs: [
            { id: 202, created_at: "2026-12-21T02:00:00Z" },
            { id: 201, created_at: "2026-12-21T01:00:00Z" },
          ],
        });
      }
      if (path.includes("event=pull_request")) return JSON.stringify({ workflow_runs: [] });
      if (path.endsWith("/101/jobs")) return jobsListing({ id: 1, name: "Unit tests (1/8)", conclusion: "success" });
      if (path.endsWith("/202/jobs")) return jobsListing({ id: 2, name: "Build", conclusion: "success" });
      if (path.endsWith("/201/jobs")) return jobsListing({ id: 3, name: "Unit tests (Windows, 1/16)", conclusion: "success" });
      return "";
    });

    expect(latestUnitRuns(2, gh)).toEqual([
      { run: "201", jobs: [{ id: 3, unit: { platform: "win32", shard: 1 } }] },
      { run: "101", jobs: [{ id: 1, unit: { platform: "linux", shard: 1 } }] },
    ]);

    const emptyGh = vi.fn((args) => (args[0].includes("/runs?") ? JSON.stringify({ workflow_runs: [] }) : ""));
    expect(() => main([], emptyGh)).toThrow(/gh workflow run ci\.yml --ref main/u);
  });

  it("reads the merge queue's runs whose tree reached main, beside main's own", () => {
    const gh = vi.fn((args) => {
      const path = args[0] === "--paginate" ? args[1] : args[0];
      if (queueRuns(path)) {
        return JSON.stringify({
          workflow_runs: [
            { id: 303, created_at: "2026-12-22T03:00:00Z", head_branch: "mergify/merge-queue/a", head_commit: { tree_id: "landed" } },
            { id: 302, created_at: "2026-12-22T02:00:00Z", head_branch: "mergify/merge-queue/b", head_commit: { tree_id: "dropped" } },
            { id: 301, created_at: "2026-12-22T01:00:00Z", head_branch: "a-pull-request", head_commit: { tree_id: "landed" } },
          ],
        });
      }
      if (path.includes("/runs?")) return JSON.stringify({ workflow_runs: [{ id: 101, created_at: "2026-12-20T01:00:00Z" }] });
      if (path.startsWith("repos/{owner}/{repo}/commits?sha=main")) return JSON.stringify([{ commit: { tree: { sha: "landed" } } }]);
      return jobsListing({ id: 1, name: "Unit tests (1/8)", conclusion: "success" });
    });

    expect(latestUnitRuns(3, gh).map(({ run }) => run)).toEqual(["303", "101"]);
  });

  it("keeps the table's row for a file the named runs did not run, and its first shard's step when they ran a selection", () => {
    vi.spyOn(console, "log").mockImplementation(() => {});
    const ran = "test/ran.test.ts";
    const alsoRan = "test/also-ran.test.ts";
    const notRun = "test/not-run.test.ts";
    const answers = new Map([
      ["--paginate repos/{owner}/{repo}/actions/runs/11/jobs --jq .jobs[] | tojson", jobsListing({ id: 1, name: "Unit tests (1/1)", conclusion: "success" })],
      ["--paginate repos/{owner}/{repo}/actions/runs/12/jobs --jq .jobs[] | tojson", jobsListing({ id: 2, name: "Unit tests (1/1)", conclusion: "success" })],
      ["repos/{owner}/{repo}/actions/jobs/1/logs --allow-escape-sequences", selectionLog(ran, 12)],
      ["repos/{owner}/{repo}/actions/jobs/2/logs --allow-escape-sequences", selectionLog(alsoRan, 24)],
    ]);
    const previous = {
      linux: { firstShardExtraMs: 50, files: { [ran]: 10, [alsoRan]: 20, [notRun]: 30 } },
      win32: { firstShardExtraMs: 70, files: { [notRun]: 40 } },
    };
    const written = [];

    const file = { read: () => timesFile(previous), write: (text) => written.push(text) };
    main(["11", "12"], (args) => answers.get(args.join(" ")), file, () => [ran, alsoRan, notRun]);

    expect(written.map(readTimes)).toEqual([{
      linux: { firstShardExtraMs: 50, files: { [ran]: 12, [alsoRan]: 24, [notRun]: 30 } },
      win32: { firstShardExtraMs: 70, files: { [notRun]: 40 } },
    }]);
  });

  // GitHub numbers runs in the order they start, so run 14 is the newest, though it is named neither first nor last, and
  // run 9 the oldest, though as text it sorts after the others. Run 13 is the first after two of the files changed: each
  // takes its median from runs 13 and 14, the one that grew and the one split, though more runs timed them as they were.
  // The steady file ran as many tests in every run, so its median comes from all five.
  it("weighs a file from the runs that ran as many of its tests as its newest run did", () => {
    vi.spyOn(console, "log").mockImplementation(() => {});
    const grown = "test/grown.test.ts";
    const split = "test/split.test.ts";
    const steady = "test/steady.test.ts";
    const runs = {
      9: [selectionLog(grown, 10, 2), selectionLog(split, 100, 6), selectionLog(steady, 20, 3)],
      11: [selectionLog(grown, 11, 2), selectionLog(split, 110, 6), selectionLog(steady, 21, 3)],
      12: [selectionLog(grown, 12, 2), selectionLog(split, 120, 6), selectionLog(steady, 22, 3)],
      13: [selectionLog(grown, 30, 6), selectionLog(split, 12, 2), selectionLog(steady, 50, 3)],
      14: [selectionLog(grown, 40, 6), selectionLog(split, 16, 2), selectionLog(steady, 60, 3)],
    };
    const answers = new Map(Object.entries(runs).flatMap(([run, logs]) => [
      [
        `--paginate repos/{owner}/{repo}/actions/runs/${run}/jobs --jq .jobs[] | tojson`,
        jobsListing(...logs.map((_, shard) => ({ id: `${run}${shard}`, name: `Unit tests (${shard + 1}/3)`, conclusion: "success" }))),
      ],
      ...logs.map((log, shard) => [`repos/{owner}/{repo}/actions/jobs/${run}${shard}/logs --allow-escape-sequences`, log]),
    ]));
    const written = [];
    const previous = { linux: { firstShardExtraMs: 50, files: { [grown]: 10, [split]: 100, [steady]: 25 } } };
    const file = { read: () => timesFile(previous), write: (text) => written.push(text) };

    main(["11", "14", "13", "9", "12"], (args) => answers.get(args.join(" ")), file, () => [grown, split, steady]);

    expect(written.map(readTimes)).toEqual([{ linux: { firstShardExtraMs: 50, files: { [grown]: 35, [split]: 14, [steady]: 22 } } }]);
  });

  // The checkout has test/scripts/ensure-sqlite.test.mjs, and vitest.config.ts excludes it, so no run times it again.
  it("drops the row of a file the checkout has but no unit run collects", () => {
    vi.spyOn(console, "log").mockImplementation(() => {});
    const ran = "test/scripts/unit-test-times.test.mjs";
    const excluded = "test/scripts/ensure-sqlite.test.mjs";
    const answers = new Map([
      ["--paginate repos/{owner}/{repo}/actions/runs/11/jobs --jq .jobs[] | tojson", jobsListing({ id: 1, name: "Unit tests (1/1)", conclusion: "success" })],
      ["repos/{owner}/{repo}/actions/jobs/1/logs --allow-escape-sequences", selectionLog(ran, 12)],
    ]);
    const written = [];
    const file = { read: () => timesFile({ linux: { firstShardExtraMs: 50, files: { [ran]: 10, [excluded]: 30 } } }), write: (text) => written.push(text) };

    main(["11"], (args) => answers.get(args.join(" ")), file, () => [ran]);

    expect(written.map(readTimes)).toEqual([{ linux: { firstShardExtraMs: 50, files: { [ran]: 12 } } }]);
  });

  it("knows the unit test jobs by name, and each one's platform and shard", () => {
    expect(unitJob("Unit tests (2/3)")).toEqual({ platform: "linux", shard: 2 });
    expect(unitJob("Unit tests (Windows, 1/5)")).toEqual({ platform: "win32", shard: 1 });
    expect(unitJob("Unit tests")).toBeUndefined();
    expect(unitJob("Rust engine (tests, the rest)")).toBeUndefined();
  });

  it("reads each file's time from the suite step alone, and the steps after it as extra time", () => {
    const log = parseUnitLog(SHARD_ONE);
    expect(Object.fromEntries(log.files)).toEqual({ "test/cli/a.test.ts": 60000, "test/b.test.mjs": 20000, "test/skipped.test.ts": 0 });
    expect(log.suiteMs).toBe(40000);
    expect(log.extraMs).toBe(10000);
  });

  it("knows the suite step by the --shard= of its command, on any line of a command of several lines", () => {
    const log = parseUnitLog(WINDOWS_SHARD_ONE);
    expect(Object.fromEntries(log.files)).toEqual({ "test/engine/a.test.ts": 353000 });
    expect(log.suiteMs).toBe(300000);
    expect(log.extraMs).toBe(60000);
  });

  it("reads a suite step that echoes UNIT: all as a run of every file, and one that echoes UNIT: some as a selection", () => {
    expect(parseUnitLog(WINDOWS_SHARD_ONE).selected).toBe(false);
    expect(parseUnitLog(selectionLog("test/a.test.ts", 1)).selected).toBe(true);
  });

  it("refuses a platform whose jobs give no test file's time, rather than writing it with none", () => {
    const jobs = [
      { platform: "linux", shard: 1, log: { files: new Map([["a.test.ts", 5]]), tests: new Map([["a.test.ts", 1]]), suiteMs: 5, extraMs: 0 } },
      { platform: "win32", shard: 1, log: { files: new Map(), suiteMs: 0, extraMs: 0 } },
    ];
    expect(() => unitTestTimes(jobs, () => true)).toThrow(/win32/u);
    const previous = { win32: { firstShardExtraMs: 0, files: { "test/a.test.ts": 5 } } };
    expect(() => unitTestTimes(jobs, () => true, previous)).toThrow(/win32/u);
  });

  it("names the times file when it holds no table", () => {
    expect(() => readTimes("export const TIMES = {};\n")).toThrow("test/support/shards/unit-test-times.generated.ts holds no `export const UNIT_TEST_TIMES: TestTimes = {...};`");
  });

  it("keeps each file's median per platform, the files the checkout has, and the extra step as test-file time", () => {
    const log = (files, suiteMs = 0, extraMs = 0) => ({
      files: new Map(Object.entries(files)), tests: new Map(Object.keys(files).map((path) => [path, 1])), suiteMs, extraMs,
    });
    const jobs = [
      { platform: "linux", shard: 1, log: log({ "a.test.ts": 30, "gone.test.ts": 5 }, 20, 10) },
      { platform: "linux", shard: 2, log: log({ "a.test.ts": 10, "b.test.ts": 7 }) },
      { platform: "linux", shard: 1, log: log({ "a.test.ts": 20 }, 10, 4) },
      { platform: "win32", shard: 1, log: log({ "a.test.ts": 90 }) },
    ];
    // Shard 1's suite ran 35 ms of files in 20 ms, then 20 ms in 10 ms: its extra steps count 10 × 1.75 and 4 × 2.
    expect(unitTestTimes(jobs, (path) => path !== "gone.test.ts")).toEqual({
      linux: { firstShardExtraMs: 13, files: { "a.test.ts": 20, "b.test.ts": 7 } },
      win32: { firstShardExtraMs: 0, files: { "a.test.ts": 90 } },
    });
  });
});
