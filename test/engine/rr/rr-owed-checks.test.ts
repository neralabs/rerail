import { mkdtempSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { AuditRecorder, AuditResult } from "../../../src/engine/audit/audit.js";
import type { CodeRuleEdit, RuleSteerDelivery, SteerMetadata } from "../../../src/engine/code-rule/code-rule.js";
import type { CodeRuleDslCatalog, RerailRuleEntry } from "../../../src/engine/code-rule/code-rule-dsl-catalog.js";
import { CheckoutRerailRuns } from "../../../src/engine/rr/rr-checkout-runs.js";
import { CheckoutRrSession, type ResidentRrSession } from "../../../src/engine/rr/rr-checkout-session.js";
import { RerailEditChecks } from "../../../src/engine/rr/rr-edit-checks.js";
import { RerailEditRuns } from "../../../src/engine/rr/rr-edit-runs.js";
import { RerailLocalChecks } from "../../../src/engine/rr/rr-local-checks.js";
import { RrLocalPool } from "../../../src/engine/rr/rr-local-pool.js";
import { RerailOwedChecks } from "../../../src/engine/rr/rr-owed-checks.js";
import { RrRunQueue } from "../../../src/engine/rr/rr-run-queue.js";
import { LEFT_RUN, PoolMemory, RrRunSlots } from "../../../src/engine/rr/rr-run-slots.js";
import type { RrBudgets, RrFinding, RrRunOutcome } from "../../../src/engine/rr/rr-runner.js";
import { ruleFileSha256 } from "../../../src/engine/rr/rr-rule-reads.js";
import { removeFolder } from "../../support/platform/remove-folder.js";

const tempDirs: string[] = [];
const BUDGETS: RrBudgets = { deadlineMs: 1_000, threads: 1, memoryBytes: 256 * 1024 ** 2, store: false };

afterEach(async () => {
  vi.useRealTimers();
  vi.unstubAllEnvs();
  vi.restoreAllMocks();
  while (tempDirs.length > 0) await removeFolder(tempDirs.pop()!);
});

function tempDir(prefix: string): string {
  const dir = realpathSync(mkdtempSync(join(tmpdir(), prefix)));
  tempDirs.push(dir);
  return dir;
}

function makeRule(dir: string, id: string, fileLocal: boolean): RerailRuleEntry {
  const policyPath = join(dir, `${id}.rerail`);
  writeFileSync(policyPath, `.policy "${id}" revision 1\n`);
  return {
    id,
    fileLocal,
    documents: [{ path: policyPath, scope: { include: ["**/*.py"], exclude: [], text: [] }, language: "python" }],
    files: [{ path: policyPath, sha256: ruleFileSha256(policyPath)! }],
    config: null,
    placement: [{ folder: "", mode: "steer" }],
    provenance: {
      ruleId: id,
      revision: 1,
      payloadHash: `hash-${id}`,
      source: { kind: "pack", id: "sample", packId: "sample" },
      repositoryKey: "repo",
      checkoutPath: dir,
      placement: [],
    },
  };
}

function assertFinding(ruleId: string, path: string, line = 0): RrFinding {
  const startByte = line * 9;
  return {
    policy: ruleId,
    clause: "Assert",
    code: "B101",
    message: "avoid assert",
    path,
    line: line + 1,
    tag: null,
    parameters: {},
    span: { startByte, endByte: startByte + 8, startLine: line, startColumn: 0, endLine: line, endColumn: 8 },
    fix: null,
  };
}

function writeEdit(root: string, path: string, generatedText = "assert x\n", previousText = ""): CodeRuleEdit {
  writeFileSync(join(root, path), generatedText);
  return { path, language: "python", generatedText, previousText };
}

describe("unified owed-checks owner across all .rerail lanes", () => {
  it("retries an expired file-local edit before later queued work without another write and never closes it as completed", async () => {
    vi.useFakeTimers();
    const root = tempDir("rr-owed-local-wait-");
    const rule = makeRule(root, "no-assert", true);
    const held = Promise.withResolvers<void>();
    const runs: (readonly string[])[] = [];
    const worker: ResidentRrSession = {
      lost: undefined,
      forget: () => undefined,
      close: async () => undefined,
      async run(_root, run) {
        if (run.inputFiles?.length) runs.push([...run.inputFiles]);
        await held.promise;
        const findings = (run.inputFiles ?? []).map((path) => assertFinding(rule.id, path));
        return { status: "completed", files: findings.length, wallMs: 5, peakRssBytes: 1024, failures: [], findings };
      },
    };
    const pool = new RrLocalPool(() => worker, new PoolMemory(), () => 1, () => 1_000);
    const results: AuditResult[] = [];
    const steers: (SteerMetadata | undefined)[] = [];
    const delivery: RuleSteerDelivery = {
      requestSteer: async (_s, _d, _text, meta) => {
        steers.push(meta);
        return "queued";
      },
    };
    const checks = new RerailLocalChecks({
      sessionId: "s",
      workspaceRoot: root,
      rules: () => [rule],
      catalogRevision: () => "v1",
      pool,
      nestedCheckouts: () => [],
      audits: { start: () => "audit", finish: (_id, result) => void results.push(result), progress: () => undefined, interrupt: () => undefined },
      steerTarget: { sessionId: "s", delivery, workspaceRoot: root, presentPath: (p) => p, steerShell: undefined },
    });

    try {
      const busy = checks.warm();
      const first = checks.check([writeEdit(root, "a.py")], 1, "ai-output", "steer");
      await vi.advanceTimersByTimeAsync(1_500);
      // Expired attempt must settle as failed (never completed) without blocking callers.
      await first;
      expect(results).toHaveLength(1);
      expect(results[0]!.status).toBe("failed");
      expect(results[0]!.failures?.map((f) => f.code)).toEqual(["budget-exceeded"]);

      const later = checks.check([writeEdit(root, "b.py")], 2, "ai-output", "steer");
      held.resolve();
      await Promise.all([busy, later]);
      await vi.advanceTimersByTimeAsync(500);

      expect(runs).toEqual([["a.py"], ["b.py"]]);
      expect(steers.map((s) => [s?.revision, s?.scope])).toEqual([
        [1, ["a.py"]],
        [2, ["b.py"]],
      ]);
      expect(results.map((r) => r.status)).toEqual(["failed", "completed", "completed"]);
    } finally {
      checks.close();
      held.resolve();
      await pool.closeAll();
    }
  });

  it.each<{ label: string; firstOutcome: RrRunOutcome | typeof LEFT_RUN; firstStatus: AuditResult["status"] }>([
    { label: "worker failure", firstOutcome: { status: "failed", message: "worker crashed" }, firstStatus: "failed" },
    { label: "deadline kill", firstOutcome: { status: "killed", reason: "deadline", wallMs: 1_000, peakRssBytes: 1024, budgets: BUDGETS }, firstStatus: "failed" },
    { label: "memory kill", firstOutcome: { status: "killed", reason: "memory", wallMs: 500, peakRssBytes: 1024, budgets: BUDGETS }, firstStatus: "failed" },
    { label: "unexpected abort (left)", firstOutcome: LEFT_RUN, firstStatus: "interrupted" },
    { label: "unexpected abort (killed)", firstOutcome: { status: "killed", reason: "aborted", wallMs: 10, peakRssBytes: 1024, budgets: BUDGETS }, firstStatus: "interrupted" },
  ])("retries a file-local edit after $label without another write and never closes it as completed", async ({ firstOutcome, firstStatus }) => {
    vi.useFakeTimers();
    const root = tempDir("rr-owed-local-fail-");
    const rule = makeRule(root, "no-assert", true);
    let attempts = 0;
    const pool = new RrLocalPool(
      () => ({
        lost: undefined,
        forget: () => undefined,
        close: async () => undefined,
        async run(_root, run) {
          attempts += 1;
          if (attempts === 1) {
            if (firstOutcome.status === "left") {
              return { status: "killed", reason: "aborted", wallMs: 1, peakRssBytes: 1024, budgets: BUDGETS };
            }
            return firstOutcome;
          }
          const findings = (run.inputFiles ?? []).map((path) => assertFinding(rule.id, path));
          return { status: "completed", files: findings.length, wallMs: 5, peakRssBytes: 1024, failures: [], findings };
        },
      }),
      new PoolMemory(),
      () => 1,
      () => 5_000,
    );
    const results: AuditResult[] = [];
    const steers: (SteerMetadata | undefined)[] = [];
    const delivery: RuleSteerDelivery = {
      requestSteer: async (_s, _d, _text, meta) => {
        steers.push(meta);
        return "queued";
      },
    };
    const poolProxy =
      firstOutcome.status === "left"
        ? ({
            ...pool,
            get hasCapacity() {
              return pool.hasCapacity;
            },
            run: async (req: Parameters<RrLocalPool["run"]>[0]) => {
              attempts += 1;
              if (attempts === 1) return LEFT_RUN;
              return await pool.run(req);
            },
            onWorkerFree: (fn: () => void) => pool.onWorkerFree?.(fn) ?? (() => undefined),
            closeAll: () => pool.closeAll(),
          } as unknown as RrLocalPool)
        : pool;

    const checks = new RerailLocalChecks({
      sessionId: "s",
      workspaceRoot: root,
      rules: () => [rule],
      catalogRevision: () => "v1",
      pool: poolProxy,
      nestedCheckouts: () => [],
      audits: { start: () => "audit", finish: (_id, result) => void results.push(result), progress: () => undefined, interrupt: () => undefined },
      steerTarget: { sessionId: "s", delivery, workspaceRoot: root, presentPath: (p) => p, steerShell: undefined },
    });

    try {
      await checks.check([writeEdit(root, "a.py")], 1, "ai-output", "steer");
      expect(results[0]!.status).toBe(firstStatus);
      expect(results[0]!.status).not.toBe("completed");
      await vi.advanceTimersByTimeAsync(1_000);
      expect(results.map((r) => r.status)).toEqual([firstStatus, "completed"]);
      expect(steers.map((s) => [s?.revision, s?.scope])).toEqual([[1, ["a.py"]]]);
    } finally {
      checks.close();
      await pool.closeAll();
    }
  });

  it("retries a cross-file edit whose turn wait expired without another write and never closes the wait as completed", async () => {
    vi.useFakeTimers();
    const root = tempDir("rr-owed-cross-wait-");
    const rule = makeRule(root, "cross-assert", false);
    const slots = new RrRunSlots();
    const runs: ((outcome: RrRunOutcome) => void)[] = [];
    const resident: ResidentRrSession = {
      lost: undefined,
      forget: () => undefined,
      close: async () => undefined,
      run: () => {
        const { promise, resolve } = Promise.withResolvers<RrRunOutcome>();
        runs.push(resolve);
        return promise;
      },
    };
    const session = new CheckoutRrSession(root, () => resident, slots);
    session.hold();
    const results: AuditResult[] = [];
    const steers: (SteerMetadata | undefined)[] = [];
    const delivery: RuleSteerDelivery = {
      requestSteer: async (_s, _d, _text, meta) => {
        steers.push(meta);
        return "queued";
      },
    };
    const checks = new RerailEditChecks({
      sessionId: "s",
      workspaceRoot: root,
      rules: () => [rule],
      catalogRevision: () => "v1",
      audits: { start: () => "audit", finish: (_id, result) => void results.push(result), progress: () => undefined, interrupt: () => undefined },
      steerTarget: { sessionId: "s", delivery, workspaceRoot: root, presentPath: (p) => p, steerShell: undefined },
      nestedCheckouts: () => [],
      session,
      fallBack: () => undefined,
    });

    try {
      // Warm session (cold + measure).
      const warming = checks.warm();
      await vi.waitFor(() => expect(runs).toHaveLength(1));
      runs[0]!({ status: "completed", findings: [], failures: [], files: 1, wallMs: 1, peakRssBytes: 1, paths: ["a.py"] });
      await vi.waitFor(() => expect(runs).toHaveLength(2));
      runs[1]!({ status: "completed", findings: [], failures: [], files: 1, wallMs: 1, peakRssBytes: 1, paths: ["a.py"] });
      await warming;

      // Another checkout holds the cross-file slot past the edit's wait.
      vi.stubEnv("RERAIL_RR_DEADLINE_MS", "50");
      const other = Promise.withResolvers<void>();
      const holding = slots.take(() => other.promise);

      const first = checks.check([writeEdit(root, "a.py")], 1, "ai-output", "steer");
      await vi.advanceTimersByTimeAsync(60);
      await first;

      expect(results).toHaveLength(1);
      expect(results[0]!.status).toBe("failed");
      expect(results[0]!.failures?.[0]?.code).toBe("budget-exceeded");

      // Release slot without writing a.py again: the owed check retries automatically and steers.
      other.resolve();
      await holding;
      await vi.advanceTimersByTimeAsync(200);
      await vi.waitFor(() => expect(runs).toHaveLength(3));
      runs[2]!({
        status: "completed",
        findings: [assertFinding(rule.id, "a.py")],
        failures: [],
        files: 1,
        wallMs: 1,
        peakRssBytes: 1,
        paths: ["a.py"],
      });
      await vi.advanceTimersByTimeAsync(50);

      expect(results.map((r) => r.status)).toEqual(["failed", "completed"]);
      expect(steers.map((s) => [s?.revision, s?.scope])).toEqual([[1, ["a.py"]]]);
    } finally {
      checks.close();
      await session.release();
    }
  });

  it("retries a cross-file edit after an unexpected abort without another write", async () => {
    vi.useFakeTimers();
    const root = tempDir("rr-owed-cross-abort-");
    const rule = makeRule(root, "cross-assert", false);
    const slots = new RrRunSlots();
    const runs: ((outcome: RrRunOutcome) => void)[] = [];
    const resident: ResidentRrSession = {
      lost: undefined,
      forget: () => undefined,
      close: async () => undefined,
      run: () => {
        const { promise, resolve } = Promise.withResolvers<RrRunOutcome>();
        runs.push(resolve);
        return promise;
      },
    };
    const session = new CheckoutRrSession(root, () => resident, slots);
    session.hold();
    const results: AuditResult[] = [];
    const steers: (SteerMetadata | undefined)[] = [];
    const delivery: RuleSteerDelivery = {
      requestSteer: async (_s, _d, _text, meta) => {
        steers.push(meta);
        return "queued";
      },
    };
    const checks = new RerailEditChecks({
      sessionId: "s",
      workspaceRoot: root,
      rules: () => [rule],
      catalogRevision: () => "v1",
      audits: { start: () => "audit", finish: (_id, result) => void results.push(result), progress: () => undefined, interrupt: () => undefined },
      steerTarget: { sessionId: "s", delivery, workspaceRoot: root, presentPath: (p) => p, steerShell: undefined },
      nestedCheckouts: () => [],
      session,
      fallBack: () => undefined,
    });

    try {
      const warming = checks.warm();
      await vi.waitFor(() => expect(runs).toHaveLength(1));
      runs[0]!({ status: "completed", findings: [], failures: [], files: 1, wallMs: 1, peakRssBytes: 1, paths: ["a.py"] });
      await vi.waitFor(() => expect(runs).toHaveLength(2));
      runs[1]!({ status: "completed", findings: [], failures: [], files: 1, wallMs: 1, peakRssBytes: 1, paths: ["a.py"] });
      await warming;

      const first = checks.check([writeEdit(root, "a.py")], 1, "ai-output", "steer");
      await vi.waitFor(() => expect(runs).toHaveLength(3));
      runs[2]!({ status: "killed", reason: "aborted", wallMs: 1, peakRssBytes: 1, budgets: BUDGETS });
      await first;
      expect(results[0]!.status).toBe("interrupted");

      await vi.advanceTimersByTimeAsync(200);
      await vi.waitFor(() => expect(runs).toHaveLength(4));
      runs[3]!({
        status: "completed",
        findings: [assertFinding(rule.id, "a.py")],
        failures: [],
        files: 1,
        wallMs: 1,
        peakRssBytes: 1,
        paths: ["a.py"],
      });
      await vi.advanceTimersByTimeAsync(50);

      expect(results.map((r) => r.status)).toEqual(["interrupted", "completed"]);
      expect(steers.map((s) => [s?.revision, s?.scope])).toEqual([[1, ["a.py"]]]);
    } finally {
      checks.close();
      await session.release();
    }
  });

  it("retries fallback edit runs after missed(waited) without another write and never closes the wait as completed", async () => {
    vi.useFakeTimers();
    const root = tempDir("rr-owed-fallback-wait-");
    const rule = makeRule(root, "cross-assert", false);
    const runs: ((outcome: RrRunOutcome) => void)[] = [];
    const slots = new RrRunSlots(() => {
      const { promise, resolve } = Promise.withResolvers<RrRunOutcome>();
      runs.push(resolve);
      return promise;
    });
    const queue = new RrRunQueue(root, { deadlineMs: 50, quietMs: 10 }, slots);
    const results: AuditResult[] = [];
    const steers: (SteerMetadata | undefined)[] = [];
    const delivery: RuleSteerDelivery = {
      requestSteer: async (_s, _d, _text, meta) => {
        steers.push(meta);
        return "queued";
      },
    };
    const editRuns = new RerailEditRuns({
      sessionId: "s",
      workspaceRoot: root,
      rules: () => [rule],
      catalogRevision: () => "v1",
      audits: { start: () => "audit", finish: (_id, result) => void results.push(result), progress: () => undefined, interrupt: () => undefined },
      steerTarget: { sessionId: "s", delivery, workspaceRoot: root, presentPath: (p) => p, steerShell: undefined },
      nestedCheckouts: () => [],
      queue,
    });

    try {
      const other = Promise.withResolvers<void>();
      const holding = slots.take(() => other.promise);
      editRuns.gather([writeEdit(root, "a.py")], 1, "ai-output", "steer");
      await vi.advanceTimersByTimeAsync(100);
      expect(results).toHaveLength(1);
      expect(results[0]!.status).toBe("failed");

      other.resolve();
      await holding;
      await vi.advanceTimersByTimeAsync(250);
      await vi.waitFor(() => expect(runs).toHaveLength(1));
      runs[0]!({
        status: "completed",
        findings: [assertFinding(rule.id, "a.py")],
        failures: [],
        files: 1,
        wallMs: 1,
        peakRssBytes: 1,
      });
      await vi.advanceTimersByTimeAsync(50);

      expect(results.map((r) => r.status)).toEqual(["failed", "completed"]);
      expect(steers.map((s) => [s?.revision, s?.scope])).toEqual([[1, ["a.py"]]]);
    } finally {
      editRuns.close();
    }
  });

  it("does not lengthen turn end (settleUnwaited) waiting for an owed retry the turn end cannot show", async () => {
    vi.useFakeTimers();
    const root = tempDir("rr-owed-turn-end-");
    const rule = makeRule(root, "no-assert", true);
    const held = Promise.withResolvers<void>();
    const worker: ResidentRrSession = {
      lost: undefined,
      forget: () => undefined,
      close: async () => undefined,
      async run(_root, run) {
        await held.promise;
        const findings = (run.inputFiles ?? []).map((path) => assertFinding(rule.id, path));
        return { status: "completed", files: findings.length, wallMs: 5, peakRssBytes: 1024, failures: [], findings };
      },
    };
    const pool = new RrLocalPool(() => worker, new PoolMemory(), () => 1, () => 1_000);
    const steers: (SteerMetadata | undefined)[] = [];
    const delivery: RuleSteerDelivery = {
      requestSteer: async (_s, _d, _text, meta) => {
        steers.push(meta);
        return "queued";
      },
    };
    const catalog = { status: { version: "v1" }, snapshot: () => ({ rerailRules: [rule] }) } as unknown as CodeRuleDslCatalog;
    const runs = new CheckoutRerailRuns(
      {
        sessionId: "s",
        workspaceRoot: root,
        catalog,
        audits: { start: () => "audit", finish: () => undefined, progress: () => undefined, interrupt: () => undefined },
        steerTarget: { sessionId: "s", delivery, workspaceRoot: root, presentPath: (p) => p, steerShell: undefined },
        nestedCheckouts: () => [],
        editCheckWaitMs: 1_000,
      },
      pool,
    );

    try {
      // Hold the single worker with an in-flight run.
      const busy = pool.run({ root, policies: [rule.documents[0]!.path], options: {}, inputFiles: [] });
      runs.gather([writeEdit(root, "a.py")], 1, "ai-output", "steer", "session");
      await vi.advanceTimersByTimeAsync(1_200);

      // Turn end arrives while the worker is still held and a.py is owed: settleUnwaited must return immediately.
      runs.turnEnded();
      let settled = false;
      const wait = runs.settleUnwaited().then(() => {
        settled = true;
      });
      await Promise.resolve();
      await Promise.resolve();
      expect(settled).toBe(true);
      await wait;

      // Once the worker frees up later, the owed check still runs in the background and delivers its steer.
      held.resolve();
      await busy;
      await vi.advanceTimersByTimeAsync(500);
      expect(steers.map((s) => [s?.revision, s?.scope])).toEqual([[1, ["a.py"]]]);
    } finally {
      held.resolve();
      await runs.close();
      await pool.closeAll();
    }

    // Even when a worker IS free at turn end, an owed retry for a slow/unmeasured check starts in the background
    // without blocking settleUnwaited().
    const root2 = tempDir("rr-owed-turn-end-slow-");
    const rule2 = makeRule(root2, "slow-assert", true);
    const slowRetry = Promise.withResolvers<void>();
    let callCount = 0;
    const slowPool = new RrLocalPool(
      () => ({
        lost: undefined,
        forget: () => undefined,
        close: async () => undefined,
        async run(_root, run) {
          callCount += 1;
          if (callCount === 1) return { status: "failed", message: "transient" };
          await slowRetry.promise;
          const findings = (run.inputFiles ?? []).map((path) => assertFinding(rule2.id, path));
          return { status: "completed", files: findings.length, wallMs: 2_500, peakRssBytes: 1024, failures: [], findings };
        },
      }),
      new PoolMemory(),
      () => 1,
      () => 5_000,
    );
    const slowSteers: (SteerMetadata | undefined)[] = [];
    const slowRuns = new CheckoutRerailRuns(
      {
        sessionId: "s2",
        workspaceRoot: root2,
        catalog: { status: { version: "v1" }, snapshot: () => ({ rerailRules: [rule2] }) } as unknown as CodeRuleDslCatalog,
        audits: { start: () => "audit", finish: () => undefined, progress: () => undefined, interrupt: () => undefined },
        steerTarget: {
          sessionId: "s2",
          delivery: {
            requestSteer: async (_s, _d, _t, meta) => {
              slowSteers.push(meta);
              return "queued";
            },
          },
          workspaceRoot: root2,
          presentPath: (p) => p,
          steerShell: undefined,
        },
        nestedCheckouts: () => [],
        editCheckWaitMs: 1_000,
      },
      slowPool,
    );
    try {
      slowRuns.gather([writeEdit(root2, "slow.py")], 1, "ai-output", "steer", "session");
      await slowRuns.settleUnwaited();
      expect(callCount).toBe(1);
      // Advance past backoff (50ms) and trigger turnEnded while worker is free -> starts slow retry in background,
      // but settleUnwaited must not block waiting for slowRetry!
      vi.setSystemTime(Date.now() + 100);
      slowRuns.turnEnded();
      expect(callCount).toBe(2);
      let settled = false;
      const wait = slowRuns.settleUnwaited().then(() => {
        settled = true;
      });
      for (let i = 0; i < 5; i += 1) await Promise.resolve();
      expect(settled).toBe(true);
      await wait;
      slowRetry.resolve();
      await vi.advanceTimersByTimeAsync(50);
      expect(slowSteers.map((s) => [s?.revision, s?.scope])).toEqual([[1, ["slow.py"]]]);
    } finally {
      slowRetry.resolve();
      await slowRuns.close();
      await slowPool.closeAll();
    }
  });

  it("verifies disk (asWritten) and revision (isCurrent) before rechecking an owed edit, and stops after permanent failures", async () => {
    vi.useFakeTimers();
    const root = tempDir("rr-owed-guards-");
    const rule = makeRule(root, "no-assert", true);
    const ranPaths: string[][] = [];
    let failMode = true;
    const pool = new RrLocalPool(
      () => ({
        lost: undefined,
        forget: () => undefined,
        close: async () => undefined,
        async run(_root, run) {
          ranPaths.push([...(run.inputFiles ?? [])]);
          if (failMode) return { status: "failed", message: "boom" };
          const findings = (run.inputFiles ?? []).flatMap((path) => [
            assertFinding(rule.id, path, 0),
            assertFinding(rule.id, path, 1),
          ]);
          return { status: "completed", files: findings.length, wallMs: 5, peakRssBytes: 1024, failures: [], findings };
        },
      }),
      new PoolMemory(),
      () => 1,
      () => 5_000,
    );
    const results: AuditResult[] = [];
    const steers: (SteerMetadata | undefined)[] = [];
    const delivery: RuleSteerDelivery = {
      requestSteer: async (_s, _d, _text, meta) => {
        steers.push(meta);
        return "queued";
      },
    };
    const checks = new RerailLocalChecks({
      sessionId: "s",
      workspaceRoot: root,
      rules: () => [rule],
      catalogRevision: () => "v1",
      pool,
      nestedCheckouts: () => [],
      audits: { start: () => "audit", finish: (_id, result) => void results.push(result), progress: () => undefined, interrupt: () => undefined },
      steerTarget: { sessionId: "s", delivery, workspaceRoot: root, presentPath: (p) => p, steerShell: undefined },
    });

    try {
      // 1. Permanent failure stops after 1 initial + 3 backoff retries (4 runs total, never infinite loop).
      await checks.check([writeEdit(root, "bad.py", "assert x\n")], 1, "ai-output", "steer");
      await vi.advanceTimersByTimeAsync(10_000);
      expect(ranPaths).toHaveLength(4);

      // 2. Disk changed away before retry: recheck does NOT run stale diff; once a newer revision arrives,
      // the older owed revision is superseded and rev 3 reports both lines from the original base.
      ranPaths.length = 0;
      results.length = 0;
      await checks.check([writeEdit(root, "b.py", "assert a\n", "")], 2, "ai-output", "steer");
      expect(ranPaths).toHaveLength(1);
      // External writer changes b.py before retry fires.
      writeFileSync(join(root, "b.py"), "external edit\n");
      failMode = false;
      await vi.advanceTimersByTimeAsync(200);
      expect(ranPaths).toHaveLength(1);
      // Session writes rev 3 on top of disk -> supersedes rev 2 and runs once.
      await checks.check([writeEdit(root, "b.py", "assert a\nassert b\n", "assert a\n")], 3, "ai-output", "steer");
      await vi.advanceTimersByTimeAsync(500);
      expect(ranPaths).toHaveLength(2);
      expect(results.at(-1)?.violations?.map((v) => v.span?.startLine)).toEqual([0, 1]);
      expect(steers.at(-1)?.revision).toBe(3);
    } finally {
      checks.close();
      await pool.closeAll();
    }
  });

  it("drops owed edits without running when the checkout is removed or the session closes", async () => {
    vi.useFakeTimers();
    const root = tempDir("rr-owed-removed-");
    const ruleDir = tempDir("rr-owed-removed-rules-");
    const rule = makeRule(ruleDir, "no-assert", true);
    let runs = 0;
    const pool = new RrLocalPool(
      () => ({
        lost: undefined,
        forget: () => undefined,
        close: async () => undefined,
        async run() {
          runs += 1;
          return { status: "failed", message: "transient" };
        },
      }),
      new PoolMemory(),
      () => 1,
      () => 5_000,
    );
    const checks = new RerailLocalChecks({
      sessionId: "s",
      workspaceRoot: root,
      rules: () => [rule],
      catalogRevision: () => "v1",
      pool,
      nestedCheckouts: () => [],
      audits: { start: () => "audit", finish: () => undefined, progress: () => undefined, interrupt: () => undefined },
      steerTarget: { sessionId: "s", delivery: { requestSteer: async () => "queued" }, workspaceRoot: root, presentPath: (p) => p, steerShell: undefined },
    });

    try {
      await checks.check([writeEdit(root, "a.py")], 1, "ai-output", "steer");
      expect(runs).toBe(1);
      await removeFolder(root);
      await vi.advanceTimersByTimeAsync(5_000);
      expect(runs).toBe(1);
    } finally {
      checks.close();
      await pool.closeAll();
    }

    // Separate checkout: closing the session cancels pending retries.
    const root2 = tempDir("rr-owed-closed-");
    let runs2 = 0;
    const pool2 = new RrLocalPool(
      () => ({
        lost: undefined,
        forget: () => undefined,
        close: async () => undefined,
        async run() {
          runs2 += 1;
          return { status: "failed", message: "transient" };
        },
      }),
      new PoolMemory(),
      () => 1,
      () => 5_000,
    );
    const checks2 = new RerailLocalChecks({
      sessionId: "s2",
      workspaceRoot: root2,
      rules: () => [rule],
      catalogRevision: () => "v1",
      pool: pool2,
      nestedCheckouts: () => [],
      audits: { start: () => "audit", finish: () => undefined, progress: () => undefined, interrupt: () => undefined },
      steerTarget: { sessionId: "s2", delivery: { requestSteer: async () => "queued" }, workspaceRoot: root2, presentPath: (p) => p, steerShell: undefined },
    });
    await checks2.check([writeEdit(root2, "a.py")], 1, "ai-output", "steer");
    expect(runs2).toBe(1);
    checks2.close();
    await vi.advanceTimersByTimeAsync(5_000);
    expect(runs2).toBe(1);
    await pool2.closeAll();
  });

  it("parks a ready local owed edit without spinning 0 ms timers while workers are busy, then runs it on worker free or turn end", async () => {
    vi.useFakeTimers();
    const root = tempDir("rr-owed-no-spin-");
    const rule = makeRule(root, "no-assert", true);
    const held = Promise.withResolvers<void>();
    let calls = 0;
    const pool = new RrLocalPool(
      () => ({
        lost: undefined,
        forget: () => undefined,
        close: async () => undefined,
        async run(_root, run) {
          calls += 1;
          if (calls === 1) return { status: "failed", message: "transient" };
          if (run.inputFiles?.length === 0) {
            await held.promise;
            return { status: "completed", files: 0, wallMs: 5, peakRssBytes: 1024, failures: [], findings: [] };
          }
          const findings = (run.inputFiles ?? []).map((path) => assertFinding(rule.id, path));
          return { status: "completed", files: findings.length, wallMs: 5, peakRssBytes: 1024, failures: [], findings };
        },
      }),
      new PoolMemory(),
      () => 1,
      () => 60_000,
    );
    const steers: (SteerMetadata | undefined)[] = [];
    const delivery: RuleSteerDelivery = {
      requestSteer: async (_s, _d, _text, meta) => {
        steers.push(meta);
        return "queued";
      },
    };
    const checks = new RerailLocalChecks({
      sessionId: "s",
      workspaceRoot: root,
      rules: () => [rule],
      catalogRevision: () => "v1",
      pool,
      nestedCheckouts: () => [],
      audits: { start: () => "audit", finish: () => undefined, progress: () => undefined, interrupt: () => undefined },
      steerTarget: { sessionId: "s", delivery, workspaceRoot: root, presentPath: (p) => p, steerShell: undefined },
    });

    try {
      await checks.check([writeEdit(root, "a.py")], 1, "ai-output", "steer");
      expect(calls).toBe(1);
      // Occupy the single worker before the 50 ms failure backoff fires.
      const busy = pool.run({ root, policies: [rule.documents[0]!.path], options: {}, inputFiles: [] });
      await vi.advanceTimersByTimeAsync(100);
      // Must park until onWorkerFree instead of spinning 0 ms timers while the worker is busy.
      expect(vi.getTimerCount()).toBe(0);
      expect(calls).toBe(2);

      held.resolve();
      await busy;
      await vi.advanceTimersByTimeAsync(50);
      expect(calls).toBe(3);
      expect(steers.map((s) => [s?.revision, s?.scope])).toEqual([[1, ["a.py"]]]);
    } finally {
      held.resolve();
      checks.close();
      await pool.closeAll();
    }

    // Direct owner check: a failed local edit parked while busy must still dispatch at recheckAtTurnEnd once free.
    const root2 = tempDir("rr-owed-parked-turn-end-");
    const edit2 = writeEdit(root2, "b.py");
    let free = false;
    let rechecked = 0;
    const owner = new RerailOwedChecks(root2);
    owner.register("local", {
      isCurrent: () => true,
      canRecheckNow: () => free,
      mayRetryLater: () => true,
      quickAtTurnEnd: () => true,
      clearBase: () => undefined,
      recheck: async () => {
        rechecked += 1;
      },
    });
    owner.owe("local", [{ edit: edit2, base: edit2, revision: 1, scope: "ai-output", mode: "steer" }], "session", "failed");
    await vi.advanceTimersByTimeAsync(100);
    expect(vi.getTimerCount()).toBe(0);
    expect(rechecked).toBe(0);
    free = true;
    await owner.recheckAtTurnEnd();
    expect(rechecked).toBe(1);

    // Mid-loop defer: two separate ready local groups when only one worker is free must park the second group without spinning.
    const edit3 = writeEdit(root2, "c.py");
    const edit4 = writeEdit(root2, "d.ts", "const x = 1;\n");
    let capacity = 0;
    const owner2 = new RerailOwedChecks(root2);
    owner2.register("local", {
      isCurrent: () => true,
      canRecheckNow: () => capacity > 0,
      mayRetryLater: () => true,
      quickAtTurnEnd: () => true,
      clearBase: () => undefined,
      batchKey: (f) => f.edit.path,
      recheck: async () => {
        capacity -= 1;
      },
    });
    owner2.owe("local", [{ edit: edit3, base: edit3, revision: 1, scope: "ai-output", mode: "steer" }], "session", "failed");
    owner2.owe("local", [{ edit: edit4, base: edit4, revision: 1, scope: "ai-output", mode: "steer" }], "session", "failed");
    capacity = 1;
    await vi.advanceTimersToNextTimerAsync();
    expect(capacity).toBe(0);
    expect(vi.getTimerCount()).toBe(0);
    owner2.close();
    owner.close();
  });

  it("separates owed file-local edits by matching policy set and scope while still batching matching files", async () => {
    vi.useFakeTimers();
    const root = tempDir("rr-owed-batch-key-");
    const pyRule = makeRule(root, "py-assert", true);
    const tsPath = join(root, "ts-rule.rerail");
    writeFileSync(tsPath, '.policy "ts-rule" revision 1\n');
    const tsRule: RerailRuleEntry = {
      ...makeRule(root, "ts-rule", true),
      documents: [{ path: tsPath, scope: { include: ["**/*.ts"], exclude: [], text: [] }, language: "typescript" }],
      files: [{ path: tsPath, sha256: ruleFileSha256(tsPath)! }],
    };
    const held = Promise.withResolvers<void>();
    const runs: { policies: readonly string[]; inputFiles: readonly string[] }[] = [];
    const worker: ResidentRrSession = {
      lost: undefined,
      forget: () => undefined,
      close: async () => undefined,
      async run(_root, run) {
        if (run.inputFiles?.length) runs.push({ policies: [...run.policies], inputFiles: [...run.inputFiles] });
        await held.promise;
        return { status: "completed", files: run.inputFiles?.length ?? 0, wallMs: 5, peakRssBytes: 1024, failures: [], findings: [] };
      },
    };
    const pool = new RrLocalPool(() => worker, new PoolMemory(), () => 1, () => 1_000);
    const checks = new RerailLocalChecks({
      sessionId: "s",
      workspaceRoot: root,
      rules: () => [pyRule, tsRule],
      catalogRevision: () => "v1",
      pool,
      nestedCheckouts: () => [],
      audits: { start: () => "audit", finish: () => undefined, progress: () => undefined, interrupt: () => undefined },
      steerTarget: { sessionId: "s", delivery: { requestSteer: async () => "queued" }, workspaceRoot: root, presentPath: (p) => p, steerShell: undefined },
    });

    try {
      const busy = pool.run({ root, policies: [pyRule.documents[0]!.path], options: {}, inputFiles: [] });
      const p1 = checks.check([writeEdit(root, "a.py")], 1, "ai-output", "steer");
      const p2 = checks.check([writeEdit(root, "c.ts", "const x = 1;\n")], 2, "ai-output", "steer");
      const p3 = checks.check([writeEdit(root, "b.py")], 3, "ai-output", "steer");
      await vi.advanceTimersByTimeAsync(1_200);
      await Promise.all([p1, p2, p3]);

      // Queue a newer check after expiry to verify both owed groups still run ahead of newer queued work.
      const newer = checks.check([writeEdit(root, "d.py")], 4, "ai-output", "steer");
      held.resolve();
      await Promise.all([busy, newer]);
      await vi.advanceTimersByTimeAsync(200);

      expect(runs).toEqual([
        { policies: [pyRule.documents[0]!.path], inputFiles: ["a.py", "b.py"] },
        { policies: [tsRule.documents[0]!.path], inputFiles: ["c.ts"] },
        { policies: [pyRule.documents[0]!.path], inputFiles: ["d.py"] },
      ]);
    } finally {
      held.resolve();
      checks.close();
      await pool.closeAll();
    }
  });

  it("hands owed cross-file edits over to fallback runs when the resident session is lost instead of dropping them", async () => {
    vi.useFakeTimers();
    const root = tempDir("rr-owed-cross-handoff-");
    const rule = makeRule(root, "cross-assert", false);
    const slots = new RrRunSlots();
    const runs: ((outcome: RrRunOutcome) => void)[] = [];
    const resident: ResidentRrSession = {
      lost: undefined,
      forget: () => undefined,
      close: async () => undefined,
      run: () => {
        const { promise, resolve } = Promise.withResolvers<RrRunOutcome>();
        runs.push(resolve);
        return promise;
      },
    };
    const session = new CheckoutRrSession(root, () => resident, slots);
    session.hold();
    const handedOver: string[] = [];
    const checks = new RerailEditChecks({
      sessionId: "s",
      workspaceRoot: root,
      rules: () => [rule],
      catalogRevision: () => "v1",
      audits: { start: () => "audit", finish: () => undefined, progress: () => undefined, interrupt: () => undefined },
      steerTarget: { sessionId: "s", delivery: { requestSteer: async () => "queued" }, workspaceRoot: root, presentPath: (p) => p, steerShell: undefined },
      nestedCheckouts: () => [],
      session,
      fallBack: (files) => {
        handedOver.push(...files.map((f) => f.edit.path));
      },
    });

    try {
      const warming = checks.warm();
      await vi.waitFor(() => expect(runs).toHaveLength(1));
      runs[0]!({ status: "completed", findings: [], failures: [], files: 1, wallMs: 1, peakRssBytes: 1, paths: ["a.py"] });
      await vi.waitFor(() => expect(runs).toHaveLength(2));
      runs[1]!({ status: "completed", findings: [], failures: [], files: 1, wallMs: 1, peakRssBytes: 1, paths: ["a.py"] });
      await warming;

      vi.stubEnv("RERAIL_RR_DEADLINE_MS", "50");
      const other = Promise.withResolvers<void>();
      const holding = slots.take(() => other.promise);
      const first = checks.check([writeEdit(root, "a.py")], 1, "ai-output", "steer");
      await vi.advanceTimersByTimeAsync(60);
      await first;

      // Resident session becomes unusable (not over budget) while a.py is owed: must hand off to fallback, not drop.
      vi.spyOn(session, "takesChecks", "get").mockReturnValue(false);
      other.resolve();
      await holding;
      await vi.advanceTimersByTimeAsync(250);

      expect(handedOver).toEqual(["a.py"]);
    } finally {
      checks.close();
      await session.release();
    }
  });
});
