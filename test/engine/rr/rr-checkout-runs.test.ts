import { afterEach, describe, expect, it, vi } from "vitest";
import type { AuditRecorder } from "../../../src/engine/audit/audit.js";
import type { RuleSteerDelivery } from "../../../src/engine/code-rule/code-rule.js";
import type { CodeRuleDslCatalog, RerailRuleEntry } from "../../../src/engine/code-rule/code-rule-dsl-catalog.js";
import { CheckoutRerailRuns } from "../../../src/engine/rr/rr-checkout-runs.js";
import { CheckoutRrSession } from "../../../src/engine/rr/rr-checkout-session.js";
import { RerailEditChecks } from "../../../src/engine/rr/rr-edit-checks.js";
import { RerailEditRuns } from "../../../src/engine/rr/rr-edit-runs.js";
import { RerailLocalChecks } from "../../../src/engine/rr/rr-local-checks.js";
import { RrLocalPool } from "../../../src/engine/rr/rr-local-pool.js";
import { PROCESS_SLOTS } from "../../../src/engine/rr/rr-run-slots.js";

afterEach(() => {
  vi.useRealTimers();
  vi.restoreAllMocks();
});

/** A session's `.rerail` runs of a checkout whose catalog's version stays `v1`, its edits waited for 1 s. */
function checkoutRuns(rerailRules: readonly RerailRuleEntry[] = [], localPool?: RrLocalPool): CheckoutRerailRuns {
  const catalog = { status: { version: "v1" }, snapshot: () => ({ rerailRules }) } as unknown as CodeRuleDslCatalog;
  const audits: AuditRecorder = { start: () => "audit", finish: () => undefined, progress: () => undefined, interrupt: () => undefined };
  const delivery: RuleSteerDelivery = { requestSteer: async () => undefined };
  const root = "/rr-checkout-runs";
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
      expect(warm).toHaveBeenCalledWith({ policies: ["/rules/cross-ts.rerail"], options: {} });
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
});
