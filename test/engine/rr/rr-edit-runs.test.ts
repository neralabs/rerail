import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterAll, describe, expect, it, vi } from "vitest";
import type { AuditInput, AuditRecorder, AuditResult, AuditScope } from "../../../src/engine/audit/audit.js";
import type { CodeRulePlacement } from "../../../src/engine/catalog/repository-model.js";
import { rulePackFileSchema } from "../../../src/engine/catalog/rule-packs.js";
import type { CodeRuleEdit, RuleSteerDelivery, SteerMetadata } from "../../../src/engine/code-rule/code-rule.js";
import type { RerailRuleEntry, RerailRunDocument } from "../../../src/engine/code-rule/code-rule-dsl-catalog.js";
import { RrAuditRun } from "../../../src/engine/rr/rr-audit-run.js";
import { CHECKOUT_LANE, editRunTiming, OwedEdits, RerailEditRuns } from "../../../src/engine/rr/rr-edit-runs.js";
import { RrRunQueue } from "../../../src/engine/rr/rr-run-queue.js";
import { RrRunSlots } from "../../../src/engine/rr/rr-run-slots.js";
import type { RrBudgets, RrFinding, RrRun, RrRunOutcome } from "../../../src/engine/rr/rr-runner.js";
import { defaultRerailHome } from "../../../src/engine/index.js";
import { symlinkOrSkip } from "../../support/platform/links.js";
import { removeFolder } from "../../support/platform/remove-folder.js";
import { installPackDirectory, removeInstalledPacks, uninstallPack, versionOf } from "../../support/installed-packs.js";
import { fixturesPath } from "../../support/oracles.js";
import { droppedSteers } from "../../support/steers.js";

const root = realpathSync(mkdtempSync(join(tmpdir(), "rr-edit-runs-")));
/** The fixture pack whose rules `rule` names: three `.rerail` rules, each with the title its pack.json lists. */
const SAMPLE_PACK = fixturesPath("packs", "rr-sample");

afterAll(async () => {
  removeInstalledPacks();
  await removeFolder(root);
});

/** A Python rule of one document, its file `/packs/rr-sample/rules/<id>.rerail`, read with `scope`. */
function rule(id: string, placement: CodeRulePlacement, scope: RerailRunDocument["scope"] = { include: ["**/*.py"], exclude: [], text: [] }): RerailRuleEntry {
  return {
    id,
    documents: [{ path: `/packs/rr-sample/rules/${id}.rerail`, scope, language: "python" }],
    placement,
    files: [],
    config: null,
    provenance: {
      ruleId: id, revision: 1, payloadHash: `hash-${id}`, source: { kind: "pack", id: "rr-sample", packId: "rr-sample" },
      repositoryKey: "repository", checkoutPath: root, placement: [],
    },
  };
}

/** The file of `entry`, a rule of one document: the policy a run of it is given. */
const policyOf = (entry: RerailRuleEntry): string => entry.documents[0]!.path;

/** A finding of `policy` on `path` over the bytes `[startByte, endByte)` of line `line` (0-based). */
function finding(policy: string, path: string, line: number, startByte: number, endByte: number): RrFinding {
  return {
    policy, clause: "Found", code: "F001", message: `found by ${policy}`, path, line: line + 1, tag: null, parameters: {}, fix: null,
    span: { startByte, endByte, startLine: line, startColumn: 0, endLine: line, endColumn: endByte - startByte },
  };
}

const completed = (findings: RrFinding[]): RrRunOutcome => ({ status: "completed", findings, failures: [], files: 2, wallMs: 1, peakRssBytes: 1 });
const BUDGETS: RrBudgets = { deadlineMs: 30_000, threads: 2, memoryBytes: 1024 ** 3, store: false };

/**
 * A session's `.rerail` runs over fakes in the checkout at `at`, its queue starting a run once the checkout went
 * `quietMs` without a write: a runner whose runs end when the test says, the audits and steers it records.
 */
function session(rules: RerailRuleEntry[], scope: AuditScope = "touched-files", at = root, quietMs = 1) {
  const runs: { run: RrRun; end: (outcome: RrRunOutcome) => void }[] = [];
  const runner = (run: RrRun): Promise<RrRunOutcome> => {
    const { promise, resolve } = Promise.withResolvers<RrRunOutcome>();
    runs.push({ run, end: resolve });
    run.signal?.addEventListener("abort", () => resolve({ status: "killed", reason: "aborted", wallMs: 1, peakRssBytes: 1, budgets: BUDGETS }));
    return promise;
  };
  const started: AuditInput[] = [];
  const finished: AuditResult[] = [];
  const audits: AuditRecorder = {
    start: input => `audit-${started.push(input)}`,
    finish: (_auditId, result) => void finished.push(result),
    progress: () => undefined,
    interrupt: () => undefined,
  };
  // The catalog's reading of the rules: a new one each time it reads a changed rule.
  const catalog = { version: "catalog", read: () => rules, nested: (): string[] => [] };
  const steers: { content: string; metadata: SteerMetadata | undefined }[] = [];
  // The runtime's answers: a steer it discards as it arrives, and the files whose queued steer it dropped since.
  const runtime = { discard: false, drops: droppedSteers() };
  const delivery: RuleSteerDelivery = {
    requestSteer: async (_sessionId, _delivery, content, metadata) => {
      steers.push({ content, metadata });
      return runtime.discard ? "discarded" : "queued";
    },
    wasUndelivered: runtime.drops.wasUndelivered,
    sourceRevision: runtime.drops.sourceRevision,
  };
  const slots = new RrRunSlots(runner);
  const queue = new RrRunQueue(at, { deadlineMs: 30_000, quietMs }, slots);
  const edits = new RerailEditRuns({
    sessionId: "session",
    workspaceRoot: at,
    rules: () => catalog.read(),
    catalogRevision: () => catalog.version,
    audits,
    steerTarget: { sessionId: "session", delivery, workspaceRoot: at, presentPath: path => path, steerShell: undefined },
    nestedCheckouts: () => catalog.nested(),
    queue,
  });
  const write = (revision: number, ...written: CodeRuleEdit[]) => edits.gather(written, revision, scope, "steer");
  return { runs, started, finished, steers, edits, write, slots, runtime, catalog };
}

const written = (path: string, generatedText = "x = 1\n", previousText?: string): CodeRuleEdit =>
  ({ path, language: "python", generatedText, ...(previousText === undefined ? {} : { previousText }) });

/** Writes `text` to `path` in the checkout, as an edit or another writer leaves it on disk. */
function onDisk(path: string, text: string): void {
  mkdirSync(dirname(join(root, path)), { recursive: true });
  writeFileSync(join(root, path), text);
}

describe("a session's .rerail runs after its edits", () => {
  it("records each finding at the mode its rule's placement gives the path, drops those where the rule is off, and steers only what steers", async () => {
    const legacyLogged = rule("rr-legacy-logged", [{ folder: "", mode: "steer" }, { folder: "legacy", mode: "log" }]);
    const appOnly = rule("rr-app-only", [{ folder: "app", mode: "steer" }]);
    const { runs, started, finished, steers, write } = session([legacyLogged, appOnly]);
    write(1, written("app/a.py"), written("legacy/b.py"));
    await vi.waitFor(() => expect(runs).toHaveLength(1));
    expect(runs[0]!.run.policies).toEqual([policyOf(appOnly), policyOf(legacyLogged)]);
    expect(started).toMatchObject([{ scope: "touched-files", mode: "steer", revision: 1, paths: ["app/a.py", "legacy/b.py"] }]);
    expect(started[0]!.ruleProvenance?.map(entry => entry.ruleId)).toEqual(["rr-legacy-logged", "rr-app-only"]);
    runs[0]!.end(completed([
      finding("rr-legacy-logged", "app/a.py", 0, 0, 5),
      finding("rr-legacy-logged", "legacy/b.py", 0, 0, 5),
      finding("rr-app-only", "legacy/b.py", 0, 0, 5),
    ]));
    await vi.waitFor(() => expect(steers).toHaveLength(1));
    expect(finished).toHaveLength(1);
    expect(finished[0]!.status).toBe("completed");
    expect(finished[0]!.violations?.map(({ ruleId, path, mode, span }) => ({ ruleId, path, mode, startByte: span?.startByte }))).toEqual([
      { ruleId: "rr-legacy-logged", path: "app/a.py", mode: "steer", startByte: 0 },
      { ruleId: "rr-legacy-logged", path: "legacy/b.py", mode: "log", startByte: 0 },
    ]);
    expect(steers[0]!.metadata).toMatchObject({ revision: 1, background: true, ruleIds: ["rr-legacy-logged"] });
    expect(steers[0]!.metadata?.generatedEdit?.violations.map(violation => violation.path)).toEqual(["app/a.py"]);
  });

  it("names a pack's .rerail rule in the steer by the title its pack lists", async ({ onTestFinished }) => {
    // The steer reads the installed packs, which this file's home has not read yet, so the engine reads each of the
    // pack's `.rerail` rules here, with a test run's empty image store. A pack of three small rules keeps that well
    // within the case's limit; one the size of Django's (27 rules) takes more than 5 s on a 16-core Linux machine.
    installPackDirectory(SAMPLE_PACK, "rr-sample", defaultRerailHome(), versionOf(SAMPLE_PACK));
    onTestFinished(() => uninstallPack("rr-sample"));
    const manifest = rulePackFileSchema.parse(JSON.parse(readFileSync(join(SAMPLE_PACK, "pack.json"), "utf8")));
    const listed = manifest.rules.find(entry => entry.id === "rr-sample-assert")?.title;
    expect(listed).toBeDefined();
    const { runs, steers, write } = session([rule("rr-sample-assert", [{ folder: "", mode: "steer" }])]);
    write(1, written("app/a.py"));
    await vi.waitFor(() => expect(runs).toHaveLength(1));
    runs[0]!.end(completed([finding("rr-sample-assert", "app/a.py", 0, 0, 5)]));
    await vi.waitFor(() => expect(steers).toHaveLength(1));
    expect(steers[0]!.metadata?.rules).toEqual([{ id: "rr-sample-assert", title: listed, origin: "From the Sample rules in .rerail rule pack.", state: "steered" }]);
  });

  it("in ai-output scope keeps only the findings on the lines the agent wrote since the file's last run", async () => {
    const assert = rule("rr-sample-assert", [{ folder: "", mode: "steer" }]);
    const { runs, finished, write } = session([assert], "ai-output");
    // Two writes before the run: the first one's preimage is what the run measures from.
    write(1, written("a.py", "x = 1\nassert y\n", "x = 1\n"));
    write(2, written("a.py", "x = 1\nassert y\nassert z\n", "x = 1\nassert y\n"));
    onDisk("a.py", "x = 1\nassert y\nassert z\n");
    await vi.waitFor(() => expect(runs).toHaveLength(1));
    runs[0]!.end(completed([finding("rr-sample-assert", "a.py", 0, 0, 5), finding("rr-sample-assert", "a.py", 1, 6, 14), finding("rr-sample-assert", "a.py", 2, 15, 23)]));
    await vi.waitFor(() => expect(finished).toHaveLength(1));
    expect(finished[0]!.violations?.map(violation => violation.span?.startLine)).toEqual([1, 2]);
  });

  it("records a run killed past its deadline as a coverage gap of each rule it carried, which fails no audit, saying how to raise the deadline, and runs it no more", async () => {
    vi.useFakeTimers();
    const assert = rule("rr-sample-assert", [{ folder: "", mode: "steer" }]);
    const { runs, finished, steers, write, edits } = session([assert]);
    try {
      write(1, written("a.py"));
      await vi.advanceTimersByTimeAsync(1);
      runs[0]!.end({ status: "killed", reason: "deadline", wallMs: 30_000, peakRssBytes: 1, budgets: BUDGETS });
      await vi.advanceTimersByTimeAsync(0);
      expect(finished[0]).toMatchObject({ status: "completed", violations: [], failures: [{
        ruleId: "rr-sample-assert", code: "budget-exceeded", clauseId: "run", stage: "evaluate",
        message: "The .rerail run was stopped: it ran past its deadline of 30000 ms. Set RERAIL_RR_DEADLINE_MS (milliseconds) in the daemon's environment to raise it.",
      }] });
      edits.turnEnded();
      // A run asked for at the turn's end would start once the queue's quiet period of 1 ms has passed.
      await vi.advanceTimersByTimeAsync(10);
      expect(runs).toHaveLength(1);
      expect(steers).toEqual([]);
    } finally {
      edits.close();
      vi.useRealTimers();
    }
  });

  it.each([
    { status: "waited" },
    { status: "failed", message: "worker stopped" },
  ] as const)("checks a gathered edit again without another write after the run $status", async outcome => {
    vi.useFakeTimers();
    const assert = rule("rr-sample-assert", [{ folder: "", mode: "steer" }]);
    const { runs, finished, steers, write, slots, edits } = session([assert]);
    const held = Promise.withResolvers<void>();
    if (outcome.status === "waited") void slots.take(() => held.promise);
    try {
      write(1, written("a.py"));
      await vi.advanceTimersByTimeAsync(1);
      if (outcome.status === "waited") await vi.advanceTimersByTimeAsync(30_000);
      else runs[0]!.end(outcome);
      held.resolve();
      await vi.advanceTimersByTimeAsync(1);
      const failed = outcome.status === "failed";
      const failure = { ruleId: "rr-sample-assert", code: failed ? "adapter-error" : "budget-exceeded", clauseId: "run", stage: failed ? "scan" : "evaluate" };
      expect.soft(finished).toMatchObject([{ status: failed ? "failed" : "completed", violations: [], failures: [failure] }]);
      expect(steers).toEqual([]);
      expect(runs).toHaveLength(outcome.status === "waited" ? 1 : 2);
      runs.at(-1)!.end(completed([finding("rr-sample-assert", "a.py", 0, 0, 5)]));
      await vi.advanceTimersByTimeAsync(0);
      expect(steers.map(s => s.metadata?.revision)).toEqual([1]);
    } finally {
      held.resolve();
      edits.close();
      vi.useRealTimers();
    }
  });

  it("checks an edit whose run keeps missing its turn once more at once, then only at the turn's end, and steers it once", async () => {
    vi.useFakeTimers();
    const assert = rule("rr-sample-assert", [{ folder: "", mode: "steer" }]);
    const { runs, finished, steers, write, slots, edits } = session([assert]);
    const held = Promise.withResolvers<void>();
    void slots.take(() => held.promise);
    try {
      write(1, written("a.py"));
      await vi.advanceTimersByTimeAsync(1);
      for (let wait = 0; wait < 4; wait += 1) await vi.advanceTimersByTimeAsync(30_010);
      edits.turnEnded();
      await vi.advanceTimersByTimeAsync(30_010);
      expect(finished.map(result => result.failures?.map(failure => failure.code))).toEqual([["budget-exceeded"], ["budget-exceeded"], ["budget-exceeded"]]);
      held.resolve();
      edits.turnEnded();
      await vi.advanceTimersByTimeAsync(1);
      runs.at(-1)!.end(completed([finding("rr-sample-assert", "a.py", 0, 0, 5)]));
      await vi.advanceTimersByTimeAsync(0);
      expect(runs).toHaveLength(1);
      expect(steers.map(s => s.metadata?.revision)).toEqual([1]);
    } finally {
      held.resolve();
      edits.close();
      vi.useRealTimers();
    }
  });

  // In ai-output scope a retry reads the file, as the native check from disk does: a link at its name or a FIFO is no
  // file it can check, whether the edit's run waited for its turn or failed.
  it.for([
    { outcome: "waited", became: "a link to a file outside the checkout that holds the text it wrote" },
    { outcome: "waited", became: "a FIFO" },
    { outcome: "failed", became: "a link to a file outside the checkout that holds the text it wrote" },
    { outcome: "failed", became: "a FIFO" },
  ] as const)(
    "runs nothing more for an edit whose run $outcome once its file became $became", async ({ outcome, became }, context) => {
      if (became === "a FIFO" && process.platform === "win32") context.skip("Windows has no FIFO");
      vi.useFakeTimers();
      const assert = rule("rr-sample-assert", [{ folder: "", mode: "steer" }]);
      const { runs, finished, write, slots, edits } = session([assert], "ai-output");
      const held = Promise.withResolvers<void>();
      if (outcome === "waited") void slots.take(() => held.promise);
      const outside = mkdtempSync(join(tmpdir(), "rr-edit-runs-outside-"));
      const file = join(root, "replaced.py");
      try {
        onDisk("replaced.py", "x = 1\n");
        write(1, written("replaced.py"));
        await vi.advanceTimersByTimeAsync(1);
        rmSync(file);
        if (became === "a FIFO") execFileSync("mkfifo", [file]);
        else {
          writeFileSync(join(outside, "replaced.py"), "x = 1\n");
          symlinkOrSkip(context, join(outside, "replaced.py"), file);
        }
        if (outcome === "failed") runs[0]!.end({ status: "failed", message: "worker stopped" });
        else await vi.advanceTimersByTimeAsync(30_010);
        held.resolve();
        edits.turnEnded();
        await vi.advanceTimersByTimeAsync(10);
        expect(runs).toHaveLength(outcome === "failed" ? 1 : 0);
        expect(finished.map(result => result.failures?.map(failure => failure.code))).toEqual([[outcome === "failed" ? "adapter-error" : "budget-exceeded"]]);
      } finally {
        held.resolve();
        edits.close();
        vi.useRealTimers();
        rmSync(file, { force: true });
        await removeFolder(outside);
      }
    },
  );

  it("reports the oldest unchecked lines only at the newest revision when a write overtakes a retry", async () => {
    vi.useFakeTimers();
    const assert = rule("rr-sample-assert", [{ folder: "", mode: "steer" }]);
    const { runs, steers, write, edits } = session([assert], "ai-output");
    const text = "x = 1\nassert y\n";
    const found = completed([finding("rr-sample-assert", "a.py", 1, 6, 14)]);
    try {
      onDisk("a.py", text);
      write(1, written("a.py", text, "x = 1\n"));
      await vi.advanceTimersByTimeAsync(1);
      runs[0]!.end({ status: "failed", message: "worker stopped" });
      await vi.advanceTimersByTimeAsync(1);
      expect(runs).toHaveLength(2);
      write(2, written("a.py", text, text));
      runs[1]!.end(found);
      await vi.advanceTimersByTimeAsync(1);
      runs[2]!.end(found);
      await vi.advanceTimersByTimeAsync(0);
      expect(steers.map(s => s.metadata?.revision)).toEqual([2]);
    } finally {
      edits.close();
      vi.useRealTimers();
    }
  });

  it.each([
    { steer: "dropped", lines: [1] },
    { steer: "discarded", lines: [1] },
    { steer: "queued", lines: [] },
  ] as const)("reports a line again at the file's next write when its steer was $steer before reaching the agent", async ({ steer, lines }) => {
    const assert = rule("rr-sample-assert", [{ folder: "", mode: "steer" }]);
    const { runs, finished, steers, write, runtime } = session([assert], "ai-output");
    runtime.discard = steer === "discarded";
    onDisk("a.py", "x = 1\nassert y\n");
    write(1, written("a.py", "x = 1\nassert y\n", "x = 1\n"));
    await vi.waitFor(() => expect(runs).toHaveLength(1));
    runs[0]!.end(completed([finding("rr-sample-assert", "a.py", 1, 6, 14)]));
    await vi.waitFor(() => expect(steers).toHaveLength(1));
    if (steer === "dropped") runtime.drops.drop(steers[0]!.metadata);
    onDisk("a.py", "x = 1\nassert y\nz = 2\n");
    write(2, written("a.py", "x = 1\nassert y\nz = 2\n", "x = 1\nassert y\n"));
    await vi.waitFor(() => expect(runs).toHaveLength(2));
    runs[1]!.end(completed([finding("rr-sample-assert", "a.py", 1, 6, 14)]));
    await vi.waitFor(() => expect(finished).toHaveLength(2));
    expect(finished[1]!.violations?.map(violation => violation.span?.startLine)).toEqual(lines);
  });

  it("keeps a gathered write when a log check of the same file joins its run", async () => {
    const assert = rule("rr-sample-assert", [{ folder: "", mode: "steer" }]);
    const { runs, steers, write, edits } = session([assert], "ai-output");
    const text = "assert a\nassert b\n";
    onDisk("a.py", text);
    write(1, written("a.py", text, "assert a\n"));
    edits.gather([written("a.py", text, "assert b\n")], 2, "ai-output", "log");
    await vi.waitFor(() => expect(runs).toHaveLength(1));
    runs[0]!.end(completed([finding(assert.id, "a.py", 0, 0, 8), finding(assert.id, "a.py", 1, 9, 17)]));
    await vi.waitFor(() => expect(steers.map(s => [s.metadata?.revision, s.metadata?.generatedEdit?.violations.map(v => v.span?.startLine)])).toEqual([[1, [1]]]));
  });

  it("steers files of one run written at different revisions as one steer per revision", async () => {
    const assert = rule("rr-sample-assert", [{ folder: "", mode: "steer" }]);
    const { runs, steers, write } = session([assert], "ai-output");
    onDisk("a.py", "assert a\n");
    onDisk("b.py", "assert b\n");
    write(1, written("a.py", "assert a\n", ""));
    write(3, written("b.py", "assert b\n", ""));
    await vi.waitFor(() => expect(runs).toHaveLength(1));
    runs[0]!.end(completed([finding("rr-sample-assert", "a.py", 0, 0, 8), finding("rr-sample-assert", "b.py", 0, 0, 8)]));
    await vi.waitFor(() => expect(steers).toHaveLength(2));
    expect(steers.map(s => [s.metadata?.revision, s.metadata?.scope])).toEqual([[1, ["a.py"]], [3, ["b.py"]]]);
  });

  it("runs no rule while one changed since the catalog read it, with a failure naming its file, and every rule at the next reading", async () => {
    vi.useFakeTimers();
    const library = join(root, "changed-lib.rerail");
    const read = (text: string): RerailRuleEntry => {
      writeFileSync(library, text);
      return { ...rule("rr-changed", [{ folder: "", mode: "steer" }]), files: [{ path: library, sha256: createHash("sha256").update(text).digest("hex") }] };
    };
    const assert = rule("rr-sample-assert", [{ folder: "", mode: "steer" }]);
    const rules = [read("// as approved\n"), assert];
    writeFileSync(library, "// edited after approval\n");
    const { runs, finished, write, edits, catalog } = session(rules);
    try {
      write(1, written("a.py"));
      // The queue's quiet period of 1 ms passes, and its turn finds one rule changed.
      await vi.advanceTimersByTimeAsync(1);
      expect(runs).toEqual([]);
      expect(finished).toMatchObject([{ status: "failed", failures: [{
        ruleId: "rr-changed", message: `The .rerail rule was not run: ${library} changed since Rerail read it. It runs again once Rerail reads the rule again.`,
      }] }]);
      rules[0] = read("// edited after approval\n");
      catalog.version = "reread";
      edits.rulesChanged();
      await vi.advanceTimersByTimeAsync(1);
      expect(runs.map(run => run.run.policies)).toEqual([[policyOf(rules[0]), policyOf(assert)]]);
      runs[0]!.end(completed([finding("rr-changed", "a.py", 0, 0, 5)]));
      await vi.advanceTimersByTimeAsync(0);
      expect(finished[1]).toMatchObject({ status: "completed", failures: [], violations: [{ ruleId: "rr-changed", path: "a.py" }] });
    } finally {
      edits.close();
      vi.useRealTimers();
    }
  });

  it("runs a gathered edit at the catalog's next reading of its rules, when each had changed since the last one and none ran", async () => {
    vi.useFakeTimers();
    const library = join(root, "reread-lib.rerail");
    const read = (text: string): RerailRuleEntry => {
      writeFileSync(library, text);
      return { ...rule("rr-reread", [{ folder: "", mode: "steer" }]), files: [{ path: library, sha256: createHash("sha256").update(text).digest("hex") }] };
    };
    const rules = [read("// as read\n")];
    writeFileSync(library, "// edited after the read\n");
    const { runs, finished, write, edits, catalog } = session(rules);
    try {
      write(1, written("a.py"));
      // The queue's quiet period of 1 ms passes, and its turn finds every rule changed.
      await vi.advanceTimersByTimeAsync(1);
      expect(finished).toMatchObject([{ status: "failed", violations: [], failures: [{ ruleId: "rr-reread", code: "adapter-error" }] }]);
      rules[0] = read("// edited after the read\n");
      catalog.version = "reread";
      edits.rulesChanged();
      await vi.advanceTimersByTimeAsync(1);
      expect(runs.map(run => run.run.policies)).toEqual([[policyOf(rules[0])]]);
      runs[0]!.end(completed([]));
      await vi.advanceTimersByTimeAsync(0);
      expect(finished[1]).toMatchObject({ status: "completed", failures: [] });
    } finally {
      edits.close();
      vi.useRealTimers();
    }
  });

  it("tries an edit a reading of its rules released once more at once when its run misses its turn, and no more before the turn's end", async () => {
    vi.useFakeTimers();
    const library = join(root, "released-lib.rerail");
    const read = (text: string): RerailRuleEntry => {
      writeFileSync(library, text);
      return { ...rule("rr-released", [{ folder: "", mode: "steer" }]), files: [{ path: library, sha256: createHash("sha256").update(text).digest("hex") }] };
    };
    const rules = [read("// as read\n")];
    writeFileSync(library, "// edited after the read\n");
    const { finished, write, slots, edits, catalog } = session(rules);
    const held = Promise.withResolvers<void>();
    try {
      write(1, written("a.py"));
      await vi.advanceTimersByTimeAsync(1);
      void slots.take(() => held.promise);
      rules[0] = read("// edited after the read\n");
      catalog.version = "reread";
      edits.rulesChanged();
      for (let wait = 0; wait < 3; wait += 1) await vi.advanceTimersByTimeAsync(30_010);
      expect(finished.map(result => result.failures?.map(failure => failure.code))).toEqual([["adapter-error"], ["budget-exceeded"], ["budget-exceeded"]]);
    } finally {
      held.resolve();
      edits.close();
      vi.useRealTimers();
    }
  });

  it("checks a rule's files when its run's turn comes: a file edited while the run waits for the slot holds the run", async () => {
    const library = join(root, "waiting-lib.rerail");
    writeFileSync(library, "// as approved\n");
    const approved = createHash("sha256").update("// as approved\n").digest("hex");
    const changed = { ...rule("rr-edited-while-waiting", [{ folder: "", mode: "steer" }]), files: [{ path: library, sha256: approved }] };
    const assert = rule("rr-sample-assert", [{ folder: "", mode: "steer" }]);
    const { runs, started, finished, write, slots } = session([changed, assert]);
    // Another run holds the process's slot.
    const holding = slots.run({ start: () => ({ root, policies: ["/rules/held.rerail"] }) });
    await vi.waitFor(() => expect(runs).toHaveLength(1));
    write(1, written("a.py"));
    // The edit's run waits for the slot; the rule's library is edited meanwhile.
    writeFileSync(library, "// edited while the run waited\n");
    runs[0]!.end(completed([]));
    await holding;
    await vi.waitFor(() => expect(finished).toHaveLength(1));
    expect(runs).toHaveLength(1);
    // Its audit, started as its turn came, carries both rules.
    expect(started[0]!.ruleProvenance?.map(entry => entry.ruleId)).toEqual(["rr-edited-while-waiting", "rr-sample-assert"]);
    expect(finished[0]).toMatchObject({ status: "failed", failures: [{ ruleId: "rr-edited-while-waiting", message: expect.stringContaining(`${library} changed since Rerail read it`) }] });
  });

  // The session writes `assert y` below `x = 1`; another program puts `import os` and `assert os` above them before the
  // run's turn comes, or while the run reads the file. Each run finds both asserts.
  it.each([
    { when: "before the run's turn", first: [] },
    { when: "while the run went on", first: [{ status: "completed", violations: [], failures: [] }] },
  ])("checks at the turn's end, with no other write, the session's lines a file another writer changed $when still holds, and none of that writer's", async ({ when, first }) => {
    vi.useFakeTimers();
    const assert = rule("rr-sample-assert", [{ folder: "", mode: "steer" }]);
    // The product's own quiet period, which the check the turn's end owes does not wait for.
    const { quietMs } = editRunTiming({});
    const { runs, started, finished, steers, write, edits } = session([assert], "ai-output", root, quietMs);
    const changed = "import os\nassert os\nx = 1\nassert y\n";
    const found = completed([finding(assert.id, "shop/views.py", 1, 10, 19), finding(assert.id, "shop/views.py", 3, 26, 34)]);
    try {
      onDisk("shop/views.py", "x = 1\nassert y\n");
      write(1, written("shop/views.py", "x = 1\nassert y\n", "x = 1\n"));
      if (when === "before the run's turn") onDisk("shop/views.py", changed);
      // The queue's quiet period passes and the run's turn comes.
      await vi.advanceTimersByTimeAsync(quietMs);
      if (when === "while the run went on") {
        onDisk("shop/views.py", changed);
        runs[0]!.end(found);
        await vi.advanceTimersByTimeAsync(0);
      }
      // Nothing reports from the turn: a finding's position is in the other program's text, not the session's.
      expect(started).toHaveLength(first.length);
      expect(finished).toEqual(first);
      expect(steers).toEqual([]);
      edits.turnEnded();
      await vi.advanceTimersByTimeAsync(0);
      expect(runs).toHaveLength(first.length + 1);
      runs.at(-1)!.end(found);
      await vi.advanceTimersByTimeAsync(0);
      expect(finished.at(-1)?.violations?.map(violation => violation.span?.startLine)).toEqual([3]);
      expect(steers.map(s => [s.metadata?.revision, s.metadata?.generatedEdit?.violations.map(violation => violation.span?.startLine)])).toEqual([[1, [3]]]);
    } finally {
      edits.close();
      vi.useRealTimers();
    }
  });

  // Another session's evaluator checked a tie this session took as its own at revision 2, `assert t` below `x = 1`, and
  // its steer reached this session. Another program puts `import os` above them before the agent hears it.
  it("checks at the turn's end a tie's line whose steer another program's change dropped", async () => {
    vi.useFakeTimers();
    const assert = rule("rr-sample-assert", [{ folder: "", mode: "steer" }]);
    const { runs, steers, edits, runtime } = session([assert], "ai-output");
    try {
      onDisk("shop/tied.py", "x = 1\nassert t\n");
      edits.adopt([written("shop/tied.py", "x = 1\nassert t\n", "x = 1\n")], 2, "ai-output", "steer");
      onDisk("shop/tied.py", "import os\nx = 1\nassert t\n");
      runtime.drops.drop({ revision: 2, scope: ["shop/tied.py"], lane: CHECKOUT_LANE }, 3);
      edits.turnEnded();
      await vi.advanceTimersByTimeAsync(0);
      expect(runs).toHaveLength(1);
      runs[0]!.end(completed([finding(assert.id, "shop/tied.py", 2, 16, 24)]));
      await vi.advanceTimersByTimeAsync(0);
      expect(steers.map(s => [s.metadata?.revision, s.metadata?.generatedEdit?.violations.map(violation => violation.span?.startLine)])).toEqual([[3, [2]]]);
    } finally {
      edits.close();
      vi.useRealTimers();
    }
  });

  it("starts no child for a checkout removed while its run waited for the turn, and records its audit interrupted as removed", async () => {
    const worktree = join(root, "worktree-b");
    mkdirSync(worktree);
    const assert = rule("rr-sample-assert", [{ folder: "", mode: "steer" }]);
    const { runs, started, finished, write, slots } = session([assert], "touched-files", worktree);
    const asked = vi.spyOn(slots, "run");
    // Another checkout's run holds the process's slot.
    const holding = slots.run({ start: () => ({ root, policies: ["/rules/held.rerail"] }) });
    await vi.waitFor(() => expect(runs).toHaveLength(1));
    writeFileSync(join(worktree, "a.py"), "x = 1\n");
    write(1, written("a.py"));
    await vi.waitFor(() => expect(asked).toHaveBeenCalledTimes(2));
    await removeFolder(worktree);
    runs[0]!.end(completed([]));
    await holding;
    expect(await slots.run({ start: () => undefined })).toMatchObject({ status: "completed" });
    expect(runs).toHaveLength(1);
    expect(started).toMatchObject([{ paths: ["a.py"], workspaceRoot: worktree }]);
    expect(finished).toEqual([{
      status: "interrupted", violations: [],
      failures: [{ clauseId: "source", code: "source-incomplete", stage: "read", message: `The checkout ${worktree} was removed before its .rerail rules could check it: nothing was checked.` }],
    }]);
  });

  it("gathers only the writes some rule takes: in its placement, its scope and its language", async () => {
    const appOnly = rule("rr-app-only", [{ folder: "app", mode: "steer" }, { folder: "app/off", mode: null }]);
    const { runs, started, edits, write } = session([appOnly]);
    expect(edits.takes("app/a.py")).toBe(true);
    expect(edits.takes("app/off/a.py")).toBe(false);
    expect(edits.takes("lib/a.py")).toBe(false);
    expect(edits.takes("app/a.ts")).toBe(false);
    write(1, written("lib/a.py"), written("app/off/b.py"));
    write(2, written("app/c.py"));
    await vi.waitFor(() => expect(runs).toHaveLength(1));
    expect(started.map(audit => audit.paths)).toEqual([["app/c.py"]]);
  });

  it("starts no run for a write outside the rule's `.scope dirs`, and one for a file it reads as text whatever its language", () => {
    // As describe gives `.scope dirs "shop"`, `.scope tests false` and `.scope text "**/*.md"`.
    const shop = rule("rr-shop", [{ folder: "", mode: "steer" }], { include: ["shop/**"], exclude: ["tests/**", "**/tests/**"], text: ["**/*.md"] });
    const { edits } = session([shop]);
    expect(edits.takes("shop/views.py")).toBe(true);
    expect(edits.takes("docs/conf.py")).toBe(false);
    expect(edits.takes("shop/tests/test_views.py")).toBe(false);
    expect(edits.takes("shop/README.md")).toBe(true);
    expect(edits.takes("docs/README.md")).toBe(false);
  });
});

describe("a session's .rerail runs when the session or its rules change", () => {
  it("kills the run when the session closes and records its audit interrupted", async () => {
    const assert = rule("rr-sample-assert", [{ folder: "", mode: "steer" }]);
    const { runs, finished, edits, write } = session([assert]);
    write(1, written("a.py"));
    await vi.waitFor(() => expect(runs).toHaveLength(1));
    edits.close();
    expect(runs[0]!.run.signal?.aborted).toBe(true);
    expect(finished).toEqual([{ status: "interrupted" }]);
  });

  it("kills the run when the rules change, records it superseded, and runs its files again with the new rules", async () => {
    const assert = rule("rr-sample-assert", [{ folder: "", mode: "steer" }]);
    const rules = [assert];
    const { runs, finished, edits, write } = session(rules);
    write(1, written("a.py"));
    await vi.waitFor(() => expect(runs).toHaveLength(1));
    // The rule turned off in `legacy/`: a placement change.
    rules[0] = rule("rr-sample-assert", [{ folder: "", mode: "steer" }, { folder: "legacy", mode: null }]);
    edits.rulesChanged();
    expect(runs[0]!.run.signal?.aborted).toBe(true);
    expect(finished).toEqual([{ status: "superseded" }]);
    await vi.waitFor(() => expect(runs).toHaveLength(2));
    runs[1]!.end(completed([finding("rr-sample-assert", "a.py", 0, 0, 5)]));
    await vi.waitFor(() => expect(finished).toHaveLength(2));
    expect(finished[1]!.violations?.map(violation => violation.path)).toEqual(["a.py"]);
  });

  it("kills the run when only a rule's option values change, and runs its files again with the new values", async () => {
    const assert = rule("rr-sample-assert", [{ folder: "", mode: "steer" }]);
    const rules = [assert];
    const { runs, finished, edits, write } = session(rules);
    write(1, written("a.py"));
    await vi.waitFor(() => expect(runs).toHaveLength(1));
    expect(runs[0]!.run.options).toEqual({});
    rules[0] = { ...assert, config: { ceiling: 3 } };
    edits.rulesChanged();
    expect(runs[0]!.run.signal?.aborted).toBe(true);
    expect(finished).toEqual([{ status: "superseded" }]);
    await vi.waitFor(() => expect(runs).toHaveLength(2));
    expect(runs[1]!.run.options).toEqual({ [policyOf(assert)]: { ceiling: 3 } });
  });

  it("leaves the run going when a rule that takes none of its files changes, is turned on or is turned off", async () => {
    const assert = rule("rr-sample-assert", [{ folder: "", mode: "steer" }]);
    const templates = rule("rr-templates", [{ folder: "", mode: null }], { include: ["**/*.html"], exclude: [], text: [] });
    const rules = [assert, templates];
    const { runs, finished, edits, write } = session(rules);
    write(1, written("a.py"));
    await vi.waitFor(() => expect(runs).toHaveLength(1));
    rules[1] = { ...templates, placement: [{ folder: "", mode: "steer" }] };
    edits.rulesChanged();
    rules.pop();
    edits.rulesChanged();
    expect(runs[0]!.run.signal?.aborted).toBe(false);
    runs[0]!.end(completed([finding("rr-sample-assert", "a.py", 0, 0, 5)]));
    await vi.waitFor(() => expect(finished).toHaveLength(1));
    expect(finished[0]).toMatchObject({ status: "completed", violations: [{ path: "a.py" }] });
  });

  it("recovers a discarded steer without another write in a run after edits", async () => {
    vi.useFakeTimers();
    const { runs, steers, edits, write, runtime } = session([rule("rr-sample-assert", [{ folder: "", mode: "steer" }])]);
    try {
      runtime.discard = true;
      onDisk("a.py", "assert a\n");
      write(1, written("a.py", "assert a\n", ""));
      await vi.advanceTimersByTimeAsync(1);
      const found = completed([finding("rr-sample-assert", "a.py", 0, 0, 8)]);
      runs[0]!.end(found);
      await vi.advanceTimersByTimeAsync(0);
      runtime.drops.drop(steers[0]!.metadata, 2);
      runtime.discard = false;
      edits.turnEnded();
      await vi.advanceTimersByTimeAsync(1);
      expect(runs).toHaveLength(2);
      runs[1]!.end(found);
      await vi.advanceTimersByTimeAsync(0);
      edits.turnEnded();
      await vi.advanceTimersByTimeAsync(1);
      expect(steers.map(s => s.metadata?.revision)).toEqual([1, 2]);
      expect(runs).toHaveLength(2);
    } finally {
      edits.close();
      vi.useRealTimers();
    }
  });

  it.each(["read", "nested"] as const)("retries a queued check when the %s lookup throws", async lookup => {
    vi.useFakeTimers();
    const { runs, finished, edits, write, catalog } = session([rule("rr-sample-assert", [{ folder: "", mode: "steer" }])]);
    try {
      write(1, written("a.py"));
      vi.spyOn(catalog, lookup).mockImplementationOnce(() => { throw new Error("lookup failed"); });
      await vi.advanceTimersByTimeAsync(1);
      if (lookup === "nested") runs[0]!.end(completed([]));
      await vi.advanceTimersByTimeAsync(1);
      expect(finished).toMatchObject([{ status: "failed", failures: [{ code: "adapter-error" }] }]);
      runs.at(-1)!.end(completed([finding("rr-sample-assert", "a.py", 0, 0, 5)]));
      await vi.advanceTimersByTimeAsync(0);
      expect(finished[1]).toMatchObject({ status: "completed", violations: [{ path: "a.py" }] });
    } finally {
      edits.close();
      vi.useRealTimers();
    }
  });

  it("keeps a rejected retry for the next turn, without another write", async () => {
    const owed = new OwedEdits(root);
    const edit = written("a.py");
    onDisk(edit.path, edit.generatedText!);
    const file = owed.note({ edit, base: edit, revision: 1, scope: "touched-files", mode: "steer" });
    const checked: string[] = [];
    const retry = vi.fn(async () => { checked.push(edit.path); }).mockRejectedValueOnce(new Error("cannot start"));
    await owed.missed([file], "failed", retry);
    expect(checked).toEqual([]);
    await owed.turnEnded();
    await owed.turnEnded();
    expect(checked).toEqual(["a.py"]);
  });

  it("retries an unexpected leftRun when the session is still open and the flight was not requeued", async () => {
    const assert = rule("rr-sample-assert", [{ folder: "", mode: "steer" }]);
    const { runs, finished, steers, write } = session([assert], "touched-files");
    onDisk("a.py", "assert x\n");
    write(1, written("a.py", "assert x\n", ""));
    await vi.waitFor(() => expect(runs).toHaveLength(1));
    runs[0]!.end({ status: "killed", reason: "aborted", wallMs: 1, peakRssBytes: 1, budgets: BUDGETS });
    await new Promise(resolve => setImmediate(resolve));
    await vi.waitFor(() => expect(runs).toHaveLength(2));
    expect(finished[0]).toMatchObject({ status: "interrupted" });
    runs[1]!.end(completed([finding("rr-sample-assert", "a.py", 0, 0, 8)]));
    await vi.waitFor(() => expect(steers).toHaveLength(1));
    expect(finished[1]).toMatchObject({ status: "completed", violations: [{ path: "a.py" }] });
  });

  it("never lets an unsettled check attempt exit silently without recording failure and scheduling retry", async () => {
    const owed = new OwedEdits(root);
    onDisk("unsettled.py", "assert x\n");
    const file = owed.note({ edit: written("unsettled.py", "assert x\n", ""), base: written("unsettled.py", "assert x\n", ""), revision: 1, scope: "touched-files", mode: "steer" });
    const finishedAudits: AuditResult[] = [];
    const retried: string[][] = [];
    await owed.runAttempt(
      [file],
      {
        finish: result => void finishedAudits.push(result),
        retry: async files => { retried.push(files.map(f => f.edit.path)); },
      },
      async () => {
        // Simulates a future code path returning early without calling any settlement method.
      },
    );
    expect(finishedAudits).toMatchObject([{ status: "failed", failures: [{ code: "adapter-error" }] }]);
    expect(retried).toEqual([["unsettled.py"]]);
  });

  it("writes an error a check throws after recording its outcome to the daemon's log, once", async () => {
    const owed = new OwedEdits(root);
    const file = owed.note({ edit: written("settled.py"), base: written("settled.py"), revision: 1, scope: "touched-files", mode: "steer" });
    const finished: AuditResult[] = [];
    const log = vi.spyOn(process.stderr, "write").mockReturnValue(true);
    try {
      await owed.runAttempt([file], { finish: result => void finished.push(result), retry: async () => undefined }, attempt => {
        attempt.complete({ status: "completed" });
        throw new Error("steer failed");
      });
      expect([finished, log.mock.calls]).toEqual([[{ status: "completed" }], [["rerail: a .rerail check failed after it recorded its outcome: steer failed\n"]]]);
    } finally {
      log.mockRestore();
    }
  });
});

describe("an audit's .rerail run", () => {
  it("keeps the findings in the files a touched-files audit was given, outside the checkouts nested in it", async () => {
    const assert = rule("rr-sample-assert", [{ folder: "", mode: "steer" }]);
    const off = rule("rr-off", [{ folder: "", mode: null }]);
    const run = new RrAuditRun({ root, rules: [assert, off], paths: ["src"], nestedCheckouts: ["src/vendored"] },
      new RrRunSlots(async request => {
        expect(request.policies).toEqual([policyOf(assert)]);
        return completed([
          finding("rr-sample-assert", "src/a.py", 0, 0, 5),
          finding("rr-sample-assert", "src/vendored/b.py", 0, 0, 5),
          finding("rr-sample-assert", "tests/c.py", 0, 0, 5),
        ]);
      }));
    expect(run.provenance.map(entry => entry.ruleId)).toEqual(["rr-sample-assert"]);
    run.start();
    expect((await run.results()).violations.map(violation => violation.path)).toEqual(["src/a.py"]);
  });

  it.each([
    { scope: "touched-files", paths: ["src/a.py"], runs: [{ policies: ["rr-sample-local"], sourcePaths: ["src/a.py"] }, { policies: ["rr-sample-assert"], sourcePaths: undefined }] },
    { scope: "repository", paths: undefined, runs: [{ policies: ["rr-sample-local", "rr-sample-assert"], sourcePaths: undefined }] },
  ])("in a $scope audit, reads only the files given for its file-local rules, the checkout for the others", async ({ paths, runs }) => {
    const local = { ...rule("rr-sample-local", [{ folder: "", mode: "steer" }]), fileLocal: true };
    const cross = rule("rr-sample-assert", [{ folder: "", mode: "steer" }]);
    const requests: { policies: string[]; sourcePaths: string[] | undefined }[] = [];
    const run = new RrAuditRun({ root, rules: [local, cross], paths, nestedCheckouts: [] }, new RrRunSlots(async request => {
      requests.push({ policies: request.policies, sourcePaths: request.sourcePaths });
      return completed(request.policies.map(policy => finding(policy.slice(policy.lastIndexOf("/") + 1, -".rerail".length), "src/a.py", 0, 0, 5)));
    }));
    const { violations } = await run.results();
    expect(requests).toEqual(runs.map(({ policies, sourcePaths }) => ({ policies: policies.map(id => policyOf(rule(id, []))), sourcePaths })));
    expect(violations.map(violation => violation.ruleId).sort()).toEqual(["rr-sample-assert", "rr-sample-local"]);
  });

  it("collects and deduplicates per-file sourceGaps across file-local and cross-file audit parts, keeping source-incomplete over source-partial", async () => {
    const local = { ...rule("rr-sample-local", [{ folder: "", mode: "steer" }]), fileLocal: true };
    const cross = rule("rr-sample-assert", [{ folder: "", mode: "steer" }]);
    const run = new RrAuditRun({ root, rules: [local, cross], paths: ["src"], nestedCheckouts: ["src/vendored"] }, new RrRunSlots(async request => ({
      status: "completed",
      findings: [],
      failures: [],
      sourceGaps: request.sourcePaths !== undefined
        ? [
            { path: "src/shared.py", code: "source-partial", message: "partial" },
            { path: "src/local-only.py", code: "source-incomplete", message: "did not parse" },
            { path: "src/vendored/ignored.py", code: "source-incomplete", message: "nested checkout" },
          ]
        : [
            { path: "src/shared.py", code: "source-incomplete", message: "binary" },
            { path: "tests/other.py", code: "source-incomplete", message: "outside paths" },
          ],
      files: 2,
      wallMs: 1,
      peakRssBytes: 1,
    })));
    const { failures } = await run.results();
    expect(failures).toEqual([
      { clauseId: "source", code: "source-incomplete", message: "binary", path: "src/shared.py", stage: "parse" },
      { clauseId: "source", code: "source-incomplete", message: "did not parse", path: "src/local-only.py", stage: "parse" },
    ]);
  });

  it("kills its child when stopped while the audit waits for it, and gives the audit no results to record as complete", async () => {
    const assert = rule("rr-sample-assert", [{ folder: "", mode: "steer" }]);
    let signal: AbortSignal | undefined;
    const run = new RrAuditRun({ root, rules: [assert], paths: undefined, nestedCheckouts: [] }, new RrRunSlots(request => {
      signal = request.signal;
      const { promise, resolve } = Promise.withResolvers<RrRunOutcome>();
      request.signal?.addEventListener("abort", () => resolve({ status: "killed", reason: "aborted", wallMs: 1, peakRssBytes: 1, budgets: BUDGETS }));
      return promise;
    }));
    run.start();
    const results = run.results();
    // Its turn has come and its child started: the audit now waits for it.
    await vi.waitFor(() => expect(signal).toBeDefined());
    run.abort();
    expect(signal?.aborted).toBe(true);
    await expect(results).rejects.toThrow("its session closed");
  });
});
