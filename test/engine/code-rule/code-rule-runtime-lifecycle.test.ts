import { execFileSync } from "node:child_process";
import { mkdir, opendir, realpath, rm, writeFile } from "node:fs/promises";
import type * as FsPromises from "node:fs/promises";
import { basename, join } from "node:path";
import Database from "better-sqlite3";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { AdapterDelivery, RerailHost } from "../../../src/engine/adapter-contract.js";
import type { CodeRuleAuditor, CodeRuleEditBatch, RuleSteerDelivery } from "../../../src/engine/code-rule/code-rule.js";
import { languageFor, NativeCodeRuleEnforcer } from "../../../src/engine/code-rule/code-rule-enforcer.js";
import { CodeRuleBridge, MAX_TOLD_AT_ONCE, MAX_TOLD_GAPS } from "../../../src/engine/code-rule/code-rule-bridge.js";
import { SqliteAuditStore } from "../../../src/engine/audit/audit-store.js";
import { codeRuleSchema } from "../../../src/engine/code-rule/code-rule-schema.js";
import { codexHookEvents } from "../../../src/hosts/codex/index.js";
import { RerailRuntime, SqliteSessionReader, SqliteSessionStore } from "../../../src/runtime/index.js";

/** The store of suspended sessions an engine service gives its runtimes, and what it keeps for one session. */
type SuspendedSessions = NonNullable<ConstructorParameters<typeof RerailRuntime>[0]["suspendedSessions"]>;
type SessionSuspension = Parameters<SuspendedSessions["keep"]>[0];
import { temporaryDirectories, testEmbedder } from "../../support/hook-events.js";
import { type ReleasedInOrder, releasedInOrder } from "../../support/platform/released-in-order.js";
import { testCodeRuleCatalog } from "../../support/repository-rules.js";
import { startTestRepository, stopTestRepository } from "../../support/started-repository.js";
import { effectOf } from "../../support/engine/tool-effects.js";
import { gateStorageAttachments } from "../support/storage-attach-gate.js";

vi.mock("node:fs/promises", async importOriginal => {
  const actual = await importOriginal<typeof FsPromises>();
  return { ...actual, opendir: vi.fn(actual.opendir) };
});

const temporaryDirectory = temporaryDirectories("rerail-policy-runtime-");

interface FixtureOptions {
  deliverBackground?(delivery: AdapterDelivery): Promise<void>;
  host?: RerailHost;
  /** Runs before the session starts, e.g. to seed sources the baseline walk must observe. */
  prepare?(root: string): Promise<void>;
  auditGeneratedEdits?(steerDelivery: RuleSteerDelivery): CodeRuleAuditor["auditGeneratedEdits"];
  /** Start the workspace's repository and gate the runtime on it, as resident runtimes are. */
  startGate?: boolean;
  timingLog?(line: string): void;
  /** The folder of an earlier fixture, closed, whose session this one opens again, as a restarted daemon does. */
  root?: string;
  startEventId?: string;
}
async function fixture({ deliverBackground, host = "claude-code", prepare, auditGeneratedEdits, startGate, timingLog, root: reopened, startEventId = "start" }: FixtureOptions = {}) {
  const root = reopened ?? await temporaryDirectory();
  await prepare?.(root);
  const databasePath = join(root, "rerail.sqlite");
  if (startGate === true) startTestRepository(root, databasePath);
  let steerDelivery: RuleSteerDelivery | undefined;
  const opened = Promise.withResolvers<void>();
  let turnEnds = 0;
  const turnEndWaiters: Array<{ count: number; resolve: () => void }> = [];
  const runtime = new RerailRuntime({
    storageRoot: join(root, "sessions"), databasePath, workspaceRoot: root,
    embedder: testEmbedder, startGate: startGate === true,
    ...(deliverBackground === undefined ? {} : { deliverBackground }),
    ...(timingLog === undefined ? {} : { timingLog }),
    createAuditor: options => {
      steerDelivery = options.steerDelivery;
      return {
        openWorkspace: async () => { opened.resolve(); },
        // As rules without a text clause: the session's own files under `sessions/` are no sources.
        acceptsPath: path => languageFor(path) !== undefined,
        auditGeneratedEdits: auditGeneratedEdits?.(options.steerDelivery)
          ?? (async (_sessionId, batch) => ({ revision: batch.revision, disposition: "continue", violations: [], failures: [] })),
        turnEnded: () => {
          turnEnds += 1;
          for (let i = turnEndWaiters.length - 1; i >= 0; i -= 1) {
            if (turnEnds >= turnEndWaiters[i]!.count) turnEndWaiters.splice(i, 1)[0]!.resolve();
          }
        },
        close: async () => undefined,
      };
    },
  });
  const session = { host, sessionId: "session-1", cwd: root };
  await runtime.ingest({ kind: "session-start", eventId: startEventId, session });
  // The evaluator opens behind the session start; what is left of that after its openWorkspace is microtasks.
  await opened.promise;
  await new Promise<void>(resolve => setImmediate(resolve));
  if (steerDelivery === undefined) throw new Error("Policy delivery was not initialized");
  let event = 0;
  return {
    runtime, steerDelivery: steerDelivery, session, root, databasePath,
    poll: () => runtime.ingest({ kind: "user-prompt", eventId: `poll-${++event}`, sessionId: session.sessionId, text: "continue" }),
    turnEnded: (count: number) => {
      if (turnEnds >= count) return Promise.resolve();
      const waiter = Promise.withResolvers<void>();
      turnEndWaiters.push({ count, resolve: waiter.resolve });
      return waiter.promise;
    },
    close: () => runtime.dispose(),
  };
}

/** One steer rule flagging `NEEDLE` in any Python source. */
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

afterEach(() => {
  vi.unstubAllEnvs();
});

describe("source-scoped steers", () => {
  it("starts and accepts edits while repository discovery is pending, then records audit errors and delivers fresh violations", async () => {
    vi.stubEnv("RERAIL_EXPERIMENTAL_FIRST_REPOSITORY_AUDIT", "1");
    const root = await realpath(await temporaryDirectory());
    await writeFile(join(root, "broken.py"), Buffer.from([0]));
    await writeFile(join(root, "edited.py"), "before\n");
    const databasePath = join(root, "rerail.sqlite");
    const catalog = testCodeRuleCatalog([codeRuleSchema.parse({
      format: "rerail.policy/v1", id: "test:startup", revision: 1, mode: "block",
      scope: { include: ["**/*.py"], exclude: [] },
      clauses: [{
        id: "needle",
        violation: { code: "NEEDLE", anchor: "witness.span", message: "No needle" },
        forbid: { regex: { pattern: "NEEDLE", source: "file.content" } },
      }],
    })]);
    const gate = Promise.withResolvers<void>();
    const actual = await vi.importActual<typeof FsPromises>("node:fs/promises");
    vi.mocked(opendir).mockImplementation(async (...args) => {
      if (args[0] === root) await gate.promise;
      return actual.opendir(...args);
    });
    let enforcer: NativeCodeRuleEnforcer | undefined;
    const runtime = new RerailRuntime({
      storageRoot: join(root, "sessions"), databasePath: databasePath, workspaceRoot: root, autostart: false, embedder: testEmbedder,
      createAuditor: options => {
        enforcer = new NativeCodeRuleEnforcer(catalog, options);
        return enforcer;
      },
    });
    const audits = new SqliteAuditStore(databasePath);
    const session = { host: "omp" as const, sessionId: "startup", cwd: root };
    let ready = false;
    const start = runtime.ingest({ kind: "session-start", eventId: "start", session }).then(result => {
      ready = true;
      return result;
    });
    try {
      await vi.waitFor(() => expect(ready).toBe(true));
      // The session start sets off the repository audit without awaiting it, and the audit reaches the enforcer a few
      // awaits later: on a loaded runner the start can return first. Discovery then stays pending on the gated opendir.
      await vi.waitFor(() => {
        expect(enforcer!.snapshotStatus().pending).toBe(true);
        expect(audits.list({ sessionId: session.sessionId }).audits).toEqual([
          expect.objectContaining({ scope: "repository", status: "running" }),
        ]);
      });
      await runtime.ingest({
        kind: "call", eventId: "call", sessionId: session.sessionId,
        toolCallId: "write", toolName: "write", input: { path: "edited.py" }, effect: { kind: "edit", files: ["edited.py"] },
      });
      await writeFile(join(root, "edited.py"), "NEEDLE\n");
      const editDeliveries = await runtime.ingest({
        kind: "result", eventId: "result", sessionId: session.sessionId,
        toolCallId: "write", toolName: "write", output: "written",
      });
      await vi.waitFor(() => expect(audits.list({ sessionId: session.sessionId }).audits).toEqual(expect.arrayContaining([
        expect.objectContaining({ scope: "ai-output", status: "completed" }),
        expect.objectContaining({ scope: "repository", status: "running" }),
      ])));
      expect(editDeliveries).toEqual([expect.objectContaining({ content: expect.stringContaining("- `edited.py:1:1` — No needle [") })]);
      expect(await runtime.ingest({
        kind: "user-prompt", eventId: "poll", sessionId: session.sessionId, text: "continue",
      })).toEqual([]);
      // A command the turn's end finds still running: what it wrote while the baseline was pending is the session's own.
      await runtime.ingest({
        kind: "call", eventId: "shell-call", sessionId: session.sessionId,
        toolCallId: "shell", toolName: "bash", input: { command: "./write.sh &" },
        effect: { kind: "command", command: "./write.sh &", shell: "posix", background: false },
      });
      await writeFile(join(root, "shell.py"), "safe()\n");
      gate.resolve();
      await enforcer!.settle();
      expect(audits.list({ sessionId: session.sessionId }).audits).toEqual(expect.arrayContaining([
        expect.objectContaining({
          // A binary file is listed, but files read only in part never fail a repository audit.
          scope: "repository", status: "completed",
          failures: expect.arrayContaining([expect.objectContaining({ path: "broken.py", code: "source-incomplete" })]),
        }),
      ]));
      // A late baseline cannot overwrite the edit observation and replay it at the next checkpoint.
      expect(await runtime.ingest({
        kind: "turn-end", eventId: "turn", sessionId: session.sessionId, text: "done",
      })).toEqual([]);
      expect(audits.list({ sessionId: session.sessionId }).audits.filter(audit => audit.scope === "ai-output").flatMap(audit => audit.paths).sort())
        .toEqual(["edited.py", "shell.py"]);
    } finally {
      gate.resolve();
      await start;
      await runtime.dispose();
      audits.close();
      vi.mocked(opendir).mockRestore();
    }
  });

  it("evaluates an edit to a source that a rule refreshed at the tool call brings into scope", async () => {
    vi.stubEnv("RERAIL_EXPERIMENTAL_FIRST_REPOSITORY_AUDIT", "1");
    const root = await realpath(await temporaryDirectory());
    await mkdir(join(root, "web"));
    const databasePath = join(root, "rerail.sqlite");
    const needleIn = (revision: number, include: string) => codeRuleSchema.parse({
      format: "rerail.policy/v1", id: "test:widened", mode: "steer", revision,
      scope: { include: [include], exclude: [] },
      clauses: [{
        id: "needle",
        violation: { code: "NEEDLE", anchor: "witness.span", message: "No needle" },
        forbid: { regex: { pattern: "NEEDLE", source: "file.content" } },
      }],
    });
    let codeRules = [needleIn(1, "api/**/*.py")];
    const catalog = testCodeRuleCatalog(() => codeRules);
    const attachments = gateStorageAttachments();
    attachments.gated = false;
    let result = false;
    let enforcer: NativeCodeRuleEnforcer | undefined;
    const runtime = new RerailRuntime({
      storageRoot: join(root, "sessions"), databasePath, workspaceRoot: root, autostart: false, embedder: testEmbedder,
      createAuditor: options => {
        enforcer = new NativeCodeRuleEnforcer(catalog, options);
        const accepts = enforcer.acceptsPath.bind(enforcer);
        // Storage for the refreshed rules attaches only once the tool result's edit has been filtered by scope.
        enforcer.acceptsPath = path => {
          const accepted = accepts(path);
          if (result) for (const workspace of attachments.workspaces) workspace.release();
          return accepted;
        };
        return enforcer;
      },
    });
    const session = { host: "omp" as const, sessionId: "widened", cwd: root };
    try {
      await runtime.ingest({ kind: "session-start", eventId: "start", session });
      // The evaluator opens behind the session start: wait for it and its repository audit before gating attaches.
      await vi.waitFor(() => expect(attachments.workspaces).toHaveLength(2));
      await enforcer!.settle();
      attachments.gated = true;
      codeRules = [needleIn(2, "**/*.py")];
      await runtime.ingest({
        kind: "call", eventId: "call", sessionId: session.sessionId,
        toolCallId: "write", toolName: "write", input: { path: "web/new.py" }, effect: { kind: "edit", files: ["web/new.py"] },
      });
      await writeFile(join(root, "web", "new.py"), "NEEDLE\n");
      result = true;
      const deliveries = await runtime.ingest({
        kind: "result", eventId: "result", sessionId: session.sessionId,
        toolCallId: "write", toolName: "write", output: "written",
      });
      expect(deliveries).toEqual([expect.objectContaining({ content: expect.stringContaining("web/new.py") })]);
    } finally {
      for (const workspace of attachments.workspaces) workspace.release();
      attachments.restore();
      await runtime.dispose();
    }
  });

  it("audits only what a session changes while the automatic first repository audit is off", async () => {
    const root = await realpath(await temporaryDirectory());
    const databasePath = join(root, "rerail.sqlite");
    await writeFile(join(root, "existing.py"), "NEEDLE\n");
    await writeFile(join(root, "edited.py"), "before\n");
    const runtime = new RerailRuntime({
      storageRoot: join(root, "sessions"), databasePath, workspaceRoot: root, autostart: false, embedder: testEmbedder,
      createAuditor: options => new NativeCodeRuleEnforcer(needleCatalog(), options),
    });
    const audits = new SqliteAuditStore(databasePath);
    const session = { host: "omp" as const, sessionId: "no-first-audit", cwd: root };
    try {
      await runtime.ingest({ kind: "session-start", eventId: "start", session });
      await runtime.codeRulesOpened(session.sessionId);
      expect(audits.list({ sessionId: session.sessionId }).audits).toEqual([]);
      await runtime.ingest({
        kind: "call", eventId: "call", sessionId: session.sessionId,
        toolCallId: "write", toolName: "write", input: { path: "edited.py" }, effect: { kind: "edit", files: ["edited.py"] },
      });
      await writeFile(join(root, "edited.py"), "NEEDLE\n");
      const deliveries = [
        ...await runtime.ingest({
          kind: "result", eventId: "result", sessionId: session.sessionId,
          toolCallId: "write", toolName: "write", output: "written",
        }),
        ...await runtime.ingest({ kind: "turn-end", eventId: "turn", sessionId: session.sessionId, text: "done" }),
      ];
      expect(deliveries).toEqual([expect.objectContaining({ content: expect.stringContaining("- `edited.py:1:1` — No needle [") })]);
      expect(audits.list({ sessionId: session.sessionId }).audits).toEqual([
        expect.objectContaining({ scope: "ai-output", status: "completed", paths: ["edited.py"] }),
      ]);
    } finally {
      await runtime.dispose();
      audits.close();
    }
  });

  it("steers and records nothing for what a Git command rewrote, in any session, and only its own line for a later edit", async () => {
    const root = await realpath(await temporaryDirectory());
    const databasePath = join(root, "rerail.sqlite");
    const git = (...args: string[]) =>
      execFileSync("git", ["-c", "user.name=Rerail", "-c", "user.email=rerail@local", ...args], { cwd: root, stdio: "ignore" });
    await writeFile(join(root, ".gitignore"), "rerail.sqlite*\nsessions/\n");
    await writeFile(join(root, "existing.py"), "safe\n");
    await writeFile(join(root, "removed.py"), "NEEDLE\n");
    git("init", "--quiet", "--initial-branch=main");
    // Git writes the files as committed, LF, though Git for Windows sets core.autocrlf=true for every repository.
    git("config", "core.autocrlf", "false");
    git("add", ".");
    git("commit", "--quiet", "-m", "seed");
    git("switch", "--quiet", "-c", "other");
    await writeFile(join(root, "existing.py"), "NEEDLE\nsafe\n");
    await writeFile(join(root, "added.py"), "NEEDLE\n");
    await rm(join(root, "removed.py"));
    git("add", ".");
    git("commit", "--quiet", "-m", "other");
    git("switch", "--quiet", "main");
    const runtime = new RerailRuntime({
      storageRoot: join(root, "sessions"), databasePath, workspaceRoot: root, autostart: false, embedder: testEmbedder,
      createAuditor: options => new NativeCodeRuleEnforcer(needleCatalog(), options),
    });
    const audits = new SqliteAuditStore(databasePath);
    const ran = { host: "omp" as const, sessionId: "ran-the-checkout", cwd: root };
    const other = { host: "omp" as const, sessionId: "only-browsed", cwd: root };
    const command = async (eventId: string, run: () => unknown) => {
      await runtime.ingest({
        kind: "call", eventId: `${eventId}-call`, sessionId: ran.sessionId, toolCallId: eventId, toolName: "bash", input: { command: "./run.sh" },
        effect: { kind: "command", command: "./run.sh", shell: "posix", background: false },
      });
      await run();
      return await runtime.ingest({
        kind: "result", eventId: `${eventId}-result`, sessionId: ran.sessionId, toolCallId: eventId, toolName: "bash", output: "",
      });
    };
    const turnEnd = (sessionId: string, eventId: string) => runtime.ingest({ kind: "turn-end", eventId, sessionId, text: "done" });
    try {
      for (const session of [ran, other]) {
        await runtime.ingest({ kind: "session-start", eventId: `${session.sessionId}-start`, session });
        await runtime.codeRulesOpened(session.sessionId);
        expect(await turnEnd(session.sessionId, `${session.sessionId}-baseline`)).toEqual([]);
      }

      expect(await command("checkout", () => git("checkout", "--quiet", "other"))).toEqual([]);
      expect(await turnEnd(ran.sessionId, "ran-turn")).toEqual([]);
      expect(await turnEnd(other.sessionId, "other-turn")).toEqual([]);
      for (const session of [ran, other]) expect(audits.list({ sessionId: session.sessionId }).audits).toEqual([]);

      const deliveries = await command("edit", () => writeFile(join(root, "existing.py"), "NEEDLE\nsafe\nNEEDLE\n"));
      const steered = deliveries.map(delivery => delivery.content).join("\n");
      expect(steered).toContain("- `existing.py:3:1` — No needle [");
      expect(steered).not.toContain("existing.py:1:1");
      expect(audits.list({ sessionId: ran.sessionId }).audits).toEqual([
        expect.objectContaining({ scope: "ai-output", status: "completed", paths: ["existing.py"] }),
      ]);
    } finally {
      await runtime.dispose();
      audits.close();
    }
  });

  it("ends a turn without waiting for the session-start repository audit, once the turn's edits are audited", async () => {
    vi.stubEnv("RERAIL_EXPERIMENTAL_FIRST_REPOSITORY_AUDIT", "1");
    const root = await realpath(await temporaryDirectory());
    const databasePath = join(root, "rerail.sqlite");
    // The session's evaluator attaches at once; the repository audit's own workspace waits for the gate.
    const attachments = gateStorageAttachments();
    const runtime = new RerailRuntime({
      storageRoot: join(root, "sessions"), databasePath, workspaceRoot: root, autostart: false, embedder: testEmbedder,
      createAuditor: options => new NativeCodeRuleEnforcer(needleCatalog(), options),
    });
    const audits = new SqliteAuditStore(databasePath);
    const session = { host: "omp" as const, sessionId: "turn", cwd: root };
    try {
      const start = runtime.ingest({ kind: "session-start", eventId: "start", session });
      await vi.waitFor(() => expect(attachments.workspaces).toHaveLength(1));
      attachments.workspaces[0]!.release();
      await start;
      await vi.waitFor(() => expect(attachments.workspaces).toHaveLength(2));
      await runtime.ingest({
        kind: "call", eventId: "call", sessionId: session.sessionId,
        toolCallId: "write", toolName: "write", input: { path: "edited.py" }, effect: { kind: "edit", files: ["edited.py"] },
      });
      await writeFile(join(root, "edited.py"), "NEEDLE\n");
      expect(await runtime.ingest({
        kind: "result", eventId: "result", sessionId: session.sessionId,
        toolCallId: "write", toolName: "write", output: "written",
      })).toEqual([expect.objectContaining({ content: expect.stringContaining("- `edited.py:1:1` — No needle [") })]);
      let ended = false;
      const turnEnd = runtime.ingest({ kind: "turn-end", eventId: "turn", sessionId: session.sessionId, text: "done" })
        .finally(() => { ended = true; });
      await vi.waitFor(() => expect(ended).toBe(true), { timeout: 3_000 });
      await turnEnd;
      expect(audits.list({ sessionId: session.sessionId }).audits).toEqual(expect.arrayContaining([
        expect.objectContaining({ scope: "repository", status: "running" }),
        expect.objectContaining({ scope: "ai-output", status: "completed", paths: ["edited.py"] }),
      ]));
    } finally {
      for (const workspace of attachments.workspaces) workspace.release();
      attachments.restore();
      await runtime.dispose();
      audits.close();
    }
  });

  it("closes a session only once its session-start repository audit has stopped", async () => {
    vi.stubEnv("RERAIL_EXPERIMENTAL_FIRST_REPOSITORY_AUDIT", "1");
    const root = await realpath(await temporaryDirectory());
    const databasePath = join(root, "rerail.sqlite");
    const attachments = gateStorageAttachments();
    const runtime = new RerailRuntime({
      storageRoot: join(root, "sessions"), databasePath, workspaceRoot: root, autostart: false, embedder: testEmbedder,
      createAuditor: options => new NativeCodeRuleEnforcer(needleCatalog(), options),
    });
    const audits = new SqliteAuditStore(databasePath);
    const session = { host: "omp" as const, sessionId: "closing", cwd: root };
    try {
      await runtime.ingest({ kind: "session-start", eventId: "start", session });
      await vi.waitFor(() => expect(attachments.workspaces).toHaveLength(1));
      attachments.workspaces[0]!.release();
      await vi.waitFor(() => expect(attachments.workspaces).toHaveLength(2));
      let closed = false;
      const closing = runtime.ingest({ kind: "session-end", eventId: "end", sessionId: session.sessionId })
        .finally(() => { closed = true; });
      // The audit is interrupted as the close begins; its own workspace still waits for the gate.
      await vi.waitFor(() => expect(audits.list({ sessionId: session.sessionId }).audits).toEqual(expect.arrayContaining([
        expect.objectContaining({ scope: "repository", status: "interrupted" }),
      ])));
      await new Promise<void>(resolve => setImmediate(resolve));
      expect(closed).toBe(false);
      attachments.workspaces[1]!.release();
      await closing;
      expect(closed).toBe(true);
    } finally {
      for (const workspace of attachments.workspaces) workspace.release();
      attachments.restore();
      await runtime.dispose();
      audits.close();
    }
  });

  it("marks a turn end and a later close in the session's history when its shell-write walk is still running", async () => {
    const root = await realpath(await temporaryDirectory());
    await writeFile(join(root, "a.py"), "before\n");
    const databasePath = join(root, "rerail.sqlite");
    const walk = Promise.withResolvers<void>();
    const actual = await vi.importActual<typeof FsPromises>("node:fs/promises");
    vi.mocked(opendir).mockImplementation(async (...args) => {
      if (args[0] === root) await walk.promise;
      return actual.opendir(...args);
    });
    const runtime = new RerailRuntime({
      storageRoot: join(root, "sessions"), databasePath, workspaceRoot: root, autostart: false, embedder: testEmbedder,
      discoveryWaitMs: 20,
      createAuditor: () => ({
        openWorkspace: async () => undefined,
        acceptsPath: () => true,
        auditGeneratedEdits: async (_sessionId, batch) => ({ revision: batch.revision, disposition: "continue", violations: [], failures: [] }),
        close: async () => undefined,
      }),
    });
    const reader = new SqliteSessionReader(databasePath);
    const session = { host: "omp" as const, sessionId: "partial", cwd: root };
    try {
      await runtime.ingest({ kind: "session-start", eventId: "start", session });
      await runtime.codeRulesOpened(session.sessionId);
      expect(await runtime.ingest({ kind: "turn-end", eventId: "turn", sessionId: session.sessionId, text: "" })).toEqual([]);
      await runtime.ingest({ kind: "session-end", eventId: "end", sessionId: session.sessionId });
      expect(reader.events(session.sessionId).filter(event => event.kind === "source-discovery-pending").map(event => event.payload))
        .toEqual([{ boundary: "turn" }, { boundary: "close" }]);
    } finally {
      walk.resolve();
      await runtime.dispose();
      reader.close();
      vi.mocked(opendir).mockRestore();
    }
  });

  describe("what a session's turn ends could not check", () => {
    const session = { host: "claude-code" as const, sessionId: "unread", cwd: "" };
    /**
     * A runtime over the session's folder `root` whose code rules read every file and find nothing, its home in `store`.
     * Its turn ends wait for their walks however long this machine takes, so each records its own walk's places.
     */
    function gapRuntime(root: string, store: string): RerailRuntime {
      return new RerailRuntime({
        storageRoot: join(store, "sessions"), databasePath: join(store, "rerail.sqlite"), workspaceRoot: root, autostart: false, embedder: testEmbedder,
        discoveryWaitMs: Number.POSITIVE_INFINITY,
        createAuditor: () => ({
          openWorkspace: async () => undefined,
          acceptsPath: () => true,
          auditGeneratedEdits: async (_sessionId, batch) => ({ revision: batch.revision, disposition: "continue", violations: [], failures: [] }),
          close: async () => undefined,
        }),
      });
    }
    async function opened(runtime: RerailRuntime, root: string, eventId = "start"): Promise<void> {
      await runtime.ingest({ kind: "session-start", eventId, session: { ...session, cwd: root } });
      await runtime.codeRulesOpened(session.sessionId);
    }
    const turnEnd = (runtime: RerailRuntime, turn: number) => runtime.ingest({ kind: "turn-end", eventId: `turn-${turn}`, sessionId: session.sessionId, text: "" });
    /** Each `source-discovery-gap` row of the session, in the order recorded: its payload and the bytes it takes. */
    function gapRows(store: string): Array<{ payload: unknown; bytes: number }> {
      const database = new Database(join(store, "rerail.sqlite"), { readonly: true });
      try {
        return database.prepare<[string], { payloadJson: string; bytes: number }>(
          "SELECT payload_json AS payloadJson, length(payload_json) + length(payload_v8) AS bytes FROM events WHERE session_id = ? AND kind = 'source-discovery-gap' ORDER BY sequence",
        ).all(session.sessionId).map(row => ({ payload: JSON.parse(row.payloadJson) as unknown, bytes: row.bytes }));
      } finally {
        database.close();
      }
    }
    const DESCRIPTIONS: Readonly<Record<string, string>> = { EACCES: "permission denied", EMFILE: "too many open files" };
    const denial = (folder: string, code = "EACCES") => `${code}: ${DESCRIPTIONS[code]}, opendir '${folder}'`;
    /**
     * Makes every walk fail to open each folder of `denied` (by its code there) as a folder the user may not read does.
     * With `released` (`releasedInOrder`), the denial of the folder at index i of `order` at its call k waits for it as
     * call i of round k, so the walks meet them in the orders it names. Returns each denial in the order the walks met
     * them: the folder's index in `order` and its call.
     */
    async function denyFolders(
      denied: ReadonlyMap<string, string>, order: readonly string[] = [], released?: ReleasedInOrder,
    ): Promise<ReadonlyArray<{ slot: number; call: number }>> {
      const actual = await vi.importActual<typeof FsPromises>("node:fs/promises");
      const calls = new Map<string, number>();
      const met: Array<{ slot: number; call: number }> = [];
      vi.mocked(opendir).mockImplementation(async (...args) => {
        const folder = String(args[0]);
        const code = denied.get(folder);
        if (code === undefined) return actual.opendir(...args);
        const call = calls.get(folder) ?? 0;
        calls.set(folder, call + 1);
        await released?.(call, order.indexOf(folder));
        met.push({ slot: order.indexOf(folder), call });
        throw Object.assign(new Error(denial(folder, code)), { code });
      });
      return met;
    }
    afterEach(() => {
      vi.mocked(opendir).mockRestore();
    });

    it("records each of ten places that stay unreadable once, over ten turn ends whose walks each meet them in another order", async () => {
      const root = await realpath(await temporaryDirectory());
      // Rerail's own files outside the session's folder, as its home is: the walk reads only the folder's.
      const store = await realpath(await temporaryDirectory());
      const folders = Array.from({ length: 10 }, (_, index) => join(root, `pkg${index}`));
      for (const folder of folders) {
        await mkdir(folder);
        await writeFile(join(folder, "a.py"), "a = 1\n");
      }
      const denied = new Map<string, string>();
      // Walk k ends folder k's denial first, then the next ones in turn: these ten orders are all the rounds give, so
      // ten turn ends meet each of them once.
      const orderOf = (walk: number) => folders.map((_, turn) => (turn + walk) % folders.length);
      const released = releasedInOrder(folders.length, orderOf);
      const met = await denyFolders(denied, folders, released);
      const runtime = gapRuntime(root, store);
      const reader = new SqliteSessionReader(join(store, "rerail.sqlite"));
      try {
        await opened(runtime, root);
        expect(await turnEnd(runtime, 0)).toEqual([]);
        for (const folder of folders) denied.set(folder, "EACCES");
        // The turn end's answer is what it was before: each place goes on the record, not to the agent.
        for (let turn = 1; turn <= folders.length; turn += 1) expect(await turnEnd(runtime, turn)).toEqual([]);
        const walks: number[][] = [];
        for (const { slot, call } of met) (walks[call] ??= []).push(slot);
        expect(walks).toEqual(folders.map((_, walk) => orderOf(walk)));
        expect(gapRows(store).map(row => row.payload)).toEqual(folders.map((folder, index) => ({ boundary: "turn", path: `pkg${index}`, reason: denial(folder) })));
        expect(reader.gaps(session.sessionId)).toMatchObject({ discoveryGaps: 10, uncheckedBoundaries: 0 });
      } finally {
        released.drain();
        await runtime.dispose();
        reader.close();
      }
    }, 60_000);

    it("records no second copy of a place whose files it saw, after the session reopens and after a restart", async () => {
      const root = await realpath(await temporaryDirectory());
      const store = await realpath(await temporaryDirectory());
      const locked = join(root, "locked");
      await mkdir(locked);
      await writeFile(join(locked, "a.py"), "x = 1\n");
      const denied = new Map<string, string>();
      await denyFolders(denied);
      const first = gapRuntime(root, store);
      try {
        await opened(first, root);
        await turnEnd(first, 1);
        denied.set(locked, "EACCES");
        await turnEnd(first, 2);
        expect(gapRows(store)).toHaveLength(1);
        await first.ingest({ kind: "session-end", eventId: "end", sessionId: session.sessionId });
        await opened(first, root, "start-again");
        await turnEnd(first, 3);
        expect(gapRows(store)).toHaveLength(1);
      } finally {
        await first.dispose();
      }
      // A restarted runtime's walk never saw the folder's files: the place is the same.
      const second = gapRuntime(root, store);
      try {
        await opened(second, root, "start-after-restart");
        await turnEnd(second, 4);
        expect(gapRows(store)).toHaveLength(1);
        expect(gapRows(store).map(row => row.payload)).toEqual([{ boundary: "turn", path: "locked", reason: denial(locked) }]);
      } finally {
        await second.dispose();
      }
    }, 60_000);

    // The session starts empty when its record cannot be read as it reopens, so its turn end tells the place again: the
    // record's own id for the place keeps it one row.
    it("records no second copy of a place when the session reopens and its record cannot be read", async () => {
      const root = await realpath(await temporaryDirectory());
      const store = await realpath(await temporaryDirectory());
      const locked = join(root, "locked");
      await mkdir(locked);
      await writeFile(join(locked, "a.py"), "x = 1\n");
      const denied = new Map<string, string>();
      await denyFolders(denied);
      const runtime = gapRuntime(root, store);
      const read = vi.spyOn(SqliteSessionStore.prototype, "discoveryGaps");
      try {
        await opened(runtime, root);
        await turnEnd(runtime, 1);
        denied.set(locked, "EACCES");
        await turnEnd(runtime, 2);
        expect(gapRows(store)).toHaveLength(1);
        await runtime.ingest({ kind: "session-end", eventId: "end", sessionId: session.sessionId });
        read.mockImplementationOnce(() => { throw new Error("SQLITE_BUSY: database is locked"); });
        await opened(runtime, root, "start-again");
        expect(read.mock.results.at(-1)?.type).toBe("throw");
        await turnEnd(runtime, 3);
        expect(gapRows(store).map(row => row.payload)).toEqual([{ boundary: "turn", path: "locked", reason: denial(locked) }]);
      } finally {
        read.mockRestore();
        await runtime.dispose();
      }
    }, 60_000);

    it("records a place that breaks at each of 200 turn ends as one short row of its own", async () => {
      const root = await realpath(await temporaryDirectory());
      const store = await realpath(await temporaryDirectory());
      const denied = new Map<string, string>();
      await denyFolders(denied);
      const runtime = gapRuntime(root, store);
      try {
        await opened(runtime, root);
        for (let turn = 1; turn <= 200; turn += 1) {
          const folder = join(root, `f${String(turn).padStart(3, "0")}`);
          await mkdir(folder);
          denied.set(folder, "EACCES");
          await turnEnd(runtime, turn);
        }
        const rows = gapRows(store);
        expect(rows).toHaveLength(200);
        expect(new Set(rows.map(row => JSON.stringify(row.payload))).size).toBe(200);
        // A row holds its own place, never one before it: its size does not grow with the places before it.
        const limit = 2 * (200 + root.length);
        expect(rows.filter(row => row.bytes > limit)).toEqual([]);
        expect(rows.reduce((sum, row) => sum + row.bytes, 0)).toBeLessThan(200 * limit);
      } finally {
        await runtime.dispose();
      }
    }, 120_000);

    it("records a place that breaks, heals and breaks again in one session once, and once more when it breaks for another reason", async () => {
      const root = await realpath(await temporaryDirectory());
      const store = await realpath(await temporaryDirectory());
      const locked = join(root, "locked");
      await mkdir(locked);
      const denied = new Map<string, string>();
      await denyFolders(denied);
      const runtime = gapRuntime(root, store);
      try {
        await opened(runtime, root);
        denied.set(locked, "EACCES");
        await turnEnd(runtime, 1);
        denied.delete(locked);
        await turnEnd(runtime, 2);
        denied.set(locked, "EACCES");
        await turnEnd(runtime, 3);
        expect(gapRows(store).map(row => row.payload)).toEqual([{ boundary: "turn", path: "locked", reason: denial(locked) }]);
        denied.set(locked, "EMFILE");
        await turnEnd(runtime, 4);
        expect(gapRows(store).map(row => row.payload)).toEqual([
          { boundary: "turn", path: "locked", reason: denial(locked) },
          { boundary: "turn", path: "locked", reason: denial(locked, "EMFILE") },
        ]);
      } finally {
        await runtime.dispose();
      }
    }, 60_000);

    const OVERSIZE = "Source exceeds 1000000 byte policy limit";
    /** An unlisted file past the byte limit: a file with no language is read as text, and this one is too large to read. */
    async function writeTooLarge(path: string): Promise<void> {
      await writeFile(path, "x\n".repeat(500_001));
    }
    /** Makes the store refuse every `source-discovery-gap` row while `refuse` holds, as a database that refuses a write does. */
    function refuseGapRows(store: string, refuse: boolean): void {
      const database = new Database(join(store, "rerail.sqlite"));
      try {
        database.exec(refuse
          ? "CREATE TRIGGER refuse_gap_rows BEFORE INSERT ON events WHEN NEW.kind = 'source-discovery-gap' BEGIN SELECT RAISE(ABORT, 'refused by the test'); END"
          : "DROP TRIGGER refuse_gap_rows");
      } finally {
        database.close();
      }
    }

    it(`records each of ${MAX_TOLD_AT_ONCE + 4} places a turn end meets, those past the first ${MAX_TOLD_AT_ONCE} at the next, an unlisted file too large to read among them`, async () => {
      const root = await realpath(await temporaryDirectory());
      const store = await realpath(await temporaryDirectory());
      const folders = Array.from({ length: MAX_TOLD_AT_ONCE + 3 }, (_, index) => join(root, `a${String(index).padStart(3, "0")}`));
      for (const folder of folders) await mkdir(folder);
      const denied = new Map<string, string>();
      await denyFolders(denied);
      const runtime = gapRuntime(root, store);
      const reader = new SqliteSessionReader(join(store, "rerail.sqlite"));
      try {
        await opened(runtime, root);
        await turnEnd(runtime, 0);
        for (const folder of folders) denied.set(folder, "EACCES");
        // After every folder in path order.
        await mkdir(join(root, "zz"));
        await writeTooLarge(join(root, "zz", "big.raw"));
        expect(await turnEnd(runtime, 1)).toEqual([]);
        expect(gapRows(store)).toHaveLength(MAX_TOLD_AT_ONCE);
        expect(await turnEnd(runtime, 2)).toEqual([]);
        expect(gapRows(store).map(row => (row.payload as { path?: string }).path)).toEqual([...folders.map(folder => basename(folder)), "zz/big.raw"]);
        expect(reader.gaps(session.sessionId)).toMatchObject({ discoveryGaps: MAX_TOLD_AT_ONCE + 4 });
      } finally {
        await runtime.dispose();
        reader.close();
      }
    }, 120_000);

    it("records at the next turn end what a turn end whose record write failed could not, an unlisted file too large to read among it", async () => {
      const root = await realpath(await temporaryDirectory());
      const store = await realpath(await temporaryDirectory());
      const locked = join(root, "locked");
      await mkdir(locked);
      const denied = new Map<string, string>();
      await denyFolders(denied);
      const runtime = gapRuntime(root, store);
      const stderr = vi.spyOn(process.stderr, "write").mockReturnValue(true);
      try {
        await opened(runtime, root);
        await turnEnd(runtime, 0);
        denied.set(locked, "EACCES");
        await writeTooLarge(join(root, "big.raw"));
        refuseGapRows(store, true);
        expect(await turnEnd(runtime, 1)).toEqual([]);
        expect(gapRows(store)).toEqual([]);
        expect(stderr).toHaveBeenCalledWith(expect.stringContaining("recording failed"));
        refuseGapRows(store, false);
        expect(await turnEnd(runtime, 2)).toEqual([]);
        expect(gapRows(store).map(row => row.payload)).toEqual([
          { boundary: "turn", path: "big.raw", reason: OVERSIZE },
          { boundary: "turn", path: "locked", reason: denial(locked) },
        ]);
      } finally {
        stderr.mockRestore();
        await runtime.dispose();
      }
    }, 60_000);

    /**
     * How many times the store is asked to record places (`recordDiscoveryGaps`) while `run` runs: none from a bridge that
     * read, as the session opened, that the record holds all it takes.
     */
    async function recordCalls(run: () => Promise<unknown>): Promise<number> {
      const record = vi.spyOn(SqliteSessionStore.prototype, "recordDiscoveryGaps");
      try {
        await run();
        return record.mock.calls.length;
      } finally {
        record.mockRestore();
      }
    }

    it(`records no place past the session's ${MAX_TOLD_GAPS} after the session reopens, nor after a restart, asks the store for none, and counts the places recorded and that it met more`, async () => {
      const root = await realpath(await temporaryDirectory());
      const store = await realpath(await temporaryDirectory());
      const folders = Array.from({ length: 1_500 }, (_, index) => join(root, `f${String(index).padStart(4, "0")}`));
      for (const folder of folders) await mkdir(folder);
      // Before the others in path order: a bridge that counted the session's places from 0 again would record these first.
      const earlier = Array.from({ length: 50 }, (_, index) => join(root, `a${String(index).padStart(2, "0")}`));
      for (const folder of earlier) await mkdir(folder);
      const denied = new Map<string, string>();
      await denyFolders(denied);
      const untold = { boundary: "turn", reason: `The walks could not check more than ${MAX_TOLD_GAPS} places; the rest are not recorded` };
      const first = gapRuntime(root, store);
      try {
        await opened(first, root);
        for (const folder of folders) denied.set(folder, "EACCES");
        for (let turn = 1; turn <= MAX_TOLD_GAPS / MAX_TOLD_AT_ONCE + 1; turn += 1) await turnEnd(first, turn);
        expect(gapRows(store)).toHaveLength(MAX_TOLD_GAPS + 1);
        expect(gapRows(store).at(-1)?.payload).toEqual(untold);
        for (const folder of earlier) denied.set(folder, "EACCES");
        await first.ingest({ kind: "session-end", eventId: "end", sessionId: session.sessionId });
        // The reopened session's bridge reads that the record holds all it takes: it asks the store for nothing more.
        expect(await recordCalls(async () => {
          await opened(first, root, "start-again");
          await turnEnd(first, 20);
        })).toBe(0);
        expect(gapRows(store)).toHaveLength(MAX_TOLD_GAPS + 1);
      } finally {
        await first.dispose();
      }
      const second = gapRuntime(root, store);
      const reader = new SqliteSessionReader(join(store, "rerail.sqlite"));
      try {
        expect(await recordCalls(async () => {
          await opened(second, root, "start-after-restart");
          for (let turn = 21; turn <= 22; turn += 1) await turnEnd(second, turn);
        })).toBe(0);
        expect(gapRows(store)).toHaveLength(MAX_TOLD_GAPS + 1);
        // The record that says the walks met more is no place: the count is of the places recorded, the first met.
        expect(reader.gaps(session.sessionId)).toMatchObject({ discoveryGaps: MAX_TOLD_GAPS, discoveryGapsMore: true });
        expect(reader.discoveryGaps(session.sessionId, 20).map(gap => gap.path)).toEqual(folders.slice(0, 20).map(folder => basename(folder)));
      } finally {
        await second.dispose();
        reader.close();
      }
    }, 180_000);

    /**
     * Removes the session's row, with every row that names it, in one commit of another connection, as a database put back
     * from a copy taken before the session began does.
     */
    function removeSessionRow(store: string): void {
      const database = new Database(join(store, "rerail.sqlite"));
      try {
        database.pragma("busy_timeout = 5000");
        database.transaction(() => {
          for (const table of ["events", "work_links", "steer_feedback", "audits", "audit_requests", "repository_audits", "policy_session_owners", "sessions"])
            database.prepare(`DELETE FROM ${table} WHERE session_id = ?`).run(session.sessionId);
        })();
      } finally {
        database.close();
      }
    }
    /** The session's row and its claim (`policy_session_owners`) as the database holds them. */
    function rowAndClaim(store: string): { session: unknown; claim: unknown } {
      const database = new Database(join(store, "rerail.sqlite"), { readonly: true });
      try {
        return {
          session: database.prepare("SELECT ended_at AS endedAt FROM sessions WHERE session_id = ?").get(session.sessionId),
          claim: database.prepare("SELECT delivery, active, token FROM policy_session_owners WHERE session_id = ?").get(session.sessionId),
        };
      } finally {
        database.close();
      }
    }
    // The turn end's own event puts a removed row back before the walk. A row removed while the walk runs is first found
    // gone by the first place's write, in the transaction that writes the turn end's places; the claim that the put-back
    // writes again goes through another connection, which would wait out the busy timeout behind that transaction. The
    // second place's write finds the row back, so the claim comes back only if the first place's put-back counts.
    it("writes the session's claim again at once when the first of a turn end's two places finds its row gone, and records each place once", async () => {
      const root = await realpath(await temporaryDirectory());
      const store = await realpath(await temporaryDirectory());
      const locked = join(root, "locked");
      const locked2 = join(root, "locked2");
      await mkdir(locked);
      await mkdir(locked2);
      const runtime = gapRuntime(root, store);
      const stderr = vi.spyOn(process.stderr, "write").mockReturnValue(true);
      try {
        await opened(runtime, root);
        await turnEnd(runtime, 1);
        const claimed = rowAndClaim(store);
        expect(claimed).toEqual({ session: { endedAt: null }, claim: expect.objectContaining({ active: 1 }) });
        const actual = await vi.importActual<typeof FsPromises>("node:fs/promises");
        let removals = 0;
        vi.mocked(opendir).mockImplementation(async (...args) => {
          const folder = String(args[0]);
          if (folder !== locked && folder !== locked2) return actual.opendir(...args);
          if (removals === 0) removeSessionRow(store);
          removals += 1;
          throw Object.assign(new Error(denial(folder)), { code: "EACCES" });
        });
        // If the claim write ran inside the discovery-gaps write transaction on this same thread, its second connection
        // would hit SQLITE_BUSY behind the open transaction, log a claim error, and leave `policy_session_owners` empty.
        expect(await turnEnd(runtime, 2)).toEqual([]);
        expect({ removed: removals > 0, ...rowAndClaim(store) }).toEqual({ removed: true, ...claimed });
        expect(gapRows(store).map(row => row.payload)).toEqual([
          { boundary: "turn", path: "locked", reason: denial(locked) },
          { boundary: "turn", path: "locked2", reason: denial(locked2) },
        ]);
        expect(stderr.mock.calls.map(([text]) => String(text)).filter(text => text.includes("claim"))).toEqual([]);
      } finally {
        stderr.mockRestore();
        await runtime.dispose();
      }
    }, 60_000);
  });

  it("passes how long the session's code-rule evaluator took to open to the timing log", async () => {
    const lines: string[] = [];
    const test = await fixture({ timingLog: line => lines.push(line) });
    try {
      expect(lines).toEqual([
        expect.stringMatching(/^rerail: code-rule evaluator of session session-1 opened in \d+ ms\n$/u),
      ]);
    } finally {
      await test.close();
    }
  });

  describe("a turn end's wait for the turn's own work", () => {
    /** The turn end's settle work takes `settleMilliseconds` of the (faked) clock; the rest of the runtime keeps real time. */
    async function turnEndLines(settleMilliseconds: number): Promise<string[]> {
      const root = await realpath(await temporaryDirectory());
      const settling = Promise.withResolvers<void>();
      const release = Promise.withResolvers<void>();
      const lines: string[] = [];
      const runtime = new RerailRuntime({
        storageRoot: join(root, "sessions"), databasePath: join(root, "rerail.sqlite"), workspaceRoot: root, autostart: false, embedder: testEmbedder,
        timingLog: line => lines.push(line),
        createAuditor: () => ({
          openWorkspace: async () => undefined,
          acceptsPath: () => true,
          auditGeneratedEdits: async (_sessionId, batch) => ({ revision: batch.revision, disposition: "continue", violations: [], failures: [] }),
          settleGeneratedEdits: async () => { settling.resolve(); await release.promise; },
          close: async () => undefined,
        }),
      });
      const session = { host: "omp" as const, sessionId: "slow-turn", cwd: root };
      try {
        await runtime.ingest({ kind: "session-start", eventId: "start", session });
        await runtime.codeRulesOpened(session.sessionId);
        vi.useFakeTimers({ toFake: ["performance"] });
        const turnEnd = runtime.ingest({ kind: "turn-end", eventId: "turn", sessionId: session.sessionId, text: "" });
        await settling.promise;
        vi.advanceTimersByTime(settleMilliseconds);
        release.resolve();
        await turnEnd;
        return lines.filter(line => line.includes("turn end"));
      } finally {
        release.resolve();
        vi.useRealTimers();
        await runtime.dispose();
      }
    }

    it("is written to the daemon log with how long it took and on what, once it exceeds a second", async () => {
      expect(await turnEndLines(1_100)).toEqual([
        expect.stringMatching(/^rerail: turn end of session slow-turn waited \d+ ms for generated-edit audits\n$/u),
      ]);
    });

    it("writes nothing when it is fast", async () => {
      expect(await turnEndLines(0)).toEqual([]);
    });
  });

  it("answers a turn end and closes the session when recording that its shell-write walk is still running fails", async () => {
    const root = await realpath(await temporaryDirectory());
    await writeFile(join(root, "a.py"), "before\n");
    const databasePath = join(root, "rerail.sqlite");
    const walk = Promise.withResolvers<void>();
    const actual = await vi.importActual<typeof FsPromises>("node:fs/promises");
    vi.mocked(opendir).mockImplementation(async (...args) => {
      if (args[0] === root) await walk.promise;
      return actual.opendir(...args);
    });
    const stderr = vi.spyOn(process.stderr, "write").mockReturnValue(true);
    const recordDiscoveryPending = vi.spyOn(SqliteSessionStore.prototype, "recordDiscoveryPending").mockImplementation(() => {
      throw new Error("database is locked");
    });
    const close = vi.fn(async () => undefined);
    const runtime = new RerailRuntime({
      storageRoot: join(root, "sessions"), databasePath, workspaceRoot: root, autostart: false, embedder: testEmbedder,
      discoveryWaitMs: 20,
      createAuditor: () => ({
        openWorkspace: async () => undefined,
        acceptsPath: () => true,
        auditGeneratedEdits: async (_sessionId, batch) => ({ revision: batch.revision, disposition: "continue", violations: [], failures: [] }),
        close,
      }),
    });
    const store = new SqliteSessionStore(databasePath);
    const session = { host: "omp" as const, sessionId: "unrecorded-partial", cwd: root };
    try {
      await runtime.ingest({ kind: "session-start", eventId: "start", session });
      await runtime.codeRulesOpened(session.sessionId);
      await expect(runtime.ingest({ kind: "turn-end", eventId: "turn", sessionId: session.sessionId, text: "" })).resolves.toEqual([]);
      await expect(runtime.ingest({ kind: "session-end", eventId: "end", sessionId: session.sessionId })).resolves.toEqual([]);
      expect(recordDiscoveryPending.mock.calls.map(([, boundary]) => boundary)).toEqual(["turn", "close"]);
      expect(close).toHaveBeenCalledTimes(1);
      expect(store.session(session.sessionId)).toMatchObject({ endedAt: expect.any(Number) });
    } finally {
      walk.resolve();
      await runtime.dispose();
      store.close();
      recordDiscoveryPending.mockRestore();
      stderr.mockRestore();
      vi.mocked(opendir).mockRestore();
    }
  });

  it("starts a session before its evaluator opens, and answers a tool call at once without code rules", async () => {
    const root = await realpath(await temporaryDirectory());
    const databasePath = join(root, "rerail.sqlite");
    // The evaluator's first walk lists the folder only once the result has answered. Run before it, the walk could find
    // the write inside the call's window, take it as the session's own and check it, and the result would carry that steer.
    const walk = Promise.withResolvers<void>();
    const actual = await vi.importActual<typeof FsPromises>("node:fs/promises");
    vi.mocked(opendir).mockImplementation(async (...args) => {
      if (args[0] === root) await walk.promise;
      return actual.opendir(...args);
    });
    const attachments = gateStorageAttachments();
    const runtime = new RerailRuntime({
      storageRoot: join(root, "sessions"), databasePath, workspaceRoot: root, autostart: false, embedder: testEmbedder,
      createAuditor: options => new NativeCodeRuleEnforcer(needleCatalog(), options),
    });
    const session = { host: "omp" as const, sessionId: "early", cwd: root };
    try {
      await runtime.ingest({ kind: "session-start", eventId: "start", session });
      // The session has started; its evaluator is still waiting to attach storage.
      await vi.waitFor(() => expect(attachments.workspaces).toHaveLength(1));
      expect(await runtime.ingest({ kind: "user-prompt", eventId: "prompt", sessionId: session.sessionId, text: "edit it" })).toEqual([]);
      // The call does not wait for the evaluator, so its edit is not checked when its result arrives either.
      expect(await runtime.ingest({
        kind: "call", eventId: "call", sessionId: session.sessionId,
        toolCallId: "write", toolName: "write", input: { path: "edited.py" }, effect: { kind: "edit", files: ["edited.py"] },
      })).toEqual([]);
      attachments.workspaces[0]!.release();
      await runtime.codeRulesOpened(session.sessionId);
      await writeFile(join(root, "edited.py"), "NEEDLE\n");
      expect(await runtime.ingest({
        kind: "result", eventId: "result", sessionId: session.sessionId,
        toolCallId: "write", toolName: "write", output: "written",
      })).toEqual([]);
    } finally {
      walk.resolve();
      for (const workspace of attachments.workspaces) workspace.release();
      attachments.restore();
      await runtime.dispose();
      vi.mocked(opendir).mockRestore();
    }
  });

  it("closes a session without waiting for its evaluator to open, and the evaluator releases itself once it has", async () => {
    const root = await realpath(await temporaryDirectory());
    const opening = Promise.withResolvers<void>();
    const entered = Promise.withResolvers<void>();
    const close = vi.fn(async () => undefined);
    const runtime = new RerailRuntime({
      storageRoot: join(root, "sessions"), databasePath: join(root, "rerail.sqlite"), workspaceRoot: root, autostart: false, embedder: testEmbedder,
      createAuditor: () => ({
        openWorkspace: async () => { entered.resolve(); await opening.promise; },
        acceptsPath: () => true,
        auditGeneratedEdits: async (_sessionId, batch) => ({ revision: batch.revision, disposition: "continue", violations: [], failures: [] }),
        close,
      }),
    });
    const store = new SqliteSessionStore(join(root, "rerail.sqlite"));
    const session = { host: "omp" as const, sessionId: "closing-while-opening", cwd: root };
    try {
      await runtime.ingest({ kind: "session-start", eventId: "start", session });
      await entered.promise;
      let closed = false;
      const closing = runtime.closeSession(session.sessionId).then(() => { closed = true; });
      // The evaluator is still held in `openWorkspace`: closing resolves without it.
      await vi.waitFor(() => expect(closed).toBe(true));
      await closing;
      expect(store.session(session.sessionId)).toMatchObject({ endedAt: expect.any(Number) });
      expect(close).not.toHaveBeenCalled();
      opening.resolve();
      await vi.waitFor(() => expect(close).toHaveBeenCalledTimes(1));
    } finally {
      opening.resolve();
      await runtime.dispose();
      store.close();
    }
    expect(close).toHaveBeenCalledTimes(1);
  });

  it("leaves the audits of a reopened session alone when the evaluator it replaced is released late", async () => {
    vi.stubEnv("RERAIL_EXPERIMENTAL_FIRST_REPOSITORY_AUDIT", "1");
    const root = await realpath(await temporaryDirectory());
    const databasePath = join(root, "rerail.sqlite");
    const attachments = gateStorageAttachments();
    const evaluators: NativeCodeRuleEnforcer[] = [];
    const firstClosed = Promise.withResolvers<void>();
    const runtime = new RerailRuntime({
      storageRoot: join(root, "sessions"), databasePath, workspaceRoot: root, autostart: false, embedder: testEmbedder,
      createAuditor: options => {
        const evaluator = new NativeCodeRuleEnforcer(needleCatalog(), options);
        if (evaluators.length === 0) {
          const close = evaluator.close.bind(evaluator);
          evaluator.close = async (...args) => { await close(...args); firstClosed.resolve(); };
        }
        evaluators.push(evaluator);
        return evaluator;
      },
    });
    const audits = new SqliteAuditStore(databasePath);
    const session = { host: "omp" as const, sessionId: "reopened", cwd: root };
    try {
      await runtime.ingest({ kind: "session-start", eventId: "start-1", session });
      await vi.waitFor(() => expect(attachments.workspaces).toHaveLength(1));
      // The first evaluator is still held in its storage attach: the session closes and its id starts again.
      await runtime.closeSession(session.sessionId);
      await runtime.ingest({ kind: "session-start", eventId: "start-2", session });
      await vi.waitFor(() => expect(attachments.workspaces).toHaveLength(2));
      attachments.workspaces[1]!.release();
      // The second session's evaluator has opened and its repository audit waits for the gate.
      await vi.waitFor(() => expect(attachments.workspaces).toHaveLength(3));
      expect(audits.list({ sessionId: session.sessionId }).audits).toEqual([expect.objectContaining({ scope: "repository", status: "running" })]);
      attachments.workspaces[0]!.release();
      await firstClosed.promise;
      expect(audits.list({ sessionId: session.sessionId }).audits).toEqual([expect.objectContaining({ scope: "repository", status: "running" })]);
      attachments.workspaces[2]!.release();
      await vi.waitFor(() => expect(audits.list({ sessionId: session.sessionId }).audits).toEqual([
        expect.objectContaining({ scope: "repository", status: "completed" }),
      ]));
      await runtime.ingest({
        kind: "call", eventId: "call", sessionId: session.sessionId,
        toolCallId: "write", toolName: "write", input: { path: "edited.py" }, effect: { kind: "edit", files: ["edited.py"] },
      });
      await writeFile(join(root, "edited.py"), "NEEDLE\n");
      expect(await runtime.ingest({
        kind: "result", eventId: "result", sessionId: session.sessionId,
        toolCallId: "write", toolName: "write", output: "written",
      })).toEqual([expect.objectContaining({ content: expect.stringContaining("- `edited.py:1:1` — No needle [") })]);
      expect(audits.list({ sessionId: session.sessionId }).audits).toEqual(expect.arrayContaining([
        expect.objectContaining({ scope: "ai-output", status: "completed", paths: ["edited.py"] }),
      ]));
      expect(audits.list({ sessionId: session.sessionId }).audits.filter(audit => audit.status === "interrupted")).toEqual([]);
    } finally {
      for (const workspace of attachments.workspaces) workspace.release();
      attachments.restore();
      await runtime.dispose();
      audits.close();
    }
  });

  it("leaves the audits of a session another runtime reopened alone when the evaluator the closed runtime left opening is released late", async () => {
    vi.stubEnv("RERAIL_EXPERIMENTAL_FIRST_REPOSITORY_AUDIT", "1");
    const root = await realpath(await temporaryDirectory());
    const databasePath = join(root, "rerail.sqlite");
    const attachments = gateStorageAttachments();
    const firstClosed = Promise.withResolvers<void>();
    let created = 0;
    const runtimeOptions = {
      storageRoot: join(root, "sessions"), databasePath, workspaceRoot: root, autostart: false, embedder: testEmbedder,
      createAuditor: (options: ConstructorParameters<typeof NativeCodeRuleEnforcer>[1]) => {
        const evaluator = new NativeCodeRuleEnforcer(needleCatalog(), options);
        if (created++ === 0) {
          const close = evaluator.close.bind(evaluator);
          evaluator.close = async (...args) => { await close(...args); firstClosed.resolve(); };
        }
        return evaluator;
      },
    };
    // The daemon makes one runtime per initialize: the second owns the session id once the first has closed it.
    const first = new RerailRuntime(runtimeOptions);
    const second = new RerailRuntime(runtimeOptions);
    const audits = new SqliteAuditStore(databasePath);
    const session = { host: "omp" as const, sessionId: "reopened-elsewhere", cwd: root };
    try {
      await first.ingest({ kind: "session-start", eventId: "start-1", session });
      await vi.waitFor(() => expect(attachments.workspaces).toHaveLength(1));
      // The first evaluator is still held in its storage attach; its runtime closes the session without waiting for it.
      await first.closeSession(session.sessionId);
      await second.ingest({ kind: "session-start", eventId: "start-2", session });
      await vi.waitFor(() => expect(attachments.workspaces).toHaveLength(2));
      attachments.workspaces[1]!.release();
      // The second runtime's evaluator has opened and its repository audit waits for the gate.
      await vi.waitFor(() => expect(attachments.workspaces).toHaveLength(3));
      expect(audits.list({ sessionId: session.sessionId }).audits).toEqual([expect.objectContaining({ scope: "repository", status: "running" })]);
      attachments.workspaces[0]!.release();
      await firstClosed.promise;
      expect(audits.list({ sessionId: session.sessionId }).audits).toEqual([expect.objectContaining({ scope: "repository", status: "running" })]);
      attachments.workspaces[2]!.release();
      await vi.waitFor(() => expect(audits.list({ sessionId: session.sessionId }).audits).toEqual([
        expect.objectContaining({ scope: "repository", status: "completed" }),
      ]));
    } finally {
      for (const workspace of attachments.workspaces) workspace.release();
      attachments.restore();
      await first.dispose();
      await second.dispose();
      audits.close();
    }
  });

  describe("a code-rule boundary reached while the evaluator is still opening (indexing)", () => {
    /** A runtime whose first evaluator is held in its storage attach. */
    async function openingFixture() {
      const root = await realpath(await temporaryDirectory());
      const databasePath = join(root, "rerail.sqlite");
      const attachments = gateStorageAttachments();
      const runtime = new RerailRuntime({
        storageRoot: join(root, "sessions"), databasePath, workspaceRoot: root, autostart: false, embedder: testEmbedder,
        createAuditor: options => new NativeCodeRuleEnforcer(needleCatalog(), options),
      });
      const audits = new SqliteAuditStore(databasePath);
      const reader = new SqliteSessionReader(databasePath);
      const session = { host: "omp" as const, sessionId: "slow-open", cwd: root };
      await runtime.ingest({ kind: "session-start", eventId: "start", session });
      await vi.waitFor(() => expect(attachments.workspaces).toHaveLength(1));
      const call = (toolCallId: string) => runtime.ingest({
        kind: "call", eventId: `call-${toolCallId}`, sessionId: session.sessionId, toolCallId, toolName: "write", input: { path: "edited.py" },
        effect: { kind: "edit", files: ["edited.py"] },
      });
      const result = (toolCallId: string) => runtime.ingest({
        kind: "result", eventId: `result-${toolCallId}`, sessionId: session.sessionId, toolCallId, toolName: "write", output: "written",
      });
      /** The steers the next event delivers, waiting for the audit that produces them. */
      const steers = async () => {
        let delivered: readonly AdapterDelivery[] = [];
        await vi.waitFor(async () => {
          delivered = await runtime.ingest({ kind: "user-prompt", eventId: `poll-${Math.random()}`, sessionId: session.sessionId, text: "continue" });
          expect(delivered).not.toEqual([]);
        }, { timeout: 15_000 });
        return delivered;
      };
      const close = async () => {
        for (const workspace of attachments.workspaces) workspace.release();
        attachments.restore();
        await runtime.dispose();
        audits.close();
        reader.close();
      };
      return { root, session, attachments, audits, reader, call, result, steers, runtime, close };
    }

    it("is answered at once without code rules and recorded in the session's history", async () => {
      const test = await openingFixture();
      try {
        // The evaluator never opens in this stretch: each boundary answers on its own, without waiting for it.
        expect(await test.call("write")).toEqual([]);
        await writeFile(join(test.root, "edited.py"), "NEEDLE\n");
        expect(await test.result("write")).toEqual([]);
        expect(await test.runtime.ingest({ kind: "turn-end", eventId: "turn", sessionId: test.session.sessionId, text: "done" })).toEqual([]);
        expect(test.reader.events(test.session.sessionId).filter(event => event.kind === "code-rules-pending").map(event => event.payload))
          .toEqual([{ boundary: "call" }, { boundary: "result" }, { boundary: "turn-end" }]);
        expect(test.audits.list({ sessionId: test.session.sessionId }).audits).toEqual([]);
        test.attachments.workspaces[0]!.release();
        // Opened: the call it answered is not begun or finished late. The evaluator's first walk still sees the file
        // changed while it ran, and the call's window, opened as it was answered, makes the change the session's own.
        expect(await test.steers()).toEqual([expect.objectContaining({ content: expect.stringContaining("- `edited.py:1:1` — No needle [") })]);

      } finally { await test.close(); }
    });

    // The evaluator's window of such a call names the files its tool names: a later call's capture of one of them is
    // then no earlier state the walk could take the call's edit as (`CodeRuleBridge.unwatchedCall`).
    it("opens the window of a call it answered while indexing with the tool's input", async () => {
      const test = await openingFixture();
      const windows = vi.spyOn(CodeRuleBridge.prototype, "unwatchedCall");
      try {
        await test.call("write");
        expect(windows).toHaveBeenCalledWith("write", expect.objectContaining({ effect: { kind: "edit", files: ["edited.py"] }, input: { path: "edited.py" } }));
      } finally {
        windows.mockRestore();
        await test.close();
      }
    });

    it("does not check at its result the edit of a call it answered while indexing, even once the evaluator has opened", async () => {
      const test = await openingFixture();
      // The evaluator's first walk lists the folder only once the result has answered: run before it, the walk could
      // find the write inside the call's window and check it as the session's own, and the result would carry that steer.
      const walk = Promise.withResolvers<void>();
      const actual = await vi.importActual<typeof FsPromises>("node:fs/promises");
      vi.mocked(opendir).mockImplementation(async (...args) => {
        if (args[0] === test.root) await walk.promise;
        return actual.opendir(...args);
      });
      try {
        expect(await test.call("write")).toEqual([]);
        test.attachments.workspaces[0]!.release();
        await test.runtime.codeRulesOpened(test.session.sessionId);
        await writeFile(join(test.root, "edited.py"), "NEEDLE\n");
        expect(await test.result("write")).toEqual([]);
      } finally {
        walk.resolve();
        await test.close();
        vi.mocked(opendir).mockRestore();
      }
    });
  });

  describe("a Claude Code session reopened while its rules open again", () => {
    /** The case's fixture (`reopenedFixture`), closed once the case ends. */
    let fixture: { close(): Promise<void> } | undefined;
    // However the case ends: one that times out never reaches its own last lines, and the next case must not start
    // under its faked setTimeout, its storage gate or its runtimes. This runs before the file's temporary folders are
    // removed, which Windows refuses while the runtimes still hold their database and Git processes there.
    afterEach(async () => {
      await fixture?.close();
      fixture = undefined;
    });

    /** The steer the needle rule gives for `file`. */
    const needle = (file: string) => expect.objectContaining({ content: expect.stringContaining(`- \`${file}:1:1\` — No needle [`) });

    /**
     * A Claude Code session whose rules opened, then a runtime of its own: `restart` gives the session to a second one,
     * as a daemon restart does. `reopen` sends the person's prompt to `runtime` after the idle close, which opens the
     * session again; either way its rules then stay held in their storage attach until the test releases them. It is
     * closed once the case ends (`fixture`).
     */
    async function reopenedFixture() {
      const root = await realpath(await temporaryDirectory());
      const databasePath = join(root, "rerail.sqlite");
      const attachments = gateStorageAttachments();
      attachments.gated = false;
      // The engine service's store of suspended sessions: the idle close keeps the session's owner claim there, and its
      // reopen takes it back.
      const suspended = new Map<string, SessionSuspension>();
      const runtimes = [0, 1].map(() => new RerailRuntime({
        storageRoot: join(root, "sessions"), databasePath, workspaceRoot: root, autostart: false, embedder: testEmbedder,
        createAuditor: options => new NativeCodeRuleEnforcer(needleCatalog(), options),
        suspendedSessions: {
          keep: suspension => void suspended.set(suspension.descriptor.sessionId, suspension),
          get: sessionId => suspended.get(sessionId),
          take: sessionId => {
            const suspension = suspended.get(sessionId);
            suspended.delete(sessionId);
            return suspension;
          },
        },
      }));
      let runtime = runtimes[0]!;
      const reader = new SqliteSessionReader(databasePath);
      const session = { host: "claude-code" as const, sessionId: "reopened", cwd: root };
      // A session a restarted runtime opens builds that runtime's rules first, which takes seconds on a busy machine.
      const reopened = async () => {
        await vi.waitFor(() => expect(attachments.workspaces).toHaveLength(2), { timeout: 20_000 });
      };
      const ids = { sessionId: session.sessionId, session };
      const test = {
        root, attachments,
        get runtime() { return runtime; },
        call: (toolCallId: string, toolName: string, input: unknown) =>
          runtime.ingest({ kind: "call", eventId: `call-${toolCallId}`, ...ids, toolCallId, toolName, input, effect: effectOf(toolName, input) }),
        result: (toolCallId: string, toolName: string) =>
          runtime.ingest({ kind: "result", eventId: `result-${toolCallId}`, ...ids, toolCallId, toolName, output: "done" }),
        write: (toolCallId: string, file: string) => test.call(toolCallId, "Write", { file_path: join(root, file), content: "NEEDLE\n" }),
        read: async (toolCallId: string, file: string) => [
          ...await test.call(toolCallId, "Read", { file_path: join(root, file) }), ...await test.result(toolCallId, "Read"),
        ],
        /** The boundaries the session's history counts as answered before its code rules were running. */
        rulesPending: () => reader.events(session.sessionId).filter(event => event.kind === "code-rules-pending").map(event => event.payload),
        turnEnd: (eventId: string) => runtime.ingest({ kind: "turn-end", eventId, sessionId: session.sessionId, text: "done" }),
        /** The person's prompt after the idle close opens the session again. */
        reopen: async () => {
          expect(await runtime.closeIdleSession(session.sessionId)).toMatchObject({ kind: "suspended" });
          attachments.gated = true;
          await runtime.ingest({ kind: "user-prompt", eventId: "prompt", ...ids, text: "go on" });
          await reopened();
        },
        /**
         * The daemon restarts: the second runtime takes the session, which its next event, `next`, opens again; `answer`
         * is that event's answer, still to come.
         */
        restart: async (next: () => Promise<readonly AdapterDelivery[]>) => {
          await runtime.closeSession(session.sessionId);
          attachments.gated = true;
          runtime = runtimes[1]!;
          const answer = next();
          await reopened();
          return { answer };
        },
        /**
         * The answer of `boundary`, begun under faked timers, once its wait for the rules has run out: faked time runs
         * on until it answers, and the rules stay held.
         */
        outwaited: async (boundary: Promise<readonly AdapterDelivery[]>) => {
          let answered = false;
          const settled = () => { answered = true; };
          void boundary.then(settled, settled);
          await vi.waitFor(async () => {
            await vi.advanceTimersByTimeAsync(60_000);
            expect(answered).toBe(true);
          }, { timeout: 10_000 });
          return await boundary;
        },
        close: async () => {
          for (const workspace of attachments.workspaces) workspace.release();
          // A boundary a regression left waiting on a faked bound answers before its runtime is disposed.
          if (vi.isFakeTimers()) await vi.advanceTimersByTimeAsync(60_000);
          vi.useRealTimers();
          attachments.restore();
          for (const each of runtimes) await each.dispose();
          reader.close();
        },
      };
      fixture = test;
      await runtime.ingest({ kind: "session-start", eventId: "start", session });
      await runtime.codeRulesOpened(session.sessionId);
      await test.turnEnd("baseline");
      return test;
    }

    it("waits at its first tool call for its rules, so the edit's steer rides its own result", async () => {
      const test = await reopenedFixture();
      // The daemon's idle close: the next event, the person's prompt, opens the session again, and its rules with it.
      await test.reopen();
      const call = test.write("write", "edited.py");
      // The call waits for the rules; their storage attaches once the test lets it.
      test.attachments.workspaces[1]!.release();
      expect(await call).toEqual([]);
      await writeFile(join(test.root, "edited.py"), "NEEDLE\n");
      expect(await test.result("write", "Write")).toEqual([needle("edited.py")]);
    }, 30_000);

    it("answers a call that writes nothing, and its result, while its rules open, and still waits at its first edit", async () => {
      const test = await reopenedFixture();
      await test.reopen();
      // The bound never fires here, so a boundary that waited for the rules would not answer.
      vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
      expect(await test.read("read", "edited.py")).toEqual([]);
      vi.useRealTimers();
      // The read spent nothing: the edit's call still waits, and its steer rides its own result.
      const call = test.write("write", "edited.py");
      test.attachments.workspaces[1]!.release();
      expect(await call).toEqual([]);
      await writeFile(join(test.root, "edited.py"), "NEEDLE\n");
      expect(await test.result("write", "Write")).toEqual([needle("edited.py")]);
      // The read skipped no check, so the session's history counts no boundary its code rules were not running at.
      expect(test.rulesPending()).toEqual([]);
    }, 30_000);

    it("waits at its first shell command for its rules, so what the command wrote is steered at the command's own result", async () => {
      const test = await reopenedFixture();
      await test.reopen();
      const call = test.call("command", "Bash", { command: "printf 'NEEDLE\\n' > ran.py" });
      test.attachments.workspaces[1]!.release();
      expect(await call).toEqual([]);
      // The command runs once its call is answered.
      await writeFile(join(test.root, "ran.py"), "NEEDLE\n");
      expect(await test.result("command", "Bash")).toEqual([needle("ran.py")]);
      expect(test.rulesPending()).toEqual([]);
    }, 30_000);

    it("waits its bound out once: no later tool call or result of the opening waits again, and what they skipped is checked once the rules open", async () => {
      const test = await reopenedFixture();
      await test.reopen();
      vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
      // The call waits for the rules within the bound, and the bound runs out before they open.
      expect(await test.outwaited(test.write("first", "first.py"))).toEqual([]);
      await writeFile(join(test.root, "first.py"), "NEEDLE\n");
      // Each later tool call and result answers with the bound never firing again.
      expect(await test.result("first", "Write")).toEqual([]);
      expect(await test.read("read", "first.py")).toEqual([]);
      expect(await test.write("second", "second.py")).toEqual([]);
      await writeFile(join(test.root, "second.py"), "NEEDLE\n");
      expect(await test.result("second", "Write")).toEqual([]);
      expect(await test.call("command", "Bash", { command: "make" })).toEqual([]);
      expect(await test.result("command", "Bash")).toEqual([]);
      vi.useRealTimers();
      // The edits and the command went without the checks of their results, and the history counts each; the read
      // skipped none.
      expect(test.rulesPending()).toEqual([
        { boundary: "call" }, { boundary: "result" }, { boundary: "call" }, { boundary: "result" },
        { boundary: "call" }, { boundary: "result" },
      ]);
      test.attachments.workspaces[1]!.release();
      await test.runtime.codeRulesOpened("reopened");
      // The first pass once they are open checks both edits, and the turn's end carries their steers.
      expect(await test.turnEnd("turn")).toEqual(expect.arrayContaining([needle("first.py"), needle("second.py")]));
    }, 30_000);

    it("still waits at the turn's end once a tool call waited its bound out, so the turn's steers reach the agent in that turn", async () => {
      const test = await reopenedFixture();
      await test.reopen();
      vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
      expect(await test.outwaited(test.write("first", "first.py"))).toEqual([]);
      await writeFile(join(test.root, "first.py"), "NEEDLE\n");
      expect(await test.result("first", "Write")).toEqual([]);
      vi.useRealTimers();
      // The rules open while the turn's end waits for them, and its answer carries the skipped edit's steer.
      const stop = test.turnEnd("turn");
      test.attachments.workspaces[1]!.release();
      expect(await stop).toEqual([needle("first.py")]);
    }, 30_000);

    it("waits at the result of an edit whose call its ledger held across a daemon restart, so the edit is steered there", async () => {
      const test = await reopenedFixture();
      expect(await test.write("write", "edited.py")).toEqual([]);
      await writeFile(join(test.root, "edited.py"), "NEEDLE\n");
      // The person allows the write after the daemon restarted: its result opens the session again.
      const { answer } = await test.restart(() => test.result("write", "Write"));
      test.attachments.workspaces[1]!.release();
      expect(await answer).toEqual([needle("edited.py")]);
    }, 30_000);

    it("waits at the turn's end, so an edit by a tool Rerail does not know as a writer is steered in the same turn", async () => {
      const test = await reopenedFixture();
      await test.reopen();
      vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
      const input = { target: "edited.py" };
      expect(await test.call("mcp", "mcp__files__save", input)).toEqual([]);
      await writeFile(join(test.root, "edited.py"), "NEEDLE\n");
      expect(await test.result("mcp", "mcp__files__save")).toEqual([]);
      vi.useRealTimers();
      const stop = test.turnEnd("turn");
      test.attachments.workspaces[1]!.release();
      expect(await stop).toEqual([needle("edited.py")]);
    }, 30_000);
  });


  // #623, #1425, #1439, #1458: a new session's rules open after its start (the storage attach, and the checkout's first
  // `.rerail` run, up to 5 s); its first edits used to go unchecked at their own result and be steered a turn late.
  describe("a Claude Code session's first start while its rules open", () => {
    let fixture: { close(): Promise<void> } | undefined;
    afterEach(async () => {
      await fixture?.close();
      fixture = undefined;
    });

    /** The steer the needle rule gives for `file` at `line`. */
    const needleAt = (file: string, line: number) => expect.objectContaining({ content: expect.stringContaining(`- \`${file}:${line}:1\` — No needle [`) });

    /** A Claude Code session just started, its rules held in their storage attach until the test releases them. */
    async function startingFixture() {
      const root = await realpath(await temporaryDirectory());
      const databasePath = join(root, "rerail.sqlite");
      const attachments = gateStorageAttachments();
      const runtime = new RerailRuntime({
        storageRoot: join(root, "sessions"), databasePath, workspaceRoot: root, autostart: false, embedder: testEmbedder,
        createAuditor: options => new NativeCodeRuleEnforcer(needleCatalog(), options),
      });
      const reader = new SqliteSessionReader(databasePath);
      const session = { host: "claude-code" as const, sessionId: "first-start", cwd: root };
      const ids = { sessionId: session.sessionId, session };
      const test = {
        root, attachments, runtime,
        start: async () => {
          await runtime.ingest({ kind: "session-start", eventId: "start", session });
          await vi.waitFor(() => expect(attachments.workspaces).toHaveLength(1));
        },
        call: (toolCallId: string, toolName: string, input: unknown, signal?: AbortSignal) => runtime.ingest(
          { kind: "call", eventId: `call-${toolCallId}`, ...ids, toolCallId, toolName, input, effect: effectOf(toolName, input) },
          signal === undefined ? {} : { signal },
        ),
        result: (toolCallId: string, toolName: string) =>
          runtime.ingest({ kind: "result", eventId: `result-${toolCallId}`, ...ids, toolCallId, toolName, output: "done" }),
        write: (toolCallId: string, file: string, content = "NEEDLE\n") => test.call(toolCallId, "Write", { file_path: join(root, file), content }),
        turnEnd: (eventId: string) => runtime.ingest({ kind: "turn-end", eventId, sessionId: session.sessionId, text: "done" }),
        /** The boundaries the session's history counts as answered before its code rules were running. */
        rulesPending: () => reader.events(session.sessionId).filter(event => event.kind === "code-rules-pending").map(event => event.payload),
        close: async () => {
          for (const workspace of attachments.workspaces) workspace.release();
          if (vi.isFakeTimers()) await vi.advanceTimersByTimeAsync(60_000);
          vi.useRealTimers();
          attachments.restore();
          await runtime.dispose();
          reader.close();
        },
      };
      fixture = test;
      return test;
    }

    it("waits at its first edit for its rules, so the edit's steer rides its own result", async () => {
      const test = await startingFixture();
      await test.start();
      const call = test.write("write", "edited.py");
      test.attachments.workspaces[0]!.release();
      expect(await call).toEqual([]);
      await writeFile(join(test.root, "edited.py"), "NEEDLE\n");
      expect(await test.result("write", "Write")).toEqual([needleAt("edited.py", 1)]);
      expect(test.rulesPending()).toEqual([]);
    }, 30_000);

    it("waits at its first shell command, so what the command wrote is steered at the command's own result", async () => {
      const test = await startingFixture();
      await test.start();
      const call = test.call("command", "Bash", { command: "printf 'NEEDLE\\n' > ran.py" });
      test.attachments.workspaces[0]!.release();
      expect(await call).toEqual([]);
      await writeFile(join(test.root, "ran.py"), "NEEDLE\n");
      expect(await test.result("command", "Bash")).toEqual([needleAt("ran.py", 1)]);
      expect(test.rulesPending()).toEqual([]);
    }, 30_000);

    // #1439: the late check of an edit made before the rules opened kept every finding in the file.
    it("reports only the lines its first edit changed, not a finding the file held before the session", async () => {
      const test = await startingFixture();
      await writeFile(join(test.root, "edited.py"), "NEEDLE\nx = 1\n");
      await test.start();
      const content = "NEEDLE\nx = 1\nNEEDLE\n";
      const call = test.write("write", "edited.py", content);
      test.attachments.workspaces[0]!.release();
      expect(await call).toEqual([]);
      await writeFile(join(test.root, "edited.py"), content);
      const steers = await test.result("write", "Write");
      expect(steers).toEqual([needleAt("edited.py", 3)]);
      expect(steers[0]!.content).not.toContain("edited.py:1:1");
    }, 30_000);

    // The case 05af1bfdf found on #665: a call the daemon takes up only after its tool wrote, as when its hook gave up
    // while the rules opened. Its files then hold the tool's write, which is no "before". The hook gives up once the call
    // waits for the rules (the first to listen for it), and the tool writes at once, before the call goes on.
    it("still checks the edit of a call its hook gave up on while the rules opened, after the tool wrote", async () => {
      const test = await startingFixture();
      await test.start();
      const hook = new AbortController();
      const waiting = Promise.withResolvers<void>();
      const listen = hook.signal.addEventListener.bind(hook.signal);
      vi.spyOn(hook.signal, "addEventListener").mockImplementation((...args) => {
        listen(...args);
        if (args[0] === "abort") waiting.resolve();
      });
      const call = test.call("write", "Write", { file_path: join(test.root, "made.py"), content: "NEEDLE\r\n" }, hook.signal);
      await waiting.promise;
      hook.abort();
      await writeFile(join(test.root, "made.py"), "NEEDLE\r\n");
      // The call goes on without the rules, which open seconds later (`RULES_OPEN_WAIT_MS`): their first walk finds the write.
      expect(await call).toEqual([]);
      test.attachments.workspaces[0]!.release();
      const told = [...await test.result("write", "Write"), ...await test.turnEnd("turn")];
      expect(told).toEqual([needleAt("made.py", 1)]);
    }, 30_000);

    it("answers a read while its rules open, and still waits at its first edit", async () => {
      const test = await startingFixture();
      await test.start();
      vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
      expect([
        ...await test.call("read", "Read", { file_path: join(test.root, "edited.py") }), ...await test.result("read", "Read"),
      ]).toEqual([]);
      vi.useRealTimers();
      const call = test.write("write", "edited.py");
      test.attachments.workspaces[0]!.release();
      expect(await call).toEqual([]);
      await writeFile(join(test.root, "edited.py"), "NEEDLE\n");
      expect(await test.result("write", "Write")).toEqual([needleAt("edited.py", 1)]);
      expect(test.rulesPending()).toEqual([]);
    }, 30_000);

    it("waits its bound out once, and its turn's end still waits, so the turn's steer reaches the agent in that turn", async () => {
      const test = await startingFixture();
      await test.start();
      vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
      const first = test.write("first", "first.py");
      let answered = false;
      void first.finally(() => { answered = true; });
      await vi.waitFor(async () => {
        await vi.advanceTimersByTimeAsync(60_000);
        expect(answered).toBe(true);
      }, { timeout: 10_000 });
      expect(await first).toEqual([]);
      await writeFile(join(test.root, "first.py"), "NEEDLE\n");
      expect(await test.result("first", "Write")).toEqual([]);
      vi.useRealTimers();
      expect(test.rulesPending()).toEqual([{ boundary: "call" }, { boundary: "result" }]);
      const stop = test.turnEnd("turn");
      test.attachments.workspaces[0]!.release();
      expect(await stop).toEqual([needleAt("first.py", 1)]);
    }, 30_000);
  });

  it("keeps a session whose evaluator cannot open, and records why its code rules are off", async () => {
    const root = await realpath(await temporaryDirectory());
    const databasePath = join(root, "rerail.sqlite");
    vi.spyOn(CodeRuleBridge.prototype, "openWorkspace").mockRejectedValueOnce(new Error("Workspace unavailable"));
    const runtime = new RerailRuntime({
      storageRoot: join(root, "sessions"), databasePath, workspaceRoot: root, autostart: false, embedder: testEmbedder,
      createAuditor: options => new NativeCodeRuleEnforcer(needleCatalog(), options),
    });
    const audits = new SqliteAuditStore(databasePath);
    const session = { host: "omp" as const, sessionId: "unopened", cwd: root };
    try {
      await runtime.ingest({ kind: "session-start", eventId: "start", session });
      await runtime.ingest({
        kind: "call", eventId: "call", sessionId: session.sessionId,
        toolCallId: "write", toolName: "write", input: { path: "edited.py" }, effect: { kind: "edit", files: ["edited.py"] },
      });
      await writeFile(join(root, "edited.py"), "NEEDLE\n");
      expect(await runtime.ingest({
        kind: "result", eventId: "result", sessionId: session.sessionId,
        toolCallId: "write", toolName: "write", output: "written",
      })).toEqual([]);
      // No OMP boundary waits for the evaluator (`RulesWait` `none`): its failure is recorded once its open has settled.
      await runtime.codeRulesOpened(session.sessionId);
      expect(audits.list({ sessionId: session.sessionId }).audits).toEqual([
        expect.objectContaining({
          status: "failed",
          failures: [expect.objectContaining({ clauseId: "catalog", code: "adapter-error", message: "Workspace unavailable" })],
        }),
      ]);
    } finally {
      await runtime.dispose();
      audits.close();
      vi.restoreAllMocks();
    }
  });

  it("closes a session whose evaluator cannot open even when recording why fails", async () => {
    const root = await realpath(await temporaryDirectory());
    const databasePath = join(root, "rerail.sqlite");
    const stderr = vi.spyOn(process.stderr, "write").mockReturnValue(true);
    const start = vi.spyOn(SqliteAuditStore.prototype, "start").mockImplementation(() => {
      throw new Error("database is locked");
    });
    const unhandled: unknown[] = [];
    const onUnhandled = (reason: unknown): void => { unhandled.push(reason); };
    process.on("unhandledRejection", onUnhandled);
    const runtime = new RerailRuntime({
      storageRoot: join(root, "sessions"), databasePath, workspaceRoot: root, autostart: false, embedder: testEmbedder,
      createAuditor: () => ({
        openWorkspace: async () => { throw new Error("Workspace unavailable"); },
        acceptsPath: () => true,
        auditGeneratedEdits: async (_sessionId, batch) => ({ revision: batch.revision, disposition: "continue", violations: [], failures: [] }),
        close: async () => undefined,
      }),
    });
    const store = new SqliteSessionStore(databasePath);
    const session = { host: "omp" as const, sessionId: "unrecorded-failure", cwd: root };
    try {
      await runtime.ingest({ kind: "session-start", eventId: "start", session });
      // No OMP boundary waits for the evaluator (`RulesWait` `none`): the session ends once its open has failed.
      await runtime.codeRulesOpened(session.sessionId);
      await expect(runtime.ingest({ kind: "session-end", eventId: "end", sessionId: session.sessionId })).resolves.toEqual([]);
      expect(start).toHaveBeenCalled();
      expect(store.session(session.sessionId)).toMatchObject({ endedAt: expect.any(Number) });
      // The session is gone from the runtime: a later event for it no longer finds it.
      await expect(runtime.ingest({ kind: "user-prompt", eventId: "late", sessionId: session.sessionId, text: "late" })).rejects.toThrow();
      // A rejection is reported to the handler only once a macrotask has passed.
      await new Promise<void>(resolve => setImmediate(resolve));
      expect(unhandled).toEqual([]);
      expect(stderr).toHaveBeenCalledWith(expect.stringContaining("recording failed: database is locked"));
    } finally {
      process.off("unhandledRejection", onUnhandled);
      await runtime.dispose();
      store.close();
      start.mockRestore();
      stderr.mockRestore();
    }
  });

  it("keeps a buffered violation across an unchanged turn checkpoint", async () => {
    const test = await fixture();
    try {
      await test.steerDelivery.requestSteer(test.session.sessionId, "steer", "Use the query plan", {
        revision: 0, scope: ["route.py"], background: true,
      });
      const deliveries = await test.runtime.ingest({
        kind: "turn-end", eventId: "turn", sessionId: test.session.sessionId, text: "done",
      });
      expect(deliveries).toEqual([expect.objectContaining({ content: "Use the query plan" })]);
      expect(await test.poll()).toEqual([]);
    } finally { await test.close(); }
  });

  it("hands a polling host no steer while the repository is stopped, and the held steer once restarted", async () => {
    const test = await fixture({ startGate: true });
    try {
      await test.steerDelivery.requestSteer(test.session.sessionId, "steer", "Use the query plan", {
        revision: 0, scope: ["route.py"], background: true,
      });
      stopTestRepository(test.root, test.databasePath);
      expect(await test.runtime.collectDeliveries(test.session.sessionId)).toEqual([]);
      startTestRepository(test.root, test.databasePath);
      expect(await test.runtime.collectDeliveries(test.session.sessionId)).toEqual([
        expect.objectContaining({ content: "Use the query plan" }),
      ]);
    } finally { await test.close(); }
  });

  it("pushes nothing when the repository is stopped while the delivery is being recorded", async () => {
    const pushed: AdapterDelivery[] = [];
    const test = await fixture({ host: "omp", startGate: true, deliverBackground: async delivery => { pushed.push(delivery); } });
    const record = test.runtime.persistDelivery.bind(test.runtime);
    const recorded = Promise.withResolvers<void>();
    test.runtime.persistDelivery = async delivery => {
      await record(delivery);
      stopTestRepository(test.root, test.databasePath);
      recorded.resolve();
    };
    try {
      await test.steerDelivery.requestSteer(test.session.sessionId, "steer", "Use the query plan", {
        revision: 0, scope: ["route.py"], background: true,
      });
      await recorded.promise;
      // The steer follows the ledger write within the same task chain; one macrotask lets it run.
      const handedOff = Promise.withResolvers<void>();
      setImmediate(handedOff.resolve);
      await handedOff.promise;
      expect(pushed).toEqual([]);
    } finally { await test.close(); }
  });

  it("invalidates only results depending on a changed source", async () => {
    const test = await fixture();
    try {
      await test.runtime.ingest({
        kind: "call", eventId: "call", sessionId: test.session.sessionId,
        toolCallId: "write-b", toolName: "write", input: { path: "b.py" }, effect: { kind: "edit", files: ["b.py"] },
      });
      await test.steerDelivery.requestSteer(test.session.sessionId, "steer", "Finding in A", { revision: 0, scope: ["a.py"] });
      await test.steerDelivery.requestSteer(test.session.sessionId, "steer", "Old finding in B", { revision: 0, scope: ["b.py"] });
      await test.steerDelivery.requestSteer(test.session.sessionId, "steer", "Old cross-file finding", { revision: 0, scope: ["a.py", "b.py"] });
      await writeFile(join(test.root, "b.py"), "value = 1\n");
      const deliveries = await test.runtime.ingest({
        kind: "result", eventId: "result", sessionId: test.session.sessionId,
        toolCallId: "write-b", toolName: "write", output: "written",
      });
      expect(deliveries).toEqual([expect.objectContaining({ content: "Finding in A" })]);
      await expect(test.steerDelivery.requestSteer(test.session.sessionId, "steer", "Late stale B", {
        revision: 0, scope: ["b.py"],
      })).resolves.toBe("discarded");
      expect(await test.poll()).toEqual([]);
    } finally { await test.close(); }
  });

  it("does not block an event or duplicate delivery while the native host is receiving it", async () => {
    let release: (() => void) | undefined;
    const gate = new Promise<void>(resolve => { release = resolve; });
    const accepted: AdapterDelivery[] = [];
    const test = await fixture({ deliverBackground: async delivery => { await gate; accepted.push(delivery); } });
    try {
      await expect(test.steerDelivery.requestSteer(test.session.sessionId, "steer", "Queued finding", {
        revision: 0, scope: ["route.py"], background: true,
      })).resolves.toBe("queued");
      expect(accepted).toEqual([]);
      expect(await test.poll()).toEqual([]);
      release!();
      await expect.poll(() => accepted).toEqual([expect.objectContaining({ content: "Queued finding" })]);
      expect(await test.poll()).toEqual([]);
    } finally { release?.(); await test.close(); }
  });

  it("holds a native generated-edit boundary until its background steer completes", async () => {
    const steerStarted = Promise.withResolvers<void>();
    const releaseSteer = Promise.withResolvers<void>();
    const accepted: AdapterDelivery[] = [];
    const test = await fixture({
      host: "pi",
      deliverBackground: async delivery => {
        steerStarted.resolve();
        await releaseSteer.promise;
        accepted.push(delivery);
      },
      auditGeneratedEdits: steerDelivery => async (sessionId, batch) => {
        await steerDelivery.requestSteer(sessionId, "steer", `Generated revision ${batch.revision}`, {
          revision: batch.revision,
          scope: batch.edits.map(edit => edit.path),
          background: true,
          generatedEdit: { violations: [], sourceOf: () => undefined },
        });
        return { revision: batch.revision, disposition: "steer", violations: [], failures: [] };
      },
    });
    try {
      await test.runtime.ingest({
        kind: "call", eventId: "write", sessionId: test.session.sessionId,
        toolCallId: "write", toolName: "write", input: { path: "route.py" }, effect: { kind: "edit", files: ["route.py"] },
      });
      await writeFile(join(test.root, "route.py"), "generated()\n");
      let resultCompleted = false;
      const result = test.runtime.ingest({
        kind: "result", eventId: "result", sessionId: test.session.sessionId,
        toolCallId: "write", toolName: "write", output: "written",
      }).then(deliveries => {
        resultCompleted = true;
        return deliveries;
      });
      await steerStarted.promise;
      expect(resultCompleted).toBe(false);
      releaseSteer.resolve();
      expect(await result).toEqual([]);
      expect(accepted).toEqual([expect.objectContaining({ content: "Generated revision 1" })]);
    } finally {
      releaseSteer.resolve();
      await test.close();
    }
  });

  it("does not introduce code-rule-specific retries when the native host rejects delivery", async () => {
    const errorOutput = vi.spyOn(process.stderr, "write").mockImplementation(() => true);
    let attempts = 0;
    const test = await fixture({ deliverBackground: async () => { attempts += 1; throw new Error("host rejected handoff"); } });
    try {
      await test.steerDelivery.requestSteer(test.session.sessionId, "steer", "Finding", {
        revision: 0, scope: ["route.py"], background: true,
      });
      await expect.poll(() => attempts).toBe(1);
      expect(await test.poll()).toEqual([]);
      expect(await test.poll()).toEqual([]);
      expect(attempts).toBe(1);
    } finally { await test.close(); errorOutput.mockRestore(); }
  });

  it("delivers the code rule violation for a shell-written source at that command's boundary", async () => {
    const batches: unknown[] = [];
    const test = await fixture({
      host: "codex",
      prepare: root => writeFile(join(root, "route.py"), "transaction.fetch_value('SELECT 1')\n"),
      auditGeneratedEdits: steerDelivery => async (sessionId, batch) => {
        batches.push(batch);
        const violation = batch.edits.some(edit => edit.generatedText?.includes("cursor.execute"));
        if (violation) await steerDelivery.requestSteer(sessionId, "steer", `CURSOR_EXECUTE revision ${batch.revision}`, {
          revision: batch.revision, scope: batch.edits.map(edit => edit.path),
        });
        return { revision: batch.revision, disposition: "continue", violations: [], failures: [] };
      },
    });
    try {
      const sessionId = test.session.sessionId;
      // The evaluator opens behind the session start, and its baseline walk behind that: a turn checkpoint waits for
      // both, so the walk has read route.py before the shell rewrites it.
      expect(await test.runtime.ingest({ kind: "turn-end", eventId: "baseline", sessionId, text: "" })).toEqual([]);
      await test.turnEnded(1);
      // The agent rewrites the file from a shell, not an edit tool, so no preimage is captured.
      await test.runtime.ingest({
        kind: "call", eventId: "shell-write", sessionId, toolCallId: "shell-1", toolName: "shell",
        input: { command: ["bash", "-lc", "python3 -c \"...p.write_text(...)\""] },
        effect: { kind: "command", command: "python3 -c \"...p.write_text(...)\"", shell: "posix", background: false },
      });
      await writeFile(join(test.root, "route.py"), "cursor.execute('SELECT 1')\n");
      const writeBoundary = await test.runtime.ingest({
        kind: "result", eventId: "shell-write-result", sessionId, toolCallId: "shell-1", toolName: "shell", output: "",
      });
      expect(batches).toEqual([{
        revision: 1,
        checkpoints: ["edit", "function"],
        edits: [{
          path: "route.py", language: "python",
          previousReadError: expect.any(String), generatedText: "cursor.execute('SELECT 1')\n",
        }],
        attributed: { attribution: "writer", claimants: [{ sessionId }] },
      }]);
      expect(writeBoundary).toEqual([expect.objectContaining({ content: "CURSOR_EXECUTE revision 1" })]);

      // The follow-up read-only command sees nothing new and no duplicate delivery.
      await test.runtime.ingest({
        kind: "call", eventId: "shell-read", sessionId, toolCallId: "shell-2", toolName: "shell",
        input: { command: ["bash", "-lc", "sed -n '1,200p' route.py"] },
        effect: { kind: "command", command: "sed -n '1,200p' route.py", shell: "posix", background: false },
      });
      const readBoundary = await test.runtime.ingest({
        kind: "result", eventId: "shell-read-result", sessionId, toolCallId: "shell-2", toolName: "shell", output: "",
      });
      expect(batches).toHaveLength(1);
      expect(readBoundary).toEqual([]);
      expect(await test.runtime.ingest({ kind: "turn-end", eventId: "turn", sessionId, text: "done" })).toEqual([]);
      expect(batches).toHaveLength(1);
    } finally { await test.close(); }
  });

  describe("a Codex apply_patch whose hooks Codex fires (0.124 and later)", () => {
    const patch = "*** Begin Patch\n*** Update File: route.py\n@@\n-transaction.fetch_value('SELECT 1')\n+cursor.execute('SELECT 1')\n*** End Patch\n";
    /** Codex's hook payloads as its hook schemas give them, for `apply_patch` too: `tool_input.command` is the patch. */
    function codexHooks(runtime: RerailRuntime, root: string) {
      const common = { session_id: "session-1", cwd: root, transcript_path: null, model: "gpt-5.5", permission_mode: "default" };
      const send = async (input: Record<string, unknown>) => {
        const deliveries: AdapterDelivery[] = [];
        for (const event of codexHookEvents({ ...common, ...input })) deliveries.push(...await runtime.ingest(event));
        return deliveries;
      };
      const tool = { turn_id: "t1", tool_name: "apply_patch", tool_use_id: "call_patch", tool_input: { command: patch } };
      return {
        prompt: () => send({ hook_event_name: "UserPromptSubmit", turn_id: "t1", prompt: "use a cursor" }),
        patchCall: () => send({ hook_event_name: "PreToolUse", ...tool }),
        patchResult: () => send({ hook_event_name: "PostToolUse", ...tool, tool_response: "Success. Updated the following files:\nM route.py\n" }),
        stop: () => send({ hook_event_name: "Stop", turn_id: "t1", stop_hook_active: false, last_assistant_message: "done" }),
      };
    }
    /** An auditor that records each batch and, as the enforcer outside Log, steers on any edit that writes `cursor.execute` or `NEEDLE`. */
    const steeringAuditor = (batches: CodeRuleEditBatch[]) => (steerDelivery: RuleSteerDelivery): CodeRuleAuditor["auditGeneratedEdits"] =>
      async (sessionId, batch) => {
        batches.push(batch);
        if (batch.mode !== "log" && batch.edits.some(edit => /cursor\.execute|NEEDLE/u.test(edit.generatedText ?? ""))) {
          // As the enforcer's steer of a generated edit, which the result whose check it is carries.
          await steerDelivery.requestSteer(sessionId, "steer", `STEER revision ${batch.revision}`, {
            revision: batch.revision, scope: batch.edits.map(edit => edit.path), generatedEdit: { violations: [], sourceOf: () => undefined },
          });
        }
        return { revision: batch.revision, disposition: "continue", violations: [], failures: [] };
      };
    const prepare = async (root: string) => {
      await writeFile(join(root, "route.py"), "transaction.fetch_value('SELECT 1')\n");
      await writeFile(join(root, "other.py"), "ok = 1\n");
    };

    it("is checked and steered at its own result, and then the turn takes a change no call made for no agent's", async () => {
      const batches: CodeRuleEditBatch[] = [];
      const test = await fixture({ host: "codex", prepare, auditGeneratedEdits: steeringAuditor(batches) });
      try {
        const codex = codexHooks(test.runtime, test.root);
        expect(await test.runtime.ingest({ kind: "turn-end", eventId: "baseline", sessionId: test.session.sessionId, text: "" })).toEqual([]);
        await test.turnEnded(1);
        await codex.prompt();
        await codex.patchCall();
        await writeFile(join(test.root, "route.py"), "cursor.execute('SELECT 1')\n");
        // The patch names its file, so its text before the patch is captured and the edit is read against it.
        expect(await codex.patchResult()).toEqual([expect.objectContaining({ content: "STEER revision 1", toolCallId: "call_patch" })]);
        expect(batches).toEqual([{
          revision: 1, checkpoints: ["edit", "function"],
          edits: [{ path: "route.py", language: "python", previousText: "transaction.fetch_value('SELECT 1')\n", generatedText: "cursor.execute('SELECT 1')\n" }],
          attributed: { attribution: "writer", claimants: [{ sessionId: test.session.sessionId }] },
        }]);
        // Another writer, while no call of the session runs: with the patch's hooks seen, the turn is no call of its own,
        // so the change is no agent's: audited once in Log as unattributed, and steering no one.
        await writeFile(join(test.root, "other.py"), "NEEDLE = 1\n");
        expect(await codex.stop()).toEqual([]);
        await test.turnEnded(2);
        expect(batches.slice(1)).toEqual([expect.objectContaining({
          mode: "log", attributed: { attribution: "unattributed", logReason: "unattributed" },
          edits: [expect.objectContaining({ path: "other.py", generatedText: "NEEDLE = 1\n" })],
        })]);
      } finally { await test.close(); }
    });

    it("still takes for no agent's a change made during a later turn, after a restart reads the patch's call back from the ledger", async () => {
      const batches: CodeRuleEditBatch[] = [];
      const first = await fixture({ host: "codex", prepare, auditGeneratedEdits: steeringAuditor(batches) });
      const root = first.root;
      try {
        const codex = codexHooks(first.runtime, root);
        expect(await first.runtime.ingest({ kind: "turn-end", eventId: "baseline", sessionId: first.session.sessionId, text: "" })).toEqual([]);
        await first.turnEnded(1);
        await codex.prompt();
        await codex.patchCall();
        await writeFile(join(root, "route.py"), "cursor.execute('SELECT 1')\n");
        await codex.patchResult();
        await codex.stop();
        await first.turnEnded(2);
      } finally { await first.close(); }
      const second = await fixture({ host: "codex", root, startEventId: "start-after-restart", auditGeneratedEdits: steeringAuditor(batches) });
      try {
        const sessionId = second.session.sessionId;
        expect(await second.runtime.ingest({ kind: "turn-end", eventId: "baseline-after-restart", sessionId, text: "" })).toEqual([]);
        await second.turnEnded(1);
        batches.length = 0;
        await second.runtime.ingest({ kind: "user-prompt", eventId: "prompt-after-restart", sessionId, text: "go on" });
        await writeFile(join(root, "other.py"), "NEEDLE = 1\n");
        expect(await second.runtime.ingest({ kind: "turn-end", eventId: "turn-after-restart", sessionId, text: "done" })).toEqual([]);
        await second.turnEnded(2);
        expect(batches).toEqual([expect.objectContaining({ mode: "log", attributed: { attribution: "unattributed", logReason: "unattributed" } })]);
      } finally { await second.close(); }
    });
  });

  it("steers a Codex write no hook showed, made between the prompt and the turn's end, as the session's own", async () => {
    const batches: Parameters<CodeRuleAuditor["auditGeneratedEdits"]>[1][] = [];
    const test = await fixture({
      host: "codex",
      prepare: root => writeFile(join(root, "route.py"), "transaction.fetch_value('SELECT 1')\n"),
      auditGeneratedEdits: steerDelivery => async (sessionId, batch) => {
        batches.push(batch);
        await steerDelivery.requestSteer(sessionId, "steer", `CURSOR_EXECUTE revision ${batch.revision}`, {
          revision: batch.revision, scope: batch.edits.map(edit => edit.path),
        });
        return { revision: batch.revision, disposition: "continue", violations: [], failures: [] };
      },
    });
    try {
      const sessionId = test.session.sessionId;
      expect(await test.runtime.ingest({ kind: "turn-end", eventId: "baseline", sessionId, text: "" })).toEqual([]);
      await test.turnEnded(1);
      await test.runtime.ingest({ kind: "user-prompt", eventId: "prompt", sessionId, text: "use a cursor" });
      // `apply_patch` in a Codex before 0.124 fires no hook, so no call opens around the write.
      await writeFile(join(test.root, "route.py"), "cursor.execute('SELECT 1')\n");
      const turnEnd = await test.runtime.ingest({ kind: "turn-end", eventId: "turn", sessionId, text: "done" });
      expect(turnEnd).toEqual([]);
      await test.turnEnded(2);
      // Steered at the session's next event, not recorded in Log as another writer's change.
      expect(batches.map(batch => [batch.mode, batch.edits.map(edit => [edit.path, edit.generatedText])])).toEqual([
        [undefined, [["route.py", "cursor.execute('SELECT 1')\n"]]],
      ]);
      expect(await test.poll()).toEqual([expect.objectContaining({ content: "CURSOR_EXECUTE revision 1" })]);
    } finally { await test.close(); }
  });

  it("opens a Codex turn's window at its first call when the runtime never saw the turn's prompt, as after a restart", async () => {
    const batches: Parameters<CodeRuleAuditor["auditGeneratedEdits"]>[1][] = [];
    const test = await fixture({
      host: "codex",
      prepare: root => writeFile(join(root, "route.py"), "transaction.fetch_value('SELECT 1')\n"),
      auditGeneratedEdits: () => async (_sessionId, batch) => {
        batches.push(batch);
        return { revision: batch.revision, disposition: "continue", violations: [], failures: [] };
      },
    });
    try {
      const sessionId = test.session.sessionId;
      expect(await test.runtime.ingest({ kind: "turn-end", eventId: "baseline", sessionId, text: "" })).toEqual([]);
      await test.turnEnded(1);
      // No user-prompt: the daemon that saw it is gone. The turn's next shell command reaches this one.
      const command = { sessionId, toolCallId: "shell-1", toolName: "exec_command" };
      await test.runtime.ingest({
        kind: "call", eventId: "call", ...command, input: { cmd: "ls" }, effect: { kind: "command", command: "ls", shell: "posix", background: false },
      });
      await test.runtime.ingest({ kind: "result", eventId: "result", ...command, output: "" });
      // `apply_patch` after the command, which a Codex before 0.124 shows no hook of.
      await writeFile(join(test.root, "route.py"), "cursor.execute('SELECT 1')\n");
      await test.runtime.ingest({ kind: "turn-end", eventId: "turn", sessionId, text: "done" });
      await test.turnEnded(2);
      expect(batches.map(batch => [batch.mode, batch.edits.map(edit => [edit.path, edit.generatedText])])).toEqual([
        [undefined, [["route.py", "cursor.execute('SELECT 1')\n"]]],
      ]);
    } finally { await test.close(); }
  });

  it("discards buffered and late results after session closure", async () => {
    const test = await fixture();
    try {
      await test.steerDelivery.requestSteer(test.session.sessionId, "steer", "Buffered finding", { revision: 0, scope: ["route.py"] });
      await test.runtime.closeSession(test.session.sessionId);
      await expect(test.steerDelivery.requestSteer(test.session.sessionId, "steer", "Late finding", {
        revision: 0, scope: ["route.py"],
      })).resolves.toBe("discarded");
    } finally { await test.close(); }
  });
  it("opens independent agent sessions concurrently", async () => {
    const root = await temporaryDirectory();
    const opened: string[] = [];
    const gate = Promise.withResolvers<void>();
    const runtime = new RerailRuntime({
      storageRoot: join(root, "sessions"),
      databasePath: join(root, "rerail.sqlite"),
      workspaceRoot: root,
      autostart: false,
      embedder: testEmbedder,
      createAuditor: () => ({
        openWorkspace: async sessionId => {
          opened.push(sessionId);
          if (sessionId === "blocked") await gate.promise;
        },
        acceptsPath: () => true,
        auditGeneratedEdits: async (_sessionId, batch) => ({
          revision: batch.revision,
          disposition: "continue" as const,
          violations: [],
          failures: [],
        }),
        close: async () => undefined,
      }),
    });
    const blocked = { host: "claude-code" as const, sessionId: "blocked", cwd: root };
    const independent = { host: "claude-code" as const, sessionId: "independent", cwd: root };

    const blockedStart = runtime.ingest({ kind: "session-start", eventId: "blocked-start", session: blocked });
    const starts = [blockedStart];
    try {
      await vi.waitFor(() => expect(opened).toEqual(["blocked"]));
      const independentStart = runtime.ingest({ kind: "session-start", eventId: "independent-start", session: independent });
      starts.push(independentStart);
      await vi.waitFor(() => expect(opened).toEqual(["blocked", "independent"]));
      await independentStart;
    } finally {
      gate.resolve();
      await Promise.allSettled(starts);
      await runtime.dispose();
    }
  });
});
