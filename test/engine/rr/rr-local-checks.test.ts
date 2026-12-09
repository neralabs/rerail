import { mkdtempSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import type { AuditRecorder, AuditResult } from "../../../src/engine/audit/audit.js";
import type { CodeRuleEdit, RuleSteerDelivery, SteerMetadata } from "../../../src/engine/code-rule/code-rule.js";
import type { RerailRuleEntry } from "../../../src/engine/code-rule/code-rule-dsl-catalog.js";
import { RerailLocalChecks } from "../../../src/engine/rr/rr-local-checks.js";
import { RrLocalPool, type RrLocalOutcome, type RrLocalRequest } from "../../../src/engine/rr/rr-local-pool.js";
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

  it("warms and measures the warm fixed cost via empty-input runs so quickWithin is known before the first edit", async () => {
    const root = tempDir("rr-local-warm-");
    const ruleDir = tempDir("rr-local-warm-rules-");
    const tsRule = makeRule(ruleDir, "no-bad-ts", ["**/*.ts"], "typescript");
    const wallTimes = [250, 42];
    const ranRequests: RrLocalRequest[] = [];
    const pool = {
      run: async (request: RrLocalRequest): Promise<RrLocalOutcome> => {
        ranRequests.push(request);
        const wallMs = wallTimes[ranRequests.length - 1] ?? 42;
        return { status: "completed", files: 0, wallMs, peakRssBytes: 1024, failures: [], findings: [] };
      },
    } as unknown as RrLocalPool;

    const checks = new RerailLocalChecks({
      sessionId: "s1",
      workspaceRoot: root,
      rules: () => [tsRule],
      catalogRevision: () => "v1",
      audits: { start: () => "audit", finish: () => undefined, progress: () => undefined, interrupt: () => undefined },
      steerTarget: { sessionId: "s1", delivery: { requestSteer: async () => undefined }, workspaceRoot: root, presentPath: path => path, steerShell: undefined },
      nestedCheckouts: () => [],
      pool,
    });

    expect(checks.quickWithin(1_000)).toBe(false);
    await checks.warm();
    // Cold pass primed the worker (250 ms); second pass measured warm fixed cost (42 ms) with inputFiles: [].
    expect(ranRequests).toHaveLength(2);
    expect(ranRequests[0]!.inputFiles).toEqual([]);
    expect(ranRequests[1]!.inputFiles).toEqual([]);
    expect(checks.quickWithin(1_000)).toBe(true);
    expect(checks.quickWithin(150)).toBe(false);
  });

  it("aborts an in-flight warm run cleanly when closed", async () => {
    const root = tempDir("rr-local-warm-close-");
    const ruleDir = tempDir("rr-local-warm-close-rules-");
    const tsRule = makeRule(ruleDir, "no-bad-ts", ["**/*.ts"], "typescript");
    let aborted = false;
    const pool = {
      run: (request: RrLocalRequest): Promise<RrLocalOutcome> =>
        new Promise(resolve => {
          request.signal?.addEventListener("abort", () => {
            aborted = true;
            resolve({ status: "left" });
          }, { once: true });
        }),
    } as unknown as RrLocalPool;

    const checks = new RerailLocalChecks({
      sessionId: "s1",
      workspaceRoot: root,
      rules: () => [tsRule],
      catalogRevision: () => "v1",
      audits: { start: () => "audit", finish: () => undefined, progress: () => undefined, interrupt: () => undefined },
      steerTarget: { sessionId: "s1", delivery: { requestSteer: async () => undefined }, workspaceRoot: root, presentPath: path => path, steerShell: undefined },
      nestedCheckouts: () => [],
      pool,
    });

    const warming = checks.warm();
    checks.close();
    await warming;
    expect(aborted).toBe(true);
    expect(checks.quickWithin(1_000)).toBe(false);
  });
});
