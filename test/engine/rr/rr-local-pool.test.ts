import { afterEach, describe, expect, it, vi } from "vitest";
import type { ResidentRrSession } from "../../../src/engine/rr/rr-checkout-session.js";
import { RrLocalPool } from "../../../src/engine/rr/rr-local-pool.js";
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
});
