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

  it("replaces queued edits of the same file in place while keeping unrelated files in their original turn", async () => {
    const firstGate = Promise.withResolvers<RrRunOutcome>();
    const calls: (readonly string[] | undefined)[] = [];
    const pool = new RrLocalPool(
      () => makeWorker(async (_root, _policies, inputFiles) => {
        calls.push(inputFiles);
        if (calls.length === 1) return await firstGate.promise;
        return OK;
      }).session,
      new PoolMemory(),
      () => 1,
      () => 5_000,
    );
    pool.hold();
    try {
      const owner = {};
      const edit = () => ({ owner, catalogRevision: "v1", expired: () => async () => undefined });
      const p0 = pool.run({ root: "/repo", policies: ["/a.rerail"], options: {}, inputFiles: ["busy.py"] });
      const p1 = pool.run({ root: "/repo", policies: ["/a.rerail"], options: {}, inputFiles: ["a.py", "b.py"] }, edit);
      const p2 = pool.run({ root: "/repo-other", policies: ["/a.rerail"], options: {}, inputFiles: ["c.py"] }, edit);
      const p3 = pool.run({ root: "/repo", policies: ["/a.rerail"], options: {}, inputFiles: ["a.py"] }, edit);
      const p4 = pool.run({ root: "/repo", policies: ["/a.rerail"], options: {}, inputFiles: ["a.py"] }, edit);
      // p3 was replaced in place by p4, while p1 kept b.py in its original turn; p1 and p4 batch for /repo ahead of /repo-other.
      expect(await p3).toEqual({ status: "left" });
      expect(pool.queued).toBe(3);
      firstGate.resolve(OK);
      expect(await Promise.all([p0, p1, p2, p4])).toEqual([OK, OK, OK, OK]);
      expect(calls).toEqual([["busy.py"], ["b.py", "a.py"], ["c.py"]]);
    } finally {
      await pool.release();
    }
  });

  it("batches queued checks sharing root and policies into one worker run and partitions findings per caller", async () => {
    const firstGate = Promise.withResolvers<RrRunOutcome>();
    const calls: { root: string; inputFiles: readonly string[] | undefined }[] = [];
    const finding = (path: string) => ({
      policy: "no-assert",
      clause: "Bad",
      code: "B101",
      message: `bad in ${path}`,
      path,
      line: 1,
      tag: null,
      parameters: {},
      span: { startByte: 0, endByte: 8, startLine: 0, startColumn: 0, endLine: 0, endColumn: 8 },
      fix: null,
    });
    const pool = new RrLocalPool(
      () => makeWorker(async (root, _policies, inputFiles) => {
        calls.push({ root, inputFiles });
        if (inputFiles?.includes("busy.py")) return await firstGate.promise;
        return {
          status: "completed",
          files: inputFiles?.length ?? 0,
          wallMs: 15,
          peakRssBytes: 1024,
          failures: [],
          findings: (inputFiles ?? []).map(finding),
        };
      }).session,
      new PoolMemory(),
      () => 1,
      () => 5_000,
    );
    pool.hold();
    try {
      const p0 = pool.run({ root: "/repo-a", policies: ["/p.rerail"], options: {}, inputFiles: ["busy.py"] });
      const p1 = pool.run({ root: "/repo-a", policies: ["/p.rerail"], options: {}, inputFiles: ["a1.py"] });
      const pOtherRoot = pool.run({ root: "/repo-b", policies: ["/p.rerail"], options: {}, inputFiles: ["b1.py"] });
      const p2 = pool.run({ root: "/repo-a", policies: ["/p.rerail"], options: {}, inputFiles: ["a2.py"] });
      firstGate.resolve(OK);
      const [r0, r1, rOther, r2] = await Promise.all([p0, p1, pOtherRoot, p2]);
      expect(r0).toEqual(OK);
      // a1.py and a2.py batched into one run for /repo-a; /repo-b ran separately.
      expect(calls).toEqual([
        { root: "/repo-a", inputFiles: ["busy.py"] },
        { root: "/repo-a", inputFiles: ["a1.py", "a2.py"] },
        { root: "/repo-b", inputFiles: ["b1.py"] },
      ]);
      expect(r1.status === "completed" ? r1.findings.map(f => f.path) : []).toEqual(["a1.py"]);
      expect(r2.status === "completed" ? r2.findings.map(f => f.path) : []).toEqual(["a2.py"]);
      expect(rOther.status === "completed" ? rOther.findings.map(f => f.path) : []).toEqual(["b1.py"]);
    } finally {
      await pool.release();
    }
  });

  it("scales burst workers up to burstLimit under concurrent load and retires idle burst workers back to the base limit", async () => {
    vi.useFakeTimers();
    const gates = [Promise.withResolvers<RrRunOutcome>(), Promise.withResolvers<RrRunOutcome>(), Promise.withResolvers<RrRunOutcome>()];
    const workers: FakeWorker[] = [];
    const pool = new RrLocalPool(
      () => {
        const index = workers.length;
        const worker = makeWorker(async () => await gates[index]!.promise);
        workers.push(worker);
        return worker.session;
      },
      new PoolMemory(),
      () => 1,
      () => 5_000,
      () => 3,
    );
    pool.hold();
    try {
      const p1 = pool.run({ root: "/wt-1", policies: ["/p.rerail"], options: {}, inputFiles: ["a.py"] });
      const p2 = pool.run({ root: "/wt-2", policies: ["/p.rerail"], options: {}, inputFiles: ["b.py"] });
      const p3 = pool.run({ root: "/wt-3", policies: ["/p.rerail"], options: {}, inputFiles: ["c.py"] });
      expect(pool.queued).toBe(0);
      expect(pool.workerCount).toBe(3);

      for (const gate of gates) gate.resolve(OK);
      expect(await Promise.all([p1, p2, p3])).toEqual([OK, OK, OK]);
      expect(pool.workerCount).toBe(3);

      // After idle timeout, excess burst workers close down to the base limit of 1.
      await vi.advanceTimersByTimeAsync(30_000);
      expect(pool.workerCount).toBe(1);
      expect(workers.filter(w => w.closed)).toHaveLength(2);
    } finally {
      await pool.release();
    }
  });

  it("partitions batched findings across slash styles (Windows backslashes vs POSIX forward slashes)", async () => {
    const firstGate = Promise.withResolvers<RrRunOutcome>();
    const finding = (path: string) => ({
      policy: "no-assert",
      clause: "Bad",
      code: "B101",
      message: `bad in ${path}`,
      path,
      line: 1,
      tag: null,
      parameters: {},
      span: { startByte: 0, endByte: 8, startLine: 0, startColumn: 0, endLine: 0, endColumn: 8 },
      fix: null,
    });
    const pool = new RrLocalPool(
      () => makeWorker(async (_root, _policies, inputFiles) => {
        if (inputFiles?.includes("busy.py")) return await firstGate.promise;
        return {
          status: "completed",
          files: inputFiles?.length ?? 0,
          wallMs: 12,
          peakRssBytes: 1024,
          failures: [],
          findings: (inputFiles ?? []).map(p => finding(p.replaceAll("/", "\\"))),
        };
      }).session,
      new PoolMemory(),
      () => 1,
      () => 5_000,
    );
    pool.hold();
    try {
      const p0 = pool.run({ root: "/repo-win", policies: ["/p.rerail"], options: {}, inputFiles: ["busy.py"] });
      const p1 = pool.run({ root: "/repo-win", policies: ["/p.rerail"], options: {}, inputFiles: ["app/a1.py"] });
      const p2 = pool.run({ root: "/repo-win", policies: ["/p.rerail"], options: {}, inputFiles: ["app/a2.py"] });
      firstGate.resolve(OK);
      const [, r1, r2] = await Promise.all([p0, p1, p2]);
      expect(r1.status === "completed" ? r1.findings.map(f => f.path) : []).toEqual(["app\\a1.py"]);
      expect(r2.status === "completed" ? r2.findings.map(f => f.path) : []).toEqual(["app\\a2.py"]);
    } finally {
      await pool.release();
    }
  });
});
