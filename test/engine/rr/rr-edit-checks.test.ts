import { mkdirSync, mkdtempSync, realpathSync, utimesSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterAll, afterEach, describe, expect, it, vi } from "vitest";
import type { AuditInput, AuditRecorder, AuditResult, AuditScope } from "../../../src/engine/audit/audit.js";
import type { CodeRulePlacement } from "../../../src/engine/catalog/repository-model.js";
import type { CodeRuleEdit, RuleSteerDelivery, SteerMetadata } from "../../../src/engine/code-rule/code-rule.js";
import type { RerailRuleEntry } from "../../../src/engine/code-rule/code-rule-dsl-catalog.js";
import { CheckoutRrSession, type ResidentRrSession } from "../../../src/engine/rr/rr-checkout-session.js";
import { RerailEditChecks } from "../../../src/engine/rr/rr-edit-checks.js";
import { clearBudgetStops, forgetBudgetStops, repositoryOf } from "../../../src/engine/rr/rr-over-budget.js";
import { type Gathered, RerailEditRuns } from "../../../src/engine/rr/rr-edit-runs.js";
import { RrRunQueue } from "../../../src/engine/rr/rr-run-queue.js";
import { RrRunSlots } from "../../../src/engine/rr/rr-run-slots.js";
import type { RrBudgets, RrFinding, RrRunOutcome } from "../../../src/engine/rr/rr-runner.js";
import { ruleFileSha256 } from "../../../src/engine/rr/rr-rule-reads.js";
import { removeFolder } from "../../support/platform/remove-folder.js";
import { droppedSteers } from "../../support/steers.js";

const root = realpathSync(mkdtempSync(join(tmpdir(), "rr-edit-checks-")));
const BUDGETS: RrBudgets = { deadlineMs: 30_000, threads: 2, memoryBytes: 1024 ** 3, store: false };

afterAll(async () => {
  await removeFolder(root);
});

// A stop is the process's, by repository (decision 0796): one test's must not keep the next one's rules from running.
afterEach(() => {
  forgetBudgetStops();
  vi.restoreAllMocks();
});

/** A Python rule of one document, on at `placement`. */
function rule(id: string, placement: CodeRulePlacement = [{ folder: "", mode: "steer" }]): RerailRuleEntry {
  return {
    id,
    documents: [{ path: `/packs/sample/rules/${id}.rerail`, scope: { include: ["**/*.py"], exclude: [], text: [] }, language: "python" }],
    placement,
    files: [],
    config: null,
    provenance: {
      ruleId: id, revision: 1, payloadHash: `hash-${id}`, source: { kind: "pack", id: "sample", packId: "sample" },
      repositoryKey: "repository", checkoutPath: root, placement: [],
    },
  };
}

/** A finding of `policy` on `path` over the bytes `[startByte, endByte)` of line `line` (0-based). */
function finding(policy: string, path: string, line: number, startByte: number, endByte: number): RrFinding {
  return {
    policy, clause: "Found", code: "F001", message: `found by ${policy}`, path, line: line + 1, tag: null, parameters: {}, fix: null,
    span: { startByte, endByte, startLine: line, startColumn: 0, endLine: line, endColumn: endByte - startByte },
  };
}

/** The files every fake run read, unless a test says otherwise. */
const READ = ["a.py", "b.py", "shell.py", "moved.py", "app/a.py", "app/b.py", "app/kept.py", "app/models.py", "app/other.py", "app/views.py"];

const completed = (findings: RrFinding[], paths: readonly string[] = READ): RrRunOutcome =>
  ({ status: "completed", findings, failures: [], files: paths.length, wallMs: 1, peakRssBytes: 1, paths });

/** Writes `text` to `path` in the checkout, as an edit or another writer leaves it on disk. */
function onDisk(path: string, text: string, modifiedAt?: Date): void {
  mkdirSync(dirname(join(root, path)), { recursive: true });
  writeFileSync(join(root, path), text);
  if (modifiedAt !== undefined) utimesSync(join(root, path), modifiedAt, modifiedAt);
}

const written = (path: string, generatedText: string, previousText?: string): CodeRuleEdit =>
  ({ path, language: "python", generatedText, ...(previousText === undefined ? {} : { previousText }) });

/**
 * Waits up to vi.waitFor's second for `assertion` to hold, asking again each millisecond: a fake run starts after
 * file reads and promise turns, not after a clock, so vi.waitFor's default 50 ms between tries only idles.
 */
const settled = (assertion: () => void): Promise<void> => vi.waitFor(assertion, { interval: 1 });

/**
 * A session's edit checks over a checkout session whose resident process is a fake: its runs end when the test says.
 * The audits, steers, the files handed to the runs after edits, and how many fake children started and closed are
 * recorded. The checkout is `at`; its pool `slots`, one of its own unless a test shares one.
 */
function checks(rules: RerailRuleEntry[], scope: AuditScope = "touched-files", at = root, slots = new RrRunSlots()) {
  const runs: ((outcome: RrRunOutcome) => void)[] = [];
  const children = { started: 0, closed: 0 };
  let lost: string | undefined;
  const resident: ResidentRrSession = {
    get lost() {
      return lost;
    },
    run: () => {
      const { promise, resolve } = Promise.withResolvers<RrRunOutcome>();
      runs.push(resolve);
      return promise;
    },
    forget: () => undefined,
    close: async () => {
      children.closed += 1;
    },
  };
  // A pool of its own: a run left unanswered here would hold the process's queue for every later test.
  const session = new CheckoutRrSession(at, () => {
    children.started += 1;
    return resident;
  }, slots);
  session.hold();
  const started: AuditInput[] = [];
  const finished: AuditResult[] = [];
  const audits: AuditRecorder = {
    start: input => `audit-${started.push(input)}`,
    finish: (_auditId, result) => void finished.push(result),
    progress: () => undefined,
    interrupt: () => undefined,
  };
  // The catalog's reading of the rules: a new one each time it reads a changed rule.
  const catalog = { version: "catalog", read: () => rules };
  const steers: { content: string; metadata: SteerMetadata | undefined }[] = [];
  // The steers the runtime dropped before they reached the agent, as the runtime answers the session's record.
  const drops = droppedSteers();
  const delivery: RuleSteerDelivery = {
    requestSteer: async (_sessionId, _delivery, content, metadata) => {
      steers.push({ content, metadata });
    },
    wasUndelivered: drops.wasUndelivered,
    sourceRevision: drops.sourceRevision,
  };
  const handedOver: Gathered[] = [];
  const steerTarget = { sessionId: "session", delivery, workspaceRoot: at, presentPath: (path: string) => path, steerShell: undefined };
  const host = {
    sessionId: "session", workspaceRoot: at, rules: () => catalog.read(), catalogRevision: () => catalog.version,
    audits, steerTarget, nestedCheckouts: () => [],
  };
  const fallback = new RerailEditRuns({ ...host, queue: new RrRunQueue(at, { deadlineMs: 30_000, quietMs: 1 }, slots) });
  const edits = new RerailEditChecks({
    ...host, session, fallBack: files => void handedOver.push(...files),
  }, fallback.owed);
  const check = (revision: number, ...edited: CodeRuleEdit[]) => edits.check(edited, revision, scope, "steer");
  // Undefined: the next child the session starts is a fresh one (the fake hands out one resident throughout).
  const lose = (why: string | undefined) => {
    lost = why;
  };
  return { runs, children, started, finished, steers, handedOver, fallback, edits, check, lose, drops, catalog, delivery };
}

/**
 * The session warmed: its first run, and the check with nothing changed that measures it, ended with `findings` and
 * the policies they could not run (`failures`), the run each check's changes are measured against. The two count as
 * the one run `runs[0]` stands for.
 */
async function warmed(
  fake: { edits: RerailEditChecks; runs: ((outcome: RrRunOutcome) => void)[] },
  findings: RrFinding[] = [],
  failures: { policy: string | null; message: string }[] = [],
): Promise<void> {
  const outcome: RrRunOutcome = { status: "completed", findings, failures, files: READ.length, wallMs: 1, peakRssBytes: 1, paths: READ };
  void fake.edits.warm();
  await settled(() => expect(fake.runs).toHaveLength(1));
  fake.runs[0]!(outcome);
  await settled(() => expect(fake.runs).toHaveLength(2));
  fake.runs.splice(1, 1)[0]!(outcome);
}

describe("a session's edits checked by its .rerail rules in the checkout's session", () => {
  it("steers on the edit's own finding when the run after it ends, recorded as an audit of its own", async () => {
    const complexity = rule("complexity");
    const fake = checks([complexity]);
    await warmed(fake);
    onDisk("app/a.py", "def f():\n    pass\n");
    const checked = fake.check(1, written("app/a.py", "def f():\n    pass\n"));
    await vi.waitFor(() => expect(fake.runs).toHaveLength(2));
    expect(fake.started).toMatchObject([{ scope: "touched-files", mode: "steer", revision: 1, paths: ["app/a.py"] }]);
    fake.runs[1]!(completed([finding("complexity", "app/a.py", 0, 0, 8)]));
    await checked;
    expect(fake.finished).toMatchObject([{ status: "completed", failures: [] }]);
    expect(fake.finished[0]!.violations?.map(({ ruleId, path, mode }) => ({ ruleId, path, mode }))).toEqual([{ ruleId: "complexity", path: "app/a.py", mode: "steer" }]);
    expect(fake.steers).toHaveLength(1);
    expect(fake.steers[0]!.metadata).toMatchObject({ revision: 1, background: true, ruleIds: ["complexity"], scope: ["app/a.py"] });
  });

  it.each([
    { steer: "dropped", lines: [1] },
    { steer: "queued", lines: [] },
  ])("reports a line again at the file's next check only when its steer was $steer before reaching the agent", async ({ steer, lines }) => {
    const assert = rule("assert");
    const fake = checks([assert], "ai-output");
    await warmed(fake);
    onDisk("a.py", "x = 1\nassert y\n");
    const first = fake.check(1, written("a.py", "x = 1\nassert y\n", "x = 1\n"));
    await settled(() => expect(fake.runs).toHaveLength(2));
    fake.runs[1]!(completed([finding("assert", "a.py", 1, 6, 14)]));
    await first;
    if (steer === "dropped") fake.drops.drop(fake.steers[0]!.metadata);
    onDisk("a.py", "x = 1\nassert y\nz = 2\n");
    const next = fake.check(2, written("a.py", "x = 1\nassert y\nz = 2\n", "x = 1\nassert y\n"));
    await settled(() => expect(fake.runs).toHaveLength(3));
    fake.runs[2]!(completed([finding("assert", "a.py", 1, 6, 14)]));
    await next;
    expect(fake.finished[1]!.violations?.map(violation => violation.span?.startLine)).toEqual(lines);
  });

  // Another program's write above the finding, before the check runs again, moves its bytes and not its line's text,
  // and adds a finding of the same rule on the line it wrote. Its time is a minute on: a file's modified time can trail
  // the clock by a few milliseconds, which would put the write before the run that came first.
  it.each([
    { where: "where it was", views: undefined, others: [], line: 0, start: 0 },
    { where: "after another write moved it down a line", views: "c = C()\nc.hits += 1\nc.save()\n", others: [finding("models", "app/views.py", 0, 0, 7)], line: 1, start: 8 },
  ])("recovers a discarded finding the edit caused in another file $where, once and without another write", async ({ views, others, line, start }) => {
    const fake = checks([rule("models")]);
    onDisk("app/views.py", "c.hits += 1\nc.save()\n", new Date(Date.now() - 60_000));
    await warmed(fake);
    const path = "app/models.py";
    const text = "class C:\n    hits = IntegerField()\n";
    onDisk(path, text);
    const violations = [{ ruleId: "models", path: "app/views.py", span: { startLine: 0 } }];
    const delivery = vi.spyOn(fake.delivery, "requestSteer").mockImplementationOnce(async (_s, _d, _text, meta) => {
      fake.drops.drop(meta, 2);
      return "discarded";
    });
    const checked = fake.check(1, written(path, text));
    await settled(() => expect(fake.runs).toHaveLength(2));
    fake.runs[1]!(completed([finding("models", "app/views.py", 0, 0, 11)]));
    await checked;
    expect(fake.finished[0]!.violations).toMatchObject(violations);
    expect(delivery.mock.calls[0]![3]?.generatedEdit?.violations).toMatchObject(violations);
    if (views !== undefined) onDisk("app/views.py", views, new Date(Date.now() + 60_000));
    const found = completed([...others, finding("models", "app/views.py", line, start, start + 11)]);
    fake.edits.rulesChanged();
    await settled(() => expect(fake.runs).toHaveLength(3));
    fake.runs[2]!(found);
    await settled(() => expect(fake.steers.map(s => s.metadata)).toMatchObject([
      { revision: 2, scope: [path], generatedEdit: { violations: [{ ruleId: "models", path: "app/views.py", span: { startLine: line } }] } },
    ]));
    const next = fake.check(3, written(path, text));
    await settled(() => expect(fake.runs).toHaveLength(4));
    fake.runs[3]!(found);
    await next;
    expect(fake.steers).toHaveLength(1);
  });

  it("keeps just the live findings owed elsewhere when a new edit takes over and the session exits", async () => {
    const live = finding("models", "app/views.py", 0, 0, 8);
    const slots = new RrRunSlots(async () => completed([live, finding("models", "app/other.py", 0, 0, 8)]));
    const fake = checks([rule("models")], "touched-files", root, slots);
    onDisk("app/views.py", "c.save()\nd.save()\n", new Date(Date.now() - 60_000));
    await warmed(fake);
    const checked = fake.check(1, written("a.py", "x = 1\n"));
    await settled(() => expect(fake.runs).toHaveLength(2));
    fake.runs[1]!(completed([live, finding("models", "app/views.py", 1, 9, 17)]));
    await checked;
    fake.drops.drop(fake.steers.shift()!.metadata);
    const next = fake.check(2, written("a.py", "x = 2\n"));
    await settled(() => expect(fake.runs).toHaveLength(3));
    fake.runs[2]!({ status: "failed", message: "process exited" });
    await next;
    fake.fallback.fallBack(fake.handedOver);
    await settled(() => expect(fake.finished).toHaveLength(3));
    expect(fake.steers).toMatchObject([{ metadata: { revision: 2, scope: ["a.py"], generatedEdit: {
      violations: [{ ruleId: "models", path: "app/views.py", span: { startLine: 0 } }],
    } } }]);
  });

  it("retries a failed cross-file steer after its sources advanced to different revisions", async () => {
    const fake = checks([rule("models")]);
    onDisk("app/views.py", "c.save()\n", new Date(Date.now() - 60_000));
    await warmed(fake);
    const checked = fake.check(1, written("a.py", "x = 1\n"), written("b.py", "y = 2\n"));
    const found = completed([finding("models", "a.py", 0, 0, 5), finding("models", "app/views.py", 0, 0, 8)]);
    await settled(() => expect(fake.runs).toHaveLength(2));
    fake.runs[1]!(found);
    await checked;
    const first = fake.steers.shift()!.metadata!;
    fake.drops.drop({ ...first, scope: ["a.py"] }, 2);
    fake.drops.drop({ ...first, scope: ["b.py"] }, 3);
    const send = vi.spyOn(fake.delivery, "requestSteer");
    send.mockResolvedValueOnce("queued").mockRejectedValueOnce(new Error("send failed"));
    fake.edits.rulesChanged();
    await settled(() => expect(fake.runs).toHaveLength(3));
    fake.runs[2]!(found);
    const elsewhere = { violations: [{ ruleId: "models", path: "app/views.py", span: { startLine: 0 } }] };
    await settled(() => expect(send.mock.calls.map(call => call[3])).toMatchObject([
      { revision: 2, generatedEdit: { violations: [{ ruleId: "models", path: "a.py", span: { startLine: 0 } }] } },
      { revision: 3, generatedEdit: elsewhere },
    ]));
    fake.edits.turnEnded();
    await settled(() => expect(fake.runs).toHaveLength(4));
    fake.runs[3]!(found);
    await settled(() => expect(fake.steers.map(s => s.metadata)).toMatchObject([{
      revision: 3, generatedEdit: elsewhere,
    }]));
  });

  it("reports no finding of a rule just turned on in a file it did not write as one the edit caused", async () => {
    const rules = [rule("models")];
    const fake = checks(rules);
    onDisk("app/views.py", "c.hits += 1\nc.save()\n", new Date(Date.now() - 60_000));
    await warmed(fake);
    // A rule turned on: the rules load again with the edit, whose check shares the run of them that loading starts.
    rules.push(rule("views"));
    void fake.edits.warm();
    onDisk("app/models.py", "class C:\n    hits = 1\n");
    const checked = fake.check(1, written("app/models.py", "class C:\n    hits = 1\n"));
    await vi.waitFor(() => expect(fake.runs).toHaveLength(2));
    fake.runs[1]!(completed([finding("views", "app/views.py", 0, 0, 11)]));
    await checked;
    expect(fake.finished[0]!.violations).toEqual([]);
    expect(fake.steers).toEqual([]);
  });

  it("leaves another file's finding the run before had, and one in a file written since that run started", async () => {
    const models = rule("models");
    const fake = checks([models]);
    const past = new Date(Date.now() - 60_000);
    onDisk("app/kept.py", "x = 1\n", past);
    await warmed(fake, [finding("models", "app/kept.py", 0, 0, 5)]);
    // Written after that run started.
    onDisk("app/other.py", "y = 2\n", new Date(Date.now() + 60_000));
    onDisk("app/b.py", "z = 3\n");
    const checked = fake.check(1, written("app/b.py", "z = 3\n"));
    await vi.waitFor(() => expect(fake.runs).toHaveLength(2));
    fake.runs[1]!(completed([finding("models", "app/kept.py", 0, 0, 5), finding("models", "app/other.py", 0, 0, 5)]));
    await checked;
    expect(fake.finished[0]!.violations).toEqual([]);
    expect(fake.steers).toEqual([]);
  });

  it("leaves a finding in a file the run before did not read, though nothing wrote it since", async () => {
    const models = rule("models");
    const fake = checks([models]);
    // A file another program held from every read until now: its times are its write's, from before.
    onDisk("app/held.py", "x = 1\n", new Date(Date.now() - 60_000));
    await warmed(fake);
    onDisk("app/b.py", "z = 3\n");
    const checked = fake.check(1, written("app/b.py", "z = 3\n"));
    await vi.waitFor(() => expect(fake.runs).toHaveLength(2));
    fake.runs[1]!(completed([finding("models", "app/held.py", 0, 0, 5)], [...READ, "app/held.py"]));
    await checked;
    expect(fake.finished[0]!.violations).toEqual([]);
    expect(fake.steers).toEqual([]);
  });

  it.each([
    { names: "the rule's file", policy: "/packs/sample/rules/models.rerail", reported: ["views"] },
    { names: "no policy", policy: null, reported: [] },
  ])("leaves a finding elsewhere of a rule that failed in the run before, where the failure names $names", async ({ policy, reported }) => {
    const fake = checks([rule("models"), rule("views")]);
    onDisk("app/views.py", "c.hits += 1\nc.save()\n", new Date(Date.now() - 60_000));
    // The run before could not run `models` (past the engine's work budget, say), so it left no finding of it.
    await warmed(fake, [], [{ policy, message: "work budget exceeded" }]);
    onDisk("app/models.py", "class C:\n    hits = 1\n");
    const checked = fake.check(1, written("app/models.py", "class C:\n    hits = 1\n"));
    await vi.waitFor(() => expect(fake.runs).toHaveLength(2));
    fake.runs[1]!(completed([finding("models", "app/views.py", 0, 0, 11), finding("views", "app/views.py", 1, 12, 20)]));
    await checked;
    expect(fake.finished[0]!.violations?.map(violation => violation.ruleId)).toEqual(reported);
  });

  it("records a file the session could not read as a failure to read it, and runs nothing for it", async () => {
    const fake = checks([rule("assert")]);
    await warmed(fake);
    await fake.check(1, { path: "held.py", language: "python", readError: "EACCES: permission denied" });
    expect(fake.runs).toHaveLength(1);
    expect(fake.handedOver).toEqual([]);
    expect(fake.finished).toEqual([{ status: "failed", violations: [], failures: [{ clauseId: "source", code: "source-incomplete", message: "EACCES: permission denied", path: "held.py", stage: "read" }] }]);
  });

  it("in ai-output scope keeps only the edit's own lines, measured from the oldest edit no check reported", async () => {
    const assert = rule("assert");
    const fake = checks([assert], "ai-output");
    await warmed(fake);
    onDisk("a.py", "x = 1\nassert y\n");
    const first = fake.check(1, written("a.py", "x = 1\nassert y\n", "x = 1\n"));
    onDisk("a.py", "x = 1\nassert y\nassert z\n");
    const second = fake.check(2, written("a.py", "x = 1\nassert y\nassert z\n", "x = 1\nassert y\n"));
    // Both checks share the run after the warm one.
    await vi.waitFor(() => expect(fake.runs).toHaveLength(2));
    fake.runs[1]!(completed([finding("assert", "a.py", 0, 0, 5), finding("assert", "a.py", 1, 6, 14), finding("assert", "a.py", 2, 15, 23)]));
    await Promise.all([first, second]);
    expect(fake.finished.map(result => result.status)).toEqual(["superseded", "completed"]);
    expect(fake.finished[1]!.violations?.map(violation => violation.span?.startLine)).toEqual([1, 2]);
  });

  it("hands a file another writer changed to the runs after edits, before the run and after it", async () => {
    const assert = rule("assert");
    const fake = checks([assert], "ai-output");
    await warmed(fake);
    onDisk("a.py", "written by someone else\n");
    await fake.check(1, written("a.py", "x = 1\n", ""));
    expect(fake.handedOver.map(file => file.edit.path)).toEqual(["a.py"]);
    expect(fake.runs).toHaveLength(1);
    onDisk("b.py", "y = 1\n");
    const checked = fake.check(2, written("b.py", "y = 1\n", ""));
    await vi.waitFor(() => expect(fake.runs).toHaveLength(2));
    onDisk("b.py", "changed while the run read it\n");
    fake.runs[1]!(completed([finding("assert", "b.py", 0, 0, 5)]));
    await checked;
    expect(fake.handedOver.map(file => file.edit.path)).toEqual(["a.py", "b.py"]);
    expect(fake.steers).toEqual([]);
  });

  it("hands its files to the runs after edits when the session's process ends on its own, recording that its rules did not run", async () => {
    const assert = rule("assert");
    const fake = checks([assert]);
    await warmed(fake);
    onDisk("a.py", "x = 1\n");
    const checked = fake.check(1, written("a.py", "x = 1\n"));
    await vi.waitFor(() => expect(fake.runs).toHaveLength(2));
    fake.lose("the .rerail session process exited (SIGSEGV)");
    fake.runs[1]!({ status: "failed", message: "the .rerail session process exited (SIGSEGV)" });
    await checked;
    expect(fake.handedOver.map(file => file.edit.path)).toEqual(["a.py"]);
    expect(fake.finished).toMatchObject([{ status: "failed", violations: [], failures: [{ ruleId: "assert", code: "adapter-error" }] }]);
  });

  it("records a check killed at its deadline as not checked, a coverage gap of each rule with the run's own deadline, hands nothing to the runs after edits, and ends later checks at once", async () => {
    const assert = rule("assert");
    const fake = checks([assert]);
    await warmed(fake);
    onDisk("a.py", "x = 1\n");
    const checked = fake.check(1, written("a.py", "x = 1\n"));
    await vi.waitFor(() => expect(fake.runs).toHaveLength(2));
    fake.lose("the .rerail session process was stopped (deadline)");
    fake.runs[1]!({ status: "killed", reason: "deadline", wallMs: 300_000, peakRssBytes: 2, budgets: { ...BUDGETS, deadlineMs: 300_000 } });
    await checked;
    expect(fake.handedOver).toEqual([]);
    expect(fake.finished).toMatchObject([{
      status: "completed", violations: [],
      failures: [{ ruleId: "assert", code: "budget-exceeded", clauseId: "run", stage: "evaluate", message: expect.stringContaining("ran past its deadline of 300000 ms") }],
    }]);
    onDisk("b.py", "y = 1\n");
    await fake.check(2, written("b.py", "y = 1\n"));
    expect([fake.runs.length, fake.handedOver]).toEqual([2, []]);
    expect(fake.finished[1]).toMatchObject({
      status: "completed",
      failures: [{ ruleId: "assert", code: "budget-exceeded", message: expect.stringMatching(/^Not checked: Rerail turned these \.rerail rules off in every checkout of this repository at .* UTC, because a run of them over this checkout passed its deadline of 300000 ms\. They stay on in your settings\. To run them again, raise RERAIL_RR_DEADLINE_MS .* Or turn them off there\.$/u) }],
    });
  });

  it("runs the rules of a check killed at its deadline again after Try again, cold, and as before once that run completes", async () => {
    const assert = rule("assert");
    const fake = checks([assert]);
    await warmed(fake);
    onDisk("a.py", "x = 1\n");
    const checked = fake.check(1, written("a.py", "x = 1\n"));
    await vi.waitFor(() => expect(fake.runs).toHaveLength(2));
    fake.lose("the .rerail session process was stopped (deadline)");
    fake.runs[1]!({ status: "killed", reason: "deadline", wallMs: 300_000, peakRssBytes: 2, budgets: { ...BUDGETS, deadlineMs: 300_000 } });
    await checked;
    // After Try again, the next check starts the session again, cold.
    expect(clearBudgetStops(stop => stop.repository === repositoryOf(root))).toBe(1);
    fake.lose(undefined);
    onDisk("b.py", "y = 1\nassert y\n");
    const retried = fake.check(2, written("b.py", "y = 1\nassert y\n", "y = 1\n"));
    await vi.waitFor(() => expect(fake.runs).toHaveLength(3));
    // The killed child was closed, and the retry reads the checkout in a child of its own.
    expect(fake.children).toEqual({ started: 2, closed: 1 });
    fake.runs[2]!(completed([finding("assert", "b.py", 1, 6, 14)]));
    await retried;
    expect(fake.finished[1]).toMatchObject({ status: "completed", failures: [] });
    expect(fake.finished[1]!.violations?.map(violation => violation.span?.startLine)).toEqual([1]);
    // As after any cold run, a check with nothing changed measures it.
    await vi.waitFor(() => expect(fake.runs).toHaveLength(4));
    fake.runs[3]!(completed([finding("assert", "b.py", 1, 6, 14)]));
    // The rules run as before: the next check runs at once.
    onDisk("c.py", "z = 1\n");
    const next = fake.check(3, written("c.py", "z = 1\n"));
    await vi.waitFor(() => expect(fake.runs).toHaveLength(5));
    fake.runs[4]!(completed([finding("assert", "b.py", 1, 6, 14)]));
    await next;
    expect(fake.finished[2]).toMatchObject({ status: "completed", failures: [] });
  });

  it.each([
    { newer: false, lines: [1], revisions: [1] },
    { newer: true, lines: [1, 2], revisions: [2] },
  ])("steers the oldest unreported lines after the cross-file wait expires, with no other write or a newer one ($newer)", async ({ newer, lines, revisions }) => {
    const assert = rule("assert");
    const slots = new RrRunSlots();
    const fake = checks([assert], "ai-output", root, slots);
    await warmed(fake);
    // Another checkout's cold run holds the pool's turn past the check's wait, its run's deadline.
    vi.useFakeTimers();
    vi.stubEnv("RERAIL_RR_DEADLINE_MS", "50");
    const { promise: otherRun, resolve: endOtherRun } = Promise.withResolvers<void>();
    void slots.take(() => otherRun);
    try {
      onDisk("a.py", "x = 1\nassert y\n");
      const checked = fake.check(1, written("a.py", "x = 1\nassert y\n", "x = 1\n"));
      await vi.advanceTimersByTimeAsync(50);
      await checked;
      expect(fake.runs).toHaveLength(1);
      expect.soft(fake.finished).toMatchObject([{
        status: "completed", violations: [],
        failures: [{ ruleId: "assert", code: "budget-exceeded", message: expect.stringMatching(/^Not checked: the \.rerail run waited \d+ s for its turn behind 1 other \.rerail run and did not start: a run waits no longer than its deadline of 50 ms\.$/u) }],
      }]);
      const text = newer ? "x = 1\nassert y\nassert z\n" : "x = 1\nassert y\n";
      if (newer) {
        onDisk("a.py", text);
        void fake.check(2, written("a.py", text, "x = 1\nassert y\n"));
      }
      endOtherRun();
      await vi.advanceTimersByTimeAsync(0);
      const found = completed([finding("assert", "a.py", 0, 0, 5), finding("assert", "a.py", 1, 6, 14), finding("assert", "a.py", 2, 15, 23)].slice(0, lines.length + 1));
      fake.runs[1]!(found);
      await vi.advanceTimersByTimeAsync(0);
      // The retry and the newer write's check may share one run or take one each.
      fake.runs[2]?.(found);
      await vi.advanceTimersByTimeAsync(0);
      expect(fake.finished.at(-1)!.violations?.map(violation => violation.span?.startLine)).toEqual(lines);
      expect(fake.steers.map(s => s.metadata?.revision)).toEqual(revisions);
    } finally {
      endOtherRun();
      fake.edits.close();
      vi.useRealTimers();
      vi.unstubAllEnvs();
    }
  });

  it("records a check still waiting for its turn interrupted as the session's checks end, and nothing more once its turn comes", async () => {
    const slots = new RrRunSlots();
    const fake = checks([rule("assert")], "touched-files", root, slots);
    await warmed(fake);
    const { promise: otherRun, resolve: endOtherRun } = Promise.withResolvers<void>();
    void slots.take(() => otherRun);
    onDisk("a.py", "x = 1\n");
    const checked = fake.check(1, written("a.py", "x = 1\n"));
    await vi.waitFor(() => expect(fake.started).toHaveLength(1));
    // The daemon closes the audit store once the sessions' checks end: a record made after would fail.
    fake.edits.close();
    expect(fake.finished).toEqual([{ status: "interrupted" }]);
    endOtherRun();
    await vi.waitFor(() => expect(fake.runs).toHaveLength(2));
    fake.runs[1]!(completed([]));
    await checked;
    expect(fake.finished).toEqual([{ status: "interrupted" }]);
  });

  it("records a change no session made as the repository's, steers no one, and hands nothing to the runs after edits", async () => {
    const assert = rule("assert");
    const fake = checks([assert]);
    await warmed(fake);
    onDisk("shell.py", "assert x\n");
    onDisk("moved.py", "written by someone else\n");
    const checked = fake.edits.check([written("shell.py", "assert x\n"), written("moved.py", "y = 1\n", "")], 1, "ai-output", "log", "repository");
    await vi.waitFor(() => expect(fake.runs).toHaveLength(2));
    fake.runs[1]!(completed([finding("assert", "shell.py", 0, 0, 8)]));
    await checked;
    expect(fake.started).toMatchObject([{ owner: "repository", mode: "log", paths: ["shell.py"] }]);
    expect(fake.finished[0]!.violations?.map(violation => violation.path)).toEqual(["shell.py"]);
    expect(fake.steers).toEqual([]);
    expect(fake.handedOver).toEqual([]);
  });

  it("checks a change no session made again in the session, with no other write, when its run failed", async () => {
    const fake = checks([rule("assert")]);
    await warmed(fake);
    onDisk("shell.py", "assert x\n");
    const checked = fake.edits.check([written("shell.py", "assert x\n")], 1, "ai-output", "log", "repository");
    await settled(() => expect(fake.runs).toHaveLength(2));
    fake.runs[1]!({ status: "failed", message: "the .rerail session process exited (SIGSEGV)" });
    await checked;
    await settled(() => expect(fake.runs).toHaveLength(3));
    fake.runs[2]!(completed([finding("assert", "shell.py", 0, 0, 8)]));
    await settled(() => expect(fake.finished).toHaveLength(2));
    expect(fake.finished.map(result => [result.status, result.violations?.map(violation => violation.path)])).toEqual([["failed", []], ["completed", ["shell.py"]]]);
    expect(fake.handedOver).toEqual([]);
  });

  it.each(["session", "repository"] as const)("checks a %s edit with all its rules at the catalog's next reading of them, one having changed before its check", async owner => {
    const library = join(root, `reread-${owner}.rerail`);
    onDisk(`reread-${owner}.rerail`, "// as read\n");
    const read = () => ({ ...rule("assert"), files: [{ path: library, sha256: ruleFileSha256(library)! }] });
    const rules = [read(), rule("other")];
    const fake = checks(rules);
    await warmed(fake);
    onDisk(`reread-${owner}.rerail`, "// edited after the read\n");
    onDisk("a.py", "assert x\n");
    await fake.edits.check([written("a.py", "assert x\n")], 1, "touched-files", "steer", owner);
    expect(fake.runs).toHaveLength(1);
    expect(fake.finished).toMatchObject([{ status: "failed", violations: [], failures: [{ ruleId: "assert", code: "adapter-error" }] }]);
    rules[0] = read();
    fake.catalog.version = "reread";
    fake.edits.rulesChanged();
    await settled(() => expect(fake.runs).toHaveLength(2));
    fake.runs[1]!(completed([finding("assert", "a.py", 0, 0, 8)]));
    await settled(() => expect(fake.finished).toHaveLength(2));
    expect(fake.finished[1]).toMatchObject({ status: "completed", failures: [] });
    expect(fake.finished[1]!.violations?.map(violation => violation.path)).toEqual(["a.py"]);
  });

  it("does not let a repository-owner check supersede an in-flight session check or clear its preimage", async () => {
    const assert = rule("assert");
    const fake = checks([assert]);
    await warmed(fake);
    onDisk("a.py", "assert x\n");
    const sessionCheck = fake.check(1, written("a.py", "assert x\n", ""));
    await vi.waitFor(() => expect(fake.runs).toHaveLength(2));
    // An overlapping external/repository check for the same path arrives before the session check settles.
    const repoCheck = fake.edits.check([written("a.py", "assert x\n", "assert x\n")], 2, "ai-output", "log", "repository");
    fake.runs[1]!(completed([finding("assert", "a.py", 0, 0, 8)]));
    await sessionCheck;
    await vi.waitFor(() => expect(fake.runs).toHaveLength(3));
    fake.runs[2]!(completed([finding("assert", "a.py", 0, 0, 8)]));
    await repoCheck;
    expect(fake.finished[0]).toMatchObject({ status: "completed" });
    expect(fake.finished[0]!.violations?.map(violation => violation.path)).toEqual(["a.py"]);
    expect(fake.steers).toHaveLength(1);
  });

  it("drops a waited session preimage when a repository edit changes file content so external lines are not attributed to the session", async () => {
    const assert = rule("assert");
    const slots = new RrRunSlots();
    const fake = checks([assert], "ai-output", root, slots);
    await warmed(fake);
    vi.stubEnv("RERAIL_RR_DEADLINE_MS", "50");
    const { promise: otherRun, resolve: endOtherRun } = Promise.withResolvers<void>();
    void slots.take(() => otherRun);
    try {
      onDisk("a.py", "x = 1\n");
      await fake.check(1, written("a.py", "x = 1\n", ""));
      expect(fake.finished[0]).toMatchObject({ status: "completed", violations: [] });
      endOtherRun();
      // External write introduces a violating line after the session check ended `waited`.
      onDisk("a.py", "x = 1\nassert external\n");
      const repoCheck = fake.edits.check([written("a.py", "x = 1\nassert external\n", "x = 1\n")], 2, "ai-output", "log", "repository");
      await vi.waitFor(() => expect(fake.runs).toHaveLength(2));
      fake.runs[1]!(completed([finding("assert", "a.py", 1, 6, 21)]));
      await repoCheck;
      // Next session edit appends a clean line; the external `assert external` line must not be attributed to the session.
      onDisk("a.py", "x = 1\nassert external\ny = 2\n");
      const next = fake.check(3, written("a.py", "x = 1\nassert external\ny = 2\n", "x = 1\nassert external\n"));
      await vi.waitFor(() => expect(fake.runs).toHaveLength(3));
      fake.runs[2]!(completed([finding("assert", "a.py", 1, 6, 21)]));
      await next;
      // The waited check and the repository's are each checked again in an audit of its own: the next edit's ends last.
      expect(fake.finished.at(-1)).toMatchObject({ status: "completed", violations: [] });
      expect(fake.steers).toEqual([]);
    } finally {
      vi.unstubAllEnvs();
    }
  });

  it("reports a superseded session edit's line and none of another program's when a later session edit takes it over", async () => {
    const assert = rule("assert");
    const fake = checks([assert], "ai-output");
    await warmed(fake);
    onDisk("a.py", "assert s1\n");
    const first = fake.check(1, written("a.py", "assert s1\n", ""));
    await vi.waitFor(() => expect(fake.runs).toHaveLength(2));
    // External write modifies a.py while S1 is still running; its check audits the external state, and S1's base is
    // projected onto it: S1's `assert s1` stays the session's, the external `assert ext` is not.
    onDisk("a.py", "assert s1\nassert ext\n");
    const repo = fake.edits.check([written("a.py", "assert s1\nassert ext\n", "assert s1\n")], 2, "ai-output", "log", "repository");
    // S3 arrives before S1 settles, superseding S1; S3 owns S1's unreported line.
    onDisk("a.py", "assert s1\nassert ext\ny = 2\n");
    const third = fake.check(3, written("a.py", "assert s1\nassert ext\ny = 2\n", "assert s1\nassert ext\n"));
    fake.runs[1]!(completed([finding("assert", "a.py", 0, 0, 9)]));
    await first;
    await vi.waitFor(() => expect(fake.runs).toHaveLength(3));
    fake.runs[2]!(completed([finding("assert", "a.py", 0, 0, 9), finding("assert", "a.py", 1, 10, 20)]));
    await Promise.all([repo, third]);
    expect(fake.finished[0]).toMatchObject({ status: "superseded", violations: [] });
    expect(fake.finished[2]).toMatchObject({ status: "completed", violations: [{ path: "a.py", span: { startLine: 0 } }] });
    expect(fake.steers.map(s => [s.metadata?.revision, s.metadata?.generatedEdit?.violations.map(v => v.span?.startLine)])).toEqual([[3, [0]]]);
  });

  it.each(["repository", "session"] as const)("retries a failed send at turn end after a %s log check and again if the runtime drops the steer", async owner => {
    const fake = checks([rule("assert")]);
    await warmed(fake);
    onDisk("a.py", "assert a\n");
    // The steer's send fails: the check waits for the turn's end to run and steer again.
    vi.spyOn(fake.delivery, "requestSteer").mockRejectedValueOnce(new Error("send failed"));
    const checked = fake.check(1, written("a.py", "assert a\n", ""));
    await settled(() => expect(fake.runs).toHaveLength(2));
    fake.runs[1]!(completed([finding("assert", "a.py", 0, 0, 8)]));
    await checked;
    onDisk("a.py", "assert a\nassert b\n");
    const repository = fake.edits.check([written("a.py", "assert a\nassert b\n", "assert a\n")], 2, "touched-files", "log", owner);
    const found = completed([finding("assert", "a.py", 0, 0, 8), finding("assert", "a.py", 1, 9, 17)]);
    await settled(() => expect(fake.runs).toHaveLength(3));
    fake.runs[2]!(found);
    await repository;
    fake.edits.turnEnded();
    await settled(() => expect(fake.runs).toHaveLength(4));
    fake.runs[3]!(found);
    const lines = { violations: [{ path: "a.py", span: { startLine: 0 } }, { path: "a.py", span: { startLine: 1 } }] };
    await settled(() => expect(fake.steers.map(s => s.metadata)).toMatchObject([{ revision: 1, scope: ["a.py"], generatedEdit: lines }]));
    // The runtime drops that steer: the next turn's end checks the file again and steers at its revision now.
    fake.drops.drop(fake.steers[0]!.metadata);
    fake.edits.turnEnded();
    await settled(() => expect(fake.runs).toHaveLength(5));
    fake.runs[4]!(found);
    await settled(() => expect(fake.steers[1]?.metadata).toMatchObject({ revision: 2, scope: ["a.py"], generatedEdit: lines }));
  });

  // The session writes `assert y` on line 1, which steers; another program appends `assert ext` on line 2, which
  // reaches the checks as a change of their own or only as the file's new revision, as another agent's write does. The
  // session's steer was not sent, or the runtime dropped it as that change moved the file on. Each run finds both lines.
  const writeAgain = (fake: ReturnType<typeof checks>) => {
    onDisk("a.py", "x = 1\nassert y\nassert ext\ny = 2\n");
    void fake.check(3, written("a.py", "x = 1\nassert y\nassert ext\ny = 2\n", "x = 1\nassert y\nassert ext\n"));
  };
  it.each([
    { steer: "dropped", told: "a change", recovery: "writes the file again", next: writeAgain, steered: [[1], [1]] },
    { steer: "dropped", told: "a change", recovery: "ends its turn", next: (fake: ReturnType<typeof checks>) => fake.edits.turnEnded(), steered: [[1], [1]] },
    { steer: "not sent", told: "a change", recovery: "writes the file again", next: writeAgain, steered: [[1]] },
    { steer: "dropped", told: "a new revision", recovery: "writes the file again", next: writeAgain, steered: [[1], [1]] },
  ])("steers the session's surviving line and none of another program's, told as $told, when the session $recovery after its steer was $steer", async ({ steer, told, next, steered }) => {
    const fake = checks([rule("assert")], "ai-output");
    await warmed(fake);
    onDisk("a.py", "x = 1\nassert y\n");
    if (steer === "not sent") vi.spyOn(fake.delivery, "requestSteer").mockRejectedValueOnce(new Error("send failed"));
    const first = fake.check(1, written("a.py", "x = 1\nassert y\n", "x = 1\n"));
    await settled(() => expect(fake.runs).toHaveLength(2));
    fake.runs[1]!(completed([finding("assert", "a.py", 1, 6, 14)]));
    await first;
    onDisk("a.py", "x = 1\nassert y\nassert ext\n");
    const found = completed([finding("assert", "a.py", 1, 6, 14), finding("assert", "a.py", 2, 15, 25)]);
    if (told === "a change") {
      const repository = fake.edits.check([written("a.py", "x = 1\nassert y\nassert ext\n", "x = 1\nassert y\n")], 2, "ai-output", "log", "repository");
      await settled(() => expect(fake.runs).toHaveLength(3));
      fake.runs[2]!(found);
      await repository;
    }
    if (steer === "dropped") fake.drops.drop(fake.steers[0]!.metadata);
    const ran = fake.runs.length;
    next(fake);
    await settled(() => expect(fake.runs).toHaveLength(ran + 1));
    fake.runs[ran]!(found);
    const lines = () => fake.steers.map(sent => sent.metadata?.generatedEdit?.violations.map(violation => violation.span?.startLine));
    await settled(() => expect(lines()).toEqual(steered));
  });

  it("reports nothing once the session's checks end", async () => {
    const assert = rule("assert");
    const fake = checks([assert]);
    await warmed(fake);
    onDisk("a.py", "x = 1\n");
    const checked = fake.check(1, written("a.py", "x = 1\n"));
    await vi.waitFor(() => expect(fake.runs).toHaveLength(2));
    fake.edits.close();
    fake.runs[1]!(completed([finding("assert", "a.py", 0, 0, 5)]));
    await checked;
    expect(fake.finished).toEqual([{ status: "interrupted" }]);
    expect(fake.steers).toEqual([]);
  });

  it("ends a check of a checkout removed while it waited for the pool's turn interrupted, starting no child and letting the session's go", async () => {
    const worktree = join(root, "worktree-b");
    mkdirSync(worktree);
    const slots = new RrRunSlots();
    const fake = checks([rule("assert")], "touched-files", worktree, slots);
    await warmed(fake);
    expect(fake.children).toEqual({ started: 1, closed: 0 });
    // Another checkout's run holds the pool's turn.
    const { promise: otherRun, resolve: endOtherRun } = Promise.withResolvers<void>();
    void slots.take(() => otherRun);
    writeFileSync(join(worktree, "a.py"), "x = 1\n");
    const checked = fake.check(1, written("a.py", "x = 1\n"));
    await removeFolder(worktree);
    endOtherRun();
    await checked;
    expect(fake.runs).toHaveLength(1);
    expect(fake.children).toEqual({ started: 1, closed: 1 });
    expect(fake.finished).toEqual([{
      status: "interrupted", violations: [],
      failures: [{ clauseId: "source", code: "source-incomplete", stage: "read", message: `The checkout ${worktree} was removed before its .rerail rules could check it: nothing was checked.` }],
    }]);
    expect(fake.handedOver).toEqual([]);
    expect(fake.steers).toEqual([]);
  });

  it("recovers a discarded steer without another write in the resident session", async () => {
    const fake = checks([rule("rr-sample-assert")]);
    vi.spyOn(fake.delivery, "requestSteer").mockImplementationOnce(async (_s, _d, _text, meta) => {
      fake.drops.drop(meta, 2);
      return "discarded";
    });
    try {
      await warmed(fake);
      onDisk("a.py", "assert a\n");
      const found = completed([finding("rr-sample-assert", "a.py", 0, 0, 8)]);
      const checking = fake.check(1, written("a.py", "assert a\n", ""));
      await settled(() => expect(fake.runs).toHaveLength(2));
      fake.runs[1]!(found);
      await checking;
      fake.edits.rulesChanged();
      await settled(() => expect(fake.runs).toHaveLength(3));
      fake.runs[2]!(found);
      await settled(() => expect(fake.steers.map(s => s.metadata)).toMatchObject([{ revision: 2, scope: ["a.py"] }]));
    } finally { fake.edits.close(); }
  });

  it("ends cleanly without a bogus failed audit or stuck hold when all cross-file rules are turned off", async () => {
    const rules: RerailRuleEntry[] = [rule("rr-sample-assert", [{ folder: "", mode: null }])];
    const fake = checks(rules, "ai-output");
    try {
      onDisk("a.py", "assert a\n");
      await fake.edits.check([written("a.py", "assert a\n", "")], 1, "ai-output", "steer");
      expect(fake.finished).toEqual([]);
      expect(fake.runs).toEqual([]);
      // Turning rules back on and appending clean line 2 must not report line 1 or rerun the earlier edit.
      rules[0] = rule("rr-sample-assert", [{ folder: "", mode: "steer" }]);
      fake.catalog.version = "v2";
      fake.edits.rulesChanged();
      expect(fake.runs).toEqual([]);
      onDisk("a.py", "assert a\ny = 1\n");
      const checking = fake.edits.check([written("a.py", "assert a\ny = 1\n", "assert a\n")], 2, "ai-output", "steer");
      await settled(() => expect(fake.runs).toHaveLength(1));
      fake.runs[0]!(completed([finding("rr-sample-assert", "a.py", 0, 0, 8)]));
      await checking;
      expect(fake.finished).toMatchObject([{ status: "completed", violations: [] }]);
    } finally {
      fake.edits.close();
    }
  });

  it.each(["session.check rejects", "rule lookup throws"])("records failure and retries when %s unexpectedly", async cause => {
    const assert = rule("rr-sample-assert");
    const fake = checks([assert], "touched-files");
    const error = new Error("check unavailable");
    const spy = cause === "session.check rejects"
      ? vi.spyOn(CheckoutRrSession.prototype, "check").mockRejectedValueOnce(error)
      : vi.spyOn(fake.catalog, "read").mockImplementationOnce(() => { throw error; });
    try {
      onDisk("a.py", "assert a\n");
      const checking = fake.check(1, written("a.py", "assert a\n", ""));
      expect(await checking.catch((error: unknown) => error)).toBeUndefined();
      await settled(() => expect(fake.runs).toHaveLength(1));
      expect(fake.finished[0]).toMatchObject({ status: "failed", failures: [{ code: "adapter-error", message: "The .rerail check failed unexpectedly: check unavailable" }] });
      fake.runs[0]!(completed([finding("rr-sample-assert", "a.py", 0, 0, 8)]));
      await settled(() => expect(fake.steers).toHaveLength(1));
      const violations = [{ ruleId: "rr-sample-assert", path: "a.py", span: { startLine: 0 } }];
      expect(fake.finished[1]).toMatchObject({ status: "completed", violations });
      expect(fake.steers[0]!.metadata?.generatedEdit?.violations).toMatchObject(violations);
    } finally {
      spy.mockRestore();
      fake.edits.close();
    }
  });
});
