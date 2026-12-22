import { afterEach, describe, expect, it, vi } from "vitest";
import type { RerailRuleEntry } from "../../../src/engine/code-rule/code-rule-dsl-catalog.js";
import { MAX_AUDIT_PART_DOCUMENTS, RrAuditRun } from "../../../src/engine/rr/rr-audit-run.js";
import { RrRunSlots } from "../../../src/engine/rr/rr-run-slots.js";
import type { RrBudgets, RrFinding, RrRun, RrRunOutcome } from "../../../src/engine/rr/rr-runner.js";

const ROOT = "/workspace/repo";
const BUDGETS: RrBudgets = { deadlineMs: 30_000, threads: 1, memoryBytes: 1024 ** 3, store: false };

interface RuleSpec {
  readonly id: string;
  readonly packId?: string | null;
  readonly languages?: readonly (string | null)[];
  readonly fileLocal?: boolean;
  readonly off?: boolean;
}

function makeRule({ id, packId = "alpha", languages = ["python"], fileLocal, off }: RuleSpec): RerailRuleEntry {
  const scope = { include: [], exclude: [], text: [] };
  const documents = languages.map((language, index) => ({
    path: `/packs/${packId ?? "standalone"}/rules/${id}${index === 0 ? "" : `.part${index}`}.rerail`,
    scope,
    language,
  }));
  return {
    id,
    documents,
    ...(fileLocal === true ? { fileLocal: true } : {}),
    placement: [{ folder: "", mode: off === true ? null : "steer" }],
    files: [],
    config: null,
    provenance: {
      ruleId: id,
      revision: 1,
      payloadHash: `hash-${id}`,
      source: { kind: packId === null ? "rerail_rule" : "pack", id: packId ?? id, packId },
      repositoryKey: "repository",
      checkoutPath: ROOT,
      placement: [],
    },
  };
}

function makeFinding(policy: string, path: string, code = "F001"): RrFinding {
  return {
    policy,
    clause: "Found",
    code,
    message: `found by ${policy}`,
    path,
    line: 1,
    tag: null,
    parameters: {},
    fix: null,
    span: { startByte: 0, endByte: 5, startLine: 0, startColumn: 0, endLine: 0, endColumn: 5 },
  };
}

function completed(findings: RrFinding[], extra: Partial<Extract<RrRunOutcome, { status: "completed" }>> = {}): RrRunOutcome {
  return { status: "completed", findings, failures: [], files: 1, wallMs: 1, peakRssBytes: 1, ...extra };
}

function policyIds(run: RrRun): string[] {
  return run.policies.map(path => path.slice(path.lastIndexOf("/") + 1, -".rerail".length));
}

afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllEnvs();
  vi.restoreAllMocks();
});

describe("RrAuditRun chunking", () => {
  it("partitions rules deterministically by pack and language, keeps provenance order, and executes chunks sequentially", async () => {
    const rules = [
      makeRule({ id: "z-ts", packId: "zeta", languages: ["typescript"] }),
      makeRule({ id: "a-py-2", packId: "alpha", languages: ["python"] }),
      makeRule({ id: "a-text", packId: "alpha", languages: [null] }),
      makeRule({ id: "a-py-1", packId: "alpha", languages: ["python"] }),
      makeRule({ id: "standalone-py", packId: null, languages: ["python"] }),
      makeRule({ id: "a-multi", packId: "alpha", languages: ["typescript", "rust"] }),
      makeRule({ id: "off-rule", packId: "alpha", languages: ["python"], off: true }),
    ];

    const calls: string[][] = [];
    let inFlight = 0;
    let maxInFlight = 0;
    const slots = new RrRunSlots(async request => {
      inFlight += 1;
      maxInFlight = Math.max(maxInFlight, inFlight);
      calls.push(policyIds(request));
      await Promise.resolve();
      inFlight -= 1;
      const ids = [...new Set(policyIds(request).map(name => name.replace(/\.part\d+$/u, "")))];
      return completed(ids.map(id => makeFinding(id, `src/${id}.txt`)));
    });

    const audit = new RrAuditRun({ root: ROOT, rules, paths: undefined, nestedCheckouts: [] }, slots);
    expect(audit.provenance.map(entry => entry.ruleId)).toEqual([
      "z-ts", "a-py-2", "a-text", "a-py-1", "standalone-py", "a-multi",
    ]);

    const results = await audit.results();
    expect(maxInFlight).toBe(1);
    expect(calls).toEqual([
      ["standalone-py"],
      ["a-text"],
      ["a-py-2", "a-py-1"],
      ["a-multi", "a-multi.part1"],
      ["z-ts"],
    ]);
    expect(results.failures).toEqual([]);
    expect(results.violations.map(violation => violation.ruleId)).toEqual([
      "standalone-py", "a-text", "a-py-2", "a-py-1", "a-multi", "z-ts",
    ]);

    // An audit with no active rules acquires no slot and returns empty results.
    const emptyAudit = new RrAuditRun({ root: ROOT, rules: [makeRule({ id: "off-only", off: true })], paths: undefined, nestedCheckouts: [] }, slots);
    expect(emptyAudit.empty).toBe(true);
    expect(await emptyAudit.results()).toEqual({ violations: [], failures: [] });
    expect(calls).toHaveLength(5);
  });

  it("caps chunks at MAX_AUDIT_PART_DOCUMENTS, keeping multi-document rules atomic and preserving order", async () => {
    const total = MAX_AUDIT_PART_DOCUMENTS * 2 + 5;
    const singleDocRules = Array.from({ length: total }, (_, index) =>
      makeRule({ id: `py-${String(index).padStart(3, "0")}`, packId: "python", languages: ["python"] }));
    // Multi-document rules (3 docs each) fit 13 per chunk (39 docs) before rolling to the next chunk.
    const multiDocRules = Array.from({ length: 15 }, (_, index) =>
      makeRule({ id: `multi-${String(index).padStart(2, "0")}`, packId: "multi", languages: ["rust", "typescript", null] }));

    const chunkSizes: { pack: string; docs: number }[] = [];
    const seenPolicies: string[] = [];
    const slots = new RrRunSlots(async request => {
      const pack = request.policies[0]!.split("/")[2]!;
      chunkSizes.push({ pack, docs: request.policies.length });
      seenPolicies.push(...request.policies);
      return completed(
        [...new Set(policyIds(request).map(name => name.replace(/\.part\d+$/u, "")))].map(id => makeFinding(id, `src/${id}.txt`)),
      );
    });

    const audit = new RrAuditRun({ root: ROOT, rules: [...singleDocRules, ...multiDocRules], paths: undefined, nestedCheckouts: [] }, slots);
    const results = await audit.results();

    expect(chunkSizes).toEqual([
      { pack: "multi", docs: 39 },
      { pack: "multi", docs: 6 },
      { pack: "python", docs: MAX_AUDIT_PART_DOCUMENTS },
      { pack: "python", docs: MAX_AUDIT_PART_DOCUMENTS },
      { pack: "python", docs: 5 },
    ]);
    expect(results.failures).toEqual([]);
    expect(results.violations).toHaveLength(total + 15);
    expect(seenPolicies).toHaveLength(total + 15 * 3);
  });

  it("chunks touched-files audits with file-local chunks before cross-file chunks", async () => {
    const localCount = MAX_AUDIT_PART_DOCUMENTS + 2;
    const rules = [
      ...Array.from({ length: localCount }, (_, index) =>
        makeRule({ id: `loc-${String(index).padStart(2, "0")}`, packId: "python", languages: ["python"], fileLocal: true })),
      makeRule({ id: "cross-a", packId: "alpha", languages: ["typescript"] }),
      makeRule({ id: "cross-b", packId: "beta", languages: ["typescript"] }),
    ];

    const calls: { count: number; sourcePaths: string[] | undefined }[] = [];
    const slots = new RrRunSlots(async request => {
      calls.push({ count: request.policies.length, sourcePaths: request.sourcePaths });
      return completed([]);
    });

    const audit = new RrAuditRun({ root: ROOT, rules, paths: ["src/a.py"], nestedCheckouts: [] }, slots);
    await audit.results();

    expect(calls).toEqual([
      { count: MAX_AUDIT_PART_DOCUMENTS, sourcePaths: ["src/a.py"] },
      { count: 2, sourcePaths: ["src/a.py"] },
      { count: 1, sourcePaths: undefined },
      { count: 1, sourcePaths: undefined },
    ]);
  });

  it.each([
    {
      name: "memory budget exceeded",
      middleOutcome: { status: "killed", reason: "memory", wallMs: 5, peakRssBytes: 2 * 1024 ** 3, budgets: BUDGETS } as RrRunOutcome,
      expectedCode: "budget-exceeded",
    },
    {
      name: "deadline budget exceeded",
      middleOutcome: { status: "killed", reason: "deadline", wallMs: 30_000, peakRssBytes: 1024 ** 2, budgets: BUDGETS } as RrRunOutcome,
      expectedCode: "budget-exceeded",
    },
    {
      name: "child failure",
      middleOutcome: { status: "failed", message: "child crashed" } as RrRunOutcome,
      expectedCode: "adapter-error",
    },
  ])("isolates a middle chunk's $name to its own rules while keeping other chunks' findings and deduplicated source gaps", async ({ middleOutcome, expectedCode }) => {
    const rules = [
      makeRule({ id: "a-rule", packId: "alpha", languages: ["python"] }),
      makeRule({ id: "b-rule-1", packId: "beta", languages: ["python"] }),
      makeRule({ id: "b-rule-2", packId: "beta", languages: ["python"] }),
      makeRule({ id: "c-rule", packId: "gamma", languages: ["python"] }),
    ];

    const slots = new RrRunSlots(async request => {
      const ids = policyIds(request);
      if (ids[0] === "b-rule-1") return middleOutcome;
      if (ids[0] === "a-rule") {
        return completed([makeFinding("a-rule", "src/a.py")], {
          sourceGaps: [{ path: "src/broken.py", code: "source-partial", message: "partial" }],
        });
      }
      return completed([makeFinding("c-rule", "src/c.py")], {
        sourceGaps: [{ path: "src/broken.py", code: "source-incomplete", message: "unread" }],
      });
    });

    const results = await new RrAuditRun({ root: ROOT, rules, paths: undefined, nestedCheckouts: [] }, slots).results();

    expect(results.violations.map(violation => violation.ruleId)).toEqual(["a-rule", "c-rule"]);
    expect(results.failures).toEqual([
      expect.objectContaining({ ruleId: "b-rule-1", code: expectedCode }),
      expect.objectContaining({ ruleId: "b-rule-2", code: expectedCode }),
      { clauseId: "source", code: "source-incomplete", message: "unread", path: "src/broken.py", stage: "parse" },
    ]);
  });

  it("stops queueing later chunks when aborted during an earlier chunk", async () => {
    const rules = [
      makeRule({ id: "a-rule", packId: "alpha", languages: ["python"] }),
      makeRule({ id: "b-rule", packId: "beta", languages: ["python"] }),
    ];
    const started: string[][] = [];
    const first = Promise.withResolvers<RrRunOutcome>();
    const slots = new RrRunSlots(request => {
      started.push(policyIds(request));
      request.signal?.addEventListener("abort", () =>
        first.resolve({ status: "killed", reason: "aborted", wallMs: 1, peakRssBytes: 1, budgets: BUDGETS }));
      return first.promise;
    });

    const audit = new RrAuditRun({ root: ROOT, rules, paths: undefined, nestedCheckouts: [] }, slots);
    const pending = audit.results();
    await vi.waitFor(() => expect(started).toHaveLength(1));
    audit.abort();

    await expect(pending).rejects.toThrow("its session closed");
    expect(started).toEqual([["a-rule"]]);
  });

  it("gives each sequential chunk a fresh turn wait and fails remaining chunks once a chunk times out waiting", async () => {
    vi.useFakeTimers();
    vi.stubEnv("RERAIL_RR_DEADLINE_MS", "100");
    const stderr = vi.spyOn(process.stderr, "write").mockReturnValue(true);

    // 1) Three chunks each taking 60 ms (180 ms total > 100 ms deadline): none times out waiting behind earlier chunks.
    const rules = [
      makeRule({ id: "a-rule", packId: "alpha", languages: ["python"] }),
      makeRule({ id: "b-rule", packId: "beta", languages: ["python"] }),
      makeRule({ id: "c-rule", packId: "gamma", languages: ["python"] }),
    ];
    const slots = new RrRunSlots(async request => {
      await new Promise(resolve => setTimeout(resolve, 60));
      return completed(policyIds(request).map(id => makeFinding(id, `src/${id}.py`)));
    });
    const okRun = new RrAuditRun({ root: ROOT, rules, paths: undefined, nestedCheckouts: [] }, slots);
    const okPromise = okRun.results();
    await vi.advanceTimersByTimeAsync(200);
    const okResults = await okPromise;
    expect(okResults.failures).toEqual([]);
    expect(okResults.violations.map(violation => violation.ruleId)).toEqual(["a-rule", "b-rule", "c-rule"]);

    // 2) An external blocker holds the slot past turnWaitMs (100 ms): all chunks report budget-exceeded after one wait.
    const releaseBlocker = Promise.withResolvers<void>();
    const blocker = slots.take(() => releaseBlocker.promise);
    const waitedRun = new RrAuditRun({ root: ROOT, rules, paths: undefined, nestedCheckouts: [] }, slots);
    const waitedPromise = waitedRun.results();
    await vi.advanceTimersByTimeAsync(110);
    const waitedResults = await waitedPromise;
    releaseBlocker.resolve();
    await blocker;

    expect(waitedResults.violations).toEqual([]);
    expect(waitedResults.failures.map(failure => [failure.ruleId, failure.code])).toEqual([
      ["a-rule", "budget-exceeded"],
      ["b-rule", "budget-exceeded"],
      ["c-rule", "budget-exceeded"],
    ]);
    expect(stderr).toHaveBeenCalledTimes(1);
  });
});
