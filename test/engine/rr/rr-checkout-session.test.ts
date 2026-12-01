import { mkdirSync, mkdtempSync, realpathSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { setImmediate as settle } from "node:timers/promises";
import { describe, expect, it } from "vitest";
import { CheckoutRrSession, type ResidentRrSession } from "../../../src/engine/rr/rr-checkout-session.js";
import type { RrSessionRun } from "../../../src/engine/rr/rr-session.js";
import type { RrBudgets, RrFinding, RrRunOutcome } from "../../../src/engine/rr/rr-runner.js";
import { removeFolder } from "../../support/platform/remove-folder.js";

const BUDGETS: RrBudgets = { deadlineMs: 30_000, threads: 2, memoryBytes: 1024 ** 3, store: false };
const RULES = { policies: ["/packs/a.rerail"], options: {} };
const OTHER_RULES = { policies: ["/packs/a.rerail", "/packs/b.rerail"], options: {} };

function finding(path: string): RrFinding {
  return { policy: "a", clause: "Found", code: "F001", message: "found", path, line: 1, span: null, tag: null, parameters: {}, fix: null };
}

const completed = (findings: RrFinding[], wallMs = 1): RrRunOutcome => ({ status: "completed", findings, failures: [], files: 1, wallMs, peakRssBytes: 1 });

/** A resident session whose runs end when the test says, the runs it was given, and whether it was closed. */
interface FakeSession {
  readonly session: ResidentRrSession;
  readonly runs: { run: RrSessionRun; deadlineMs: number; end: (outcome: RrRunOutcome) => void }[];
  lose(why: string): void;
  closed(): boolean;
}

function fakeSession(): FakeSession {
  const runs: { run: RrSessionRun; deadlineMs: number; end: (outcome: RrRunOutcome) => void }[] = [];
  let lost: string | undefined;
  let closed = false;
  const session: ResidentRrSession = {
    get lost() {
      return lost;
    },
    run: (run, deadlineMs) => {
      const { promise, resolve } = Promise.withResolvers<RrRunOutcome>();
      runs.push({ run, deadlineMs, end: resolve });
      return promise;
    },
    close: async () => {
      closed = true;
    },
  };
  return {
    session, runs,
    lose: (why: string) => {
      lost = why;
    },
    closed: () => closed,
  };
}

/** A checkout session over `fake`, held once, and how many times it started a resident session. */
function checkout(fake: FakeSession) {
  let starts = 0;
  const shared = new CheckoutRrSession("/checkout", () => {
    starts += 1;
    return fake.session;
  });
  shared.hold();
  return { shared, starts: () => starts };
}

describe("a checkout's resident .rerail session", () => {
  it("makes its first run when warmed, and is ready once that run completes", async () => {
    const fake = fakeSession();
    const { shared, starts } = checkout(fake);
    expect(shared.ready).toBe(false);
    shared.warm(RULES);
    await settle();
    expect(starts()).toBe(1);
    expect(fake.runs.map(entry => entry.run.policies)).toEqual([RULES.policies]);
    fake.runs[0]!.end(completed([]));
    await settle();
    expect(shared.ready).toBe(true);
  });

  // A hook waits 1 s for an edit's checks, OMP and Pi 10 s.
  it("is waited for by a host whose wait its last run after the first ended within, whatever its first run took", async () => {
    const fake = fakeSession();
    const { shared } = checkout(fake);
    shared.warm(RULES);
    await settle();
    expect(shared.quickWithin(10_000)).toBe(false);
    fake.runs[0]!.end(completed([], 40_000));
    await settle();
    expect(shared.quickWithin(1_000)).toBe(true);
    void shared.check(RULES);
    await settle();
    fake.runs[1]!.end(completed([], 2_500));
    await settle();
    expect([shared.quickWithin(1_000), shared.quickWithin(10_000)]).toEqual([false, true]);
    void shared.check(RULES);
    await settle();
    fake.runs[2]!.end(completed([], 25_000));
    await settle();
    expect(shared.quickWithin(10_000)).toBe(false);
    void shared.check(RULES);
    await settle();
    fake.runs[3]!.end(completed([], 700));
    await settle();
    expect(shared.quickWithin(1_000)).toBe(true);
    // Within a hook's second, but too near it: the next check may well pass it.
    void shared.check(RULES);
    await settle();
    fake.runs[4]!.end(completed([], 900));
    await settle();
    expect(shared.quickWithin(1_000)).toBe(false);
  });

  it("is neither ready nor waited for while the first run of rules just changed goes on, whatever the last ones took", async () => {
    const fake = fakeSession();
    const { shared } = checkout(fake);
    shared.warm(RULES);
    await settle();
    fake.runs[0]!.end(completed([]));
    const kept = shared.check(RULES);
    await settle();
    fake.runs[1]!.end(completed([], 300));
    await kept;
    expect(shared.quickWithin(1_000)).toBe(true);
    // An edit made now waits behind the cold run of the new rules: no boundary waits for it, a turn's end included.
    shared.warm(OTHER_RULES);
    await settle();
    expect([shared.ready, shared.quickWithin(10_000)]).toEqual([false, false]);
    fake.runs[2]!.end(completed([], 40_000));
    await settle();
    expect([shared.ready, shared.quickWithin(1_000)]).toEqual([true, true]);
  });

  it("forgets how long its checks took once the rules change, their first run being cold", async () => {
    const fake = fakeSession();
    const { shared } = checkout(fake);
    shared.warm(RULES);
    await settle();
    fake.runs[0]!.end(completed([]));
    void shared.check(RULES);
    await settle();
    fake.runs[1]!.end(completed([], 25_000));
    await settle();
    expect(shared.quickWithin(10_000)).toBe(false);
    shared.warm(OTHER_RULES);
    await settle();
    fake.runs[2]!.end(completed([], 40_000));
    await settle();
    expect(shared.quickWithin(1_000)).toBe(true);
  });

  it("warms again only when the rules change", async () => {
    const fake = fakeSession();
    const { shared } = checkout(fake);
    shared.warm(RULES);
    await settle();
    fake.runs[0]!.end(completed([]));
    await settle();
    shared.warm(RULES);
    await settle();
    expect(fake.runs).toHaveLength(1);
    shared.warm(OTHER_RULES);
    await settle();
    expect(fake.runs.map(entry => entry.run.policies)).toEqual([RULES.policies, OTHER_RULES.policies]);
  });

  it("starts nothing for a checkout with no .rerail rule", async () => {
    const fake = fakeSession();
    const { shared, starts } = checkout(fake);
    shared.warm({ policies: [], options: {} });
    await settle();
    expect(starts()).toBe(0);
  });

  it("gives a check the run after the one going on, shared by the checks asked meanwhile, with no run before it where the rules changed", async () => {
    const fake = fakeSession();
    const { shared } = checkout(fake);
    shared.warm(RULES);
    await settle();
    const first = shared.check(RULES);
    const second = shared.check(OTHER_RULES);
    expect(first).toBe(second);
    // The warm run reads the checkout as it was: the checks wait for the next run.
    expect(fake.runs).toHaveLength(1);
    fake.runs[0]!.end(completed([finding("a.py")]));
    await settle();
    expect(fake.runs).toHaveLength(2);
    // The newest rules asked for.
    expect(fake.runs[1]!.run.policies).toEqual(OTHER_RULES.policies);
    fake.runs[1]!.end(completed([finding("a.py"), finding("b.py")]));
    const ran = await first;
    expect(ran.outcome.status).toBe("completed");
    // The run before carried other rules: what this one finds that it did not is the new rules', no edit's.
    expect(ran.before).toBeUndefined();
  });

  it("gives a check the completed run before it, where that run carried the same rules", async () => {
    const fake = fakeSession();
    const { shared } = checkout(fake);
    shared.warm(RULES);
    await settle();
    fake.runs[0]!.end(completed([finding("a.py")]));
    const checked = shared.check(RULES);
    await settle();
    fake.runs[1]!.end(completed([finding("a.py"), finding("b.py")]));
    expect((await checked).before?.findings.map(found => found.path)).toEqual(["a.py"]);
  });

  it("gives a run of rules it has not run before a scan's deadline, and later runs an edit's", async () => {
    const fake = fakeSession();
    const { shared } = checkout(fake);
    shared.warm(RULES);
    await settle();
    fake.runs[0]!.end(completed([]));
    void shared.check(RULES);
    await settle();
    fake.runs[1]!.end(completed([]));
    void shared.check(OTHER_RULES);
    await settle();
    expect(fake.runs.map(entry => entry.deadlineMs)).toEqual([10 * 60_000, 5 * 60_000, 10 * 60_000]);
  });

  it("is lost when a run fails in its process, which it stops, and starts again when the rules load next", async () => {
    const fake = fakeSession();
    const { shared, starts } = checkout(fake);
    shared.warm(RULES);
    await settle();
    fake.runs[0]!.end(completed([]));
    const checked = shared.check(RULES);
    await settle();
    // A panic the engine contained: the session's store may hold part of the run.
    fake.runs[1]!.end({ status: "failed", message: "the engine panicked" });
    expect((await checked).outcome.status).toBe("failed");
    expect(shared.lost).toBe("a run of the .rerail session failed: the engine panicked");
    expect(fake.closed()).toBe(true);
    expect(shared.quickWithin(10_000)).toBe(false);
    shared.warm(RULES);
    await settle();
    expect(shared.lost).toBeUndefined();
    expect(starts()).toBe(2);
    // The new process reads the checkout cold.
    expect(fake.runs.map(entry => entry.deadlineMs)).toEqual([10 * 60_000, 5 * 60_000, 10 * 60_000]);
  });

  it("says why it is lost, and fails its checks once lost", async () => {
    const fake = fakeSession();
    const { shared } = checkout(fake);
    shared.warm(RULES);
    await settle();
    fake.lose("the .rerail session process was stopped (memory)");
    fake.runs[0]!.end({ status: "killed", reason: "memory", wallMs: 1, peakRssBytes: 2, budgets: BUDGETS });
    await settle();
    expect(shared.lost).toBe("the .rerail session process was stopped (memory)");
    expect(shared.ready).toBe(false);
  });

  it("closes its process and starts another, reading cold, where the checkout's folder was replaced at its path", async () => {
    const root = realpathSync(mkdtempSync(join(tmpdir(), "rr-checkout-replaced-")));
    const fake = fakeSession();
    let starts = 0;
    const shared = new CheckoutRrSession(root, () => {
      starts += 1;
      return fake.session;
    });
    shared.hold();
    try {
      shared.warm(RULES);
      await settle();
      fake.runs[0]!.end(completed([finding("a.py")]));
      const kept = shared.check(RULES);
      await settle();
      fake.runs[1]!.end(completed([]));
      expect((await kept).before).toBeDefined();
      // Removed and made again, as a clone deleted and cloned again, or a worktree added in its place.
      await removeFolder(root);
      mkdirSync(root);
      const checked = shared.check(RULES);
      await settle();
      expect([fake.closed(), starts]).toEqual([true, 2]);
      expect(fake.runs[2]!.deadlineMs).toBe(10 * 60_000);
      fake.runs[2]!.end(completed([]));
      expect((await checked).before).toBeUndefined();
    } finally {
      await removeFolder(root);
    }
  });

  it("is lost when its process cannot start", async () => {
    const shared = new CheckoutRrSession("/checkout", () => {
      throw new Error("spawn failed");
    });
    shared.hold();
    const ran = await shared.check(RULES);
    expect(ran.outcome).toEqual({ status: "failed", message: "the .rerail session could not start: spawn failed" });
    expect(shared.lost).toBe("the .rerail session could not start: spawn failed");
  });

  it("closes its process when the last session working in the checkout lets it go", async () => {
    const fake = fakeSession();
    const { shared } = checkout(fake);
    shared.hold();
    shared.warm(RULES);
    await settle();
    shared.release();
    expect(fake.closed()).toBe(false);
    shared.release();
    expect(fake.closed()).toBe(true);
  });
});
