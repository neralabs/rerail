import { setImmediate as settle } from "node:timers/promises";
import { describe, expect, it } from "vitest";
import { CheckoutRrSession, type ResidentRrSession } from "../../../src/engine/rr/rr-checkout-session.js";
import type { RrSessionRun } from "../../../src/engine/rr/rr-session.js";
import type { RrBudgets, RrFinding, RrRunOutcome } from "../../../src/engine/rr/rr-runner.js";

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

  it("is waited for once ready, whatever its first run took, until a run after it takes longer than a boundary waits", async () => {
    const fake = fakeSession();
    const { shared } = checkout(fake);
    shared.warm(RULES);
    await settle();
    expect(shared.quick).toBe(false);
    fake.runs[0]!.end(completed([], 40_000));
    await settle();
    expect(shared.quick).toBe(true);
    void shared.check(RULES);
    await settle();
    fake.runs[1]!.end(completed([], 25_000));
    await settle();
    expect(shared.quick).toBe(false);
    void shared.check(RULES);
    await settle();
    fake.runs[2]!.end(completed([], 700));
    await settle();
    expect(shared.quick).toBe(true);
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

  it("gives a check the run after the one going on, shared by the checks asked meanwhile, with the run before it", async () => {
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
    expect(ran.before?.findings.map(found => found.path)).toEqual(["a.py"]);
  });

  it("gives the first run a scan's deadline and later runs an edit's", async () => {
    const fake = fakeSession();
    const { shared } = checkout(fake);
    shared.warm(RULES);
    await settle();
    fake.runs[0]!.end(completed([]));
    void shared.check(RULES);
    await settle();
    expect(fake.runs[0]!.deadlineMs).toBe(10 * 60_000);
    expect(fake.runs[1]!.deadlineMs).toBe(5 * 60_000);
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
