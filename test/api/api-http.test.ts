import { realpathSync } from "node:fs";
import { mkdir, mkdtemp, readdir, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { OpenAPIHono } from "@hono/zod-openapi";
import type Database from "better-sqlite3";
import { eq } from "drizzle-orm";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { createRerailApi } from "../../src/api/http.js";
import { operations } from "../../src/api/operations.js";
import { repositoryRuleCounts } from "../../src/api/repository-operations.js";
import { DatabaseApiStores } from "../../src/api/stores.js";
import {
  addAttachment,
  loadRuleCatalog,
  openRerailDatabase,
  recordCheckout,
  type RerailDatabase,
  type CodeRuleViolation,
  SqliteAuditStore,
  upsertLibraryRule,
  audits,
  checkouts,
  events,
  libraryRules,
  repositories,
  steerFeedback,
  PACKAGE_ROOT,
  defaultRerailHome,
} from "../../src/engine/index.js";
import { runProgram } from "../support/processes/run-program.js";
import { MOCK_CODE_RULES, MOCK_CONVERSATION_RULES } from "../../src/cli/index.js";
import { SqliteSessionStore } from "../../src/runtime/index.js";
import { codingAgentHome, codingAgentStates, registerHarnesses, registrationRoot } from "../../src/setup/index.js";
import { installPack, uninstallPack } from "../support/installed-packs.js";
import { stubUserHome } from "../support/user-home.js";
import { removeFolder } from "../support/platform/remove-folder.js";
import { ruleCountsOf } from "../../ui/repo-rules.js";
import { withExperiments } from "../support/environment/experiments.js";

withExperiments("CONVERSATION_RULES");

/** The host a browser addressed the page to through a container port mapping; the fixture never binds it. */
const PAGE_HOST = "localhost:35831";
const SESSION = { host: "codex" as const, sessionId: "session-a", cwd: "/workspace" };
const WEB = "remote:github.com/acme/web";

const flagged: CodeRuleViolation = {
  id: "violation-1",
  ruleId: MOCK_CODE_RULES[0]!.id,
  clauseId: "console-call",
  code: "forbidden-call",
  mode: "block",
  message: "console.log is not allowed",
  path: "web/src/x.ts",
  span: { startByte: 0, endByte: 9, startLine: 1, startColumn: 1, endLine: 1, endColumn: 9 },
  captures: {},
  variables: {},
};

describe("Rerail API over HTTP", () => {
  let root: string;
  let databasePath: string;
  let app: OpenAPIHono;
  let stores: DatabaseApiStores;
  let auditStore: SqliteAuditStore;
  let sessionStore: SqliteSessionStore;
  let database: RerailDatabase;
  const originalRerailHome = process.env.RERAIL_HOME;

  beforeEach(async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-api-"));
    process.env.RERAIL_HOME = join(root, "home");
    // Core ships no packs; these tests add, configure and copy the complexity pack's rules.
    installPack("complexity");
    databasePath = join(root, "rerail.sqlite");
    database = openRerailDatabase(databasePath);
    auditStore = new SqliteAuditStore(databasePath);
    sessionStore = new SqliteSessionStore(databasePath);
    stores = new DatabaseApiStores(databasePath, {
      health: () => ({ pid: process.pid, database: { path: databasePath, exists: true }, native: { ok: true } }),
      origin: () => "http://127.0.0.1:4737",
      codingAgents: () => codingAgentStates(registrationRoot(defaultRerailHome(), PACKAGE_ROOT), codingAgentHome()),
    });
    app = createRerailApi(stores, operations, { version: "0.0.0-test" });
    sessionStore.openSession(SESSION);
  });

  afterEach(async () => {
    for (const closeable of [stores, auditStore, sessionStore]) closeable.close();
    database.$client.close();
    if (originalRerailHome === undefined) delete process.env.RERAIL_HOME;
    else process.env.RERAIL_HOME = originalRerailHome;
    await removeFolder(root);
  });

  /** A completed run with an explicit start time, which is what every range query is bounded by. */
  function seedAudit(audit: { sessionId?: string; at: number; finishedAt?: number; violations?: CodeRuleViolation[]; audited?: string[]; mode?: "steer" | "log"; workspaceRoot?: string }): string {
    const auditId = auditStore.start({
      sessionId: audit.sessionId ?? SESSION.sessionId,
      workspaceRoot: audit.workspaceRoot ?? root,
      scope: "touched-files",
      mode: audit.mode ?? "steer",
      revision: 1,
      catalogRevision: null,
      ruleRevisions: (audit.audited ?? []).map(ruleId => ({ ruleId, revision: 1 })),
      paths: ["web/src/x.ts"],
      ruleProvenance: [],
    });
    auditStore.finish(auditId, { status: "completed", violations: audit.violations ?? [], failures: [] });
    database.update(audits).set({ startedAt: audit.at, ...(audit.finishedAt === undefined ? {} : { finishedAt: audit.finishedAt }) })
      .where(eq(audits.auditId, auditId)).run();
    return auditId;
  }

  function addLibraryRules(): void {
    const ruleCatalog = loadRuleCatalog();
    for (const rule of MOCK_CODE_RULES) upsertLibraryRule(database, ruleCatalog, rule, "code");
    for (const rule of MOCK_CONVERSATION_RULES) upsertLibraryRule(database, ruleCatalog, rule, "conversation", { revision: 1 });
  }

  function addRepository(key: string, options: { name?: string; configuredAt?: number | null; started?: boolean | null } = {}): void {
    database.insert(repositories).values({
      repositoryKey: key,
      displayName: options.name ?? key,
      configuredAt: options.configuredAt ?? null,
      started: options.started ?? null,
      createdAt: 1,
      updatedAt: 1,
    }).run();
  }

  function addCheckout(checkoutPath: string, repositoryKey: string, cloneId: string, started: boolean | null = null): void {
    database.insert(checkouts).values({ checkoutPath, repositoryKey, cloneId, started, createdAt: 1, lastSeenAt: 1, accepted: true }).run();
  }

  async function getJson<T>(path: string): Promise<T> {
    const response = await app.request(path);
    expect(response.status).toBe(200);
    // Test boundary: the response is asserted against an expectation on the next line.
    return await response.json() as T;
  }

  async function putJson(path: string, body: unknown, headers: Record<string, string> = {}): Promise<Response> {
    return await app.request(path, { method: "PUT", headers: { "content-type": "application/json", ...headers }, body: JSON.stringify(body) });
  }

  // The framework reads a body as JSON whatever the case of its `Content-Type`, so the repeated-key check must too.
  it.each([
    ["application/json"],
    ["application/JSON"],
    ["Application/Json; charset=utf-8"],
    ["text/plain"],
  ])("refuses a write whose body repeats a key, sent as %s", async (contentType) => {
    const codeRule = MOCK_CODE_RULES[0]!;
    const repeated = JSON.stringify({ kind: "code", rule: codeRule }).replace('"id":"console-call"', '"id":"first","id":"console-call"');
    expect(repeated).not.toBe(JSON.stringify({ kind: "code", rule: codeRule }));

    const response = await app.request(`/api/library-rules/${codeRule.id}`, { method: "PUT", headers: { "content-type": contentType }, body: repeated });

    expect(response.status).toBe(400);
    expect(await response.json()).toEqual({ error: "duplicate-key", message: "request body: duplicate key `id` at /rule/clauses/0" });
  });

  // Decision 0793: a violation is a rule broken at one place in one file in one checkout. Checking the place again adds
  // a finding of it, never another violation.
  it("counts a place two audits in range found once, and another place apart", async () => {
    addLibraryRules();
    const [codeRule, otherCodeRule] = [MOCK_CODE_RULES[0]!, MOCK_CODE_RULES[1]!];
    const conversationRule = MOCK_CONVERSATION_RULES[0]!;
    seedAudit({ at: 500, violations: [flagged], audited: [codeRule.id] });
    seedAudit({ at: 2_000, violations: [flagged], audited: [codeRule.id, otherCodeRule.id] });
    seedAudit({ at: 3_000, violations: [{ ...flagged, id: "violation-2" }], audited: [codeRule.id] });

    const body = await getJson<{ since: number; rules: Record<string, Record<string, unknown>> }>("/api/rules/activity?since=1000");

    expect(body.since).toBe(1000);
    // Evaluated by the two runs in range; the run at 500 is before the range and counts for nothing.
    expect(body.rules[codeRule.id]).toEqual({ measured: true, violations: 1, sessions: 1, lastSeenAt: 3_000, audits: 2, loggedViolations: 0, declinedViolations: 0, declinedLoggedViolations: 0, deliveredViolations: 0, declinedDeliveredViolations: 0, unattributedViolations: 0, rerails: 0 });
    // Compiled into a run but never flagged: a zero backed by evidence rather than by silence.
    expect(body.rules[otherCodeRule.id]).toMatchObject({ measured: true, violations: 0, audits: 1, lastSeenAt: null });
    // Conversation rules never write an audit, so there is nothing to report either way.
    expect(body.rules[conversationRule.id]).toEqual({ measured: false, violations: 0, sessions: 0, lastSeenAt: null, audits: 0, loggedViolations: 0, declinedViolations: 0, declinedLoggedViolations: 0, deliveredViolations: 0, declinedDeliveredViolations: 0, unattributedViolations: 0, rerails: 0 });
  });

  it("counts logged-only violations by the mode recorded with each, not the rule's mode now", async () => {
    addLibraryRules();
    const codeRule = MOCK_CODE_RULES[0]!;
    seedAudit({ at: 2_000, violations: [{ ...flagged, mode: "steer" }], audited: [codeRule.id] });
    seedAudit({ at: 3_000, violations: [{ ...flagged, id: "violation-2", path: "web/src/y.ts", mode: "log" }], audited: [codeRule.id] });

    const body = await getJson<{ rules: Record<string, Record<string, unknown>> }>("/api/rules/activity?since=1000");

    expect(body.rules[codeRule.id]).toMatchObject({ violations: 2, loggedViolations: 1 });
  });

  it("separates violations by path and span, counts a place two sessions found once, and excludes audits before the range", async () => {
    addLibraryRules();
    const codeRule = MOCK_CODE_RULES[0]!;
    seedAudit({ at: 500, violations: [{ ...flagged, path: "web/src/old.ts" }] });
    seedAudit({ at: 2_000, sessionId: "session-b", violations: [flagged, { ...flagged, id: "violation-2", path: "web/src/y.ts" }] });
    sessionStore.openSession({ ...SESSION, sessionId: "session-b" });
    seedAudit({ at: 2_500, violations: [flagged] });

    const body = await getJson<{ rules: Record<string, Record<string, unknown>> }>("/api/rules/activity?since=1000");

    // Violations alone do not make a run an evaluation of the rule; only the compiled rule set does.
    expect(body.rules[codeRule.id]).toMatchObject({ violations: 2, sessions: 2, lastSeenAt: 2_500, audits: 0 });
    expect((await getJson<{ rules: Record<string, Record<string, unknown>> }>("/api/rules/activity?since=0"))
      .rules[codeRule.id]).toMatchObject({ violations: 3, lastSeenAt: 2_500 });
  });

  it("attributes steers to the rules each steer named", async () => {
    addLibraryRules();
    const codeRule = MOCK_CODE_RULES[0]!;
    sessionStore.append({ sessionId: SESSION.sessionId, kind: "steering-delivered", observedAt: 2_000, payload: { ruleIds: [codeRule.id] } });
    // Deliveries recorded before rule attribution existed carry an empty payload and count for nothing.
    sessionStore.append({ sessionId: SESSION.sessionId, kind: "steering-delivered", observedAt: 2_100, payload: {} });
    sessionStore.append({ sessionId: SESSION.sessionId, kind: "steering-delivered", observedAt: 500, payload: { ruleIds: [codeRule.id] } });

    const body = await getJson<{ rules: Record<string, { rerails: number }> }>("/api/rules/activity?since=1000");

    expect(body.rules[codeRule.id]!.rerails).toBe(1);
    expect((await getJson<{ rules: Record<string, { rerails: number }> }>("/api/rules/activity?since=0"))
      .rules[codeRule.id]!.rerails).toBe(2);
  });

  it("marks a violation delivered only when a receipt of its session names its rule after its audit finished, and counts the rule's delivered ones", async () => {
    addLibraryRules();
    sessionStore.openSession({ ...SESSION, sessionId: "session-ended" }, 1_000);
    sessionStore.openSession({ ...SESSION, sessionId: "session-told" }, 1_000);
    const at = (path: string) => ({ ...flagged, id: path, path: `web/src/${path}.ts`, mode: "steer" as const });
    // The session ended before this audit's steer went out: its ledger holds no receipt.
    const ended = seedAudit({ sessionId: "session-ended", at: 1_100, finishedAt: 1_200, violations: [at("ended")] });
    // Two checks of the rule, of two files, finished before one answer carried both steers, while the session's next
    // check ran: it started before that receipt and finished after it. An earlier steer's receipt came before any of
    // them finished. A receipt cannot tell two files from one file edited twice, whose older steer a newer edit
    // dropped: that one reads delivered too, as the mode alone read it.
    const first = seedAudit({ sessionId: "session-told", at: 1_100, finishedAt: 1_200, violations: [at("first")] });
    const told = seedAudit({ sessionId: "session-told", at: 1_300, finishedAt: 1_400, violations: [at("kept")] });
    const next = seedAudit({ sessionId: "session-told", at: 1_420, finishedAt: 1_600, violations: [at("next")] });
    sessionStore.append({ sessionId: "session-told", kind: "steering-delivered", observedAt: 1_150, payload: { ruleIds: [flagged.ruleId] } });
    sessionStore.append({ sessionId: "session-told", kind: "steering-delivered", observedAt: 1_450, payload: { ruleIds: [flagged.ruleId] } });
    // A receipt for another rule delivers none of these.
    sessionStore.append({ sessionId: "session-ended", kind: "steering-delivered", observedAt: 1_700, payload: { ruleIds: ["other-rule"] } });

    const delivered = async (sessionId: string) => (await getJson<{ violations: Array<{ auditId: string; delivered: boolean }> }>(
      `/api/violations?since=0&sessionId=${sessionId}`)).violations.map(({ auditId, delivered }) => ({ auditId, delivered }));
    expect(await delivered("session-ended")).toEqual([{ auditId: ended, delivered: false }]);
    expect(await delivered("session-told")).toEqual([
      { auditId: next, delivered: false }, { auditId: told, delivered: true }, { auditId: first, delivered: true },
    ]);
    const { rules } = await getJson<{ rules: Record<string, object> }>("/api/rules/activity?since=0");
    expect(rules[flagged.ruleId]).toMatchObject({ violations: 4, loggedViolations: 0, deliveredViolations: 2, rerails: 2 });
    const { sessions } = await getJson<{ sessions: Array<{ sessionId: string; steeredViolations: number; deliveredViolations: number; steers: number }> }>("/api/sessions");
    const counts = (sessionId: string) => sessions.find(row => row.sessionId === sessionId);
    // A session's steers are its receipts' rules, as its status line counts them, whichever violations they carried.
    expect(counts("session-ended")).toMatchObject({ steeredViolations: 1, deliveredViolations: 0, steers: 1 });
    expect(counts("session-told")).toMatchObject({ steeredViolations: 3, deliveredViolations: 2, steers: 2 });
    // A later audit in Log mode finds the delivered violation again, which adds none, and another place, one more
    // violation, Log only. The delivered one stays delivered, and is never Log only (#1031).
    seedAudit({ sessionId: "session-told", at: 1_700, finishedAt: 1_800, violations: [at("kept"), at("quiet")], mode: "log" });
    expect((await getJson<{ rules: Record<string, object> }>("/api/rules/activity?since=0")).rules[flagged.ruleId])
      .toMatchObject({ violations: 5, loggedViolations: 1, deliveredViolations: 2 });
  });

  it("counts the declined violations among the delivered ones, and not one whose steer was not delivered", async () => {
    addLibraryRules();
    sessionStore.openSession({ ...SESSION, sessionId: "session-apart" }, 1_000);
    sessionStore.openSession({ ...SESSION, sessionId: "session-same" }, 1_000);
    sessionStore.openSession({ ...SESSION, sessionId: "session-unnamed" }, 1_000);
    const at = (path: string) => ({ ...flagged, id: path, path: `web/src/${path}.ts`, mode: "steer" as const });
    const note = (id: string, sessionId: string, recordedAt: number) => ({
      id, ruleId: flagged.ruleId, sessionId, repositoryId: "repo", reason: `reason ${id}`, rerailVersion: "0", recordedAt,
    });
    // The first check's steer reached the agent; the note came while the next check ran, whose steer never did, so the
    // note answers the first: the last steer of the rule that reached the agent before it.
    seedAudit({ sessionId: "session-apart", at: 1_100, finishedAt: 1_200, violations: [at("one")] });
    seedAudit({ sessionId: "session-apart", at: 1_300, finishedAt: 1_500, violations: [at("two")] });
    sessionStore.append({ sessionId: "session-apart", kind: "steering-delivered", observedAt: 1_250, payload: { ruleIds: [flagged.ruleId] } });
    // Here the note answers the one steer that reached the agent.
    seedAudit({ sessionId: "session-same", at: 1_100, finishedAt: 1_200, violations: [at("three")] });
    sessionStore.append({ sessionId: "session-same", kind: "steering-delivered", observedAt: 1_250, payload: { ruleIds: [flagged.ruleId] } });
    // No receipt here names the rule, as an older Rerail's named none: the note answers a steer not known to have
    // reached the agent.
    seedAudit({ sessionId: "session-unnamed", at: 1_100, finishedAt: 1_200, violations: [at("four")] });
    sessionStore.append({ sessionId: "session-unnamed", kind: "steering-delivered", observedAt: 1_250, payload: {} });
    // A second note on the same steer declines the same violations: each is counted once.
    database.insert(steerFeedback).values([
      note("apart", "session-apart", 1_350), note("same", "session-same", 1_260), note("same-again", "session-same", 1_270),
      note("unnamed", "session-unnamed", 1_260),
    ]).run();

    const { rules } = await getJson<{ rules: Record<string, object> }>("/api/rules/activity?since=0");
    expect(rules[flagged.ruleId]).toMatchObject({ violations: 4, deliveredViolations: 2, declinedViolations: 3, declinedDeliveredViolations: 2 });
    const { sessions } = await getJson<{ sessions: Array<{ sessionId: string }> }>("/api/sessions");
    const counts = (sessionId: string) => sessions.find(row => row.sessionId === sessionId);
    expect(counts("session-apart")).toMatchObject({ steeredViolations: 2, deliveredViolations: 1, declinedViolations: 1, declinedDeliveredViolations: 1 });
    expect(counts("session-same")).toMatchObject({ steeredViolations: 1, deliveredViolations: 1, declinedViolations: 1, declinedDeliveredViolations: 1 });
    expect(counts("session-unnamed")).toMatchObject({ steeredViolations: 1, deliveredViolations: 0, declinedViolations: 1, declinedDeliveredViolations: 0 });
  });

  // #1394: the declined steers and the delivered steers of a page row's session are each read once for the row. Read
  // as two IN lists of one count, one list finds the violations through `audit_violations_audit_key` and the other
  // tests each violation found; that one reads the row's session, so SQLite read it again for every violation, and a
  // session with 8,201 delivered violations held the page, and the daemon, for 11 s. A step with a second list under
  // it is that test; the counts now read each set of steers as a FROM clause, with no list to read again.
  it("reads a page row's declined and delivered steers once each, not once for each violation they find", async () => {
    addLibraryRules();
    seedAudit({ at: 1_100, finishedAt: 1_200, violations: [{ ...flagged, mode: "steer" }] });
    sessionStore.append({ sessionId: SESSION.sessionId, kind: "steering-delivered", observedAt: 1_250, payload: { ruleIds: [flagged.ruleId] } });
    database.insert(steerFeedback).values({
      id: "note", ruleId: flagged.ruleId, sessionId: SESSION.sessionId, repositoryId: "repo", reason: "reason", rerailVersion: "0", recordedAt: 1_260,
    }).run();
    const reads = vi.spyOn(Object.getPrototypeOf(database.$client.prepare("SELECT 1")) as Database.Statement, "all");
    let pages: Array<{ source: string; params: unknown[] }> = [];
    try {
      const { sessions } = await getJson<{ sessions: object[] }>("/api/sessions");
      expect(sessions).toEqual([expect.objectContaining({ deliveredViolations: 1, declinedViolations: 1, declinedDeliveredViolations: 1 })]);
      pages = reads.mock.contexts.map((statement, index) => ({ source: (statement as Database.Statement).source, params: reads.mock.calls[index]! }))
        .filter(({ source }) => source.includes("steer_feedback") && source.includes("steering-delivered"));
    } finally {
      reads.mockRestore();
    }
    expect(pages).toHaveLength(1);
    const { source, params } = pages[0]!;
    const plan = database.$client.prepare(`EXPLAIN QUERY PLAN ${source}`).all(...params) as Array<{ parent: number; detail: string }>;
    const lists = plan.filter(step => step.detail.includes("LIST SUBQUERY")).map(step => step.parent);
    expect(lists.filter((parent, index) => lists.indexOf(parent) !== index)).toEqual([]);
  });

  // #1426: one session was steered five times, for five edits of five files: a demo rule's file, and
  // `test/probe.test.ts` in the checkout, in a worktree of it and in two folders beside it. A violation's path is
  // recorded as its audit's folder has it, so three of the five share a violation key. Counted by key, the rule's
  // figures read 3 where the session's row and its steers read 5.
  it("counts every violation of a session's steered edits in the rule's figures, as the session's row and its steers count them", async () => {
    addLibraryRules();
    const [rule, demoRule] = [MOCK_CODE_RULES[0]!.id, "local:show-me"];
    sessionStore.openSession({ ...SESSION, sessionId: "session-steered" }, 1_000);
    const probe = { ...flagged, mode: "steer" as const, path: "test/probe.test.ts" };
    const edits: Array<{ in: string; violation: CodeRuleViolation }> = [
      { in: root, violation: { ...flagged, id: "demo", mode: "steer", ruleId: demoRule, path: "show-me.js" } },
      { in: root, violation: { ...probe, id: "checkout" } },
      { in: join(root, ".claude", "worktrees", "agent"), violation: { ...probe, id: "worktree" } },
      { in: join(root, "..", "workers", "one"), violation: { ...probe, id: "beside" } },
      { in: join(root, "..", "workers", "two"), violation: { ...probe, id: "beside-again", span: { ...flagged.span!, startLine: 2, endLine: 2 } } },
    ];
    edits.forEach(({ in: workspaceRoot, violation }, index) => {
      const at = 1_100 + index * 100;
      seedAudit({ sessionId: "session-steered", workspaceRoot, at, finishedAt: at + 50, violations: [violation], audited: [rule] });
      sessionStore.append({ sessionId: "session-steered", kind: "steering-delivered", observedAt: at + 60, payload: { ruleIds: [violation.ruleId] } });
    });
    // The fixture is the case: five recorded violations under three keys.
    expect(database.$client.prepare("SELECT count(*) AS violations, count(DISTINCT rule_id || violation_key) AS keys FROM audit_violations").get())
      .toEqual({ violations: 5, keys: 3 });

    const { sessions } = await getJson<{ sessions: Array<{ sessionId: string }> }>("/api/sessions");
    expect(sessions.find(row => row.sessionId === "session-steered"))
      .toMatchObject({ violationCount: 5, steeredViolations: 5, deliveredViolations: 5, declinedViolations: 0 });
    const { rules } = await getJson<{ rules: Record<string, { violations: number; rerails: number }> }>("/api/rules/activity?since=0");
    expect(rules[rule]).toMatchObject({ violations: 4, loggedViolations: 0, deliveredViolations: 4, rerails: 4, sessions: 1 });
    // The demo rule is in no library: listed for its history, so the figures still add up to the session's five.
    expect(rules[demoRule]).toMatchObject({ violations: 1, deliveredViolations: 1, rerails: 1, removed: true });
    const total = (figure: "violations" | "rerails") => Object.values(rules).reduce((sum, activity) => sum + activity[figure], 0);
    expect([total("violations"), total("rerails")]).toEqual([5, 5]);
    // A rule's figure is the length of its list, and a session's is the length of its own.
    const listed = async (query: string) => (await getJson<{ total: number }>(`/api/violations?since=0&${query}`)).total;
    expect([await listed(`ruleId=${encodeURIComponent(rule)}`), await listed("sessionId=session-steered")]).toEqual([4, 5]);
  });

  it("lists a rule taken out of the rules it reports while it has violations in range, marked removed", async () => {
    // No library rules: the violation's rule is not among the rules reported.
    seedAudit({ at: 2_000, violations: [flagged] });

    const removed = (await getJson<{ rules: Record<string, Record<string, unknown>> }>("/api/rules/activity?since=1000")).rules[flagged.ruleId];
    expect(removed).toMatchObject({ measured: true, violations: 1, removed: true });
    // Outside the range it has nothing to show, so it is not listed.
    expect((await getJson<{ rules: Record<string, unknown> }>("/api/rules/activity?since=3000")).rules).not.toHaveProperty([flagged.ruleId]);
    // Back among the rules reported, it is no longer marked.
    addLibraryRules();
    expect((await getJson<{ rules: Record<string, Record<string, unknown>> }>("/api/rules/activity?since=1000")).rules[flagged.ruleId]).not.toHaveProperty("removed");
  });

  it("lists violations newest first, each once with its findings, paged, and filtered by rule", async () => {
    const other = { ...flagged, id: "violation-other", ruleId: MOCK_CODE_RULES[1]!.id, path: "web/src/z.ts" };
    const third = { ...flagged, id: "violation-third", path: "web/src/w.ts" };
    const oldest = seedAudit({ at: 1_000, violations: [flagged, third] });
    // The same violation twice in one run is one finding; found again by a later run, it is one violation found twice.
    const newest = seedAudit({ at: 4_000, violations: [flagged, { ...flagged, id: "violation-copy" }, other] });

    const page = await getJson<{ total: number; violations: Array<Record<string, unknown>>; nextCursor: string | null }>("/api/violations?since=0&limit=2");
    expect(page.total).toBe(3);
    expect(page.violations.map(violation => violation.at)).toEqual([4_000, 4_000]);
    const shown = page.violations.find(violation => violation.ruleId === flagged.ruleId);
    expect(shown).toMatchObject({
      id: flagged.id, ruleId: flagged.ruleId, clauseId: flagged.clauseId, code: flagged.code, mode: "block",
      path: "web/src/x.ts", span: flagged.span, sessionId: SESSION.sessionId, auditId: newest, at: 4_000, firstAt: 1_000, findings: 2,
      host: SESSION.host, logged: false,
      steers: [{ auditId: oldest, at: 1_000, delivered: false, declinedReasons: [] }, { auditId: newest, at: 4_000, delivered: false, declinedReasons: [] }],
    });
    // The last page says so, and still reports how many violations exist.
    expect(await getJson(`/api/violations?since=0&limit=2&cursor=${encodeURIComponent(page.nextCursor!)}`))
      .toMatchObject({ total: 3, violations: [{ at: 1_000, path: "web/src/w.ts", findings: 1 }], nextCursor: null });
    expect((await app.request("/api/violations?since=0&cursor=not-a-cursor")).status).toBe(400);
    const filtered = await getJson<{ total: number; violations: Array<{ ruleId: string }> }>(`/api/violations?since=0&ruleId=${other.ruleId}`);
    expect(filtered).toMatchObject({ total: 1, violations: [{ ruleId: other.ruleId }] });
    expect((await getJson<{ total: number }>(`/api/violations?since=0&sessionId=${SESSION.sessionId}`)).total).toBe(3);
    expect((await getJson<{ total: number }>("/api/violations?since=0&sessionId=another-session")).total).toBe(0);
    // In a range that holds one finding of a violation, it is found once.
    expect(await getJson("/api/violations?since=2000")).toMatchObject({ total: 2, violations: [{ firstAt: 4_000, findings: 1 }, { findings: 1 }] });
  });

  it("filters Log only before paging a rule's violations", async () => {
    const logged = Array.from({ length: 51 }, (_, i) => ({
      ...flagged, id: `log-${i}`, path: `web/src/log-${i}.ts`, mode: "log" as const,
    }));
    seedAudit({ at: 1_000, violations: logged });
    seedAudit({ at: 2_000, violations: [flagged, { ...logged[0]!, ruleId: "other-rule" }] });
    const url = `/api/violations?since=0&ruleId=${flagged.ruleId}&outcome=logged&limit=50`;

    type Page = { total: number; violations: Array<{ id: string; logged: boolean }>; nextCursor: string | null };
    const first = await getJson<Page>(url);
    expect(first.total).toBe(51);
    expect(first.violations).toHaveLength(50);
    expect(first.nextCursor).toEqual(expect.any(String));
    const second = await getJson<Page>(`${url}&cursor=${encodeURIComponent(first.nextCursor!)}`);
    expect(second).toMatchObject({ total: 51, nextCursor: null });
    expect(second.violations).toHaveLength(1);
    const rows = [...first.violations, ...second.violations];
    expect(rows.map(row => row.id).sort()).toEqual(logged.map(row => row.id).sort());
    expect(rows.every(row => row.logged === true)).toBe(true);
  });

  it.each([
    { outcome: "steered", id: "sent", delivered: true, declinedReasons: [] },
    { outcome: "declined", id: "answered-again", findings: 2, delivered: true, declinedReasons: ["Already handled"] },
  ])("filters a rule's violations to $outcome", async ({ outcome, ...expected }) => {
    const record = (id: string, at: number) => seedAudit({ at, finishedAt: at + 10, violations: [{ ...flagged, id, path: `${id}.ts` }] });
    record("sent", 1_000);
    sessionStore.append({ sessionId: SESSION.sessionId, kind: "steering-delivered", observedAt: 1_020, payload: { ruleIds: [flagged.ruleId] } });
    record("answered", 2_000);
    sessionStore.append({ sessionId: SESSION.sessionId, kind: "steering-delivered", observedAt: 2_020, payload: { ruleIds: [flagged.ruleId] } });
    database.insert(steerFeedback).values({
      id: "answer", ruleId: flagged.ruleId, sessionId: SESSION.sessionId, repositoryId: "repo",
      reason: "Already handled", rerailVersion: "0", recordedAt: 2_030,
    }).run();
    record("not-sent", 3_000);
    // The newer finding represents the violation. The earlier steer still decides its outcome.
    seedAudit({ at: 3_500, mode: "log", violations: [{ ...flagged, id: "answered-again", path: "answered.ts" }] });
    seedAudit({ at: 4_000, mode: "log", violations: [{ ...flagged, id: "logged" }] });

    const url = `/api/violations?since=0&outcome=${outcome}&limit=1`;
    const page = await getJson(`${url}&ruleId=${flagged.ruleId}`);
    expect(page).toMatchObject({ total: 1, violations: [expected], nextCursor: null });
    const session = new URLSearchParams({ ruleId: flagged.ruleId, sessionId: SESSION.sessionId });
    const padded = new URLSearchParams({ ruleId: ` ${flagged.ruleId} `, sessionId: ` ${SESSION.sessionId} ` });
    const sessionPage = await getJson(`${url}&${session}`);
    expect(sessionPage).toMatchObject({ total: 1, violations: [expected], nextCursor: null });
    expect(await getJson(`${url}&${padded}`)).toEqual(sessionPage);
  });

  it("keeps a Steered page and its row evidence in one snapshot when feedback commits", async () => {
    seedAudit({ at: 1_000, finishedAt: 1_010, violations: [flagged] });
    sessionStore.append({ sessionId: SESSION.sessionId, kind: "steering-delivered", observedAt: 1_020, payload: { ruleIds: [flagged.ruleId] } });
    const read = stores.audits.listViolationHistory.bind(stores.audits);
    const page = vi.spyOn(stores.audits, "listViolationHistory").mockImplementationOnce((...query) => {
      const result = read(...query);
      database.insert(steerFeedback).values({
        id: "answer", ruleId: flagged.ruleId, sessionId: SESSION.sessionId, repositoryId: "repo",
        reason: "Already handled", rerailVersion: "0", recordedAt: 1_030,
      }).run();
      return result;
    });
    const url = `/api/violations?since=0&ruleId=${flagged.ruleId}&outcome=`;
    try {
      expect(await getJson(`${url}steered`)).toMatchObject({
        total: 1, violations: [{ id: flagged.id, delivered: true, declinedReasons: [] }],
      });
    } finally {
      page.mockRestore();
    }
    expect(await getJson(`${url}declined`)).toMatchObject({
      total: 1, violations: [{ id: flagged.id, declinedReasons: ["Already handled"] }],
    });
  });

  it("refuses an unknown violation outcome as a negative control", async () => {
    const response = await app.request("/api/violations?since=0&outcome=unknown");
    expect(response.status).toBe(400);
  });

  it("counts a session's gaps over its whole transcript, however many events follow them", async () => {
    const dropped = { id: "gap-1", count: 7, kinds: { call: 7 }, firstEventId: null, lastEventId: null, firstDroppedAt: 1, lastDroppedAt: 2 };
    sessionStore.recordDroppedEvents(SESSION, dropped);
    sessionStore.recordDroppedEvents(SESSION, { ...dropped, id: "gap-2", count: 2 });
    sessionStore.recordDiscoveryPending(SESSION, "turn");
    sessionStore.recordCodeRulesPending(SESSION, "call");
    sessionStore.recordCodeRulesPending(SESSION, "result");
    sessionStore.recordIgnoredEdit(SESSION, { path: "scratch/a.ts", source: ".git/info/exclude", line: 1, pattern: "scratch/" });
    sessionStore.recordIgnoreRulesChanged(SESSION, { path: ".git/info/exclude", via: "observed", ignoresMore: ["scratch/"] });
    sessionStore.recordIgnoreRulesChanged(SESSION, { path: ".gitignore", via: "tool", ignoresMore: ["out/"] });
    // A place a walk could not check is recorded once per key, however many turn ends meet it, whatever its text says then.
    const locked = { boundary: "turn" as const, path: "src/locked", reason: "EACCES: permission denied, opendir '/repo/src/locked'", key: JSON.stringify(["src/locked", "EACCES"]) };
    sessionStore.recordDiscoveryGap(SESSION, locked);
    sessionStore.recordDiscoveryGap(SESSION, { ...locked, reason: "EACCES: permission denied, open '/repo/src/locked'" });
    const large = { path: "big.bin", reason: "Source exceeds 1000000 byte policy limit" };
    sessionStore.recordDiscoveryGap(SESSION, { boundary: "turn", ...large, key: JSON.stringify(["big.bin", large.reason]) });
    // The record that says the walks met more places than it takes, once: no place, neither counted nor listed as one.
    const more = { boundary: "turn" as const, reason: "The walks could not check more than 1000 places; the rest are not recorded", more: true as const };
    sessionStore.recordDiscoveryGap(SESSION, { ...more, key: JSON.stringify(["", more.reason]) });
    sessionStore.recordDiscoveryGap(SESSION, { ...more, key: JSON.stringify(["", more.reason]) });
    // More than a transcript page of later events: the dashboard opens on those and never loads the gaps. One
    // transaction writes them all: a commit of its own for each, as the session store makes, waits on the disk 600
    // times, seconds on a busy machine.
    database.$client.transaction(() => {
      for (let index = 0; index < 600; index += 1) {
        database.insert(events).values({ sessionId: SESSION.sessionId, eventId: `later-${index}`, kind: "turn-end", observedAt: 10_000 + index, payloadJson: "{}" }).run();
      }
    })();

    const { gaps } = await getJson<{ gaps: Record<string, unknown> }>(`/api/sessions/${SESSION.sessionId}`);
    expect(gaps).toEqual({
      droppedEvents: 9, lostEvents: 0, uncheckedBoundaries: 1, codeRulesPendingBoundaries: 2, ignoredEdits: 1, ignoreRuleChanges: 2, discoveryGaps: 2, discoveryGapsMore: true,
      // Each place with why, in the order the session met them, for the person to act on.
      discoveryGapPlaces: [
        { boundary: "turn", path: "src/locked", reason: locked.reason, observedAt: expect.any(Number) },
        { boundary: "turn", ...large, observedAt: expect.any(Number) },
      ],
    });
    // The API's published answer (/openapi.json) names each of these fields, so a client written against it reads them.
    type Documented = { paths: Record<string, { get?: { responses: Record<string, { content?: Record<string, { schema?: { properties?: { gaps?: { properties?: Record<string, unknown> } } } }> }> } }> };
    const documented = await getJson<Documented>("/openapi.json");
    const declared = documented.paths["/api/sessions/{sessionId}"]?.get?.responses["200"]?.content?.["application/json"]?.schema?.properties?.gaps?.properties;
    expect(Object.keys(declared ?? {}).sort()).toEqual(Object.keys(gaps).sort());
  });

  it("lists a session's other places, to a person and to the bridge, and every event in its place, when one place's row does not parse", async () => {
    const place = (path: string) => ({ boundary: "turn" as const, path, reason: `EACCES: permission denied, opendir '/repo/${path}'`, key: JSON.stringify([path, "EACCES"]) });
    sessionStore.recordDiscoveryGap(SESSION, place("src/a"));
    database.insert(events).values({ sessionId: SESSION.sessionId, eventId: "source-discovery-gap:bad", kind: "source-discovery-gap", observedAt: 2, payloadJson: "{not json" }).run();
    sessionStore.recordDiscoveryGap(SESSION, place("src/b"));

    const listed = [{ path: "src/a" }, { path: "src/b" }];
    expect((await getJson<{ gaps: { discoveryGapPlaces: unknown } }>(`/api/sessions/${SESSION.sessionId}`)).gaps.discoveryGapPlaces).toMatchObject(listed);
    // The bridge reads the places its session's record holds from the same rows as the workspace opens.
    expect(sessionStore.discoveryGaps(SESSION.sessionId, 1_001)).toMatchObject(listed);
    // A person's read of the session's events lists that row too, with no payload, so a page holds every row it reads.
    const { events: listing } = await getJson<{ events: Array<{ eventId: string; payload: unknown }> }>(`/api/sessions/${SESSION.sessionId}/events`);
    expect(listing.filter(event => event.eventId.startsWith("source-discovery-gap")).map(event => event.payload))
      .toEqual([expect.objectContaining(listed[0]), null, expect.objectContaining(listed[1])]);
  });

  it("lists sessions newest first, a page at a time, with their violation counts", async () => {
    sessionStore.openSession({ ...SESSION, sessionId: "session-old" }, 500);
    sessionStore.openSession({ ...SESSION, sessionId: "session-new" }, 2_000);
    sessionStore.openSession({ ...SESSION, sessionId: "session-tied" }, 2_000);
    seedAudit({ sessionId: "session-new", at: 2_100, violations: [flagged, { ...flagged, id: "violation-2", path: "web/src/y.ts" }] });

    const seen: string[] = [];
    let cursor: string | null = null;
    do {
      const page: { sessions: Array<{ sessionId: string; violationCount: number }>; total: number; nextCursor: string | null } =
        await getJson(`/api/sessions?limit=2${cursor === null ? "" : `&cursor=${encodeURIComponent(cursor)}`}`);
      expect(page.total).toBe(4);
      seen.push(...page.sessions.map(session => `${session.sessionId}:${session.violationCount}`));
      cursor = page.nextCursor;
    } while (cursor !== null);
    // The fixture's own session opened at the current clock; sessions started together keep id order.
    expect(seen).toEqual([`${SESSION.sessionId}:0`, "session-new:2", "session-tied:0", "session-old:0"]);
  });

  it("lists each session's steered violations and when it last recorded an event", async () => {
    sessionStore.openSession({ ...SESSION, sessionId: "session-mixed" }, 2_000);
    sessionStore.append({ sessionId: "session-mixed", eventId: "first", kind: "user-prompt", observedAt: 2_010, payload: {} });
    sessionStore.append({ sessionId: "session-mixed", eventId: "last", kind: "turn-end", observedAt: 2_020, payload: {} });
    sessionStore.openSession({ ...SESSION, sessionId: "session-quiet" }, 1_000);
    const logged = { ...flagged, id: "violation-logged", path: "web/src/y.ts", mode: "log" as const };
    const steered = { ...flagged, id: "violation-steered", path: "web/src/z.ts", mode: "steer" as const };
    seedAudit({ sessionId: "session-mixed", at: 2_100, violations: [flagged, logged, steered] });
    // Another audit finding it again adds a finding, not a violation (decision 0793).
    seedAudit({ sessionId: "session-mixed", at: 2_200, violations: [steered] });

    const { sessions } = await getJson<{ sessions: Array<{ sessionId: string; violationCount: number; steeredViolations: number; lastEventAt: number | null }> }>(
      "/api/sessions",
    );
    const row = (sessionId: string) => sessions.find(session => session.sessionId === sessionId);
    expect(row("session-mixed")).toMatchObject({ violationCount: 3, steeredViolations: 2, lastEventAt: 2_020 });
    expect(row("session-quiet")).toMatchObject({ violationCount: 0, steeredViolations: 0, lastEventAt: null });
  });

  it("places each declined steer's note on the latest audit that steered its rule before it, and counts that audit's steered violations once", async () => {
    sessionStore.openSession({ ...SESSION, sessionId: "session-declined" }, 2_000);
    sessionStore.openSession({ ...SESSION, sessionId: "session-other" }, 1_000);
    const steered = { ...flagged, id: "violation-steered", path: "web/src/z.ts", mode: "steer" as const };
    const logged = { ...flagged, id: "violation-logged", path: "web/src/y.ts", mode: "log" as const };
    const declinedAudit = seedAudit({ sessionId: "session-declined", at: 2_100, finishedAt: 2_120, violations: [steered, logged] });
    // Reported steered again after the agent declined: a later steer the notes say nothing about.
    seedAudit({ sessionId: "session-declined", at: 2_200, violations: [steered] });
    seedAudit({ sessionId: "session-other", at: 1_100, violations: [steered] });
    const note = (id: string, ruleId: string, sessionId: string | null, recordedAt: number) => ({
      id, ruleId, sessionId, repositoryId: "repo", reason: `reason ${id}`, rerailVersion: "0", recordedAt,
    });
    database.insert(steerFeedback).values([
      // Before any steer of the rule: no audit to place it on.
      note("early", flagged.ruleId, "session-declined", 1_000),
      note("declined", flagged.ruleId, "session-declined", 2_150),
      // A second note on the same steer marks nothing more.
      note("again", flagged.ruleId, "session-declined", 2_160),
      note("unsteered-rule", "never-steered", "session-declined", 2_170),
      note("no-session", flagged.ruleId, null, 2_180),
    ]).run();

    const { declined } = await getJson<{ declined: unknown }>("/api/sessions/session-declined");
    expect(declined).toEqual({
      violations: 1,
      notes: [
        { ruleId: flagged.ruleId, reason: "reason early", recordedAt: 1_000, auditId: null },
        { ruleId: flagged.ruleId, reason: "reason declined", recordedAt: 2_150, auditId: declinedAudit },
        { ruleId: flagged.ruleId, reason: "reason again", recordedAt: 2_160, auditId: declinedAudit },
        { ruleId: "never-steered", reason: "reason unsteered-rule", recordedAt: 2_170, auditId: null },
      ],
    });
    const { sessions } = await getJson<{ sessions: Array<{ sessionId: string; steeredViolations: number; declinedViolations: number }> }>("/api/sessions");
    const row = (sessionId: string) => sessions.find(session => session.sessionId === sessionId);
    // The place steered again after the note is the one violation it declined.
    expect(row("session-declined")).toMatchObject({ steeredViolations: 1, declinedViolations: 1 });
    expect(row("session-other")).toMatchObject({ steeredViolations: 1, declinedViolations: 0 });
    expect((await getJson<{ declined: unknown }>("/api/sessions/session-other")).declined).toEqual({ violations: 0, notes: [] });
  });

  it("places a note on the last steer of its rule that reached the agent before it, not on a later check whose steer had not", async () => {
    for (const sessionId of ["session-answered", "session-elsewhere"]) sessionStore.openSession({ ...SESSION, sessionId }, 2_000);
    const steered = { ...flagged, id: "violation-steered", path: "web/src/z.ts", mode: "steer" as const };
    const check = (at: number, finishedAt: number) => seedAudit({ sessionId: "session-answered", at, finishedAt, violations: [steered] });
    const receipt = (observedAt: number, payload: unknown, sessionId = "session-answered") =>
      sessionStore.append({ sessionId, kind: "steering-delivered", observedAt, payload });
    // The steer the agent answers: its check finished, then the turn's end carried it.
    const answered = check(2_100, 2_150);
    receipt(2_200, { ruleIds: [flagged.ruleId] });
    // Later checks of the rule whose steers had not reached the agent when it wrote the note: one started before the
    // answered steer went out and finished after it, one finished with its steer still waiting, one still running.
    check(2_180, 2_300);
    check(2_310, 2_320);
    // The one still running has reported its violation so far and has no finish.
    const running = auditStore.start({
      sessionId: "session-answered", workspaceRoot: root, scope: "touched-files", mode: "steer", revision: 1, catalogRevision: null,
      ruleRevisions: [], paths: [steered.path], ruleProvenance: [],
    });
    auditStore.progress(running, { violations: [steered], failures: [] });
    database.update(audits).set({ startedAt: 2_330 }).where(eq(audits.auditId, running)).run();
    // Receipts that say no steer of the rule reached this session's agent: another rule's, a `ruleIds` that is no
    // list, another session's, and one whose text is no JSON.
    receipt(2_340, { ruleIds: ["another-rule"] });
    receipt(2_341, { ruleIds: flagged.ruleId });
    receipt(2_342, { ruleIds: [flagged.ruleId] }, "session-elsewhere");
    const damaged = receipt(2_343, { ruleIds: [flagged.ruleId] });
    database.$client.prepare("UPDATE events SET payload_json = '{' WHERE event_id = ?").run(damaged);
    database.insert(steerFeedback).values({
      id: "answer", ruleId: flagged.ruleId, sessionId: "session-answered", repositoryId: "repo", reason: "The branches mirror the spec's table.",
      rerailVersion: "0", recordedAt: 2_400,
    }).run();
    // The waiting steers go out after the note.
    receipt(2_500, { ruleIds: [flagged.ruleId] });

    const { declined } = await getJson<{ declined: { notes: Array<{ auditId: string | null }> } }>("/api/sessions/session-answered");
    expect(declined.notes.map(note => note.auditId)).toEqual([answered]);
    // Every check found the one place: one violation, whose answered steer alone carries the note.
    const { violations } = await getJson<{ violations: Array<{ steers: Array<{ auditId: string; declinedReasons: string[] }> }> }>(
      "/api/violations?since=0&sessionId=session-answered");
    expect(violations).toHaveLength(1);
    expect(violations[0]!.steers.filter(steer => steer.declinedReasons.length > 0).map(steer => steer.auditId)).toEqual([answered]);
  });

  it("counts a rule's declined violations apart from its steered and log-only ones, and gives each violation of a declined steer its reasons", async () => {
    addLibraryRules();
    const at = (id: string, path: string, mode: CodeRuleViolation["mode"] = "steer") => ({ ...flagged, id, path, mode });
    const [a, b, c, d, e, f] = [at("a", "web/src/a.ts"), at("b", "web/src/b.ts"), at("c", "web/src/c.ts", "log"), at("d", "web/src/d.ts"), at("e", "web/src/e.ts"), at("f", "web/src/f.ts")];
    const early = seedAudit({ at: 500, violations: [f] });
    const declinedAudit = seedAudit({ at: 2_100, violations: [a, b, c, d] });
    // The same place found in Log mode later in range: the same violation, which stays declined.
    const loggedAudit = seedAudit({ at: 2_300, mode: "log", violations: [d] });
    const steeredAudit = seedAudit({ at: 2_400, violations: [e] });
    const note = (id: string, recordedAt: number) => ({
      id, ruleId: flagged.ruleId, sessionId: SESSION.sessionId, repositoryId: "repo", reason: `reason ${id}`, rerailVersion: "0", recordedAt,
    });
    database.insert(steerFeedback).values([note("early", 600), note("declined", 2_150), note("again", 2_160)]).run();
    // Each check finished as it started, before the notes that answer it.
    database.$client.prepare("UPDATE audits SET finished_at = started_at").run();

    const activity = async (since: number) =>
      (await getJson<{ rules: Record<string, Record<string, unknown>> }>(`/api/rules/activity?since=${since}`)).rules[flagged.ruleId];
    // Declined a, b and d, Log only c, steered e: each violation in one outcome. The declined d is not Log only though a
    // later audit logged its place (#1031).
    expect(await activity(1_000)).toMatchObject({ violations: 5, loggedViolations: 1, declinedViolations: 3, declinedLoggedViolations: 0 });
    expect(await activity(0)).toMatchObject({ violations: 6, loggedViolations: 1, declinedViolations: 4, declinedLoggedViolations: 0 });
    // After the declined audit: its findings are out of range, and what is left is d, found on Log alone there, and e.
    expect(await activity(2_200)).toMatchObject({ violations: 2, loggedViolations: 1, declinedViolations: 0, declinedLoggedViolations: 0 });
    expect((await getJson<{ rules: Record<string, Record<string, unknown>> }>("/api/rules/activity?since=1000")).rules[MOCK_CODE_RULES[1]!.id])
      .toMatchObject({ declinedViolations: 0, declinedLoggedViolations: 0 });

    const { violations } = await getJson<{ violations: Array<{ id: string; auditId: string; declinedReasons: string[] }> }>(
      `/api/violations?since=0&ruleId=${encodeURIComponent(flagged.ruleId)}`);
    // d is shown by its newest finding, the Log one, and keeps its declined steer's reasons.
    expect(violations.map(({ id, auditId, declinedReasons }) => ({ id, auditId, declinedReasons }))).toEqual([
      { id: "e", auditId: steeredAudit, declinedReasons: [] },
      { id: "d", auditId: loggedAudit, declinedReasons: ["reason declined", "reason again"] },
      { id: "a", auditId: declinedAudit, declinedReasons: ["reason declined", "reason again"] },
      { id: "b", auditId: declinedAudit, declinedReasons: ["reason declined", "reason again"] },
      // Recorded in Log mode in the declined audit: no steer to decline.
      { id: "c", auditId: declinedAudit, declinedReasons: [] },
      { id: "f", auditId: early, declinedReasons: ["reason early"] },
    ]);
  });

  it("counts nothing an audit in Log mode recorded as steered, and marks its violations logged, whatever their rules' modes", async () => {
    sessionStore.openSession({ ...SESSION, sessionId: "session-log-audit" }, 2_000);
    const steered = { ...flagged, id: "violation-steered", path: "web/src/z.ts", mode: "steer" as const };
    seedAudit({ sessionId: "session-log-audit", at: 2_100, mode: "log", violations: [flagged, steered] });
    seedAudit({ sessionId: "session-log-audit", at: 2_200, violations: [steered] });

    const { sessions } = await getJson<{ sessions: Array<{ sessionId: string; violationCount: number; steeredViolations: number }> }>("/api/sessions");
    expect(sessions.find(session => session.sessionId === "session-log-audit"))
      .toMatchObject({ violationCount: 2, steeredViolations: 1 });
    const { violations } = await getJson<{ violations: Array<{ id: string; at: number; mode: string; logged: boolean }> }>(
      "/api/violations?since=0&sessionId=session-log-audit",
    );
    // `mode` stays the rule's; `logged` says the agent was told of no finding of it.
    expect(violations.map(({ id, at, mode, logged }) => ({ id, at, mode, logged }))).toEqual([
      { id: "violation-steered", at: 2_200, mode: "steer", logged: false },
      { id: flagged.id, at: 2_100, mode: "block", logged: true },
    ]);
  });

  it("clears one repository's history, its aliases and clone ids included, and serves fresh reads after", async () => {
    addRepository(WEB);
    addCheckout(join(root, "web"), WEB, "clone-web");
    const web = new SqliteSessionStore(databasePath, { repositoryId: WEB });
    const byClone = new SqliteSessionStore(databasePath, { repositoryId: "clone-web" });
    const other = new SqliteSessionStore(databasePath, { repositoryId: "remote:github.com/acme/other" });
    try {
      web.openSession({ ...SESSION, sessionId: "web-ended" }, 100);
      web.append({ sessionId: "web-ended", eventId: "e1", kind: "turn-end", observedAt: 110, payload: {} });
      web.closeSession("web-ended", 120);
      web.openSession({ ...SESSION, sessionId: "web-running" }, 130);
      web.append({ sessionId: "web-running", eventId: "e1", kind: "turn-end", observedAt: 140, payload: {} });
      byClone.openSession({ ...SESSION, sessionId: "clone-ended" }, 90);
      byClone.closeSession("clone-ended", 95);
      other.openSession({ ...SESSION, sessionId: "other-ended" }, 80);
      other.closeSession("other-ended", 85);
      seedAudit({ sessionId: "web-ended", at: 115, violations: [flagged] });
      seedAudit({ sessionId: "other-ended", at: 82, violations: [flagged] });

      const before = await app.request("/api/sessions");
      const tag = before.headers.get("etag")!;
      const reset = await app.request("/api/repository/reset", {
        method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ repository: WEB }),
      });
      expect(reset.status).toBe(200);
      expect(await reset.json()).toEqual({ repositoryKey: WEB, sessions: 2, openSessions: 1 });

      const after = await app.request("/api/sessions", { headers: { "if-none-match": tag } });
      expect(after.status).toBe(200);
      const { sessions } = await after.json() as { sessions: Array<{ sessionId: string; eventCount: number }> };
      expect(sessions.map(session => session.sessionId).sort()).toEqual([SESSION.sessionId, "other-ended", "web-running"].sort());
      expect(sessions.find(session => session.sessionId === "web-running")).toMatchObject({ eventCount: 0 });
      expect((await getJson<{ total: number }>("/api/violations?since=0")).total).toBe(1);
      expect((await getJson<{ total: number }>("/api/violations?since=0&sessionId=other-ended")).total).toBe(1);
      expect((await app.request("/api/repository/reset", {
        method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ repository: "remote:github.com/acme/unknown" }),
      })).status).toBe(404);
    } finally {
      for (const store of [web, byClone, other]) store.close();
    }
  });

  it("dates each effective rule by the attachment that adds it, and a rule created by you by its last edit", async () => {
    addRepository(WEB, { configuredAt: 5, started: true });
    addLibraryRules();
    const libraryRule = MOCK_CODE_RULES[0]!;
    database.update(libraryRules).set({ updatedAt: 333 }).where(eq(libraryRules.ruleId, libraryRule.id)).run();
    addAttachment(database, { repositoryKey: WEB, folder: "", sourceKind: "pack", sourceId: "complexity" }, 111);
    addAttachment(database, { repositoryKey: WEB, folder: "web", sourceKind: "library_rule", sourceId: libraryRule.id }, 222);

    const { rules } = await getJson<{ rules: Array<{ rule: { id: string }; source: { kind: string }; addedAt: number | null; updatedAt: number | null }> }>(
      `/api/repository/rules?repository=${encodeURIComponent(WEB)}`,
    );
    expect(rules.find(rule => rule.source.kind === "pack")).toMatchObject({ addedAt: 111, updatedAt: null });
    expect(rules.find(rule => rule.rule.id === libraryRule.id)).toMatchObject({ source: { kind: "library_rule" }, addedAt: 222, updatedAt: 333 });
  });

  it("lists only the sessions active in range, however long ago they started", async () => {
    sessionStore.openSession({ ...SESSION, sessionId: "session-old" }, 500);
    sessionStore.openSession({ ...SESSION, sessionId: "session-new" }, 2_000);
    sessionStore.openSession({ ...SESSION, sessionId: "session-running" }, 600);
    sessionStore.append({ sessionId: "session-running", eventId: "late", kind: "user-prompt", observedAt: 3_000, payload: {} });

    // The fixture's own session opened at the current clock; `session-old` was last active before the range.
    expect((await getJson<{ sessions: Array<{ sessionId: string }> }>("/api/sessions?since=1000")).sessions
      .map(session => session.sessionId)).toEqual([SESSION.sessionId, "session-running", "session-new"]);
    expect((await getJson<{ sessions: unknown[] }>("/api/sessions")).sessions).toHaveLength(4);
    expect((await getJson<{ sessions: { started: number; active: number } }>("/api/rules/activity?since=1000")).sessions)
      .toMatchObject({ started: 2, active: 3 });
  });

  it("narrows history to one repository: its key, its aliases, and its checkouts' clone ids", async () => {
    database.insert(repositories).values({ repositoryKey: WEB, displayName: "web", aliases: ["clone:adopted"], createdAt: 1, updatedAt: 1 }).run();
    addCheckout("/code/web", WEB, "clone-web");
    sessionStore.openSession({ ...SESSION, sessionId: "by-key" }, 1_000, WEB);
    sessionStore.openSession({ ...SESSION, sessionId: "by-clone-id" }, 1_100, "clone-web");
    sessionStore.openSession({ ...SESSION, sessionId: "by-alias" }, 1_200, "clone:adopted");
    sessionStore.openSession({ ...SESSION, sessionId: "elsewhere" }, 1_300, "remote:github.com/acme/other");
    seedAudit({ sessionId: "by-clone-id", at: 1_500, violations: [flagged] });
    // The same file in the other repository's checkout: a violation of its own.
    seedAudit({ sessionId: "elsewhere", workspaceRoot: "/code/other", at: 1_600, violations: [{ ...flagged, id: "violation-elsewhere" }] });

    const query = `repository=${encodeURIComponent(WEB)}`;
    expect((await getJson<{ sessions: Array<{ sessionId: string }> }>(`/api/sessions?${query}`)).sessions.map(session => session.sessionId))
      .toEqual(["by-alias", "by-clone-id", "by-key"]);
    expect((await getJson<{ violations: Array<{ sessionId: string }> }>(`/api/violations?since=0&${query}`)).violations)
      .toMatchObject([{ sessionId: "by-clone-id" }]);
    expect((await getJson<{ audits: Array<{ sessionId: string }> }>(`/api/audits?${query}`)).audits).toMatchObject([{ sessionId: "by-clone-id" }]);
    // Without a repository the listing is machine-wide.
    expect((await getJson<{ total: number }>("/api/violations?since=0")).total).toBe(2);
  });

  it("counts a repository's rules for the tray as the dashboard counts its rules read", async () => {
    addRepository(WEB, { configuredAt: 5, started: true });
    addAttachment(database, { repositoryKey: WEB, folder: "", sourceKind: "pack", sourceId: "complexity" }, 111);
    addAttachment(database, { repositoryKey: WEB, folder: "web", sourceKind: "pack", sourceId: "complexity" }, 112);
    const path = `/api/repository/rules?repository=${encodeURIComponent(WEB)}`;
    const dashboard = async () => ruleCountsOf((await getJson<{ rules: Parameters<typeof ruleCountsOf>[0] }>(path)).rules);
    const { rules } = await getJson<{ rules: Array<{ rule: { id: string } }> }>(path);
    const [first, second] = [...new Set(rules.map(rule => rule.rule.id))];

    expect(repositoryRuleCounts(stores, WEB)).toEqual(await dashboard());
    // Off at one of the two folders that add it: the rule no longer runs everywhere, so it is not counted on.
    const off = (id: string, folder: string) =>
      putJson("/api/repository/settings", { repository: WEB, owner: "repository", folder, targets: [{ kind: "rule", id }], on: false });
    expect((await off(first!, "web")).status).toBe(200);
    expect((await off(second!, "")).status).toBe(200);
    const counts = repositoryRuleCounts(stores, WEB);
    expect(counts).toEqual(await dashboard());
    expect(counts.on).toBe(counts.total - 2);
  });

  it("answers an unchanged rules read with 304 and mints a new tag after a settings write", async () => {
    addRepository(WEB, { configuredAt: 5, started: true });
    const path = `/api/repository/rules?repository=${encodeURIComponent(WEB)}`;
    const first = await app.request(path);
    const tag = first.headers.get("etag");
    expect(tag).toMatch(/^"[0-9a-f]{32}"$/);

    const repeated = await app.request(path, { headers: { "if-none-match": tag! } });
    expect(repeated.status).toBe(304);
    expect(await repeated.text()).toBe("");

    const written = await putJson("/api/repository/settings", { repository: WEB, owner: "repository", targets: [{ kind: "pack", id: "complexity" }], on: false });
    expect(written.status).toBe(200);
    const refreshed = await app.request(path, { headers: { "if-none-match": tag! } });
    expect(refreshed.status).toBe(200);
    expect(refreshed.headers.get("etag")).not.toBe(tag);
  });

  it("stores a structural tool-call rule in the library and rejects a regex the engine cannot compile", async () => {
    const id = "no-force-push";
    const rule = (regex: string) => ({
      id,
      mode: "steer" as const,
      title: "No force-push",
      match: { all: [{ field: "tool.name" as const, eq: "Bash" }, { field: "input.command" as const, regex }] },
      sample: { source: "tool:Bash" as const, boundary: "tool-call" as const },
      action: { content: "Do not force-push." },
    });
    const put = (regex: string) => putJson(`/api/library-rules/${id}`, { kind: "conversation", rule: rule(regex) });

    const rejected = await put("(?!main)");
    expect(rejected.status).toBe(400);
    expect(await rejected.json()).toMatchObject({
      error: "invalid-request",
      issues: [{ path: ["rule", "match", "all", 1, "regex"], message: expect.stringMatching(/^is not a valid regex: .*look-around/su) }],
    });
    expect((await app.request(`/api/library-rules/${id}`)).status).toBe(404);

    // Seed an existing local rule so library_rules_upsert edits it in place.
    upsertLibraryRule(stores.database(), loadRuleCatalog(), rule("--force"), "conversation");
    expect((await put("\\bgit\\s+push\\b[^\\n]*--force\\b")).status).toBe(200);
    expect((await getJson<{ rule: { rule: unknown } }>(`/api/library-rules/${id}`)).rule.rule).toEqual(rule("\\bgit\\s+push\\b[^\\n]*--force\\b"));
  });

  it("refuses a conversation rule while conversation rules are off, and answers full-repository scanning 404 while it is off", async () => {
    vi.stubEnv("RERAIL_EXPERIMENTAL_CONVERSATION_RULES", "0");
    const rule = {
      id: "no-force-push",
      mode: "steer",
      match: { field: "input.command", regex: "--force" },
      sample: { source: "tool:Bash", boundary: "tool-call" },
      action: { content: "Do not force-push." },
    };
    const refused = await putJson("/api/library-rules/no-force-push", { kind: "conversation", rule });
    expect(refused.status).toBe(400);
    expect(await refused.json()).toMatchObject({ error: "experimental-off", message: expect.stringContaining("RERAIL_EXPERIMENTAL_CONVERSATION_RULES=1") });
    expect((await app.request("/api/library-rules/no-force-push")).status).toBe(404);

    const audits = await app.request("/api/repository-audits");
    expect(audits.status).toBe(404);
    expect(await audits.json()).toMatchObject({ error: "experimental-off", message: expect.stringContaining("RERAIL_EXPERIMENTAL_REPOSITORY_SCAN=1") });
  });

  it("dates activity, violations, and sessions by their own result", async () => {
    addLibraryRules();
    for (const path of ["/api/rules/activity?since=0", "/api/violations?since=0", "/api/sessions"]) {
      const first = await app.request(path);
      const tag = first.headers.get("etag")!;
      expect(first.status).toBe(200);
      const repeated = await app.request(path, { headers: { "if-none-match": tag } });
      expect(repeated.status).toBe(304);
      expect(await repeated.text()).toBe("");
      seedAudit({ at: 5_000, violations: [flagged] });
      sessionStore.openSession({ ...SESSION, sessionId: `session-${path}` });
      expect((await app.request(path, { headers: { "if-none-match": tag } })).status).toBe(200);
    }
  });

  it("computes a history read once per change to the database, however often the dashboard polls it", async () => {
    addLibraryRules();
    addRepository(WEB, { configuredAt: 5, started: true });
    const activity = vi.spyOn(stores.audits, "ruleActivity");
    const first = await getJson("/api/rules/activity?since=0");
    expect(await getJson("/api/rules/activity?since=0")).toEqual(first);
    expect(activity).toHaveBeenCalledTimes(1);
    // Another connection commits: the next read computes again and sees it.
    seedAudit({ at: 5_000, violations: [flagged] });
    expect(await getJson("/api/rules/activity?since=0")).not.toEqual(first);
    expect(activity).toHaveBeenCalledTimes(2);
    // A write through the API's own connection counts too, which `PRAGMA data_version` does not see (only the stores'
    // local revision does), and another range is its own read.
    expect((await putJson("/api/repository/settings", { repository: WEB, owner: "repository", targets: [{ kind: "pack", id: "complexity" }], on: false })).status).toBe(200);
    await getJson("/api/rules/activity?since=0");
    await getJson("/api/rules/activity?since=1");
    expect(activity).toHaveBeenCalledTimes(4);
  });

  it("answers a history read afresh once a pack is removed, with no database write between", async () => {
    addLibraryRules();
    addRepository(WEB, { configuredAt: 5, started: true });
    const first = await app.request("/api/rules/activity?since=0");
    const tag = first.headers.get("etag")!;
    const rules = Object.keys((await first.json() as { rules: Record<string, unknown> }).rules);
    expect(rules.some(id => id.startsWith("complexity-"))).toBe(true);

    uninstallPack("complexity");

    const after = await app.request("/api/rules/activity?since=0", { headers: { "if-none-match": tag } });
    expect(after.status).toBe(200);
    expect(Object.keys((await after.json() as { rules: Record<string, unknown> }).rules).some(id => id.startsWith("complexity-"))).toBe(false);
  });

  it("admits a write whose Origin is an allowlisted host on the requested port and rejects every other", async () => {
    addRepository(WEB);
    const write = async (headers: Record<string, string>, api = app): Promise<Response> => await api.request("/api/repository/settings", {
      method: "PUT",
      headers: { "content-type": "application/json", ...headers },
      body: JSON.stringify({ repository: WEB, owner: "repository", targets: [{ kind: "rule", id: "mock-no-console-log" }], on: true }),
    });

    // The page is reached through a container port mapping: Host names a port the daemon never bound.
    expect((await write({ origin: "http://localhost:35831", host: PAGE_HOST })).status).toBe(200);
    expect((await write({ origin: "http://127.0.0.1:35831", host: "127.0.0.1:35831" })).status).toBe(200);
    // `URL` keeps the brackets around an IPv6 literal, exactly as `Host` carries them.
    expect((await write({ origin: "http://[::1]:35831", host: "[::1]:35831" })).status).toBe(200);
    expect((await write({ origin: "http://LOCALHOST:35831", host: PAGE_HOST })).status).toBe(200);
    expect((await write({ origin: "http://localhost", host: "localhost" })).status).toBe(200);
    expect((await write({ origin: "http://localhost", host: "localhost:80" })).status).toBe(200);

    const forbidden = await write({ origin: "http://127.0.0.1:9999", host: "127.0.0.1:53831" });
    expect(forbidden.status).toBe(403);
    expect(await forbidden.json()).toEqual({ error: "api-origin-forbidden" });
    expect((await write({ origin: "https://evil.example", host: PAGE_HOST })).status).toBe(403);
    // A rebinding page's own name is the only host it can put in both headers; agreeing headers are not enough.
    expect((await write({ origin: "https://rerail.example", host: "rerail.example:443" })).status).toBe(403);
    expect((await write({ origin: "http://[::1]:35831", host: "::1:35831" })).status).toBe(403);
    expect((await write({ origin: "http://localhost", host: "localhost:443" })).status).toBe(403);
    expect((await write({ origin: "null", host: PAGE_HOST })).status).toBe(403);
    expect((await write({ origin: "file:///index.html", host: "" })).status).toBe(403);
    expect((await write({ origin: "http://localhost:35831" })).status).toBe(403);

    // `--public-host` admits that name, on the requested port, alongside loopback.
    const published = createRerailApi(stores, operations, { version: "0.0.0-test", publicHosts: new Set(["rerail.example"]) });
    expect((await write({ origin: "https://rerail.example", host: "rerail.example:443" }, published)).status).toBe(200);
    expect((await write({ origin: "https://Rerail.Example:8443", host: "rerail.example:8443" }, published)).status).toBe(200);
    expect((await write({ origin: "http://localhost:35831", host: PAGE_HOST }, published)).status).toBe(200);
    expect((await write({ origin: "https://rerail.example", host: "rerail.example:8443" }, published)).status).toBe(403);
    expect((await write({ origin: "https://evil.example", host: "rerail.example:443" }, published)).status).toBe(403);

    // CLI, curl, and MCP clients send no Origin at all.
    expect((await write({ host: PAGE_HOST })).status).toBe(200);
    expect((await write({})).status).toBe(200);
    // Reads are not writes: a foreign page can already only read what its own daemon serves.
    expect((await app.request("/api/repositories", { headers: { origin: "https://evil.example", host: PAGE_HOST } })).status).toBe(200);
  });

  it("documents conditional responses, the agent refusal and a write not confirmed on the disk", async () => {
    const document = await getJson<{ paths: Record<string, Record<string, { operationId: string; responses: Record<string, unknown> }>> }>("/openapi.json");

    expect(document.paths["/api/repository/rules"]?.get?.operationId).toBe("repository_rules_get");
    for (const path of ["/api/repositories", "/api/repository/rules", "/api/library-rules", "/api/library-rules/{id}", "/api/rules/activity", "/api/sessions"]) {
      expect(document.paths[path]?.get?.responses["304"]).toBeDefined();
    }
    expect(document.paths["/api/repository/settings"]?.put?.responses["304"]).toBeUndefined();
    expect(document.paths["/api/repository/settings"]?.put?.responses["403"]).toBeDefined();
    expect(document.paths["/api/repository/settings"]?.put?.responses["503"]).toMatchObject({
      description: expect.stringContaining("not-on-disk: the write was made but could not be confirmed on the disk"),
    });
    for (const removed of ["/api/rules", "/api/rules/{id}", "/api/rule-context"]) expect(document.paths[removed]).toBeUndefined();
  });

  it("lists repositories, and starts or stops one as a whole, set up or not", async () => {
    const post = (repository: string, action: string): Promise<Response> => Promise.resolve(app.request(`/api/repository/${action}`, {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({ repository, scope: "repository" }),
    }));
    addRepository(WEB, { name: "acme-web", configuredAt: 5, started: true });
    addRepository("clone:landing", { name: "landing-page", started: true });
    addCheckout("/code/acme-web", WEB, "a");
    addCheckout("/code/acme-web-feature", WEB, "a", false);

    expect((await getJson<{ repositories: unknown[] }>("/api/repositories")).repositories).toEqual([
      { repositoryKey: WEB, name: "acme-web", aliases: [], setUp: true, configuredAt: 5, started: true, state: "started", followGitignore: true, checkoutCount: 2, activeCheckoutCount: 0 },
      { repositoryKey: "clone:landing", name: "landing-page", aliases: [], setUp: false, configuredAt: null, started: true, state: "not-set-up", followGitignore: true, checkoutCount: 0, activeCheckoutCount: 0 },
    ]);

    // Stopping and starting act on the repository as a whole: a checkout's own value follows it again.
    const stopped = await post(WEB, "stop");
    expect(stopped.status).toBe(200);
    expect(await stopped.json()).toMatchObject({ repository: { state: "stopped" }, checkout: null });
    expect(database.select({ started: checkouts.started }).from(checkouts).all()).toEqual([{ started: null }, { started: null }]);
    expect(await (await post(WEB, "start")).json()).toMatchObject({ repository: { state: "started" } });

    // A repository that is not set up is started and stopped the same way.
    expect(await (await post("clone:landing", "stop")).json()).toMatchObject({ repository: { state: "stopped" } });
    expect(await (await post("clone:landing", "start")).json()).toMatchObject({ repository: { state: "not-set-up" } });
    expect((await post("clone:unknown", "stop")).status).toBe(404);
  });

  it("sets a repository up with its first attachments, and refuses an unknown source", async () => {
    addRepository(WEB);
    const missing = await putJson("/api/repository/attachments", { repository: WEB, add: [{ sourceKind: "pack", sourceId: "no-such-pack" }] });
    expect(missing.status).toBe(404);
    expect((await getJson<{ repositories: Array<{ setUp: boolean }> }>("/api/repositories")).repositories[0]!.setUp).toBe(false);

    // "I'll pick rule packs myself": set up, nothing added.
    const configured = await putJson("/api/repository/attachments", { repository: WEB, configure: true });
    expect(await configured.json()).toMatchObject({ repository: { setUp: true }, attachments: [] });
    const pack = [...loadRuleCatalog().packs.keys()][0]!;
    const added = await putJson("/api/repository/attachments", { repository: WEB, add: [{ sourceKind: "pack", sourceId: pack, folder: "web/" }] });
    expect(await added.json()).toMatchObject({ attachments: [{ folder: "web", sourceKind: "pack", sourceId: pack }] });
    expect((await putJson("/api/repository/attachments", { repository: WEB, add: [{ sourceKind: "pack", sourceId: pack, folder: "../x" }] })).status).toBe(400);
  });

  it("tells a coding agent only found on this computer from one Rerail is connected to, and changes nothing", async () => {
    const home = join(root, "user");
    await mkdir(join(home, ".claude"), { recursive: true });
    await mkdir(join(home, ".cursor"), { recursive: true });
    await mkdir(join(home, ".codex"), { recursive: true });
    stubUserHome(home);
    try {
      await registerHarnesses({ root: PACKAGE_ROOT, home, harnesses: ["cursor"] });
      // One coding agent whose config cannot be read must not hide the others.
      await writeFile(join(home, ".codex", "hooks.json"), "{ not json");
      const before = await readdir(join(home, ".claude"));
      const { agents } = await getJson<{ agents: Array<{ id: string; found: boolean; connected: boolean; problem: string | null }> }>("/api/coding-agents");
      expect(agents.find(agent => agent.id === "cursor")).toMatchObject({ found: true, connected: true, problem: null });
      expect(agents.find(agent => agent.id === "claude-code")).toMatchObject({ found: true, connected: false, problem: null });
      expect(agents.find(agent => agent.id === "codex")).toMatchObject({ found: true, connected: false, problem: expect.stringContaining("hooks.json") });
      expect(agents.find(agent => agent.id === "omp")).toMatchObject({ found: false, connected: false });
      expect(await readdir(join(home, ".claude"))).toEqual(before);
    } finally {
      vi.unstubAllEnvs();
    }
  });

  it("reads an unrecorded worktree's rules via API without FK errors, invalidates rules_activity cache on .rerail/rules edits, and aligns claimed tie audits across checkout history", async () => {
    const git = (cwd: string, ...args: string[]): string =>
      runProgram("git", ["-c", "user.name=Rerail", "-c", "user.email=rerail@local", ...args], { cwd }).trim();
    const repoDir = join(realpathSync.native(root), "repo-main");
    await mkdir(repoDir, { recursive: true });
    git(repoDir, "init", "-q", "-b", "main");
    await writeFile(join(repoDir, "README.md"), "# app\n");
    git(repoDir, "add", ".");
    git(repoDir, "commit", "-q", "-m", "init");

    const { repositoryKey } = recordCheckout(database, repoDir, "person");
    database.update(repositories).set({ configuredAt: 1, started: true }).where(eq(repositories.repositoryKey, repositoryKey)).run();

    // 1. Add a linked worktree WITHOUT recording it in `checkouts`, with its own rule file.
    const laterWt = join(root, "later-wt");
    git(repoDir, "worktree", "add", "-q", "-b", "later", laterWt);
    const laterPhysical = realpathSync.native(laterWt);
    await mkdir(join(laterPhysical, ".rerail", "rules"), { recursive: true });
    await writeFile(join(laterPhysical, ".rerail", "rules", "later-rule.json"), JSON.stringify({ ...MOCK_CODE_RULES[0]!, id: "later-rule" }));

    const rulesResp = await app.request(`/api/repository/rules?checkout=${encodeURIComponent(laterPhysical)}`);
    expect(rulesResp.status).toBe(200);
    const rulesJson = await rulesResp.json() as { rules: Array<{ rule: { id: string } }> };
    expect(rulesJson.rules.some(rule => rule.rule.id === "later-rule")).toBe(true);

    const packsResp = await app.request(`/api/rule-packs?checkout=${encodeURIComponent(laterPhysical)}`);
    expect(packsResp.status).toBe(200);

    // 2. rules_activity cache must invalidate immediately when a rule is written into main's `.rerail/rules/`.
    const activityPath = `/api/rules/activity?since=0&repository=${encodeURIComponent(repositoryKey)}`;
    const beforeAct = await app.request(activityPath);
    expect(beforeAct.status).toBe(200);
    const beforeTag = beforeAct.headers.get("etag")!;
    expect(Object.keys((await beforeAct.json() as { rules: Record<string, unknown> }).rules)).not.toContain("fresh-rule");

    await mkdir(join(repoDir, ".rerail", "rules"), { recursive: true });
    await writeFile(join(repoDir, ".rerail", "rules", "fresh-rule.json"), JSON.stringify({ ...MOCK_CODE_RULES[0]!, id: "fresh-rule" }));
    const afterAct = await app.request(activityPath, { headers: { "if-none-match": beforeTag } });
    expect(afterAct.status).toBe(200);
    expect(Object.keys((await afterAct.json() as { rules: Record<string, unknown> }).rules)).toContain("fresh-rule");

    // 3. A session opened in main that claimed a repository-owned tie audit in a sibling worktree must appear in
    // that worktree's sessions_list, activity.sessions, and violations_list (and subdir `checkout=<wt>/src` resolves to `<wt>`).
    const siblingWt = join(root, "sibling-wt");
    git(repoDir, "worktree", "add", "-q", "-b", "sibling", siblingWt);
    const siblingPhysical = realpathSync.native(siblingWt);
    await mkdir(join(siblingPhysical, "src"), { recursive: true });
    recordCheckout(database, siblingPhysical, "person");

    sessionStore.openSession({ host: "codex", sessionId: "main-claimer", cwd: repoDir }, 1_000, repositoryKey);
    const tieAuditId = auditStore.start({
      sessionId: "main-claimer",
      owner: "repository",
      workspaceRoot: siblingPhysical,
      scope: "touched-files",
      mode: "steer",
      attribution: "tie",
      claimants: [{ sessionId: "main-claimer", agentId: "" }],
      revision: 1,
      catalogRevision: null,
      ruleRevisions: [],
      paths: ["src/a.ts"],
    });
    auditStore.finish(tieAuditId, {
      status: "completed",
      violations: [{ ...flagged, id: "tie-v1", path: "src/a.ts" }],
    });

    for (const checkoutParam of [siblingPhysical, join(siblingPhysical, "src")]) {
      const q = `repository=${encodeURIComponent(repositoryKey)}&checkout=${encodeURIComponent(checkoutParam)}`;
      const act = await getJson<{ sessions: { started: number; active: number; withViolations: number } }>(`/api/rules/activity?since=0&${q}`);
      const sess = await getJson<{ sessions: Array<{ sessionId: string }>; total: number }>(`/api/sessions?${q}`);
      const viols = await getJson<{ total: number }>(`/api/violations?since=0&${q}`);
      expect(act.sessions).toMatchObject({ started: 1, active: 1, withViolations: 1 });
      expect(sess.total).toBe(1);
      expect(sess.sessions.map(s => s.sessionId)).toEqual(["main-claimer"]);
      expect(viols.total).toBe(1);
    }
  });
});
