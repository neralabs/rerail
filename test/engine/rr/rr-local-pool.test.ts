import { existsSync } from "node:fs";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { ResidentRrSession } from "../../../src/engine/rr/rr-checkout-session.js";
import { QUICK_MARGIN_MS, SHARD_QUICK_ADMIT_MS } from "../../../src/engine/rr/rr-local-checks.js";
import { RrLocalPool, type RrLocalOutcome, type RrLocalRequest } from "../../../src/engine/rr/rr-local-pool.js";
import type { RrRunOutcome } from "../../../src/engine/rr/rr-runner.js";
import { PoolMemory, RrRunSlots } from "../../../src/engine/rr/rr-run-slots.js";

afterEach(() => {
  vi.useRealTimers();
  vi.restoreAllMocks();
});

const OK: RrRunOutcome = { status: "completed", findings: [], failures: [], files: 1, wallMs: 12, peakRssBytes: 64 * 1024 ** 2 };

interface FakeWorker {
  readonly session: ResidentRrSession;
  readonly calls: { root: string; policies: readonly string[]; inputFiles: readonly string[] | undefined }[];
  closed: boolean;
  forgotten: string[];
  setLost(why: string): void;
}

function makeWorker(onRun: (root: string, policies: readonly string[], inputFiles: readonly string[] | undefined) => Promise<RrRunOutcome>): FakeWorker {
  let lost: string | undefined;
  const calls: FakeWorker["calls"] = [];
  const forgotten: string[] = [];
  const worker: FakeWorker = {
    calls,
    closed: false,
    forgotten,
    setLost(why: string) {
      lost = why;
    },
    session: {
      get lost() {
        return lost;
      },
      async run(root, run) {
        calls.push({ root, policies: run.policies, inputFiles: run.inputFiles });
        return await onRun(root, run.policies, run.inputFiles);
      },
      forget(root) {
        forgotten.push(root);
      },
      async close() {
        worker.closed = true;
        lost ??= "closed";
      },
    },
  };
  return worker;
}


function shard(name: string, root = "/initial"): RrLocalRequest {
  return { root, policies: [`/${name}.rerail`], options: {}, inputFiles: [`${name}.py`], priority: 0 };
}

function shardWorkers(limit: number, run: Parameters<typeof makeWorker>[0]) {
  const workers: FakeWorker[] = [];
  const pool = new RrLocalPool(() => {
    const worker = makeWorker(run);
    workers.push(worker);
    return worker.session;
  }, new PoolMemory(), () => limit, () => 5_000);
  pool.hold();
  return { pool, workers };
}

describe("RrLocalPool", () => {
  it("runs file-local checks in parallel across workers and never blocks behind PROCESS_SLOTS", async () => {
    const slots = new RrRunSlots();
    const { promise: blockedSlot, resolve: unblockSlot } = Promise.withResolvers<void>();
    const holdingSlot = slots.take(() => blockedSlot);

    const gates = [Promise.withResolvers<RrRunOutcome>(), Promise.withResolvers<RrRunOutcome>()];
    const started: string[] = [];
    const workers: FakeWorker[] = [];
    const pool = new RrLocalPool(
      () => {
        const index = workers.length;
        const worker = makeWorker(async (_root, _policies, inputFiles) => {
          started.push(inputFiles?.[0] ?? "");
          return await gates[index]!.promise;
        });
        workers.push(worker);
        return worker.session;
      },
      slots.memory,
      () => 2,
      () => 5_000,
    );
    pool.hold();
    try {
      const first = pool.run({ root: "/repo/wt-1", policies: ["/p.rerail"], options: {}, inputFiles: ["a.ts"] });
      const second = pool.run({ root: "/repo/wt-2", policies: ["/p.rerail"], options: {}, inputFiles: ["b.ts"] });
      // Both checks started concurrently while PROCESS_SLOTS is still held.
      expect(started).toEqual(["a.ts", "b.ts"]);
      expect(pool.workerCount).toBe(2);
      gates[0]!.resolve(OK);
      gates[1]!.resolve(OK);
      expect(await Promise.all([first, second])).toEqual([OK, OK]);
    } finally {
      unblockSlot();
      await holdingSlot;
      await pool.release();
    }
    expect(workers.every(worker => worker.closed)).toBe(true);
  });

  it("queues beyond the worker limit and prefers a worker warm for the same policies", async () => {
    const firstGate = Promise.withResolvers<RrRunOutcome>();
    const workers: FakeWorker[] = [];
    const pool = new RrLocalPool(
      () => {
        const worker = makeWorker(async (_root, _policies, inputFiles) => {
          if (inputFiles?.[0] === "first.ts") return await firstGate.promise;
          return OK;
        });
        workers.push(worker);
        return worker.session;
      },
      new PoolMemory(),
      () => 1,
      () => 5_000,
    );
    pool.hold();
    try {
      expect(pool.hasCapacity).toBe(true);
      const p1 = pool.run({ root: "/repo", policies: ["/a.rerail"], options: {}, inputFiles: ["first.ts"] });
      expect(pool.hasCapacity).toBe(false);
      const p2 = pool.run({ root: "/repo", policies: ["/a.rerail"], options: {}, inputFiles: ["second.ts"] });
      expect(pool.queued).toBe(1);
      expect(pool.hasCapacity).toBe(false);
      firstGate.resolve(OK);
      expect(await Promise.all([p1, p2])).toEqual([OK, OK]);
      expect(pool.hasCapacity).toBe(true);
      expect(workers).toHaveLength(1);
      expect(workers[0]!.calls.map(c => c.inputFiles)).toEqual([["first.ts"], ["second.ts"]]);
    } finally {
      await pool.release();
    }
  });

  it("retires a failed worker and starts a fresh one on the next check without locking out later checks", async () => {
    const workers: FakeWorker[] = [];
    const pool = new RrLocalPool(
      () => {
        const index = workers.length;
        const worker = makeWorker(async () => (index === 0 ? { status: "failed", message: "boom" } : OK));
        workers.push(worker);
        return worker.session;
      },
      new PoolMemory(),
      () => 1,
      () => 5_000,
    );
    pool.hold();
    try {
      const failed = await pool.run({ root: "/repo", policies: ["/a.rerail"], options: {}, inputFiles: ["a.ts"] });
      expect(failed).toEqual({ status: "failed", message: "boom" });
      expect(workers[0]!.closed).toBe(true);
      const recovered = await pool.run({ root: "/repo", policies: ["/a.rerail"], options: {}, inputFiles: ["b.ts"] });
      expect(recovered).toEqual(OK);
      expect(workers).toHaveLength(2);
    } finally {
      await pool.release();
    }
  });

  it("fails immediately when no worker can start, and settles queued requests waited past deadline", async () => {
    vi.useFakeTimers();
    const broken = new RrLocalPool(() => {
      throw new Error("no node 24");
    }, new PoolMemory(), () => 2, () => 5_000);
    const err = await broken.run({ root: "/repo", policies: ["/a.rerail"], options: {}, inputFiles: ["a.ts"] });
    expect(err.status).toBe("failed");

    const stuck = Promise.withResolvers<RrRunOutcome>();
    const pool = new RrLocalPool(
      () => makeWorker(() => stuck.promise).session,
      new PoolMemory(),
      () => 1,
      () => 1_000,
    );
    pool.hold();
    try {
      const p1 = pool.run({ root: "/repo", policies: ["/a.rerail"], options: {}, inputFiles: ["a.ts"] });
      const p2 = pool.run({ root: "/repo", policies: ["/a.rerail"], options: {}, inputFiles: ["b.ts"] });
      await vi.advanceTimersByTimeAsync(1_000);
      const waited = await p2;
      expect(waited.status).toBe("waited");
      stuck.resolve(OK);
      await p1;
    } finally {
      await pool.release();
    }
  });

  it("drops an expired edit's kept turn at pool shutdown without checking it", async () => {
    vi.useFakeTimers();
    const held = Promise.withResolvers<RrRunOutcome>();
    const pool = new RrLocalPool(() => makeWorker(() => held.promise).session, new PoolMemory(), () => 1, () => 1_000);
    const request = { root: "/repo", policies: ["/a.rerail"], options: {}, inputFiles: ["a.ts"] };
    const busy = pool.run(request);
    const owner = {};
    const retry = vi.fn();
    const leave = vi.fn();
    const edits = [pool.run(request, () => ({ owner, expired: () => ({ run: retry, leave }) }))];
    await vi.advanceTimersByTimeAsync(1_000);
    expect(pool.queued).toBe(1);
    await pool.closeAll();
    held.resolve(OK);
    await Promise.all([busy, ...edits]);
    expect(pool.queued).toBe(0);
    expect(retry).not.toHaveBeenCalled();
    expect(leave).toHaveBeenCalledTimes(1);
  });

  it("stops warming a closed checkout while the other holder finishes warming", async () => {
    const first = Promise.withResolvers<RrRunOutcome>();
    const roots: string[] = [];
    const pool = new RrLocalPool(
      () => makeWorker(root => {
        roots.push(root);
        return first.promise;
      }).session,
      new PoolMemory(),
      () => 2,
    );
    pool.hold();
    pool.hold();
    try {
      const a = pool.warm({ root: "/a", policies: ["/a.rerail"], options: {} });
      const b = pool.warm({ root: "/b", policies: ["/b.rerail"], options: {} });
      pool.forget("/a");
      await pool.release();
      first.resolve(OK);
      await Promise.all([a, b]);
      expect(roots).toEqual(["/a", "/b", "/b"]);
    } finally {
      await pool.release();
    }
  });

  it("deduplicates concurrent warm-ups by policy set, reuses measured wall time across sessions, and never queues warm-ups behind busy workers", async () => {
    const firstCold = Promise.withResolvers<RrRunOutcome>();
    const calls: (readonly string[] | undefined)[] = [];
    const pool = new RrLocalPool(
      () => makeWorker(async (_root, _policies, inputFiles) => {
        calls.push(inputFiles);
        if (calls.length === 1) return await firstCold.promise;
        return { ...OK, wallMs: 37 };
      }).session,
      new PoolMemory(),
      () => 1,
      () => 5_000,
    );
    pool.hold();
    try {
      // Two concurrent sessions warming the same policy set share one warm-up and never queue.
      const w1 = pool.warm({ root: "/repo-a", policies: ["/a.rerail"], options: {} });
      const w2 = pool.warm({ root: "/repo-b", policies: ["/a.rerail"], options: {} });
      expect(pool.queued).toBe(0);
      // A different policy set skips warming while the single worker is busy (no queue contention).
      await pool.warm({ root: "/repo-c", policies: ["/b.rerail"], options: {} });
      expect(pool.queued).toBe(0);
      firstCold.resolve({ ...OK, wallMs: 250 });
      await Promise.all([w1, w2]);
      expect(calls).toEqual([[], []]);
      expect(pool.measuredWallMs(["/a.rerail"], {})).toBe(37);
      // A later session reuses the pool's measurement with zero runs.
      await pool.warm({ root: "/repo-d", policies: ["/a.rerail"], options: {} });
      expect(calls).toHaveLength(2);
    } finally {
      await pool.release();
    }
    expect(pool.measuredWallMs(["/a.rerail"], {})).toBeUndefined();
  });

  it("runs a checkout's checks asked while its rule set warms up on the warm-up's worker, where another checkout's starts its own", async () => {
    const compiled = Promise.withResolvers<RrRunOutcome>();
    const checked = Promise.withResolvers<RrRunOutcome>();
    const workers: FakeWorker[] = [];
    const pool = new RrLocalPool(() => {
      workers.push(makeWorker(async (_root, _policies, inputFiles) => await (inputFiles?.length === 0 ? compiled : checked).promise));
      return workers.at(-1)!.session;
    }, new PoolMemory(), () => 8, () => 5_000);
    const rules = { policies: ["/a.rerail"], options: {} };
    try {
      const warmed = pool.warm({ root: "/repo-a", ...rules });
      const checks = ["a.py", "b.py", "c.py", "d.py"].map(path => pool.run({ root: "/repo-a", ...rules, inputFiles: [path] }));
      expect(pool.hasCapacity).toBe(true);
      checks.push(pool.run({ root: "/repo-b", ...rules, inputFiles: ["e.py"] }));
      expect(workers).toHaveLength(2);
      compiled.resolve(OK);
      await warmed;
      checked.resolve(OK);
      await Promise.all(checks);
      expect(workers.map(worker => worker.calls.map(call => call.inputFiles))).toEqual([[[], ["a.py", "b.py", "c.py", "d.py"]], [["e.py"]]]);
    } finally {
      await pool.closeAll();
    }
  });

  it("runs the checks of one checkout and rule set that wait for a worker together, each told only its own files' findings", async () => {
    const held = Promise.withResolvers<RrRunOutcome>();
    const found = (paths: readonly string[] | undefined): RrRunOutcome => ({ ...OK, findings: (paths ?? []).map(path => ({
      policy: "no-assert", clause: "Assert", code: "B101", message: "avoid assert", path: path.replaceAll("\\", "/"), line: 1, tag: null, parameters: {},
      span: { startByte: 0, endByte: 8, startLine: 0, startColumn: 0, endLine: 0, endColumn: 8 }, fix: null,
    })) });
    const worker = makeWorker(async (_root, _policies, inputFiles) => inputFiles?.[0] === "busy.py" ? await held.promise : found(inputFiles));
    const pool = new RrLocalPool(() => worker.session, new PoolMemory(), () => 1, () => 5_000);
    const request = { root: "/repo-a", policies: ["/a.rerail"], options: {} };
    try {
      const checks = [
        pool.run({ ...request, inputFiles: ["busy.py"] }),
        pool.run({ ...request, inputFiles: ["a.py"] }),
        pool.run({ ...request, inputFiles: ["app\\b.py"] }),
        pool.run({ ...request, root: "/repo-b", inputFiles: ["c.py"] }),
      ];
      held.resolve(OK);
      const outcomes = await Promise.all(checks);
      expect(worker.calls.map(call => [call.root, call.inputFiles])).toEqual([["/repo-a", ["busy.py"]], ["/repo-a", ["a.py", "app\\b.py"]], ["/repo-b", ["c.py"]]]);
      expect(outcomes.map(outcome => outcome.status === "completed" ? outcome.findings.map(finding => finding.path) : outcome.status))
        .toEqual([[], ["a.py"], ["app/b.py"], ["c.py"]]);
    } finally {
      await pool.closeAll();
    }
  });

  it("closes the workers past two a minute after the last check ended", async () => {
    vi.useFakeTimers();
    const held = Promise.withResolvers<RrRunOutcome>();
    const workers: FakeWorker[] = [];
    const pool = new RrLocalPool(() => {
      workers.push(makeWorker(() => held.promise));
      return workers.at(-1)!.session;
    }, new PoolMemory(), () => 3, () => 5_000);
    try {
      const checks = ["a.py", "b.py", "c.py"].map(path => pool.run({ root: `/${path}`, policies: ["/a.rerail"], options: {}, inputFiles: [path] }));
      held.resolve(OK);
      await Promise.all(checks);
      await vi.advanceTimersByTimeAsync(59_999);
      expect(pool.workerCount).toBe(3);
      await vi.advanceTimersByTimeAsync(1);
      expect([pool.workerCount, workers.filter(worker => worker.closed).length]).toEqual([2, 1]);
    } finally {
      await pool.closeAll();
      vi.useRealTimers();
    }
  });

  it("gives a worker's cold compile the cold deadline and subsequent warm checks the warm deadline", async () => {
    const deadlines: number[] = [];
    const pool = new RrLocalPool(
      () => ({
        lost: undefined,
        forget: () => undefined,
        close: async () => undefined,
        async run(_root, _run, deadlineMs) {
          deadlines.push(deadlineMs);
          return OK;
        },
      }),
      new PoolMemory(),
      () => 1,
      () => 60_000,
      () => 180_000,
    );
    try {
      await pool.run({ root: "/repo", policies: ["/a.rerail"], options: {}, inputFiles: ["a.py"] });
      await pool.run({ root: "/repo", policies: ["/a.rerail"], options: {}, inputFiles: ["b.py"] });
      // A different policy set is cold again on this worker.
      await pool.run({ root: "/repo", policies: ["/b.rerail"], options: {}, inputFiles: ["c.ts"] });
      expect(deadlines).toEqual([180_000, 60_000, 180_000]);
    } finally {
      await pool.closeAll();
    }
  });

  it("caps concurrent cold compiles to three workers so bursts do not thrash every core at once", async () => {
    const held = Promise.withResolvers<RrRunOutcome>();
    const workers: FakeWorker[] = [];
    const pool = new RrLocalPool(
      () => {
        const worker = makeWorker(async () => await held.promise);
        workers.push(worker);
        return worker.session;
      },
      new PoolMemory(),
      () => 8,
      () => 60_000,
    );
    try {
      const checks = Array.from({ length: 6 }, (_, i) =>
        pool.run({ root: `/repo-${i}`, policies: ["/a.rerail"], options: {}, inputFiles: [`f${i}.py`] }),
      );
      expect(pool.workerCount).toBe(3);
      expect(pool.queued).toBe(3);
      held.resolve(OK);
      // Draining resolves all remaining queued checks cleanly.
      const settled = await Promise.all(checks);
      expect(settled.every(outcome => outcome.status === "completed")).toBe(true);
    } finally {
      await pool.closeAll();
    }
  });

  it("marks a deadline kill during cold compile as cold and leaves a warm kill unmarked", async () => {
    const killedOutcome: RrRunOutcome = {
      status: "killed",
      reason: "deadline",
      wallMs: 60_000,
      peakRssBytes: 1024,
      budgets: { deadlineMs: 60_000, threads: 1, memoryBytes: 1024 ** 3, store: false },
    };
    let call = 0;
    const pool = new RrLocalPool(
      () => makeWorker(async () => {
        call += 1;
        // Worker 1 dies on its first (cold) run; worker 2 finishes cold compile, then dies on its second (warm) run.
        if (call === 1) return killedOutcome;
        if (call === 2) return OK;
        return killedOutcome;
      }).session,
      new PoolMemory(),
      () => 1,
      () => 60_000,
    );
    try {
      const coldKill = await pool.run({ root: "/repo", policies: ["/a.rerail"], options: {}, inputFiles: ["a.py"] });
      expect(coldKill).toMatchObject({ status: "killed", cold: true });
      const warmed = await pool.run({ root: "/repo", policies: ["/a.rerail"], options: {}, inputFiles: ["b.py"] });
      expect(warmed.status).toBe("completed");
      const warmKill = await pool.run({ root: "/repo", policies: ["/a.rerail"], options: {}, inputFiles: ["c.py"] });
      expect(warmKill.status).toBe("killed");
      expect("cold" in warmKill ? warmKill.cold : undefined).toBeUndefined();
    } finally {
      await pool.closeAll();
    }
  });

  it("reuses three warm workers for a slow-to-compile policy set without spawning a fourth cold worker, while another policy set still starts", async () => {
    const slowCold: RrRunOutcome = { status: "completed", files: 1, wallMs: 65_000, peakRssBytes: 1024, findings: [], failures: [] };
    const gates: PromiseWithResolvers<RrRunOutcome>[] = [];
    const pool = new RrLocalPool(
      () => makeWorker(async () => {
        const gate = Promise.withResolvers<RrRunOutcome>();
        gates.push(gate);
        return await gate.promise;
      }).session,
      new PoolMemory(),
      () => 8,
      () => 60_000,
    );
    try {
      // Three initial slow-compiling Python workers start, two more Python checks and one TypeScript check queue behind them.
      const firstWave = Array.from({ length: 5 }, (_, i) =>
        pool.run({ root: `/py-${i}`, policies: ["/py.rerail"], options: {}, inputFiles: [`f${i}.py`] }),
      );
      const queuedTs = pool.run({ root: "/ts-queued", policies: ["/ts.rerail"], options: {}, inputFiles: ["q.ts"] });
      expect(pool.workerCount).toBe(3);
      expect(pool.queued).toBe(3);
      // Worker 1 finishes its 65 s cold compile; it takes py-3, py-4 stays capped behind the three Python workers,
      // and drain scans past py-4 to start queuedTs on a fourth worker.
      gates[0]!.resolve(slowCold);
      await firstWave[0];
      expect(pool.workerCount).toBe(4);
      expect(pool.queued).toBe(1);
      // Even after workers 2 and 3 finish compiling and all three are busy with warm checks, a 4th Python check waits rather than spawning cold.
      gates[1]!.resolve(slowCold);
      gates[2]!.resolve(slowCold);
      await Promise.all([firstWave[1], firstWave[2]]);
      const warmChecks = Array.from({ length: 3 }, (_, i) =>
        pool.run({ root: `/py-warm-${i}`, policies: ["/py.rerail"], options: {}, inputFiles: [`w${i}.py`] }),
      );
      expect(pool.workerCount).toBe(4);
      expect(pool.queued).toBe(2);
      while (gates.length > 0) {
        const next = gates.shift()!;
        next.resolve(OK);
        await Promise.resolve();
        await Promise.resolve();
      }
      const all = await Promise.all([...firstWave, queuedTs, ...warmChecks]);
      expect(all.every(o => o.status === "completed")).toBe(true);
    } finally {
      await pool.closeAll();
    }
  });

  it("batches expired retries of the same checkout and policy set into one worker run while keeping alone checks solo", async () => {
    vi.useFakeTimers();
    const hold = Promise.withResolvers<RrRunOutcome>();
    const runs: (readonly string[])[] = [];
    const pool = new RrLocalPool(
      () => makeWorker(async (_root, _policies, inputFiles) => {
        runs.push(inputFiles ?? []);
        if (runs.length === 1) return await hold.promise;
        return {
          ...OK,
          files: inputFiles?.length ?? 0,
          findings: (inputFiles ?? []).map(path => ({
            policy: "p", clause: "c", code: "p", message: "m", path, line: 1, tag: null, parameters: {}, span: null, fix: null,
          })),
        };
      }).session,
      new PoolMemory(),
      () => 1,
      () => 1_000,
    );
    const owner = {};
    const retries: Promise<RrLocalOutcome>[] = [];
    const queueWithRetry = (file: string, alone = false): Promise<RrLocalOutcome> => {
      const request: RrLocalRequest = { root: "/repo", policies: ["/p.rerail"], options: {}, inputFiles: [file], ...(alone ? { alone: true } : {}) };
      return pool.run(request, () => ({
        owner,
        expired: () => ({
          run: () => { retries.push(pool.run(request)); },
          leave: () => undefined,
        }),
      }));
    };
    try {
      const busy = pool.run({ root: "/other", policies: ["/p.rerail"], options: {}, inputFiles: ["busy.py"] });
      const e1 = queueWithRetry("a.py");
      const e2 = queueWithRetry("b.py");
      const e3 = queueWithRetry("c.py");
      const laterOther = pool.run({ root: "/other-2", policies: ["/p.rerail"], options: {}, inputFiles: ["later.py"] }, () => ({
        owner: {},
        expired: () => ({
          run: () => { retries.push(pool.run({ root: "/other-2", policies: ["/p.rerail"], options: {}, inputFiles: ["later.py"] })); },
          leave: () => undefined,
        }),
      }));
      const solo = queueWithRetry("solo.py", true);
      await vi.advanceTimersByTimeAsync(1_000);
      expect((await Promise.all([e1, e2, e3, laterOther, solo])).every(o => o.status === "waited")).toBe(true);
      // A fresh non-expired check for the same checkout joins the expired batch too.
      const fresh = queueWithRetry("d.py");
      hold.resolve(OK);
      await busy;
      await vi.advanceTimersByTimeAsync(0);
      const settled = await Promise.all([...retries, fresh]);
      expect(settled.every(o => o.status === "completed")).toBe(true);
      // Run 1 is busy.py; run 2 batches expired a.py, b.py, c.py plus non-expired d.py together ahead of later.py; run 3 runs later.py; run 4 runs solo.py alone in its own turn.
      expect(runs).toEqual([["busy.py"], ["a.py", "b.py", "c.py", "d.py"], ["later.py"], ["solo.py"]]);
      expect(settled.map(o => o.status === "completed" ? o.findings.map(f => f.path) : [])).toEqual([["a.py"], ["b.py"], ["c.py"], ["later.py"], ["solo.py"], ["d.py"]]);
    } finally {
      await pool.closeAll();
      vi.useRealTimers();
    }
  });

  it("remembers multiple warm policy sets per worker and spreads distinct shards across workers", async () => {
    const workers: FakeWorker[] = [];
    const held = Promise.withResolvers<RrRunOutcome>();
    const pool = new RrLocalPool(
      () => {
        const worker = makeWorker(async (_root, policies) => policies[0] === "/b.rerail" ? held.promise : OK);
        workers.push(worker);
        return worker.session;
      },
      new PoolMemory(),
      () => 2,
      () => 5_000,
    );
    pool.hold();
    try {
      // Shard A warms on worker 0; Shard B spawns worker 1 instead of piling onto worker 0.
      await pool.run({ root: "/repo", policies: ["/a.rerail"], options: {}, inputFiles: ["a.py"] });
      const busy = pool.run({ root: "/repo", policies: ["/b.rerail"], options: {}, inputFiles: ["a.py"] });
      expect(workers).toHaveLength(2);
      // Only A's worker can run C. Free both workers before asking for A again.
      await pool.run({ root: "/repo", policies: ["/c.rerail"], options: {}, inputFiles: ["a.py"] });
      held.resolve(OK);
      await busy;
      await pool.run({ root: "/repo", policies: ["/a.rerail"], options: {}, inputFiles: ["b.py"] });
      expect(workers[0]!.calls.map(c => c.policies[0])).toEqual(["/a.rerail", "/c.rerail", "/a.rerail"]);
      expect(workers[1]!.calls.map(c => c.policies[0])).toEqual(["/b.rerail"]);
    } finally {
      held.resolve(OK);
      await pool.release();
    }
  });

  it("does not overwrite a warm wall-time measurement with a cold compile on another worker", async () => {
    const gates = [Promise.withResolvers<RrRunOutcome>(), Promise.withResolvers<RrRunOutcome>()];
    let started = 0;
    const pool = new RrLocalPool(
      () => makeWorker(async () => {
        const idx = started++;
        if (idx === 0) return { ...OK, wallMs: 400 };
        if (idx === 1) return { ...OK, wallMs: 42 };
        return await gates[idx - 2]!.promise;
      }).session,
      new PoolMemory(),
      () => 2,
      () => 5_000,
    );
    pool.hold();
    try {
      await pool.warm({ root: "/repo", policies: ["/a.rerail"], options: {} });
      expect(pool.measuredWallMs(["/a.rerail"], {})).toBe(42);
      // Run two concurrent checks: worker 0 (warm) takes 38 ms, worker 1 (cold!) takes 4200 ms.
      const p1 = pool.run({ root: "/repo", policies: ["/a.rerail"], options: {}, inputFiles: ["a.py"] });
      const p2 = pool.run({ root: "/repo", policies: ["/a.rerail"], options: {}, inputFiles: ["b.py"] });
      gates[0]!.resolve({ ...OK, wallMs: 38 });
      gates[1]!.resolve({ ...OK, wallMs: 4200 });
      await Promise.all([p1, p2]);
      expect(pool.measuredWallMs(["/a.rerail"], {})).toBe(38);
    } finally {
      await pool.release();
    }
  });

  it("dispatches higher-priority interactive checks ahead of queued background log checks", async () => {
    const busy = Promise.withResolvers<RrRunOutcome>();
    const order: string[] = [];
    const pool = new RrLocalPool(
      () => makeWorker(async (_root, _policies, inputFiles) => {
        const file = inputFiles?.[0] ?? "";
        order.push(file);
        if (file === "busy.py") return await busy.promise;
        return OK;
      }).session,
      new PoolMemory(),
      () => 1,
      () => 5_000,
    );
    pool.hold();
    try {
      const pBusy = pool.run({ root: "/repo-a", policies: ["/a.rerail"], options: {}, inputFiles: ["busy.py"], priority: 1 });
      const pLog = pool.run({ root: "/repo-b", policies: ["/b.rerail"], options: {}, inputFiles: ["log.py"], priority: 2 });
      const pSteer = pool.run({ root: "/repo-c", policies: ["/a.rerail"], options: {}, inputFiles: ["steer.py"], priority: 0 });
      busy.resolve(OK);
      await Promise.all([pBusy, pLog, pSteer]);
      expect(order).toEqual(["busy.py", "steer.py", "log.py"]);
    } finally {
      await pool.release();
    }
  });

  it("reserves one worker for priority-0 fast checks when limit >= 3 so heavy shards never head-of-line block them", async () => {
    const heavyGates = [Promise.withResolvers<RrRunOutcome>(), Promise.withResolvers<RrRunOutcome>(), Promise.withResolvers<RrRunOutcome>()];
    const started: string[] = [];
    const pool = new RrLocalPool(
      () => makeWorker(async (_root, _policies, inputFiles) => {
        const file = inputFiles?.[0] ?? "";
        started.push(file);
        if (file === "fast.py") return OK;
        const idx = Number(file.slice(5, 6));
        return await heavyGates[idx]!.promise;
      }).session,
      new PoolMemory(),
      () => 3,
      () => 5_000,
    );
    pool.hold();
    try {
      // Three priority-1 heavy shards arrive with limit=3: only 2 start, keeping worker 3 free for priority-0 fast shards.
      const h0 = pool.run({ root: "/r0", policies: ["/h0.rerail"], options: {}, inputFiles: ["heavy0.py"], priority: 1 });
      const h1 = pool.run({ root: "/r1", policies: ["/h1.rerail"], options: {}, inputFiles: ["heavy1.py"], priority: 1 });
      const h2 = pool.run({ root: "/r2", policies: ["/h2.rerail"], options: {}, inputFiles: ["heavy2.py"], priority: 1 });
      expect(started).toEqual(["heavy0.py", "heavy1.py"]);
      // Priority-0 fast check runs immediately on the reserved worker without waiting on heavy0/heavy1!
      const fastOutcome = await pool.run({ root: "/r0", policies: ["/fast.rerail"], options: {}, inputFiles: ["fast.py"], priority: 0 });
      expect(fastOutcome).toEqual(OK);
      expect(started).toEqual(["heavy0.py", "heavy1.py", "fast.py"]);
      for (const g of heavyGates) g.resolve(OK);
      await Promise.all([h0, h1, h2]);
    } finally {
      await pool.release();
    }
  });

  it("runs background shards on at most half of eight workers, so an edit's own check, the hooks and the daemon keep the other half", async () => {
    const gates = Array.from({ length: 6 }, () => Promise.withResolvers<RrRunOutcome>());
    const started: string[] = [];
    const pool = new RrLocalPool(
      () => makeWorker(async (_root, _policies, inputFiles) => {
        if (!inputFiles?.length) return OK;
        const file = inputFiles?.[0] ?? "";
        started.push(file);
        if (file === "fast.py") return OK;
        return await gates[Number(file.slice(5, 6))]!.promise;
      }).session,
      new PoolMemory(),
      () => 8,
      () => 5_000,
    );
    pool.hold();
    try {
      // Compile in advance. Cold starts have their own, lower limit of three.
      for (let i = 0; i < 6; i += 1) await pool.warm({ root: `/r${i}`, policies: [`/h${i}.rerail`], options: {} });
      const heavy = gates.map((_, i) => pool.run({ root: `/r${i}`, policies: [`/h${i}.rerail`], options: {}, inputFiles: [`heavy${i}.py`], priority: 1 }));
      expect(started).toEqual(["heavy0.py", "heavy1.py", "heavy2.py", "heavy3.py"]);
      expect([pool.hasCapacityFor(1), pool.hasCapacityFor(0)]).toEqual([false, true]);
      // The edit's own check starts at once beside them.
      await pool.run({ root: "/r0", policies: ["/fast.rerail"], options: {}, inputFiles: ["fast.py"], priority: 0 });
      expect(started).toHaveLength(5);
      // A background shard that ends lets the next one start.
      gates[0]!.resolve(OK);
      await heavy[0];
      expect(started.slice(5)).toEqual(["heavy4.py"]);
      for (const gate of gates) gate.resolve(OK);
      await Promise.all(heavy);
    } finally {
      await pool.release();
    }
  });

  it("bounds single upward warm-run spikes, converges for persistently slow shards, and drops immediately on fast runs", async () => {
    const walls = [300, 80, 2_300, 80, 560, 560, 560, 560, 560, 560];
    let idx = 0;
    const pool = new RrLocalPool(
      () => makeWorker(async () => ({ ...OK, wallMs: walls[idx++] ?? 560 })).session,
      new PoolMemory(),
      () => 1,
      () => 5_000,
    );
    pool.hold();
    try {
      await pool.warm({ root: "/repo", policies: ["/fast.rerail"], options: {} });
      expect(pool.measuredWallMs(["/fast.rerail"], {})).toBe(80);
      // One 2,300 ms first-file spike raises the estimate but the hook can still wait for this shard on an idle worker.
      await pool.run({ root: "/repo", policies: ["/fast.rerail"], options: {}, inputFiles: ["a.ts"] });
      const afterSpike = pool.measuredWallMs(["/fast.rerail"], {})!;
      expect(afterSpike).toBeGreaterThan(80);
      expect(afterSpike + QUICK_MARGIN_MS).toBeLessThanOrEqual(SHARD_QUICK_ADMIT_MS);
      // The very next fast 80 ms run drops measuredWallMs right back to 80 ms.
      await pool.run({ root: "/repo", policies: ["/fast.rerail"], options: {}, inputFiles: ["b.ts"] });
      expect(pool.measuredWallMs(["/fast.rerail"], {})).toBe(80);
      // Persistently slow 560 ms runs converge on 560 ms.
      for (let i = 0; i < 40; i += 1) {
        await pool.run({ root: "/repo", policies: ["/fast.rerail"], options: {}, inputFiles: [`s${i}.ts`] });
      }
      expect(pool.measuredWallMs(["/fast.rerail"], {})).toBeCloseTo(560, -1);
    } finally {
      await pool.release();
    }
  });

  it("warms sharded policies with a synthetic language probe file, measures pass 2 (not cold pass 1), forgets probe root, and removes temp dir on close", async () => {
    const walls = [14_000, 301];
    let idx = 0;
    const workers: FakeWorker[] = [];
    const pool = new RrLocalPool(
      () => {
        const w = makeWorker(async () => ({ ...OK, wallMs: walls[idx++] ?? 301 }));
        workers.push(w);
        return w.session;
      },
      new PoolMemory(),
      () => 1,
      () => 5_000,
      undefined,
      true,
    );
    pool.hold();
    let probeRoot = "";
    try {
      await pool.warm({ root: "/repo", policies: ["/ts-shard.rerail"], options: {}, probeSuffix: ".ts" });
      expect(workers).toHaveLength(1);
      const calls = workers[0]!.calls;
      expect(calls).toHaveLength(2);
      probeRoot = calls[0]!.root;
      expect(probeRoot).not.toBe("/repo");
      expect(existsSync(probeRoot)).toBe(true);
      expect(calls[0]!.inputFiles).toEqual(["src/probe.ts"]);
      expect(calls[1]!.inputFiles).toEqual(["src/probe.ts"]);
      expect(pool.measuredWallMs(["/ts-shard.rerail"], {})).toBe(301);
      expect(workers[0]!.forgotten).toContain(probeRoot);
    } finally {
      await pool.release();
    }
    expect(existsSync(probeRoot)).toBe(false);
  });

  it("reports priority-aware capacity and wakes waitForCapacity once a tier slot frees", async () => {
    const gates = [Promise.withResolvers<RrRunOutcome>(), Promise.withResolvers<RrRunOutcome>()];
    let idx = 0;
    const pool = new RrLocalPool(
      () => makeWorker(async () => await gates[idx++]!.promise).session,
      new PoolMemory(),
      () => 3,
      () => 5_000,
    );
    pool.hold();
    try {
      // With limit=3, priority 1 cap is 2 (reserving 1 worker for priority 0).
      const r0 = pool.run({ root: "/r", policies: ["/a.rerail"], options: {}, inputFiles: ["a.py"], priority: 1 });
      const r1 = pool.run({ root: "/r", policies: ["/b.rerail"], options: {}, inputFiles: ["b.py"], priority: 1 });
      expect(pool.hasCapacityFor(0)).toBe(true);
      expect(pool.hasCapacityFor(1)).toBe(false);
      let woke = false;
      const waiting = pool.waitForCapacity(undefined, 1).then(() => { woke = true; });
      await Promise.resolve();
      expect(woke).toBe(false);
      gates[0]!.resolve(OK);
      await r0;
      await waiting;
      expect(woke).toBe(true);
      expect(pool.hasCapacityFor(1)).toBe(true);
      gates[1]!.resolve(OK);
      await r1;
    } finally {
      for (const g of gates) g.resolve(OK);
      await pool.release();
    }
  });

  it.each(["copy", "original"])("lets the %s finish first while one idle worker compiles a busy shard without reading the queued files", async winner => {
    vi.useFakeTimers();
    const busy = Promise.withResolvers<RrRunOutcome>();
    const copy = Promise.withResolvers<RrRunOutcome>();
    const { pool, workers } = shardWorkers(3, async (root, _, files) => {
      if (root === "/busy") return busy.promise;
      return files?.length === 0 ? copy.promise : OK;
    });
    try {
      for (const name of ["a", "b", "c"]) await pool.run(shard(name));
      const held = pool.run(shard("a", "/busy"));
      const first = pool.run(shard("a", "/first"));
      const second = pool.run(shard("a", "/second"));
      // One idle worker, whichever the pool picks, compiles a copy of the busy shard without the queued files.
      const copies = workers.slice(1).map(worker => worker.calls.slice(1).map(call => call.inputFiles));
      expect([workers[0]!.calls.map(call => call.inputFiles), copies.toSorted((a, b) => b.length - a.length)]).toEqual([[["a.py"], ["a.py"]], [[[]], []]]);
      const copier = 1 + copies.findIndex(calls => calls.length === 1);
      const chosen = winner === "copy" ? copier : 0;
      (winner === "copy" ? copy : busy).resolve(OK);
      await vi.advanceTimersByTimeAsync(0);
      expect(workers[chosen]!.calls.slice(-2).map(call => [call.root, call.inputFiles])).toEqual([["/first", ["a.py"]], ["/second", ["a.py"]]]);
      expect(workers[3 - copier]!.calls).toHaveLength(1);
      copy.resolve(OK);
      busy.resolve(OK);
      expect((await Promise.all([held, first, second])).map(run => run.status)).toEqual(["completed", "completed", "completed"]);
    } finally {
      busy.resolve(OK);
      copy.resolve(OK);
      await pool.release();
    }
  });

  it("starts a copy for a waiting shard when another worker frees up", async () => {
    const a = Promise.withResolvers<RrRunOutcome>();
    const b = Promise.withResolvers<RrRunOutcome>();
    const { pool, workers } = shardWorkers(2, async root => {
      if (root === "/held-a") return a.promise;
      return root === "/held-b" ? b.promise : OK;
    });
    try {
      await pool.run(shard("a"));
      await pool.run(shard("b"));
      const heldA = pool.run(shard("a", "/held-a"));
      const heldB = pool.run(shard("b", "/held-b"));
      const queued = pool.run(shard("a", "/queued"));
      expect(pool.queued).toBe(1);
      b.resolve(OK);
      await heldB;
      expect(workers[1]!.calls[2]).toEqual({ root: "/queued", policies: ["/a.rerail"], inputFiles: [] });
      expect((await queued).status).toBe("completed");
      a.resolve(OK);
      await heldA;
    } finally {
      a.resolve(OK);
      b.resolve(OK);
      await pool.release();
    }
  });

  it("waits for the first warm-up without starting a second compile on an idle worker", async () => {
    const cold = Promise.withResolvers<RrRunOutcome>();
    const { pool, workers } = shardWorkers(2, async (_, __, files) => files?.length === 0 ? cold.promise : OK);
    try {
      const warming = pool.warm(shard("a"));
      await pool.run(shard("b"));
      const waiting = pool.run(shard("a", "/waiting"));
      expect([pool.queued, workers[1]!.calls.length]).toEqual([1, 1]);
      cold.resolve(OK);
      await warming;
      expect((await waiting).status).toBe("completed");
      expect(workers[0]!.calls.at(-1)?.root).toBe("/waiting");
    } finally {
      cold.resolve(OK);
      await pool.release();
    }
  });

  it("keeps the last warm worker of every shard through a quiet minute and closes a spare copy", async () => {
    vi.useFakeTimers();
    const hold = Promise.withResolvers<RrRunOutcome>();
    const { pool, workers } = shardWorkers(3, async root => root === "/held" ? hold.promise : OK);
    try {
      for (const name of ["a", "b", "c"]) await pool.run(shard(name));
      const busy = pool.run(shard("c", "/held"));
      await pool.run(shard("c", "/queued"));
      hold.resolve(OK);
      await busy;
      await vi.advanceTimersByTimeAsync(60_000);
      expect(workers.map(worker => worker.closed).sort()).toEqual([false, false, true]);
      for (const name of ["a", "b", "c"]) await pool.run(shard(name, "/next"));
      expect(workers).toHaveLength(3);
      const next = workers.flatMap(worker => worker.calls).filter(call => call.root === "/next" && call.policies.includes("/c.rerail"));
      expect(next.map(call => call.inputFiles)).toEqual([["c.py"]]);
    } finally {
      hold.resolve(OK);
      await pool.release();
    }
  });

  it("keeps three distinct warm shards after a minute without a spare", async () => {
    vi.useFakeTimers();
    const { pool, workers } = shardWorkers(3, async () => OK);
    try {
      for (const name of ["a", "b", "c"]) await pool.run(shard(name));
      await vi.advanceTimersByTimeAsync(60_000);
      expect(workers.map(worker => worker.closed)).toEqual([false, false, false]);
    } finally {
      await pool.release();
    }
  });
});
