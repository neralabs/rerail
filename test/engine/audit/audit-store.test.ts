import { mkdtemp } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import Database from "better-sqlite3";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { AuditInput } from "../../../src/engine/audit/audit.js";
import { SqliteAuditReader, SqliteAuditStore } from "../../../src/engine/audit/audit-store.js";
import { requireRecordWritesMade } from "../../../src/engine/storage/record-writes.js";
import { removeFolder } from "../../support/platform/remove-folder.js";

const temporaryDirectories: string[] = [];

afterEach(async () => {
  await Promise.all(temporaryDirectories.splice(0).map((path) => removeFolder(path)));
});

async function temporaryDatabase(): Promise<string> {
  const root = await mkdtemp(join(tmpdir(), "rerail-policy-runs-"));
  temporaryDirectories.push(root);
  return join(root, ".rerail", "rerail.sqlite");
}

const input = {
  sessionId: "session-a",
  workspaceRoot: "/workspace",
  scope: "touched-files" as const,
  mode: "steer" as const,
  revision: 3,
  catalogRevision: null,
  ruleRevisions: [],
  paths: ["src/a.ts"],
  ruleProvenance: [{
    ruleId: "code-rule-a",
    revision: 7,
    payloadHash: "sha256:code-rule-a",
    applicability: "project" as const,
    projectId: "project-a",
    origin: "user" as const,
  }],
};

describe("SQLite audit persistence", () => {
  it("persists terminal violations and failure payloads across reopen", async () => {
    const path = await temporaryDatabase();
    const first = new SqliteAuditStore(path);
    const original = first.start(input);
    first.finish(original, {
      status: "failed",
      violations: [
        {
          id: "violation-1",
          ruleId: "code-rule-a",
          clauseId: "clause-a",
          code: "forbidden-call",
          mode: "block",
          message: "forbidden call",
          path: "src/a.ts",
          captures: {},
          variables: {},
        },
      ],
      failures: [{ clauseId: "clause-b", code: "adapter-error", message: "native evaluator exited", stage: "evaluate" }],
    });
    const followUp = first.start({ ...input, revision: 4 });
    first.finish(followUp, { status: "completed" });
    first.close();

    const reopened = new SqliteAuditStore(path);
    expect(reopened.list()).toMatchObject({
      total: 2,
      audits: expect.arrayContaining([
        expect.objectContaining({
          auditId: original,
          status: "failed",
          ruleProvenance: input.ruleProvenance,
          violations: [expect.objectContaining({ id: "violation-1", captures: {}, variables: {} })],
          failures: [
            { clauseId: "clause-b", code: "adapter-error", message: "native evaluator exited", stage: "evaluate" },
          ],
        }),
        expect.objectContaining({ auditId: followUp, status: "completed", violations: [], failures: [] }),
      ]),
    });
    reopened.close();
  });

  it("interrupts only running work for the selected session and pages SQL-filtered history", async () => {
    const store = new SqliteAuditStore(await temporaryDatabase());
    const interrupted = store.start(input);
    const otherSession = store.start({ ...input, sessionId: "session-b", scope: "repository", mode: "log", paths: ["src/b.ts"] });
    const alreadyFinished = store.start({ ...input, scope: "ai-output", mode: "log", paths: ["src/c.ts"] });
    store.finish(alreadyFinished, { status: "completed" });

    store.interrupt("session-a");
    store.finish(interrupted, { status: "completed" });

    expect(store.list({ sessionId: "session-a", status: "interrupted" })).toMatchObject({
      total: 1,

      audits: [expect.objectContaining({ auditId: interrupted, status: "interrupted", violations: [], failures: [] })],
    });
    expect(store.list({ sessionId: "session-a", status: "completed" })).toMatchObject({
      total: 1,
      audits: [expect.objectContaining({ auditId: alreadyFinished })],
    });
    expect(store.list({ sessionId: "session-b", status: "running", scope: "repository", mode: "log" })).toMatchObject({
      total: 1,
      audits: [expect.objectContaining({ auditId: otherSession, scope: "repository", mode: "log" })],
    });
    expect(store.list({ sessionId: "session-b", scope: "repository", mode: "steer" })).toEqual({ total: 0, audits: [] });
    expect(store.list({ sessionId: "session-a", limit: 1, offset: 1 })).toMatchObject({
      total: 2,
      audits: [expect.any(Object)],
    });
    store.close();
  });

  it("records an audit the repository owns under its checkout's repository and no session, and its recorder's open interrupts it", async () => {
    const path = await temporaryDatabase();
    const store = new SqliteAuditStore(path);
    const client = new Database(path);
    try {
      client.prepare("INSERT INTO repositories (repository_key, display_name, created_at, updated_at) VALUES ('repo', 'repo', 1, 1)").run();
      client.prepare("INSERT INTO checkouts (checkout_path, repository_key, clone_id, created_at, last_seen_at, accepted) VALUES ('/workspace', 'repo', 'clone', 1, 1, 1)").run();
      const owned = store.start({ ...input, owner: "repository", mode: "log" });
      const other = store.start({ ...input, sessionId: "session-b", owner: "repository", mode: "log" });
      expect(store.get(owned)).toMatchObject({ sessionId: null, repositoryId: "repo", recordedBy: "session-a" });
      expect(store.list({}, ["repo"]).audits.map(audit => audit.auditId).sort()).toEqual([owned, other].sort());
      expect(store.list({}, ["another"]).total).toBe(0);
      // The session that ran it opens again: what it left running for the repository is over, another session's is not.
      store.interrupt("session-a");
      expect([store.get(owned)?.status, store.get(other)?.status]).toEqual(["interrupted", "running"]);
      // A checkout Rerail has not recorded names no repository to own the audit.
      expect(() => store.start({ ...input, owner: "repository", workspaceRoot: "/elsewhere" })).toThrow("No repository is recorded for /elsewhere");
    } finally {
      client.close();
      store.close();
    }
  });

  // #1617: every audit records where the change it checks came from, as its start says or as its attribution proves:
  // never `ongoing`, which only audits recorded before origins were kept hold.
  it("records the origin of each audit's change, and a Git operation only with Git's", async () => {
    const path = await temporaryDatabase();
    const store = new SqliteAuditStore(path);
    const client = new Database(path);
    try {
      // A tie or unattributed audit is the repository's: its checkout names it.
      client.prepare("INSERT INTO repositories (repository_key, display_name, created_at, updated_at) VALUES ('repo', 'repo', 1, 1)").run();
      client.prepare("INSERT INTO checkouts (checkout_path, repository_key, clone_id, created_at, last_seen_at, accepted) VALUES ('/workspace', 'repo', 'clone', 1, 1, 1)").run();
      const sourced = (extra: Partial<AuditInput>) => {
        const audit = store.get(store.start({ ...input, ...extra }));
        return [audit?.origin, audit?.gitOperation];
      };
      expect([
        sourced({ attribution: "writer" }),
        sourced({ attribution: "tie", claimants: [{ sessionId: "session-a" }, { sessionId: "session-b" }] }),
        sourced({ attribution: "unattributed", mode: "log" }),
        sourced({ attribution: "unattributed", mode: "log", origin: "git", gitOperation: "checkout" }),
        sourced({ origin: "rerail", logReason: "rewind", mode: "log" }),
        sourced({ origin: "scan" }),
        sourced({ origin: "agent", gitOperation: "checkout" }),
        sourced({}),
      ]).toEqual([
        ["agent", null], ["agent", null], ["unknown", null], ["git", "checkout"], ["rerail", null], ["scan", null], ["agent", null], ["unknown", null],
      ]);
    } finally {
      client.close();
      store.close();
    }
  });

  // #1617: a tie records what each claimant had, so a wrong one can be traced.
  it("keeps each claimant's evidence with its audit, and reads none for a claimant recorded without it", async () => {
    const path = await temporaryDatabase();
    const store = new SqliteAuditStore(path);
    const client = new Database(path);
    try {
      client.prepare("INSERT INTO repositories (repository_key, display_name, created_at, updated_at) VALUES ('repo', 'repo', 1, 1)").run();
      client.prepare("INSERT INTO checkouts (checkout_path, repository_key, clone_id, created_at, last_seen_at, accepted) VALUES ('/workspace', 'repo', 'clone', 1, 1, 1)").run();
      const tie = store.start({ ...input, attribution: "tie", claimants: [
        { sessionId: "session-a", basis: "in-checkout", toolCallId: "shell-1" },
        { sessionId: "session-b", agentId: "worker", basis: "declared" },
        { sessionId: "session-c" },
      ] });
      expect(store.get(tie)?.claimants).toEqual([
        { sessionId: "session-a", basis: "in-checkout", toolCallId: "shell-1" },
        { sessionId: "session-b", agentId: "worker", basis: "declared" },
        { sessionId: "session-c" },
      ]);
      // The violations' readers name the agents alone.
      expect(store.claimants([tie]).get(tie)).toEqual([{ sessionId: "session-a" }, { sessionId: "session-b", agentId: "worker" }, { sessionId: "session-c" }]);
      expect(() => client.prepare("UPDATE audit_claimants SET basis = 'guessed' WHERE audit_id = ?").run(tie)).toThrow(/CHECK constraint failed/u);
    } finally {
      client.close();
      store.close();
    }
  });

  it("leaves running the writer audit another session runs for a session that opens again, and interrupts it at its runner's open", async () => {
    const store = new SqliteAuditStore(await temporaryDatabase());
    // Session b's evaluator audits a change session a's agent wrote: the audit is a's, run by b.
    const writer = { ...input, sessionId: "session-b", attribution: "writer" as const, claimants: [{ sessionId: "session-a" }] };
    const ranForA = store.start(writer);
    expect(store.get(ranForA)).toMatchObject({ sessionId: "session-a", recordedBy: "session-b", status: "running" });

    store.interrupt("session-a");
    const violation = { id: "violation-1", ruleId: "code-rule-a", clauseId: "clause-a", code: "forbidden-call", mode: "steer" as const, message: "forbidden call", path: "src/a.ts", captures: {}, variables: {} };
    store.finish(ranForA, { status: "completed", violations: [violation], failures: [] });
    expect(store.get(ranForA)).toMatchObject({ status: "completed", violations: [expect.objectContaining({ id: "violation-1" })] });

    const again = store.start(writer);
    store.interrupt("session-b");
    expect(store.get(again)?.status).toBe("interrupted");
    store.close();
  });

  // Every evaluator's open interrupts its session's earlier runs. Before, it updated with nothing to match and waited up
  // to 5 s on the daemon's thread for another process's write lock.
  it("interrupts a session with nothing running without waiting for another process's write lock", async () => {
    const path = await temporaryDatabase();
    const store = new SqliteAuditStore(path);
    store.finish(store.start(input), { status: "completed" });
    const writer = new Database(path);
    const statementProto = Object.getPrototypeOf(writer.prepare("SELECT 1")) as Database.Statement;
    const runSpy = vi.spyOn(statementProto, "run");
    try {
      writer.exec("BEGIN IMMEDIATE");
      store.interrupt("session-a");
      expect(writer.inTransaction).toBe(true);
      // No write lock was attempted and no write was queued behind the held lock.
      expect(runSpy).not.toHaveBeenCalled();
      expect(() => requireRecordWritesMade(path)).not.toThrow();
    } finally {
      runSpy.mockRestore();
      if (writer.inTransaction) writer.exec("ROLLBACK");
      writer.close();
      store.close();
    }
  });

  it("assembles bounded result pages in SQLite without a JavaScript result aggregate", async () => {
    const path = await temporaryDatabase();
    const store = new SqliteAuditStore(path);
    const auditId = store.start(input);
    const violation = {
      id: "violation-1",
      ruleId: "code-rule-a",
      clauseId: "clause-a",
      code: "forbidden-call",
      mode: "steer" as const,
      message: "forbidden call",
      path: "src/a.ts",
      captures: {},
      variables: {},
    };
    store.appendResultPage(auditId, 0, { violations: [violation], failures: [] });
    store.appendResultPage(auditId, 1, {
      violations: [{ ...violation, id: "violation-2", path: "src/b.ts" }],
      failures: [{ clauseId: "clause-b", code: "adapter-error", message: "failed", stage: "evaluate" }],
    });
    store.finishResultPages(auditId, "failed");

    expect(store.get(auditId)).toMatchObject({
      status: "failed",
      violations: [{ id: "violation-1" }, { id: "violation-2" }],
      failures: [{ clauseId: "clause-b" }],
    });
    const pages = new Database(path);
    try {
      expect(pages.prepare("SELECT count(*) AS count FROM audit_result_pages").get()).toEqual({ count: 0 });
    } finally {
      // Left open, it holds the database until collected, and Windows then refuses to remove the test's folder.
      pages.close();
    }
    store.close();
  });



  it("keeps a read-only listing empty until the database exists", async () => {
    const path = await temporaryDatabase();
    const reader = new SqliteAuditReader(path);
    expect(reader.list()).toEqual({ audits: [], total: 0 });
    reader.close();
  });

  it("reads, read-only, a database only an earlier build wrote, which has no unlisted-failure table", async () => {
    const path = await temporaryDatabase();
    const store = new SqliteAuditStore(path);
    const auditId = store.start(input);
    store.finish(auditId, { status: "failed", failures: [{ clauseId: "c", code: "adapter-error", message: "m" }] });
    store.close();
    recordRepositoryAudit(path, input.workspaceRoot, auditId);
    const earlier = new Database(path);
    earlier.exec("DROP TABLE audit_unlisted_failures");
    earlier.close();
    const reader = new SqliteAuditReader(path);
    const counts = { failureCount: 1, unlistedFailureCount: 0 };
    expect(reader.get(auditId)).toMatchObject(counts);
    expect(reader.list().audits).toEqual([expect.objectContaining(counts)]);
    expect(reader.latestSummary("session-a")).toMatchObject(counts);
    expect(reader.listRepositoryAudits()).toMatchObject({ total: 1, repositories: [{ audit: counts }] });
    reader.close();
  });

  it("keeps a running audit's unlisted count with its progress, and replaces it when the audit finishes", async () => {
    const path = await temporaryDatabase();
    const store = new SqliteAuditStore(path);
    const failures = [{ clauseId: "c", code: "adapter-error" as const, message: "m" }];
    const auditId = store.start(input);
    store.progress(auditId, { violations: [], failures, unlistedFailureCount: 30 });
    expect(store.get(auditId)).toMatchObject({ status: "running", failureCount: 31, unlistedFailureCount: 30 });
    store.progress(auditId, { violations: [], failures, unlistedFailureCount: 45 });
    expect(store.get(auditId)).toMatchObject({ failureCount: 46, unlistedFailureCount: 45 });
    store.finish(auditId, { status: "failed", failures });
    expect(store.get(auditId)).toMatchObject({ status: "failed", failureCount: 1, unlistedFailureCount: 0 });
    const interrupted = store.start(input);
    store.progress(interrupted, { violations: [], failures, unlistedFailureCount: 9 });
    store.interrupt("session-a");
    expect(store.get(interrupted)).toMatchObject({ status: "interrupted", failureCount: 10, unlistedFailureCount: 9 });
    store.close();
  });

  it("counts each audit's own unlisted failures, never another audit's", async () => {
    const path = await temporaryDatabase();
    const store = new SqliteAuditStore(path);
    const failures = [{ clauseId: "c", code: "adapter-error" as const, message: "m" }];
    const many = store.start({ ...input, sessionId: "many", workspaceRoot: "/many" });
    store.finish(many, { status: "failed", failures, unlistedFailureCount: 30 });
    const listed = store.start({ ...input, sessionId: "listed", workspaceRoot: "/listed" });
    store.finish(listed, { status: "failed", failures: [...failures, ...failures, ...failures] });
    recordRepositoryAudit(path, "/many", many);
    recordRepositoryAudit(path, "/listed", listed);
    // Each reader is closed before the folder is removed: Windows will not delete a database file a connection holds.
    const separate = new SqliteAuditReader(path);
    for (const reader of [store, separate]) {
      expect(reader.get(many)).toMatchObject({ failureCount: 31, unlistedFailureCount: 30 });
      expect(reader.get(listed)).toMatchObject({ failureCount: 3, unlistedFailureCount: 0 });
      expect(reader.list().audits.map(({ auditId, failureCount }) => [auditId, failureCount]).sort())
        .toEqual([[listed, 3], [many, 31]].sort());
      expect(reader.latestSummary("many")).toMatchObject({ failureCount: 31, unlistedFailureCount: 30 });
      expect(reader.latestSummary("listed")).toMatchObject({ failureCount: 3, unlistedFailureCount: 0 });
      expect(reader.listRepositoryAudits().repositories.map(({ workspaceRoot, audit }) =>
        [workspaceRoot, audit?.failureCount, audit?.unlistedFailureCount])).toEqual([["/listed", 3, 0], ["/many", 31, 30]]);
    }
    separate.close();
    store.close();
  });

  it("gives the session's latest audit's one failure, and counts the .rerail rules a budget kept from the checkout apart", async () => {
    const path = await temporaryDatabase();
    const store = new SqliteAuditStore(path);
    const one = store.start({ ...input, sessionId: "one" });
    store.finish(one, { status: "failed", failures: [{ clauseId: "source", code: "source-incomplete", message: "Source exceeds 1000000 byte policy limit", path: "web/openapi.json", stage: "read" }] });
    expect(store.latestSummary("one")).toMatchObject({ failureCount: 1, onlyFailure: { path: "web/openapi.json", message: "Source exceeds 1000000 byte policy limit" } });
    // One failure the list leaves out names nothing the summary can read.
    const unlisted = store.start({ ...input, sessionId: "unlisted" });
    store.finish(unlisted, { status: "failed", failures: [], unlistedFailureCount: 1 });
    expect(store.latestSummary("unlisted")).toMatchObject({ failureCount: 1, onlyFailure: null });
    const gaps = store.start({ ...input, sessionId: "gaps" });
    const outOfTime = (ruleId: string) => ({ ruleId, clauseId: "run", code: "budget-exceeded" as const, message: "The .rerail run was stopped", stage: "evaluate" as const });
    store.finish(gaps, {
      status: "completed",
      failures: [outOfTime("a"), outOfTime("b"), { ruleId: "c", clauseId: "Found", code: "budget-exceeded", message: "out of work", path: "a.ts", stage: "evaluate" }],
    });
    expect(store.latestSummary("gaps")).toMatchObject({ gapCount: 3, outOfWorkRuleCount: 3, outOfBudgetRuleCount: 2, onlyFailure: null });
    store.close();
  });
});

/** Records `auditId` as `workspaceRoot`'s repository audit, as the audit control does. */
function recordRepositoryAudit(path: string, workspaceRoot: string, auditId: string): void {
  const database = new Database(path);
  database.prepare(`INSERT INTO repository_audits (workspace_root, session_id, audit_id, status, started_at)
    VALUES (?, 'session-a', ?, 'failed', 1)`).run(workspaceRoot, auditId);
  database.close();
}
