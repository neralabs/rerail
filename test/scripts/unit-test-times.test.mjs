import { spawnSync } from "node:child_process";
import { copyFileSync, cpSync, mkdirSync, mkdtempSync, realpathSync, symlinkSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { describe, expect, it } from "vitest";
import { compareShardTimes } from "../../scripts/check/ci/unit-test-shard-drift.mjs";
import { parseUnitLog, unitJob, unitTestTimes } from "../../scripts/generate/tests/unit-test-times.mjs";
import { removeFolderSync } from "../support/platform/remove-folder.ts";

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
  "##[endgroup]",
  " \u001b[32m✓\u001b[39m test/engine/a.test.ts \u001b[2m(45 tests)\u001b[22m\u001b[33m 353000\u001b[2mms\u001b[22m\u001b[39m",
  "\u001b[2m   Duration \u001b[22m 300.00s\u001b[2m (tests 91%)\u001b[22m",
  "##[group]Run npx vitest run integration/claude-hook-rules.test.ts",
  " \u001b[32m✓\u001b[39m integration/claude-hook-rules.test.ts \u001b[2m(3 tests)\u001b[22m 50000ms",
  "\u001b[2m   Duration \u001b[22m 60.00s\u001b[2m (tests 98%)\u001b[22m",
]);

const TEST_PATH = "test/example.test.ts";
const GENERATOR = "scripts/generate/tests/unit-test-times.mjs";
const GENERATED = "test/support/shards/unit-test-times.generated.ts";
const LOG_LINES = [
  "##[group]Run npm test -- --shard=1/1",
  ` ✓ ${TEST_PATH} (1 test) 250ms`,
  "   Duration 0.50s",
  "##[group]Run npm run test:coverage:lint-config",
  "   Duration 0.10s",
];

// Node runs this `api` script when the generator calls `gh api`. Windows needs an executable, not a shell script.
const GH_API = `
const { readFileSync } = require("node:fs");
const args = process.argv.slice(2);
const endpoint = args.find((arg) => arg.startsWith("repos/"));
const flag = args.includes("--allow-escape-sequences");
const mode = process.env.LOG_MODE;
const fail = (message) => { console.error(message); process.exit(1); };
const job = (id, name, conclusion = "success") => ({ id, name, status: "completed", conclusion });
const slurp = args.includes("--slurp");
if (mode === "older" && slurp) fail("unknown flag: --slurp");
if (mode === "older" && flag) fail("unknown flag: --allow-escape-sequences");
const jqIndex = args.findIndex((arg) => /^(?:--jq|-q)(?:=|$)/u.test(arg));
const jq = jqIndex === -1 ? undefined : args[jqIndex].split("=")[1] ?? args[jqIndex + 1];
const linux = job(7, "Unit tests (1/1)");
const firstPage = [linux, job(8, "Unit tests (2/2)", "failure"),
  ...Array.from({ length: 28 }, (_, i) => job(100 + i, 'Other job "}{ { ' + i))];
const windows = job(9, "Unit tests (Windows, 1/1)");
function jobsResponse(pages) {
  const total_count = pages.reduce((sum, jobs) => sum + jobs.length, 0);
  const selected = args.includes("--paginate") ? pages : pages.slice(0, 1);
  const responses = selected.map((jobs) => ({ total_count, jobs }));
  // gh can also project full job records, one per line, without changing which jobs a caller can select.
  if (jq === ".jobs[] | tojson" || jq === ".jobs[]") {
    for (const record of selected.flat()) console.log(JSON.stringify(record));
  } else if (slurp) {
    console.log(JSON.stringify(responses));
  } else if (jq === ".") {
    for (const page of responses) console.log(JSON.stringify(page));
  } else if (jq === undefined) {
    for (const page of responses) process.stdout.write(JSON.stringify(page));
  } else {
    fail("jq expression not modeled by this fixture: " + jq);
  }
}
if (endpoint.endsWith("/logs")) {
  if (mode === "current" && !flag) fail("the response contains terminal escape sequences; pass --allow-escape-sequences to output it anyway");
  if (mode === "unavailable" && flag) fail("gh: HTTP 403");
  if (endpoint.endsWith("/7/logs")) process.stdout.write(readFileSync("colour.log"));
  else if (endpoint.endsWith("/8/logs")) process.stdout.write(readFileSync("colour.log", "utf8").replace("250ms", "950ms"));
  else if (endpoint.endsWith("/9/logs")) process.stdout.write(readFileSync("windows.log"));
  else fail("no log in this fixture for " + endpoint);
} else {
  if (endpoint.includes("/actions/workflows/")) console.log(JSON.stringify({ workflow_runs: [{ id: 42 }] }));
  else if (endpoint.endsWith("/actions/runs/42/jobs")) jobsResponse([[linux]]);
  else if (endpoint.endsWith("/actions/runs/43/jobs")) jobsResponse([firstPage, [windows]]);
  else fail("unexpected API endpoint: " + endpoint);
}
`;

function generatorCheckout(root) {
  cpSync(new URL("../../scripts/", import.meta.url), join(root, "scripts"), { recursive: true });
  mkdirSync(dirname(join(root, GENERATED)), { recursive: true });
  writeFileSync(join(root, TEST_PATH), "");
  if (process.platform === "win32") copyFileSync(process.execPath, join(root, "gh.exe"));
  else symlinkSync(process.execPath, join(root, "gh"));
  writeFileSync(join(root, "api"), GH_API);
  const colourLog = actionsLog(LOG_LINES.map((line) => `\u001b[32m${line}\u001b[0m`));
  writeFileSync(join(root, "colour.log"), colourLog);
  writeFileSync(join(root, "windows.log"), colourLog.replace("250ms", "450ms"));
}

function runGenerator(root, mode, ...args) {
  return spawnSync(process.execPath, [GENERATOR, ...args], {
    cwd: root, encoding: "utf8", env: { PATH: root, SystemRoot: process.env.SystemRoot, LOG_MODE: mode },
  });
}

function withGeneratorCheckout(run) {
  const root = realpathSync(mkdtempSync(join(tmpdir(), "rerail-unit-test-times-")));
  try {
    generatorCheckout(root);
    run(root);
  } finally {
    removeFolderSync(root);
  }
}

describe("unit-test-times", () => {
  it.each(["current", "older"])("writes the measured timings from colour logs with %s gh", (mode) =>
    withGeneratorCheckout((root) => {
      const result = runGenerator(root, mode);
      expect(result.status, result.stderr).toBe(0);
      const { UNIT_TEST_TIMES } = createRequire(import.meta.url)(join(root, GENERATED));
      expect(UNIT_TEST_TIMES.linux.files[TEST_PATH]).toBe(250);
      // The extra step took 100 ms at 250 ms of file time per 500 ms of suite time.
      expect(UNIT_TEST_TIMES.linux.firstShardExtraMs).toBe(50);
    }));

  it.each(["current", "older"])("writes successful unit job timings from every jobs page with %s gh", (mode) =>
    withGeneratorCheckout((root) => {
      const result = runGenerator(root, mode, "43");
      expect(result.status, result.stderr).toBe(0);
      const { UNIT_TEST_TIMES } = createRequire(import.meta.url)(join(root, GENERATED));
      expect(UNIT_TEST_TIMES.linux?.files[TEST_PATH]).toBe(250);
      expect(UNIT_TEST_TIMES.win32?.files[TEST_PATH]).toBe(450);
    }));

  it("reports a job log API error instead of retrying it without the escape flag", () =>
    withGeneratorCheckout((root) => {
      const result = runGenerator(root, "unavailable");
      expect(result.status).not.toBe(0);
      expect(result.stderr).toContain("HTTP 403");
    }));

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

  it.each([
    { evenMs: 100, atBound: [50, 50, 45, 55], aboveBound: [50, 50, 44, 56] },
    { evenMs: 1000, atBound: [500, 500, 450, 550], aboveBound: [500, 500, 449, 551] },
  ])("reports drift above five percent of a $evenMs ms even split, but not at the bound", ({ atBound, aboveBound }) => {
    const files = ["a.test.ts", "b.test.ts", "c.test.ts", "d.test.ts"];
    const times = (weights) => ({
      files: Object.fromEntries(files.map((file, i) => [file, weights[i]])),
      firstShardExtraMs: 0,
    });
    const committed = times([9, 8, 7, 6]);
    // Refreshing makes the shards even. The savings are 5 or 6 ms, then 50 or 51 ms.
    expect(compareShardTimes(files, 2, committed, times(atBound)).overBudget).toBe(false);
    expect(compareShardTimes(files, 2, committed, times(aboveBound)).overBudget).toBe(true);
  });

  it("counts a newly measured slow file even when the committed table does not list it", () => {
    const committed = { firstShardExtraMs: 0, files: { "a.test.ts": 100, "b.test.ts": 90, "c.test.ts": 80 } };
    const measured = { ...committed, files: { ...committed.files, "new.test.ts": 400 } };
    const check = compareShardTimes(Object.keys(measured.files), 2, committed, measured);
    // The real split places the unlisted file with b at the median weight. Its measured load swamps that shard.
    expect(check.improvementMs).toBe(90);
    expect(check.overBudget).toBe(true);
  });

  it("refuses a platform whose jobs give no test file's time, rather than writing it with none", () => {
    const jobs = [
      { platform: "linux", shard: 1, log: { files: new Map([["a.test.ts", 5]]), suiteMs: 5, extraMs: 0 } },
      { platform: "win32", shard: 1, log: { files: new Map(), suiteMs: 0, extraMs: 0 } },
    ];
    expect(() => unitTestTimes(jobs, () => true)).toThrow(/win32/u);
  });

  it("keeps each file's median per platform, the files the checkout has, and the extra step as test-file time", () => {
    const log = (files, suiteMs = 0, extraMs = 0) => ({ files: new Map(Object.entries(files)), suiteMs, extraMs });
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
