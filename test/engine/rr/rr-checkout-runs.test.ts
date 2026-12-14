import { mkdtempSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { AuditRecorder } from "../../../src/engine/audit/audit.js";
import type { RuleSteerDelivery } from "../../../src/engine/code-rule/code-rule.js";
import type { CodeRuleDslCatalog, RerailRuleEntry } from "../../../src/engine/code-rule/code-rule-dsl-catalog.js";
import { CheckoutRerailRuns } from "../../../src/engine/rr/rr-checkout-runs.js";
import { CheckoutRrSession, type ResidentRrSession } from "../../../src/engine/rr/rr-checkout-session.js";
import { type BudgetStop, ruleSetFingerprints } from "../../../src/engine/rr/rr-over-budget.js";
import { RerailEditChecks } from "../../../src/engine/rr/rr-edit-checks.js";
import { RerailEditRuns } from "../../../src/engine/rr/rr-edit-runs.js";
import { RerailLocalChecks } from "../../../src/engine/rr/rr-local-checks.js";
import { RrLocalPool } from "../../../src/engine/rr/rr-local-pool.js";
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
  rerailRules: readonly RerailRuleEntry[] = [], localPool?: RrLocalPool, root = "/rr-checkout-runs", notes: string[] = [],
): CheckoutRerailRuns {
  const catalog = { status: { version: "v1" }, snapshot: () => ({ rerailRules }) } as unknown as CodeRuleDslCatalog;
  const audits: AuditRecorder = { start: () => "audit", finish: () => undefined, progress: () => undefined, interrupt: () => undefined };
  const delivery: RuleSteerDelivery = { requestSteer: async () => undefined, requestNote: (_sessionId, content) => void notes.push(content) };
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
    const localQuick = vi.spyOn(RerailLocalChecks.prototype, "quickWithin").mockReturnValue(true);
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
      // A file-local check not known to end within the hook's wait goes on unwaited; the turn's end waits for it.
      localQuick.mockReturnValue(false);
      expect(runs.gather([edit], 2, "touched-files", "steer", "session")).toBeUndefined();
      expect(localChecked).toHaveBeenCalledTimes(2);
      await runs.settleUnwaited();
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

  it("reads one-shot undelivered() once per edited path and forwards it to both local and cross-file lanes", async () => {
    const localRule: RerailRuleEntry = {
      id: "local-py",
      fileLocal: true,
      documents: [{ path: "/rules/local-py.rerail", scope: { include: ["**/*.py"], exclude: [], text: [] }, language: "python" }],
      files: [],
      config: null,
      placement: [{ folder: "", mode: "steer" }],
      provenance: { ruleId: "local-py", revision: 1, payloadHash: "h", source: { kind: "pack", id: "sample", packId: "sample" }, repositoryKey: "repo", checkoutPath: "/rr-checkout-runs", placement: [] },
    };
    const crossRule: RerailRuleEntry = {
      id: "cross-py",
      fileLocal: false,
      documents: [{ path: "/rules/cross-py.rerail", scope: { include: ["**/*.py"], exclude: [], text: [] }, language: "python" }],
      files: [],
      config: null,
      placement: [{ folder: "", mode: "steer" }],
      provenance: { ruleId: "cross-py", revision: 1, payloadHash: "h", source: { kind: "pack", id: "sample", packId: "sample" }, repositoryKey: "repo", checkoutPath: "/rr-checkout-runs", placement: [] },
    };
    const undeliveredSet = new Set(["a.py"]);
    const undeliveredCalls: string[] = [];
    const localDropped: (ReadonlySet<string> | undefined)[] = [];
    const crossDropped: (ReadonlySet<string> | undefined)[] = [];
    vi.spyOn(RerailLocalChecks.prototype, "check").mockImplementation(async (_edits, _rev, _scope, _mode, _owner, dropped) => {
      localDropped.push(dropped);
    });
    vi.spyOn(RerailEditChecks.prototype, "check").mockImplementation(async (_edits, _rev, _scope, _mode, _owner, dropped) => {
      crossDropped.push(dropped);
    });
    const catalog = { status: { version: "v1" }, snapshot: () => ({ rerailRules: [localRule, crossRule] }) } as unknown as CodeRuleDslCatalog;
    const delivery: RuleSteerDelivery = {
      requestSteer: async () => "queued",
      undelivered: (_sessionId, path) => {
        undeliveredCalls.push(path);
        return undeliveredSet.delete(path);
      },
    };
    const runs = new CheckoutRerailRuns({
      sessionId: "s",
      workspaceRoot: "/rr-checkout-runs",
      catalog,
      audits: { start: () => "audit", finish: () => undefined, progress: () => undefined, interrupt: () => undefined },
      steerTarget: { sessionId: "s", delivery, workspaceRoot: "/rr-checkout-runs", presentPath: p => p, steerShell: undefined },
      nestedCheckouts: () => [],
      editCheckWaitMs: 1_000,
    }, new RrLocalPool());
    try {
      runs.gather([{ path: "a.py", language: "python", generatedText: "x = 1\n" }], 2, "ai-output", "steer", "session");
      expect(undeliveredCalls).toEqual(["a.py"]);
      expect(localDropped[0]?.has("a.py")).toBe(true);
      expect(crossDropped[0]?.has("a.py")).toBe(true);

      // When the cross-file resident session cannot take checks, dropped paths also forward to fallback edit runs.
      const fallbackDropped: (ReadonlySet<string> | undefined)[] = [];
      vi.spyOn(CheckoutRrSession.prototype, "takesChecks", "get").mockReturnValue(false);
      vi.spyOn(RerailEditRuns.prototype, "gather").mockImplementation((_e, _r, _s, _m, dropped) => {
        fallbackDropped.push(dropped);
      });
      undeliveredSet.add("a.py");
      runs.gather([{ path: "a.py", language: "python", generatedText: "x = 2\n" }], 3, "ai-output", "steer", "session");
      expect(fallbackDropped[0]?.has("a.py")).toBe(true);
    } finally {
      await runs.close();
    }
  });

  it("does not block turn end (settleUnwaited) on a file-local check queued behind busy workers", async () => {
    vi.spyOn(CheckoutRrSession.prototype, "warm").mockResolvedValue(undefined);
    const root = realpathSync(mkdtempSync(join(tmpdir(), "rr-checkout-congested-")));
    tempDirs.push(root);
    writeFileSync(join(root, "a.py"), "assert x\n");
    const localRule: RerailRuleEntry = {
      id: "local-py",
      fileLocal: true,
      documents: [{ path: "/rules/local-py.rerail", scope: { include: ["**/*.py"], exclude: [], text: [] }, language: "python" }],
      files: [],
      config: null,
      placement: [{ folder: "", mode: "steer" }],
      provenance: { ruleId: "local-py", revision: 1, payloadHash: "h", source: { kind: "pack", id: "sample", packId: "sample" }, repositoryKey: "repo", checkoutPath: root, placement: [] },
    };
    const held = Promise.withResolvers<void>();
    const pool = new RrLocalPool(
      () => ({
        lost: undefined,
        run: async () => {
          await held.promise;
          return { status: "completed", findings: [], failures: [], files: 1, paths: ["a.py"], wallMs: 50, peakRssBytes: 1024 };
        },
        forget: () => undefined,
        close: async () => undefined,
      }),
      new PoolMemory(),
      () => 1,
      () => 60_000,
    );
    const runs = checkoutRuns([localRule], pool, root);
    try {
      // Occupy the only worker so the pool has no free capacity.
      const busy = pool.run({ root: "/other", policies: ["/rules/local-py.rerail"], options: {}, inputFiles: [] });
      expect(pool.hasCapacity).toBe(false);

      const waited = runs.gather([{ path: "a.py", language: "python", generatedText: "assert x\n", previousText: "" }], 1, "ai-output", "steer", "session");
      expect(waited).toBeUndefined();

      let settled = false;
      const settling = runs.settleUnwaited().then(() => {
        settled = true;
      });
      for (let i = 0; i < 5; i += 1) await Promise.resolve();
      expect(settled).toBe(true);
      await settling;

      held.resolve();
      await busy;
    } finally {
      held.resolve();
      await runs.close();
      await pool.closeAll();
    }
  });
});
