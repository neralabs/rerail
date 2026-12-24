/**
 * The times CI's unit shards split by (unit-test-times.generated.ts) name no test file over twice a shard's share.
 * Vitest runs one file's cases in turn on one worker, so a shard ends no sooner than its longest file, and no split of
 * the files can shorten that shard: such a file is split into files the shards run side by side, as
 * test/upgrade/migrate-properties-<n>.test.ts share their seeds.
 */
import { existsSync, readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { parse } from "yaml";
import { SHARDS } from "../../../scripts/check/ci/test-selection.mjs";
import { platformTimes, runMs } from "./shard-split.ts";
import { UNIT_TEST_TIMES } from "./unit-test-times.generated.ts";

const ROOT = new URL("../../../", import.meta.url);

/**
 * How many shares a file may weigh, a share being one worker's part of a run of every file the checkout has (the first
 * shard's step with it) over a unit job's shards and their workers. In CI's whole unit runs on a fork, a Windows file
 * of 1.1 shares or more ended its shard in 87% of jobs, and one of 2 or more ended after every other shard of its run
 * in all 57. The five runs of the table from 24 November to 21 December 2026 put no file over 1.8 shares by the spread
 * of their runs' times alone.
 */
const MOST_SHARES = 2;

/** Files over the line that wait for a change already open, each with why. */
const HELD = { "test/cli/headless-scan.test.ts": "an open pull request (#1744) changes it; its split follows that change" };

/** Each unit job of ci.yml by its key in SHARDS, and the platform its times are recorded under. */
const JOBS = { linux: { job: "unit", platform: "linux" }, windows: { job: "unit-windows", platform: "win32" } };

const WORKFLOW = parse(readFileSync(new URL(".github/workflows/ci.yml", ROOT), "utf8"));

/**
 * A shard's vitest workers: the `--maxWorkers` of the step that runs the shard, else vitest's default for a run, its
 * runner's cores less one.
 */
function shardWorkers({ "runs-on": runner, steps }) {
  const suite = steps.find((step) => step.run?.includes("--shard="));
  const capped = /--maxWorkers[= ](\d+)/u.exec(suite.run);
  if (capped) return Number(capped[1]);
  const cores = /-(\d+)-cores$/u.exec(runner);
  if (!cores) throw new Error(`runner ${runner} names no core count, so its shards' workers are not known`);
  return Number(cores[1]) - 1;
}

/** Each file the checkout has whose time on a unit job is more than MOST_SHARES of that job's shares. */
function heavyFiles() {
  return Object.entries(JOBS).flatMap(([key, { job, platform }]) => {
    const times = platformTimes(UNIT_TEST_TIMES, platform);
    const files = Object.keys(times.files).filter((path) => existsSync(new URL(path, ROOT)));
    const share = runMs(files, times) / (SHARDS[key] * shardWorkers(WORKFLOW.jobs[job]));
    const heavy = files.filter((path) => times.files[path] > MOST_SHARES * share);
    return heavy.map((path) => ({ path, platform, shares: Math.round((100 * times.files[path]) / share) / 100 }));
  });
}

describe("the unit test times", () => {
  it("name no file over twice a shard's share but those held for an open change", () => {
    const over = heavyFiles().filter(({ path }) => !Object.hasOwn(HELD, path));
    const named = over.map(({ path, platform, shares }) => `${path} (${shares} shares on ${platform})`).join(", ");
    expect(over, `split ${named} into files that each weigh at most twice a shard's share`).toEqual([]);
  });

  it("hold a file only while it is over the line", () => {
    const over = new Set(heavyFiles().map(({ path }) => path));
    expect(Object.keys(HELD).filter((path) => !over.has(path)), "remove each from HELD: it is under the line").toEqual([]);
  });
});
