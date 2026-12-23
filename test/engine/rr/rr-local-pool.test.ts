import { afterEach, describe, expect, it, vi } from "vitest";
import type { ResidentRrSession } from "../../../src/engine/rr/rr-checkout-session.js";
import { RrLocalPool, type RrLocalOutcome } from "../../../src/engine/rr/rr-local-pool.js";
import type { RrRunOutcome } from "../../../src/engine/rr/rr-runner.js";
import { PoolMemory, RrRunSlots } from "../../../src/engine/rr/rr-run-slots.js";

afterEach(() => {
  vi.useRealTimers();
  vi.restoreAllMocks();
});

const OK: RrRunOutcome = { status: "completed", findings: [], failures: [], files: 1, wallMs: 12, peakRssBytes: 64 * 1024 ** 2 };

interface FakeWorker {
  readonly session: ResidentRrSession;
  readonly calls: { root: string; policies: readonly string[]; inputFiles: readonly string[] | undefined; deadlineMs: number }[];
  closed: boolean;
  forgotten: string[];
  setLost(why: string): void;
}

function makeWorker(onRun: (root: string, policies: readonly string[], inputFiles: readonly string[] | undefined, deadlineMs: number) => Promise<RrRunOutcome>): FakeWorker {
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
      async run(root, run, deadlineMs) {
        calls.push({ root, policies: run.policies, inputFiles: run.inputFiles, deadlineMs });
        return await onRun(root, run.policies, run.inputFiles, deadlineMs);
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

  it("runs an expired edit's retry at the turn it kept, before a check queued after it", async () => {
    vi.useFakeTimers();
    const held = Promise.withResolvers<RrRunOutcome>();
    const worker = makeWorker(() => (worker.calls.length === 1 ? held.promise : Promise.resolve(OK)));
    const pool = new RrLocalPool(() => worker.session, new PoolMemory(), () => 1, () => 1_000);
    const request = (file: string) => ({ root: "/repo", policies: ["/a.rerail"], options: {}, inputFiles: [file] });
    const retried: Promise<RrLocalOutcome>[] = [];
    try {
      const busy = pool.run(request("busy.ts"));
      const edit = pool.run(request("a.ts"), () => ({ owner: {}, mode: "steer", expired: () => ({ run: () => void retried.push(pool.run(request("a.ts"))), leave: () => undefined }) }));
      await vi.advanceTimersByTimeAsync(1_000);
      expect(await edit).toMatchObject({ status: "waited" });
      const later = pool.run(request("b.ts"));
      held.resolve(OK);
      await Promise.all([busy, later, ...retried]);
      expect(worker.calls.map(call => call.inputFiles)).toEqual([["busy.ts"], ["a.ts"], ["b.ts"]]);
    } finally {
      await pool.closeAll();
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
    const edits = [pool.run(request, () => ({ owner, mode: "steer", expired: () => ({ run: retry, leave }) }))];
    await vi.advanceTimersByTimeAsync(1_000);
    expect(pool.queued).toBe(1);
    await pool.closeAll();
    held.resolve(OK);
    await Promise.all([busy, ...edits]);
    expect(pool.queued).toBe(0);
    expect(retry).not.toHaveBeenCalled();
    expect(leave).toHaveBeenCalledTimes(1);
  });

  // The agent writes a.ts again while its older check waits behind a warm run, and a cold compile waits after it.
  it("waits on a cold compile only ahead of the turn a newer write takes from the older check it replaces", async () => {
    vi.useFakeTimers();
    const held = Promise.withResolvers<RrRunOutcome>();
    const worker = makeWorker((_root, _policies, inputFiles) => (inputFiles?.[0] === "busy.ts" ? held.promise : Promise.resolve(OK)));
    const pool = new RrLocalPool(() => worker.session, new PoolMemory(), () => 1, () => 1_000, () => 5_000);
    const request = (policy: string, file: string) => ({ root: "/repo", policies: [policy], options: {}, inputFiles: [file] });
    const owner = {};
    const waits: number[] = [];
    const write = () => pool.run(request("/a.rerail", "a.ts"), () => ({
      owner, mode: "steer", expired: waited => { waits.push(waited.waitMs); return { run: () => undefined, leave: () => undefined }; },
    }));
    try {
      await pool.run(request("/a.rerail", "warm.ts"));
      const busy = pool.run(request("/a.rerail", "busy.ts"));
      const older = write();
      const cold = pool.run(request("/b.rerail", "b.ts"));
      const newer = write();
      await vi.advanceTimersByTimeAsync(1_000);
      expect(waits).toEqual([1_000]);
      held.resolve(OK);
      await Promise.all([busy, older, cold, newer]);
    } finally {
      await pool.closeAll();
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

  it("gives cold policy compiles and warm checks queued behind running or queued cold compiles the cold deadline, and invalidates on fingerprint edits", async () => {
    vi.useFakeTimers();
    const gates = new Map<string, PromiseWithResolvers<RrRunOutcome>>();
    const gate = (key: string): PromiseWithResolvers<RrRunOutcome> => {
      const created = Promise.withResolvers<RrRunOutcome>();
      gates.set(key, created);
      return created;
    };
    const workers: FakeWorker[] = [];
    const pool = new RrLocalPool(
      () => {
        const worker = makeWorker(async (_root, policies, inputFiles) => {
          const key = `${policies[0]}:${inputFiles?.join(",") ?? ""}`;
          const pending = gates.get(key);
          if (pending !== undefined) {
            gates.delete(key);
            return await pending.promise;
          }
          return OK;
        });
        workers.push(worker);
        return worker.session;
      },
      new PoolMemory(),
      () => 1,
      () => 1_000,
      () => 5_000,
    );
    pool.hold();
    try {
      // 1. Warm set A at fingerprint "v1": cold compile gets 5 s, warm measurement gets 1 s.
      await pool.warm({ root: "/repo", policies: ["/a.rerail"], options: {}, policyFingerprint: "v1" });
      expect(pool.measuredWallMs(["/a.rerail"], {}, "v1")).toBe(OK.wallMs);

      // 2. Warm check for compiled A queued behind a running cold compile of B does not time out at the 1 s warm deadline.
      const coldBGate = gate("/b.rerail:b.py");
      const coldB = pool.run({ root: "/repo", policies: ["/b.rerail"], options: {}, inputFiles: ["b.py"] });
      const warmBehindRunningCold = pool.run({ root: "/repo", policies: ["/a.rerail"], options: {}, policyFingerprint: "v1", inputFiles: ["a1.ts"] });
      await vi.advanceTimersByTimeAsync(2_000);
      coldBGate.resolve({ ...OK, wallMs: 2_000 });
      expect(await coldB).toEqual({ ...OK, wallMs: 2_000 });
      expect(await warmBehindRunningCold).toEqual(OK);

      // 3. Warm check for compiled A queued behind a *queued* cold compile of C (while worker runs warm A) also gets the cold wait.
      const warmAGate = gate("/a.rerail:a2.ts");
      const coldCGate = gate("/c.rerail:c.py");
      const runningWarmA = pool.run({ root: "/repo", policies: ["/a.rerail"], options: {}, policyFingerprint: "v1", inputFiles: ["a2.ts"] });
      const queuedColdC = pool.run({ root: "/repo", policies: ["/c.rerail"], options: {}, inputFiles: ["c.py"] });
      const warmBehindQueuedCold = pool.run({ root: "/repo", policies: ["/a.rerail"], options: {}, policyFingerprint: "v1", inputFiles: ["a3.ts"] });
      warmAGate.resolve(OK);
      await vi.advanceTimersByTimeAsync(2_000);
      coldCGate.resolve({ ...OK, wallMs: 2_000 });
      expect(await runningWarmA).toEqual(OK);
      expect(await queuedColdC).toEqual({ ...OK, wallMs: 2_000 });
      expect(await warmBehindQueuedCold).toEqual(OK);

      // 4. Editing A's content at the same path changes its fingerprint: invalidates measurement and gets the cold 5 s deadline again.
      expect(pool.measuredWallMs(["/a.rerail"], {}, "v2")).toBeUndefined();
      expect(await pool.run({ root: "/repo", policies: ["/a.rerail"], options: {}, policyFingerprint: "v2", inputFiles: ["a4.ts"] })).toEqual(OK);
      expect(await pool.run({ root: "/repo", policies: ["/a.rerail"], options: {}, policyFingerprint: "v2", inputFiles: ["a5.ts"] })).toEqual(OK);

      expect(workers).toHaveLength(1);
      expect(workers[0]!.calls.map(call => ({ policies: call.policies, inputFiles: call.inputFiles, deadlineMs: call.deadlineMs }))).toEqual([
        { policies: ["/a.rerail"], inputFiles: [], deadlineMs: 5_000 },
        { policies: ["/a.rerail"], inputFiles: [], deadlineMs: 1_000 },
        { policies: ["/b.rerail"], inputFiles: ["b.py"], deadlineMs: 5_000 },
        { policies: ["/a.rerail"], inputFiles: ["a1.ts"], deadlineMs: 1_000 },
        { policies: ["/a.rerail"], inputFiles: ["a2.ts"], deadlineMs: 1_000 },
        { policies: ["/c.rerail"], inputFiles: ["c.py"], deadlineMs: 5_000 },
        { policies: ["/a.rerail"], inputFiles: ["a3.ts"], deadlineMs: 1_000 },
        { policies: ["/a.rerail"], inputFiles: ["a4.ts"], deadlineMs: 5_000 },
        { policies: ["/a.rerail"], inputFiles: ["a5.ts"], deadlineMs: 1_000 },
      ]);
    } finally {
      await pool.release();
    }
  });
});
