import { mkdtempSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { AuditRecorder, AuditResult } from "../../../src/engine/audit/audit.js";
import { ruleFileSha256 } from "../../../src/engine/rr/rr-rule-reads.js";
import type { RuleSteerDelivery, SteerMetadata } from "../../../src/engine/code-rule/code-rule.js";
import { droppedSteers } from "../../support/steers.js";
import type { CodeRuleDslCatalog, RerailRuleEntry } from "../../../src/engine/code-rule/code-rule-dsl-catalog.js";
import { CheckoutRerailRuns } from "../../../src/engine/rr/rr-checkout-runs.js";
import { CheckoutRrSession, type ResidentRrSession, type RrSessionCheck } from "../../../src/engine/rr/rr-checkout-session.js";
import { type BudgetStop, ruleSetFingerprints } from "../../../src/engine/rr/rr-over-budget.js";
import { RerailEditChecks } from "../../../src/engine/rr/rr-edit-checks.js";
import { RerailEditRuns } from "../../../src/engine/rr/rr-edit-runs.js";
import { RerailLocalChecks } from "../../../src/engine/rr/rr-local-checks.js";
import { RrLocalPool } from "../../../src/engine/rr/rr-local-pool.js";
import { SHARD_MAX_RULES } from "../../../src/engine/rr/rr-local-shards.js";
import { PoolMemory, PROCESS_SLOTS } from "../../../src/engine/rr/rr-run-slots.js";
import { removeFolder } from "../../support/platform/remove-folder.js";

const tempDirs: string[] = [];

afterEach(async () => {
  vi.useRealTimers();
  vi.restoreAllMocks();
  while (tempDirs.length > 0) await removeFolder(tempDirs.pop()!);
});

/** A session's `.rerail` runs of a checkout whose catalog's version stays `v1`, its edits waited for 1 s. */
function checkoutRuns(
  rerailRules: readonly RerailRuleEntry[] = [], localPool?: RrLocalPool, root = "/rr-checkout-runs", notes: string[] = [], results: AuditResult[] = [],
  delivery: RuleSteerDelivery = { requestSteer: async () => undefined, requestNote: (_sessionId, content) => void notes.push(content) },
): CheckoutRerailRuns {
  const catalog = { status: { version: "v1" }, snapshot: () => ({ rerailRules }) } as unknown as CodeRuleDslCatalog;
  const audits: AuditRecorder = { start: () => "audit", finish: (_id, result) => void results.push(result), progress: () => undefined, interrupt: () => undefined };
  return new CheckoutRerailRuns({
    sessionId: "session", workspaceRoot: root, catalog, audits, nestedCheckouts: () => [], editCheckWaitMs: 1_000,
    steerTarget: { sessionId: "session", delivery, workspaceRoot: root, presentPath: path => path, steerShell: undefined },
  }, localPool);
}

describe("a session's .rerail runs of one checkout", () => {
  it("starts the checkout's session again at the next rules load where it is to, though the rules did not change", async () => {
    const warm = vi.spyOn(CheckoutRrSession.prototype, "warm").mockResolvedValue(undefined);
    const startsAgain = vi.spyOn(CheckoutRrSession.prototype, "startsAgain", "get").mockReturnValue(false);
    const runs = checkoutRuns();
    try {
      await runs.open();
      runs.rulesChanged();
      expect(warm).toHaveBeenCalledTimes(1);
      // A run that failed lost the session: the next rules load, the catalog's version the same, starts it again.
      startsAgain.mockReturnValue(true);
      runs.rulesChanged();
      expect(warm).toHaveBeenCalledTimes(2);
      expect(runs.takeRulesWarming()).toBeDefined();
    } finally {
      await runs.close();
    }
  });

  it.each([true, false])("checks a waiting edit when the catalog reads the changed rule again (fileLocal: %s)", async fileLocal => {
    const root = realpathSync(mkdtempSync(join(tmpdir(), "rr-checkout-rule-")));
    tempDirs.push(root);
    const path = join(root, "check.rerail");
    const readRule = (): RerailRuleEntry => ({
      id: "check", fileLocal, files: [{ path, sha256: ruleFileSha256(path)! }], config: null, placement: [{ folder: "", mode: "steer" }],
      documents: [{ path, scope: { include: ["**/*.ts"], exclude: [], text: [] }, language: "typescript" }],
      provenance: { ruleId: "check", revision: 1, payloadHash: "h", source: { kind: "pack", id: "sample", packId: "sample" }, repositoryKey: "repo", checkoutPath: root, placement: [] },
    });
    writeFileSync(join(root, "a.ts"), "x\n");
    writeFileSync(path, "first");
    const rules = [readRule()];
    const results: AuditResult[] = [];
    const pool = new RrLocalPool();
    const outcome = { status: "completed" as const, findings: [], failures: [], files: 1, wallMs: 1, peakRssBytes: 1 };
    vi.spyOn(pool, "warm").mockResolvedValue(undefined);
    vi.spyOn(pool, "run").mockResolvedValue(outcome);
    vi.spyOn(CheckoutRrSession.prototype, "warm").mockResolvedValue(undefined);
    vi.spyOn(CheckoutRrSession.prototype, "takesChecks", "get").mockReturnValue(true);
    vi.spyOn(CheckoutRrSession.prototype, "check").mockResolvedValue({ outcome, before: undefined });
    const runs = checkoutRuns(rules, pool, root, [], results);
    try {
      writeFileSync(path, "second");
      // Repository edits cannot fall back to a queued session run. Each checker must release its own edit.
      await runs.gather([{ path: "a.ts", language: "typescript", generatedText: "x\n" }], 1, "repository", "log", "repository");
      expect(results).toMatchObject([{ status: "failed", failures: [{ ruleId: "check", code: "adapter-error" }] }]);
      rules[0] = readRule();
      runs.rulesChanged();
      await vi.waitFor(() => expect(results.map(result => result.status)).toEqual(["failed", "completed"]), { interval: 1 });
    } finally { await runs.close(); }
  });

  function residentCheckout(delivery?: RuleSteerDelivery) {
    vi.spyOn(CheckoutRrSession.prototype, "warm").mockResolvedValue(undefined);
    vi.spyOn(CheckoutRrSession.prototype, "takesChecks", "get").mockReturnValue(true);
    vi.spyOn(CheckoutRrSession.prototype, "quickWithin").mockReturnValue(true);
    const check = vi.spyOn(CheckoutRrSession.prototype, "check");
    const root = realpathSync(mkdtempSync(join(tmpdir(), "rr-checkout-turn-")));
    tempDirs.push(root);
    const crossRule: RerailRuleEntry = {
      id: "cross-ts", fileLocal: false, files: [], config: null, placement: [{ folder: "", mode: "steer" }],
      documents: [{ path: "/rules/cross-ts.rerail", scope: { include: ["**/*.ts"], exclude: [], text: [] }, language: "typescript" }],
      provenance: { ruleId: "cross-ts", revision: 1, payloadHash: "h", source: { kind: "pack", id: "sample", packId: "sample" }, repositoryKey: "repo", checkoutPath: root, placement: [] },
    };
    const results: AuditResult[] = [];
    return { root, check, results, runs: checkoutRuns([crossRule], undefined, root, [], results, delivery) };
  }

  it("checks a dropped cross-file warning once at the next write, not also when that write reads the rules", async () => {
    const drops = droppedSteers();
    const sent: SteerMetadata[] = [];
    const { root, runs, check } = residentCheckout({ ...drops, requestSteer: async (_id, _delivery, _content, metadata) => { sent.push(metadata!); } });
    const findings = [{
      policy: "cross-ts", clause: "Found", code: "F001", message: "avoid x", path: "a.ts", line: 1, tag: null, parameters: {}, fix: null,
      span: { startByte: 0, endByte: 1, startLine: 0, startColumn: 0, endLine: 0, endColumn: 1 },
    }];
    check.mockResolvedValue({ outcome: { status: "completed", findings, failures: [], files: 1, wallMs: 1, peakRssBytes: 1 }, before: undefined });
    const write = async (revision: number, previousText: string, generatedText: string) => {
      writeFileSync(join(root, "a.ts"), generatedText);
      runs.writing(["a.ts"]);
      runs.rulesChanged();
      await runs.gather([{ path: "a.ts", language: "typescript", previousText, generatedText }], revision, "ai-output", "steer", "session");
    };
    try {
      await write(1, "", "x\n");
      drops.drop(sent[0], 2);
      await write(3, "x\n", "x\ny\n");
      expect([check.mock.calls.length, sent.map(steer => steer.revision)]).toEqual([2, [1, 3]]);
    } finally { await runs.close(); }
  });

  it("checks a change no session made again at the turn's end in the checkout's session, after its run there failed twice", async () => {
    const { runs, check, results } = residentCheckout();
    const failed: RrSessionCheck = { outcome: { status: "failed", message: "the session's process ended" }, before: undefined };
    const completed: RrSessionCheck = { outcome: { status: "completed", findings: [], failures: [], files: 1, wallMs: 1, peakRssBytes: 1 }, before: undefined };
    check.mockResolvedValueOnce(failed).mockResolvedValueOnce(failed).mockResolvedValue(completed);
    try {
      await runs.gather([{ path: "a.ts", language: "typescript", generatedText: "x\n" }], 1, "touched-files", "log", "repository");
      // A first failure runs again at once, a second waits for the turn's end: once both are recorded, no third ran.
      await vi.waitFor(() => expect(results.map(result => result.status)).toEqual(["failed", "failed"]), { interval: 1 });
      expect(check).toHaveBeenCalledTimes(2);
      runs.turnEnded();
      await vi.waitFor(() => expect(results.map(result => result.status)).toEqual(["failed", "failed", "completed"]), { interval: 1 });
      expect(check).toHaveBeenCalledTimes(3);
    } finally {
      await runs.close();
    }
  });

  it("waits to open for its first run, 5 s at most, while the pool can start that run at once", async () => {
    vi.useFakeTimers();
    // The first run and the check that measures it go on past the wait.
    const warm = vi.spyOn(CheckoutRrSession.prototype, "warm").mockReturnValue(new Promise<void>(() => undefined));
    const runs = checkoutRuns();
    let opened = false;
    const opening = runs.open().then(() => {
      opened = true;
    });
    try {
      await vi.advanceTimersByTimeAsync(4_999);
      expect([warm.mock.calls.length, opened]).toEqual([1, false]);
      await vi.advanceTimersByTimeAsync(1);
      await opening;
      expect(opened).toBe(true);
    } finally {
      await runs.close();
    }
  });

  it("opens at once while another run holds the pool's turn, its first run going on behind it", async () => {
    vi.useFakeTimers();
    const warm = vi.spyOn(CheckoutRrSession.prototype, "warm").mockReturnValue(new Promise<void>(() => undefined));
    const { promise: held, resolve: release } = Promise.withResolvers<void>();
    const other = PROCESS_SLOTS.take(() => held);
    const runs = checkoutRuns();
    try {
      // Settles with no time passing: no wait was begun.
      await runs.open();
      expect(warm).toHaveBeenCalledTimes(1);
    } finally {
      release();
      await other;
      await runs.close();
    }
  });

  it("gathers no run after edits for rules over budget in the checkout: the check records why they were not checked", async () => {
    vi.spyOn(RerailEditRuns.prototype, "takes").mockReturnValue(true);
    const afterEdits = vi.spyOn(RerailEditRuns.prototype, "gather").mockReturnValue(undefined);
    const checked = vi.spyOn(RerailEditChecks.prototype, "check").mockResolvedValue(undefined);
    // The session's first run passed its deadline: it is lost, but takes the checks of its rules, to record them.
    vi.spyOn(CheckoutRrSession.prototype, "lost", "get").mockReturnValue("the .rerail session's first run passed its deadline of 600000 ms");
    const takesChecks = vi.spyOn(CheckoutRrSession.prototype, "takesChecks", "get").mockReturnValue(true);
    const runs = checkoutRuns();
    const edit = { path: "a.ts", language: "typescript", generatedText: "x" } as const;
    try {
      void runs.gather([edit], 1, "touched-files", "steer", "session");
      expect([checked.mock.calls.length, afterEdits.mock.calls.length]).toEqual([1, 0]);
      // A session lost for another reason (its process ended) hands its edits to the runs after edits.
      takesChecks.mockReturnValue(false);
      expect(runs.gather([edit], 2, "touched-files", "steer", "session")).toBeUndefined();
      expect([checked.mock.calls.length, afterEdits.mock.calls.length]).toEqual([1, 1]);
    } finally {
      await runs.close();
    }
  });

  it("tells the session's agent once per budget stop of its rules, after the check that did not run them, and again at a new stop", async () => {
    vi.spyOn(RerailEditRuns.prototype, "takes").mockReturnValue(true);
    vi.spyOn(RerailEditChecks.prototype, "check").mockResolvedValue(undefined);
    vi.spyOn(CheckoutRrSession.prototype, "takesChecks", "get").mockReturnValue(true);
    vi.spyOn(CheckoutRrSession.prototype, "quickWithin").mockReturnValue(true);
    const stop: BudgetStop = {
      repository: "/repo/.git", ruleIds: ["cross-ts"], rules: { "cross-ts": "cross-ts@1" }, reason: "deadline", budgets: { deadlineMs: 600_000, threads: 2, memoryBytes: 1024 ** 3, store: false },
      passedIn: "/rr-checkout-runs", since: Date.UTC(2026, 11, 11, 12), checkouts: ["/rr-checkout-runs"],
    };
    const budgetStop = vi.spyOn(CheckoutRrSession.prototype, "budgetStop", "get").mockReturnValue(undefined);
    const notes: string[] = [];
    const runs = checkoutRuns([], undefined, "/rr-checkout-runs", notes);
    const edit = { path: "a.ts", language: "typescript", generatedText: "x" } as const;
    try {
      await runs.gather([edit], 1, "touched-files", "steer", "session");
      expect(notes).toEqual([]);
      budgetStop.mockReturnValue(stop);
      await runs.gather([edit], 2, "touched-files", "steer", "session");
      await runs.gather([edit], 3, "touched-files", "steer", "session");
      expect(notes).toEqual([
        "Rerail: Rerail turned the .rerail rule cross-ts off in every checkout of this repository at 2026-12-11 12:00 UTC, because a run of it over /rr-checkout-runs passed its deadline of 600000 ms. Your edits are not checked by it. Tell the user, who decides what to do. To run it again, raise RERAIL_RR_DEADLINE_MS (milliseconds) in the Rerail daemon's environment and restart the daemon, or narrow it to fewer folders and choose Try again on the rule in the dashboard. Or turn it off there.",
      ]);
      // A check of a change no session made tells no agent.
      budgetStop.mockReturnValue({ ...stop, since: stop.since + 1 });
      await runs.gather([edit], 4, "touched-files", "steer", "repository");
      expect(notes).toHaveLength(1);
      await runs.gather([edit], 5, "touched-files", "steer", "session");
      expect(notes).toHaveLength(2);
    } finally {
      await runs.close();
    }
  });

  it("routes file-local rules to the fast lane even while PROCESS_SLOTS is busy and cross-file is over budget", async () => {
    const localRule: RerailRuleEntry = {
      id: "local-ts",
      fileLocal: true,
      documents: [{ path: "/rules/local-ts.rerail", scope: { include: ["**/*.ts"], exclude: [], text: [] }, language: "typescript" }],
      files: [],
      config: null,
      placement: [{ folder: "", mode: "steer" }],
      provenance: { ruleId: "local-ts", revision: 1, payloadHash: "h", source: { kind: "pack", id: "sample", packId: "sample" }, repositoryKey: "repo", checkoutPath: "/rr-checkout-runs", placement: [] },
    };
    const crossRule: RerailRuleEntry = {
      ...localRule,
      id: "cross-ts",
      fileLocal: false,
      documents: [{ path: "/rules/cross-ts.rerail", scope: { include: ["**/*.ts"], exclude: [], text: [] }, language: "typescript" }],
    };

    const localChecked = vi.spyOn(RerailLocalChecks.prototype, "check").mockResolvedValue(undefined);
    vi.spyOn(RerailLocalChecks.prototype, "quickWithin").mockReturnValue(true);
    const crossChecked = vi.spyOn(RerailEditChecks.prototype, "check").mockResolvedValue(undefined);
    const warm = vi.spyOn(CheckoutRrSession.prototype, "warm").mockResolvedValue(undefined);
    vi.spyOn(CheckoutRrSession.prototype, "quickWithin").mockReturnValue(false);
    vi.spyOn(CheckoutRrSession.prototype, "ready", "get").mockReturnValue(false);
    const { promise: held, resolve: release } = Promise.withResolvers<void>();
    const holding = PROCESS_SLOTS.take(() => held);
    const pool = new RrLocalPool();
    const runs = checkoutRuns([localRule, crossRule], pool);
    const edit = { path: "a.ts", language: "typescript", generatedText: "x" } as const;
    try {
      await runs.open();
      // Warm only received the cross-file rule, never the file-local rule.
      expect(warm).toHaveBeenCalledWith({ policies: ["/rules/cross-ts.rerail"], options: {}, fingerprints: ruleSetFingerprints([crossRule]) });
      expect(runs.takes("a.ts")).toBe(true);
      // File-local check is awaited inside the hook even though PROCESS_SLOTS is held and cross-file is not ready.
      const waited = runs.gather([edit], 1, "touched-files", "steer", "session");
      expect(waited).toBeDefined();
      await waited;
      expect(localChecked).toHaveBeenCalledTimes(1);
      expect(crossChecked).toHaveBeenCalledTimes(1);
      // A busy pool lets the tool result through. The turn's end still waits for the queued steer.
      vi.spyOn(pool, "hasCapacity", "get").mockReturnValue(false);
      const queued = Promise.withResolvers<void>();
      localChecked.mockReturnValueOnce(queued.promise);
      expect(runs.gather([edit], 2, "touched-files", "steer", "session")).toBeUndefined();
      let ended = false;
      const settling = runs.settleUnwaited().then(() => { ended = true; });
      await new Promise(resolve => setImmediate(resolve));
      expect(ended).toBe(false);
      queued.resolve();
      await settling;
    } finally {
      release();
      await holding;
      await runs.close();
    }
  });

  it("warms and measures the file-local lane at open (bounded by 5 s when the local pool has capacity) so the first edit is waited for when quick", async () => {
    vi.useFakeTimers();
    const localRule: RerailRuleEntry = {
      id: "local-ts",
      fileLocal: true,
      documents: [{ path: "/rules/local-ts.rerail", scope: { include: ["**/*.ts"], exclude: [], text: [] }, language: "typescript" }],
      files: [],
      config: null,
      placement: [{ folder: "", mode: "steer" }],
      provenance: { ruleId: "local-ts", revision: 1, payloadHash: "h", source: { kind: "pack", id: "sample", packId: "sample" }, repositoryKey: "repo", checkoutPath: "/rr-checkout-runs", placement: [] },
    };
    const crossWarm = vi.spyOn(CheckoutRrSession.prototype, "warm").mockResolvedValue(undefined);
    const localWarm = vi.spyOn(RerailLocalChecks.prototype, "warm").mockReturnValue(new Promise<void>(() => undefined));
    const pool = new RrLocalPool();
    const hasCapacity = vi.spyOn(pool, "hasCapacity", "get");

    // When the local pool has capacity, open waits up to 5 s for the file-local warm/measurement run.
    hasCapacity.mockReturnValue(true);
    const runs = checkoutRuns([localRule], pool);
    let opened = false;
    const opening = runs.open().then(() => { opened = true; });
    try {
      await vi.advanceTimersByTimeAsync(4_999);
      expect([localWarm.mock.calls.length, crossWarm.mock.calls.length, opened]).toEqual([1, 1, false]);
      await vi.advanceTimersByTimeAsync(1);
      await opening;
      expect(opened).toBe(true);
    } finally {
      await runs.close();
    }

    // When all local workers are busy, open does not wait for the file-local warm run (decision 0792).
    hasCapacity.mockReturnValue(false);
    const second = checkoutRuns([localRule], pool);
    try {
      await second.open();
      expect(localWarm).toHaveBeenCalledTimes(2);
    } finally {
      await second.close();
    }
  });

  it("waits for the quick shard at the edit and keeps its unwaited sibling for turn end", async () => {
    vi.spyOn(CheckoutRrSession.prototype, "warm").mockResolvedValue(undefined);
    const root = realpathSync(mkdtempSync(join(tmpdir(), "rr-checkout-split-")));
    tempDirs.push(root);
    writeFileSync(join(root, "a.ts"), "x\n");
    const rules = Array.from({ length: SHARD_MAX_RULES + 1 }, (_, n): RerailRuleEntry => ({
      id: `rule-${n}`, fileLocal: true, files: [], config: null, placement: [{ folder: "", mode: "steer" }],
      documents: [{ path: `/rules/${n}.rerail`, scope: { include: [], exclude: [], text: [] }, language: "typescript" }],
      provenance: { ruleId: `rule-${n}`, revision: 1, payloadHash: "h", source: { kind: "pack", id: "sample", packId: "sample" }, repositoryKey: "repo", checkoutPath: root, placement: [] },
    }));
    const held = Promise.withResolvers<void>();
    const pool = new RrLocalPool(() => ({
      lost: undefined, forget: () => undefined, close: async () => undefined,
      async run(_root, run) {
        const slow = run.policies.length > 1;
        if (slow && run.inputFiles?.length) await held.promise;
        return { status: "completed", findings: [], failures: [], files: 1, wallMs: slow ? 950 : 40, peakRssBytes: 1024 };
      },
    }), new PoolMemory(), () => 2);
    const runs = checkoutRuns(rules, pool, root);
    try {
      await runs.open();
      const edit = { path: "a.ts", language: "typescript", generatedText: "x\n" } as const;
      const waited = runs.gather([edit], 1, "touched-files", "steer", "session");
      expect(waited).toBeDefined();
      await waited;
      let ended = false;
      const settling = runs.settleUnwaited().then(() => { ended = true; });
      await new Promise(resolve => setImmediate(resolve));
      expect(ended).toBe(false);
      held.resolve();
      await settling;
    } finally {
      held.resolve();
      await runs.close();
    }
  });

  for (const limit of [1, 2]) {
    it(`waits for a quick file-local check when gather takes the last free worker (pool limit ${limit})`, async () => {
      vi.spyOn(CheckoutRrSession.prototype, "warm").mockResolvedValue(undefined);
      const root = realpathSync(mkdtempSync(join(tmpdir(), "rr-checkout-gather-")));
      tempDirs.push(root);
      writeFileSync(join(root, "a.ts"), "x\n");
      const localRule: RerailRuleEntry = {
        id: "local-ts",
        fileLocal: true,
        documents: [{ path: "/rules/local-ts.rerail", scope: { include: ["**/*.ts"], exclude: [], text: [] }, language: "typescript" }],
        files: [],
        config: null,
        placement: [{ folder: "", mode: "steer" }],
        provenance: { ruleId: "local-ts", revision: 1, payloadHash: "h", source: { kind: "pack", id: "sample", packId: "sample" }, repositoryKey: "repo", checkoutPath: root, placement: [] },
      };
      const fakeWorker = (): ResidentRrSession => ({
        lost: undefined,
        run: async () => ({ status: "completed", findings: [], failures: [], files: 1, paths: ["a.ts"], wallMs: 10, peakRssBytes: 1024 }),
        forget: () => undefined,
        close: async () => undefined,
      });
      const pool = new RrLocalPool(fakeWorker, new PoolMemory(), () => limit, () => 60_000);
      const runs = checkoutRuns([localRule], pool, root);
      try {
        // Warm the pool (spawns and measures the rule set) and leave worker(s) idle.
        await runs.open();
        await Promise.all(Array.from({ length: limit }, () => pool.run({ root, policies: ["/rules/local-ts.rerail"], options: {}, inputFiles: [] })));
        expect(pool.hasCapacity).toBe(true);
        // Taking the last idle worker must still return a waitable promise because hasCapacity was read before check() started.
        const waited = runs.gather([{ path: "a.ts", language: "typescript", generatedText: "x\n" }], 1, "touched-files", "steer", "session");
        expect(waited).toBeDefined();
        await waited;
      } finally {
        await runs.close();
      }
    });
  }
});
