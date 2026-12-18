import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, realpathSync, renameSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { setImmediate as settle } from "node:timers/promises";
import { afterAll, afterEach, describe, expect, it, vi } from "vitest";
import { CheckoutRrSession, type ResidentRrSession, type StartResidentSession } from "../../../src/engine/rr/rr-checkout-session.js";
import { clearBudgetStops, forgetBudgetStops, repositoryOf } from "../../../src/engine/rr/rr-over-budget.js";
import { NOTHING_RUN, PoolMemory, RrRunSlots } from "../../../src/engine/rr/rr-run-slots.js";
import type { RrSessionRun } from "../../../src/engine/rr/rr-session.js";
import type { RrBudgets, RrFinding, RrRunOutcome } from "../../../src/engine/rr/rr-runner.js";
import { removeFolder } from "../../support/platform/remove-folder.js";

const MIB = 1024 ** 2;

afterEach(() => {
  vi.restoreAllMocks();
  vi.unstubAllEnvs();
  forgetBudgetStops();
});

/** The message of a check of rules Rerail turned off for the repository (decision 0796): `over` the checkout whose run passed `passed`. */
const stoppedMessage = (over: string, passed: string, raise: string): RegExp => new RegExp(
  `^Not checked: Rerail turned these \\.rerail rules off in every checkout of this repository at \\d{4}-\\d\\d-\\d\\d \\d\\d:\\d\\d UTC, because a run of them over ${over.replaceAll(/[.*+?^${}()|[\]\\/]/gu, "\\$&")} ${passed}\\. They stay on in your settings\\. To run them again, raise ${raise} in the Rerail daemon's environment and restart the daemon, or narrow them to fewer folders and choose Try again on the rule in the dashboard\\. Or turn them off there\\.$`,
  "u",
);

/** What the daemon's log is told from now on: its `.rerail` lines. */
function daemonLog(): () => string[] {
  const write = vi.spyOn(process.stderr, "write").mockReturnValue(true);
  return () => write.mock.calls.map(([text]) => String(text)).filter(text => text.startsWith("rerail: .rerail: "));
}

const BUDGETS: RrBudgets = { deadlineMs: 30_000, threads: 2, memoryBytes: 1024 ** 3, store: false };
const RULES = { policies: ["/packs/a.rerail"], options: {}, fingerprints: { a: "a@1" } };
const OTHER_RULES = { policies: ["/packs/a.rerail", "/packs/b.rerail"], options: {}, fingerprints: { a: "a@1", b: "b@1" } };

/** Where the tests' checkouts are: a session's run in a checkout whose folder is gone starts no child. */
const folders = realpathSync(mkdtempSync(join(tmpdir(), "rr-checkout-session-")));

afterAll(async () => {
  await removeFolder(folders);
});

let made = 0;

/** A checkout folder named for `name`, made now, its own. */
function folder(name: string): string {
  const path = join(folders, `${name}-${made++}`);
  mkdirSync(path, { recursive: true });
  return path;
}

function finding(path: string): RrFinding {
  return { policy: "a", clause: "Found", code: "F001", message: "found", path, line: 1, span: null, tag: null, parameters: {}, fix: null };
}

const completed = (findings: RrFinding[], wallMs = 1): RrRunOutcome => ({ status: "completed", findings, failures: [], files: 1, wallMs, peakRssBytes: 1 });

/** A run a fake session was given: the checkout it names, the run, its deadline, and how the test ends it. */
interface FakeRun {
  readonly root: string;
  readonly run: RrSessionRun;
  readonly deadlineMs: number;
  readonly end: (outcome: RrRunOutcome) => void;
}

/** A resident session whose runs end when the test says, the runs it was given, the checkouts it forgot, and whether it was closed. */
interface FakeSession {
  readonly session: ResidentRrSession;
  readonly runs: FakeRun[];
  readonly forgotten: string[];
  lose(why: string | undefined): void;
  closed(): boolean;
}

function fakeSession(): FakeSession {
  const runs: FakeRun[] = [];
  const forgotten: string[] = [];
  let lost: string | undefined;
  let closed = false;
  const session: ResidentRrSession = {
    get lost() {
      return lost;
    },
    run: (root, run, deadlineMs) => {
      const { promise, resolve } = Promise.withResolvers<RrRunOutcome>();
      runs.push({ root, run, deadlineMs, end: resolve });
      return promise;
    },
    forget: root => void forgotten.push(root),
    close: async () => {
      closed = true;
    },
  };
  return {
    session, runs, forgotten,
    lose: (why: string | undefined) => {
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
  const shared = new CheckoutRrSession(root, report => {
    starts += 1;
    reported = report;
    return fake.session;
  }, slots);
  shared.hold();
  return { shared, root, starts: () => starts, report: (rssBytes: number) => reported!(rssBytes) };
}

/**
 * Each checkout warmed with `RULES` in their shared pool: each run completed as its turn comes, its cold run and then
 * the check with nothing changed that its end asked for, until every checkout has had both.
 */
async function warmedInTurn(checkouts: readonly { readonly shared: CheckoutRrSession }[], fakes: readonly FakeSession[]): Promise<void> {
  for (const { shared } of checkouts) shared.warm(RULES);
  const ended = fakes.map(() => 0);
  while (ended.some(count => count < 2)) {
    await settle();
    fakes.forEach((fake, index) => {
      while (ended[index]! < Math.min(fake.runs.length, 2)) fake.runs[ended[index]!++]!.end(completed([]));
    });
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
    shared.warm({ policies: [], options: {}, fingerprints: {} });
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

  it("is lost for its rules when its first run passes its memory cap, says so, and ends their later checks at once, run by none", async () => {
    const fake = fakeSession();
    const { shared, starts } = checkout(fake);
    shared.warm(RULES);
    await settle();
    fake.lose("the .rerail session process was stopped (memory)");
    fake.runs[0]!.end({ status: "killed", reason: "memory", wallMs: 1, peakRssBytes: 2, budgets: BUDGETS });
    await settle();
    expect(shared.lost).toBe("the .rerail session's first run passed its memory cap of 1024 MiB");
    expect([shared.ready, shared.overBudget, shared.takesChecks, shared.startsAgain]).toEqual([false, true, true, false]);
    const checked = await shared.check(RULES);
    expect(checked.outcome).toEqual({
      status: "unrun", overBudget: true, message: expect.stringMatching(stoppedMessage("this checkout", "passed its memory cap of 1024 MiB", "RERAIL_RR_MEMORY_MB")),
    });
    expect([starts(), fake.runs.length]).toEqual([1, 1]);
    // Other rules are another program: they start again.
    expect(shared.warm(OTHER_RULES)).toBeDefined();
    await settle();
    expect([starts(), fake.runs.map(entry => entry.run.policies)]).toEqual([2, [RULES.policies, OTHER_RULES.policies]]);
  });

  it("keeps rules whose first run passed a budget off at every later check, however late, until the person chooses Try again: then the next check reads the checkout cold", async () => {
    const fake = fakeSession();
    const { shared, starts, root } = checkout(fake);
    const now = Date.now();
    const clock = vi.spyOn(Date, "now").mockReturnValue(now);
    shared.warm(RULES);
    await settle();
    fake.lose("the .rerail session process was stopped (deadline)");
    fake.runs[0]!.end({ status: "killed", reason: "deadline", wallMs: 600_000, peakRssBytes: 2, budgets: { ...BUDGETS, deadlineMs: 600_000 } });
    await settle();
    expect(shared.budgetStop).toMatchObject({ since: now, reason: "deadline", passedIn: root });
    // A day later a check still runs nothing: no time ends the stop.
    clock.mockReturnValue(now + 24 * 3_600_000);
    fake.lose(undefined);
    expect((await shared.check(RULES)).outcome).toMatchObject({ status: "unrun", overBudget: true });
    expect([starts(), shared.startsAgain]).toEqual([1, false]);
    // Try again: the next check starts a child of its own and reads the checkout cold; a completed run runs them as before.
    expect(clearBudgetStops(stop => stop.repository === repositoryOf(root))).toBe(1);
    expect(shared.startsAgain).toBe(true);
    const retried = shared.check(RULES);
    await settle();
    expect([starts(), fake.runs.map(entry => entry.deadlineMs)]).toEqual([2, [10 * 60_000, 10 * 60_000]]);
    fake.runs[1]!.end(completed([]));
    expect((await retried).outcome.status).toBe("completed");
    expect([shared.budgetStop, shared.overBudget]).toEqual([undefined, false]);
  });

  it("closes its process and starts another, reading cold, where the checkout's folder was replaced at its path by one made while it was moved aside", async () => {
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
      // A folder made while the old one is moved aside cannot take its file number. Made after the old one is removed,
      // it could take that number and, within one tick of the file clock, its birth too, and then nothing tells it from
      // the old one. A folder with the old number born later, as a clone removed and cloned again can be on ext4, is
      // the next case.
      const gone = `${root}-gone`;
      renameSync(root, gone);
      mkdirSync(root);
      await removeFolder(gone);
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

  it("closes its process and starts another, reading cold, where a folder with the old one's file number, born later, is at the checkout's path", async () => {
    // No test can make the disk hand a removed folder's file number to the next one, so the session reads the folder
    // from the case: as a clone removed and cloned again, or a worktree added in its place, can be on ext4, the old
    // folder's device and file number, born one tick of the file clock (4 ms on some Linux kernels) later.
    let born = 1_000_000n;
    const fake = fakeSession();
    let starts = 0;
    const shared = new CheckoutRrSession(folder("checkout"), () => {
      starts += 1;
      return fake.session;
    }, new RrRunSlots(), () => ({ dev: 1n, ino: 2n, birthtimeNs: born }));
    shared.hold();
    shared.warm(RULES);
    await settle();
    fake.runs[0]!.end(completed([]));
    const kept = shared.check(RULES);
    await settle();
    fake.runs[1]!.end(completed([]));
    expect((await kept).before).toBeDefined();
    born += 4_000_000n;
    const checked = shared.check(RULES);
    await settle();
    expect([fake.closed(), starts]).toEqual([true, 2]);
    expect(fake.runs[2]!.deadlineMs).toBe(10 * 60_000);
    fake.runs[2]!.end(completed([]));
    expect((await checked).before).toBeUndefined();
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
    // `b`'s check starts it again at its turn only where what it held fits: beside `a`'s 20 it does not, so the check
    // ends at its turn, run by none, and the checkout's edits go to the runs after edits.
    expect((await b!.shared.check(RULES)).outcome).toEqual({ status: "unrun", overBudget: false, message: b!.shared.lost });
    expect(b!.starts()).toBe(1);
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

  it("ends a session no check waits for before one whose check waits for its turn, older though that one is", async () => {
    const slots = new RrRunSlots(undefined, new PoolMemory(() => 10 * MIB));
    const fakes = [fakeSession(), fakeSession(), fakeSession()];
    const checkouts = fakes.map((fake, index) => checkout(fake, slots, folder(`checkout-${index}`)));
    const [a, b, c] = checkouts;
    await warmedInTurn(checkouts, fakes);
    const told = daemonLog();
    // `a` checks an edit, holding the turn; `b`, the least recently used, has a check waiting behind it; `c` is idle.
    const first = a!.shared.check(RULES);
    const waiting = b!.shared.check(RULES);
    await settle();
    b!.report(4 * MIB);
    c!.report(4 * MIB);
    a!.report(4 * MIB);
    expect(fakes.map(fake => fake.closed())).toEqual([false, false, true]);
    expect(told()).toEqual([expect.stringMatching(/the session was ended for memory: the \.rerail children of this process held 12 MiB together \(3 children\), past their budget of 10 MiB, and it had no check waiting/u)]);
    fakes[0]!.runs[2]!.end(completed([]));
    expect((await first).outcome.status).toBe("completed");
    await settle();
    fakes[1]!.runs[2]!.end(completed([]));
    expect((await waiting).outcome.status).toBe("completed");
  });

  it("starts a session the memory budget ended again at its check's turn where the most it held fits, once for its rules", async () => {
    const slots = new RrRunSlots(undefined, new PoolMemory(() => 10));
    const fakes = [fakeSession(), fakeSession()];
    const checkouts = fakes.map((fake, index) => checkout(fake, slots, folder(`checkout-${index}`)));
    const [a, b] = checkouts;
    await warmedInTurn(checkouts, fakes);
    // `a` held 8 at most and 2 last: what it takes again is its most.
    a!.report(8);
    a!.report(2);
    b!.report(9);
    expect(fakes.map(fake => fake.closed())).toEqual([true, false]);
    b!.report(3);
    expect(a!.shared.startsAgain).toBe(false);
    b!.report(2);
    expect([a!.shared.startsAgain, a!.shared.takesChecks]).toEqual([true, true]);
    // The check starts it again at its turn, cold, rather than failing.
    const checked = a!.shared.check(RULES);
    await settle();
    expect([a!.starts(), fakes[0]!.runs.at(-1)!.deadlineMs]).toEqual([2, 10 * 60_000]);
    fakes[0]!.runs.at(-1)!.end(completed([]));
    expect((await checked).outcome.status).toBe("completed");
    await settle();
    fakes[0]!.runs.at(-1)!.end(completed([]));
    await settle();
    // `b` checks: `a`, ended again for the same rules, does not start again for them, and its checks go elsewhere.
    const other = b!.shared.check(RULES);
    await settle();
    a!.report(9);
    expect(fakes[0]!.closed()).toBe(true);
    expect([a!.shared.startsAgain, a!.shared.takesChecks]).toEqual([false, false]);
    expect((await a!.shared.check(RULES)).outcome).toMatchObject({ status: "unrun", overBudget: false });
    expect(a!.starts()).toBe(2);
    fakes[1]!.runs.at(-1)!.end(completed([]));
    await other;
  });

  it("gives a check of a ready session its turn before other checkouts' cold runs asked for before it", async () => {
    const { promise: held, resolve: endHeld } = Promise.withResolvers<RrRunOutcome>();
    const slots = new RrRunSlots(() => held);
    const ready = fakeSession();
    const a = checkout(ready, slots, folder("ready"));
    a.shared.warm(RULES);
    await settle();
    ready.runs[0]!.end(completed([]));
    await settle();
    ready.runs[1]!.end(completed([], 300));
    await settle();
    const audited = slots.run({ start: () => ({ root: "/audited", policies: ["/packs/a.rerail"] }) });
    const cold = fakeSession();
    const b = checkout(cold, slots, folder("cold"));
    b.shared.warm(RULES);
    await settle();
    expect(a.shared.quickWithin(1_000)).toBe(false);
    endHeld(NOTHING_RUN);
    await audited;
    await settle();
    expect(cold.runs).toHaveLength(1);
    const checked = a.shared.check(RULES);
    const coldAgain = fakeSession();
    const c = checkout(coldAgain, slots, folder("cold-again"));
    c.shared.warm(RULES);
    cold.runs[0]!.end(completed([]));
    await settle();
    // `a`'s check goes before `c`'s cold run, asked for before it.
    expect([ready.runs.length, cold.runs.length, coldAgain.runs.length]).toEqual([3, 1, 0]);
    ready.runs[2]!.end(completed([]));
    await checked;
    await settle();
    // Then `b`'s own measuring check, a check too, and only then `c`'s cold run.
    expect([cold.runs.length, coldAgain.runs.length]).toEqual([2, 0]);
  });

  it("ends a check whose turn has not come within its wait, its run's deadline, as waited, starting no run for it", async () => {
    vi.stubEnv("RERAIL_RR_DEADLINE_MS", "50");
    const fake = fakeSession();
    const { shared } = checkout(fake);
    shared.warm(RULES);
    await settle();
    const told = daemonLog();
    // The cold run goes on past the check's wait.
    const checked = await shared.check(RULES);
    expect(checked.outcome).toMatchObject({ status: "waited", waitMs: 50, behind: 1 });
    expect(told()).toEqual([expect.stringMatching(/: a check waited \d+ s behind 1 \.rerail runs, its whole wait of 50 ms \(its run's deadline\): it was not run\n$/u)]);
    fake.runs[0]!.end(completed([]));
    await settle();
    // Only the cold run's own measuring check follows it.
    expect(fake.runs).toHaveLength(2);
  });

  it("ends a check waiting for its turn at once when the last session in the checkout lets it go, leaving the pool's queue", async () => {
    const { promise: held, resolve: endHeld } = Promise.withResolvers<RrRunOutcome>();
    const slots = new RrRunSlots(() => held);
    void slots.run({ start: () => ({ root: "/other", policies: ["/packs/a.rerail"] }) });
    const fake = fakeSession();
    const { shared, starts } = checkout(fake, slots);
    const checked = shared.check(RULES);
    await settle();
    expect(slots.pending).toBe(2);
    void shared.release();
    expect((await checked).outcome).toEqual({ status: "unrun", overBudget: false, message: "the sessions that worked in the checkout ended" });
    expect(slots.pending).toBe(1);
    endHeld(NOTHING_RUN);
    await settle();
    expect(starts()).toBe(0);
  });

  it("lets a removed checkout's resident child go when the pool next takes a turn", async () => {
    const root = realpathSync(mkdtempSync(join(tmpdir(), "rr-checkout-removed-")));
    const slots = new RrRunSlots(async () => NOTHING_RUN);
    const fake = fakeSession();
    const { shared, report } = checkout(fake, slots, root);
    shared.warm(RULES);
    await settle();
    fake.runs[0]!.end(completed([]));
    await settle();
    fake.runs[1]!.end(completed([]));
    await settle();
    report(4 * MIB);
    await removeFolder(root);
    expect(fake.closed()).toBe(false);
    const told = daemonLog();
    await slots.run({ start: () => ({ root: "/other", policies: ["/packs/a.rerail"] }) });
    expect(fake.closed()).toBe(true);
    expect(told()).toEqual([`rerail: .rerail: ${root}: the checkout was removed: its session's child, which held 4 MiB at most, is let go\n`]);
  });

  it("skips the run of rules whose first run over another checkout of the repository passed its deadline, queued or asked later, telling the daemon's log once", async () => {
    const repository = folder("repository");
    const git = (...args: string[]) => execFileSync("git", ["-C", repository, "-c", "user.name=rerail", "-c", "user.email=rerail@example.com", ...args]);
    git("init", "-q");
    git("commit", "-q", "--allow-empty", "-m", "first");
    const worktrees = folder("worktrees");
    const [queued, later] = [join(worktrees, "agent-a"), join(worktrees, "agent-b")];
    git("worktree", "add", "-q", queued);
    git("worktree", "add", "-q", "-b", "agent-b", later);
    const slots = new RrRunSlots();
    const told = daemonLog();
    const main = fakeSession();
    const first = checkout(main, slots, repository);
    first.shared.warm(RULES);
    await settle();
    // A worktree's first run waits behind the main checkout's when that one passes its deadline: it starts no child.
    const waiting = fakeSession();
    const second = checkout(waiting, slots, queued);
    void second.shared.warm(RULES);
    const waited = second.shared.check(RULES);
    main.lose("the .rerail session process was stopped (deadline)");
    main.runs[0]!.end({ status: "killed", reason: "deadline", wallMs: 600_000, peakRssBytes: 2048 * MIB, budgets: { ...BUDGETS, deadlineMs: 600_000 } });
    expect((await waited).outcome).toMatchObject({ status: "unrun", overBudget: true });
    expect(second.starts()).toBe(0);
    const added = fakeSession();
    const third = checkout(added, slots, later);
    void third.shared.warm(RULES);
    const checked = await third.shared.check(RULES);
    expect(third.starts()).toBe(0);
    expect(checked.outcome).toEqual({
      status: "unrun", overBudget: true,
      message: expect.stringMatching(stoppedMessage(`${repository}, another checkout of this repository,`, "passed its deadline of 600000 ms", "RERAIL_RR_DEADLINE_MS \\(milliseconds\\)")),
    });
    expect(third.shared.overBudget).toBe(true);
    await third.shared.check(RULES);
    expect(told()).toEqual([
      expect.stringMatching(/^rerail: \.rerail: .*: the session's first run of 1 rule files was stopped after 600 s: it passed its deadline of 600000 ms, holding 2048 MiB at most; Rerail turned these rules off in every checkout of the repository at .*, their checks recorded as not checked, until the budget is raised, the rules change or Try again is chosen in the dashboard\n$/u),
      expect.stringMatching(/^rerail: \.rerail: .*agent-a: the run of 1 rule files is not made here, and their checks are recorded as not checked: Not checked: Rerail turned these/u),
      expect.stringMatching(/^rerail: \.rerail: .*agent-b: the run of 1 rule files is not made here, /u),
    ]);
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

  it("finds the pool's turn free only while no run holds it or waits for it", async () => {
    const { promise: audit, resolve: endAudit } = Promise.withResolvers<RrRunOutcome>();
    const slots = new RrRunSlots(() => audit);
    const { shared } = checkout(fakeSession(), slots);
    expect(shared.turnFree).toBe(true);
    const audited = slots.run({ start: () => ({ root: "/checkout", policies: ["/packs/a.rerail"] }) });
    expect(shared.turnFree).toBe(false);
    const waiting = slots.run({ start: () => ({ root: "/other", policies: ["/packs/a.rerail"] }) });
    expect(shared.turnFree).toBe(false);
    endAudit(NOTHING_RUN);
    await Promise.all([audited, waiting]);
    expect(shared.turnFree).toBe(true);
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

/** A Git repository made now, with one commit, and a worktree of it outside it: two checkouts of one repository. */
function repositoryWithWorktree(): { main: string; worktree: string } {
  const main = folder("repository");
  const git = (...args: string[]) => execFileSync("git", ["-C", main, "-c", "user.name=rerail", "-c", "user.email=rerail@example.com", ...args]);
  git("init", "-q");
  git("commit", "-q", "--allow-empty", "-m", "first");
  const worktree = join(folder("worktrees"), "agent-a");
  git("worktree", "add", "-q", worktree);
  return { main, worktree };
}

/**
 * Checkout sessions at `roots`, each held once, in the pool `slots`: every child any of them starts is a fake of its
 * own, in `children` in the order started, its memory reports by `report(child, bytes)`.
 */
function sharing(roots: readonly string[], slots = new RrRunSlots()) {
  const children: FakeSession[] = [];
  const reports: ((rssBytes: number) => void)[] = [];
  const start: StartResidentSession = report => {
    const fake = fakeSession();
    children.push(fake);
    reports.push(report);
    return fake.session;
  };
  const checkouts = roots.map(root => {
    const shared = new CheckoutRrSession(root, start, slots);
    shared.hold();
    return shared;
  });
  return { checkouts, children, report: (child: number, rssBytes: number) => reports[child]!(rssBytes) };
}

/** Each run `children` are given ends `completed` with nothing found as it comes, until none comes. */
async function completeAll(children: readonly FakeSession[]): Promise<void> {
  const ended = new Map<FakeSession, number>();
  for (let quiet = 0; quiet < 3; quiet += 1) {
    await settle();
    for (const child of children) {
      const from = ended.get(child) ?? 0;
      if (from < child.runs.length) quiet = 0;
      for (const run of child.runs.slice(from)) run.end(completed([]));
      ended.set(child, child.runs.length);
    }
  }
}

describe("a repository's resident .rerail session, shared by its checkouts", () => {
  it("runs every checkout of the repository on one child, each run naming its checkout, each check judged by its own checkout's last run", async () => {
    const { main, worktree } = repositoryWithWorktree();
    const { checkouts: [a, b], children } = sharing([main, worktree]);
    a!.warm(RULES);
    await settle();
    const child = children[0]!;
    child.runs[0]!.end(completed([finding("a.py")]));
    await settle();
    child.runs[1]!.end(completed([finding("a.py")]));
    await settle();
    b!.warm(RULES);
    await settle();
    child.runs[2]!.end(completed([finding("b.py")]));
    await settle();
    child.runs[3]!.end(completed([finding("b.py")]));
    await settle();
    // Two checks asked together are two runs, each over its own checkout.
    const checkedA = a!.check(RULES);
    const checkedB = b!.check(RULES);
    expect(checkedA).not.toBe(checkedB);
    await settle();
    child.runs[4]!.end(completed([finding("a.py"), finding("c.py")]));
    await settle();
    child.runs[5]!.end(completed([finding("b.py")]));
    expect((await checkedA).before?.findings.map(found => found.path)).toEqual(["a.py"]);
    expect((await checkedB).before?.findings.map(found => found.path)).toEqual(["b.py"]);
    expect(children).toHaveLength(1);
    expect(child.runs.map(run => [run.root, run.deadlineMs])).toEqual([
      [main, 10 * 60_000], [main, 5 * 60_000],
      // The worktree's first run has no run of its own before it: a scan's deadline, though its child is warm.
      [worktree, 10 * 60_000], [worktree, 5 * 60_000],
      [main, 5 * 60_000], [worktree, 5 * 60_000],
    ]);
  });

  it("lets one checkout go without ending the child the others use, forgetting its outputs; the last one lets the child go", async () => {
    const { main, worktree } = repositoryWithWorktree();
    const { checkouts: [a, b], children } = sharing([main, worktree]);
    a!.warm(RULES);
    b!.warm(RULES);
    await completeAll(children);
    const child = children[0]!;
    void a!.release();
    expect([child.closed(), child.forgotten]).toEqual([false, [main]]);
    const checked = b!.check(RULES);
    await settle();
    child.runs.at(-1)!.end(completed([]));
    expect((await checked).outcome.status).toBe("completed");
    expect(child.runs.at(-1)!.root).toBe(worktree);
    void b!.release();
    expect(child.closed()).toBe(true);
    expect(children).toHaveLength(1);
  });

  it("lets a removed worktree stop using the child the main checkout keeps, its check ending with nothing read", async () => {
    const { main, worktree } = repositoryWithWorktree();
    const slots = new RrRunSlots(async () => NOTHING_RUN);
    const { checkouts: [a, b], children } = sharing([main, worktree], slots);
    a!.warm(RULES);
    b!.warm(RULES);
    await completeAll(children);
    const child = children[0]!;
    const runs = child.runs.length;
    await removeFolder(worktree);
    const told = daemonLog();
    // The pool's next turn lets the removed worktree go; the child stays for the main checkout.
    await slots.run({ start: () => ({ root: "/other", policies: ["/packs/a.rerail"] }) });
    expect(told()).toEqual([`rerail: .rerail: ${worktree}: the checkout was removed: it stops using its repository's session, which 1 other checkouts use\n`]);
    expect((await b!.check(RULES)).outcome).toEqual({ status: "failed", message: `${worktree} was removed` });
    expect([child.closed(), child.forgotten, child.runs.length]).toEqual([false, [worktree], runs]);
    const checked = a!.check(RULES);
    await settle();
    child.runs.at(-1)!.end(completed([]));
    expect((await checked).outcome.status).toBe("completed");
    expect(children).toHaveLength(1);
  });

  it("counts the child once in the pool's memory, and an eviction ends it for every checkout using it, which start one again together", async () => {
    const slots = new RrRunSlots(undefined, new PoolMemory(() => 10));
    const { main, worktree } = repositoryWithWorktree();
    const { checkouts: [a, b, c], children, report } = sharing([main, worktree, folder("other")], slots);
    a!.warm(RULES);
    b!.warm(RULES);
    await completeAll(children);
    c!.warm(RULES);
    await completeAll(children);
    expect(children).toHaveLength(2);
    report(0, 4);
    report(1, 4);
    expect(children.map(child => child.closed())).toEqual([false, false]);
    const told = daemonLog();
    // The other repository's child grows: the shared one, the least recently used, is ended, once.
    report(1, 7);
    expect(children.map(child => child.closed())).toEqual([true, false]);
    expect([a!.lost, b!.lost]).toEqual([expect.stringMatching(/passed their memory budget together/u), expect.stringMatching(/passed their memory budget together/u)]);
    const lines = told();
    expect(lines).toHaveLength(1);
    expect(lines[0]).toMatch(/the session was ended for memory: /u);
    expect(lines[0]!.endsWith(`; it served ${main}, ${worktree}\n`)).toBe(true);
    report(1, 2);
    expect([a!.startsAgain, b!.startsAgain]).toEqual([true, true]);
    a!.warm(RULES);
    const checked = b!.check(RULES);
    await completeAll(children);
    expect((await checked).outcome.status).toBe("completed");
    expect(children).toHaveLength(3);
    // Each checkout's first run, then the check that measures it.
    expect(children[2]!.runs.map(run => run.root)).toEqual([main, worktree, main, worktree]);
  });

  it("ends the child for every checkout using it when a run of one passes a budget, whose rules are turned off for the repository until the person acts", async () => {
    const { main, worktree } = repositoryWithWorktree();
    const { checkouts: [a, b], children } = sharing([main, worktree]);
    a!.warm(RULES);
    b!.warm(RULES);
    await completeAll(children);
    const child = children[0]!;
    const killed = a!.check(RULES);
    await settle();
    child.lose("the .rerail session process was stopped (memory)");
    child.runs.at(-1)!.end({ status: "killed", reason: "memory", wallMs: 1, peakRssBytes: 2, budgets: BUDGETS });
    expect((await killed).outcome.status).toBe("killed");
    expect(child.closed()).toBe(true);
    expect([a!.lost, a!.overBudget, a!.startsAgain]).toEqual(["the .rerail session's check passed its memory cap of 1024 MiB", true, false]);
    expect([b!.lost, b!.overBudget, b!.takesChecks]).toEqual([`the .rerail session was ended: its check over ${main} passed its memory cap of 1024 MiB`, true, true]);
    // The worktree's check runs nothing either; after Try again, it starts another child, which reads it cold.
    expect((await b!.check(RULES)).outcome).toMatchObject({ status: "unrun", overBudget: true });
    expect(children).toHaveLength(1);
    clearBudgetStops(stop => stop.repository === repositoryOf(main));
    const checked = b!.check(RULES);
    await settle();
    expect(children).toHaveLength(2);
    expect(children[1]!.runs.map(run => [run.root, run.deadlineMs])).toEqual([[worktree, 10 * 60_000]]);
    children[1]!.runs[0]!.end(completed([]));
    expect(await checked).toMatchObject({ outcome: { status: "completed" }, before: undefined });
  });

  it("ends the child for every checkout using it when a run of one fails in it, each starting another at its next rules load", async () => {
    const { main, worktree } = repositoryWithWorktree();
    const { checkouts: [a, b], children } = sharing([main, worktree]);
    a!.warm(RULES);
    b!.warm(RULES);
    await completeAll(children);
    const failed = a!.check(RULES);
    await settle();
    children[0]!.runs.at(-1)!.end({ status: "failed", message: "the engine panicked" });
    expect((await failed).outcome.status).toBe("failed");
    expect(children[0]!.closed()).toBe(true);
    expect([a!.lost, b!.lost]).toEqual(["a run of the .rerail session failed: the engine panicked", `the .rerail session was ended: its run over ${main} failed: the engine panicked`]);
    expect([a!.startsAgain, b!.startsAgain]).toEqual([true, true]);
    a!.warm(RULES);
    b!.warm(RULES);
    await completeAll(children);
    expect([a!.lost, b!.lost, children.length]).toEqual([undefined, undefined, 2]);
  });

  it("runs a check queued after its checkout's warm run cold where the child was ended while it waited: a first run's deadline, and a kill of it a first run's", async () => {
    const { main, worktree } = repositoryWithWorktree();
    const { checkouts: [a, b], children } = sharing([main, worktree]);
    a!.warm(RULES);
    b!.warm(RULES);
    await completeAll(children);
    // The worktree's check holds the pool's turn; the main checkout's, queued behind it, was asked after a warm run.
    const failing = b!.check(RULES);
    await settle();
    const queued = a!.check(RULES);
    await settle();
    children[0]!.runs.at(-1)!.end({ status: "failed", message: "the engine panicked" });
    expect((await failing).outcome.status).toBe("failed");
    await settle();
    // Its turn starts another child, which has read nothing of the main checkout.
    expect(children).toHaveLength(2);
    expect(children[1]!.runs.map(run => [run.root, run.deadlineMs])).toEqual([[main, 10 * 60_000]]);
    children[1]!.lose("the .rerail session process was stopped (deadline)");
    children[1]!.runs[0]!.end({ status: "killed", reason: "deadline", wallMs: 600_000, peakRssBytes: 2, budgets: { ...BUDGETS, deadlineMs: 600_000 } });
    expect((await queued).outcome.status).toBe("killed");
    expect(a!.lost).toBe("the .rerail session's first run passed its deadline of 600000 ms");
  });
});
