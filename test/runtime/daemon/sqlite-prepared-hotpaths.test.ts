import { join } from "node:path";
import Database from "better-sqlite3";
import { afterEach, describe, expect, it, vi } from "vitest";
import { DatabaseApiStores, invokeOperation, operations } from "../../../src/api/index.js";
import {
  openRerailDatabase,
  SqliteAuditControlStore,
  SqliteAuditStore,
} from "../../../src/engine/index.js";
import { setRepositoryStarted, SqlitePresentationPreferenceStore, SqliteSessionStore } from "../../../src/runtime/index.js";
import { temporaryDirectories } from "../../support/hook-events.js";

const temporaryDirectory = temporaryDirectories("rerail-prepared-hotpaths-");

afterEach(() => {
  vi.restoreAllMocks();
});

const presentationGet = operations.find(op => op.id === "presentation_get")!;

describe("prepared SQLite hot paths and presentation cache", () => {
  it("reuses prepared statements across repeated SqliteAuditStore start/finish cycles", async () => {
    const root = await temporaryDirectory();
    const databasePath = join(root, "rerail.sqlite");
    const store = new SqliteAuditStore(databasePath);
    const provenance: NonNullable<Parameters<SqliteAuditStore["start"]>[0]["ruleProvenance"]> = [
      {
        ruleId: "test:rule",
        revision: 1,
        payloadHash: "abc123",
        source: { kind: "library_rule", id: "test:rule", packId: null },
        repositoryKey: "repo",
        checkoutPath: root,
        placement: [],
      },
    ];
    try {
      // Warm one cycle so statements are prepared once.
      const firstId = store.start({
        sessionId: "s-1",
        workspaceRoot: root,
        scope: "touched-files",
        mode: "steer",
        revision: 1,
        catalogRevision: "cat-1",
        ruleRevisions: [{ ruleId: "test:rule", revision: 1 }],
        ruleProvenance: provenance,
        paths: ["src/a.ts"],
        attribution: "writer",
      });
      store.finish(firstId, { status: "completed", violations: [], failures: [] });

      const prepareSpy = vi.spyOn(Database.prototype, "prepare");
      const ids: string[] = [];
      for (let i = 2; i <= 6; i += 1) {
        const id = store.start({
          sessionId: "s-1",
          workspaceRoot: root,
          scope: "touched-files",
          mode: "steer",
          revision: i,
          catalogRevision: "cat-1",
          ruleRevisions: [{ ruleId: "test:rule", revision: 1 }],
          ruleProvenance: provenance,
          paths: [`src/f${i}.ts`],
          attribution: "writer",
        });
        store.finish(id, {
          status: "completed",
          violations: [
            {
              id: `v-${i}`,
              ruleId: "test:rule",
              clauseId: "c-1",
              code: "NO_DEBUGGER",
              mode: "steer",
              message: "Remove debugger",
              path: `src/f${i}.ts`,
              captures: {},
              variables: {},
            },
          ],
          failures: [],
        });
        ids.push(id);
      }
      expect(prepareSpy.mock.calls.length).toBe(0);
      prepareSpy.mockRestore();

      const last = store.get(ids.at(-1)!);
      expect(last?.status).toBe("completed");
      expect(last?.violations).toHaveLength(1);
      expect(last?.ruleProvenance).toHaveLength(1);
    } finally {
      store.close();
    }
  });

  it("reuses prepared statements for SqliteSessionStore append and unchanged recordRuleCoverage", async () => {
    const root = await temporaryDirectory();
    const databasePath = join(root, "rerail.sqlite");
    const store = new SqliteSessionStore(databasePath);
    const session = { host: "claude-code" as const, sessionId: "s-1", cwd: root };
    const coverage = {
      repositoryId: "repo-1",
      ownerCheckoutPaths: [root],
      activeRuleCount: 3,
      ruleSignature: "sig-1",
    };
    try {
      store.openSession(session, 1_000);
      store.append({ sessionId: "s-1", kind: "tool-call", payload: { tool: "Read" } }, session);
      store.recordRuleCoverage(session, coverage);

      const prepareSpy = vi.spyOn(Database.prototype, "prepare");
      for (let i = 0; i < 5; i += 1) {
        store.append({ sessionId: "s-1", kind: "tool-call", payload: { i } }, session);
        store.recordRuleCoverage(session, coverage);
      }
      expect(prepareSpy.mock.calls.length).toBe(0);
      prepareSpy.mockRestore();

      // Changing coverage still persists a new rule-coverage event.
      store.recordRuleCoverage(session, { ...coverage, activeRuleCount: 4 });
      const db = new Database(databasePath, { readonly: true });
      try {
        const count = db.prepare("SELECT count(*) FROM events WHERE session_id = 's-1' AND kind = 'rule-coverage'").pluck().get();
        expect(count).toBe(2);
      } finally {
        db.close();
      }
    } finally {
      store.close();
    }
  });

  it("reuses prepared statements for SqliteAuditControlStore getWorkspaceSettings and empty claim while claiming queued scans immediately", async () => {
    const root = await temporaryDirectory();
    const databasePath = join(root, "rerail.sqlite");
    const sessions = new SqliteSessionStore(databasePath);
    const controls = new SqliteAuditControlStore(databasePath);
    const external = new SqliteAuditControlStore(databasePath);
    try {
      sessions.openSession({ host: "claude-code", sessionId: "s-1", cwd: root }, 1_000);
      const claim = controls.registerOwner("s-1", "next-event");
      // Warm one read + empty claim.
      expect(controls.getWorkspaceSettings(root)).toBeUndefined();
      expect(controls.claim("s-1", claim)).toBeUndefined();

      const prepareSpy = vi.spyOn(Database.prototype, "prepare");
      for (let i = 0; i < 5; i += 1) {
        expect(controls.getWorkspaceSettings(root)).toBeUndefined();
        expect(controls.claim("s-1", claim)).toBeUndefined();
      }
      expect(prepareSpy.mock.calls.length).toBe(0);
      prepareSpy.mockRestore();

      // External write to audit_settings and audit_requests is seen immediately.
      external.updateSettings("s-1", { mode: "log", steerStrategy: "message" });
      expect(controls.getWorkspaceSettings(root)).toMatchObject({ mode: "log", steerStrategy: "message" });
      const queued = await external.requestAudit("s-1", { scope: "repository" });
      expect(controls.claim("s-1", claim)?.id).toBe(queued.id);
    } finally {
      external.close();
      controls.close();
      sessions.close();
    }
  });

  it("caches hook GET /api/presentation across unrelated event writes and invalidates on preference or start-state changes", async () => {
    const root = await temporaryDirectory();
    const databasePath = join(root, "rerail.sqlite");
    const stores = new DatabaseApiStores(databasePath, {
      origin: () => "http://127.0.0.1:4242",
      health: () => ({ pid: process.pid, database: { path: databasePath, exists: true }, native: { ok: true } }),
      codingAgents: async () => [],
    });
    const external = openRerailDatabase(databasePath);
    const prefs = new SqlitePresentationPreferenceStore(databasePath);
    try {
      const caller = { kind: "person" as const };
      const first = await invokeOperation(presentationGet, stores, { repository: root, host: "claude-code" }, caller);
      expect(first).toMatchObject({ presence: "compact", repositoryState: "not-set-up" });

      // Unrelated event insert bumps PRAGMA data_version but must not cause Drizzle prepares on /api/presentation.
      external.$client
        .prepare("INSERT INTO sessions (session_id, host, cwd, started_at) VALUES ('s-ev', 'claude-code', ?, 1)")
        .run(root);
      external.$client
        .prepare("INSERT INTO events (session_id, event_id, kind, observed_at, payload_json) VALUES ('s-ev', 'e-1', 'turn-end', 1, '{}')")
        .run();

      const prepareSpy = vi.spyOn(Database.prototype, "prepare");
      for (let i = 0; i < 5; i += 1) {
        const hit = await invokeOperation(presentationGet, stores, { repository: root, host: "claude-code" }, caller);
        expect(hit).toEqual(first);
      }
      expect(prepareSpy.mock.calls.length).toBe(0);
      prepareSpy.mockRestore();

      // Preference update invalidates immediately.
      prefs.upsert({ repository: root, host: "claude-code", presence: "silent" });
      const afterPref = await invokeOperation(presentationGet, stores, { repository: root, host: "claude-code" }, caller);
      expect(afterPref).toMatchObject({ presence: "silent", repositoryState: "not-set-up" });

      // Stopping the repository invalidates immediately.
      const repoKey = (first as { scope: { repositoryKey: string } }).scope.repositoryKey;
      setRepositoryStarted(external, repoKey, false);
      const afterStop = await invokeOperation(presentationGet, stores, { repository: root, host: "claude-code" }, caller);
      expect(afterStop).toMatchObject({ presence: "silent", repositoryState: "stopped" });
    } finally {
      prefs.close();
      external.$client.close();
      stores.close();
    }
  });
});
