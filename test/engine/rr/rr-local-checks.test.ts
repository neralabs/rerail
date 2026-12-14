import { mkdtempSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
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

  it("keeps the unreported base across dropped (undelivered) and discarded steers, and drops it once delivered", async () => {
    const root = tempDir("rr-local-unreported-");
    const ruleDir = tempDir("rr-local-unreported-rules-");
    const pyRule = makeRule(ruleDir, "no-assert", ["**/*.py"], "python");
    const pool = {
      run: async (): Promise<RrLocalOutcome> => ({
        status: "completed",
        files: 1,
        wallMs: 10,
        peakRssBytes: 1024,
        failures: [],
        findings: [{
          policy: "no-assert",
          clause: "Assert",
          code: "B101",
          message: "avoid assert",
          path: "a.py",
          line: 2,
          tag: null,
          parameters: {},
          span: { startByte: 6, endByte: 14, startLine: 1, startColumn: 0, endLine: 1, endColumn: 8 },
          fix: null,
        }],
      }),
    } as unknown as RrLocalPool;

    const results: AuditResult[] = [];
    const steers: (SteerMetadata | undefined)[] = [];
    const undeliveredSet = new Set<string>();
    let nextSteerOutcome: "queued" | "discarded" = "queued";
    const delivery: RuleSteerDelivery = {
      requestSteer: async (_sessionId, _delivery, _content, metadata) => {
        steers.push(metadata);
        return nextSteerOutcome;
      },
      undelivered: (_sessionId, path) => undeliveredSet.delete(path),
    };
    const checks = new RerailLocalChecks({
      sessionId: "s1",
      workspaceRoot: root,
      rules: () => [pyRule],
      catalogRevision: () => "v1",
      audits: { start: () => "audit", finish: (_id, r) => { results.push(r); }, progress: () => undefined, interrupt: () => undefined },
      steerTarget: { sessionId: "s1", delivery, workspaceRoot: root, presentPath: path => path, steerShell: undefined },
      nestedCheckouts: () => [],
      pool,
    });

    // Case 1: rev 1 introduces `assert x` and queues a steer, then rev 2 appends a clean line while rev 1's steer
    // was dropped (undelivered returns true): rev 2 must still report line 1's assert and steer.
    writeFileSync(join(root, "a.py"), "x = 1\nassert x\n");
    await checks.check([{ path: "a.py", language: "python", generatedText: "x = 1\nassert x\n", previousText: "x = 1\n" }], 1, "ai-output", "steer", "session");
    expect(steers).toHaveLength(1);

    undeliveredSet.add("a.py");
    writeFileSync(join(root, "a.py"), "x = 1\nassert x\ny = 2\n");
    await checks.check([{ path: "a.py", language: "python", generatedText: "x = 1\nassert x\ny = 2\n", previousText: "x = 1\nassert x\n" }], 2, "ai-output", "steer", "session");
    expect(results[1]!.violations?.map(v => v.span?.startLine)).toEqual([1]);
    expect(steers).toHaveLength(2);

    // Case 2: rev 2's steer WAS delivered (undelivered returns false): rev 3 appends another clean line -> 0 violations.
    writeFileSync(join(root, "a.py"), "x = 1\nassert x\ny = 2\nz = 3\n");
    await checks.check([{ path: "a.py", language: "python", generatedText: "x = 1\nassert x\ny = 2\nz = 3\n", previousText: "x = 1\nassert x\ny = 2\n" }], 3, "ai-output", "steer", "session");
    expect(results[2]!.violations).toEqual([]);
    expect(steers).toHaveLength(2);

    // Case 3: rev 4 rewrites line 1 and requestSteer returns "discarded" (even with undelivered false):
    // rev 5 appends a clean line -> must still report line 1 and deliver a steer.
    nextSteerOutcome = "discarded";
    writeFileSync(join(root, "a.py"), "x = 1\nassert x\n");
    await checks.check([{ path: "a.py", language: "python", generatedText: "x = 1\nassert x\n", previousText: "x = 1\n" }], 4, "ai-output", "steer", "session");
    expect(steers).toHaveLength(3);

    nextSteerOutcome = "queued";
    writeFileSync(join(root, "a.py"), "x = 1\nassert x\nw = 4\n");
    await checks.check([{ path: "a.py", language: "python", generatedText: "x = 1\nassert x\nw = 4\n", previousText: "x = 1\nassert x\n" }], 5, "ai-output", "steer", "session");
    expect(results[4]!.violations?.map(v => v.span?.startLine)).toEqual([1]);
    expect(steers).toHaveLength(4);
  });
});
