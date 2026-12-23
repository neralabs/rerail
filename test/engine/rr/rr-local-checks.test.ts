import { mkdtempSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, onTestFinished, vi } from "vitest";
import type { AuditRecorder, AuditResult } from "../../../src/engine/audit/audit.js";
import type { CodeRuleEdit, RuleSteerDelivery, SteerMetadata } from "../../../src/engine/code-rule/code-rule.js";
import type { RerailRuleEntry } from "../../../src/engine/code-rule/code-rule-dsl-catalog.js";
import type { ResidentRrSession } from "../../../src/engine/rr/rr-checkout-session.js";
import { RerailLocalChecks } from "../../../src/engine/rr/rr-local-checks.js";
import type { RrRunOutcome } from "../../../src/engine/rr/rr-runner.js";
import { RrLocalPool, type RrLocalOutcome, type RrLocalRequest } from "../../../src/engine/rr/rr-local-pool.js";
import { PoolMemory } from "../../../src/engine/rr/rr-run-slots.js";
import { ruleFileSha256 } from "../../../src/engine/rr/rr-rule-reads.js";
import { removeFolder } from "../../support/platform/remove-folder.js";
import { droppedSteers } from "../../support/steers.js";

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

/** A completed run of each of `policies` over `text` at `path` that finds each line starting with `assert`. */
function assertLines(path: string, text: string, policies = ["no-assert"]): RrRunOutcome {
  let startByte = 0;
  const findings = text.split(/(?<=\n)/u).flatMap((line, startLine) => {
    const at = startByte;
    startByte += Buffer.byteLength(line);
    if (!line.startsWith("assert")) return [];
    const span = { startByte: at, endByte: at + line.trimEnd().length, startLine, startColumn: 0, endLine: startLine, endColumn: line.trimEnd().length };
    return policies.map(policy => ({ policy, clause: "Assert", code: "assert", message: "avoid assert", path, line: startLine + 1, span, tag: null, parameters: {}, fix: null }));
  });
  return { status: "completed", files: 1, wallMs: 1, peakRssBytes: 1024, failures: [], findings };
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

  // The warm-up holds the only worker. Each file has the same finding of each rule run on its first line.
  function busyChecks(ids = ["no-assert"], overBudget?: string) {
    vi.useFakeTimers();
    const root = tempDir("rr-local-wait-");
    const rules = ids.map(id => makeRule(root, id, ["**/*.py"], "python"));
    const held = Promise.withResolvers<void>();
    const runs: (readonly string[])[] = [];
    const worker: ResidentRrSession = {
      lost: undefined, forget: () => undefined, close: async () => undefined,
      async run(_root, run) {
        if (run.inputFiles?.length) runs.push(run.inputFiles);
        await held.promise;
        if (overBudget !== undefined && run.inputFiles?.includes(overBudget)) return killed;
        const ran = rules.filter(rule => run.policies.includes(rule.documents[0]!.path));
        const findings = (run.inputFiles ?? []).flatMap(path => ran.map(({ id }) => ({
          policy: id, clause: "Assert", code: "assert", message: "avoid assert", path, line: 1,
          span: { startByte: 0, endByte: 8, startLine: 0, startColumn: 0, endLine: 0, endColumn: 8 },
          tag: null, parameters: {}, fix: null,
        })));
        return { status: "completed", files: findings.length, wallMs: 1, peakRssBytes: 1024, failures: [], findings };
      },
    };
    const start = vi.fn(() => worker);
    const pool = new RrLocalPool(start, new PoolMemory(), () => 1, () => 1_000);
    const results: AuditResult[] = [];
    const steers: (SteerMetadata | undefined)[] = [];
    const drops = droppedSteers();
    // The catalog's reading of the rules: a new one each time it reads a changed rule.
    const catalog = { version: "v1", read: () => rules };
    const delivery: RuleSteerDelivery = {
      requestSteer: async (_s, _d, _text, meta) => { steers.push(meta); },
      wasUndelivered: drops.wasUndelivered,
      sourceRevision: drops.sourceRevision,
    };
    const checks = new RerailLocalChecks({
      sessionId: "s", workspaceRoot: root, rules: () => catalog.read(), catalogRevision: () => catalog.version, pool, nestedCheckouts: () => [],
      audits: { start: () => "audit", finish: (_id, result) => { results.push(result); }, progress: () => undefined, interrupt: () => undefined },
      steerTarget: { sessionId: "s", delivery, workspaceRoot: root, presentPath: path => path, steerShell: undefined },
    });
    const edit = (path: string, previousText = "", generatedText = "assert x\n"): CodeRuleEdit => {
      writeFileSync(join(root, path), generatedText);
      return { path, language: "python", generatedText, previousText };
    };
    onTestFinished(async () => {
      vi.useRealTimers();
      checks.close();
      held.resolve();
      await pool.closeAll();
    });
    return { checks, edit, busy: checks.warm(), release: held.resolve, failWarm: held.reject, results, steers, runs, pool, start, worker, drops, rules, catalog, delivery };
  }

  it("steers an edit that outwaited the worker, before later work and without another write to that file", async () => {
    const { checks, edit, busy, release, results, steers } = busyChecks();
    let settled = false;
    const first = checks.check([edit("a.py")], 1, "ai-output", "steer").then(() => { settled = true; });
    await vi.advanceTimersByTimeAsync(1_000);
    expect(results).toMatchObject([{ status: "completed", failures: [{ code: "budget-exceeded" }] }]);
    expect(settled).toBe(true);
    const later = checks.check([edit("b.py")], 2, "ai-output", "steer");
    release();
    await Promise.all([busy, first, later]);
    await checks.turnEnded();
    await checks.turnEnded();
    expect(steers.map(s => [s?.revision, s?.scope, s?.ruleIds])).toEqual([[1, ["a.py"], ["no-assert"]], [2, ["b.py"], ["no-assert"]]]);
    expect(results.map(r => r.status)).toEqual(["completed", "completed", "completed"]);
  });

  const killed = { status: "killed", reason: "deadline", wallMs: 1_000, peakRssBytes: 1, budgets: { deadlineMs: 1_000, threads: 1, memoryBytes: 1024, store: false } } as const;

  it.each([
    { outcome: { status: "failed", message: "worker stopped" }, statuses: ["failed", "completed"], retries: 1, steered: [[1, ["a.py"]]] },
    {
      outcome: killed,
      statuses: ["completed"], retries: 0, steered: [],
    },
  ] as const)("after a $outcome.status worker, checks again without another write only what did not pass a budget", async ({ outcome, statuses, retries, steered }) => {
    const { checks, edit, busy, release, worker, results, steers, runs } = busyChecks();
    release();
    await busy;
    vi.spyOn(worker, "run").mockResolvedValueOnce(outcome);
    await checks.check([edit("a.py")], 1, "ai-output", "steer");
    await vi.advanceTimersByTimeAsync(0);
    await checks.turnEnded();
    expect(results.map(r => r.status)).toEqual(statuses);
    expect(runs).toHaveLength(retries);
    expect(steers.map(s => [s?.revision, s?.scope])).toEqual(steered);
  });

  // The session's steer of `assert x` drops as a tie of `assert t` takes the file to revision 2, before the checkout's
  // rules are read again. The tie's warning, which reaches the session on its own, does not take that steer's place.
  it("keeps the session's dropped steer, not a tie's taken after it, for the turn's end", async () => {
    const { checks, edit, busy, release, steers, drops, worker } = busyChecks();
    release();
    await busy;
    await checks.check([edit("a.py")], 1, "ai-output", "steer");
    drops.drop(steers[0], 2);
    const tied = edit("a.py", "assert x\n", "assert x\nassert t\n");
    checks.adopt([tied], 2, "ai-output", "steer");
    vi.spyOn(worker, "run").mockResolvedValueOnce(assertLines("a.py", tied.generatedText!));
    await checks.turnEnded();
    expect(steers.map(steer => [steer?.revision, steer?.generatedEdit?.violations.map(item => item.span?.startLine)])).toEqual([[1, [0]], [2, [0]]]);
  });

  it("reports a line again at the file's next write when the runtime dropped its steer before it reached the agent", async () => {
    const { checks, edit, busy, release, results, steers, drops } = busyChecks();
    release();
    await busy;
    await checks.check([edit("a.py")], 1, "ai-output", "steer");
    drops.drop(steers[0]);
    await checks.check([edit("a.py", "assert x\n", "assert x\ny = 1\n")], 2, "ai-output", "steer");
    expect(results.map(result => result.violations?.length)).toEqual([1, 1]);
  });

  // The session writes `assert x`; another program puts `assert e` above it, which reaches the checks as a change of
  // their own or only as the file's new revision, as another agent's write does. The session's next write is checked
  // by a run that finds each assert line: only the session's `assert x`, now line 1, is its own.
  it.each([
    { steer: "dropped", told: "a change" },
    { steer: "not sent", told: "a change" },
    { steer: "dropped", told: "a new revision" },
    { steer: "dropped", told: "a log audit" },
  ])("reports only the session's line at its next write of a file another program wrote an assert into, told as $told, its steer $steer", async ({ steer, told }) => {
    const { worker, checks, edit, busy, release, results, steers, drops, delivery } = busyChecks();
    release();
    await busy;
    if (steer === "not sent") vi.spyOn(delivery, "requestSteer").mockRejectedValueOnce(new Error("send failed"));
    await checks.check([edit("a.py")], 1, "ai-output", "steer");
    const text = "assert e\nassert x\n";
    const other = edit("a.py", "assert x\n", text);
    if (told !== "a new revision") await checks.check([other], 2, "ai-output", "log", told === "a change" ? "repository" : "session");
    if (steer === "dropped") drops.drop(steers[0]);
    const next = `${text}y = 2\n`;
    vi.spyOn(worker, "run").mockResolvedValueOnce(assertLines("a.py", next));
    await checks.check([edit("a.py", text, next)], 3, "ai-output", "steer");
    expect(results.at(-1)!.violations?.map(violation => violation.span?.startLine)).toEqual([1]);
  });

  // Each event reads the checkout's rules (`rulesChanged`); the turn's end reaches every checkout's checks.
  it.each([
    { event: "an event", next: (checks: RerailLocalChecks) => checks.rulesChanged() },
    { event: "the turn's end", next: (checks: RerailLocalChecks) => checks.turnEnded() },
  ])("steers a file again at $event, with no write of it, after another writer's change dropped its steer", async ({ next }) => {
    const { checks, edit, busy, release, runs, steers, drops } = busyChecks();
    release();
    await busy;
    await checks.check([edit("a.py")], 1, "touched-files", "steer");
    // Another writer appends a line: the runtime takes a.py to revision 2 and drops the steer the agent had not read.
    edit("a.py", "assert x\n", "assert x\ny = 1\n");
    drops.drop(steers[0], 2);
    await next(checks);
    await vi.advanceTimersByTimeAsync(0);
    expect(runs).toEqual([["a.py"], ["a.py"]]);
    expect(steers.map(s => [s?.revision, s?.scope])).toEqual([[1, ["a.py"]], [2, ["a.py"]]]);
    // Steered once: later events find nothing more to check.
    checks.rulesChanged();
    await checks.turnEnded();
    await vi.advanceTimersByTimeAsync(0);
    expect(runs).toHaveLength(2);
  });

  it.each(["session", "repository"] as const)("checks a %s edit again at the catalog's next reading of its rules, each having changed since the last one", async owner => {
    const { checks, edit, busy, release, results, runs, rules, catalog } = busyChecks();
    release();
    await busy;
    const policy = rules[0]!.files[0]!.path;
    writeFileSync(policy, `.policy "no-assert" revision 2\n`);
    await checks.check([edit("a.py")], 1, "ai-output", "steer", owner);
    expect(results).toMatchObject([{ status: "failed", violations: [], failures: [{ ruleId: "no-assert", code: "adapter-error" }] }]);
    // A reading that leaves the rule changed holds it again; neither the same reading nor the turn's end runs it again.
    catalog.version = "v2";
    checks.rulesChanged();
    await vi.advanceTimersByTimeAsync(0);
    checks.rulesChanged();
    await checks.turnEnded();
    await vi.advanceTimersByTimeAsync(0);
    expect([runs, results.length]).toEqual([[], 2]);
    rules[0] = { ...rules[0]!, files: [{ path: policy, sha256: ruleFileSha256(policy)! }] };
    catalog.version = "v3";
    checks.rulesChanged();
    await vi.advanceTimersByTimeAsync(0);
    expect(runs).toEqual([["a.py"]]);
    expect(results.map(result => [result.status, result.violations?.length])).toEqual([["failed", 0], ["failed", 0], ["completed", 1]]);
  });

  type Read = { rules: RerailRuleEntry[]; policy: string; catalog: { version: string } };
  it.each([
    {
      reading: "reads it again, and runs every rule", read: ({ rules, policy, catalog }: Read) => {
        rules[1] = { ...rules[1]!, files: [{ path: policy, sha256: ruleFileSha256(policy)! }] };
        catalog.version = "v2";
      },
      ran: [["no-assert", "no-assert-2"], []],
    },
    {
      // A rule file edited by hand where Rerail keeps its rules is read again only at the daemon's start.
      reading: "leaves it changed, and runs the other", read: ({ catalog }: Read) => {
        catalog.version = "v2";
      },
      ran: [["no-assert"], ["no-assert-2"]],
    },
    {
      // Its catalog's version, a digest of the rules' content, is as before.
      reading: "finds it changed back, and runs every rule", read: ({ policy }: Read) => {
        writeFileSync(policy, `.policy "no-assert-2" revision 1\n`);
      },
      ran: [["no-assert", "no-assert-2"], []],
    },
  ])("holds an edit one of whose rules changed before its check for the catalog's next reading, which $reading", async ({ read, ran }) => {
    const { checks, edit, busy, release, results, runs, rules, catalog } = busyChecks(["no-assert", "no-assert-2"]);
    release();
    await busy;
    const policy = rules[1]!.files[0]!.path;
    writeFileSync(policy, `.policy "no-assert-2" revision 2\n`);
    await checks.check([edit("a.py")], 1, "ai-output", "steer");
    expect(runs).toEqual([]);
    read({ rules, policy, catalog });
    checks.rulesChanged();
    await vi.advanceTimersByTimeAsync(0);
    expect(runs).toEqual([["a.py"]]);
    expect(results.map(result => [result.violations?.map(violation => violation.ruleId), result.failures?.map(failure => failure.ruleId)]))
      .toEqual([[[], ["no-assert-2"]], ran]);
  });

  it("cancels an expired edit on close without ending its audit twice", async () => {
    const { checks, edit, busy, release, results, pool, runs } = busyChecks();
    const checked = checks.check([edit("a.py")], 1, "ai-output", "steer");
    await vi.advanceTimersByTimeAsync(1_000);
    checks.close();
    expect(pool.queued).toBe(0);
    release();
    await Promise.all([busy, checked]);
    expect(runs).toEqual([]);
    expect(results.map(r => r.status)).toEqual(["completed"]);
  });

  it("records a worker start failure at the expired edit's turn without spinning", async () => {
    const { checks, edit, busy, failWarm, start, results, worker } = busyChecks();
    const checked = checks.check([edit("a.py")], 1, "ai-output", "steer");
    await vi.advanceTimersByTimeAsync(1_000);
    start.mockImplementationOnce(() => { throw new Error("cannot start"); });
    vi.spyOn(worker, "run").mockResolvedValue({
      status: "completed", files: 1, wallMs: 1, peakRssBytes: 1024, failures: [], findings: [],
    });
    failWarm(new Error("worker lost"));
    await Promise.all([busy, checked]);
    await vi.advanceTimersByTimeAsync(0);
    expect(results).toMatchObject([
      { status: "completed", failures: [{ code: "budget-exceeded" }] },
      { status: "failed", failures: [{ code: "adapter-error" }] },
    ]);
    checks.turnEnded();
    await vi.advanceTimersByTimeAsync(0);
    expect(results.map(result => result.status)).toEqual(["completed", "failed", "completed"]);
  });

  it("checks the newest write in the expired edit's turn without losing earlier lines or another owner's check", async () => {
    const { checks, edit, busy, release, runs, steers, results } = busyChecks();
    const first = checks.check([edit("a.py")], 1, "ai-output", "steer");
    await vi.advanceTimersByTimeAsync(1_000);
    const other = checks.check([edit("a.py")], 2, "ai-output", "log", "repository");
    const batch = checks.check([edit("b.py"), edit("c.py")], 3, "ai-output", "steer");
    const append = (path: string) => edit(path, "assert x\n", "assert x\ny = 1\n");
    const newest = checks.check([append("a.py"), append("b.py")], 4, "ai-output", "steer");
    release();
    await Promise.all([busy, first, other, batch, newest]);
    // How the pool batches the waiting checks is its own; each file is run, a.py's earlier lines with its newest write.
    expect([...new Set(runs.flat())].sort()).toEqual(["a.py", "b.py", "c.py"]);
    // The repository's check of a.py reports nothing: a newer write changed a.py on disk.
    expect(results.map(result => JSON.stringify(result.violations?.map(v => v.path))).sort()).toEqual(['["a.py","b.py"]', '["c.py"]', "[]", "[]"]);
    expect(steers.map(s => [s?.revision, s?.scope])).toEqual([[4, ["a.py", "b.py"]], [3, ["c.py"]]]);
  });

  it("keeps a write's queued check and a log audit's of the same file apart: each runs once, neither interrupted", async () => {
    const { checks, edit, busy, release, results, runs } = busyChecks();
    const steered = checks.check([edit("a.py")], 1, "ai-output", "steer");
    const logged = checks.check([edit("a.py")], 2, "ai-output", "log");
    release();
    await Promise.all([busy, steered, logged]);
    expect(runs).toEqual([["a.py"], ["a.py"]]);
    expect(results.map(result => result.status)).toEqual(["completed", "completed"]);
  });

  it("retries only current files and leaves a disk mismatch for turn end", async () => {
    const { checks, edit, busy, release, runs, steers } = busyChecks();
    const batch = checks.check([edit("a.py"), edit("b.py"), edit("c.py")], 1, "ai-output", "steer");
    await vi.advanceTimersByTimeAsync(1_000);
    const newer = checks.check([edit("b.py")], 2, "ai-output", "steer");
    edit("c.py", "assert x\n", "x = 1\n");
    release();
    await Promise.all([busy, batch, newer]);
    expect(runs.flat().sort()).toEqual(["a.py", "b.py"]);
    edit("c.py");
    checks.turnEnded();
    await vi.advanceTimersByTimeAsync(0);
    expect(steers.map(s => [s?.revision, s?.scope])).toEqual([[1, ["a.py"]], [2, ["b.py"]], [1, ["c.py"]]]);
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
      let activeRules = [tsRule, jsOnlyRule, pyRule];
      const checks = new RerailLocalChecks({
        sessionId: "s1",
        workspaceRoot: root,
        rules: () => activeRules,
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
      // Editing a rule file in place changes its content fingerprint and invalidates the warm measurement.
      writeFileSync(tsRule.documents[0]!.path, `.policy "no-bad-ts" revision 2\n`);
      activeRules = [{ ...tsRule, files: [{ path: tsRule.documents[0]!.path, sha256: ruleFileSha256(tsRule.documents[0]!.path)! }] }, jsOnlyRule, pyRule];
      expect(checks.quickWithin(1_000, [tsEdit])).toBe(false);
      await checks.warm();
      expect(calls).toHaveLength(5);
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

  it("recovers a discarded steer without another write when another writer moves the revision", async () => {
    const { checks, edit, busy, release, delivery, drops, steers } = busyChecks();
    release();
    await busy;
    vi.spyOn(delivery, "requestSteer").mockImplementationOnce(async (_s, _d, _text, meta) => {
      drops.drop(meta, 2);
      return "discarded";
    });
    await checks.check([edit("a.py")], 1, "ai-output", "steer");
    checks.rulesChanged();
    await vi.advanceTimersByTimeAsync(0);
    await checks.turnEnded();
    expect(steers).toMatchObject([{ revision: 2, scope: ["a.py"], generatedEdit: { violations: [{ path: "a.py", code: "assert" }] } }]);
  });

  it("retries a steer whose delivery threw at turn end", async () => {
    const { checks, edit, busy, release, delivery, steers } = busyChecks();
    release();
    await busy;
    vi.spyOn(delivery, "requestSteer").mockRejectedValueOnce(new Error("delivery failed"));
    await checks.check([edit("a.py")], 1, "ai-output", "steer");
    expect(steers).toEqual([]);
    await checks.turnEnded();
    await vi.advanceTimersByTimeAsync(0);
    expect(steers).toMatchObject([{ revision: 1, scope: ["a.py"] }]);
  });

  it("retries a local check when the rule lookup throws", async () => {
    const { checks, edit, busy, release, catalog, results, steers } = busyChecks();
    release();
    await busy;
    vi.spyOn(catalog, "read").mockImplementationOnce(() => { throw new Error("rule lookup failed"); });
    expect(await checks.check([edit("a.py")], 1, "ai-output", "steer").catch((error: unknown) => error)).toBeUndefined();
    await vi.advanceTimersByTimeAsync(0);
    expect(results).toMatchObject([{ status: "failed", failures: [{ code: "adapter-error" }] }, { status: "completed" }]);
    expect(steers).toMatchObject([{ revision: 1, scope: ["a.py"] }]);
  });
  it("retries an unexpected left outcome and records a failed retry until turn end", async () => {
    const { checks, edit, busy, release, pool, results, steers } = busyChecks();
    release();
    await busy;
    vi.spyOn(pool, "run").mockResolvedValueOnce({ status: "left" }).mockRejectedValueOnce(new Error("pool rejected the check"));
    await checks.check([edit("a.py")], 1, "ai-output", "steer");
    await vi.advanceTimersByTimeAsync(0);
    expect(results).toMatchObject([
      { status: "interrupted" },
      { status: "failed", failures: [{ code: "adapter-error", message: "The .rerail check failed unexpectedly: pool rejected the check" }] },
    ]);
    await checks.turnEnded();
    await vi.advanceTimersByTimeAsync(0);
    expect(steers).toMatchObject([{ revision: 1, scope: ["a.py"], generatedEdit: {
      violations: [{ ruleId: "no-assert", path: "a.py", span: { startLine: 0 } }],
    } }]);
  });

  it("forgets the lines written while all the matching rules were off", async () => {
    const { rules, checks, edit, busy, release, results } = busyChecks();
    release();
    await busy;
    const saved = rules.pop()!;
    await checks.check([edit("a.py")], 1, "ai-output", "steer");
    rules.push(saved);
    await checks.check([edit("a.py", "assert x\n", "assert x\ny = 1\n")], 2, "ai-output", "steer");
    expect(results).toMatchObject([{ status: "completed", violations: [] }]);
  });

  it.each(["queue expiry", "turn end"])("checks surviving session lines at %s without blaming the other writer", async boundary => {
    const { worker, checks, edit, busy, release, results, steers } = busyChecks();
    const written = edit("a.py", "x = 1\n", "x = 1\nassert session\n");
    const disk = "assert other\nx = 1\nassert session\nassert extra\n";
    const finding = (message: string, line: number) => {
      const startByte = disk.indexOf(message);
      return {
        policy: "no-assert", clause: "Assert", code: "assert", message, path: "a.py", line: line + 1,
        span: { startByte, endByte: startByte + message.length, startLine: line, startColumn: 0, endLine: line, endColumn: message.length },
        tag: null, parameters: {}, fix: null,
      };
    };
    if (boundary === "turn end") {
      release();
      await busy;
      edit("a.py", "", disk);
    }
    const first = checks.check([written], 1, "ai-output", "steer");
    if (boundary === "queue expiry") await vi.advanceTimersByTimeAsync(1_000);
    await first;
    vi.spyOn(worker, "run").mockResolvedValueOnce({
      status: "completed", files: 1, wallMs: 5, peakRssBytes: 1024, failures: [],
      findings: [finding("assert other", 0), finding("assert session", 2), finding("assert extra", 3)],
    });
    if (boundary === "queue expiry") {
      edit("a.py", "", disk);
      release();
      await busy;
    } else await checks.turnEnded();
    await vi.advanceTimersByTimeAsync(0);
    expect(results.at(-1)?.violations?.map(v => v.message)).toEqual(["assert session"]);
    expect(steers).toMatchObject([{ generatedEdit: { violations: [{ message: "assert session" }] } }]);
  });
});
