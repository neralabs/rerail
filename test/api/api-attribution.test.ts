/**
 * Attribution over the API (docs/attribution-registry.md, "Storage"): audits and violations say whose change they
 * read, a rule's activity counts unattributed violations apart, and provenance is recorded through it.
 */
import { mkdirSync, realpathSync, symlinkSync } from "node:fs";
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
  type AgentRef, type AuditAttribution, audits, checkouts, type Claimant, type CodeRuleViolation, type LogReason, openRerailDatabase, provenanceClaims, type RerailDatabase,
  repositories, sessions, SqliteAuditStore, steerFeedback,
  recordAuditFacts,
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

  function seedAudit(audit: { at: number; finishedAt?: number; path: string; attribution: AuditAttribution; claimants?: Claimant[]; logReason?: LogReason }): string {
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
    database.update(audits).set({ startedAt: audit.at, ...(audit.finishedAt === undefined ? {} : { finishedAt: audit.finishedAt }) })
      .where(eq(audits.auditId, auditId)).run();
    // The audit's history rows follow its times, as the recorder writes them when the audit does (decision 0801).
    recordAuditFacts(database, auditId);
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
      tie: seedAudit({ at: 2_100, path: "src/b.ts", attribution: "tie", claimants: [
        { sessionId: WRITER.sessionId, basis: "in-checkout", toolCallId: "shell-1" }, { sessionId: OTHER.sessionId, agentId: "sub-1", basis: "reached-in", toolCallId: "cd-1" },
      ] }),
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
      claimants: [
        { sessionId: WRITER.sessionId, basis: "in-checkout", toolCallId: "shell-1" }, { sessionId: OTHER.sessionId, agentId: "sub-1", basis: "reached-in", toolCallId: "cd-1" },
      ],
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
    // Each agent of the tie with its session's coding agent, which names it in the dashboard; the evidence is the audit's.
    expect(all.violations[1]!.claimants).toEqual([
      { sessionId: WRITER.sessionId, host: "codex" }, { sessionId: OTHER.sessionId, agentId: "sub-1", host: "claude-code" },
    ]);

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
    expect(rules[RULE]).toMatchObject({ violations: 2, loggedViolations: 0, unattributedViolations: 1, audits: 2, removed: true });
  });

  it("counts a tie's violations in each session that claimed it, its steer where it reached each, and once in its rule's figures", async () => {
    // The writer's own violation, a shared one with the other session's subagent, and a tie of the other session's two
    // agents alone, which that session claims twice.
    const own = seedAudit({ at: 2_000, finishedAt: 2_050, path: "src/a.ts", attribution: "writer" });
    const shared = seedAudit({ at: 2_100, finishedAt: 2_150, path: "src/b.ts", attribution: "tie", claimants: [{ sessionId: WRITER.sessionId }, { sessionId: OTHER.sessionId, agentId: "sub-1" }] });
    const subagents = seedAudit({ at: 2_200, finishedAt: 2_250, path: "src/c.ts", attribution: "tie", claimants: [{ sessionId: OTHER.sessionId }, { sessionId: OTHER.sessionId, agentId: "sub-1" }] });
    // The writer's steer went out before the shared violation's audit finished; the other session's after both its
    // audits did, and its agent declined it: the note answers the latest of them.
    sessionStore.append({ sessionId: WRITER.sessionId, kind: "steering-delivered", observedAt: 2_120, payload: { ruleIds: [RULE] } });
    sessionStore.append({ sessionId: OTHER.sessionId, kind: "steering-delivered", observedAt: 2_300, payload: { ruleIds: [RULE] } });
    database.insert(steerFeedback).values({ id: "note", ruleId: RULE, sessionId: OTHER.sessionId, repositoryId: "repo", reason: "kept on purpose", rerailVersion: "0", recordedAt: 2_310 }).run();

    type Counts = { sessionId: string; violationCount: number; steeredViolations: number; deliveredViolations: number; declinedViolations: number; declinedDeliveredViolations: number; sharedViolations: number };
    const { sessions: rows } = await getJson<{ sessions: Counts[] }>("/api/sessions");
    const row = (sessionId: string) => rows.find(candidate => candidate.sessionId === sessionId);
    // Each session shares the one violation with the other; the other session's two agents' tie is its own.
    expect(row(WRITER.sessionId)).toMatchObject({ violationCount: 2, steeredViolations: 2, deliveredViolations: 1, declinedViolations: 0, sharedViolations: 1 });
    expect(row(OTHER.sessionId)).toMatchObject({ violationCount: 2, steeredViolations: 2, deliveredViolations: 2, declinedViolations: 1, declinedDeliveredViolations: 1, sharedViolations: 1 });

    // A session's row counts what its list holds, and marks what reached its own agent.
    type Listed = { violations: Array<{ auditId: string; delivered: boolean; declinedReasons: string[] }>; total: number };
    const listed = async (sessionId: string) => {
      const body = await getJson<Listed>(`/api/violations?since=0&sessionId=${sessionId}`);
      return [body.total, body.violations.map(({ auditId, delivered, declinedReasons }) => ({ auditId, delivered, declinedReasons }))];
    };
    expect(await listed(WRITER.sessionId)).toEqual([2, [
      { auditId: shared, delivered: false, declinedReasons: [] }, { auditId: own, delivered: true, declinedReasons: [] },
    ]]);
    expect(await listed(OTHER.sessionId)).toEqual([2, [
      { auditId: subagents, delivered: true, declinedReasons: ["kept on purpose"] }, { auditId: shared, delivered: true, declinedReasons: [] },
    ]]);
    expect((await getJson<{ declined: { violations: number } }>(`/api/sessions/${OTHER.sessionId}`)).declined.violations).toBe(1);

    // The rule counts each violation once, as delivered when a steer of it reached any agent that claimed it, and both
    // sessions as reached; no session reads more steers than violations.
    const activity = await getJson<{ rules: Record<string, Record<string, unknown>>; sessions: { withViolations: number } }>("/api/rules/activity?since=0");
    expect(activity.rules[RULE]).toMatchObject({ violations: 3, loggedViolations: 0, deliveredViolations: 3, declinedViolations: 1, sessions: 2, rerails: 2 });
    expect(activity.sessions.withViolations).toBe(2);
    for (const counted of rows) expect(counted.deliveredViolations).toBeLessThanOrEqual(counted.violationCount);
  });

  // A session of another repository can claim a check this one recorded: its agent edited this repository's checkout
  // too. In one repository's figures, both the check and the session are that repository's.
  it("counts a violation two repositories' sessions shared only in the repository that recorded it, and for its sessions alone", async () => {
    const elsewhere = join(root, "elsewhere");
    database.insert(repositories).values({ repositoryKey: "other", displayName: "other", configuredAt: null, started: null, createdAt: 1, updatedAt: 1 }).run();
    database.insert(checkouts).values({ checkoutPath: elsewhere, repositoryKey: "other", cloneId: "other-clone", started: null, createdAt: 1, lastSeenAt: 1, accepted: true }).run();
    const here = { host: "codex" as const, sessionId: "here", cwd: root };
    const there = { host: "claude-code" as const, sessionId: "there", cwd: elsewhere };
    sessionStore.openSession(here, 1_000, "repo");
    sessionStore.openSession(there, 1_000, "other");
    // The other repository's session's own violation, then a shared one both sessions' agents made here; its steer
    // reached the other session after both audits finished, and its agent declined it: the note answers the shared one.
    const own = auditStore.start({
      sessionId: there.sessionId, workspaceRoot: elsewhere, scope: "touched-files", mode: "steer", revision: 1, catalogRevision: null,
      ruleRevisions: [{ ruleId: RULE, revision: 1 }], paths: ["src/own.ts"], attribution: "writer", claimants: [{ sessionId: there.sessionId }],
    });
    auditStore.finish(own, { status: "completed", violations: [violation("src/own.ts")], failures: [] });
    database.update(audits).set({ startedAt: 2_000, finishedAt: 2_050 }).where(eq(audits.auditId, own)).run();
    recordAuditFacts(database, own);
    const shared = seedAudit({ at: 2_100, finishedAt: 2_150, path: "src/b.ts", attribution: "tie", claimants: [{ sessionId: here.sessionId }, { sessionId: there.sessionId }] });
    sessionStore.append({ sessionId: there.sessionId, kind: "steering-delivered", observedAt: 2_300, payload: { ruleIds: [RULE] } });
    database.insert(steerFeedback).values({ id: "note", ruleId: RULE, sessionId: there.sessionId, repositoryId: "other", reason: "kept on purpose", rerailVersion: "0", recordedAt: 2_310 }).run();

    type Row = { auditId: string; logged: boolean; delivered: boolean; declinedReasons: string[]; attribution: string; claimants: Array<{ sessionId: string }>; claimantsElsewhere: number };
    type Counts = { sessionId: string; violationCount: number; steeredViolations: number; deliveredViolations: number; declinedViolations: number; sharedViolations: number };
    const counts = (rows: readonly Row[]) => ({
      violations: rows.length,
      steered: rows.filter(row => !row.logged).length,
      delivered: rows.filter(row => !row.logged && row.delivered).length,
      declined: rows.filter(row => !row.logged && row.declinedReasons.length > 0).length,
      shared: rows.filter(row => row.attribution === "tie").length,
    });
    const figures = async (scope: string) => {
      const query = scope === "" ? "since=0" : `since=0&repository=${scope}`;
      const { sessions } = await getJson<{ sessions: Counts[] }>(`/api/sessions?${query}`);
      const lists: Record<string, ReturnType<typeof counts>> = {};
      for (const row of sessions) {
        const { violations } = await getJson<{ violations: Row[] }>(`/api/violations?${query}&sessionId=${row.sessionId}`);
        lists[row.sessionId] = counts(violations);
        // Every session's row counts what its list holds.
        expect({ violations: row.violationCount, steered: row.steeredViolations, delivered: row.deliveredViolations, declined: row.declinedViolations, shared: row.sharedViolations }, `${row.sessionId} in ${scope}`)
          .toEqual(lists[row.sessionId]);
        const detail = await getJson<{ declined: { violations: number } }>(`/api/sessions/${row.sessionId}${scope === "" ? "" : `?repository=${scope}`}`);
        expect(detail.declined.violations, `${row.sessionId}'s header in ${scope}`).toBe(row.declinedViolations);
      }
      // The rule's figures count what its list holds, and its sessions are the ones its rows name.
      const rule = (await getJson<{ rules: Record<string, { violations: number; deliveredViolations: number; declinedViolations: number; sessions: number }> }>(`/api/rules/activity?${query}`)).rules[RULE]!;
      const { violations: rows } = await getJson<{ violations: Row[] }>(`/api/violations?${query}&ruleId=${encodeURIComponent(RULE)}`);
      const named = new Set(rows.flatMap(row => row.claimants.map(claimant => claimant.sessionId)));
      expect({ violations: rule.violations, delivered: rule.deliveredViolations, declined: rule.declinedViolations, sessions: rule.sessions }, `the rule in ${scope}`)
        .toEqual({ ...(({ violations, delivered, declined }) => ({ violations, delivered, declined }))(counts(rows)), sessions: named.size });
      return { lists, rows };
    };

    // Here: the shared violation, for this repository's session alone, which no steer of reached.
    const repo = await figures("repo");
    expect(repo.lists).toEqual({ here: { violations: 1, steered: 1, delivered: 0, declined: 0, shared: 1 } });
    expect(repo.rows.map(row => [row.auditId, row.claimants.map(claimant => claimant.sessionId), row.claimantsElsewhere])).toEqual([[shared, ["here"], 1]]);
    // The other repository's session, named in this repository's history, marks nothing here either.
    const named = await getJson<{ violations: Row[] }>(`/api/violations?since=0&repository=repo&sessionId=${there.sessionId}`);
    expect(named.violations.map(row => [row.auditId, row.delivered, row.declinedReasons])).toEqual([[shared, false, []]]);
    // There: the other session's own violation alone, delivered.
    const other = await figures("other");
    expect(other.lists).toEqual({ there: { violations: 1, steered: 1, delivered: 1, declined: 0, shared: 0 } });
    expect(other.rows.map(row => row.auditId)).toEqual([own]);
    // Every repository: the shared violation in both sessions, delivered and declined in the one its steer reached.
    const every = await figures("");
    // The file's other sessions, which have none, list too.
    expect({ here: every.lists.here, there: every.lists.there }).toEqual({
      here: { violations: 1, steered: 1, delivered: 0, declined: 0, shared: 1 },
      there: { violations: 2, steered: 2, delivered: 2, declined: 1, shared: 1 },
    });
  });

  it("lists a rule whose only violations in range are unattributed, for its history", async () => {
    seedAudit({ at: 2_000, path: "src/c.ts", attribution: "unattributed", logReason: "unattributed" });

    const { rules } = await getJson<{ rules: Record<string, Record<string, unknown>> }>("/api/rules/activity?since=1000");

    expect(rules[RULE]).toMatchObject({ violations: 0, unattributedViolations: 1, removed: true });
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

  it("filters violations, sessions and rule activity by checkout, separating main checkouts from nested and sibling worktrees", async () => {
    const base = realpathSync.native(root);
    const main = join(base, "main");
    const nested = join(main, ".claude", "worktrees", "agent-1");
    const sibling = join(base, "wt-sibling");
    database.insert(checkouts).values([
      { checkoutPath: main, repositoryKey: "repo", cloneId: "clone", started: null, createdAt: 2, lastSeenAt: 2, accepted: true },
      { checkoutPath: nested, repositoryKey: "repo", cloneId: "clone", started: null, createdAt: 3, lastSeenAt: 3, accepted: true },
      { checkoutPath: sibling, repositoryKey: "repo", cloneId: "clone", started: null, createdAt: 4, lastSeenAt: 4, accepted: true },
    ]).run();

    sessionStore.openSession({ host: "codex", sessionId: "s-main", cwd: join(main, "src") }, 1_000, "repo");
    sessionStore.openSession({ host: "claude-code", sessionId: "s-nested", cwd: nested }, 1_100, "repo");
    sessionStore.openSession({ host: "cursor", sessionId: "s-sibling", cwd: sibling }, 1_200, "repo");

    const record = (sessionId: string | null, workspaceRoot: string, path: string, at: number, attribution: AuditAttribution): string => {
      const id = auditStore.start({
        sessionId: sessionId ?? "s-main",
        workspaceRoot,
        scope: "touched-files",
        mode: "steer",
        revision: 1,
        catalogRevision: null,
        ruleRevisions: [{ ruleId: RULE, revision: 1 }],
        paths: [path],
        attribution,
        ...(sessionId === null ? {} : { claimants: [{ sessionId }] }),
      });
      auditStore.finish(id, { status: "completed", violations: [violation(path)], failures: [] });
      database.update(audits).set({ startedAt: at, finishedAt: at + 20 }).where(eq(audits.auditId, id)).run();
      recordAuditFacts(database, id);
      return id;
    };

    const mainAudit = record("s-main", main, "src/main.ts", 2_000, "writer");
    const mainUnattributed = record(null, main, "src/unattributed.ts", 2_050, "unattributed");
    const nestedAudit = record("s-nested", nested, "src/nested.ts", 2_100, "writer");
    const siblingAudit = record("s-sibling", sibling, "src/sibling.ts", 2_200, "writer");
    sessionStore.append({ sessionId: "s-main", kind: "steering-delivered", observedAt: 2_300, payload: { ruleIds: [RULE] } });
    sessionStore.append({ sessionId: "s-nested", kind: "steering-delivered", observedAt: 2_310, payload: { ruleIds: [RULE] } });

    const repoViolations = await getJson<{ total: number; violations: Array<{ auditId: string }> }>("/api/violations?since=0&repository=repo");
    expect(repoViolations.total).toBe(4);
    expect(repoViolations.violations.map(entry => entry.auditId)).toEqual([siblingAudit, nestedAudit, mainUnattributed, mainAudit]);

    const repoSessions = await getJson<{ total: number; sessions: Array<{ sessionId: string }> }>("/api/sessions?since=0&repository=repo");
    expect(repoSessions.total).toBe(3);

    const check = async (checkout: string, expectedAudits: string[], expectedSessions: string[], expectedActivity: Record<string, unknown>, expectedSummary: Record<string, unknown>) => {
      const q = `since=0&repository=repo&checkout=${encodeURIComponent(checkout)}`;
      const v = await getJson<{ total: number; violations: Array<{ auditId: string }> }>(`/api/violations?${q}`);
      expect(v.total, `violations total for ${checkout}`).toBe(expectedAudits.length);
      expect(v.violations.map(entry => entry.auditId), `violations for ${checkout}`).toEqual(expectedAudits);

      const s = await getJson<{ total: number; sessions: Array<{ sessionId: string; violationCount: number }> }>(`/api/sessions?${q}`);
      expect(s.total, `sessions total for ${checkout}`).toBe(expectedSessions.length);
      expect(s.sessions.map(entry => entry.sessionId), `sessions for ${checkout}`).toEqual(expectedSessions);

      const a = await getJson<{ rules: Record<string, Record<string, unknown>>; sessions: Record<string, number> }>(`/api/rules/activity?${q}`);
      expect(a.rules[RULE], `rule activity for ${checkout}`).toMatchObject(expectedActivity);
      expect(a.sessions, `session summary for ${checkout}`).toEqual(expectedSummary);
    };

    await check(main, [mainUnattributed, mainAudit], ["s-main"],
      { violations: 1, unattributedViolations: 1, sessions: 1, audits: 1, rerails: 1, deliveredViolations: 1 },
      { started: 1, active: 1, withViolations: 1, steers: 1 });
    await check(nested, [nestedAudit], ["s-nested"],
      { violations: 1, unattributedViolations: 0, sessions: 1, audits: 1, rerails: 1, deliveredViolations: 1 },
      { started: 1, active: 1, withViolations: 1, steers: 1 });
    await check(sibling, [siblingAudit], ["s-sibling"],
      { violations: 1, unattributedViolations: 0, sessions: 1, audits: 1, rerails: 0, deliveredViolations: 0 },
      { started: 1, active: 1, withViolations: 1, steers: 0 });

    // Cross-checkout work: a session opened in main that audits a file in sibling appears in sibling's sessions too,
    // so sibling never shows "1 session with violations of 0 sessions".
    const crossAudit = record("s-main", sibling, "src/cross.ts", 2_400, "writer");
    const siblingAfter = await getJson<{ total: number; sessions: Array<{ sessionId: string }> }>(
      `/api/sessions?since=0&repository=repo&checkout=${encodeURIComponent(sibling)}`,
    );
    expect(siblingAfter.total).toBe(2);
    expect(siblingAfter.sessions.map(entry => entry.sessionId).sort()).toEqual(["s-main", "s-sibling"]);
    const siblingViolationsAfter = await getJson<{ total: number; violations: Array<{ auditId: string }> }>(
      `/api/violations?since=0&repository=repo&checkout=${encodeURIComponent(sibling)}`,
    );
    expect(siblingViolationsAfter.violations.map(entry => entry.auditId)).toContain(crossAudit);

    // A session opened outside any recorded checkout persists canonical physicalPath(cwd) in sessions.checkout_path
    // (preserving symlink and drive-letter canonicalization) so sessionInCheckout matches once the checkout is recorded,
    // while a deeper nested checkout's session is never attributed to its parent.
    const lateRoot = await mkdtemp(join(tmpdir(), "rerail-api-late-"));
    try {
      const realLateRoot = realpathSync.native(lateRoot);
      const lateCheckout = join(realLateRoot, "late-wt");
      const lateNested = join(lateCheckout, "nested-wt");
      mkdirSync(join(lateCheckout, "src"), { recursive: true });
      mkdirSync(join(lateNested, "src"), { recursive: true });
      const lateAlias = join(realLateRoot, "late-wt-link");
      symlinkSync(lateCheckout, lateAlias, "junction");

      sessionStore.openSession({ host: "codex", sessionId: "s-before-record", cwd: join(lateCheckout, "src") }, 2_500, "repo");
      sessionStore.openSession({ host: "codex", sessionId: "s-before-record-symlink", cwd: join(lateAlias, "src") }, 2_550, "repo");
      sessionStore.openSession({ host: "codex", sessionId: "s-before-record-nested", cwd: join(lateNested, "src") }, 2_600, "repo");
      expect(database.select({ checkoutPath: sessions.checkoutPath, canonicalCwd: sessions.canonicalCwd }).from(sessions)
        .where(eq(sessions.sessionId, "s-before-record")).get()).toEqual({ checkoutPath: null, canonicalCwd: join(lateCheckout, "src") });
      expect(database.select({ checkoutPath: sessions.checkoutPath, canonicalCwd: sessions.canonicalCwd }).from(sessions)
        .where(eq(sessions.sessionId, "s-before-record-symlink")).get()).toEqual({ checkoutPath: null, canonicalCwd: join(lateCheckout, "src") });

      database.insert(checkouts).values([
        { checkoutPath: lateCheckout, repositoryKey: "repo", cloneId: "clone", started: null, createdAt: 5, lastSeenAt: 5, accepted: true },
        { checkoutPath: lateNested, repositoryKey: "repo", cloneId: "clone-nested", started: null, createdAt: 6, lastSeenAt: 6, accepted: true },
      ]).run();
      const lateSessions = await getJson<{ total: number; sessions: Array<{ sessionId: string }> }>(
        `/api/sessions?since=0&repository=repo&checkout=${encodeURIComponent(lateCheckout)}`,
      );
      expect(lateSessions.total).toBe(2);
      expect(lateSessions.sessions.map(entry => entry.sessionId).sort()).toEqual(["s-before-record", "s-before-record-symlink"]);

      const lateNestedSessions = await getJson<{ total: number; sessions: Array<{ sessionId: string }> }>(
        `/api/sessions?since=0&repository=repo&checkout=${encodeURIComponent(lateNested)}`,
      );
      expect(lateNestedSessions.total).toBe(1);
      expect(lateNestedSessions.sessions.map(entry => entry.sessionId)).toEqual(["s-before-record-nested"]);

      // A session opened inside a recorded nested checkout stores checkout_path = lateNested; once that nested
      // checkout is pruned/forgotten from `checkouts`, its historical sessions must NOT leak into the enclosing checkout.
      sessionStore.openSession({ host: "codex", sessionId: "s-in-nested", cwd: join(lateNested, "src") }, 2_650, "repo");
      expect(database.select({ checkoutPath: sessions.checkoutPath }).from(sessions)
        .where(eq(sessions.sessionId, "s-in-nested")).get()).toEqual({ checkoutPath: lateNested });
      database.delete(checkouts).where(eq(checkouts.checkoutPath, lateNested)).run();
      const parentAfterPrune = await getJson<{ total: number; sessions: Array<{ sessionId: string }> }>(
        `/api/sessions?since=0&repository=repo&checkout=${encodeURIComponent(lateCheckout)}`,
      );
      expect(parentAfterPrune.sessions.map(entry => entry.sessionId)).not.toContain("s-in-nested");
    } finally {
      await removeFolder(lateRoot);
    }
  });
});
