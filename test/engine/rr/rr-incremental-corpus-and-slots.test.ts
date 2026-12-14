import { mkdirSync, mkdtempSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterAll, describe, expect, it, vi } from "vitest";
import type { AuditRecorder } from "../../../src/engine/audit/audit.js";
import type { CodeRuleEdit } from "../../../src/engine/code-rule/code-rule.js";
import type { RerailRuleEntry } from "../../../src/engine/code-rule/code-rule-dsl-catalog.js";
import { CheckoutRrSession, type ResidentRrSession } from "../../../src/engine/rr/rr-checkout-session.js";
import { RerailEditChecks } from "../../../src/engine/rr/rr-edit-checks.js";
import { PoolMemory, RrRunSlots } from "../../../src/engine/rr/rr-run-slots.js";
import type { RrRunOutcome } from "../../../src/engine/rr/rr-runner.js";
import type { RrSessionRun } from "../../../src/engine/rr/rr-session.js";
import { removeFolder } from "../../support/platform/remove-folder.js";

const root = realpathSync(mkdtempSync(join(tmpdir(), "rr-inc-slots-")));

afterAll(async () => {
  await removeFolder(root);
});

interface RecordedRun {
  readonly root: string;
  readonly run: RrSessionRun;
  readonly finish: (outcome?: RrRunOutcome) => void;
}

const COMPLETED: RrRunOutcome = {
  status: "completed",
  findings: [],
  failures: [],
  files: 10,
  wallMs: 5,
  peakRssBytes: 1024,
  paths: ["src/a.ts", "src/b.ts", "src/c.ts"],
};

function makeRule(id: string): RerailRuleEntry {
  return {
    id,
    documents: [{ path: `/packs/sample/rules/${id}.rerail`, scope: { include: ["**/*.ts"], exclude: [], text: [] }, language: "typescript" }],
    placement: [{ folder: "", mode: "steer" }],
    files: [],
    config: null,
    provenance: {
      ruleId: id,
      revision: 1,
      payloadHash: `hash-${id}`,
      source: { kind: "pack", id: "sample", packId: "sample" },
      repositoryKey: "repository",
      checkoutPath: root,
      placement: [],
    },
  };
}

function writeCheckoutFile(rel: string, text: string): void {
  const full = join(root, rel);
  mkdirSync(dirname(full), { recursive: true });
  writeFileSync(full, text);
}

function createHarness(rules: readonly RerailRuleEntry[]) {
  const runs: RecordedRun[] = [];
  let lost: string | undefined;
  const resident: ResidentRrSession = {
    get lost() {
      return lost;
    },
    run: (runRoot, run) => {
      const { promise, resolve } = Promise.withResolvers<RrRunOutcome>();
      runs.push({ root: runRoot, run, finish: (outcome = COMPLETED) => resolve(outcome) });
      return promise;
    },
    forget: () => undefined,
    close: async () => undefined,
  };
  const slots = new RrRunSlots();
  const session = new CheckoutRrSession(root, () => resident, slots);
  session.hold();
  const audits: AuditRecorder = {
    start: () => "audit-1",
    finish: () => undefined,
    progress: () => undefined,
    interrupt: () => undefined,
  };
  const edits = new RerailEditChecks({
    sessionId: "s1",
    workspaceRoot: root,
    rules: () => rules,
    catalogRevision: () => "rev-1",
    audits,
    steerTarget: {
      sessionId: "s1",
      delivery: { requestSteer: async () => undefined },
      workspaceRoot: root,
      presentPath: p => p,
      steerShell: undefined,
    },
    nestedCheckouts: () => [],
    session,
    fallBack: () => undefined,
  });
  return { runs, session, edits, lose: (why: string) => { lost = why; } };
}

async function waitForRuns(runs: readonly RecordedRun[], count: number): Promise<void> {
  await vi.waitFor(() => expect(runs).toHaveLength(count));
}

async function flushMicrotasks(count = 10): Promise<void> {
  for (let i = 0; i < count; i += 1) await Promise.resolve();
}

describe("incremental changedFiles propagation and coalescing", () => {
  it("omits changedFiles on cold warm, sends [] on measure, sends edited paths on warm checks, and coalesces queued edits", async () => {
    const h = createHarness([makeRule("cross-a")]);
    writeCheckoutFile("src/a.ts", "export const a = 1;\n");
    writeCheckoutFile("src/b.ts", "export const b = 2;\n");
    writeCheckoutFile("src/c.ts", "export const c = 3;\n");

    // 1. Cold warm omits changedFiles; its measuring follow-up sends [].
    const warmed = h.edits.warm();
    await waitForRuns(h.runs, 1);
    expect(h.runs[0]!.run.changedFiles).toBeUndefined();
    h.runs[0]!.finish();
    await waitForRuns(h.runs, 2);
    expect(h.runs[1]!.run.changedFiles).toEqual([]);
    h.runs[1]!.finish();
    await warmed;

    // 2. Warm single-file edit sends that exact path.
    const editA: CodeRuleEdit = { path: "src/a.ts", language: "typescript", generatedText: "export const a = 1;\n" };
    const checkA = h.edits.check([editA], 1, "touched-files", "steer");
    await waitForRuns(h.runs, 3);
    expect(h.runs[2]!.run.changedFiles).toEqual(["src/a.ts"]);

    // 3. Two queued edits while run 3 is active coalesce into one run carrying both paths.
    const editB: CodeRuleEdit = { path: "src/b.ts", language: "typescript", generatedText: "export const b = 2;\n" };
    const editC: CodeRuleEdit = { path: "src/c.ts", language: "typescript", generatedText: "export const c = 3;\n" };
    const checkB = h.edits.check([editB], 2, "touched-files", "steer");
    const checkC = h.edits.check([editC], 3, "touched-files", "steer");
    h.runs[2]!.finish();
    await checkA;
    await waitForRuns(h.runs, 4);
    expect([...(h.runs[3]!.run.changedFiles ?? [])].sort()).toEqual(["src/b.ts", "src/c.ts"]);
    h.runs[3]!.finish();
    await Promise.all([checkB, checkC]);

    // 4. Unscoped dirty paths noted on the session are carried into the next warm run and cleared.
    h.session.noteChanged([".gitignore"]);
    const checkA2 = h.edits.check([editA], 4, "touched-files", "steer");
    await waitForRuns(h.runs, 5);
    expect([...(h.runs[4]!.run.changedFiles ?? [])].sort()).toEqual([".gitignore", "src/a.ts"]);
    h.runs[4]!.finish();
    await checkA2;

    // 5. Next warm check no longer carries the already-flushed dirty path.
    const checkA3 = h.edits.check([editA], 5, "touched-files", "steer");
    await waitForRuns(h.runs, 6);
    expect(h.runs[5]!.run.changedFiles).toEqual(["src/a.ts"]);
    h.runs[5]!.finish();
    await checkA3;

    // 6. If any file in the batch fails asWritten (disk modified externally), changedFiles is omitted.
    const editAAi: CodeRuleEdit = { path: "src/a.ts", language: "typescript", previousText: "", generatedText: "export const a = 1;\n" };
    const staleB: CodeRuleEdit = { path: "src/b.ts", language: "typescript", previousText: "", generatedText: "export const b = 999;\n" };
    const checkMixed = h.edits.check([editAAi, staleB], 6, "ai-output", "steer");
    await waitForRuns(h.runs, 7);
    expect(h.runs[6]!.run.changedFiles).toBeUndefined();
    h.runs[6]!.finish();
    await checkMixed;

    // 7. Coalescing a queued incremental check with an explicit full check yields a full run.
    const checkBusy = h.edits.check([editA], 7, "touched-files", "steer");
    await waitForRuns(h.runs, 8);
    const queuedInc = h.edits.check([editB], 8, "touched-files", "steer");
    const queuedFull = h.session.check({ policies: ["/packs/sample/rules/cross-a.rerail"], options: {}, fingerprints: {} });
    h.runs[7]!.finish();
    await checkBusy;
    await waitForRuns(h.runs, 9);
    expect(h.runs[8]!.run.changedFiles).toBeUndefined();
    h.runs[8]!.finish();
    await Promise.all([queuedInc, queuedFull]);

    await h.session.release();
  });

  it("omits changedFiles when a session restarts cold after a failure", async () => {
    const h = createHarness([makeRule("cross-b")]);
    writeCheckoutFile("src/a.ts", "export const a = 1;\n");
    const warmed = h.edits.warm();
    await waitForRuns(h.runs, 1);
    h.runs[0]!.finish();
    await waitForRuns(h.runs, 2);
    h.runs[1]!.finish();
    await warmed;

    // Force a failure that loses the child, then warm/check again: restart must run cold (full).
    const editA: CodeRuleEdit = { path: "src/a.ts", language: "typescript", generatedText: "export const a = 1;\n" };
    const failed = h.edits.check([editA], 1, "touched-files", "steer");
    await waitForRuns(h.runs, 3);
    h.runs[2]!.finish({ status: "failed", message: "child crashed" });
    await failed;

    const restart = h.edits.check([editA], 2, "touched-files", "steer");
    await waitForRuns(h.runs, 4);
    expect(h.runs[3]!.run.changedFiles).toBeUndefined();
    h.runs[3]!.finish();
    await restart;
    await waitForRuns(h.runs, 5);
    h.runs[4]!.finish();
    await h.session.release();
  });
});

describe("RrRunSlots bounded concurrency", () => {
  it("runs up to maxConcurrent turns in parallel while keeping check priority and serial default", async () => {
    // Default maxConcurrent = 1 preserves serial behavior.
    const serial = new RrRunSlots();
    expect(serial.maxConcurrent).toBe(1);
    const s1 = Promise.withResolvers<string>();
    const s2 = Promise.withResolvers<string>();
    const order: string[] = [];
    const p1 = serial.take(async () => {
      order.push("s1");
      return await s1.promise;
    });
    const p2 = serial.take(async () => {
      order.push("s2");
      return await s2.promise;
    });
    await flushMicrotasks();
    expect(order).toEqual(["s1"]);
    expect(serial.pending).toBe(2);
    s1.resolve("a");
    await p1;
    await flushMicrotasks();
    expect(order).toEqual(["s1", "s2"]);
    s2.resolve("b");
    await p2;

    // maxConcurrent = 2 runs two turns at once, queues the third, and schedules checks before runs.
    const pool = new RrRunSlots(undefined, new PoolMemory(), 2);
    expect(pool.maxConcurrent).toBe(2);
    const a = Promise.withResolvers<string>();
    const b = Promise.withResolvers<string>();
    const c = Promise.withResolvers<string>();
    const d = Promise.withResolvers<string>();
    const started: string[] = [];

    const pa = pool.take(async () => { started.push("a"); return await a.promise; }, { priority: "run" });
    await flushMicrotasks();
    expect(pool.ahead("check")).toBe(0);
    const pb = pool.take(async () => { started.push("b"); return await b.promise; }, { priority: "run" });
    await flushMicrotasks();
    expect(started).toEqual(["a", "b"]);
    expect(pool.pending).toBe(2);
    expect(pool.ahead("check")).toBe(1);

    const pc = pool.take(async () => { started.push("c-run"); return await c.promise; }, { priority: "run" });
    const pd = pool.take(async () => { started.push("d-check"); return await d.promise; }, { priority: "check" });
    await flushMicrotasks();
    expect(started).toEqual(["a", "b"]);
    expect(pool.pending).toBe(4);
    expect(pool.ahead("check")).toBe(2);
    expect(pool.ahead("run")).toBe(3);

    a.resolve("a");
    await pa;
    await flushMicrotasks();
    expect(started).toEqual(["a", "b", "d-check"]);

    b.resolve("b");
    await pb;
    await flushMicrotasks();
    expect(started).toEqual(["a", "b", "d-check", "c-run"]);

    c.resolve("c");
    d.resolve("d");
    expect(await Promise.all([pc, pd])).toEqual(["c", "d"]);
    expect(pool.pending).toBe(0);
  });
});
