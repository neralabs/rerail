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

  it("keeps one worker across edits when two stored programs take each file, as a pool with nothing stored does: a pin of a worker's room for several programs", async () => {
    const first = makeWorker(async () => OK);
    const start = vi.fn(() => makeWorker(async () => OK).session).mockReturnValueOnce(first.session);
    const pool = new RrLocalPool(start, new PoolMemory(), () => 1);
    pool.hold();
    try {
      const keys = ["a".repeat(64), "b".repeat(64)];
      for (const path of ["first.js", "next.js"]) {
        const checks = keys.map(programKey => pool.run({
          root: "/repo", policies: [`/${programKey}.rerail`], options: {}, programKey, inputFiles: [path],
        }));
        expect(await Promise.all(checks)).toEqual([OK, OK]);
      }
      expect(start).toHaveBeenCalledTimes(1);
    } finally {
      await pool.release();
    }
  });

  it("gives a later edit the worker that checked a file with the program, not one that only warmed it", async () => {
    const warming = Promise.withResolvers<RrRunOutcome>();
    const workers: FakeWorker[] = [];
    const pool = new RrLocalPool(
      () => {
        const first = workers.length === 0;
        const worker = makeWorker(async () => (first && worker.calls.length === 1 ? await warming.promise : OK));
        workers.push(worker);
        return worker.session;
      },
      new PoolMemory(),
      () => 2,
    );
    pool.hold();
    try {
      const program = { root: "/repo", policies: ["/a.rerail"], options: {}, programKey: "a".repeat(64) };
      const warm = pool.warm(program);
      // The first edit comes while the opening's warm-up holds the first worker, which has read no file's program.
      expect(await pool.run({ ...program, inputFiles: ["first.py"] })).toEqual(OK);
      warming.resolve(OK);
      await warm;
      expect(await pool.run({ ...program, inputFiles: ["second.py"] })).toEqual(OK);
      expect(workers.map(worker => worker.calls.map(call => call.inputFiles))).toEqual([[[]], [["first.py"], ["second.py"]]]);
      // The worker that checked a file holds the program, so its build is not waited for (`RerailLocalChecks`).
      expect([pool.holds(program), pool.holds({ ...program, policies: ["/b.rerail"] })]).toEqual([true, false]);
    } finally {
      await pool.release();
    }
  });

  it("gives an edit the worker that compiled its program with no key, and no key, once the program is stored, as a pool with nothing stored does: a pin of the no-key rule", async () => {
    const runs: unknown[][] = [];
    let started = 0;
    const pool = new RrLocalPool(() => {
      const index = started++;
      return {
        lost: undefined,
        async run(_root, run) {
          runs.push([index, run.inputFiles, run.programKey]);
          return OK;
        },
        forget: () => undefined,
        async close() { return undefined; },
      };
    }, new PoolMemory(), () => 2);
    pool.hold();
    try {
      // Two small programs nothing stored warm at once, each on a worker of its own that compiles it in memory.
      const one = { root: "/repo", policies: ["/a.rerail"], options: {} };
      const other = { ...one, policies: ["/b.rerail"] };
      await Promise.all([pool.warm(one), pool.warm(other)]);
      runs.length = 0;
      // The daemon has stored the second program since, so its edit names the stored copy's key.
      expect(await pool.run({ ...other, programKey: "b".repeat(64), inputFiles: ["a.py"] })).toEqual(OK);
      expect(runs).toEqual([[1, ["a.py"], undefined]]);
    } finally {
      await pool.release();
    }
  });

  /** Two workers whose run of a file `gates` names waits for its gate; each worker's runs are recorded. */
  function gatedPool(gates: Record<string, Promise<RrRunOutcome>>): { pool: RrLocalPool; workers: FakeWorker[] } {
    const workers: FakeWorker[] = [];
    const pool = new RrLocalPool(() => {
      const worker = makeWorker((_root, _policies, inputFiles) => gates[inputFiles?.[0] ?? ""] ?? Promise.resolve(OK));
      workers.push(worker);
      return worker.session;
    }, new PoolMemory(), () => 2);
    pool.hold();
    return { pool, workers };
  }
  const stored = (name: string) => ({ root: "/repo", policies: [`/${name}.rerail`], options: {}, programKey: name.repeat(64) });
  const filesRun = (workers: readonly FakeWorker[]) => workers.map(worker => worker.calls.map(call => call.inputFiles?.[0]));

  it.each([
    { name: "waits for the busy worker that checked a file with its program", warm: ["a", "b"], runs: [["first.js", "first.js", "held.js", "next.js"]] },
    { name: "takes another worker while that one compiles a program cold, as a pool with nothing stored does: a pin of the cold-worker rule", warm: ["a"], runs: [["first.js", "held.js"], ["next.js"]] },
  ])("an edit $name", async ({ warm, runs }) => {
    const busy = Promise.withResolvers<RrRunOutcome>();
    const { pool, workers } = gatedPool({ "held.js": busy.promise });
    try {
      for (const name of warm) expect(await pool.run({ ...stored(name), inputFiles: ["first.js"] })).toEqual(OK);
      const held = pool.run({ ...stored("b"), inputFiles: ["held.js"] });
      const next = pool.run({ ...stored("a"), inputFiles: ["next.js"] });
      busy.resolve(OK);
      expect(await Promise.all([held, next])).toEqual([OK, OK]);
      expect(filesRun(workers)).toEqual(runs);
    } finally {
      await pool.release();
    }
  });

  it("starts a queued edit on a free worker while one ahead of it waits for its program's busy worker", async () => {
    const [busy, other] = [Promise.withResolvers<RrRunOutcome>(), Promise.withResolvers<RrRunOutcome>()];
    const { pool, workers } = gatedPool({ "held.js": busy.promise, "c.js": other.promise });
    try {
      for (const name of ["a", "b"]) expect(await pool.run({ ...stored(name), inputFiles: ["first.js"] })).toEqual(OK);
      const held = pool.run({ ...stored("b"), inputFiles: ["held.js"] });
      const started = pool.run({ ...stored("c"), inputFiles: ["c.js"] });
      const waiting = pool.run({ ...stored("a"), inputFiles: ["next.js"] });
      const later = pool.run({ ...stored("d"), inputFiles: ["later.js"] });
      other.resolve(OK);
      expect(await started).toEqual(OK);
      expect(filesRun(workers)).toEqual([["first.js", "first.js", "held.js"], ["c.js", "later.js"]]);
      busy.resolve(OK);
      expect(await Promise.all([held, waiting, later])).toEqual([OK, OK, OK]);
    } finally {
      await pool.release();
    }
  });

  it("waits for a failed worker's exit at shutdown even after removing it from the pool", async () => {
    const exit = Promise.withResolvers<void>();
    const { session } = makeWorker(async () => ({ status: "failed", message: "boom" }));
    const pool = new RrLocalPool(() => ({ ...session, close: () => exit.promise }), new PoolMemory());
    await pool.run({ root: "/repo", policies: ["/a.rerail"], options: {}, inputFiles: ["a.ts"] });
    const order: string[] = [];
    const closed = pool.closeAll().then(() => order.push("closed"));
    await new Promise<void>(resolve => setImmediate(resolve));
    order.push("exit");
    exit.resolve();
    await closed;
    expect(order).toEqual(["exit", "closed"]);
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
