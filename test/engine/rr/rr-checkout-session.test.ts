import { mkdirSync, mkdtempSync, realpathSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { setImmediate as settle } from "node:timers/promises";
import { afterAll, describe, expect, it } from "vitest";
import { CheckoutRrSession, type ResidentRrSession } from "../../../src/engine/rr/rr-checkout-session.js";
import { NOTHING_RUN, PoolMemory, RrRunSlots } from "../../../src/engine/rr/rr-run-slots.js";
import type { RrSessionRun } from "../../../src/engine/rr/rr-session.js";
import type { RrBudgets, RrFinding, RrRunOutcome } from "../../../src/engine/rr/rr-runner.js";
import { removeFolder } from "../../support/platform/remove-folder.js";

const BUDGETS: RrBudgets = { deadlineMs: 30_000, threads: 2, memoryBytes: 1024 ** 3, store: false };
const RULES = { policies: ["/packs/a.rerail"], options: {} };
const OTHER_RULES = { policies: ["/packs/a.rerail", "/packs/b.rerail"], options: {} };

/** Where the tests' checkouts are: a session's run in a checkout whose folder is gone starts no child. */
const folders = realpathSync(mkdtempSync(join(tmpdir(), "rr-checkout-session-")));

afterAll(async () => {
  await removeFolder(folders);
});

/** The checkout folder `name`, made where it is not there yet. */
function folder(name: string): string {
  const path = join(folders, name);
  mkdirSync(path, { recursive: true });
  return path;
}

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

/**
 * A checkout session over `fake`, held once, in the `.rerail` pool `slots` (its own, unless given): how many times it
 * started a resident session, and a report of its child's memory.
 */
function checkout(fake: FakeSession, slots = new RrRunSlots(), root = folder("checkout")) {
  let starts = 0;
  let reported: ((rssBytes: number) => void) | undefined;
  const shared = new CheckoutRrSession(root, (_root, report) => {
    starts += 1;
    reported = report;
    return fake.session;
  }, slots);
  shared.hold();
  return { shared, starts: () => starts, report: (rssBytes: number) => reported!(rssBytes) };
}

/**
 * Each checkout warmed with `RULES` in their shared pool: each cold run completed in its turn, then each check with
 * nothing changed that its end asked for, queued behind the cold runs asked for before it.
 */
async function warmedInTurn(checkouts: readonly { readonly shared: CheckoutRrSession }[], fakes: readonly FakeSession[]): Promise<void> {
  for (const { shared } of checkouts) shared.warm(RULES);
  for (const run of [0, 1]) {
    for (const fake of fakes) {
      await settle();
      fake.runs[run]!.end(completed([]));
    }
  }
  await settle();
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
  it("is waited for by a host whose wait its last check ended within, first the check with nothing changed after its cold run", async () => {
    const fake = fakeSession();
    const { shared } = checkout(fake);
    shared.warm(RULES);
    await settle();
    expect(shared.quickWithin(10_000)).toBe(false);
    // The Python pack's first run; then the check that measures what a check costs: 2.84 s with nothing changed.
    fake.runs[0]!.end(completed([], 40_000));
    await settle();
    expect(fake.runs.map(entry => entry.run.policies)).toEqual([RULES.policies, RULES.policies]);
    fake.runs[1]!.end(completed([], 2_840));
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

  it("is not waited for after a cold run, however quick, until the check that measures it has ended, which its warming waits for", async () => {
    const fake = fakeSession();
    const { shared } = checkout(fake);
    let warmed = false;
    void shared.warm(RULES).then(() => {
      warmed = true;
    });
    await settle();
    fake.runs[0]!.end(completed([], 600));
    await settle();
    // An edit now steers at the turn's end: the session is ready, so the turn's end waits for its check.
    expect([shared.ready, shared.quickWithin(1_000), warmed]).toEqual([true, false, false]);
    fake.runs[1]!.end(completed([], 40));
    await settle();
    expect([shared.quickWithin(1_000), warmed]).toEqual([true, true]);
  });

  it("lets an edit's check asked during the cold run measure it, with no check of its own", async () => {
    const fake = fakeSession();
    const { shared } = checkout(fake);
    shared.warm(RULES);
    await settle();
    const checked = shared.check(RULES);
    fake.runs[0]!.end(completed([], 40_000));
    await settle();
    fake.runs[1]!.end(completed([], 300));
    await checked;
    await settle();
    expect([fake.runs.length, shared.quickWithin(1_000)]).toEqual([2, true]);
  });

  it("is neither ready nor waited for while the first run of rules just changed goes on, whatever the last ones took", async () => {
    const fake = fakeSession();
    const { shared } = checkout(fake);
    shared.warm(RULES);
    await settle();
    fake.runs[0]!.end(completed([]));
    await settle();
    fake.runs[1]!.end(completed([], 300));
    await settle();
    expect(shared.quickWithin(1_000)).toBe(true);
    // An edit made now waits behind the cold run of the new rules: no boundary waits for it, a turn's end included.
    shared.warm(OTHER_RULES);
    await settle();
    expect([shared.ready, shared.quickWithin(10_000)]).toEqual([false, false]);
    fake.runs[2]!.end(completed([], 40_000));
    await settle();
    expect([shared.ready, shared.quickWithin(1_000), shared.quickWithin(10_000)]).toEqual([true, false, false]);
    expect(fake.runs[3]!.run.policies).toEqual(OTHER_RULES.policies);
    fake.runs[3]!.end(completed([], 300));
    await settle();
    expect(shared.quickWithin(1_000)).toBe(true);
  });

  it("forgets how long its checks took once the rules change, until the new rules' cold run is measured", async () => {
    const fake = fakeSession();
    const { shared } = checkout(fake);
    shared.warm(RULES);
    await settle();
    fake.runs[0]!.end(completed([]));
    await settle();
    fake.runs[1]!.end(completed([], 25_000));
    await settle();
    expect(shared.quickWithin(10_000)).toBe(false);
    shared.warm(OTHER_RULES);
    await settle();
    fake.runs[2]!.end(completed([], 400));
    await settle();
    expect(shared.quickWithin(1_000)).toBe(false);
    fake.runs[3]!.end(completed([], 100));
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
    fake.runs[1]!.end(completed([]));
    await settle();
    shared.warm(RULES);
    await settle();
    expect(fake.runs).toHaveLength(2);
    shared.warm(OTHER_RULES);
    await settle();
    expect(fake.runs.map(entry => entry.run.policies)).toEqual([RULES.policies, RULES.policies, OTHER_RULES.policies]);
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
    }, new RrRunSlots());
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
    const shared = new CheckoutRrSession(folder("checkout"), () => {
      throw new Error("spawn failed");
    }, new RrRunSlots());
    shared.hold();
    const ran = await shared.check(RULES);
    expect(ran.outcome).toEqual({ status: "failed", message: "the .rerail session could not start: spawn failed" });
    expect(shared.lost).toBe("the .rerail session could not start: spawn failed");
  });

  it("starts again at the next rules load once for the rules a run failed with, and again once the rules change", async () => {
    const fake = fakeSession();
    const { shared, starts } = checkout(fake);
    shared.warm(RULES);
    await settle();
    fake.runs[0]!.end({ status: "failed", message: "the engine panicked" });
    await settle();
    expect(shared.startsAgain).toBe(true);
    shared.warm(RULES);
    await settle();
    expect([shared.lost, starts()]).toEqual([undefined, 2]);
    // The session started again fails the same way: an error the engine meets at every run is no reason to read the
    // checkout cold at every rules load.
    fake.runs[1]!.end({ status: "failed", message: "the engine panicked" });
    await settle();
    expect(shared.startsAgain).toBe(false);
    shared.warm(RULES);
    await settle();
    expect([starts(), fake.runs.length]).toEqual([2, 2]);
    shared.warm(OTHER_RULES);
    await settle();
    expect([shared.lost, starts()]).toEqual([undefined, 3]);
  });

  it("ends the least recently used session not holding the pool's turn once the pool's children pass their memory budget together, never the one holding it", async () => {
    const slots = new RrRunSlots(undefined, new PoolMemory(() => 10));
    const fakes = [fakeSession(), fakeSession(), fakeSession()];
    const checkouts = fakes.map((fake, index) => checkout(fake, slots, folder(`checkout-${index}`)));
    const [a, b, c] = checkouts;
    await warmedInTurn(checkouts, fakes);
    // `a` checks an edit: `b` is now the least recently used.
    const checked = a!.shared.check(RULES);
    await settle();
    b!.report(4);
    c!.report(4);
    a!.report(4);
    expect(fakes.map(fake => fake.closed())).toEqual([false, true, false]);
    expect(b!.shared.lost).toMatch(/^the \.rerail session was ended: the \.rerail children of this process passed their memory budget/u);
    // Past the budget alone, the session holding the turn is kept: `c`, idle, is ended.
    a!.report(20);
    expect(fakes.map(fake => fake.closed())).toEqual([false, true, true]);
    expect(a!.shared.lost).toBeUndefined();
    fakes[0]!.runs[2]!.end(completed([]));
    expect((await checked).outcome.status).toBe("completed");
    // The checkout ended goes to the runs after edits, its checks failing at once.
    expect((await b!.shared.check(RULES)).outcome).toMatchObject({ status: "failed", message: b!.shared.lost });
  });

  it("starts a session the memory budget ended again at a rules load where what it held fits", async () => {
    const slots = new RrRunSlots(undefined, new PoolMemory(() => 10));
    const fakes = [fakeSession(), fakeSession()];
    const checkouts = fakes.map((fake, index) => checkout(fake, slots, folder(`checkout-${index}`)));
    const [a, b] = checkouts;
    await warmedInTurn(checkouts, fakes);
    a!.report(6);
    b!.report(6);
    expect(fakes.map(fake => fake.closed())).toEqual([true, false]);
    // Its 6 do not fit beside `b`'s 6.
    expect(a!.shared.startsAgain).toBe(false);
    a!.shared.warm(RULES);
    await settle();
    expect(a!.starts()).toBe(1);
    b!.report(3);
    expect(a!.shared.startsAgain).toBe(true);
    a!.shared.warm(RULES);
    await settle();
    expect([a!.starts(), a!.shared.lost, fakes[0]!.runs.length]).toEqual([2, undefined, 3]);
  });

  it("takes its turn in the pool's queue: its runs wait for the runs asked for before them, and the runs asked for after wait for its own", async () => {
    const { promise: afterEdits, resolve: endAfterEdits } = Promise.withResolvers<RrRunOutcome>();
    const slots = new RrRunSlots(() => afterEdits);
    const fake = fakeSession();
    const { shared, starts } = checkout(fake, slots);
    const other = { start: () => ({ root: "/other", policies: ["/packs/a.rerail"] }) };
    const before = slots.run(other);
    shared.warm(RULES);
    await settle();
    // Another checkout's run after edits holds the turn: the session's child is not even started.
    expect([starts(), fake.runs.length]).toEqual([0, 0]);
    endAfterEdits(NOTHING_RUN);
    await before;
    await settle();
    expect([starts(), fake.runs.length]).toEqual([1, 1]);
    let started = false;
    const after = slots.run({ start: () => {
      started = true;
      return other.start();
    } });
    await settle();
    expect(started).toBe(false);
    fake.runs[0]!.end(completed([]));
    await after;
    expect(started).toBe(true);
  });

  it("is not waited for while another run holds or waits for the pool's turn: its check would wait behind it", async () => {
    const { promise: audit, resolve: endAudit } = Promise.withResolvers<RrRunOutcome>();
    const slots = new RrRunSlots(() => audit);
    const fake = fakeSession();
    const { shared } = checkout(fake, slots);
    shared.warm(RULES);
    await settle();
    fake.runs[0]!.end(completed([]));
    await settle();
    fake.runs[1]!.end(completed([], 600));
    await settle();
    expect(shared.quickWithin(1_000)).toBe(true);
    const audited = slots.run({ start: () => ({ root: "/checkout", policies: ["/packs/a.rerail"] }) });
    expect(shared.quickWithin(10_000)).toBe(false);
    endAudit(NOTHING_RUN);
    await audited;
    expect(shared.quickWithin(1_000)).toBe(true);
  });

  it("is ended when the turn's run after edits passes the pool's memory budget beside it, which that run's child is then held within", async () => {
    const slots = new RrRunSlots(async run => {
      run.reported?.(8);
      return NOTHING_RUN;
    }, new PoolMemory(() => 10));
    const fake = fakeSession();
    const { shared, report } = checkout(fake, slots);
    shared.warm(RULES);
    await settle();
    fake.runs[0]!.end(completed([]));
    await settle();
    fake.runs[1]!.end(completed([]));
    await settle();
    report(4);
    expect(fake.closed()).toBe(false);
    await slots.run({ start: () => ({ root: "/checkout", policies: ["/packs/a.rerail"] }) });
    expect(fake.closed()).toBe(true);
    expect(shared.lost).toMatch(/passed their memory budget together/u);
    // The run's child has left the pool: what the session held fits again at the next rules load.
    expect(shared.startsAgain).toBe(true);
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
