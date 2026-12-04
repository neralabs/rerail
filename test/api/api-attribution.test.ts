/**
 * Attribution over the API (docs/attribution-registry.md, "Storage"): audits and violations say whose change they
 * read, a rule's activity counts unattributed violations apart, and provenance is recorded through it.
 */
import { mkdtemp } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { OpenAPIHono } from "@hono/zod-openapi";
import { eq } from "drizzle-orm";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { createRerailApi } from "../../src/api/http.js";
import { operations } from "../../src/api/operations.js";
import { DatabaseApiStores } from "../../src/api/stores.js";
import {
  type AgentRef, type AuditAttribution, audits, checkouts, type CodeRuleViolation, type LogReason, openRerailDatabase, provenanceClaims, type RerailDatabase,
  repositories, sessions, SqliteAuditStore,
} from "../../src/engine/index.js";
import { SqliteSessionStore } from "../../src/runtime/index.js";
import { removeFolder } from "../support/platform/remove-folder.js";

const RULE = "lib:no-console";
const WRITER = { host: "codex" as const, sessionId: "writer", cwd: "/workspace" };
const OTHER = { host: "claude-code" as const, sessionId: "other", cwd: "/workspace" };

const violation = (path: string): CodeRuleViolation => ({
  id: `violation-${path}`, ruleId: RULE, clauseId: "console-call", code: "forbidden-call", mode: "steer", message: "no console",
  path, span: { startByte: 0, endByte: 9, startLine: 1, startColumn: 1, endLine: 1, endColumn: 9 }, captures: {}, variables: {},
});

describe("attribution over the API", () => {
  let root: string;
  let databasePath: string;
  let database: RerailDatabase;
  let auditStore: SqliteAuditStore;
  let sessionStore: SqliteSessionStore;
  let stores: DatabaseApiStores;
  let app: OpenAPIHono;

  beforeEach(async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-api-attribution-"));
    databasePath = join(root, "rerail.sqlite");
    database = openRerailDatabase(databasePath);
    auditStore = new SqliteAuditStore(databasePath);
    sessionStore = new SqliteSessionStore(databasePath);
    stores = new DatabaseApiStores(databasePath, {
      health: () => ({ pid: process.pid, database: { path: databasePath, exists: true }, native: { ok: true } }),
      origin: () => "http://127.0.0.1:4737",
    });
    app = createRerailApi(stores, operations, { version: "0.0.0-test" });
    sessionStore.openSession(WRITER);
    sessionStore.openSession(OTHER);
    // An audit no session owns is its checkout's repository's.
    database.insert(repositories).values({ repositoryKey: "repo", displayName: "repo", configuredAt: null, started: null, createdAt: 1, updatedAt: 1 }).run();
    database.insert(checkouts).values({ checkoutPath: root, repositoryKey: "repo", cloneId: "clone", started: null, createdAt: 1, lastSeenAt: 1, accepted: true }).run();
  });

  afterEach(async () => {
    for (const closeable of [stores, auditStore, sessionStore]) closeable.close();
    database.$client.close();
    await removeFolder(root);
  });

  function seedAudit(audit: { at: number; path: string; attribution: AuditAttribution; claimants?: AgentRef[]; logReason?: LogReason }): string {
    const auditId = auditStore.start({
      sessionId: WRITER.sessionId,
      workspaceRoot: root,
      scope: "touched-files",
      mode: audit.logReason === undefined ? "steer" : "log",
      revision: 1,
      catalogRevision: null,
      ruleRevisions: [{ ruleId: RULE, revision: 1 }],
      paths: [audit.path],
      attribution: audit.attribution,
      ...(audit.claimants === undefined ? {} : { claimants: audit.claimants }),
      ...(audit.logReason === undefined ? {} : { logReason: audit.logReason }),
    });
    auditStore.finish(auditId, { status: "completed", violations: [violation(audit.path)], failures: [] });
    database.update(audits).set({ startedAt: audit.at }).where(eq(audits.auditId, auditId)).run();
    return auditId;
  }

  async function getJson<T>(path: string): Promise<T> {
    const response = await app.request(path);
    expect(response.status).toBe(200);
    // Test boundary: the response is asserted against an expectation on the next line.
    return await response.json() as T;
  }

  async function put(path: string, body: unknown): Promise<Response> {
    return await app.request(path, { method: "PUT", headers: { "content-type": "application/json" }, body: JSON.stringify(body) });
  }

  function seedThree(): { writer: string; tie: string; unattributed: string } {
    return {
      writer: seedAudit({ at: 2_000, path: "src/a.ts", attribution: "writer" }),
      tie: seedAudit({ at: 2_100, path: "src/b.ts", attribution: "tie", claimants: [{ sessionId: WRITER.sessionId }, { sessionId: OTHER.sessionId, agentId: "sub-1" }] }),
      unattributed: seedAudit({ at: 2_200, path: "src/c.ts", attribution: "unattributed", logReason: "unattributed" }),
    };
  }

  it("lists each audit with whose change it read, why it only logged, and the agents it steered", async () => {
    const ids = seedThree();

    const { audits: listed } = await getJson<{ audits: Array<Record<string, unknown>> }>("/api/audits");
    const byId = new Map(listed.map(audit => [audit["auditId"], audit]));

    expect(byId.get(ids.writer)).toMatchObject({ sessionId: WRITER.sessionId, attribution: "writer", logReason: null, claimants: [{ sessionId: WRITER.sessionId }] });
    expect(byId.get(ids.tie)).toMatchObject({
      sessionId: null, repositoryId: "repo", recordedBy: WRITER.sessionId, attribution: "tie", logReason: null,
      claimants: [{ sessionId: WRITER.sessionId }, { sessionId: OTHER.sessionId, agentId: "sub-1" }],
    });
    expect(byId.get(ids.unattributed)).toMatchObject({ sessionId: null, repositoryId: "repo", attribution: "unattributed", logReason: "unattributed", claimants: [] });
  });

  it("gives each violation its audit's attribution, lists the unattributed apart, and a session's ties with it", async () => {
    const ids = seedThree();
    type Row = { auditId: string; sessionId: string | null; attribution: string | null; logReason: string | null; claimants: AgentRef[]; logged: boolean };

    const all = await getJson<{ violations: Row[]; total: number }>("/api/violations?since=0");
    expect(all.violations.map(({ auditId, sessionId, attribution, logReason, logged }) => ({ auditId, sessionId, attribution, logReason, logged }))).toEqual([
      { auditId: ids.unattributed, sessionId: null, attribution: "unattributed", logReason: "unattributed", logged: true },
      { auditId: ids.tie, sessionId: null, attribution: "tie", logReason: null, logged: false },
      { auditId: ids.writer, sessionId: WRITER.sessionId, attribution: "writer", logReason: null, logged: false },
    ]);
    expect(all.violations[1]!.claimants).toEqual([{ sessionId: WRITER.sessionId }, { sessionId: OTHER.sessionId, agentId: "sub-1" }]);

    const unattributed = await getJson<{ violations: Row[]; total: number }>("/api/violations?since=0&attribution=unattributed");
    expect([unattributed.total, unattributed.violations.map(row => row.auditId)]).toEqual([1, [ids.unattributed]]);

    // The other session wrote nothing alone: it has the tie it was steered for.
    const other = await getJson<{ violations: Row[] }>(`/api/violations?since=0&sessionId=${OTHER.sessionId}`);
    expect(other.violations.map(row => row.auditId)).toEqual([ids.tie]);

    expect((await app.request("/api/violations?since=0&attribution=nobody")).status).toBe(400);
  });

  it("counts a rule's unattributed violations apart from its figures, a tie among them as steered", async () => {
    seedThree();

    const { rules } = await getJson<{ rules: Record<string, Record<string, unknown>> }>("/api/rules/activity?since=1000");

    // The rule is in no repository's rules here, so it lists as removed while it has violations in range.
    expect(rules[RULE]).toMatchObject({ distinctViolations: 2, loggedViolations: 0, unattributedViolations: 1, audits: 2, removed: true });
  });

  it("lists a rule whose only violations in range are unattributed, for its history", async () => {
    seedAudit({ at: 2_000, path: "src/c.ts", attribution: "unattributed", logReason: "unattributed" });

    const { rules } = await getJson<{ rules: Record<string, Record<string, unknown>> }>("/api/rules/activity?since=1000");

    expect(rules[RULE]).toMatchObject({ distinctViolations: 0, unattributedViolations: 1, removed: true });
  });

  it("records a program's claims on files for an agent, each path once, from now on", async () => {
    const before = Date.now();
    const response = await put("/api/provenance/claims", {
      sessionId: WRITER.sessionId, agentId: "sub-1", paths: [join(root, "gen.ts"), join(root, "gen.ts"), join(root, "out.ts")], until: before + 60_000,
    });

    expect(response.status).toBe(200);
    expect(await response.json()).toEqual({ claims: 2 });
    const rows = database.select().from(provenanceClaims).all();
    expect(rows.map(({ sessionId, agentId, path, untilAt, source }) => ({ sessionId, agentId, path, untilAt, source }))).toEqual([
      { sessionId: WRITER.sessionId, agentId: "sub-1", path: join(root, "gen.ts"), untilAt: before + 60_000, source: "api" },
      { sessionId: WRITER.sessionId, agentId: "sub-1", path: join(root, "out.ts"), untilAt: before + 60_000, source: "api" },
    ]);
    expect(rows.every(row => row.fromAt >= before && row.createdAt === row.fromAt)).toBe(true);

    // A session's own agent is stored as '', with no end.
    expect(await (await put("/api/provenance/claims", { sessionId: OTHER.sessionId, paths: [join(root, "x.ts")] })).json()).toEqual({ claims: 1 });
    expect(database.select().from(provenanceClaims).where(eq(provenanceClaims.sessionId, OTHER.sessionId)).get())
      .toMatchObject({ agentId: "", untilAt: null });
  });

  it("counts a claim among the writers of a change only in its session's repository", async () => {
    // A person may claim any file for any session: a session of repository Y claims a file of this checkout's.
    sessionStore.openSession({ host: "codex", sessionId: "in-y", cwd: "/elsewhere" }, Date.now(), "y");
    const path = join(root, "gen.ts");
    expect(await (await put("/api/provenance/claims", { sessionId: "in-y", paths: [path] })).json()).toEqual({ claims: 1 });
    expect(await (await put("/api/provenance/claims", { sessionId: WRITER.sessionId, agentId: "sub-1", paths: [path] })).json()).toEqual({ claims: 1 });
    const now = Date.now();

    expect(sessionStore.declaredWriters(path, now, "repo")).toEqual([]);
    expect(sessionStore.declaredWriters(path, now, "y")).toEqual([{ sessionId: "in-y" }]);
    // Sessions of a checkout no repository is recorded for count for changes of such a checkout only.
    expect(sessionStore.declaredWriters(path, now, null)).toEqual([{ sessionId: WRITER.sessionId, agentId: "sub-1" }]);
  });

  it("refuses a claim on a relative path or on no path", async () => {
    expect((await put("/api/provenance/claims", { sessionId: WRITER.sessionId, paths: ["src/gen.ts"] })).status).toBe(400);
    expect((await put("/api/provenance/claims", { sessionId: WRITER.sessionId, paths: [] })).status).toBe(400);
    expect(database.select().from(provenanceClaims).all()).toEqual([]);
  });

  it("records the agent that started a session, and refuses a session that is not recorded or that started itself", async () => {
    const response = await put("/api/provenance/dispatch", { sessionId: OTHER.sessionId, by: { sessionId: WRITER.sessionId, agentId: "sub-1" } });

    expect(response.status).toBe(200);
    expect(await response.json()).toEqual({ sessionId: OTHER.sessionId, dispatchedBy: { sessionId: WRITER.sessionId, agentId: "sub-1" } });
    expect(database.select({ by: sessions.dispatchedBySessionId, agent: sessions.dispatchedByAgentId }).from(sessions)
      .where(eq(sessions.sessionId, OTHER.sessionId)).get()).toEqual({ by: WRITER.sessionId, agent: "sub-1" });
    expect((await getJson<{ session: { dispatchedBy: unknown } }>(`/api/sessions/${OTHER.sessionId}`)).session.dispatchedBy)
      .toEqual({ sessionId: WRITER.sessionId, agentId: "sub-1" });

    expect((await put("/api/provenance/dispatch", { sessionId: "missing", by: { sessionId: WRITER.sessionId } })).status).toBe(404);
    expect((await put("/api/provenance/dispatch", { sessionId: WRITER.sessionId, by: { sessionId: WRITER.sessionId } })).status).toBe(400);
  });
});
