import { mkdtemp, readFile, realpath, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import {
  asLateSteer,
  CodeRuleBridge,
  renderSteer,
  type AdapterDelivery,
  type CodeRuleAuditor,
  type CodeRuleViolation,
  type RuleSteerDelivery,
  type SteerRuleSource,
  type SteerTrigger,
} from "../../../src/engine/index.js";
import { RerailRuntime } from "../../../src/runtime/runtime.js";
import { effectOf } from "../../support/engine/tool-effects.js";
import { removeFolder } from "../../support/platform/remove-folder.js";

const directories: string[] = [];

afterEach(async () => {
  vi.restoreAllMocks();
  while (directories.length > 0) await removeFolder(directories.pop()!);
});

type Batch = Parameters<CodeRuleAuditor["auditGeneratedEdits"]>[1];
type Edit = Batch["edits"][number];

function violation(path: string, line = 0, text = "assert x"): CodeRuleViolation {
  return {
    id: `no-assert:${path}:${line}`,
    ruleId: "bandit-b101-assert-used",
    clauseId: "assert-used",
    code: "B101",
    mode: "steer",
    message: "Do not use assert in production code.",
    path,
    span: { startByte: 0, endByte: text.length, startLine: line, startColumn: 0, endLine: line, endColumn: text.length },
    captures: {},
    variables: {},
  };
}

const RULE = "bandit-b101-assert-used";
/** Where the steer's rule comes from: a rule of the person's library, with a title of its own. */
const fromLibrary = (): SteerRuleSource => ({ kind: "library_rule", packId: null, title: "Do not use assert" });

/** What the agent is given of each delivery: the text, and the rules the person's line names. */
function shown(deliveries: readonly AdapterDelivery[]) {
  return deliveries.map(({ content, ruleIds, rules }) => ({ content, ruleIds, rules }));
}

/**
 * A two-file steer of a.py and b.py once a newer revision of a.py overtook it: b.py's finding alone, under the first
 * line of a check that ended after the agent moved on (`late`), else of what it answers (an edit's check unless
 * `trigger` says), its command in the shell `renderSteer` writes for by default, which is Claude Code's on each system.
 */
function bAlone(vB: CodeRuleViolation, late = true, trigger: SteerTrigger = { kind: "edit" }) {
  return [{
    content: late ? asLateSteer(renderSteer([vB], trigger)) : renderSteer([vB], trigger),
    ruleIds: [RULE],
    rules: [{ id: RULE, title: "Do not use assert", state: "steered", origin: "From your rule library." }],
  }];
}

function testEmbedder() {
  return {
    fingerprint: () => ({ modelId: "test", revision: "1", dimensions: 2, weightsSha256: "test", tokenizerSha256: "test", kernelFormatVersion: 1 }),
    embed: async (texts: readonly string[]) => texts.map(() => new Float32Array([1, 0])),
  };
}

/** What a case's stand-in lane does as the session's edits are checked, and while a boundary waits for those checks. */
interface AuditHook {
  readonly auditGeneratedEdits?: (sessionId: string, batch: Batch) => Promise<void>;
  readonly settleGeneratedEdits?: () => Promise<void>;
}

async function openDeliverySession(
  onAudit?: (delivery: RuleSteerDelivery, root: string) => AuditHook,
  initialFiles: Readonly<Record<string, string>> = {},
  native: { deliverBackground: (delivery: AdapterDelivery) => void } | undefined = undefined,
) {
  const root = await realpath(await mkdtemp(join(tmpdir(), "rerail-finding-delivery-")));
  directories.push(root);
  for (const [rel, text] of Object.entries(initialFiles)) await writeFile(join(root, rel), text, "utf8");
  let steerDelivery!: RuleSteerDelivery;
  let hook: AuditHook | undefined;
  const runtime = new RerailRuntime({
    autostart: false,
    workspaceRoot: root,
    storageRoot: join(root, "sessions"),
    databasePath: join(root, "rerail.sqlite"),
    embedder: testEmbedder(),
    ...(native === undefined ? {} : { deliverBackground: native.deliverBackground }),
    createAuditor: ({ steerDelivery: delivery }) => {
      steerDelivery = delivery;
      hook = onAudit?.(delivery, root);
      return {
        openWorkspace: async () => undefined,
        acceptsPath: path => path.endsWith(".py"),
        auditGeneratedEdits: async (sessionId, batch) => {
          await hook?.auditGeneratedEdits?.(sessionId, batch);
          return { revision: batch.revision, disposition: "continue", violations: [], failures: [] };
        },
        settleGeneratedEdits: async () => {
          await hook?.settleGeneratedEdits?.();
        },
        close: async () => undefined,
      };
    },
  });
  // Pi hands a steer to the agent in the background and its steer request waits for that hand-off.
  const session = { host: native === undefined ? "claude-code" as const : "pi" as const, sessionId: "delivery-s1", cwd: root };
  await runtime.ingest({ kind: "session-start", eventId: "start", session });
  await runtime.codeRulesOpened(session.sessionId);
  return { root, runtime, session, delivery: steerDelivery };
}

function addedLines(previousText: string | undefined, generatedText: string): { line: number; text: string }[] {
  const before = previousText === undefined ? [] : previousText.split("\n");
  return generatedText
    .split("\n")
    .map((text, line) => ({ line, text }))
    .filter(({ line, text }) => text.trim() !== "" && before[line] !== text);
}

describe("exact finding delivery in RerailRuntime", () => {
  it("keeps untouched files' findings when onRevision revises one file of a multi-file pending steer", async () => {
    const { root, runtime, session, delivery } = await openDeliverySession(undefined, {
      "a.py": "assert a\n",
      "b.py": "assert b\n",
    });
    try {
      const vA = violation("a.py", 0, "assert a");
      const vB = violation("b.py", 0, "assert b");

      const input = { file_path: join(root, "a.py"), content: "x = 1\n" };
      await runtime.ingest({
        kind: "call",
        eventId: "call-fix-a",
        sessionId: session.sessionId,
        toolCallId: "t1",
        toolName: "Write",
        input,
        effect: effectOf("Write", input),
      });
      // A multi-file check finishes between PreToolUse and PostToolUse of editing a.py.
      const queuedBetween = await delivery.requestSteer(session.sessionId, "steer", renderSteer([vA, vB]), {
        revision: 0,
        scope: ["a.py", "b.py"],
        ruleIds: ["bandit-b101-assert-used"],
        rules: [{ id: "bandit-b101-assert-used", state: "steered" }],
        background: true,
        generatedEdit: { violations: [vA, vB], sourceOf: fromLibrary },
      });
      expect(queuedBetween).toBe("queued");

      await writeFile(join(root, "a.py"), "x = 1\n", "utf8");
      // PostToolUse fires onRevision(1, ["a.py"]): a.py's stale finding is dropped, b.py's survives and delivers immediately.
      const deliveries = await runtime.ingest({
        kind: "result",
        eventId: "res-fix-a",
        sessionId: session.sessionId,
        toolCallId: "t1",
        toolName: "Write",
        output: { filePath: join(root, "a.py") },
      });

      expect(shown(deliveries)).toEqual(bAlone(vB));

      // Follow-up event must not deliver b.py a second time.
      const followUp = await runtime.ingest({
        kind: "call",
        eventId: "call-read",
        sessionId: session.sessionId,
        toolCallId: "t2",
        toolName: "Read",
        input: { file_path: join(root, "b.py") },
        effect: effectOf("Read", { file_path: join(root, "b.py") }),
      });
      expect(followUp).toEqual([]);
    } finally {
      await runtime.dispose();
    }
  });

  it("lets every lane observe a dropped steer that named none, without consuming it, at the dropped revision and not a later one, and the revision that dropped it", async () => {
    const { root, runtime, session, delivery } = await openDeliverySession(undefined, { "a.py": "assert x\n" });
    try {
      const vA = violation("a.py", 0, "assert x");
      const input = { file_path: join(root, "a.py"), content: "assert x\ny = 1\n" };

      await runtime.ingest({
        kind: "call",
        eventId: "c1",
        sessionId: session.sessionId,
        toolCallId: "t1",
        toolName: "Write",
        input,
        effect: effectOf("Write", input),
      });
      expect(await delivery.requestSteer(session.sessionId, "steer", renderSteer([vA]), {
        revision: 0,
        scope: ["a.py"],
        ruleIds: ["bandit-b101-assert-used"],
        rules: [{ id: "bandit-b101-assert-used", state: "steered" }],
        background: true,
        generatedEdit: { violations: [vA], sourceOf: () => undefined },
      })).toBe("queued");

      await writeFile(join(root, "a.py"), "assert x\ny = 1\n", "utf8");
      await runtime.ingest({
        kind: "result",
        eventId: "r1",
        sessionId: session.sessionId,
        toolCallId: "t1",
        toolName: "Write",
        output: { filePath: join(root, "a.py") },
      });

      // A steer that named no lane answers each lane that asks, and asking consumes nothing; revision 1 dropped it.
      const lanes = ["rr-local", "rr-checkout", "rr-local"];
      expect(lanes.map(lane => delivery.wasUndelivered?.(session.sessionId, "a.py", 0, lane))).toEqual([true, true, true]);
      expect(delivery.sourceRevision?.(session.sessionId, "a.py")).toBe(1);
      // A newer revision (rev 1) that was NOT dropped returns false.
      expect(delivery.wasUndelivered?.(session.sessionId, "a.py", 1, "rr-local")).toBe(false);
    } finally {
      await runtime.dispose();
    }
  });

  it("tells Edit 2's check that Check 1's steer, queued between Edit 2 PreToolUse and PostToolUse, was dropped, steers in Edit 2's answer, and tells Edit 3's check of no drop once delivered", async () => {
    const firstCheckGate = Promise.withResolvers<void>();
    const auditedRevisions: number[] = [];
    const recordedFindings: { revision: number; mode: string; lines: number[] }[] = [];
    const published = new Map<string, { previousText: string | undefined; revision: number }>();

    // A stand-in lane: the text it compares against is the published steer's own base when the runtime says it dropped
    // that steer. The real lanes' choice of base (`OwedEdits.note`) is held by their own cases under test/engine/rr/.
    const baseTextOf = (delivery: RuleSteerDelivery, sid: string, edit: Edit): string | undefined => {
      const prior = published.get(edit.path);
      const dropped = prior !== undefined && delivery.wasUndelivered?.(sid, edit.path, prior.revision) === true;
      return dropped ? prior.previousText : edit.previousText;
    };

    const runLocalLane = async (
      delivery: RuleSteerDelivery,
      sid: string,
      workspaceRoot: string,
      edit: Edit,
      revision: number,
      mode: string,
    ): Promise<void> => {
      const baseText = baseTextOf(delivery, sid, edit);
      published.delete(edit.path);
      if (revision === 1) await firstCheckGate.promise;
      const diskText = await readFile(join(workspaceRoot, edit.path), "utf8");
      const found = addedLines(baseText, diskText)
        .filter(({ text }) => text.includes("assert "))
        .map(({ line, text }) => violation(edit.path, line, text));
      recordedFindings.push({ revision, mode, lines: found.map(v => v.span!.startLine + 1) });
      if (found.length === 0 || mode === "log") return;
      const outcome = await delivery.requestSteer(sid, "steer", renderSteer(found), {
        revision,
        scope: [edit.path],
        ruleIds: ["bandit-b101-assert-used"],
        rules: [{ id: "bandit-b101-assert-used", state: "steered" }],
        background: true,
        generatedEdit: { violations: found, sourceOf: () => undefined },
      });
      if (outcome !== "discarded") published.set(edit.path, { previousText: baseText, revision });
    };

    const { root, runtime, session } = await openDeliverySession((delivery, workspaceRoot) => ({
      auditGeneratedEdits: async (sid, batch) => {
        auditedRevisions.push(batch.revision);
        for (const edit of batch.edits) {
          const check = runLocalLane(delivery, sid, workspaceRoot, edit, batch.revision, batch.mode ?? "steer");
          if (batch.revision === 1) void check;
          else await check;
        }
      },
    }));

    try {
      // Edit 1 creates broken a.py; Check 1 stays pending past Edit 1 PostToolUse and Edit 2 PreToolUse.
      const input1 = { file_path: join(root, "a.py"), content: "assert x\n" };
      await runtime.ingest({
        kind: "call", eventId: "c1", sessionId: session.sessionId, toolCallId: "t1",
        toolName: "Write", input: input1, effect: effectOf("Write", input1),
      });
      await writeFile(join(root, "a.py"), "assert x\n", "utf8");
      const post1 = await runtime.ingest({
        kind: "result", eventId: "r1", sessionId: session.sessionId, toolCallId: "t1",
        toolName: "Write", output: { filePath: join(root, "a.py") },
      });
      expect(post1).toEqual([]);

      // Edit 2 PreToolUse runs while Check 1 is still in flight -> drains nothing.
      const input2 = { file_path: join(root, "a.py"), old_string: "assert x", new_string: "assert x\nhelper = 1" };
      expect(await runtime.ingest({
        kind: "call", eventId: "c2", sessionId: session.sessionId, toolCallId: "t2",
        toolName: "Edit", input: input2, effect: effectOf("Edit", input2),
      })).toEqual([]);

      // Check 1 finishes before Edit 2 PostToolUse, queuing rev 1 steer into pendingSteers.
      firstCheckGate.resolve();
      await vi.waitFor(() => expect(published.get("a.py")?.revision).toBe(1));

      // Edit 2 appends a clean line -> PostToolUse fires onRevision(2, ["a.py"]), dropping rev 1 steer.
      // Lane 2 MUST still observe the drop via wasUndelivered and steer line 1 on PostToolUse.
      await writeFile(join(root, "a.py"), "assert x\nhelper = 1\n", "utf8");
      const post2 = await runtime.ingest({
        kind: "result", eventId: "r2", sessionId: session.sessionId, toolCallId: "t2",
        toolName: "Edit", output: { filePath: join(root, "a.py"), originalFile: "assert x\n" },
      });
      expect(auditedRevisions).toEqual([1, 2]);
      expect(post2.map(delivery => delivery.content)).toEqual([renderSteer([violation("a.py", 0, "assert x")])]);

      // Edit 3 appends another clean line after delivery -> must NOT re-steer line 1.
      const input3 = { file_path: join(root, "a.py"), old_string: "helper = 1", new_string: "helper = 1\nmore = 2" };
      await runtime.ingest({
        kind: "call", eventId: "c3", sessionId: session.sessionId, toolCallId: "t3",
        toolName: "Edit", input: input3, effect: effectOf("Edit", input3),
      });
      await writeFile(join(root, "a.py"), "assert x\nhelper = 1\nmore = 2\n", "utf8");
      const post3 = await runtime.ingest({
        kind: "result", eventId: "r3", sessionId: session.sessionId, toolCallId: "t3",
        toolName: "Edit", output: { filePath: join(root, "a.py"), originalFile: "assert x\nhelper = 1\n" },
      });
      expect(auditedRevisions).toEqual([1, 2, 3]);
      expect(post3).toEqual([]);
    } finally {
      await runtime.dispose();
    }
  });

  it("reports a dropped checkout steer but not the file-local steer already delivered for the same revision", async () => {
    const { root, runtime, session, delivery } = await openDeliverySession(undefined, { "a.py": "assert x\n" });
    try {
      const vLocal = violation("a.py", 0, "assert x");
      const vCross: CodeRuleViolation = { ...violation("a.py", 0, "assert x"), id: "cross:a.py:0", ruleId: "cross-rule" };

      // Lane rr-local queues at rev 0 and delivers on the next tool call.
      expect(await delivery.requestSteer(session.sessionId, "steer", renderSteer([vLocal]), {
        revision: 0,
        scope: ["a.py"],
        lane: "rr-local",
        ruleIds: [vLocal.ruleId],
        rules: [{ id: vLocal.ruleId, state: "steered" }],
        background: true,
        generatedEdit: { violations: [vLocal], sourceOf: () => undefined },
      })).toBe("queued");

      const input = { file_path: join(root, "a.py"), content: "assert x\ny = 1\n" };
      const atCall = await runtime.ingest({
        kind: "call",
        eventId: "c-lane",
        sessionId: session.sessionId,
        toolCallId: "t-lane",
        toolName: "Write",
        input,
        effect: effectOf("Write", input),
      });
      expect(atCall.map(d => d.content)).toEqual([asLateSteer(renderSteer([vLocal]))]);

      // Lane rr-checkout finishes slower at rev 0, then PostToolUse advances a.py to rev 1 and drops rr-checkout' steer.
      expect(await delivery.requestSteer(session.sessionId, "steer", renderSteer([vCross]), {
        revision: 0,
        scope: ["a.py"],
        lane: "rr-checkout",
        ruleIds: [vCross.ruleId],
        rules: [{ id: vCross.ruleId, state: "steered" }],
        background: true,
        generatedEdit: { violations: [vCross], sourceOf: () => undefined },
      })).toBe("queued");

      await writeFile(join(root, "a.py"), "assert x\ny = 1\n", "utf8");
      await runtime.ingest({
        kind: "result",
        eventId: "r-lane",
        sessionId: session.sessionId,
        toolCallId: "t-lane",
        toolName: "Write",
        output: { filePath: join(root, "a.py") },
      });

      expect(delivery.wasUndelivered?.(session.sessionId, "a.py", 0, "rr-checkout")).toBe(true);
      expect(delivery.wasUndelivered?.(session.sessionId, "a.py", 0, "rr-local")).toBe(false);
    } finally {
      await runtime.dispose();
    }
  });

  it("trims a late-arriving multi-file steer in place when one file was already revised before requestSteer", async () => {
    const { root, runtime, session, delivery } = await openDeliverySession(undefined, {
      "a.py": "assert a\n",
      "b.py": "assert b\n",
    });
    try {
      const vA = violation("a.py", 0, "assert a");
      const vB = violation("b.py", 0, "assert b");

      // Revise a.py to rev 1 BEFORE the multi-file rev 0 check finishes and calls requestSteer.
      const input = { file_path: join(root, "a.py"), content: "x = 1\n" };
      await runtime.ingest({
        kind: "call", eventId: "c-late-1", sessionId: session.sessionId, toolCallId: "t-late-1",
        toolName: "Write", input, effect: effectOf("Write", input),
      });
      await writeFile(join(root, "a.py"), "x = 1\n", "utf8");
      await runtime.ingest({
        kind: "result", eventId: "r-late-1", sessionId: session.sessionId, toolCallId: "t-late-1",
        toolName: "Write", output: { filePath: join(root, "a.py") },
      });

      // Multi-file check at rev 0 now finishes: a.py is stale, b.py is untouched and still broken.
      const placed = await delivery.requestSteer(session.sessionId, "steer", renderSteer([vA, vB]), {
        revision: 0,
        scope: ["a.py", "b.py"],
        lane: "rr-local",
        ruleIds: ["bandit-b101-assert-used"],
        rules: [{ id: "bandit-b101-assert-used", state: "steered" }],
        background: true,
        generatedEdit: { violations: [vA, vB], sourceOf: fromLibrary },
      });
      expect(placed).toBe("queued");
      expect(delivery.wasUndelivered?.(session.sessionId, "a.py", 0, "rr-local")).toBe(true);
      expect(delivery.wasUndelivered?.(session.sessionId, "b.py", 0, "rr-local")).toBe(false);

      // Next context event must deliver b.py's finding immediately and omit stale a.py.
      const next = await runtime.ingest({
        kind: "call", eventId: "c-late-2", sessionId: session.sessionId, toolCallId: "t-late-2",
        toolName: "Read", input: { file_path: join(root, "b.py") },
        effect: effectOf("Read", { file_path: join(root, "b.py") }),
      });
      expect(shown(next)).toEqual(bAlone(vB));
    } finally {
      await runtime.dispose();
    }
  });

  // The turn's end waits for the session's checks; one ends meanwhile with a steer of a.py and b.py at revision 1, an
  // edit's check or a re-check, which a.py's revision 2 overtook. The agent hears b.py's finding in that turn's answer
  // under the steer's own first line, not a late one.
  it.each([{ kind: "edit" }, { kind: "resteer" }] as const)("trims a multi-file steer that arrives while the turn's end waits for it, under its own first line ($kind)", async trigger => {
    const vA = violation("a.py", 0, "assert a");
    const vB = violation("b.py", 0, "assert b");
    let ending = false;
    const { runtime, session } = await openDeliverySession(delivery => ({
      settleGeneratedEdits: async () => {
        if (!ending) return;
        ending = false;
        delivery.revised?.("delivery-s1", 2, ["a.py"]);
        await delivery.requestSteer("delivery-s1", "steer", renderSteer([vA, vB], trigger), {
          revision: 1, scope: ["a.py", "b.py"], lane: "rr-local", ruleIds: [RULE], rules: [{ id: RULE, state: "steered" }],
          background: true, generatedEdit: { violations: [vA, vB], sourceOf: fromLibrary, trigger },
        });
      },
    }), { "a.py": "assert a\n", "b.py": "assert b\n" });
    try {
      ending = true;
      const answered = await runtime.ingest({ kind: "turn-end", eventId: "end", sessionId: session.sessionId, session, text: "" });
      expect(shown(answered.filter(delivery => delivery.ruleIds.length > 0))).toEqual(bAlone(vB, false, trigger));
    } finally {
      await runtime.dispose();
    }
  });

  it("trims a multi-file steer returned by returnUndelivered when one file was revised before redelivery", async () => {
    const { root, runtime, session, delivery } = await openDeliverySession(undefined, {
      "a.py": "assert a\n",
      "b.py": "assert b\n",
    });
    try {
      const vA = violation("a.py", 0, "assert a");
      const vB = violation("b.py", 0, "assert b");
      expect(await delivery.requestSteer(session.sessionId, "steer", renderSteer([vA, vB]), {
        revision: 0,
        scope: ["a.py", "b.py"],
        lane: "rr-local",
        ruleIds: ["bandit-b101-assert-used"],
        rules: [{ id: "bandit-b101-assert-used", state: "steered" }],
        background: true,
        generatedEdit: { violations: [vA, vB], sourceOf: fromLibrary },
      })).toBe("queued");

      // Event 1 collects the steer (simulating a hook that timed out before hearing the answer).
      const input = { file_path: join(root, "a.py"), content: "x = 1\n" };
      const unheard = await runtime.ingest({
        kind: "call", eventId: "c-ret-1", sessionId: session.sessionId, toolCallId: "t-ret-1",
        toolName: "Write", input, effect: effectOf("Write", input),
      });
      expect(unheard).toHaveLength(1);

      // a.py is revised to rev 1 before returnUndelivered puts the unheard steer back.
      await writeFile(join(root, "a.py"), "x = 1\n", "utf8");
      await runtime.ingest({
        kind: "result", eventId: "r-ret-1", sessionId: session.sessionId, toolCallId: "t-ret-1",
        toolName: "Write", output: { filePath: join(root, "a.py") },
      });
      await runtime.returnUndelivered(session.sessionId, unheard);

      // Next event must still deliver untouched b.py (and omit revised a.py).
      const redelivered = await runtime.ingest({
        kind: "call", eventId: "c-ret-2", sessionId: session.sessionId, toolCallId: "t-ret-2",
        toolName: "Read", input: { file_path: join(root, "b.py") },
        effect: effectOf("Read", { file_path: join(root, "b.py") }),
      });
      expect(shown(redelivered)).toEqual(bAlone(vB));
    } finally {
      await runtime.dispose();
    }
  });

  it("discards a subagent's share of a multi-file steer when the session closed as the agent's own share went out", async () => {
    // The steer's files came from the session's own agent and a subagent: one steer each, the own agent's first.
    vi.spyOn(CodeRuleBridge.prototype, "agentsOf").mockReturnValue([undefined, "agent-a"]);
    const handed: AdapterDelivery[] = [];
    let closing: Promise<void> | undefined;
    const { runtime, session, delivery } = await openDeliverySession(undefined, {}, {
      deliverBackground: steer => {
        handed.push(steer);
        closing = runtime.closeSession(steer.sessionId);
      },
    });
    try {
      const vA = violation("a.py", 0, "assert a");
      const vB = violation("b.py", 0, "assert b");
      expect(await delivery.requestSteer(session.sessionId, "steer", renderSteer([vA, vB]), {
        revision: 0,
        scope: ["a.py", "b.py"],
        ruleIds: ["bandit-b101-assert-used"],
        rules: [{ id: "bandit-b101-assert-used", state: "steered" }],
        background: true,
        generatedEdit: { violations: [vA, vB], sourceOf: () => undefined },
      })).toBe("queued");
      expect(handed.map(steer => steer.agentId)).toEqual([undefined]);
      await closing;
    } finally {
      await runtime.dispose();
    }
  });
});
