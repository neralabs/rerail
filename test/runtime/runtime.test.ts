import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, readFile, realpath, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import {
  type AdapterDelivery,
  type CodeRuleAuditor,
  type CodeRuleViolation,
  type RuleSteerDelivery,
  CodeRuleBridge,
  codeRuleSchema,
  NativeCodeRuleEnforcer,
  openRerailDatabase,
  SqliteAuditControlStore,
  SqliteAuditStore,
  setRuleSetting,
  renderSteer,
  languageFor,
} from "../../src/engine/index.js";
import { claudeHookEvents } from "../../src/hosts/claude/index.js";
import { claudeCodeReportedPreimage } from "../../src/hosts/claude/index.js";
import { RerailRuntime } from "../../src/runtime/runtime.js";
import { SqliteSessionReader, SqliteSessionStore } from "../../src/runtime/session-store.js";
import { testEmbedder } from "../support/hook-events.js";
import { setUpTestRepository, testCodeRuleCatalog } from "../support/repository-rules.js";
import { startTestRepository } from "../support/started-repository.js";
import { effectOf } from "../support/engine/tool-effects.js";
import { removeFolder } from "../support/platform/remove-folder.js";
import { steerLatitude } from "../support/steers.js";
import { withExperiments } from "../support/environment/experiments.js";

withExperiments("CONVERSATION_RULES");

const directories: string[] = [];
afterEach(async () => {
  vi.useRealTimers();
  vi.unstubAllEnvs();
  await Promise.all(directories.splice(0).map(async path => await removeFolder(path)));
});

describe("Rerail session startup", () => {
  it("leaves failed workspace attachment inactive and retries descriptor-bearing events without stale router state", async () => {
    const root = await mkdtemp(join(tmpdir(), "rerail-session-startup-"));
    directories.push(root);
    const databasePath = join(root, ".rerail", "rerail.sqlite");
    const runtime = new RerailRuntime({
      autostart: false,
      workspaceRoot: join(root, "workspace"),
      storageRoot: join(root, ".rerail", "sessions"),
      databasePath,
      embedder: {
        fingerprint: () => ({
          modelId: "test", revision: "1", dimensions: 2,
          weightsSha256: "test", tokenizerSha256: "test", kernelFormatVersion: 1,
        }),
        embed: async texts => texts.map(() => new Float32Array([1, 0])),
      },
    });
    const sessionStore = new SqliteSessionStore(databasePath);
    const session = { host: "omp" as const, sessionId: "retry-start", cwd: join(root, "workspace") };
    const prompt = { kind: "user-prompt" as const, eventId: "retry-prompt", sessionId: session.sessionId, session, text: "Recovered prompt" };

    try {
      await expect(runtime.ingest({ kind: "session-start", eventId: "start", session })).rejects.toMatchObject({ code: "ENOENT" });
      expect(sessionStore.session(session.sessionId)).toBeUndefined();
      // A hook may retry on its next event rather than sending another session-start.
      await expect(runtime.ingest(prompt)).rejects.toMatchObject({ code: "ENOENT" });
      expect(sessionStore.session(session.sessionId)).toBeUndefined();

      await mkdir(session.cwd);
      await runtime.ingest(prompt);
      await runtime.ingest({ kind: "user-prompt", eventId: "next-prompt", sessionId: session.sessionId, text: "Still attached" });
      // Publication records `hud-tracking-start` and one `rule-coverage` event beside the two prompts.
      expect(sessionStore.session(session.sessionId)).toMatchObject({ eventCount: 4, endedAt: null });
      await runtime.ingest({ kind: "session-end", eventId: "end", sessionId: session.sessionId });
      expect(sessionStore.session(session.sessionId)).toMatchObject({ eventCount: 5, endedAt: expect.any(Number) });
    } finally {
      await runtime.dispose();
      sessionStore.close();
    }
  });

  it("delivers what an evaluator observes while it opens, and discards a failed or retired evaluator's observations", async () => {
    const root = await mkdtemp(join(tmpdir(), "rerail-session-observations-"));
    directories.push(root);
    const callbacks: RuleSteerDelivery[] = [];
    const deliveries: AdapterDelivery[] = [];
    const delivered = Promise.withResolvers<void>();
    // Holds the first evaluator's failure until the test lets it go, as a real open fails after its reads.
    const failOpen = Promise.withResolvers<void>();
    const runtime = new RerailRuntime({
      autostart: false,
      workspaceRoot: root,
      storageRoot: join(root, "sessions"),
      databasePath: join(root, "rerail.sqlite"),
      embedder: {
        fingerprint: () => ({
          modelId: "test", revision: "1", dimensions: 2,
          weightsSha256: "test", tokenizerSha256: "test", kernelFormatVersion: 1,
        }),
        embed: async texts => texts.map(() => new Float32Array([1, 0])),
      },
      deliverBackground: delivery => {
        deliveries.push(delivery);
        delivered.resolve();
      },
      createAuditor: ({ steerDelivery }) => {
        callbacks.push(steerDelivery);
        const attempt = callbacks.length;
        return {
          openWorkspace: async sessionId => {
            await steerDelivery.requestSteer(sessionId, "steer", `Observation ${attempt}`, {
              revision: 0, scope: [], background: true,
            });
            if (attempt === 1) {
              await failOpen.promise;
              throw new Error("Workspace attachment failed");
            }
          },
          acceptsPath: () => true,
          auditGeneratedEdits: async (_sessionId, batch) => ({
            revision: batch.revision, disposition: "continue", violations: [], failures: [],
          }),
          close: async () => undefined,
        };
      },
    });
    const failed = { host: "omp" as const, sessionId: "failed-observation", cwd: root };
    const opened = { host: "omp" as const, sessionId: "opened-observation", cwd: root };
    try {
      await runtime.ingest({ kind: "session-start", eventId: "failed", session: failed });
      // A first start's turn end goes on while its evaluator still opens (`whileRulesOpen`): it waits for nothing.
      expect(await runtime.ingest({ kind: "turn-end", eventId: "failed-turn", sessionId: failed.sessionId, text: "" })).toEqual([]);
      failOpen.resolve();
      await runtime.codeRulesOpened(failed.sessionId);
      expect(await callbacks[0]!.requestSteer(failed.sessionId, "steer", "Late observation", {
        revision: 0, scope: [], background: true,
      })).toBe("discarded");
      await runtime.ingest({ kind: "session-start", eventId: "opened", session: opened });
      await delivered.promise;
      await runtime.ingest({ kind: "session-end", eventId: "end", sessionId: opened.sessionId });
      expect(await callbacks[1]!.requestSteer(opened.sessionId, "steer", "Retired observation", {
        revision: 0, scope: [], background: true,
      })).toBe("discarded");
      expect(deliveries).toEqual([
        expect.objectContaining({ sessionId: opened.sessionId, content: "Observation 2" }),
      ]);
    } finally {
      failOpen.resolve();
      await runtime.dispose();
    }
  });

  it("hands a polling host nothing an evaluator observed while opening until it has opened", async () => {
    const root = await mkdtemp(join(tmpdir(), "rerail-session-opening-observation-"));
    directories.push(root);
    const opening = Promise.withResolvers<void>();
    const runtime = new RerailRuntime({
      autostart: false,
      workspaceRoot: root,
      storageRoot: join(root, "sessions"),
      databasePath: join(root, "rerail.sqlite"),
      embedder: {
        fingerprint: () => ({
          modelId: "test", revision: "1", dimensions: 2,
          weightsSha256: "test", tokenizerSha256: "test", kernelFormatVersion: 1,
        }),
        embed: async texts => texts.map(() => new Float32Array([1, 0])),
      },
      createAuditor: ({ steerDelivery }) => ({
        openWorkspace: async sessionId => {
          await steerDelivery.requestSteer(sessionId, "steer", "Observed while opening", { revision: 0, scope: [] });
          await opening.promise;
          throw new Error("Workspace attachment failed");
        },
        acceptsPath: () => true,
        auditGeneratedEdits: async (_sessionId, batch) => ({ revision: batch.revision, disposition: "continue", violations: [], failures: [] }),
        close: async () => undefined,
      }),
    });
    const session = { host: "omp" as const, sessionId: "opening-observation", cwd: root };
    try {
      await runtime.ingest({ kind: "session-start", eventId: "start", session });
      expect(await runtime.ingest({ kind: "user-prompt", eventId: "prompt", sessionId: session.sessionId, text: "go" })).toEqual([]);
      expect(await runtime.collectDeliveries(session.sessionId)).toEqual([]);
      opening.resolve();
      expect(await runtime.ingest({ kind: "turn-end", eventId: "turn", sessionId: session.sessionId, text: "" })).toEqual([]);
    } finally {
      opening.resolve();
      await runtime.dispose();
    }
  });

  it("closes a call left open by a previous runtime even when the evaluator cannot open, so it is not begun again later", async () => {
    const root = await mkdtemp(join(tmpdir(), "rerail-session-unopened-call-"));
    directories.push(root);
    const session = { host: "omp" as const, sessionId: "unopened-call", cwd: root };
    const begun = vi.spyOn(CodeRuleBridge.prototype, "begin");
    const runtime = (opens: boolean) => new RerailRuntime({
      autostart: false,
      workspaceRoot: root,
      storageRoot: join(root, "sessions"),
      databasePath: join(root, "rerail.sqlite"),
      embedder: {
        fingerprint: () => ({
          modelId: "test", revision: "1", dimensions: 2,
          weightsSha256: "test", tokenizerSha256: "test", kernelFormatVersion: 1,
        }),
        embed: async texts => texts.map(() => new Float32Array([1, 0])),
      },
      createAuditor: () => ({
        openWorkspace: async () => { if (!opens) throw new Error("Workspace unavailable"); },
        acceptsPath: () => true,
        auditGeneratedEdits: async (_sessionId, batch) => ({ revision: batch.revision, disposition: "continue", violations: [], failures: [] }),
        close: async () => undefined,
      }),
    });
    const call = {
      kind: "call" as const, eventId: "call", sessionId: session.sessionId, toolCallId: "write", toolName: "write", input: { path: "a.py" },
      effect: { kind: "edit" as const, files: ["a.py"] },
    };
    try {
      const first = runtime(true);
      await first.ingest({ kind: "session-start", eventId: "start-1", session });
      await first.ingest(call);
      await first.dispose();

      const unopened = runtime(false);
      await unopened.ingest({ kind: "session-start", eventId: "start-2", session });
      await unopened.ingest({ kind: "result", eventId: "result", sessionId: session.sessionId, toolCallId: "write", toolName: "write", output: "written" });
      await unopened.dispose();

      begun.mockClear();
      const reopened = runtime(true);
      await reopened.ingest({ kind: "session-start", eventId: "start-3", session });
      await reopened.ingest({ kind: "turn-end", eventId: "turn", sessionId: session.sessionId, text: "" });
      await reopened.dispose();
      expect(begun).not.toHaveBeenCalled();
    } finally {
      begun.mockRestore();
    }
  });

  it("treats a steer for a source the auditor revised without an edit of its own as stale", async () => {
    const root = await mkdtemp(join(tmpdir(), "rerail-session-revised-"));
    directories.push(root);
    let delivery: RuleSteerDelivery | undefined;
    const runtime = new RerailRuntime({
      autostart: false,
      workspaceRoot: root,
      storageRoot: join(root, "sessions"),
      databasePath: join(root, "rerail.sqlite"),
      embedder: {
        fingerprint: () => ({
          modelId: "test", revision: "1", dimensions: 2,
          weightsSha256: "test", tokenizerSha256: "test", kernelFormatVersion: 1,
        }),
        embed: async texts => texts.map(() => new Float32Array([1, 0])),
      },
      createAuditor: ({ steerDelivery }) => {
        delivery = steerDelivery;
        return {
          openWorkspace: async () => undefined,
          acceptsPath: () => true,
          auditGeneratedEdits: async (_sessionId, batch) => ({
            revision: batch.revision, disposition: "continue", violations: [], failures: [],
          }),
          close: async () => undefined,
        };
      },
    });
    const session = { host: "omp" as const, sessionId: "revised-source", cwd: root };
    try {
      await runtime.ingest({ kind: "session-start", eventId: "start", session });
      // Queued steers can be collected once the evaluator has opened.
      await runtime.codeRulesOpened(session.sessionId);
      expect(await runtime.ingest({ kind: "turn-end", eventId: "opened", sessionId: session.sessionId, text: "" })).toEqual([]);
      const steer = { revision: 1, scope: ["lib/a.js", "lib/z.js"] };
      expect(await delivery!.requestSteer(session.sessionId, "steer", "CommonJS require", steer)).toBe("queued");
      // A package.json edit at revision 2 gave lib/a.js new facts: the queued steer leaves the queue, and lib/z.js,
      // which it also spoke for, is handed back.
      expect(delivery!.revised!(session.sessionId, 2, ["lib/a.js"])).toEqual(["lib/z.js"]);
      // Gone from the queue: a later revision finds nothing of it to drop or hand back.
      expect(delivery!.revised!(session.sessionId, 2, ["lib/x.js"])).toEqual([]);
      expect(await delivery!.requestSteer(session.sessionId, "steer", "CommonJS require", steer)).toBe("discarded");
      expect(await delivery!.requestSteer(session.sessionId, "steer", "Refreshed", { revision: 2, scope: ["lib/a.js"] })).toBe("queued");
      // A steer for several sources is dropped whole when one is revised; the others, not revised since, are handed
      // back for the auditor to steer again, and sources revised with it are not.
      expect(await delivery!.requestSteer(session.sessionId, "steer", "Both", { revision: 3, scope: ["lib/b.js", "lib/c.js"] })).toBe("queued");
      expect(await delivery!.requestSteer(session.sessionId, "steer", "Other", { revision: 3, scope: ["lib/d.js"] })).toBe("queued");
      expect(delivery!.revised!(session.sessionId, 4, ["lib/c.js"])).toEqual(["lib/b.js"]);
      expect(await delivery!.requestSteer(session.sessionId, "steer", "Wide", { revision: 4, scope: ["lib/b.js", "lib/e.js"] })).toBe("queued");
      expect(delivery!.revised!(session.sessionId, 5, ["lib/b.js", "lib/e.js"])).toEqual([]);
      // Only the steers no revision made stale are delivered.
      expect((await runtime.collectDeliveries(session.sessionId)).map(delivered => delivered.content)).toEqual(["Refreshed", "Other"]);
    } finally {
      await runtime.dispose();
    }
  });
  it("hands a budget-stop note to the session's agent with its next answer, naming no rule, once", async () => {
    const root = await mkdtemp(join(tmpdir(), "rerail-session-budget-note-"));
    directories.push(root);
    let delivery: RuleSteerDelivery | undefined;
    const runtime = new RerailRuntime({
      autostart: false,
      workspaceRoot: root,
      storageRoot: join(root, "sessions"),
      databasePath: join(root, "rerail.sqlite"),
      embedder: {
        fingerprint: () => ({
          modelId: "test", revision: "1", dimensions: 2,
          weightsSha256: "test", tokenizerSha256: "test", kernelFormatVersion: 1,
        }),
        embed: async texts => texts.map(() => new Float32Array([1, 0])),
      },
      createAuditor: ({ steerDelivery }) => {
        delivery = steerDelivery;
        return {
          openWorkspace: async () => undefined,
          acceptsPath: () => true,
          auditGeneratedEdits: async (_sessionId, batch) => ({
            revision: batch.revision, disposition: "continue", violations: [], failures: [],
          }),
          close: async () => undefined,
        };
      },
    });
    const session = { host: "omp" as const, sessionId: "budget-note", cwd: root };
    try {
      await runtime.ingest({ kind: "session-start", eventId: "start", session });
      await runtime.codeRulesOpened(session.sessionId);
      delivery!.requestNote!(session.sessionId, "Rerail: Rerail turned the .rerail rule a off in every checkout of this repository");
      // An unknown session takes none.
      delivery!.requestNote!("another", "Rerail: not this one");
      const delivered = await runtime.collectDeliveries(session.sessionId);
      expect(delivered).toEqual([expect.objectContaining({ content: "Rerail: Rerail turned the .rerail rule a off in every checkout of this repository", ruleIds: [], strategy: "message" })]);
      expect(await runtime.collectDeliveries(session.sessionId)).toEqual([]);
    } finally {
      await runtime.dispose();
    }
  });
});

describe("A scan requested while the session's evaluator is still opening", () => {
  /** A runtime whose evaluator's `openWorkspace` is held until `opening` settles, with one scan requested meanwhile. */
  async function scanFixture() {
    const root = await mkdtemp(join(tmpdir(), "rerail-scan-opening-"));
    directories.push(root);
    const databasePath = join(root, "rerail.sqlite");
    vi.useFakeTimers({ toFake: ["setInterval", "clearInterval"] });
    const openStarted = Promise.withResolvers<void>();
    const opening = Promise.withResolvers<void>();
    const scans: string[] = [];
    const runtime = new RerailRuntime({
      autostart: false,
      workspaceRoot: root,
      storageRoot: join(root, "sessions"),
      databasePath,
      embedder: {
        fingerprint: () => ({
          modelId: "test", revision: "1", dimensions: 2,
          weightsSha256: "test", tokenizerSha256: "test", kernelFormatVersion: 1,
        }),
        embed: async texts => texts.map(() => new Float32Array([1, 0])),
      },
      createAuditor: ({ audits, workspaceRoot }) => ({
        openWorkspace: async () => { openStarted.resolve(); await opening.promise; },
        acceptsPath: () => true,
        auditGeneratedEdits: async (_sessionId, batch) => ({ revision: batch.revision, disposition: "continue", violations: [], failures: [] }),
        audit: async (sessionId, input) => {
          // The repository audit the runtime starts itself once open is not the scan under test.
          if (input.audit !== undefined) return [];
          const auditId = audits.start({
            sessionId, workspaceRoot, scope: input.scope, mode: input.mode,
            revision: 0, catalogRevision: null, ruleRevisions: [], paths: [],
          });
          audits.finish(auditId, { status: "completed", violations: [], failures: [] });
          scans.push(auditId);
          return [auditId];
        },
        close: async () => undefined,
      }),
    });
    const session = { host: "omp" as const, sessionId: "scan-opening", cwd: root };
    await runtime.ingest({ kind: "session-start", eventId: "start", session });
    await openStarted.promise;
    const controls = new SqliteAuditControlStore(databasePath);
    const request = (await controls.requestAudit(session.sessionId, { scope: "repository" }));
    // It waits, queued, for the evaluator: claimed at once, the scan's writes would come whenever the rules had compiled,
    // each waiting up to 5 s for a write lock another process took meanwhile.
    const statusOf = () => controls.listAuditRequests(session.sessionId).find(item => item.id === request.id)?.status;
    await vi.advanceTimersByTimeAsync(600);
    expect(statusOf()).toBe("queued");
    const settled = async () => {
      await vi.waitFor(() => {
        vi.advanceTimersByTime(250);
        expect(statusOf()).not.toMatch(/^(queued|running)$/);
      }, { timeout: 10_000 });
      return controls.listAuditRequests(session.sessionId).find(item => item.id === request.id)!;
    };
    const close = async () => {
      vi.useRealTimers();
      opening.resolve();
      await runtime.dispose();
      controls.close();
    };
    return { runtime, sessionId: session.sessionId, opening, scans, settled, close };
  }

  it("completes with its audit once the evaluator has opened", async () => {
    const test = await scanFixture();
    try {
      expect(test.scans).toEqual([]);
      test.opening.resolve();
      const request = await test.settled();
      expect(request).toMatchObject({ status: "completed", auditIds: test.scans, error: null });
      expect(test.scans).toHaveLength(1);
    } finally { await test.close(); }
  });

  it("keeps its quiet session open until the scan has finished, so an idle close does not cut the scan off", async () => {
    const test = await scanFixture();
    try {
      const kept = await test.runtime.closeIdleSession(test.sessionId);
      test.opening.resolve();
      const request = await test.settled();
      expect(request).toMatchObject({ status: "completed", auditIds: test.scans, error: null });
      expect(kept).toEqual({ kind: "owing" });
    } finally { await test.close(); }
  });

  it("reports why the evaluator could not open when it fails, not that a run went unrecorded", async () => {
    const test = await scanFixture();
    const stderr = vi.spyOn(process.stderr, "write").mockImplementation(() => true);
    try {
      test.opening.reject(new Error("Workspace unavailable"));
      const request = await test.settled();
      expect(request).toMatchObject({ status: "failed", auditIds: [] });
      expect(request.error).toContain("Workspace unavailable");
      expect(request.error).not.toContain("without a recorded run");
    } finally {
      stderr.mockRestore();
      await test.close();
    }
  });
});

describe("A scan of a session's checkout", () => {
  // What `rerail scan --session` finds is the checkout's, not the session's: the dashboard reads none of it.
  it("is recorded as a scan, and leaves the session's violations, counts and rule activity to its own edits", async () => {
    const root = await realpath(await mkdtemp(join(tmpdir(), "rerail-scan-origin-")));
    directories.push(root);
    const databasePath = join(root, "rerail.sqlite");
    await writeFile(join(root, ".gitignore"), "sessions/\nrerail.sqlite*\n");
    await writeFile(join(root, "old.py"), "NEEDLE\n");
    execFileSync("git", ["init", "--quiet"], { cwd: root });
    startTestRepository(root, databasePath);
    const catalog = testCodeRuleCatalog([codeRuleSchema.parse({
      format: "rerail.policy/v1", id: "test:needle", revision: 1, mode: "steer",
      scope: { include: ["**/*.py"], exclude: [] },
      clauses: [{ id: "needle", violation: { code: "NEEDLE", anchor: "witness.span", message: "No needle" }, forbid: { regex: { pattern: "NEEDLE", source: "file.content" } } }],
    })]);
    const runtime = new RerailRuntime({
      storageRoot: join(root, "sessions"), databasePath, workspaceRoot: root, autostart: false, embedder: testEmbedder,
      createAuditor: options => new NativeCodeRuleEnforcer(catalog, options),
    });
    const controls = new SqliteAuditControlStore(databasePath);
    const audits = new SqliteAuditStore(databasePath);
    const reader = new SqliteSessionReader(databasePath);
    const sessionId = "scan-origin";
    const counts = () => reader.sessionPage({ limit: 10 }).sessions.find(session => session.sessionId === sessionId);
    try {
      await runtime.ingest({ kind: "session-start", eventId: "start", session: { host: "codex", sessionId, cwd: root } });
      await runtime.codeRulesOpened(sessionId);
      const request = (await controls.requestAudit(sessionId, { scope: "repository" }));
      const finished = () => controls.listAuditRequests(sessionId).find(item => item.id === request.id)!;
      await vi.waitFor(() => expect(finished().status).toBe("completed"), { timeout: 10_000 });
      const [scanId] = finished().auditIds;
      expect(audits.get(scanId!)).toMatchObject({ origin: "scan", violations: [expect.objectContaining({ path: "old.py", code: "NEEDLE" })] });
      expect(audits.list({ sessionId, origin: "scan" }).audits.map(audit => audit.auditId)).toEqual([scanId]);
      expect(audits.listViolationHistory({ since: 0, sessionId }).total).toBe(0);
      expect(audits.ruleActivity(0).has("test:needle")).toBe(false);
      expect(counts()).toMatchObject({ violationCount: 0, steeredViolations: 0 });

      // The session's own edit still counts, and only it.
      const input = { file_path: join(root, "new.py"), content: "NEEDLE\n" };
      await runtime.ingest({ kind: "call", eventId: "write-call", sessionId, toolCallId: "write", toolName: "Write", input, effect: effectOf("Write", input) });
      await writeFile(join(root, "new.py"), "NEEDLE\n");
      await runtime.ingest({ kind: "result", eventId: "write-result", sessionId, toolCallId: "write", toolName: "Write", output: "" });
      await vi.waitFor(() => expect(audits.listViolationHistory({ since: 0, sessionId }).violations.map(entry => entry.violation.path)).toEqual(["new.py"]), { timeout: 10_000 });
      expect(audits.get(audits.listViolationHistory({ since: 0, sessionId }).violations[0]!.auditId)?.origin).toBe("ongoing");
      expect(counts()).toMatchObject({ violationCount: 1 });
    } finally {
      await runtime.dispose();
      controls.close();
      audits.close();
      reader.close();
    }
  }, 30_000);
});

describe("Rerail tool results waiting for their edit's check", () => {
  /** What `a.ts` holds once an edit writes `bad`: the finding sits on its second line, seventh column. */
  const BAD = "export const a = 1;\nconst bad = 2;\n";
  function finding(path: string): CodeRuleViolation {
    return {
      id: `no-bad:${path}`, ruleId: "test:no-bad", clauseId: "clause", code: "NO_BAD", mode: "steer", message: "Do not write bad.",
      path, span: { startByte: 26, endByte: 29, startLine: 1, startColumn: 6, endLine: 1, endColumn: 9 }, captures: {}, variables: {},
    };
  }

  /**
   * A session whose edit checks finish only once the test opens `check`, each steering its file's finding when the
   * edit wrote `bad`: Claude Code's unless `host` says otherwise. With `steeringWaitsForLog`, a wait for the edits that
   * may steer waits for a walk's `log` edits too, as in repository scope. With `unwaited`, no wait for the edit checks
   * waits for an edit's check, as for a `.rerail` check that cannot end within the host's wait: only a wait for the
   * checks no boundary waited for (`settleUnwaitedChecks`, which `unwaitedAsked` says was asked) does. With
   * `rulesWarming`, each wait for the run of rules a reload started (`settleRulesWarming`) waits for what it returns.
   * With `checkEndsAtTurnEnd`, `check` opens as a turn end's source walk ends (the auditor's `turnEnded`).
   */
  async function hookSession(
    host: "claude-code" | "codex" | "cursor" | "omp" | "pi" = "claude-code",
    { steeringWaitsForLog = false, unwaited = false, rulesWarming, checkEndsAtTurnEnd = false }:
      { steeringWaitsForLog?: boolean; unwaited?: boolean; rulesWarming?: () => Promise<void>; checkEndsAtTurnEnd?: boolean } = {},
  ) {
    // The real path: macOS's temporary folder is reached through a symlink, which would name the file twice.
    const root = await realpath(await mkdtemp(join(tmpdir(), "rerail-hook-check-")));
    directories.push(root);
    await writeFile(join(root, "a.ts"), "export const a = 1;\n");
    const check = Promise.withResolvers<void>();
    const checking = Promise.withResolvers<void>();
    const steered = Promise.withResolvers<void>();
    const checks: Promise<void>[] = [];
    const unwaitedChecks: Promise<void>[] = [];
    // A walk of the other worktrees queues `log` batches, which steer no one: their checks end once the test opens `walk`.
    const walk = Promise.withResolvers<void>();
    const walkChecks: Promise<void>[] = [];
    /** What each wait for the session's edit checks asked for: `steering`, or every edit. */
    const settles: Array<"steering" | undefined> = [];
    const secondSettle = Promise.withResolvers<void>();
    const unwaitedAsked = Promise.withResolvers<void>();
    let auditor: CodeRuleAuditor | undefined;
    const runtime = new RerailRuntime({
      autostart: false,
      workspaceRoot: root,
      storageRoot: join(root, "sessions"),
      databasePath: join(root, "rerail.sqlite"),
      embedder: {
        fingerprint: () => ({ modelId: "test", revision: "1", dimensions: 2, weightsSha256: "test", tokenizerSha256: "test", kernelFormatVersion: 1 }),
        embed: async texts => texts.map(() => new Float32Array([1, 0])),
      },
      createAuditor: ({ steerDelivery }) => (auditor = {
        openWorkspace: async () => undefined,
        // As rules without a text clause: the session's own files under `sessions/` are no sources.
        acceptsPath: path => languageFor(path) !== undefined,
        auditGeneratedEdits: async (sessionId, batch) => {
          if (batch.mode === "log") {
            walkChecks.push(walk.promise);
            return { revision: batch.revision, disposition: "continue", violations: [], failures: [] };
          }
          const violations = batch.edits.filter(edit => edit.generatedText?.includes("bad")).map(edit => finding(edit.path));
          (unwaited ? unwaitedChecks : checks).push((async () => {
            await check.promise;
            if (violations.length === 0) return;
            const steer = renderSteer(violations);
            await steerDelivery.requestSteer(sessionId, "steer", steer, {
              revision: batch.revision, scope: batch.edits.map(edit => edit.path), ruleIds: ["test:no-bad"],
              rules: [{ id: "test:no-bad", state: "steered" }], background: true,
              generatedEdit: { violations, sourceOf: () => undefined },
            });
            steered.resolve();
          })());
          return { revision: batch.revision, disposition: "continue", violations: [], failures: [] };
        },
        // With `steering`, the edits that may steer only: a walk's `log` checks are not waited for.
        settleGeneratedEdits: async only => {
          settles.push(only);
          if (settles.length === 2) secondSettle.resolve();
          checking.resolve();
          await Promise.all(only === "steering" && !steeringWaitsForLog ? checks : [...checks, ...walkChecks]);
        },
        steeringWaitsForLog: () => steeringWaitsForLog,
        settleUnwaitedChecks: async () => {
          unwaitedAsked.resolve();
          await Promise.all(unwaitedChecks);
        },
        ...(rulesWarming === undefined ? {} : { settleRulesWarming: rulesWarming }),
        ...(checkEndsAtTurnEnd ? { turnEnded: () => check.resolve() } : {}),
        close: async () => undefined,
      }),
    });
    const session = { host, sessionId: "hook-check", cwd: root };
    await runtime.ingest({ kind: "session-start", eventId: "start", session });
    await runtime.codeRulesOpened(session.sessionId);
    /** Writes `text` into `a.ts` with the Write tool; `answering` is the tool result's answer. */
    const edit = async (id: string, text: string) => {
      const input = { file_path: join(root, "a.ts"), content: text };
      await runtime.ingest({ kind: "call", eventId: `call-${id}`, sessionId: session.sessionId, toolCallId: id, toolName: "Write", input, effect: effectOf("Write", input) });
      await writeFile(join(root, "a.ts"), text);
      return { answering: runtime.ingest({ kind: "result", eventId: `result-${id}`, sessionId: session.sessionId, toolCallId: id, toolName: "Write", output: "ok" }) };
    };
    /**
     * Writes `text` into `file` with `tool` before its call reaches the runtime, as a daemon too busy to take the call
     * up until the hook gave up on it, and the tool ran, sees it; `output` is the tool's result.
     */
    const lateEdit = async (id: string, file: string, text: string, output: (path: string) => unknown, tool: "Write" | "Edit" = "Write") => {
      const path = join(root, file);
      await writeFile(path, text);
      const input = { file_path: path, content: text };
      await runtime.ingest({ kind: "call", eventId: `call-${id}`, sessionId: session.sessionId, toolCallId: id, toolName: tool, input, effect: effectOf(tool, input) });
      // Claude Code's adapter reads what its result says the file held before; no other agent's result says it.
      const result = output(path);
      const reported = host === "claude-code" ? claudeCodeReportedPreimage(result) : undefined;
      return {
        answering: runtime.ingest({
          kind: "result", eventId: `result-${id}`, sessionId: session.sessionId, toolCallId: id, toolName: tool, output: result,
          ...(reported === undefined ? {} : { reported: [reported] }),
        }),
      };
    };
    const turnEnd = (eventId: string) => runtime.ingest({ kind: "turn-end", eventId, sessionId: session.sessionId, session, text: "" });
    /** A walk's `log` batch of `b.ts`, queued ahead of whatever the session edits next. */
    const walkQueued = async () => {
      await auditor!.auditGeneratedEdits(session.sessionId, {
        revision: 0, checkpoints: ["edit"], mode: "log", edits: [{ path: "b.ts", language: "typescript", generatedText: "export const b = 1;\n" }],
      });
    };
    return { runtime, root, session, check, checking, steered, edit, lateEdit, turnEnd, walk, walkQueued, settles, secondSettle, unwaitedAsked, unwaitedChecks };
  }

  /** `a.ts`'s finding as a steer renders it, and the digest that lists it at the end of the agent's run. */
  const STEER = renderSteer([finding("a.ts")]);
  const DIGEST = renderSteer([finding("a.ts")], { kind: "late" });
  /** The steer once the boundary that waited for its edit has answered: the lead the docs give findings that arrive after the agent moved on. */
  const LATE = STEER.replace(/^.*\n/u, "Rerail finished checking your earlier edits after you moved on:\n");

  it("waits for the edit's check, so its steer goes back with the tool result", async () => {
    const { runtime, check, edit } = await hookSession();
    try {
      const { answering } = await edit("t1", BAD);
      check.resolve();
      expect((await answering).map(delivery => delivery.content)).toEqual([STEER]);
    } finally {
      await runtime.dispose();
    }
  });

  // The rules read again at a prompt changed: the run of them that started is waited for there, so the next edit finds
  // them warm and its check is waited for at its own answer, within its one second.
  it("waits at a user prompt for the run of the rules its reload started, at most 5 s", async () => {
    const first = Promise.withResolvers<void>();
    const runs = [first.promise, new Promise<void>(() => undefined)];
    let asked = 0;
    const rulesWarming = (): Promise<void> => {
      asked += 1;
      return runs.shift() ?? Promise.resolve();
    };
    const { runtime, session } = await hookSession("claude-code", { rulesWarming });
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
    try {
      const prompt = (eventId: string) => runtime.ingest({ kind: "user-prompt", eventId, sessionId: session.sessionId, session, text: "Go on." });
      let answered = false;
      const waiting = prompt("prompt-1").then(() => { answered = true; });
      await vi.advanceTimersByTimeAsync(4_000);
      expect([asked, answered]).toEqual([1, false]);
      first.resolve();
      await waiting;
      // A run that outlasts the wait: the prompt answers once it is spent.
      const capped = prompt("prompt-2");
      await vi.advanceTimersByTimeAsync(5_000);
      expect(await capped).toEqual([]);
      expect(asked).toBe(2);
    } finally {
      vi.useRealTimers();
      await runtime.dispose();
    }
  }, 30_000);

  // The stop's wait for the turn's edit checks and its wait for the checks no boundary waited for share one budget: an
  // edit check that takes 10 s leaves 5 s, not another 15, so the stop answers well inside the hook's 30 s.
  it("answers a hook's stop within one 15 s budget for its edit checks and the checks no boundary waited for together", async () => {
    const { runtime, check, checking, edit, turnEnd, settles, unwaitedAsked, unwaitedChecks } = await hookSession();
    unwaitedChecks.push(new Promise<void>(() => undefined));
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
    try {
      const { answering } = await edit("t1", BAD);
      await checking.promise;
      await vi.advanceTimersByTimeAsync(1_000);
      expect(await answering).toEqual([]);
      const ending = turnEnd("stop");
      await vi.waitFor(() => expect(settles).toContain(undefined), { timeout: 10_000 });
      await vi.advanceTimersByTimeAsync(10_000);
      check.resolve();
      await unwaitedAsked.promise;
      await vi.advanceTimersByTimeAsync(5_000);
      expect((await ending).map(delivery => delivery.content)).toContain(STEER);
    } finally {
      vi.useRealTimers();
      check.resolve();
      await runtime.dispose();
    }
  }, 30_000);

  // A check no boundary waited for that outlasts the stop's wait for it (behind a cold first run, or the Python pack's)
  // must not hold the stop until the hook gives up, which would lose the steers of the checks it did wait for.
  it("answers a hook's stop within its wait for the checks no boundary waited for, with the steers of those it waited for", async () => {
    const { runtime, check, checking, edit, turnEnd, settles, unwaitedAsked, unwaitedChecks } = await hookSession();
    unwaitedChecks.push(new Promise<void>(() => undefined));
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
    try {
      const { answering } = await edit("t1", BAD);
      await checking.promise;
      await vi.advanceTimersByTimeAsync(1_000);
      expect(await answering).toEqual([]);
      const ending = turnEnd("stop");
      // The check ends while the stop waits for it, so its steer rides the stop's answer as its edit's own. Ended before
      // the stop began to wait, it would come after its result had answered, and be led late.
      await vi.waitFor(() => expect(settles).toContain(undefined), { timeout: 10_000 });
      check.resolve();
      await unwaitedAsked.promise;
      await vi.advanceTimersByTimeAsync(15_000);
      expect((await ending).map(delivery => delivery.content)).toContain(STEER);
    } finally {
      vi.useRealTimers();
      check.resolve();
      await runtime.dispose();
    }
  }, 30_000);

  it("answers a hook's stop with the steer of an edit's check no tool result waited for, once it ends", async () => {
    const { runtime, check, edit, turnEnd, unwaitedAsked } = await hookSession("claude-code", { unwaited: true });
    try {
      const { answering } = await edit("t1", BAD);
      expect(await answering).toEqual([]);
      const ending = turnEnd("stop");
      await Promise.race([unwaitedAsked.promise, ending]);
      check.resolve();
      expect((await ending).map(delivery => delivery.content)).toContain(STEER);
    } finally {
      check.resolve();
      await runtime.dispose();
    }
  });

  it("answers the end of an OMP agent's run with the steer of an edit's check no tool result waited for, once it ends", async () => {
    const { runtime, session, check, edit, unwaitedAsked } = await hookSession("omp", { unwaited: true });
    try {
      const { answering } = await edit("t1", BAD);
      expect(await answering).toEqual([]);
      const yielding = runtime.yieldDeliveries(session.sessionId);
      await Promise.race([unwaitedAsked.promise, yielding]);
      check.resolve();
      expect((await yielding).map(delivery => delivery.content)).toContain(STEER);
    } finally {
      check.resolve();
      await runtime.dispose();
    }
  });

  // Every agent's run ends within one wait for the checks still running, 15 s: a hook host's stop, and the end of an OMP
  // or Pi run, which their turn end at each model call is not. A check that ends 12 s in steers before the run ends.
  it.each([
    ["claude-code", "stop"], ["codex", "stop"], ["cursor", "stop"], ["omp", "yield"], ["pi", "yield"],
  ] as const)("waits up to 15 s at the end of a %s agent's run (its %s) for an edit's check no tool result waited for", async (host, end) => {
    const { runtime, session, check, edit, turnEnd, unwaitedAsked } = await hookSession(host, { unwaited: true });
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
    try {
      const { answering } = await edit("t1", BAD);
      expect(await answering).toEqual([]);
      const ending = end === "stop" ? turnEnd("stop") : runtime.yieldDeliveries(session.sessionId);
      await unwaitedAsked.promise;
      setTimeout(() => check.resolve(), 12_000);
      await vi.advanceTimersByTimeAsync(15_000);
      expect((await ending).map(delivery => delivery.content)).toContain(STEER);
    } finally {
      vi.useRealTimers();
      check.resolve();
      await runtime.dispose();
    }
  }, 30_000);

  // The same wait holds for the edit checks the run's end makes itself: a call whose result never came (a write the
  // person refused, a result lost while the daemon was down) is checked as the run ends, and its check ends 12 s in.
  it.each([
    ["claude-code", "stop"], ["codex", "stop"], ["cursor", "stop"], ["omp", "yield"], ["pi", "yield"],
  ] as const)("waits up to 15 s at the end of a %s agent's run (its %s) for the check of an edit whose result never came", async (host, end) => {
    const { runtime, root, session, check, checking, turnEnd } = await hookSession(host);
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
    try {
      const input = { file_path: join(root, "a.ts"), content: BAD };
      await runtime.ingest({ kind: "call", eventId: "call-t1", sessionId: session.sessionId, toolCallId: "t1", toolName: "Write", input, effect: effectOf("Write", input) });
      await writeFile(join(root, "a.ts"), BAD);
      const ending = end === "stop" ? turnEnd("stop") : runtime.yieldDeliveries(session.sessionId);
      await checking.promise;
      setTimeout(() => check.resolve(), 12_000);
      await vi.advanceTimersByTimeAsync(15_000);
      expect((await ending).map(delivery => delivery.content)).toContain(STEER);
    } finally {
      vi.useRealTimers();
      check.resolve();
      await runtime.dispose();
    }
  }, 30_000);

  // Past the wait, the check's steer goes out at the session's next event, led as a late steer: the agent has moved on.
  it("steers at the next tool call, led late, an edit's check no boundary waited for that outlasts the end of an OMP agent's run", async () => {
    const { runtime, root, session, check, steered, edit, unwaitedAsked } = await hookSession("omp", { unwaited: true });
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
    try {
      const { answering } = await edit("t1", BAD);
      expect(await answering).toEqual([]);
      const yielding = runtime.yieldDeliveries(session.sessionId);
      await unwaitedAsked.promise;
      await vi.advanceTimersByTimeAsync(15_000);
      expect((await yielding).map(delivery => delivery.content)).not.toContain(STEER);
      vi.useRealTimers();

      check.resolve();
      await steered.promise;
      const next = await runtime.ingest({
        kind: "call", eventId: "call-t2", sessionId: session.sessionId, session, toolCallId: "t2", toolName: "Read", input: { file_path: join(root, "a.ts") },
      });
      expect(next.map(delivery => delivery.content)).toEqual([LATE]);
    } finally {
      vi.useRealTimers();
      check.resolve();
      await runtime.dispose();
    }
  }, 30_000);

  it("answers a tool call's result with its edit's steer while a walk's log edits queued ahead of it are still being checked", async () => {
    const { runtime, check, edit, walk, walkQueued, settles } = await hookSession();
    try {
      await walkQueued();
      const { answering } = await edit("t1", BAD);
      check.resolve();
      expect((await answering).map(delivery => delivery.content)).toEqual([STEER]);
      // The result waited for the edits that may steer only: a wait for every edit would hold it for the walk's checks
      // until the one-second wait ran out.
      expect(settles).toEqual(["steering"]);
    } finally {
      walk.resolve();
      check.resolve();
      await runtime.dispose();
    }
  });

  // The one state where a steer can still come later than on main: the edit's check outlasts the result's one-second
  // wait while a walk's log edits are checked. What may not get worse: the steer rides the agent's next tool call, led late.
  it("steers an edit whose check outlasts the result's wait at the agent's next tool call, a walk's log edits still being checked", async () => {
    const { runtime, root, session, check, checking, steered, edit, walk, walkQueued } = await hookSession();
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
    try {
      await walkQueued();
      const { answering } = await edit("t1", BAD);
      await checking.promise;
      await vi.advanceTimersByTimeAsync(1_000);
      expect(await answering).toEqual([]);
      vi.useRealTimers();

      check.resolve();
      await steered.promise;
      const next = await runtime.ingest({
        kind: "call", eventId: "call-t2", sessionId: session.sessionId, session, toolCallId: "t2", toolName: "Read", input: { file_path: join(root, "a.ts") },
      });
      expect(next.map(delivery => delivery.content)).toEqual([LATE]);
    } finally {
      vi.useRealTimers();
      walk.resolve();
      check.resolve();
      await runtime.dispose();
    }
  });

  // An OMP turn end waits for every edit within ten seconds, and stops on a walk's log edits still being checked. The
  // next tool call's edit is checked ahead of them: its result still waits for that check, and its steer goes back with it.
  it("answers an OMP tool call's result with its edit's steer after a turn end stopped waiting for a walk's log edits", async () => {
    const { runtime, check, checking, edit, turnEnd, walk, walkQueued, settles } = await hookSession("omp");
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
    try {
      await walkQueued();
      const ending = turnEnd("turn");
      await checking.promise;
      await vi.advanceTimersByTimeAsync(10_000);
      expect(await ending).toEqual([]);
      vi.useRealTimers();

      const { answering } = await edit("t1", BAD);
      // The result waits for the edits that may steer: no earlier wait for those went overdue.
      await vi.waitFor(() => expect(settles).toEqual([undefined, "steering"]), { timeout: 10_000 });
      check.resolve();
      expect((await answering).map(delivery => delivery.content)).toEqual([STEER]);
    } finally {
      vi.useRealTimers();
      walk.resolve();
      check.resolve();
      await runtime.dispose();
    }
  }, 30_000);

  // In repository scope one audit of the whole repository checks each batch, a walk's `log` batch too, and a wait for
  // the edits that may steer waits for them all: behind a turn end that stopped waiting for them, a result waits for none.
  it("answers an OMP tool call's result at once after a turn end stopped waiting for log edits its own wait would wait for too", async () => {
    const { runtime, check, checking, edit, turnEnd, walk, walkQueued, settles, secondSettle } = await hookSession("omp", { steeringWaitsForLog: true });
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
    try {
      await walkQueued();
      const ending = turnEnd("turn");
      await checking.promise;
      await vi.advanceTimersByTimeAsync(10_000);
      expect(await ending).toEqual([]);

      const { answering } = await edit("t1", BAD);
      // The result answers, or begins a wait of its own, which would end only at its own ten seconds.
      const outcome = await Promise.race([
        answering.then(deliveries => ({ kind: "answered" as const, deliveries })),
        secondSettle.promise.then(() => ({ kind: "waited" as const })),
      ]);
      expect(outcome).toEqual({ kind: "answered", deliveries: [] });
      expect(settles).toEqual([undefined]);
    } finally {
      vi.useRealTimers();
      walk.resolve();
      check.resolve();
      await runtime.dispose();
    }
  }, 30_000);

  // Claude Code's Write and Edit results, as its PostToolUse hook carries them: `type: "create"` for a file the Write
  // made, else the text the tool replaced in `originalFile` or, where that is null, the line diff it made.
  it.each([
    { made: "a file the tool made", file: "b.ts", tool: "Write" as const, output: (path: string) => ({ type: "create", filePath: path, content: BAD, structuredPatch: [], originalFile: null }) },
    { made: "a file the tool rewrote", file: "a.ts", tool: "Write" as const, output: (path: string) => ({ type: "update", filePath: path, content: BAD, structuredPatch: [], originalFile: "export const a = 1;\n" }) },
    {
      made: "a file the tool edited, from its line diff where the result leaves out the text it replaced",
      file: "a.ts",
      tool: "Edit" as const,
      output: (path: string) => ({
        filePath: path, oldString: "export const a = 1;\n", newString: BAD, originalFile: null, userModified: false, replaceAll: false,
        structuredPatch: [{ oldStart: 1, oldLines: 1, newStart: 1, newLines: 2, lines: [" export const a = 1;", "+const bad = 2;"] }],
      }),
    },
  ])("steers $made when its call arrives only after the tool wrote it, from what Claude Code says the file held", async ({ file, tool, output }) => {
    const { runtime, check, lateEdit } = await hookSession();
    try {
      const { answering } = await lateEdit("t1", file, BAD, output, tool);
      check.resolve();
      expect((await answering).map(delivery => delivery.content)).toEqual([renderSteer([finding(file)])]);
    } finally {
      await runtime.dispose();
    }
  });

  it("steers a late Edit from the PostToolUse payload Claude Code sends, read through its hook adapter", async () => {
    // The project folder Claude Code names would stand in for the payload's `cwd`.
    vi.stubEnv("CLAUDE_PROJECT_DIR", "");
    const { runtime, root, check } = await hookSession();
    const path = join(root, "a.ts");
    const hook = { session_id: "hook-check", transcript_path: join(root, "transcript.jsonl"), cwd: root, permission_mode: "default", tool_name: "Edit", tool_use_id: "toolu_1" };
    const toolInput = { file_path: path, old_string: "export const a = 1;\n", new_string: BAD, replace_all: false };
    // The tool's result in the shape a real Claude Code 2.1 session recorded for an Edit whose `originalFile` is null.
    const toolResponse = {
      filePath: path, oldString: "export const a = 1;\n", newString: BAD, originalFile: null, userModified: false, replaceAll: false,
      structuredPatch: [{ oldStart: 1, oldLines: 1, newStart: 1, newLines: 2, lines: [" export const a = 1;", "+const bad = 2;"] }],
    };
    try {
      await writeFile(path, BAD);
      for (const event of claudeHookEvents({ ...hook, hook_event_name: "PreToolUse", tool_input: toolInput })) await runtime.ingest(event);
      const [result] = claudeHookEvents({ ...hook, hook_event_name: "PostToolUse", tool_input: toolInput, tool_response: toolResponse });
      const answering = runtime.ingest(result!);
      check.resolve();
      expect((await answering).map(delivery => delivery.content)).toEqual([STEER]);
    } finally {
      await runtime.dispose();
    }
  });

  it("reads another agent's result as no Claude Code result: a late Codex edit stays unchecked", async () => {
    const { runtime, check, lateEdit, turnEnd } = await hookSession("codex");
    try {
      // The baseline walk has run before the write. One still running could read the write and take it as the
      // session's own once the call opens its turn window: on a coarse filesystem clock, Windows' among them, the write
      // and the window's start can share a stamp. It would then check the write itself, and the result carry its steer.
      await turnEnd("baseline");
      const output = (path: string) => ({ type: "update", filePath: path, content: BAD, structuredPatch: [], originalFile: "export const a = 1;\n" });
      const { answering } = await lateEdit("t1", "a.ts", BAD, output);
      check.resolve();
      expect(await answering).toEqual([]);
    } finally {
      await runtime.dispose();
    }
  });

  // The edit's result answered without the steer, so the agent has moved on: the steer must not say it is about its last edit.
  it("with the experimental digest off, answers after a second when the check is still running, and delivers its steer at the next event, led late", async () => {
    const { runtime, check, checking, steered, edit } = await hookSession();
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
    try {
      const { answering } = await edit("t1", BAD);
      await checking.promise;
      await vi.advanceTimersByTimeAsync(1_000);
      expect(await answering).toEqual([]);
      vi.useRealTimers();

      check.resolve();
      await steered.promise;
      expect((await runtime.ingest({ kind: "user-prompt", eventId: "next", sessionId: "hook-check", text: "next" })).map(delivery => delivery.content))
        .toEqual([LATE]);
    } finally {
      vi.useRealTimers();
      check.resolve();
      await runtime.dispose();
    }
  });

  // A check that outlasts the stop's 15 s reaches the agent in its next turn, maybe after other edits: led late, as a
  // steer a stop holds is (`holdStopSteers`).
  it.each(["claude-code", "codex"] as const)("leads late the steer of an edit's check that outlasts a %s stop's wait, at the session's next event", async host => {
    const { runtime, check, steered, edit, turnEnd, unwaitedAsked } = await hookSession(host, { unwaited: true });
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
    try {
      const { answering } = await edit("t1", BAD);
      expect(await answering).toEqual([]);
      const ending = turnEnd("stop");
      await unwaitedAsked.promise;
      await vi.advanceTimersByTimeAsync(15_000);
      expect(await ending).toEqual([]);
      vi.useRealTimers();

      check.resolve();
      await steered.promise;
      expect((await runtime.ingest({ kind: "user-prompt", eventId: "next", sessionId: "hook-check", text: "next" })).map(delivery => delivery.content))
        .toEqual([LATE]);
    } finally {
      vi.useRealTimers();
      check.resolve();
      await runtime.dispose();
    }
  }, 30_000);

  // A call whose result never came is checked at the stop. That check outlasts the stop and ends while the next edit's
  // result waits for its own check: the result answers with both steers, and only its own edit's keeps the edit's lead.
  it("leads late an earlier edit's steer that ends while a later edit's result waits, and keeps that result's own steer", async () => {
    const { runtime, root, session, check, settles, turnEnd } = await hookSession();
    const write = (id: string, file: string) => {
      const input = { file_path: join(root, file), content: BAD };
      return { eventId: `call-${id}`, sessionId: session.sessionId, toolCallId: id, toolName: "Write", input, effect: effectOf("Write", input) };
    };
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
    try {
      await runtime.ingest({ kind: "call", ...write("t1", "a.ts") });
      await writeFile(join(root, "a.ts"), BAD);
      const ending = turnEnd("stop");
      await vi.waitFor(() => expect(settles).toContain(undefined), { timeout: 10_000 });
      await vi.advanceTimersByTimeAsync(15_000);
      expect(await ending).toEqual([]);

      await runtime.ingest({ kind: "call", ...write("t2", "b.ts") });
      await writeFile(join(root, "b.ts"), BAD);
      const answering = runtime.ingest({ kind: "result", eventId: "result-t2", sessionId: session.sessionId, toolCallId: "t2", toolName: "Write", output: "ok" });
      await vi.waitFor(() => expect(settles).toContain("steering"), { timeout: 10_000 });
      check.resolve();
      expect((await answering).map(delivery => delivery.content)).toEqual([LATE, renderSteer([finding("b.ts")])]);
    } finally {
      vi.useRealTimers();
      check.resolve();
      await runtime.dispose();
    }
  }, 30_000);

  // A check that outlasts its turn's stop can end while the next turn's stop waits: that stop waits for its own turn's
  // edits, and the steer it carries of the earlier one is led late.
  it("leads late the steer of an edit's check that outlasts its turn's stop and ends while the next turn's stop waits", async () => {
    const { runtime, check, checking, settles, edit, turnEnd } = await hookSession();
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
    try {
      const { answering } = await edit("t1", BAD);
      await checking.promise;
      await vi.advanceTimersByTimeAsync(1_000);
      expect(await answering).toEqual([]);
      const first = turnEnd("stop-1");
      await vi.waitFor(() => expect(settles).toContain(undefined), { timeout: 10_000 });
      await vi.advanceTimersByTimeAsync(15_000);
      expect(await first).toEqual([]);
      expect(await runtime.ingest({ kind: "user-prompt", eventId: "next", sessionId: "hook-check", text: "next" })).toEqual([]);

      const second = turnEnd("stop-2");
      await vi.waitFor(() => expect(settles.filter(only => only === undefined)).toHaveLength(2), { timeout: 10_000 });
      check.resolve();
      expect((await second).map(delivery => delivery.content)).toEqual([LATE]);
    } finally {
      vi.useRealTimers();
      check.resolve();
      await runtime.dispose();
    }
  }, 30_000);

  // A subagent's stop answers that subagent alone: one that stops waiting for the agent's check leaves the agent's own
  // stop the first of its boundaries to wait for it, so the steer that stop carries keeps its edit's lead.
  it("keeps an edit's lead on the steer its agent's stop carries, though a subagent's stop stopped waiting for its check first", async () => {
    const { runtime, session, check, checking, settles, edit, turnEnd } = await hookSession();
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
    try {
      const { answering } = await edit("t1", BAD);
      await checking.promise;
      await vi.advanceTimersByTimeAsync(1_000);
      expect(await answering).toEqual([]);
      const subagentStop = runtime.ingest({ kind: "agent-stop", eventId: "agent-stop", sessionId: session.sessionId, agentId: "helper" });
      await vi.waitFor(() => expect(settles).toContain(undefined), { timeout: 10_000 });
      await vi.advanceTimersByTimeAsync(15_000);
      expect(await subagentStop).toEqual([]);

      const ending = turnEnd("stop");
      await vi.waitFor(() => expect(settles.filter(only => only === undefined)).toHaveLength(2), { timeout: 10_000 });
      check.resolve();
      expect((await ending).map(delivery => delivery.content)).toEqual([STEER]);
    } finally {
      vi.useRealTimers();
      check.resolve();
      await runtime.dispose();
    }
  }, 30_000);

  // A check that outlasts the end of an OMP or Pi run can end at the next run's turn end, at a model call. That turn
  // end waits behind the overdue run end (`waitsBehind`), not for the checks: the end of the run before already
  // answered for that edit, so its steer is led late.
  it.each(["omp", "pi"] as const)("leads late the steer of a check that outlasts the end of a %s run and ends at the next run's turn end", async host => {
    const { runtime, root, session, check, checking, steered, turnEnd } = await hookSession(host, { checkEndsAtTurnEnd: true });
    const checkpoint = CodeRuleBridge.prototype.checkpoint;
    const walk = vi.spyOn(CodeRuleBridge.prototype, "checkpoint");
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
    try {
      // A call whose result never came is checked as the run ends, and its check outlasts that wait.
      const input = { file_path: join(root, "a.ts"), content: BAD };
      await runtime.ingest({ kind: "call", eventId: "call-t1", sessionId: session.sessionId, toolCallId: "t1", toolName: "Write", input, effect: effectOf("Write", input) });
      await writeFile(join(root, "a.ts"), BAD);
      const ending = runtime.yieldDeliveries(session.sessionId);
      await checking.promise;
      await vi.advanceTimersByTimeAsync(15_000);
      expect(await ending).toEqual([]);
      vi.useRealTimers();

      // The turn end's walk ends only once the steer is placed, so the steer comes while that turn end waits.
      walk.mockImplementationOnce(async function (this: CodeRuleBridge, at) {
        const response = await checkpoint.call(this, at);
        await steered.promise;
        return response;
      });
      expect((await turnEnd("next-run")).map(delivery => delivery.content)).toEqual([LATE]);
    } finally {
      walk.mockRestore();
      vi.useRealTimers();
      check.resolve();
      await runtime.dispose();
    }
  }, 30_000);

  // An idle close opens the session again from its ledger, which holds neither a steer still to deliver nor a check
  // still running; the agent may only have gone quiet behind a permission prompt or a long tool.
  it("keeps a quiet session open while an edit's check runs or its steer waits for the next event, so the steer still reaches the agent", async () => {
    const { runtime, session, check, checking, steered, edit } = await hookSession();
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
    try {
      const { answering } = await edit("t1", BAD);
      await checking.promise;
      await vi.advanceTimersByTimeAsync(1_000);
      expect(await answering).toEqual([]);
      vi.useRealTimers();

      const kept = [await runtime.closeIdleSession(session.sessionId)];
      check.resolve();
      await steered.promise;
      // The drained checks let go of the session first, so only the steer holds it now.
      await new Promise(resolve => setImmediate(resolve));
      kept.push(await runtime.closeIdleSession(session.sessionId));
      const next = await runtime.ingest({ kind: "user-prompt", eventId: "next", sessionId: session.sessionId, session, text: "next" });
      expect(next.map(delivery => delivery.content)).toEqual([LATE]);
      expect(kept).toEqual([{ kind: "owing" }, { kind: "owing" }]);
      // Delivered: nothing holds the session in memory any more.
      expect(await runtime.closeIdleSession(session.sessionId)).toMatchObject({ kind: "suspended" });
    } finally {
      vi.useRealTimers();
      check.resolve();
      await runtime.dispose();
    }
  });

  it("keeps a quiet session open while a tool call waits for its result, so the edit the call makes is still checked", async () => {
    const { runtime, root, session, check, turnEnd } = await hookSession();
    try {
      check.resolve();
      const call = (id: string) => runtime.ingest({
        kind: "call", eventId: `call-${id}`, sessionId: session.sessionId, session, toolCallId: id, toolName: "Write",
        input: { file_path: join(root, "a.ts"), content: BAD }, effect: { kind: "edit", files: [join(root, "a.ts")] },
      });
      await call("t1");
      // The agent waits for the user to allow the write, or for a long tool, and sends nothing meanwhile.
      const kept = await runtime.closeIdleSession(session.sessionId);
      await writeFile(join(root, "a.ts"), BAD);
      const answer = await runtime.ingest({ kind: "result", eventId: "result-t1", sessionId: session.sessionId, session, toolCallId: "t1", toolName: "Write", output: "ok" });
      expect(answer.map(delivery => delivery.content)).toEqual([STEER]);
      expect(kept).toEqual({ kind: "owing" });
      // A call the user refused gets no result: the end of its turn settles it.
      await call("t2");
      await turnEnd("turn");
      expect(await runtime.closeIdleSession(session.sessionId)).toMatchObject({ kind: "suspended" });
    } finally {
      check.resolve();
      await runtime.dispose();
    }
  });

  it("with the experimental digest on, answers after a second when the check is still running, and lists its steer in the digest at the turn's end, not at the next event", async () => {
    vi.stubEnv("RERAIL_EXPERIMENTAL_MISSED_STEER_DIGEST", "1");
    const { runtime, check, checking, steered, edit, turnEnd } = await hookSession();
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
    try {
      let answered = false;
      const { answering } = await edit("t1", BAD);
      void answering.finally(() => { answered = true; });
      // The hook's one-second wait starts as the check does.
      await checking.promise;
      await vi.advanceTimersByTimeAsync(999);
      expect(answered).toBe(false);
      await vi.advanceTimersByTimeAsync(1);
      expect(await answering).toEqual([]);
      vi.useRealTimers();

      check.resolve();
      await steered.promise;
      // The step that made the edit is over: the steer would land on an unrelated one.
      expect(await runtime.ingest({ kind: "user-prompt", eventId: "next", sessionId: "hook-check", text: "next" })).toEqual([]);
      const stop = await turnEnd("turn");
      expect(stop).toEqual([expect.objectContaining({ requested: "steer", ruleIds: ["test:no-bad"], content: DIGEST })]);
      expect(stop[0]!.content).toContain("- `a.ts:2:7` — Do not write bad. [test:no-bad]");
      // Listed once.
      expect(await turnEnd("turn-2")).toEqual([]);
    } finally {
      vi.useRealTimers();
      check.resolve();
      await runtime.dispose();
    }
  });

  it("with the experimental digest on, answers an OMP tool result after ten seconds of a check still running, and holds its steer for the digest at the end of the run", async () => {
    vi.stubEnv("RERAIL_EXPERIMENTAL_MISSED_STEER_DIGEST", "1");
    const { runtime, check, checking, steered, edit, turnEnd } = await hookSession("omp");
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
    try {
      let answered = false;
      const { answering } = await edit("t1", BAD);
      void answering.finally(() => { answered = true; });
      await checking.promise;
      await vi.advanceTimersByTimeAsync(9_999);
      expect(answered).toBe(false);
      await vi.advanceTimersByTimeAsync(1);
      expect(await answering).toEqual([]);
      // Checks run in order, so the turn end's would wait behind the same one: it answers without spending ten seconds again.
      await expect(turnEnd("turn")).resolves.toEqual([]);
      vi.useRealTimers();

      check.resolve();
      await steered.promise;
      // Neither the host's poll nor a later step carries it, and an OMP turn end is not the end of the run.
      expect(await runtime.collectDeliveries("hook-check")).toEqual([]);
      expect(await runtime.ingest({ kind: "user-prompt", eventId: "next", sessionId: "hook-check", text: "next" })).toEqual([]);
      expect(await turnEnd("turn-2")).toEqual([]);
      const yielded = await runtime.yieldDeliveries("hook-check");
      expect(yielded).toEqual([expect.objectContaining({ requested: "steer", mechanism: "native-queue", ruleIds: ["test:no-bad"], content: DIGEST })]);
      expect(await runtime.yieldDeliveries("hook-check")).toEqual([]);
    } finally {
      vi.useRealTimers();
      check.resolve();
      await runtime.dispose();
    }
  });

  it("with the experimental digest on, drops a held finding once its file is edited again before the run ends", async () => {
    vi.stubEnv("RERAIL_EXPERIMENTAL_MISSED_STEER_DIGEST", "1");
    const { runtime, check, checking, steered, edit } = await hookSession("omp");
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
    try {
      const { answering } = await edit("t1", BAD);
      await checking.promise;
      await vi.advanceTimersByTimeAsync(10_000);
      expect(await answering).toEqual([]);
      vi.useRealTimers();
      check.resolve();
      await steered.promise;

      const fixed = await edit("t2", "export const a = 2;\n");
      expect(await fixed.answering).toEqual([]);
      expect(await runtime.yieldDeliveries("hook-check")).toEqual([]);
    } finally {
      vi.useRealTimers();
      check.resolve();
      await runtime.dispose();
    }
  });

  it("with the experimental digest on, keeps a quiet session open while it holds a finding for the digest", async () => {
    vi.stubEnv("RERAIL_EXPERIMENTAL_MISSED_STEER_DIGEST", "1");
    const { runtime, session, check, checking, steered, edit, turnEnd } = await hookSession();
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
    try {
      const { answering } = await edit("t1", BAD);
      await checking.promise;
      await vi.advanceTimersByTimeAsync(1_000);
      expect(await answering).toEqual([]);
      vi.useRealTimers();
      check.resolve();
      await steered.promise;
      // The drained checks let go of the session first, so only the held finding holds it now.
      await new Promise(resolve => setImmediate(resolve));

      const kept = await runtime.closeIdleSession(session.sessionId);
      expect((await turnEnd("turn")).map(delivery => delivery.content)).toEqual([DIGEST]);
      expect(kept).toEqual({ kind: "owing" });
    } finally {
      vi.useRealTimers();
      check.resolve();
      await runtime.dispose();
    }
  });
});

describe("Rerail session restore", () => {
  it("skips a ledger rule mutation that no longer parses and replays the rest", async () => {
    const root = await mkdtemp(join(tmpdir(), "rerail-session-restore-"));
    directories.push(root);
    const storageRoot = join(root, "sessions");
    const session = { host: "claude-code" as const, sessionId: "restored", cwd: root };
    const rule = {
      id: "restored-rule", mode: "block", reference: "Guest checkout remains available.",
      match: { operator: "gte", threshold: 0.99 },
      sample: { source: "assistant-text", boundary: "message" },
      action: { content: "Check checkout." },
    };
    const { mode: _mode, ...modeless } = rule;
    const ledgerPath = join(storageRoot, createHash("sha256").update(session.sessionId).digest("hex"), "events.jsonl");
    await mkdir(dirname(ledgerPath), { recursive: true });
    await writeFile(ledgerPath, [
      { operation: "upsert", rule: { ...modeless, id: "stale-rule", action: { delivery: "followUp", content: "Old." } }, replace: false },
      { operation: "upsert", rule, replace: false },
    ].map(mutation => `${JSON.stringify({ type: "rule-mutation", mutation })}\n`).join(""));
    const runtime = new RerailRuntime({
      autostart: false,
      workspaceRoot: root,
      storageRoot,
      modelPath: resolve("model"),
      databasePath: join(root, "rerail.sqlite"),
      createAuditor: () => ({
        openWorkspace: async () => undefined,
        acceptsPath: () => false,
        auditGeneratedEdits: async (_sessionId, batch) => ({
          revision: batch.revision, disposition: "continue", violations: [], failures: [],
        }),
        close: async () => undefined,
      }),
    });
    const stderr = vi.spyOn(process.stderr, "write").mockImplementation(() => true);
    try {
      await runtime.ingest({ kind: "session-start", eventId: "start", session });
      const listed = await runtime.manageRules(session.sessionId, { action: "list" }) as { rules: Array<{ rule: { id: string } }> };
      const ids = listed.rules.map(inspection => inspection.rule.id);
      expect(ids).toContain("restored-rule");
      expect(ids).not.toContain("stale-rule");
      expect(stderr.mock.calls.map(([line]) => String(line))).toContainEqual(
        expect.stringMatching(/^rerail: skipped unreadable rule mutation: persisted rule\.\S+ .*\n$/u),
      );
    } finally {
      stderr.mockRestore();
      await runtime.dispose();
    }
  });

  it("runs only the repository's configured conversation rules: none before set-up, never one switched off, and never a rule file", async () => {
    const root = await mkdtemp(join(tmpdir(), "rerail-rule-file-overlay-"));
    directories.push(root);
    const databasePath = join(root, "rerail.sqlite");
    const rule = (id: string, content: string) => ({
      id, mode: "steer" as const, reference: "Guest checkout remains available.",
      match: { operator: "gte" as const, threshold: 0.99 },
      sample: { source: "assistant-text" as const, boundary: "message" as const },
      action: { content },
    });
    const rulePath = join(root, ".codex", "conversation-rules.json");
    await mkdir(dirname(rulePath), { recursive: true });
    await writeFile(rulePath, JSON.stringify({
      version: 1,
      rules: [rule("shared", "From the file."), rule("switched-off", "From the file."), rule("file-only", "From the file.")],
    }));
    const runtime = () => new RerailRuntime({
      autostart: false,
      workspaceRoot: root,
      storageRoot: join(root, "sessions"),
      modelPath: resolve("model"),
      databasePath,
      createAuditor: () => ({
        openWorkspace: async () => undefined,
        acceptsPath: () => false,
        auditGeneratedEdits: async (_sessionId, batch) => ({
          revision: batch.revision, disposition: "continue", violations: [], failures: [],
        }),
        close: async () => undefined,
      }),
    });
    type Listed = { rules: Array<{ rule: { id: string; action: { content: string } } }> };

    // A checkout whose repository is not set up runs no rules; a rule file in the working tree is never read.
    const before = runtime();
    try {
      await before.ingest({ kind: "session-start", eventId: "before", session: { host: "codex", sessionId: "before", cwd: root } });
      expect((await before.manageRules("before", { action: "list" }) as Listed).rules).toEqual([]);
    } finally {
      await before.dispose();
    }

    const repositoryKey = setUpTestRepository(root, {
      library: [
        { kind: "conversation", rule: rule("shared", "From the library.") },
        { kind: "conversation", rule: rule("switched-off", "From the library.") },
      ],
    }, databasePath);
    const database = openRerailDatabase(databasePath);
    try {
      setRuleSetting(database, {
        owner: { kind: "repository", repositoryKey }, folder: "", targetKind: "rule", targetId: "switched-off", on: false, mode: null,
      });
    } finally {
      database.$client.close();
    }
    const after = runtime();
    try {
      await after.ingest({ kind: "session-start", eventId: "after", session: { host: "codex", sessionId: "after", cwd: root } });
      const listed = await after.manageRules("after", { action: "list" }) as Listed;
      expect(listed.rules.map(({ rule: { id, action } }) => [id, action.content])).toEqual([
        ["shared", "From the library."],
      ]);
    } finally {
      await after.dispose();
    }
  });

  it("leads a tool call's guidance with the tool, and credits its rule in the delivery's rule ids and rules", async () => {
    const root = await mkdtemp(join(tmpdir(), "rerail-tool-steer-"));
    directories.push(root);
    const databasePath = join(root, "rerail.sqlite");
    setUpTestRepository(root, {
      library: [{
        kind: "conversation",
        rule: {
          id: "acme:no-force-push",
          mode: "steer",
          title: "Ask before force-pushing",
          match: { field: "input.command", regex: String.raw`\bgit\s+push\b[^\n]*--force\b` },
          sample: { source: "tool:Bash", boundary: "tool-call" },
          action: { content: "Ask before force-pushing." },
          repeat: { mode: "always" },
        },
      }],
    }, databasePath);
    const runtime = new RerailRuntime({
      autostart: false,
      workspaceRoot: root,
      storageRoot: join(root, "sessions"),
      modelPath: resolve("model"),
      databasePath,
      createAuditor: () => ({
        openWorkspace: async () => undefined,
        acceptsPath: () => false,
        auditGeneratedEdits: async (_sessionId, batch) => ({ revision: batch.revision, disposition: "continue", violations: [], failures: [] }),
        close: async () => undefined,
      }),
    });
    try {
      await runtime.ingest({ kind: "session-start", eventId: "start", session: { host: "claude-code", sessionId: "tool", cwd: root } });
      const deliveries = await runtime.ingest({
        kind: "call", eventId: "push", sessionId: "tool", toolCallId: "push", toolName: "Bash", input: { command: "git push --force origin main" },
        effect: { kind: "command", command: "git push --force origin main", shell: "posix", background: false },
      });
      expect(deliveries).toEqual([expect.objectContaining({
        requested: "steer",
        content: [
          "Rerail has guidance for this Bash call:",
          "- Ask before force-pushing. [acme:no-force-push]",
          steerLatitude("claude-code", "acme:no-force-push", "Follow"),
        ].join("\n"),
        ruleIds: ["acme:no-force-push"],
        rules: [{ id: "acme:no-force-push", title: "Ask before force-pushing", state: "steered" }],
      })]);
    } finally {
      await runtime.dispose();
    }
  });

  it("checks no conversation rule while conversation rules are off, though the repository stores one", async () => {
    vi.stubEnv("RERAIL_EXPERIMENTAL_CONVERSATION_RULES", "0");
    const root = await mkdtemp(join(tmpdir(), "rerail-tool-steer-off-"));
    directories.push(root);
    const databasePath = join(root, "rerail.sqlite");
    setUpTestRepository(root, {
      library: [{
        kind: "conversation",
        rule: {
          id: "acme:no-force-push",
          mode: "steer",
          match: { field: "input.command", regex: String.raw`\bgit\s+push\b[^\n]*--force\b` },
          sample: { source: "tool:Bash", boundary: "tool-call" },
          action: { content: "Ask before force-pushing." },
          repeat: { mode: "always" },
        },
      }],
    }, databasePath);
    const runtime = new RerailRuntime({
      autostart: false,
      workspaceRoot: root,
      storageRoot: join(root, "sessions"),
      modelPath: resolve("model"),
      databasePath,
      createAuditor: () => ({
        openWorkspace: async () => undefined,
        acceptsPath: () => false,
        auditGeneratedEdits: async (_sessionId, batch) => ({ revision: batch.revision, disposition: "continue", violations: [], failures: [] }),
        close: async () => undefined,
      }),
    });
    try {
      await runtime.ingest({ kind: "session-start", eventId: "start", session: { host: "claude-code", sessionId: "tool", cwd: root } });
      expect(await runtime.ingest({
        kind: "call", eventId: "push", sessionId: "tool", toolCallId: "push", toolName: "Bash", input: { command: "git push --force origin main" },
        effect: { kind: "command", command: "git push --force origin main", shell: "posix", background: false },
      })).toEqual([]);
      await expect(runtime.manageRules("tool", { action: "list" })).rejects.toThrow("RERAIL_EXPERIMENTAL_CONVERSATION_RULES=1");
    } finally {
      await runtime.dispose();
    }
  });

  it("stores a tool output's secret redacted, while the rule that matches it still sees it and steers", async () => {
    const root = await mkdtemp(join(tmpdir(), "rerail-secret-output-"));
    directories.push(root);
    const databasePath = join(root, "rerail.sqlite");
    // Assembled from parts so no key-shaped literal sits in the file for secret scanners to refuse.
    const key = ["sk-", "proj-", "Q7f2LmZ9xV4pR8tK1wN6bH3cJ5dS0gYa"].join("");
    setUpTestRepository(root, {
      library: [{
        kind: "conversation",
        rule: {
          id: "acme:no-key-in-output",
          mode: "steer",
          match: { field: "text", regex: "sk-proj-[A-Za-z0-9]{32}" },
          sample: { source: "tool:Bash", boundary: "tool-call" },
          action: { content: "Rotate the key the output showed." },
          repeat: { mode: "always" },
        },
      }],
    }, databasePath);
    const runtime = new RerailRuntime({
      autostart: false,
      workspaceRoot: root,
      storageRoot: join(root, "sessions"),
      modelPath: resolve("model"),
      databasePath,
      createAuditor: () => ({
        openWorkspace: async () => undefined,
        acceptsPath: () => false,
        auditGeneratedEdits: async (_sessionId, batch) => ({ revision: batch.revision, disposition: "continue", violations: [], failures: [] }),
        close: async () => undefined,
      }),
    });
    try {
      await runtime.ingest({ kind: "session-start", eventId: "start", session: { host: "claude-code", sessionId: "keys", cwd: root } });
      await runtime.ingest({
        kind: "call", eventId: "cat", sessionId: "keys", toolCallId: "cat", toolName: "Bash", input: { command: "cat config.py" },
        effect: { kind: "command", command: "cat config.py", shell: "posix", background: false },
      });
      const deliveries = await runtime.ingest({
        kind: "result", eventId: "cat-out", sessionId: "keys", toolCallId: "cat", toolName: "Bash", output: `API_KEY = "${key}"\n`,
      });
      expect(deliveries).toEqual([expect.objectContaining({ requested: "steer", ruleIds: ["acme:no-key-in-output"] })]);
    } finally {
      await runtime.dispose();
    }
    const database = openRerailDatabase(databasePath, { readonly: true });
    let stored: string;
    try {
      stored = database.$client.prepare("SELECT payload_json FROM events WHERE event_id = 'cat-out'").pluck().get() as string;
    } finally {
      database.$client.close();
    }
    expect(stored).not.toContain(key);
    expect(JSON.parse(stored)).toMatchObject({ output: expect.stringMatching(/^API_KEY = "\[redacted:openai-key:[0-9a-f]{6}\]"\n$/u) });
    const ledger = await readFile(join(root, "sessions", createHash("sha256").update("keys").digest("hex"), "events.jsonl"), "utf8");
    expect(ledger).not.toContain(key);
    expect(ledger).toContain("[redacted:openai-key:");
  });
});

describe("A runtime's closed sessions", () => {
  const runtimeIn = (root: string) => new RerailRuntime({
    autostart: false,
    workspaceRoot: root,
    storageRoot: join(root, "sessions"),
    databasePath: join(root, "rerail.sqlite"),
    embedder: {
      fingerprint: () => ({ modelId: "test", revision: "1", dimensions: 2, weightsSha256: "test", tokenizerSha256: "test", kernelFormatVersion: 1 }),
      embed: async texts => texts.map(() => new Float32Array([1, 0])),
    },
    createAuditor: () => ({
      openWorkspace: async () => undefined,
      acceptsPath: () => false,
      auditGeneratedEdits: async (_sessionId, batch) => ({ revision: batch.revision, disposition: "continue", violations: [], failures: [] }),
      close: async () => undefined,
    }),
  });

  // A checkout's runtime lives while any session in it does, and the idle close lets each killed session there go too:
  // after 30 quiet minutes, or after a day when the session still owed its agent a result, a steer or a held finding.
  it("are kept for late receipts only while they are among the last sixteen to close", { timeout: 20_000 }, async () => {
    const root = await realpath(await mkdtemp(join(tmpdir(), "rerail-closed-sessions-")));
    directories.push(root);
    const runtime = runtimeIn(root);
    try {
      for (let index = 0; index <= 16; index += 1) {
        const session = { host: "claude-code" as const, sessionId: `s${index}`, cwd: root };
        await runtime.ingest({ kind: "session-start", eventId: `s${index}:start`, session });
        await runtime.codeRulesOpened(session.sessionId);
        await runtime.ingest({ kind: "session-end", eventId: `s${index}:end`, sessionId: session.sessionId, session });
      }
      expect(() => runtime.recordSteer("s1", "late")).not.toThrow();
      expect(() => runtime.recordSteer("s0", "late")).toThrow("Unknown session: s0");
    } finally {
      await runtime.dispose();
    }
  });

  it("each end at the time their close began, though sixteen later closes push one out while it is still closing", { timeout: 20_000 }, async () => {
    const root = await realpath(await mkdtemp(join(tmpdir(), "rerail-closed-sessions-")));
    directories.push(root);
    const runtime = runtimeIn(root);
    const sessionIds = Array.from({ length: 17 }, (_, index) => `s${index}`);
    for (const sessionId of sessionIds) {
      await runtime.ingest({ kind: "session-start", eventId: `${sessionId}:start`, session: { host: "claude-code", sessionId, cwd: root } });
      await runtime.codeRulesOpened(sessionId);
    }
    vi.useFakeTimers({ toFake: ["Date"] });
    try {
      vi.setSystemTime(1_000_000);
      // Disposal begins every session's close at once; `s16`'s pushes `s0` out before `s0` finishes closing.
      const disposed = runtime.dispose();
      vi.setSystemTime(2_000_000);
      await disposed;
    } finally {
      vi.useRealTimers();
    }

    const sessionStore = new SqliteSessionStore(join(root, "rerail.sqlite"));
    try {
      expect(sessionIds.map(sessionId => sessionStore.session(sessionId)?.endedAt)).toEqual(sessionIds.map(() => 1_000_000));
    } finally {
      sessionStore.close();
    }
  });

  it("stay open once suspended, though sixteen later suspensions push one out while it is still closing", { timeout: 20_000 }, async () => {
    const root = await realpath(await mkdtemp(join(tmpdir(), "rerail-closed-sessions-")));
    directories.push(root);
    const runtime = runtimeIn(root);
    const sessionIds = Array.from({ length: 17 }, (_, index) => `s${index}`);
    try {
      for (const sessionId of sessionIds) {
        await runtime.ingest({ kind: "session-start", eventId: `${sessionId}:start`, session: { host: "claude-code", sessionId, cwd: root } });
        await runtime.codeRulesOpened(sessionId);
      }
      // Every idle close begins at once; `s16`'s pushes `s0` out before `s0` finishes closing.
      const closes = await Promise.all(sessionIds.map(sessionId => runtime.closeIdleSession(sessionId)));
      expect(closes.map(close => close.kind)).toEqual(sessionIds.map(() => "suspended"));
    } finally {
      await runtime.dispose();
    }

    const sessionStore = new SqliteSessionStore(join(root, "rerail.sqlite"));
    try {
      expect(sessionIds.map(sessionId => sessionStore.session(sessionId)?.endedAt)).toEqual(sessionIds.map(() => null));
    } finally {
      sessionStore.close();
    }
  });

  it("closes an open session on session-end without refreshing code rules or scheduling queued scans", async () => {
    const root = await realpath(await mkdtemp(join(tmpdir(), "rerail-end-no-refresh-")));
    directories.push(root);
    const refreshCodeRules = vi.fn();
    const auditScope = vi.fn(async () => ({ revision: 0, disposition: "continue" as const, violations: [], failures: [] }));
    const runtime = new RerailRuntime({
      autostart: false,
      workspaceRoot: root,
      storageRoot: join(root, "sessions"),
      databasePath: join(root, "rerail.sqlite"),
      embedder: {
        fingerprint: () => ({ modelId: "test", revision: "1", dimensions: 2, weightsSha256: "test", tokenizerSha256: "test", kernelFormatVersion: 1 }),
        embed: async texts => texts.map(() => new Float32Array([1, 0])),
      },
      createAuditor: () => ({
        openWorkspace: async () => undefined,
        acceptsPath: () => false,
        refreshCodeRules,
        auditGeneratedEdits: async (_sessionId, batch) => ({ revision: batch.revision, disposition: "continue", violations: [], failures: [] }),
        auditScope,
        close: async () => undefined,
      }),
    });
    const session = { host: "claude-code" as const, sessionId: "ending-fast", cwd: root };
    // Freeze only intervals so the 250 ms control poll cannot claim the queued scan between requestAudit and session-end.
    vi.useFakeTimers({ toFake: ["setInterval", "clearInterval"] });
    try {
      await runtime.ingest({ kind: "session-start", eventId: "start", session });
      await runtime.codeRulesOpened(session.sessionId);
      await runtime.ingest({ kind: "user-prompt", eventId: "prompt", sessionId: session.sessionId, text: "hello" });
      expect(refreshCodeRules).toHaveBeenCalledTimes(1);

      refreshCodeRules.mockClear();
      const controls = new SqliteAuditControlStore(join(root, "rerail.sqlite"));
      try {
        await controls.requestAudit(session.sessionId, { scope: "repository" });
      } finally {
        controls.close();
      }
      await runtime.ingest({ kind: "session-end", eventId: "end", sessionId: session.sessionId, session });
      expect(refreshCodeRules).not.toHaveBeenCalled();
      expect(auditScope).not.toHaveBeenCalled();
    } finally {
      vi.useRealTimers();
      await runtime.dispose();
    }

    const sessionStore = new SqliteSessionStore(join(root, "rerail.sqlite"));
    try {
      expect(sessionStore.session(session.sessionId)?.endedAt).toEqual(expect.any(Number));
    } finally {
      sessionStore.close();
    }
  });
});
