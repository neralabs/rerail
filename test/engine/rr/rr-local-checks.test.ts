import { mkdtempSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { AuditRecorder, AuditResult } from "../../../src/engine/audit/audit.js";
import type { CodeRuleEdit, RuleSteerDelivery, SteerMetadata } from "../../../src/engine/code-rule/code-rule.js";
import type { RerailRuleEntry } from "../../../src/engine/code-rule/code-rule-dsl-catalog.js";
import type { ResidentRrSession } from "../../../src/engine/rr/rr-checkout-session.js";
import { RerailLocalChecks } from "../../../src/engine/rr/rr-local-checks.js";
import { RrLocalPool, type RrLocalOutcome, type RrLocalRequest } from "../../../src/engine/rr/rr-local-pool.js";
import { PoolMemory } from "../../../src/engine/rr/rr-run-slots.js";
import { ruleFileSha256 } from "../../../src/engine/rr/rr-rule-reads.js";
import { removeFolder } from "../../support/platform/remove-folder.js";

const tempDirs: string[] = [];

afterEach(async () => {
  while (tempDirs.length > 0) await removeFolder(tempDirs.pop()!);
});

function tempDir(prefix: string): string {
  const dir = realpathSync(mkdtempSync(join(tmpdir(), prefix)));
  tempDirs.push(dir);
  return dir;
}

function makeRule(dir: string, id: string, include: string[], language: string): RerailRuleEntry {
  const policyPath = join(dir, `${id}.rerail`);
  writeFileSync(policyPath, `.policy "${id}" revision 1\n`);
  return {
    id,
    fileLocal: true,
    documents: [{ path: policyPath, scope: { include, exclude: [], text: [] }, language }],
    files: [{ path: policyPath, sha256: ruleFileSha256(policyPath)! }],
    config: null,
    placement: [{ folder: "", mode: "steer" }],
    provenance: { ruleId: id, revision: 1, payloadHash: "h", source: { kind: "pack", id: "sample", packId: "sample" }, repositoryKey: "repo", checkoutPath: dir, placement: [] },
  };
}

describe("RerailLocalChecks", () => {
  it("runs only the file-local rules matching the edited file with inputFiles and delivers steers", async () => {
    const root = tempDir("rr-local-checks-");
    const ruleDir = tempDir("rr-local-rules-");
    writeFileSync(join(root, "a.ts"), "const bad = 1;\n");
    const tsRule = makeRule(ruleDir, "no-bad-ts", ["**/*.ts"], "typescript");
    const pyRule = makeRule(ruleDir, "no-bad-py", ["**/*.py"], "python");

    const ranRequests: RrLocalRequest[] = [];
    const pool = {
      run: async (request: RrLocalRequest): Promise<RrLocalOutcome> => {
        ranRequests.push(request);
        return {
          status: "completed",
          files: 1,
          wallMs: 18,
          peakRssBytes: 50 * 1024 ** 2,
          failures: [],
          findings: [{
            policy: "no-bad-ts",
            clause: "Bad",
            code: "no-bad-ts",
            message: "avoid bad",
            path: "a.ts",
            line: 1,
            tag: null,
            parameters: {},
            span: { startByte: 0, endByte: 14, startLine: 0, startColumn: 0, endLine: 0, endColumn: 14 },
            fix: null,
          }],
        };
      },
    } as unknown as RrLocalPool;

    const results: AuditResult[] = [];
    const steers: { message: string; metadata?: SteerMetadata }[] = [];
    const audits: AuditRecorder = {
      start: () => "audit-1",
      finish: (_id, result) => { results.push(result); },
      progress: () => undefined,
      interrupt: () => undefined,
    };
    const delivery: RuleSteerDelivery = {
      requestSteer: async (_sessionId, _delivery, content, metadata) => { steers.push({ message: content, ...(metadata === undefined ? {} : { metadata }) }); },
    };

    const checks = new RerailLocalChecks({
      sessionId: "s1",
      workspaceRoot: root,
      rules: () => [tsRule, pyRule],
      catalogRevision: () => "v1",
      audits,
      steerTarget: { sessionId: "s1", delivery, workspaceRoot: root, presentPath: path => path, steerShell: undefined },
      nestedCheckouts: () => [],
      pool,
    });

    const edit: CodeRuleEdit = { path: "a.ts", language: "typescript", generatedText: "const bad = 1;\n", previousText: "" };
    await checks.check([edit], 1, "ai-output", "steer", "session");

    expect(ranRequests).toHaveLength(1);
    expect(ranRequests[0]!.policies).toEqual([tsRule.documents[0]!.path]);
    expect(ranRequests[0]!.inputFiles).toEqual(["a.ts"]);
    expect(results).toHaveLength(1);
    expect(results[0]!.status).toBe("completed");
    expect(results[0]!.violations).toHaveLength(1);
    expect(steers).toHaveLength(1);
    expect(steers[0]!.metadata?.ruleIds).toContain("no-bad-ts");
    // Before its first check nothing says a check is quick; after one of 18 ms, a 1 s wait may wait for the next.
    expect(checks.quickWithin(10_000)).toBe(true);
    expect(checks.quickWithin(100)).toBe(false);
  });

  it("is not quick before its first completed check", () => {
    const checks = new RerailLocalChecks({
      sessionId: "s1",
      workspaceRoot: "/nowhere",
      rules: () => [],
      catalogRevision: () => "v1",
      audits: { start: () => "audit", finish: () => undefined, progress: () => undefined, interrupt: () => undefined },
      steerTarget: { sessionId: "s1", delivery: { requestSteer: async () => undefined }, workspaceRoot: "/nowhere", presentPath: path => path, steerShell: undefined },
      nestedCheckouts: () => [],
      pool: {} as RrLocalPool,
    });
    expect(checks.quickWithin(1_000_000)).toBe(false);
  });

  it("keeps the oldest unreported base on !asWritten without spawning a cold fallback", async () => {
    const root = tempDir("rr-local-race-");
    const ruleDir = tempDir("rr-local-race-rules-");
    writeFileSync(join(root, "a.ts"), "const v2 = 2;\n");
    const tsRule = makeRule(ruleDir, "no-bad-ts", ["**/*.ts"], "typescript");
    let runs = 0;
    const pool = {
      run: async (): Promise<RrLocalOutcome> => {
        runs += 1;
        return {
          status: "completed",
          files: 1,
          wallMs: 10,
          peakRssBytes: 1024,
          failures: [],
          findings: [{
            policy: "no-bad-ts",
            clause: "Bad",
            code: "no-bad-ts",
            message: "avoid v2",
            path: "a.ts",
            line: 1,
            tag: null,
            parameters: {},
            span: { startByte: 0, endByte: 13, startLine: 0, startColumn: 0, endLine: 0, endColumn: 13 },
            fix: null,
          }],
        };
      },
    } as unknown as RrLocalPool;

    const results: AuditResult[] = [];
    const audits: AuditRecorder = { start: () => "audit", finish: (_id, r) => { results.push(r); }, progress: () => undefined, interrupt: () => undefined };
    const delivery: RuleSteerDelivery = { requestSteer: async () => undefined };
    const checks = new RerailLocalChecks({
      sessionId: "s1",
      workspaceRoot: root,
      rules: () => [tsRule],
      catalogRevision: () => "v1",
      audits,
      steerTarget: { sessionId: "s1", delivery, workspaceRoot: root, presentPath: path => path, steerShell: undefined },
      nestedCheckouts: () => [],
      pool,
    });

    // Edit 1 is already overwritten on disk by edit 2 -> skipped cleanly without running.
    await checks.check([{ path: "a.ts", language: "typescript", generatedText: "const v1 = 1;\n", previousText: "" }], 1, "ai-output", "steer", "session");
    expect(runs).toBe(0);

    // Edit 2 matches disk -> runs and reports using edit 1's base.
    await checks.check([{ path: "a.ts", language: "typescript", generatedText: "const v2 = 2;\n", previousText: "const v1 = 1;\n" }], 2, "ai-output", "steer", "session");
    expect(runs).toBe(1);
    expect(results[0]!.violations).toHaveLength(1);
  });

  it("warms and measures the warm fixed cost in the pool, and skips warm-set quickWithin when same-language scopes differ", async () => {
    const root = tempDir("rr-local-warm-");
    const ruleDir = tempDir("rr-local-warm-rules-");
    writeFileSync(join(root, "a.ts"), "const x = 1;\n");
    const tsRule = makeRule(ruleDir, "no-bad-ts", ["**/*.ts"], "typescript");
    const jsOnlyRule = makeRule(ruleDir, "no-bad-js", ["**/*.js"], "typescript");
    const pyRule = makeRule(ruleDir, "no-bad-py", ["**/*.py"], "python");
    const calls: { policies: readonly string[]; inputFiles: readonly string[] | undefined }[] = [];
    const wallTimes = [250, 42, 35];
    const worker: ResidentRrSession = {
      lost: undefined,
      async run(_root, run) {
        calls.push({ policies: run.policies, inputFiles: run.inputFiles });
        const wallMs = wallTimes[calls.length - 1] ?? 35;
        return { status: "completed", files: run.inputFiles?.length ?? 0, wallMs, peakRssBytes: 1024, failures: [], findings: [] };
      },
      forget: () => undefined,
      async close() { return undefined; },
    };
    const pool = new RrLocalPool(() => worker, new PoolMemory(), () => 1, () => 5_000);
    pool.hold();
    try {
      const checks = new RerailLocalChecks({
        sessionId: "s1",
        workspaceRoot: root,
        rules: () => [tsRule, jsOnlyRule, pyRule],
        catalogRevision: () => "v1",
        audits: { start: () => "audit", finish: () => undefined, progress: () => undefined, interrupt: () => undefined },
        steerTarget: { sessionId: "s1", delivery: { requestSteer: async () => undefined }, workspaceRoot: root, presentPath: path => path, steerShell: undefined },
        nestedCheckouts: () => [],
        pool,
      });

      const tsEdit: CodeRuleEdit = { path: "a.ts", language: "typescript", generatedText: "const x = 1;\n", previousText: "" };
      const pyEdit: CodeRuleEdit = { path: "a.py", language: "python", generatedText: "x = 1\n", previousText: "" };
      expect(checks.quickWithin(1_000, [tsEdit])).toBe(false);
      await checks.warm();
      expect(calls.map(c => c.inputFiles)).toEqual([[], []]);
      // Python has uniform scope (the only python rule matches a.py), so the warmed measurement applies on the first edit.
      expect(checks.quickWithin(1_000, [pyEdit])).toBe(true);
      // TypeScript mixes `**/*.ts` and `**/*.js` under `.language typescript`, so the first `.ts` edit is not waited for
      // until its own smaller combined program has run and been measured.
      expect(checks.quickWithin(1_000, [tsEdit])).toBe(false);
      await checks.check([tsEdit], 1, "ai-output", "steer", "session");
      expect(checks.quickWithin(1_000, [tsEdit])).toBe(true);
      expect(checks.quickWithin(150, [tsEdit])).toBe(false);
    } finally {
      await pool.release();
    }
  });

  it("isolates session preimages from repository edits and retries deferred !asWritten session edits at turn end", async () => {
    const root = tempDir("rr-local-owner-");
    const ruleDir = tempDir("rr-local-owner-rules-");
    const tsRule = makeRule(ruleDir, "no-bad", ["**/*.ts"], "typescript");
    const ran: RrLocalRequest[] = [];
    const pool = {
      run: async (request: RrLocalRequest): Promise<RrLocalOutcome> => {
        ran.push(request);
        return {
          status: "completed",
          files: 1,
          wallMs: 10,
          peakRssBytes: 1024,
          failures: [],
          findings: [{
            policy: "no-bad",
            clause: "Bad",
            code: "no-bad",
            message: "avoid bad",
            path: "a.ts",
            line: 1,
            tag: null,
            parameters: {},
            span: { startByte: 0, endByte: 15, startLine: 0, startColumn: 0, endLine: 0, endColumn: 15 },
            fix: null,
          }],
        };
      },
    } as unknown as RrLocalPool;

    const started: { owner: string | undefined }[] = [];
    const results: AuditResult[] = [];
    const steers: string[] = [];
    const audits: AuditRecorder = {
      start: record => { started.push({ owner: record.owner }); return `audit-${started.length}`; },
      finish: (_id, result) => { results.push(result); },
      progress: () => undefined,
      interrupt: () => undefined,
    };
    const delivery: RuleSteerDelivery = {
      requestSteer: async (_sessionId, _delivery, content) => { steers.push(content); },
    };
    const checks = new RerailLocalChecks({
      sessionId: "s1",
      workspaceRoot: root,
      rules: () => [tsRule],
      catalogRevision: () => "v1",
      audits,
      steerTarget: { sessionId: "s1", delivery, workspaceRoot: root, presentPath: path => path, steerShell: undefined },
      nestedCheckouts: () => [],
      pool,
    });

    // Session writes a bad line; a formatter rewrites disk before the check reads it.
    writeFileSync(join(root, "a.ts"), "const bad = 1;\n");
    await checks.check([{ path: "a.ts", language: "typescript", generatedText: "const bad = 1\n", previousText: "" }], 1, "ai-output", "steer", "session");
    expect(ran).toHaveLength(0);

    // Formatter's write arrives as owner "repository": it must NOT consume or delete the session's preimage.
    await checks.check([{ path: "a.ts", language: "typescript", generatedText: "const bad = 1;\n", previousText: "const bad = 1\n" }], 2, "ai-output", "steer", "repository");
    expect(started).toEqual([{ owner: "repository" }]);
    expect(steers).toEqual([]);

    // Session's next write still uses its original preimage (previousText: "") and steers on the earlier bad line.
    writeFileSync(join(root, "a.ts"), "const bad = 1;\nconst ok = 2;\n");
    await checks.check([{ path: "a.ts", language: "typescript", generatedText: "const bad = 1;\nconst ok = 2;\n", previousText: "const bad = 1;\n" }], 3, "ai-output", "steer", "session");
    expect(started).toEqual([{ owner: "repository" }, { owner: "session" }]);
    expect(results[1]!.violations).toHaveLength(1);
    expect(steers).toHaveLength(1);

    // Transient mismatch that matches disk again by turn end is retried on turnEnded() and steers.
    writeFileSync(join(root, "a.ts"), "const tmp = 0;\n");
    await checks.check([{ path: "a.ts", language: "typescript", generatedText: "const bad = 2;\n", previousText: "const bad = 1;\nconst ok = 2;\n" }], 4, "ai-output", "steer", "session");
    expect(ran).toHaveLength(2);
    writeFileSync(join(root, "a.ts"), "const bad = 2;\n");
    const retried = checks.turnEnded();
    expect(retried).toBeDefined();
    await retried;
    expect(ran).toHaveLength(3);
    expect(steers).toHaveLength(2);
  });

  it("retries an expired file-local queue wait in place and steers without another write", async () => {
    vi.useFakeTimers();
    const root = tempDir("rr-local-retry-wait-");
    const ruleDir = tempDir("rr-local-retry-wait-rules-");
    const pyRule = makeRule(ruleDir, "no-assert", ["**/*.py"], "python");
    writeFileSync(join(root, "a.py"), "assert x\n");
    writeFileSync(join(root, "b.py"), "y = 2\n");
    writeFileSync(join(root, "blocker.py"), "x = 1\n");

    const blockerGate = Promise.withResolvers<RrLocalOutcome>();
    const runs: string[][] = [];
    const worker: ResidentRrSession = {
      lost: undefined,
      async run(_root, run) {
        const files = [...(run.inputFiles ?? [])];
        runs.push(files);
        if (files.includes("blocker.py")) return await blockerGate.promise as Exclude<RrLocalOutcome, { status: "left" } | { status: "waited" }>;
        return {
          status: "completed",
          files: 1,
          wallMs: 12,
          peakRssBytes: 1024,
          failures: [],
          findings: files.includes("a.py") ? [{
            policy: "no-assert",
            clause: "Bad",
            code: "no-assert",
            message: "avoid assert",
            path: "a.py",
            line: 1,
            tag: null,
            parameters: {},
            span: { startByte: 0, endByte: 8, startLine: 0, startColumn: 0, endLine: 0, endColumn: 8 },
            fix: null,
          }] : [],
        };
      },
      forget: () => undefined,
      async close() { return undefined; },
    };
    const pool = new RrLocalPool(() => worker, new PoolMemory(), () => 1, () => 100);
    pool.hold();
    try {
      const results: AuditResult[] = [];
      const steers: string[] = [];
      const audits: AuditRecorder = {
        start: () => `audit-${results.length + 1}`,
        finish: (_id, result) => { results.push(result); },
        progress: () => undefined,
        interrupt: () => undefined,
      };
      const delivery: RuleSteerDelivery = {
        requestSteer: async (_sessionId, _delivery, content) => { steers.push(content); return "queued"; },
      };
      const checks = new RerailLocalChecks({
        sessionId: "s1",
        workspaceRoot: root,
        rules: () => [pyRule],
        catalogRevision: () => "v1",
        audits,
        steerTarget: { sessionId: "s1", delivery, workspaceRoot: root, presentPath: path => path, steerShell: undefined },
        nestedCheckouts: () => [],
        pool,
      });

      const first = checks.check([{ path: "blocker.py", language: "python", generatedText: "x = 1\n", previousText: "" }], 1, "ai-output", "steer", "session");
      const second = checks.check([{ path: "a.py", language: "python", generatedText: "assert x\n", previousText: "" }], 2, "ai-output", "steer", "session");
      const third = checks.check([{ path: "b.py", language: "python", generatedText: "y = 2\n", previousText: "" }], 3, "ai-output", "steer", "session");
      // Advance past multiple deadlines: in-place retry keeps a.py ahead of b.py without losing its slot or starving.
      await vi.advanceTimersByTimeAsync(250);
      blockerGate.resolve({ status: "completed", files: 1, wallMs: 250, peakRssBytes: 1024, failures: [], findings: [] });
      await Promise.all([first, second, third]);

      expect(runs).toEqual([["blocker.py"], ["a.py"], ["b.py"]]);
      expect(steers).toHaveLength(1);
      expect(results.some(r => r.status === "completed" && (r.violations?.length ?? 0) === 1)).toBe(true);
    } finally {
      vi.useRealTimers();
      await pool.release();
    }
  });

  it("retries failed and non-aborted killed file-local checks once on a fresh worker and bounds persistent failures", async () => {
    const root = tempDir("rr-local-retry-crash-");
    const ruleDir = tempDir("rr-local-retry-crash-rules-");
    const pyRule = makeRule(ruleDir, "no-assert", ["**/*.py"], "python");
    writeFileSync(join(root, "a.py"), "assert x\n");
    writeFileSync(join(root, "b.py"), "assert y\n");
    writeFileSync(join(root, "c.py"), "assert z\n");

    const attemptsByFile = new Map<string, number>();
    const findingFor = (path: string) => ({
      status: "completed" as const,
      files: 1,
      wallMs: 10,
      peakRssBytes: 1024,
      failures: [],
      findings: [{
        policy: "no-assert",
        clause: "Bad",
        code: "no-assert",
        message: "avoid assert",
        path,
        line: 1,
        tag: null,
        parameters: {},
        span: { startByte: 0, endByte: 8, startLine: 0, startColumn: 0, endLine: 0, endColumn: 8 },
        fix: null,
      }],
    });
    const pool = {
      run: async (request: RrLocalRequest): Promise<RrLocalOutcome> => {
        const path = request.inputFiles[0]!;
        const attempt = (attemptsByFile.get(path) ?? 0) + 1;
        attemptsByFile.set(path, attempt);
        if (path === "a.py" && attempt === 1) return { status: "failed", message: "worker exited" };
        if (path === "b.py" && attempt === 1) {
          return { status: "killed", reason: "memory", wallMs: 50, peakRssBytes: 1024, budgets: { deadlineMs: 60_000, threads: 1, memoryBytes: 1024, store: false } };
        }
        if (path === "c.py") return { status: "failed", message: "always broken" };
        return findingFor(path);
      },
    } as unknown as RrLocalPool;

    const steers: string[] = [];
    const results: AuditResult[] = [];
    const checks = new RerailLocalChecks({
      sessionId: "s1",
      workspaceRoot: root,
      rules: () => [pyRule],
      catalogRevision: () => "v1",
      audits: { start: () => `audit-${results.length + 1}`, finish: (_id, r) => { results.push(r); }, progress: () => undefined, interrupt: () => undefined },
      steerTarget: { sessionId: "s1", delivery: { requestSteer: async (_sid, _d, content) => { steers.push(content); return "queued"; } }, workspaceRoot: root, presentPath: path => path, steerShell: undefined },
      nestedCheckouts: () => [],
      pool,
    });

    await checks.check([{ path: "a.py", language: "python", generatedText: "assert x\n", previousText: "" }], 1, "ai-output", "steer", "session");
    await checks.check([{ path: "b.py", language: "python", generatedText: "assert y\n", previousText: "" }], 2, "ai-output", "steer", "session");
    await checks.check([{ path: "c.py", language: "python", generatedText: "assert z\n", previousText: "" }], 3, "ai-output", "steer", "session");

    expect(attemptsByFile.get("a.py")).toBe(2);
    expect(attemptsByFile.get("b.py")).toBe(2);
    expect(attemptsByFile.get("c.py")).toBe(2);
    expect(steers).toHaveLength(2);
  });

  it("recovers an older broken line on append when the first steer was dropped or discarded, avoids duplicates when delivered, and stays quiet when fixed", async () => {
    const root = tempDir("rr-local-dropped-base-");
    const ruleDir = tempDir("rr-local-dropped-base-rules-");
    const pyRule = makeRule(ruleDir, "no-assert", ["**/*.py"], "python");

    const pool = {
      run: async (request: RrLocalRequest): Promise<RrLocalOutcome> => {
        const path = request.inputFiles[0]!;
        const text = (await import("node:fs")).readFileSync(join(root, path), "utf8");
        const findings = text.includes("assert ")
          ? [{
              policy: "no-assert",
              clause: "Bad",
              code: "no-assert",
              message: "avoid assert",
              path,
              line: 1,
              tag: null,
              parameters: {},
              span: { startByte: 0, endByte: 8, startLine: 0, startColumn: 0, endLine: 0, endColumn: 8 },
              fix: null,
            }]
          : [];
        return { status: "completed", files: 1, wallMs: 10, peakRssBytes: 1024, failures: [], findings };
      },
    } as unknown as RrLocalPool;

    const droppedPaths = new Set<string>();
    let nextSteerResult: "queued" | "discarded" = "queued";
    const steers: { revision: number | undefined; scope: readonly string[] | undefined }[] = [];
    const delivery: RuleSteerDelivery = {
      requestSteer: async (_sid, _d, _content, metadata) => {
        const result = nextSteerResult;
        nextSteerResult = "queued";
        if (result === "queued") steers.push({ revision: metadata?.revision, scope: metadata?.scope });
        return result;
      },
      undelivered: (_sid, path) => droppedPaths.delete(path),
    };
    const checks = new RerailLocalChecks({
      sessionId: "s1",
      workspaceRoot: root,
      rules: () => [pyRule],
      catalogRevision: () => "v1",
      audits: { start: () => "audit", finish: () => undefined, progress: () => undefined, interrupt: () => undefined },
      steerTarget: { sessionId: "s1", delivery, workspaceRoot: root, presentPath: path => path, steerShell: undefined },
      nestedCheckouts: () => [],
      pool,
    });

    // Case 1: Steer 1 queued, then dropped by rev 2 before delivery -> Check 2 (clean append) recovers line 1.
    writeFileSync(join(root, "a.py"), "assert x\n");
    await checks.check([{ path: "a.py", language: "python", generatedText: "assert x\n", previousText: "" }], 1, "ai-output", "steer", "session");
    expect(steers).toHaveLength(1);
    droppedPaths.add("a.py");
    writeFileSync(join(root, "a.py"), "assert x\ny = 1\n");
    await checks.check([{ path: "a.py", language: "python", generatedText: "assert x\ny = 1\n", previousText: "assert x\n" }], 2, "ai-output", "steer", "session");
    expect(steers).toHaveLength(2);
    expect(steers[1]!.revision).toBe(2);

    // Case 2: Steer 2 WAS delivered (not dropped) -> Check 3 (clean append) must NOT re-steer line 1.
    writeFileSync(join(root, "a.py"), "assert x\ny = 1\nz = 2\n");
    await checks.check([{ path: "a.py", language: "python", generatedText: "assert x\ny = 1\nz = 2\n", previousText: "assert x\ny = 1\n" }], 3, "ai-output", "steer", "session");
    expect(steers).toHaveLength(2);

    // Case 3: Steer returned "discarded" directly -> Check 5 (clean append) still recovers line 1.
    writeFileSync(join(root, "b.py"), "assert x\n");
    nextSteerResult = "discarded";
    await checks.check([{ path: "b.py", language: "python", generatedText: "assert x\n", previousText: "" }], 4, "ai-output", "steer", "session");
    expect(steers).toHaveLength(2);
    writeFileSync(join(root, "b.py"), "assert x\ny = 1\n");
    await checks.check([{ path: "b.py", language: "python", generatedText: "assert x\ny = 1\n", previousText: "assert x\n" }], 5, "ai-output", "steer", "session");
    expect(steers).toHaveLength(3);
    expect(steers[2]!.revision).toBe(5);

    // Case 4: Dropped steer followed by a fix -> 0 false steers.
    writeFileSync(join(root, "c.py"), "assert x\n");
    await checks.check([{ path: "c.py", language: "python", generatedText: "assert x\n", previousText: "" }], 6, "ai-output", "steer", "session");
    expect(steers).toHaveLength(4);
    droppedPaths.add("c.py");
    writeFileSync(join(root, "c.py"), "if not x: raise ValueError()\n");
    await checks.check([{ path: "c.py", language: "python", generatedText: "if not x: raise ValueError()\n", previousText: "assert x\n" }], 7, "ai-output", "steer", "session");
    expect(steers).toHaveLength(4);
  });

  it("steers deferred files from different revisions at each file's own revision so a newer file cannot mask a stale revision", async () => {
    const root = tempDir("rr-local-multi-rev-");
    const ruleDir = tempDir("rr-local-multi-rev-rules-");
    const pyRule = makeRule(ruleDir, "no-assert", ["**/*.py"], "python");

    const pool = {
      run: async (request: RrLocalRequest): Promise<RrLocalOutcome> => ({
        status: "completed",
        files: request.inputFiles.length,
        wallMs: 10,
        peakRssBytes: 1024,
        failures: [],
        findings: request.inputFiles.map(path => ({
          policy: "no-assert",
          clause: "Bad",
          code: "no-assert",
          message: `avoid assert in ${path}`,
          path,
          line: 1,
          tag: null,
          parameters: {},
          span: { startByte: 0, endByte: 8, startLine: 0, startColumn: 0, endLine: 0, endColumn: 8 },
          fix: null,
        })),
      }),
    } as unknown as RrLocalPool;

    const steers: { revision: number | undefined; scope: readonly string[] | undefined }[] = [];
    const delivery: RuleSteerDelivery = {
      requestSteer: async (_sid, _d, _content, metadata) => {
        steers.push({ revision: metadata?.revision, scope: metadata?.scope });
        return metadata?.revision === 1 ? "discarded" : "queued";
      },
    };
    const checks = new RerailLocalChecks({
      sessionId: "s1",
      workspaceRoot: root,
      rules: () => [pyRule],
      catalogRevision: () => "v1",
      audits: { start: () => "audit", finish: () => undefined, progress: () => undefined, interrupt: () => undefined },
      steerTarget: { sessionId: "s1", delivery, workspaceRoot: root, presentPath: path => path, steerShell: undefined },
      nestedCheckouts: () => [],
      pool,
    });

    // Defer a.py at revision 1 and b.py at revision 3 because disk temporarily mismatches.
    writeFileSync(join(root, "a.py"), "tmp\n");
    writeFileSync(join(root, "b.py"), "tmp\n");
    await checks.check([{ path: "a.py", language: "python", generatedText: "assert a\n", previousText: "" }], 1, "ai-output", "steer", "session");
    await checks.check([{ path: "b.py", language: "python", generatedText: "assert b\n", previousText: "" }], 3, "ai-output", "steer", "session");
    expect(steers).toEqual([]);

    // Disk matches both at turn end: turnEnded runs one combined check across rev 1 and rev 3.
    writeFileSync(join(root, "a.py"), "assert a\n");
    writeFileSync(join(root, "b.py"), "assert b\n");
    await checks.turnEnded();

    // Each file MUST be steered at its own revision (1 for a.py, 3 for b.py), never a.py tagged as rev 3.
    expect(steers).toEqual([
      { revision: 1, scope: ["a.py"] },
      { revision: 3, scope: ["b.py"] },
    ]);

    // Because a.py's rev 1 steer was discarded while b.py's rev 3 steer was queued, appending to a.py recovers line 1
    // while appending to b.py does not duplicate-steer line 1.
    writeFileSync(join(root, "a.py"), "assert a\nok = 1\n");
    writeFileSync(join(root, "b.py"), "assert b\nok = 1\n");
    await checks.check([
      { path: "a.py", language: "python", generatedText: "assert a\nok = 1\n", previousText: "assert a\n" },
      { path: "b.py", language: "python", generatedText: "assert b\nok = 1\n", previousText: "assert b\n" },
    ], 4, "ai-output", "steer", "session");
    expect(steers).toEqual([
      { revision: 1, scope: ["a.py"] },
      { revision: 3, scope: ["b.py"] },
      { revision: 4, scope: ["a.py"] },
    ]);
  });
});
