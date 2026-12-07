/**
 * The conformance check spread over shards (conformance/languages/shards.ts): every job runs in exactly one shard, and a
 * report is made only from a result for every job, each from one shard of the same plan. A worker that does not answer
 * a request within the pool's time limit fails the pool, naming the request; a closed pool stops a worker still on one,
 * sends no request waiting, sets no limit, and refuses a request asked after.
 */
import { mkdtempSync, readFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { fileURLToPath } from "node:url";
import { afterEach, describe, expect, it, onTestFinished, vi } from "vitest";

import type { JobResult } from "../../conformance/languages/runner.js";
import { parseShard, readResults, shardJobs, WorkerPool, writeResults, type JobOutline } from "../../conformance/languages/shards.js";
import { removeFolderSync } from "../support/platform/remove-folder.js";

const SILENT_WORKER = fileURLToPath(new URL("../support/processes/silent-conformance-worker.mjs", import.meta.url));

/** Fixture units of three languages, interleaved as test files interleave them, then sample rules of uneven weight. */
const JOBS: JobOutline[] = [
  ...Array.from({ length: 97 }, (_, index): JobOutline => ({ source: "fixtures", weight: 1 + (index % 7), group: ["", "es5", "module"][index % 3]! })),
  ...Array.from({ length: 23 }, (_, index): JobOutline => ({ source: "samples", weight: index === 5 ? 500 : 3 + index, group: "" })),
];

describe("shardJobs", () => {
  it("runs every job in exactly one shard, whatever the number of shards", () => {
    for (let count = 1; count <= 9; count += 1) {
      const ran = Array.from({ length: count }, (_, index) => shardJobs(JOBS, { index: index + 1, count }).flat()).flat();
      expect(ran.toSorted((a, b) => a - b), `${count} shard(s)`).toEqual(JOBS.map((_, index) => index));
    }
  });

  it("runs a source's jobs grouped by group, groups in order of first appearance", () => {
    const rank = new Map<string, number>();
    for (const job of JOBS.filter(entry => entry.source === "fixtures")) if (!rank.has(job.group)) rank.set(job.group, rank.size);
    for (let index = 1; index <= 3; index += 1) {
      const [fixtures] = shardJobs(JOBS, { index, count: 3 });
      const ranks = fixtures!.map(job => rank.get(JOBS[job]!.group)!);
      expect(ranks, `shard ${index}`).toEqual(ranks.toSorted((a, b) => a - b));
    }
  });
});

describe("parseShard", () => {
  it("takes k/n with 1 ≤ k ≤ n and refuses anything else", () => {
    expect(parseShard("3/8")).toEqual({ index: 3, count: 8 });
    for (const text of ["0/2", "3/2", "2", "1/0", "a/b"]) expect(() => parseShard(text), text).toThrow(/--shard takes/u);
  });
});

describe("readResults", () => {
  let directory: string | undefined;
  afterEach(() => {
    if (directory !== undefined) removeFolderSync(directory);
  });
  const result = (job: number): JobResult => ({ errors: [`job ${job}`], workspaces: [] });

  it("puts every shard's results back in job order", () => {
    directory = mkdtempSync(join(tmpdir(), "rerail-shards-"));
    writeResults(directory, "pack", { index: 1, count: 2 }, 4, [3, 0], [result(3), result(0)]);
    writeResults(directory, "pack", { index: 2, count: 2 }, 4, [1, 2], [result(1), result(2)]);
    expect(readResults(directory, "pack", 4).map(entry => entry.errors[0])).toEqual(["job 0", "job 1", "job 2", "job 3"]);
  });

  it("refuses a job no shard ran, a job two shards ran, and results of another plan", () => {
    directory = mkdtempSync(join(tmpdir(), "rerail-shards-"));
    writeResults(directory, "pack", { index: 1, count: 2 }, 3, [0, 1], [result(0), result(1)]);
    expect(() => readResults(directory!, "pack", 3)).toThrow(/no shard .* has results for job 2 of 3/u);
    writeResults(directory, "pack", { index: 2, count: 2 }, 3, [1, 2], [result(1), result(2)]);
    expect(() => readResults(directory!, "pack", 3)).toThrow(/job 1 has results from another shard too/u);
    expect(() => readResults(directory!, "pack", 4)).toThrow(/results of a plan of 3 job\(s\); this one has 4/u);
  });
});

describe("WorkerPool's request limit", () => {
  it("fails a request its worker has not answered in time, naming the request, and every request after it", async () => {
    const pool = new WorkerPool({ size: 1, requestLimitMs: 300, worker: SILENT_WORKER });
    const asked = pool.own(join(tmpdir(), "some-pack"));
    await expect(asked).rejects.toThrow(/^a conformance worker \(pid \d+\) did not answer own some-pack in 0\.005 minute\(s\)$/u);
    await expect(pool.own(join(tmpdir(), "other-pack"))).rejects.toThrow(/did not answer own some-pack/u);
  });

  it("stops a worker still on a request once closed, and leaves no limit to fail that request", async () => {
    const directory = mkdtempSync(join(tmpdir(), "rerail-pool-"));
    const pidFile = join(directory, "pid");
    vi.stubEnv("SILENT_WORKER_PID", pidFile);
    onTestFinished(() => {
      vi.unstubAllEnvs();
      removeFolderSync(directory);
    });
    // Well above a worker's start on a loaded runner, so close() comes before the limit would: the limit starts with
    // the request, and close() only once the worker has started and said its pid.
    const limitMs = 8_000;
    const pool = new WorkerPool({ size: 1, requestLimitMs: limitMs, worker: SILENT_WORKER });
    const askedAt = performance.now();
    let settled = false;
    void pool.own(join(tmpdir(), "some-pack")).then(() => { settled = true; }, () => { settled = true; });
    const pid = await vi.waitFor(() => {
      const written = Number(readFileSync(pidFile, "utf8"));
      if (!(written > 0)) throw new Error(`no pid in ${pidFile} yet`);
      return written;
    }, { timeout: limitMs });
    onTestFinished(() => { if (alive(pid)) process.kill(pid); });

    expect(settled, "the worker started after the limit ended the request").toBe(false);
    pool.close();
    await vi.waitFor(() => expect(alive(pid)).toBe(false), { timeout: 10_000 });
    // Past the moment the limit would have ended the request.
    await sleep(Math.max(0, askedAt + limitMs + 500 - performance.now()));
    expect(settled).toBe(false);
  }, 40_000);

  it("sends no request waiting and sets no limit once closed, and refuses a request asked after", async () => {
    // close() comes right after the requests, before the limit, which starts with the first of them.
    const limitMs = 1_000;
    const pool = new WorkerPool({ size: 1, requestLimitMs: limitMs, worker: SILENT_WORKER });
    const askedAt = performance.now();
    const settled: string[] = [];
    for (const pack of ["some-pack", "other-pack"]) {
      void pool.own(join(tmpdir(), pack)).then(() => { settled.push(pack); }, () => { settled.push(pack); });
    }
    pool.close();
    await expect(pool.own(join(tmpdir(), "late-pack"))).rejects.toThrow(/^the conformance worker pool is closed$/u);
    // Past the moment the limit would have ended the first request.
    await sleep(Math.max(0, askedAt + limitMs + 500 - performance.now()));
    expect(settled).toEqual([]);
  }, 10_000);
});

/** Whether a process with `pid` runs. */
function alive(pid: number): boolean {
  try {
    process.kill(pid, 0);
    return true;
  } catch {
    return false;
  }
}
