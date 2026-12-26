import { realpath, writeFile } from "node:fs/promises";
import type * as TimersPromises from "node:timers/promises";
import { join } from "node:path";
import { describe, expect, it, vi } from "vitest";
import type { AdapterDelivery } from "../../../src/engine/adapter-contract.js";
import { NativeCodeRuleEnforcer } from "../../../src/engine/code-rule/code-rule-enforcer.js";
import { SqliteAuditStore } from "../../../src/engine/audit/audit-store.js";
import { codeRuleSchema } from "../../../src/engine/code-rule/code-rule-schema.js";
import type { SteerMetadata } from "../../../src/engine/code-rule/code-rule.js";
import { loadNativeBinding } from "../../../src/engine/native/native.js";
import { RerailRuntime } from "../../../src/runtime/index.js";
import { temporaryDirectories, testEmbedder } from "../../support/hook-events.js";
import { testCodeRuleCatalog } from "../../support/repository-rules.js";
import { droppedSteers, editSteer } from "../../support/steers.js";

/** Holds the enforcer's evaluation pump, which starts on a `setImmediate` yield, while `held` is set. */
const pump = vi.hoisted(() => ({ held: undefined as PromiseWithResolvers<void> | undefined }));
vi.mock("node:timers/promises", async importOriginal => {
  const actual = await importOriginal<typeof TimersPromises>();
  return {
    ...actual,
    setImmediate: async (...args: Parameters<typeof actual.setImmediate>) => {
      if (pump.held !== undefined) await pump.held.promise;
      return actual.setImmediate(...args);
    },
  };
});

const temporaryDirectory = temporaryDirectories("rerail-ai-output-redelivery-");

function needleCatalog() {
  return testCodeRuleCatalog([codeRuleSchema.parse({
    format: "rerail.policy/v1", id: "test:needle", revision: 1, mode: "steer",
    scope: { include: ["**/*.py"], exclude: [] },
    clauses: [{
      id: "needle",
      violation: { code: "NEEDLE", anchor: "witness.span", message: "No needle" },
      forbid: { regex: { pattern: "NEEDLE", source: "file.content" } },
    }],
  })]);
}

it.each([
  { loss: "evaluation threw", revision: 1, scope: "ai-output", line: 0 },
  { loss: "queued steer was dropped", revision: 2, scope: "touched-files", line: 1 },
  { loss: "append failed after dropping the first steer", revision: 2, scope: "ai-output", line: 0 },
] as const)("steers the edit once without another write when its $loss", async ({ loss, revision, scope, line }) => {
  const root = await realpath(await temporaryDirectory());
  const generatedText = "a = NEEDLE\n";
  await writeFile(join(root, "a.py"), generatedText);
  const drops = droppedSteers();
  const queued: SteerMetadata[] = [];
  const enforcer = new NativeCodeRuleEnforcer(needleCatalog(), {
    workspaceRoot: root, scope, mode: "steer",
    steerDelivery: { ...drops, requestSteer: async (_session, _delivery, _content, metadata) => { queued.push(metadata!); } },
  });
  try {
    await enforcer.openWorkspace("retry");
    const failOnce = () => vi.spyOn(loadNativeBinding().CodeRuleDslWorkspace.prototype, "tryApply").mockImplementationOnce(() => { throw new Error("evaluation failed"); });
    if (loss === "evaluation threw") failOnce();
    await enforcer.auditGeneratedEdits("retry", {
      revision: 1, checkpoints: ["edit"], edits: [{ path: "a.py", language: "python", previousText: "a = 1\n", generatedText }],
    });
    await enforcer.settleGeneratedEdits();
    if (loss === "queued steer was dropped") {
      // Another session fixes the first line and introduces a different finding. Only the revision reaches this session.
      await writeFile(join(root, "a.py"), "a = 1\nb = NEEDLE\n");
      drops.drop(queued.shift(), revision);
    }
    if (loss === "append failed after dropping the first steer") {
      const appended = generatedText + "b = 2\n";
      await writeFile(join(root, "a.py"), appended);
      drops.drop(queued.shift(), revision);
      failOnce();
      await enforcer.auditGeneratedEdits("retry", {
        revision, checkpoints: ["edit"], edits: [{ path: "a.py", language: "python", previousText: generatedText, generatedText: appended }],
      });
      await enforcer.settleGeneratedEdits();
    }
    expect(queued).toEqual([]);

    if (loss === "evaluation threw") enforcer.turnEnded();
    else enforcer.refreshCodeRules();
    await enforcer.settleGeneratedEdits();
    expect(queued).toMatchObject([{ revision, generatedEdit: { trigger: { kind: "edit" }, violations: [
      { ruleId: "test:needle", path: "a.py", span: { startLine: line, startColumn: 4 } },
    ] } }]);
    enforcer.refreshCodeRules();
    enforcer.turnEnded();
    await enforcer.settleGeneratedEdits();
    expect(queued).toHaveLength(1);
  } finally {
    vi.restoreAllMocks();
    await enforcer.close();
  }
});

it("checks an edit whose check always throws once more at the next event, then only at the turn's end", async () => {
  const root = await realpath(await temporaryDirectory());
  const generatedText = "a = NEEDLE\n";
  await writeFile(join(root, "a.py"), generatedText);
  const ended: string[] = [];
  const enforcer = new NativeCodeRuleEnforcer(needleCatalog(), {
    workspaceRoot: root, scope: "ai-output", mode: "steer",
    audits: { start: input => input.paths.join(","), finish(id, result) { ended.push(`${id} ${result.status}`); }, progress() {}, interrupt() {} },
    steerDelivery: { requestSteer: async () => {} },
  });
  try {
    await enforcer.openWorkspace("throws");
    vi.spyOn(loadNativeBinding().CodeRuleDslWorkspace.prototype, "tryApply").mockImplementation(() => { throw new Error("evaluation failed"); });
    await enforcer.auditGeneratedEdits("throws", {
      revision: 1, checkpoints: ["edit"], edits: [{ path: "a.py", language: "python", previousText: "a = 1\n", generatedText }],
    });
    await enforcer.settleGeneratedEdits();
    for (let event = 0; event < 3; event += 1) {
      enforcer.refreshCodeRules();
      await enforcer.settleGeneratedEdits();
    }
    enforcer.turnEnded();
    await enforcer.settleGeneratedEdits();
    expect(ended).toEqual(["a.py failed", "a.py failed", "a.py failed"]);
  } finally {
    vi.restoreAllMocks();
    await enforcer.close();
  }
});

it("lists an event's failed look for what the checks owe under its own name, until a later look succeeds", async () => {
  const root = await realpath(await temporaryDirectory());
  await writeFile(join(root, "a.py"), "a = NEEDLE\n");
  let refused = false;
  const enforcer = new NativeCodeRuleEnforcer(needleCatalog(), {
    workspaceRoot: root, scope: "ai-output", mode: "steer",
    steerDelivery: {
      sourceRevision: () => 1,
      wasUndelivered: () => {
        if (refused) throw new Error("drop query failed");
        return false;
      },
      requestSteer: async () => {},
    },
  });
  try {
    await enforcer.openWorkspace("owed");
    await enforcer.auditGeneratedEdits("owed", {
      revision: 1, checkpoints: ["edit"], edits: [{ path: "a.py", language: "python", previousText: "a = 1\n", generatedText: "a = NEEDLE\n" }],
    });
    await enforcer.settleGeneratedEdits();
    refused = true;
    enforcer.refreshCodeRules();
    const failed = enforcer.snapshotStatus().failures;
    refused = false;
    enforcer.refreshCodeRules();
    expect([failed, enforcer.snapshotStatus().failures]).toEqual([
      [{ clauseId: "owed", code: "adapter-error", message: "drop query failed", stage: "evaluate" }], [],
    ]);
  } finally {
    await enforcer.close();
  }
});

it.each([
  { failure: "check", scope: "ai-output", lines: [2] },
  { failure: "send", scope: "ai-output", lines: [2] },
  { failure: "check", scope: "touched-files", lines: [0, 2] },
  { failure: "send", scope: "touched-files", lines: [0, 2] },
] as const)("retries a failed $failure on the current $scope lines without another write", async ({ failure, scope, lines }) => {
  const root = await realpath(await temporaryDirectory());
  const edit = { path: "a.py", language: "python", previousText: "a = 1\n", generatedText: "a = 1\nx = NEEDLE\n" } as const;
  const queued: SteerMetadata[] = [];
  let revision = 1;
  const enforcer = new NativeCodeRuleEnforcer(needleCatalog(), {
    workspaceRoot: root, scope, mode: "steer",
    steerDelivery: {
      sourceRevision: () => revision,
      async requestSteer(_session, _delivery, _content, metadata) {
        if (failure === "send" && revision === 1) throw new Error("send failed");
        queued.push(metadata!);
      },
    },
  });
  try {
    await enforcer.openWorkspace("failure");
    await writeFile(join(root, edit.path), edit.generatedText);
    // Let a different file finish the batch so only the failed send can bring a.py back.
    const edits = failure === "send" ? [edit, { ...edit, path: "b.py", generatedText: "b = 2\n" }] : [edit];
    if (failure === "check") vi.spyOn(loadNativeBinding().CodeRuleDslWorkspace.prototype, "tryApply").mockImplementationOnce(() => { throw new Error("check failed"); });
    await enforcer.auditGeneratedEdits("failure", { revision, checkpoints: ["edit"], edits });
    await enforcer.settleGeneratedEdits();
    expect(queued).toEqual([]);

    revision = 2;
    const generatedText = `e = NEEDLE\n${edit.generatedText}`;
    await writeFile(join(root, edit.path), generatedText);
    if (scope === "touched-files") await enforcer.auditGeneratedEdits("failure", {
      revision, mode: "log", checkpoints: ["edit"], edits: [{ ...edit, previousText: edit.generatedText, generatedText }],
    });
    enforcer.turnEnded();
    await enforcer.settleGeneratedEdits();
    expect(queued).toMatchObject([{ revision, generatedEdit: { violations: lines.map(startLine => ({
      ruleId: "test:needle", path: edit.path, span: { startLine },
    })) } }]);
  } finally {
    vi.restoreAllMocks();
    await enforcer.close();
  }
});

it.each(["queued", "evaluating", "failing its check", "waiting for the batch", "failing its send"])(
  "steers the surviving line when a log audit arrives while the edit is %s", async phase => {
    const root = await realpath(await temporaryDirectory());
    const edit = { path: "a.py", language: "python", previousText: "a = 1\n", generatedText: "a = 1\nx = NEEDLE\n" } as const;
    const other = { ...edit, previousText: edit.generatedText, generatedText: `e = NEEDLE\n${edit.generatedText}` };
    const queued: SteerMetadata[] = [];
    let logged: Promise<unknown> | undefined;
    const log = () => enforcer.auditGeneratedEdits("overlap", { revision: 2, mode: "log", checkpoints: ["edit"], edits: [other] });
    const enforcer = new NativeCodeRuleEnforcer(needleCatalog(), {
      workspaceRoot: root, scope: "ai-output", mode: "steer",
      steerDelivery: {
        async requestSteer(_session, _delivery, _content, metadata) {
          if (phase === "failing its send" && metadata?.revision === 1) {
            await log();
            throw new Error("send failed");
          }
          queued.push(metadata!);
        },
      },
    });
    try {
      await enforcer.openWorkspace("overlap");
      pump.held = Promise.withResolvers<void>();
      await writeFile(join(root, edit.path), edit.generatedText);
      // The clean file finishes the batch, so retrying just the last edit cannot recover a.py.
      await enforcer.auditGeneratedEdits("overlap", { revision: 1, checkpoints: ["edit"], edits: [edit, { ...edit, path: "b.py", generatedText: "b = 2\n" }] });
      await writeFile(join(root, edit.path), other.generatedText);
      if (phase === "queued") await log();
      else if (phase !== "failing its send") {
        const apply = vi.spyOn(loadNativeBinding().CodeRuleDslWorkspace.prototype, "tryApply");
        if (phase === "waiting for the batch") apply.mockReturnValueOnce(null);
        apply.mockImplementationOnce(() => {
          logged = log();
          if (phase === "failing its check") throw new Error("check failed");
          return null;
        });
      }
      pump.held.resolve();
      await enforcer.settleGeneratedEdits();
      await logged;
      enforcer.turnEnded();
      await enforcer.settleGeneratedEdits();
      expect(queued).toMatchObject([{ revision: 2, generatedEdit: { violations: [
        { ruleId: "test:needle", path: "a.py", span: { startLine: 2, startColumn: 4 } },
      ] } }]);
    } finally {
      pump.held?.resolve();
      pump.held = undefined;
      vi.restoreAllMocks();
      await enforcer.close();
    }
  },
);

// The tie moves x and replaces y. The other evaluator reports e and t. This one owes only x, even if the writer's
// retry has already queued, unless a steer at the tie's revision drops.
it.each([
  { next: "turn end before a write", retry: true, through: 1, expected: [[2, [2]], [3, [4]]] },
  { next: "a write after hearing the tie", retry: false, through: 1, expected: [[3, [2, 4]]] },
  { next: "a write after both drops", retry: false, through: 2, expected: [[3, [0, 2, 3, 4]]] },
  { next: "a write after dropping the retry and the tie", retry: true, through: 2, expected: [[2, [2]], [3, [0, 2, 3, 4]]] },
])("keeps a writer's dropped steer across adoption at $next", async ({ retry, through, expected }) => {
  const root = await realpath(await temporaryDirectory());
  const edit = { path: "a.py", language: "python", previousText: "a = 1\n", generatedText: "a = 1\nx = NEEDLE\ny = NEEDLE\n" } as const;
  const tied = { ...edit, previousText: edit.generatedText, generatedText: "e = NEEDLE\na = 1\nx = NEEDLE\nt = NEEDLE\n" };
  const queued: SteerMetadata[] = [];
  let revision = 1;
  let dropped = 0;
  const enforcer = new NativeCodeRuleEnforcer(needleCatalog(), {
    workspaceRoot: root, scope: "ai-output", mode: "steer",
    steerDelivery: {
      sourceRevision: () => revision,
      wasUndelivered: (_session, _path, sent) => sent <= dropped,
      requestSteer: async (_session, _delivery, _content, metadata) => { queued.push(metadata!); },
    },
  });
  try {
    await enforcer.openWorkspace("writer");
    await enforcer.auditGeneratedEdits("writer", { revision, checkpoints: ["edit"], edits: [edit] });
    await enforcer.settleGeneratedEdits();
    dropped = 1;
    revision = 2;
    await writeFile(join(root, edit.path), tied.generatedText);
    await enforcer.adoptEdits("writer", { revision, edits: [tied] });
    await enforcer.settleGeneratedEdits();
    if (retry) {
      enforcer.turnEnded();
      await enforcer.settleGeneratedEdits();
    }
    dropped = through;
    revision = 3;
    const appended = { ...edit, previousText: tied.generatedText, generatedText: `${tied.generatedText}z = NEEDLE\n` };
    await enforcer.auditGeneratedEdits("writer", { revision, checkpoints: ["edit"], edits: [appended] });
    await enforcer.settleGeneratedEdits();
    expect(queued.map(steer => [steer.revision, steer.generatedEdit?.violations.map(item => item.span?.startLine)])).toEqual([[1, [1, 2]], ...expected]);
  } finally {
    await enforcer.close();
  }
});

// Another session's evaluator checked a tie, `t = NEEDLE` below the session's text, that this session took as its own at
// revision 2; that check's steer reached this session in the native lane. Another program's `e = 1` above drops it
// before the agent hears it, or the agent hears it. An earlier steer of the session's, of `x = NEEDLE`, may have reached
// the agent before the tie. The session's own next write after such a drop is the case above.
it.each([
  { dropped: true, heard: false, steered: [[3, [2]]] },
  { dropped: false, heard: false, steered: [] },
  { dropped: true, heard: true, steered: [[1, [1]], [3, [3]]] },
])("says a tie's native line once at the next event, its steer dropped: $dropped, an earlier steer heard: $heard", async ({ dropped, heard, steered }) => {
  const root = await realpath(await temporaryDirectory());
  const drops = droppedSteers();
  const queued: SteerMetadata[] = [];
  const enforcer = new NativeCodeRuleEnforcer(needleCatalog(), {
    workspaceRoot: root, scope: "ai-output", mode: "steer",
    steerDelivery: { ...drops, requestSteer: async (_session, _delivery, _content, metadata) => { queued.push(metadata!); } },
  });
  try {
    await enforcer.openWorkspace("tied");
    const before = heard ? "a = 1\nx = NEEDLE\n" : "a = 1\n";
    await writeFile(join(root, "a.py"), before);
    if (heard) await enforcer.auditGeneratedEdits("tied", { revision: 1, checkpoints: ["edit"], edits: [{ path: "a.py", language: "python", previousText: "a = 1\n", generatedText: before }] });
    await enforcer.settleGeneratedEdits();
    const tied = `${before}t = NEEDLE\n`;
    await writeFile(join(root, "a.py"), tied);
    await enforcer.adoptEdits("tied", { revision: 2, edits: [{ path: "a.py", language: "python", previousText: before, generatedText: tied }] });
    await enforcer.settleGeneratedEdits();
    if (dropped) {
      await writeFile(join(root, "a.py"), `e = 1\n${tied}`);
      // The tie's steer as this session's runtime holds it, dropped as the file's revision 3 comes.
      drops.drop({ revision: 2, scope: ["a.py"], lane: "native" }, 3);
    }
    enforcer.refreshCodeRules();
    enforcer.turnEnded();
    await enforcer.settleGeneratedEdits();
    expect(queued.map(steer => [steer.revision, steer.generatedEdit?.violations.map(item => item.span?.startLine)])).toEqual(steered);
  } finally {
    await enforcer.close();
  }
});

// A second writer inserts `e = NEEDLE` above the agent's lines. The first reading of the rules after the drop
// owes the agent its surviving line, even when the reading comes from a log audit rather than the next write.
it.each([
  { next: "only the revision moved", revision: 2, line: 2, log: [] },
  { next: "a log audit followed its dropped steer", revision: 2, line: 2, log: [0] },
  { next: "a log audit arrived during the read", revision: 3, line: 2, log: [0] },
  { next: "the drop followed a log audit", revision: 3, line: 2, log: [0] },
  { next: "its next write failed its check", revision: 3, line: 3, log: [] },
] as const)("reports only the agent's lines after another writer's change when $next", async ({ next, revision, line, log }) => {
  const root = await realpath(await temporaryDirectory());
  const drops = droppedSteers();
  const queued: SteerMetadata[] = [];
  const logged: (number | undefined)[] = [];
  const enforcer = new NativeCodeRuleEnforcer(needleCatalog(), {
    workspaceRoot: root, scope: "ai-output", mode: "steer",
    audits: {
      start: input => `${input.mode}:${input.revision}`,
      finish(id, result) { if (id.startsWith("log:")) logged.push(...(result.violations ?? []).map(item => item.span?.startLine)); },
      progress() {}, interrupt() {},
    },
    steerDelivery: { ...drops, requestSteer: async (_session, _delivery, _content, metadata) => { queued.push(metadata!); } },
  });
  const write = async (revision: number, previousText: string, generatedText: string, mode: "log" | "steer" = "steer") => {
    await writeFile(join(root, "a.py"), generatedText);
    await enforcer.auditGeneratedEdits("other-writer", {
      revision, mode, checkpoints: ["edit"], edits: [{ path: "a.py", language: "python", previousText, generatedText }],
    });
    await enforcer.settleGeneratedEdits();
  };
  try {
    await enforcer.openWorkspace("other-writer");
    let text = "a = 1\nx = NEEDLE\n";
    await write(1, "a = 1\n", text);
    if (next === "its next write failed its check") {
      vi.spyOn(loadNativeBinding().CodeRuleDslWorkspace.prototype, "tryApply").mockImplementationOnce(() => { throw new Error("evaluation failed"); });
      await write(2, text, text + "y = NEEDLE\n");
      text += "y = NEEDLE\n";
    }
    const other = `e = NEEDLE\n${text}`;
    if (next === "the drop followed a log audit") await write(2, text, other, "log");
    if (next !== "its next write failed its check") drops.drop(queued[0], 2);
    if (next === "only the revision moved" || next === "a log audit arrived during the read") {
      await writeFile(join(root, "a.py"), other);
      enforcer.refreshCodeRules();
      if (next === "a log audit arrived during the read") {
        // Advance the revision before yielding to the disk read started by the refresh.
        await enforcer.auditGeneratedEdits("other-writer", {
          revision, mode: "log", checkpoints: ["edit"], edits: [{ path: "a.py", language: "python", previousText: text, generatedText: other }],
        });
        await enforcer.settleGeneratedEdits();
        expect(queued).toHaveLength(1);
        enforcer.turnEnded();
      }
    } else if (next === "a log audit followed its dropped steer") await write(2, text, other, "log");
    else await write(3, other, `${other}z = 3\n`);
    await enforcer.settleGeneratedEdits();
    expect(queued.map(steer => [steer.revision, steer.generatedEdit?.violations.map(violation => violation.span?.startLine)])).toEqual([[1, [1]], [revision, [line]]]);
    expect(logged).toEqual(log);
  } finally {
    vi.restoreAllMocks();
    await enforcer.close();
  }
});

/**
 * A hook host's second edit of a file reaches Rerail before the first edit's steer reaches the agent: the first edit's
 * evaluation is still queued when the second arrives (superseded), or its steer is queued when the second edit's
 * revision drops it (dropped). In ai-output scope the second edit reports what both generated, so a violation the
 * first one added and the second left in place still reaches the agent once, and one the second removed never does.
 */
async function secondEditBeforeDelivery(timing: "superseded" | "dropped", second: string): Promise<string[]> {
  const root = await realpath(await temporaryDirectory());
  const file = join(root, "edited.py");
  await writeFile(file, "a = 1\nb = 2\n");
  const databasePath = join(root, "rerail.sqlite");
  const runtime = new RerailRuntime({
    storageRoot: join(root, "sessions"), databasePath, workspaceRoot: root, autostart: false, embedder: testEmbedder,
    auditSettings: { scope: "ai-output", mode: "steer" },
    createAuditor: options => new NativeCodeRuleEnforcer(needleCatalog(), options),
  });
  const audits = new SqliteAuditStore(databasePath);
  const sessionId = `redelivery-${timing}`;
  const delivered: AdapterDelivery[] = [];
  let event = 0;
  const ingest = async (input: { kind: "call" | "result"; toolCallId: string } | { kind: "turn-end" | "user-prompt" }) => {
    const base = { eventId: `event-${++event}`, sessionId };
    delivered.push(...await runtime.ingest(input.kind === "call"
      ? { ...base, kind: "call", toolCallId: input.toolCallId, toolName: "write", input: { path: "edited.py" }, effect: { kind: "edit", files: ["edited.py"] } }
      : input.kind === "result"
        ? { ...base, kind: "result", toolCallId: input.toolCallId, toolName: "write", output: "written" }
        : input.kind === "turn-end" ? { ...base, kind: "turn-end", text: "done" } : { ...base, kind: "user-prompt", text: "continue" }));
  };
  const release = () => { pump.held?.resolve(); pump.held = undefined; };
  try {
    await runtime.ingest({ kind: "session-start", eventId: "start", session: { host: "claude-code", sessionId, cwd: root } });
    // A first start answers without waiting for its evaluator: a call made while it still opens is never begun, so its
    // edit is not checked at its result. Each edit here is checked at its own result once the evaluator is open.
    await runtime.codeRulesOpened(sessionId);
    await ingest({ kind: "turn-end" });
    pump.held = Promise.withResolvers<void>();
    await ingest({ kind: "call", toolCallId: "first" });
    await writeFile(file, "a = NEEDLE\nb = 2\n");
    await ingest({ kind: "result", toolCallId: "first" });
    await ingest({ kind: "call", toolCallId: "second" });
    if (timing === "dropped") {
      // The first edit's steer is queued now, behind the second edit's call: its result's revision drops it.
      release();
      await vi.waitFor(() => expect(audits.list({ sessionId, scope: "ai-output" }).audits).toEqual([expect.objectContaining({ status: "completed" })]));
    }
    await writeFile(file, second);
    await ingest({ kind: "result", toolCallId: "second" });
    release();
    await ingest({ kind: "turn-end" });
    await ingest({ kind: "user-prompt" });
    return delivered.filter(delivery => delivery.content.includes("No needle")).map(delivery => delivery.content);
  } finally {
    release();
    await runtime.dispose();
    audits.close();
  }
}

describe("ai-output steers of an edit a second edit of its file overtook", () => {
  for (const timing of ["superseded", "dropped"] as const) {
    it(`reach the agent once when the violation stays (${timing})`, async () => {
      expect(await secondEditBeforeDelivery(timing, "a = NEEDLE\nb = 3\n")).toEqual([expect.stringContaining("edited.py:1:5")]);
    });
    it(`never reach the agent once the second edit removed the violation (${timing})`, async () => {
      expect(await secondEditBeforeDelivery(timing, "a = 1\nb = 3\n")).toEqual([]);
    });
  }

  it("retains the unreported base when a steer is discarded at publish time so the next append still steers", async () => {
    const root = await realpath(await temporaryDirectory());
    const file = join(root, "discarded.py");
    await writeFile(file, "a = 1\n");
    let nextResult: "queued" | "discarded" = "discarded";
    const steered: string[] = [];
    // An open session's runtime keeps the steer it discards as dropped, under its lane and revision.
    const drops = droppedSteers();
    const enforcer = new NativeCodeRuleEnforcer(needleCatalog(), {
      workspaceRoot: root,
      scope: "ai-output",
      mode: "steer",
      steerDelivery: {
        requestSteer: async (_sid, _d, content, metadata) => {
          const outcome = nextResult;
          nextResult = "queued";
          if (outcome === "queued") steered.push(content);
          else drops.drop(metadata);
          return outcome;
        },
        wasUndelivered: drops.wasUndelivered,
      },
    });
    try {
      await enforcer.openWorkspace("s-discard");
      await enforcer.auditGeneratedEdits("s-discard", {
        revision: 1,
        checkpoints: [],
        edits: [{ path: "discarded.py", language: "python", previousText: "a = 1\n", generatedText: "a = NEEDLE\n" }],
      });
      await enforcer.settleGeneratedEdits();
      expect(steered).toEqual([]);

      // Clean append at revision 2 must still recover line 1 because rev 1's steer returned "discarded".
      await enforcer.auditGeneratedEdits("s-discard", {
        revision: 2,
        checkpoints: [],
        edits: [{ path: "discarded.py", language: "python", previousText: "a = NEEDLE\n", generatedText: "a = NEEDLE\nb = 2\n" }],
      });
      await enforcer.settleGeneratedEdits();
      expect(steered).toEqual([editSteer("test:needle", "No needle", "discarded.py:1:5")]);
    } finally {
      await enforcer.close();
    }
  });
});
