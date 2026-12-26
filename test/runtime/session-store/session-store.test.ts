import { createHash } from "node:crypto";
import { type EncodingOption, mkdirSync, type PathLike, readFileSync, realpathSync, writeFileSync } from "node:fs";
import { chmod, mkdtemp, mkdir, readFile, stat } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { serialize } from "node:v8";
import type { ExtensionAPI, ExtensionContext } from "@oh-my-pi/pi-coding-agent";
import Database from "better-sqlite3";
import { and, asc, inArray, is, not } from "drizzle-orm";
import { getTableConfig, SQLiteTable } from "drizzle-orm/sqlite-core";
import { afterEach, describe, expect, it, onTestFinished, vi } from "vitest";
import { createConversationRulesExtension } from "../../../src/hosts/omp/index.js";
import { RerailRuntime } from "../../../src/runtime/runtime.js";
import {
  defaultRerailDatabasePath,
  openRerailDatabase,
  resetRepositoryHistory,
  loadRuleCatalog,
  addAttachment,
  removeAttachment,
  ruleConfigurationSignature,
  setRuleSetting,
  listLibraryRules,
  upsertLibraryRule,
  worktreeRuleCatalog,
} from "../../../src/engine/index.js";
import { SqlitePresentationPreferenceStore } from "../../../src/runtime/presentation-preference-store.js";
import { MOCK_CONVERSATION_RULES, MOCK_CODE_RULES } from "../../../src/cli/index.js";
import { decodeEventPayload, SqliteSessionReader, SqliteSessionStore, violationOutcomeQuery } from "../../../src/runtime/session-store.js";
import { NativeSessionClient } from "../../../src/harness/index.js";
import { databaseInstalledAt, resetRepositoryHistoryIn, schema } from "../../../src/engine/index.js";
import { testEmbedder } from "../../support/hook-events.js";
import { closeNativeTestDaemons, startNativeTestDaemon } from "../../support/native-daemon.js";
import { startTestRepository } from "../../support/started-repository.js";
import { setUpTestRepository } from "../../support/repository-rules.js";
import { NO_POSIX_MODES, POSIX_MODES } from "../../support/platform/file-mode.js";
import { removeFolder, removeFolderSync } from "../../support/platform/remove-folder.js";
import { withExperiments } from "../../support/environment/experiments.js";

withExperiments("CONVERSATION_RULES", "SEMANTIC_TOOLS");

const temporaryDirectories: string[] = [];
const temporaryConnections: Array<{ close(): void }> = [];

const originalRerailHome = process.env.RERAIL_HOME;

afterEach(async () => {
  await closeNativeTestDaemons();
  if (originalRerailHome === undefined) delete process.env.RERAIL_HOME;
  else process.env.RERAIL_HOME = originalRerailHome;
  await Promise.all(temporaryConnections.splice(0).reverse().map(async connection => connection.close()));
  await Promise.all(temporaryDirectories.splice(0).map(async path => await removeFolder(path)));
});

async function temporaryDirectory(): Promise<string> {
  const path = await mkdtemp(join(tmpdir(), "rerail-transcripts-"));
  process.env.RERAIL_HOME = join(path, "home");
  temporaryDirectories.push(path);
  startTestRepository(path);
  return path;
}

function closeAfterTest<T extends { close(): void }>(connection: T): T {
  temporaryConnections.push(connection);
  return connection;
}

/** The owner (`dbstat`) of each page `path`'s WAL holds, sorted: the pages the commits since its last reset wrote. */
function walPageOwners(database: Database.Database, path: string): string[] {
  const owners = new Map((database.prepare("SELECT pageno, name FROM dbstat").all() as Array<{ pageno: number; name: string }>).map(row => [row.pageno, row.name]));
  const pageSize = database.pragma("page_size", { simple: true }) as number;
  const wal = readFileSync(`${path}-wal`);
  const pages: string[] = [];
  // A 32-byte header, then each frame: 24 bytes whose first four name its page, then the page.
  for (let at = 32; at < wal.length; at += 24 + pageSize) pages.push(owners.get(wal.readUInt32BE(at)) ?? `page ${wal.readUInt32BE(at)}`);
  return pages.sort();
}

type RunStatement = { source: string; params: unknown[] };

/** The SQL and values of each statement `read` runs, on any connection. */
function statementsRunBy(read: () => unknown): RunStatement[] {
  const methods: Database.Statement = Object.getPrototypeOf(closeAfterTest(new Database(":memory:")).prepare("SELECT 1"));
  const runs = [vi.spyOn(methods, "get"), vi.spyOn(methods, "all"), vi.spyOn(methods, "iterate")];
  try {
    read();
    return runs.flatMap(run => run.mock.calls.map((params, i) => ({ source: (run.mock.contexts[i] as Database.Statement).source, params })));
  } finally {
    for (const run of runs) run.mockRestore();
  }
}

/** For each statement, how many steps of its plan on `database` search `events_session_kind_sequence` by kind. */
function kindSearches(database: Database.Database, statements: readonly RunStatement[]): number[] {
  return statements.filter(({ source }) => /\bevents\b/u.test(source)).map(({ source, params }) => database
    .prepare<unknown[], { detail: string }>(`EXPLAIN QUERY PLAN ${source}`).all(...params)
    .filter(step => /\bevents_session_kind_sequence \([^)]*\bkind=/u.test(step.detail)).length);
}

async function hudFixture(sessionId: string) {
  const root = await temporaryDirectory();
  const path = defaultRerailDatabasePath();
  const repositoryId = "hud-repository";
  const store = closeAfterTest(new SqliteSessionStore(path, { repositoryId }));
  const reader = closeAfterTest(new SqliteSessionReader(path));
  const session = { host: "omp" as const, sessionId, cwd: "/workspace" };
  return { root, path, repositoryId, store, reader, session };
}

describe("SQLite session persistence", () => {
  it("stores ordered full-fidelity events idempotently in a private database", async () => {
    const root = await temporaryDirectory();
    const path = join(root, "private", "rerail.sqlite");
    const store = new SqliteSessionStore(path);
    store.openSession({ host: "omp", sessionId: "session-1", cwd: "/workspace" }, 100);
    store.append({ sessionId: "session-1", eventId: "event-1", kind: "user-prompt", observedAt: 110, payload: { text: "hello" } });
    store.append({ sessionId: "session-1", eventId: "event-1", kind: "user-prompt", observedAt: 120, payload: { text: "duplicate" } });
    store.append({ sessionId: "session-1", eventId: "event-2", kind: "assistant-message", observedAt: 130, payload: { text: "world" } });
    const circular: { count: bigint; self?: unknown } = { count: 1n };
    circular.self = circular;
    store.append({ sessionId: "session-1", eventId: "event-3", kind: "result", observedAt: 135, payload: circular });
    store.closeSession("session-1", 140);
    expect(store.sessions()).toEqual([{
      repositoryId: null,
      sessionId: "session-1",
      host: "omp",
      cwd: "/workspace",
      startedAt: 100,
      endedAt: 140,
      eventCount: 3,
      dispatchedBy: null,
    }]);
    store.close();

    if (POSIX_MODES) {
      expect((await stat(path)).mode & 0o777).toBe(0o600);
      expect((await stat(join(root, "private"))).mode & 0o777).toBe(0o700);
    }
    const database = new Database(path, { readonly: true });
    expect(database.prepare("SELECT kind, observed_at AS observedAt, payload_json AS payloadJson FROM events WHERE event_id != 'event-3' ORDER BY sequence").all()).toEqual([
      { kind: "user-prompt", observedAt: 110, payloadJson: JSON.stringify({ text: "hello" }) },
      { kind: "assistant-message", observedAt: 130, payloadJson: JSON.stringify({ text: "world" }) },
    ]);
    const encoded = database.prepare("SELECT payload_json AS payloadJson, payload_v8 AS payloadV8 FROM events WHERE event_id = 'event-3'").get() as {
      payloadJson: string;
      payloadV8: Buffer;
    };
    expect(JSON.parse(encoded.payloadJson)).toEqual({ encoding: "node:v8" });
    const decoded = decodeEventPayload(encoded.payloadV8) as { count: bigint; self: unknown };
    expect(decoded.count).toBe(1n);
    expect(decoded.self).toBe(decoded);
    database.close();
  });

  it("keeps a binary copy when valid JSON loses part of the payload", async () => {
    const { path, store, session } = await hudFixture("lossy");
    store.openSession(session);
    const database = closeAfterTest(new Database(path, { readonly: true }));
    const copy = database.prepare<[string], { payload_v8: Buffer | null }>("SELECT payload_v8 FROM events WHERE event_id = ?");
    for (const [id, payload] of [new Date(0), { missing: undefined }, -0].entries()) {
      const eventId = String(id);
      store.append({ sessionId: session.sessionId, eventId, kind: "result", payload });
      expect(copy.get(eventId)?.payload_v8, eventId).toEqual(serialize(payload));
    }
  });

  // Each page a commit writes is a WAL frame. An event of a kind no read finds by kind writes its row (its payload's
  // text once, past one page here), its duplicate key and its place in the session, the event numbers' counter, and the
  // file's first page, which the new page's allocation changes.
  it("writes a recorded event's row with its payload once, its key, its place in the session and nothing of its kind", async () => {
    const root = await temporaryDirectory();
    const path = join(root, "rerail.sqlite");
    const store = closeAfterTest(new SqliteSessionStore(path));
    store.openSession({ host: "omp", sessionId: "session-1", cwd: "/workspace" }, 100);
    store.append({ sessionId: "session-1", eventId: "event-1", kind: "call", observedAt: 110, payload: { tool: "read" } });
    const database = closeAfterTest(new Database(path));
    database.pragma("wal_checkpoint(TRUNCATE)");
    store.append({ sessionId: "session-1", eventId: "event-2", kind: "result", observedAt: 120, payload: { output: "x".repeat(6000) } });
    const pages = walPageOwners(database, path);
    expect(pages.filter(owner => owner === "events").length).toBeLessThanOrEqual(2);
    expect(pages.filter(owner => !["events", "sqlite_schema", "sqlite_sequence"].includes(owner)))
      .toEqual(["events_session_event", "events_session_sequence"]);
  });

  // SQLite takes the partial index only for a query that holds its condition (`eventsOfKind`). Each read below reaches
  // one or more of this module's callers of it. Every search by kind that main's full index on the same columns serves,
  // the partial index must serve too, so a read that leaves the condition out fails however it writes the kind.
  it("reads the kinds of the kind index through that index", async () => {
    const { path, repositoryId, store, reader, session } = await hudFixture("indexed");
    store.openSession(session);
    store.startHudTracking(session, true);
    const plans = closeAfterTest(new Database(path));
    // A record whose text is no JSON makes `gaps` read again past it, then select the damaged rows.
    plans.prepare("INSERT INTO events (session_id, event_id, kind, observed_at, payload_json) VALUES (?, 'damaged', 'events-dropped', 0, 'no JSON')").run(session.sessionId);
    const history = openRerailDatabase(path, { readonly: true });
    closeAfterTest(history.$client);
    const outcome = violationOutcomeQuery({ outcome: "steered" }).outcomeFilter!([repositoryId], { ruleId: null, sessionId: null });
    const reads = Object.entries({
      recordRuleCoverage: () => store.recordRuleCoverage(session, { repositoryId, ownerCheckoutPaths: [], activeRuleCount: 1, ruleSignature: "signature" }),
      recordLostEvents: () => store.recordLostEvents(session, [{ eventId: "lost", kind: "call", observedAt: 1 }]),
      hud: () => reader.hud(session.sessionId),
      gaps: () => reader.gaps(session.sessionId),
      discoveryGaps: () => reader.discoveryGaps(session.sessionId, 1),
      deliveredSteers: () => reader.deliveredSteers([session.sessionId]),
      deliveredByRule: () => reader.deliveredByRule(0, [repositoryId]),
      steersByRule: () => reader.steersByRule(0, [repositoryId]),
      steerCount: () => reader.steerCount(0, [repositoryId]),
      sessionPage: () => reader.sessionPage({ limit: 1 }),
      violationHistory: () => outcome.kind === "steered" && history.all(outcome.delivered),
    }).map(([name, read]) => ({ name, statements: statementsRunBy(read) }));
    const searches = () => reads.map(({ name, statements }) => ({ name, searches: kindSearches(plans, statements) }));
    const partial = searches();
    plans.exec("DROP INDEX events_session_kind_sequence; CREATE INDEX events_session_kind_sequence ON events (session_id, kind, sequence)");
    expect(partial).toEqual(searches());
    expect(partial.filter(read => !read.searches.some(count => count > 0)).map(read => read.name)).toEqual([]);
  });

  it("negates the whole condition of the kinds read by kind", async () => {
    const { path, store, session } = await hudFixture("negated");
    store.openSession(session);
    const kinds = ["rule-coverage", "steering-delivered", "call"];
    for (const kind of kinds) store.append({ sessionId: session.sessionId, eventId: kind, kind, payload: {} });
    const database = openRerailDatabase(path, { readonly: true });
    closeAfterTest(database.$client);
    const others = database.select({ kind: schema.events.kind }).from(schema.events)
      .where(and(inArray(schema.events.eventId, kinds), not(schema.eventsOfKind("rule-coverage")))).orderBy(asc(schema.events.sequence)).all();
    expect(others.map(row => row.kind)).toEqual(["steering-delivered", "call"]);
  });

  it("creates a private session store directory without changing caller-owned parent permissions", async ({ skip }) => {
    skip(!POSIX_MODES, NO_POSIX_MODES);
    const root = await temporaryDirectory();
    const callerDirectory = join(root, "configured");
    const databaseDirectory = join(callerDirectory, "transcripts");
    const path = join(databaseDirectory, "events.sqlite");
    await mkdir(callerDirectory, { recursive: true });
    await chmod(callerDirectory, 0o755);

    const store = new SqliteSessionStore(path);
    store.close();

    expect((await stat(callerDirectory)).mode & 0o777).toBe(0o755);
    expect((await stat(databaseDirectory)).mode & 0o777).toBe(0o700);
    expect((await stat(path)).mode & 0o777).toBe(0o600);
  });

  it("captures the complete normalized MCP event stream as it is ingested", async () => {
    const root = await temporaryDirectory();
    const databasePath = defaultRerailDatabasePath();
    const runtime = new RerailRuntime({
      storageRoot: join(root, "sessions"),
      databasePath,
      workspaceRoot: root,
      embedder: testEmbedder,
    });
    const session = { host: "claude-code" as const, sessionId: "live-session", cwd: root };
    await runtime.ingest({ kind: "session-start", eventId: "start", session });
    // A first start does not wait for its evaluator: each tool call or turn end answered while it still opens records a
    // `code-rules-pending` event, which this stream does not hold.
    await runtime.codeRulesOpened(session.sessionId);
    await runtime.ingest({ kind: "user-prompt", eventId: "user", sessionId: session.sessionId, text: "inspect this" });
    await runtime.ingest({ kind: "assistant-message", eventId: "assistant", sessionId: session.sessionId, messageId: "message-1", text: "checking" });
    await runtime.ingest({ kind: "call", eventId: "call", toolCallId: "call-1", sessionId: session.sessionId, toolName: "read", input: { path: "src/a.ts" } });
    await runtime.ingest({ kind: "result", eventId: "result", toolCallId: "call-1", sessionId: session.sessionId, toolName: "read", output: { text: "contents" } });
    await runtime.ingest({ kind: "turn-end", eventId: "turn", sessionId: session.sessionId, text: "done" });
    await runtime.ingest({ kind: "session-end", eventId: "end", sessionId: session.sessionId });
    await runtime.dispose();

    const database = new Database(databasePath, { readonly: true });
    const events = database.prepare("SELECT event_id AS eventId, kind, payload_json AS payloadJson FROM events WHERE kind NOT IN ('hud-tracking-start', 'rule-coverage') ORDER BY sequence").all() as Array<{
      eventId: string;
      kind: string;
      payloadJson: string;
    }>;
    expect(events.map(event => [event.eventId, event.kind])).toEqual([
      ["start", "session-start"],
      ["user", "user-prompt"],
      ["assistant", "assistant-message"],
      ["call", "call"],
      ["result", "result"],
      ["turn", "turn-end"],
      ["end", "session-end"],
    ]);
    expect(JSON.parse(events[3]!.payloadJson)).toMatchObject({ toolCallId: "call-1", toolName: "read", input: { path: "src/a.ts" } });
    expect(JSON.parse(events[4]!.payloadJson)).toMatchObject({ toolCallId: "call-1", toolName: "read", output: { text: "contents" } });
    expect(database.prepare("SELECT ended_at AS endedAt FROM sessions WHERE session_id = ?").get(session.sessionId)).toEqual({
      endedAt: expect.any(Number),
    });
    database.close();
  });

  it("stores no output of a call that names a secret-like path, in the database or the session ledger", async () => {
    const root = await temporaryDirectory();
    const databasePath = defaultRerailDatabasePath();
    const storageRoot = join(root, "sessions");
    const runtime = new RerailRuntime({ storageRoot, databasePath, workspaceRoot: root, embedder: testEmbedder });
    const session = { host: "claude-code" as const, sessionId: "secret-session", cwd: root };
    const secret = "API_TOKEN=sk-live-0123456789";
    await runtime.ingest({ kind: "session-start", eventId: "start", session });
    await runtime.ingest({
      kind: "call", eventId: "env-call", toolCallId: "env", sessionId: session.sessionId, toolName: "Bash", input: { command: "cat .env" },
      effect: { kind: "command", command: "cat .env", shell: "posix", background: false },
    });
    await runtime.ingest({ kind: "result", eventId: "env-result", toolCallId: "env", sessionId: session.sessionId, toolName: "Bash", output: secret });
    await runtime.ingest({ kind: "call", eventId: "ci-call", toolCallId: "ci", sessionId: session.sessionId, toolName: "Read", input: { file_path: ".github/workflows/ci.yml" } });
    await runtime.ingest({ kind: "result", eventId: "ci-result", toolCallId: "ci", sessionId: session.sessionId, toolName: "Read", output: "on: push" });
    await runtime.dispose();

    const database = new Database(databasePath, { readonly: true });
    const read = database.prepare("SELECT payload_json FROM events WHERE event_id = ?").pluck();
    const payload = (eventId: string): unknown => JSON.parse(String(read.get(eventId)));
    expect(payload("env-call")).toMatchObject({ input: { command: "cat .env" } });
    expect(payload("env-result")).toMatchObject({ toolCallId: "env", output: { withheld: "tool output", bytes: secret.length } });
    // A hidden path that is not secret-like keeps its output.
    expect(payload("ci-result")).toMatchObject({ output: "on: push" });
    const stored = database.prepare("SELECT payload_json AS payloadJson FROM events").pluck().all() as string[];
    database.close();
    expect(stored.join("\n")).not.toContain(secret);
    const sessionFolder = createHash("sha256").update(session.sessionId).digest("hex");
    expect(await readFile(join(storageRoot, sessionFolder, "events.jsonl"), "utf8")).not.toContain(secret);
  });

  it("stores no output of a secret call's result that arrives after the daemon restarted", async () => {
    const root = await temporaryDirectory();
    const databasePath = defaultRerailDatabasePath();
    const storageRoot = join(root, "sessions");
    const session = { host: "claude-code" as const, sessionId: "restarted-session", cwd: root };
    const secret = "API_TOKEN=sk-live-0123456789";
    const before = new RerailRuntime({ storageRoot, databasePath, workspaceRoot: root, embedder: testEmbedder });
    await before.ingest({ kind: "session-start", eventId: "start", session });
    await before.ingest({
      kind: "call", eventId: "env-call", toolCallId: "env", sessionId: session.sessionId, toolName: "Bash", input: { command: "cat .env" },
      effect: { kind: "command", command: "cat .env", shell: "posix", background: false },
    });
    await before.ingest({ kind: "call", eventId: "src-call", toolCallId: "src", sessionId: session.sessionId, toolName: "Read", input: { file_path: "src/a.ts" } });
    await before.dispose();

    const after = new RerailRuntime({ storageRoot, databasePath, workspaceRoot: root, embedder: testEmbedder });
    await after.ingest({ kind: "session-start", eventId: "start-again", session });
    await after.ingest({ kind: "result", eventId: "env-result", toolCallId: "env", sessionId: session.sessionId, toolName: "Bash", output: secret });
    await after.ingest({ kind: "result", eventId: "src-result", toolCallId: "src", sessionId: session.sessionId, toolName: "Read", output: "export {};" });
    await after.dispose();

    const database = new Database(databasePath, { readonly: true });
    const read = database.prepare("SELECT payload_json FROM events WHERE event_id = ?").pluck();
    const payload = (eventId: string): unknown => JSON.parse(String(read.get(eventId)));
    expect(payload("env-result")).toMatchObject({ toolCallId: "env", output: { withheld: "tool output", bytes: secret.length } });
    expect(payload("src-result")).toMatchObject({ output: "export {};" });
    const stored = database.prepare("SELECT payload_json AS payloadJson FROM events").pluck().all() as string[];
    database.close();
    expect(stored.join("\n")).not.toContain(secret);
    const sessionFolder = createHash("sha256").update(session.sessionId).digest("hex");
    expect(await readFile(join(storageRoot, sessionFolder, "events.jsonl"), "utf8")).not.toContain(secret);
  });

  it("stores a call that names a web URL without looking its host and path up on another machine", async () => {
    const root = await temporaryDirectory();
    const databasePath = defaultRerailDatabasePath();
    const runtime = new RerailRuntime({ storageRoot: join(root, "sessions"), databasePath, workspaceRoot: root, embedder: testEmbedder });
    const session = { host: "claude-code" as const, sessionId: "url-session", cwd: root };
    // 192.0.2.1 is a documentation address (RFC 5737). `//net/192.0.2.1/api/v1`, cut from the URL at its `:`, names the
    // share `\\net\192.0.2.1\api\v1` on Windows, whose lookup opens a connection to the host `net`, and on Linux and
    // macOS a path under the automount root `/net`, which an automounter may mount from 192.0.2.1. Each such lookup is
    // recorded and refused here, not made, so the test reaches no host.
    const lookUp = realpathSync.native;
    const shares: string[] = [];
    onTestFinished(() => {
      vi.restoreAllMocks();
    });
    vi.spyOn(realpathSync, "native").mockImplementation((path: PathLike, options?: EncodingOption) => {
      if (!/^(?:\\\\[^.?\\]|\/net\/)/u.test(String(path))) return lookUp(path, options);
      shares.push(String(path));
      throw Object.assign(new Error(`ENOENT: no such file or directory, realpath '${String(path)}'`), { code: "ENOENT" });
    });
    const command = "curl -s https://net/192.0.2.1/api/v1 | jq .";
    await runtime.ingest({ kind: "session-start", eventId: "start", session });
    await runtime.ingest({
      kind: "call", eventId: "url-call", toolCallId: "url", sessionId: session.sessionId, toolName: "Bash", input: { command },
      effect: { kind: "command", command, shell: "posix", background: false },
    });
    await runtime.ingest({ kind: "result", eventId: "url-result", toolCallId: "url", sessionId: session.sessionId, toolName: "Bash", output: "{\"ok\":true}" });
    await runtime.dispose();

    expect(shares).toEqual([]);
    const database = new Database(databasePath, { readonly: true });
    const read = database.prepare("SELECT payload_json FROM events WHERE event_id = ?").pluck();
    expect(JSON.parse(String(read.get("url-call")))).toMatchObject({ input: { command } });
    expect(JSON.parse(String(read.get("url-result")))).toMatchObject({ output: "{\"ok\":true}" });
    database.close();
  });

  it("preserves circular and BigInt call payloads across the native daemon boundary", async () => {
    const root = await temporaryDirectory();
    const daemon = await startNativeTestDaemon(root);
    const client = new NativeSessionClient({
      instance: { workspaceRoot: root, url: new URL(daemon.url), accessToken: daemon.state().accessToken! },
      token: daemon.state().nativeToken!,
      host: "omp", sessionId: "non-json", entries: () => [],
      appendEntry() {}, deliver() {},
    });
    const input: { count: bigint; self?: unknown } = { count: 7n };
    input.self = input;
    try {
      await client.initialize({ cwd: root, modelPath: resolve("model"), rules: [] });
      client.activate();
      await client.ingest({
        kind: "call", eventId: "non-json-call", sessionId: "non-json",
        toolCallId: "call", toolName: "submit", input,
      });
      const reader = new Database(defaultRerailDatabasePath(), { readonly: true });
      try {
        const event = reader.prepare("SELECT payload_v8 AS payloadV8 FROM events WHERE event_id = 'non-json-call'").get() as { payloadV8: Buffer };
        const payload = decodeEventPayload(event.payloadV8) as { input: typeof input };
        expect(payload.input.count).toBe(7n);
        expect(payload.input.self).toBe(payload.input);
      } finally {
        reader.close();
      }
    } finally {
      await client.close();
    }
  });

  it("returns the host-assigned revision for a remotely committed watermark", async () => {
    const root = await temporaryDirectory();
    const daemon = await startNativeTestDaemon(root);
    const branch: Array<{ type: string; id: string; timestamp: string; customType: string; data: unknown }> = [];
    let nextEntry = 1;
    const client = new NativeSessionClient({
      instance: { workspaceRoot: root, url: new URL(daemon.url), accessToken: daemon.state().accessToken! },
      token: daemon.state().nativeToken!,
      host: "omp",
      sessionId: "watermark-receipt",
      entries: () => branch,
      appendEntry(customType, data) {
        branch.push({
          type: "custom",
          id: `custom-${nextEntry++}`,
          timestamp: new Date().toISOString(),
          customType,
          data,
        });
      },
      deliver() {},
    });
    try {
      await client.initialize({ cwd: root, modelPath: resolve("model"), rules: [] });
      client.activate();
      const receipt = await client.mark({
        kind: "attach",
        targets: [{ source: "omp:message", id: "message-1" }],
        watermarks: [{
          namespace: "review",
          key: "approved",
          value: true,
          owner: "reviewer",
          visibility: "project",
          createdAt: 1,
        }],
      });

      expect(receipt).toMatchObject({
        revision: branch.at(-1)?.id,
        assignmentIds: [expect.any(String)],
      });
    } finally {
      await client.close();
    }
  });

  it("persists OMP events automatically through the live extension surface", async () => {
    const root = await temporaryDirectory();
    await startNativeTestDaemon(root);
    const databasePath = defaultRerailDatabasePath();
    const handlers = new Map<string, (event: unknown, context: ExtensionContext) => unknown>();
    const extensionApi = {
      on(event: string, handler: (event: unknown, context: ExtensionContext) => unknown) {
        handlers.set(event, handler);
      },
      setLabel() {},
      registerTool() {},
      registerCommand() {},
      registerMessageRenderer() {},
      appendEntry() {},
      sendMessage() {},
    } as unknown as ExtensionAPI;
    const context = {
      cwd: root,
      sessionManager: { getSessionId: () => "omp-live", getBranch: () => [] },
    } as unknown as ExtensionContext;
    // Only rules the repository adds run: one conversation rule now, a code rule added mid-session.
    const repositoryKey = setUpTestRepository(root, {
      library: [{ kind: "conversation", rule: { ...MOCK_CONVERSATION_RULES[0]!, id: "host-only", mode: "log", action: { content: "Host rule" } } }],
    });
    createConversationRulesExtension({
      modelPath: resolve("model"),
      registerTool: false,
      registerCommand: false,
    })(extensionApi);

    await handlers.get("session_start")?.({ type: "session_start", reason: "startup" }, context);
    const reader = new SqliteSessionReader(databasePath);
    await handlers.get("before_agent_start")?.({ type: "before_agent_start", prompt: "hello" }, context);
    expect(reader.hud("omp-live")).toEqual({ activeRuleCount: 1, steeringCount: 0, overlays: [] });
    const configuration = openRerailDatabase(databasePath);
    upsertLibraryRule(configuration, loadRuleCatalog(), MOCK_CODE_RULES[0]!, "code");
    addAttachment(configuration, { repositoryKey, folder: "", sourceKind: "library_rule", sourceId: MOCK_CODE_RULES[0]!.id });
    configuration.$client.close();
    expect(reader.hud("omp-live").activeRuleCount).toBeNull();
    await handlers.get("message_end")?.({
      type: "message_end",
      message: {
        role: "assistant",
        timestamp: 1,
        responseId: "response-1",
        provider: "test",
        model: "test",
        stopReason: "stop",
        content: [{ type: "text", text: "world" }],
      },
    }, context);
    expect(reader.hud("omp-live").activeRuleCount).toBe(2);
    reader.close();
    await Promise.all([
      handlers.get("tool_call")?.({
        type: "tool_call",
        toolCallId: "call-1",
        toolName: "read",
        input: { path: "src/a.ts" },
      }, context),
      handlers.get("tool_result")?.({
        type: "tool_result",
        toolCallId: "call-1",
        toolName: "read",
        input: { path: "src/a.ts" },
        content: [{ type: "text", text: "contents" }],
        details: undefined,
        isError: false,
      }, context),
      handlers.get("tool_call")?.({
        type: "tool_call",
        toolCallId: "call-2",
        toolName: "read",
        input: { path: "src/b.ts" },
      }, context),
      handlers.get("tool_result")?.({
        type: "tool_result",
        toolCallId: "call-2",
        toolName: "read",
        input: { path: "src/b.ts" },
        content: [{ type: "text", text: "other contents" }],
        details: undefined,
        isError: false,
      }, context),
    ]);
    await handlers.get("session_shutdown")?.({ type: "session_shutdown" }, context);

    const database = new Database(databasePath, { readonly: true });
    const events = database.prepare(
      "SELECT event_id AS eventId, kind FROM events WHERE kind NOT IN ('hud-tracking-start', 'rule-coverage', 'code-rules-pending') ORDER BY sequence",
    ).all() as Array<{ eventId: string; kind: string }>;
    expect(events.map(event => event.kind)).toEqual([
      "session-start",
      "user-prompt",
      "assistant-delta",
      "call",
      "result",
      "call",
      "result",
      "session-end",
    ]);
    database.close();
  });

  // contract: OMP fires session_switch / session_branch / session_tree for navigation inside the SAME session
  // (and for print-mode responses). Those must not tear the runtime down, and a streaming delta that lands
  // during a genuine switch must meet a session, never a gap.
  it("keeps recording through same-session navigation and across a real switch with a delta in flight", async () => {
    const root = await temporaryDirectory();
    await startNativeTestDaemon(root);
    const databasePath = defaultRerailDatabasePath();
    const handlers = new Map<string, (event: unknown, context: ExtensionContext) => unknown>();
    const extensionApi = {
      on(event: string, handler: (event: unknown, context: ExtensionContext) => unknown) { handlers.set(event, handler); },
      setLabel() {}, registerTool() {}, registerCommand() {}, registerMessageRenderer() {}, appendEntry() {}, sendMessage() {},
    } as unknown as ExtensionAPI;
    const contextFor = (sessionId: string) => ({ cwd: root, sessionManager: { getSessionId: () => sessionId, getBranch: () => [] } }) as unknown as ExtensionContext;
    createConversationRulesExtension({
      modelPath: resolve("model"),
      registerTool: false,
      registerCommand: false,
    })(extensionApi);
    const delta = (text: string, context: ExtensionContext) =>
      handlers.get("message_update")?.({
        type: "message_update",
        message: { role: "assistant", timestamp: 1, responseId: "r", provider: "test", model: "test", content: [{ type: "text", text }] },
        assistantMessageEvent: { type: "text_delta", delta: text },
      }, context);
    const kinds = (sessionId: string) => {
      const database = new Database(databasePath, { readonly: true });
      try {
        return (database.prepare("SELECT kind FROM events WHERE session_id = ? AND kind NOT IN ('hud-tracking-start', 'rule-coverage') ORDER BY sequence").all(sessionId) as Array<{ kind: string }>).map(row => row.kind);
      } finally {
        database.close();
      }
    };

    const first = contextFor("omp-first");
    // An instance that owns no session (OMP's secondary agent in print mode) ignores stream events: no throw,
    // nothing recorded. Once session_start is dispatched, a delta racing its completion waits and is recorded.
    await expect(delta("orphan", first)).resolves.toBeUndefined();
    const starting = handlers.get("session_start")?.({ type: "session_start" }, first);
    await delta("one", first);
    await starting;
    // Same session: branch / tree / switch(resume) must be no-ops for the runtime — no session-end, no restart.
    await handlers.get("session_branch")?.({ type: "session_branch", previousSessionFile: undefined }, first);
    await handlers.get("session_tree")?.({ type: "session_tree", newLeafId: "x", oldLeafId: null }, first);
    await handlers.get("session_switch")?.({ type: "session_switch", reason: "resume", previousSessionFile: undefined }, first);
    await delta("two", first);
    expect(kinds("omp-first")).toEqual(["session-start", "assistant-delta", "assistant-delta"]);

    // A real switch: a delta fired after the switch began belongs to the session being switched to, and is
    // recorded there once that session is up — never dropped, never an error, never on the old session.
    const second = contextFor("omp-second");
    const switching = handlers.get("session_switch")?.({ type: "session_switch", reason: "new", previousSessionFile: "first.jsonl" }, second);
    await delta("during", second);
    await switching;
    await delta("after", second);
    await handlers.get("session_shutdown")?.({ type: "session_shutdown" }, second);

    expect(kinds("omp-first")).toEqual(["session-start", "assistant-delta", "assistant-delta", "session-end"]);
    expect(kinds("omp-second")).toEqual(["session-start", "assistant-delta", "assistant-delta", "session-end"]);
  });

  it("lets a viewer open before recording begins and page decoded events after the writer closes", async () => {
    const root = await temporaryDirectory();
    const path = defaultRerailDatabasePath();
    const reader = new SqliteSessionReader(path);
    expect(reader.sessions()).toEqual([]);
    expect(reader.events("session-1")).toEqual([]);
    expect(reader.hud("session-1")).toEqual({ activeRuleCount: null, steeringCount: null, overlays: [] });

    const store = new SqliteSessionStore(path);
    store.openSession({ host: "codex", sessionId: "session-1", cwd: "/workspace" }, 10);
    store.append({ sessionId: "session-1", eventId: "event-1", kind: "user-prompt", observedAt: 11, payload: { text: "first" } });
    store.append({ sessionId: "session-1", eventId: "event-2", kind: "turn-end", observedAt: 12, payload: { text: "second" } });
    store.closeSession("session-1", 13);
    store.close();

    expect(reader.sessions()).toEqual([{
      repositoryId: null,
      sessionId: "session-1",
      host: "codex",
      cwd: "/workspace",
      startedAt: 10,
      endedAt: 13,
      eventCount: 2,
      dispatchedBy: null,
    }]);
    expect(reader.events("session-1", { limit: 1 })).toEqual([{
      sequence: 1,
      sessionId: "session-1",
      eventId: "event-1",
      kind: "user-prompt",
      observedAt: 11,
      payload: { text: "first" },
    }]);
    expect(reader.events("session-1", { after: 1, limit: 1 })).toEqual([{
      sequence: 2,
      sessionId: "session-1",
      eventId: "event-2",
      kind: "turn-end",
      observedAt: 12,
      payload: { text: "second" },
    }]);
    reader.close();
  });

  it("counts successful steers across the full session history, deduplicating only receipt retries", async () => {
    const { store, reader, session: first } = await hudFixture("first");
    const second = { ...first, sessionId: "second" };
    for (const session of [first, second]) {
      store.openSession(session);
      store.startHudTracking(session, true);
    }
    expect(reader.hud(first.sessionId).steeringCount).toBe(0);
    for (let index = 0; index < 501; index += 1) {
      store.recordSteer(first, `receipt-${index}`);
    }
    store.recordSteer(first, "receipt-0");
    store.recordSteer(second, "receipt-0");
    store.append({ sessionId: first.sessionId, kind: "delivery", payload: { requested: "steer" } });
    store.append({ sessionId: first.sessionId, kind: "rule-match", payload: { ruleId: "matched" } });
    expect(reader.hud(first.sessionId).steeringCount).toBe(501);
    expect(reader.hud(second.sessionId).steeringCount).toBe(1);
    store.closeSession(first.sessionId);
    store.openSession(first);
    store.startHudTracking(first, false);
    expect(reader.hud(first.sessionId).steeringCount).toBe(501);
  });

  it("counts one steer per rule a receipt carried, so two rules in one edit read twice", async () => {
    const { store, reader, session } = await hudFixture("per-rule");
    store.openSession(session);
    store.startHudTracking(session, true);
    store.recordSteer(session, "two-rules", ["a:one", "a:two"]);
    expect(reader.hud(session.sessionId).steeringCount).toBe(2);
    store.recordSteer(session, "one-rule", ["a:one"]);
    expect(reader.hud(session.sessionId).steeringCount).toBe(3);
  });

  it("keeps untracked and reset totals unknown rather than counting only surviving receipts", async () => {
    const { path, repositoryId, store, reader, session } = await hudFixture("untracked");
    store.openSession(session);
    store.recordSteer(session, "new-receipt");
    expect(reader.hud(session.sessionId)).toEqual({ activeRuleCount: null, steeringCount: null, overlays: [] });
    store.startHudTracking(session, false);
    store.startHudTracking(session, true);
    expect(reader.hud(session.sessionId).steeringCount).toBeNull();
    const fresh = { ...session, sessionId: "fresh" };
    store.openSession(fresh);
    store.startHudTracking(fresh, true);
    store.recordSteer(fresh, "before-reset");
    expect(reader.hud(fresh.sessionId).steeringCount).toBe(1);
    resetRepositoryHistory(path, repositoryId);
    store.recordSteer(fresh, "after-reset");
    expect(reader.hud(fresh.sessionId).steeringCount).toBeNull();
  });

  it("credits a steer receipt to the rules whose violations it carried", async () => {
    const { path, store, reader, session } = await hudFixture("attributed");
    store.openSession(session);
    store.startHudTracking(session, true);
    store.recordSteer(session, "attributed-receipt", ["rerail:no-raw-sql", "team:api-auth"]);
    store.recordSteer(session, "unattributed-receipt");

    expect(reader.events(session.sessionId).filter(event => event.kind === "steering-delivered")).toEqual([
      expect.objectContaining({
        eventId: "steering-delivered:attributed-receipt",
        payload: { ruleIds: ["rerail:no-raw-sql", "team:api-auth"] },
      }),
      expect.objectContaining({ eventId: "steering-delivered:unattributed-receipt", payload: { ruleIds: [] } }),
    ]);
    const database = closeAfterTest(new Database(path, { readonly: true }));
    expect(database.prepare("SELECT payload_json AS payloadJson FROM events WHERE event_id = ?").get("steering-delivered:attributed-receipt"))
      .toEqual({ payloadJson: '{"ruleIds":["rerail:no-raw-sql","team:api-auth"]}' });
  });

  it("serves the latest effective coverage only while its repository configuration is unchanged", async () => {
    const { root, store, reader, session } = await hudFixture("covered");
    const repositoryKey = setUpTestRepository(root, { library: [{ kind: "conversation", rule: MOCK_CONVERSATION_RULES[0]! }] });
    const database = openRerailDatabase(defaultRerailDatabasePath());
    closeAfterTest({ close: () => database.$client.close() });
    const ownerCheckoutPaths = [realpathSync(root)];
    const signature = () => ruleConfigurationSignature(database, loadRuleCatalog(), repositoryKey, ownerCheckoutPaths);
    store.openSession(session);
    store.startHudTracking(session, true);
    const coverage = { repositoryId: repositoryKey, ownerCheckoutPaths, activeRuleCount: 3, ruleSignature: signature() };
    store.recordRuleCoverage(session, coverage);
    expect(reader.hud(session.sessionId)).toEqual({ activeRuleCount: 3, steeringCount: 0, overlays: [] });
    setRuleSetting(database, {
      owner: { kind: "repository", repositoryKey }, folder: "", targetKind: "rule", targetId: MOCK_CONVERSATION_RULES[0]!.id, on: false, mode: null,
    });
    expect(reader.hud(session.sessionId).activeRuleCount).toBeNull();
    // A local registry mutation does not establish synchronization with a changed configuration.
    store.recordRuleCoverage(session, { ...coverage, activeRuleCount: 4 });
    expect(reader.hud(session.sessionId).activeRuleCount).toBeNull();
    store.recordRuleCoverage(session, { ...coverage, activeRuleCount: 2, ruleSignature: signature() });
    expect(reader.hud(session.sessionId).activeRuleCount).toBe(2);
    removeAttachment(database, { repositoryKey, folder: "", sourceKind: "library_rule", sourceId: MOCK_CONVERSATION_RULES[0]!.id });
    expect(reader.hud(session.sessionId).activeRuleCount).toBeNull();
  });

  it("names the worktree's own rules as an overlay while the coverage counting them is current", async () => {
    const { root, store, reader, session } = await hudFixture("worktree-overlay");
    const repositoryKey = setUpTestRepository(root, {});
    const checkoutPath = realpathSync(root);
    mkdirSync(join(checkoutPath, ".rerail", "rules"), { recursive: true });
    writeFileSync(join(checkoutPath, ".rerail", "rules", "no-todo.json"), JSON.stringify({
      format: "rerail.policy/v1", id: "local:no-todo", revision: 1, mode: "steer",
      clauses: [{ id: "todo", violation: { code: "TODO", anchor: "witness.span", message: "Resolve it." }, forbid: { regex: { pattern: "TODO", source: "file.content" } } }],
    }));
    const database = openRerailDatabase(defaultRerailDatabasePath());
    closeAfterTest({ close: () => database.$client.close() });
    const signature = ruleConfigurationSignature(database, worktreeRuleCatalog(loadRuleCatalog(), checkoutPath), repositoryKey, [checkoutPath]);
    store.openSession(session);
    store.startHudTracking(session, true);
    store.recordRuleCoverage(session, { repositoryId: repositoryKey, ownerCheckoutPaths: [checkoutPath], activeRuleCount: 1, ruleSignature: signature });

    expect(reader.hud(session.sessionId)).toEqual({ activeRuleCount: 1, steeringCount: 0, overlays: ["worktree"] });
    // The folder gone, the count it was taken with is stale, and nothing is named until coverage is taken again.
    removeFolderSync(join(checkoutPath, ".rerail"));
    expect(reader.hud(session.sessionId)).toEqual({ activeRuleCount: null, steeringCount: 0, overlays: [] });
  });

  it("preserves a runtime's complete baseline across reopen but not across a database reset", async () => {
    const root = await temporaryDirectory();
    const path = defaultRerailDatabasePath();
    const repositoryKey = setUpTestRepository(root);
    const options = { storageRoot: join(root, "sessions"), workspaceRoot: root, databasePath: path, modelPath: resolve("model"), autostart: false };
    const reader = new SqliteSessionReader(path);
    const session = { host: "claude-code" as const, sessionId: "runtime-hud", cwd: root };
    const legacy = { ...session, sessionId: "pre-tracking" };
    const oldStore = new SqliteSessionStore(path);
    oldStore.openSession(legacy);
    oldStore.append({ sessionId: legacy.sessionId, kind: "delivery", payload: { requested: "steer" } });
    oldStore.close();
    let runtime = new RerailRuntime(options);
    try {
      await runtime.ingest({ kind: "session-start", session: legacy, eventId: "legacy-resume" });
      runtime.recordSteer(legacy.sessionId, "new-only");
      expect(reader.hud(legacy.sessionId).steeringCount).toBeNull();
      await runtime.ingest({ kind: "session-start", session, eventId: "start" });
      // The evaluator, whose catalog the coverage reads, opens behind the session start, and a first start's turn
      // boundary does not wait for it.
      await runtime.codeRulesOpened(session.sessionId);
      await runtime.ingest({ kind: "turn-end", sessionId: session.sessionId, eventId: "opened", text: "" });
      expect(reader.hud(session.sessionId).steeringCount).toBe(0);
      const baseline = reader.hud(session.sessionId).activeRuleCount;
      expect(baseline).not.toBeNull();
      const database = openRerailDatabase(path);
      try {
        upsertLibraryRule(database, loadRuleCatalog(), { ...MOCK_CONVERSATION_RULES[0]!, id: "late-source" }, "conversation");
        addAttachment(database, { repositoryKey, folder: "", sourceKind: "library_rule", sourceId: "late-source" });
      } finally {
        database.$client.close();
      }
      // Accounting cannot claim a mutation until the source actually loads it.
      runtime.recordRuleCoverage(session.sessionId);
      expect(reader.hud(session.sessionId).activeRuleCount).toBeNull();
      await runtime.ingest({ kind: "assistant-delta", sessionId: session.sessionId, eventId: "sync", messageId: "stream", delta: "Continue", final: false });
      expect(reader.hud(session.sessionId).activeRuleCount).toBe(baseline! + 1);
      runtime.recordSteer(session.sessionId, "sent");
      await runtime.dispose();
      const endedSession = reader.session(session.sessionId)!;
      runtime.recordSteer(session.sessionId, "late-send");
      expect(reader.hud(session.sessionId).steeringCount).toBe(2);
      expect(reader.session(session.sessionId)).toMatchObject({ startedAt: endedSession.startedAt, endedAt: endedSession.endedAt });
      runtime = new RerailRuntime(options);
      await runtime.ingest({ kind: "session-start", session, eventId: "resume" });
      expect(reader.hud(session.sessionId).steeringCount).toBe(2);
      runtime.recordSteer(session.sessionId, "sent");
      expect(reader.hud(session.sessionId).steeringCount).toBe(2);
      await runtime.dispose();
      const closedSession = reader.session(session.sessionId)!;
      resetRepositoryHistory(path, repositoryKey);
      runtime.recordSteer(session.sessionId, "late-after-reset");
      expect(reader.session(session.sessionId)).toMatchObject({
        startedAt: closedSession.startedAt, endedAt: closedSession.endedAt,
      });
      expect(reader.hud(session.sessionId).steeringCount).toBeNull();
      runtime = new RerailRuntime(options);
      await runtime.ingest({ kind: "session-start", session, eventId: "resume-after-reset" });
      runtime.recordSteer(session.sessionId, "after-reset");
      expect(reader.hud(session.sessionId).steeringCount).toBeNull();
    } finally {
      await runtime.dispose();
      reader.close();
    }
  });

});

describe("one database for every repository", () => {
  it("lists and aggregates only the scoped repository while by-id reads find any session", async () => {
    const root = await temporaryDirectory();
    const path = defaultRerailDatabasePath();
    const alpha = closeAfterTest(new SqliteSessionStore(path, { repositoryId: "alpha" }));
    const beta = closeAfterTest(new SqliteSessionStore(path, { repositoryId: "beta" }));
    alpha.openSession({ host: "omp", sessionId: "alpha-session", cwd: join(root, "alpha") }, 100);
    beta.openSession({ host: "pi", sessionId: "beta-session", cwd: join(root, "beta") }, 200);
    alpha.recordSteer({ host: "omp", sessionId: "alpha-session", cwd: join(root, "alpha") }, "a", ["shared-rule"]);
    beta.recordSteer({ host: "pi", sessionId: "beta-session", cwd: join(root, "beta") }, "b", ["shared-rule"]);
    beta.recordSteer({ host: "pi", sessionId: "beta-session", cwd: join(root, "beta") }, "c", ["shared-rule"]);

    const alphaView = closeAfterTest(new SqliteSessionReader(path, { repositoryId: "alpha" }));
    const machineView = closeAfterTest(new SqliteSessionReader(path));
    expect(alphaView.sessions().map(session => [session.sessionId, session.repositoryId])).toEqual([["alpha-session", "alpha"]]);
    expect(alphaView.sessionPage({ since: 0, limit: 50 }).sessions.map(session => session.sessionId)).toEqual(["alpha-session"]);
    expect(alphaView.steersByRule(0)).toEqual(new Map([["shared-rule", 1]]));
    expect(machineView.sessions().map(session => session.sessionId)).toEqual(["alpha-session", "beta-session"]);
    expect(machineView.steersByRule(0)).toEqual(new Map([["shared-rule", 3]]));
    expect(alphaView.session("beta-session")).toMatchObject({ repositoryId: "beta" });
    expect(alpha.sessions().map(session => session.sessionId)).toEqual(["alpha-session"]);
  });

  it("pages sessions with when each last recorded an event, null for one with none", async () => {
    await temporaryDirectory();
    const path = defaultRerailDatabasePath();
    const store = closeAfterTest(new SqliteSessionStore(path, { repositoryId: "alpha" }));
    store.openSession({ host: "omp", sessionId: "busy", cwd: "/w" }, 100);
    store.append({ sessionId: "busy", eventId: "a", kind: "user-prompt", observedAt: 110, payload: {} });
    store.append({ sessionId: "busy", eventId: "b", kind: "turn-end", observedAt: 150, payload: {} });
    store.openSession({ host: "omp", sessionId: "quiet", cwd: "/w" }, 90);
    const reader = closeAfterTest(new SqliteSessionReader(path));
    expect(reader.sessionPage({ limit: 50 }).sessions.map(({ sessionId, lastEventAt, steeredViolations }) => ({ sessionId, lastEventAt, steeredViolations })))
      .toEqual([
        { sessionId: "busy", lastEventAt: 150, steeredViolations: 0 },
        { sessionId: "quiet", lastEventAt: null, steeredViolations: 0 },
      ]);
  });

  it("pages and counts sessions by last activity, so one started long ago and still running is among today's", async () => {
    await temporaryDirectory();
    const path = defaultRerailDatabasePath();
    const store = closeAfterTest(new SqliteSessionStore(path, { repositoryId: "alpha" }));
    // Started first, active last: five days of work, the newest event today.
    store.openSession({ host: "omp", sessionId: "long", cwd: "/w" }, 100);
    store.append({ sessionId: "long", eventId: "a", kind: "user-prompt", observedAt: 105, payload: {} });
    store.openSession({ host: "omp", sessionId: "short", cwd: "/w" }, 300);
    store.append({ sessionId: "short", eventId: "a", kind: "user-prompt", observedAt: 310, payload: {} });
    store.closeSession("short", 320);
    // Ended with no event: its end is when it was last active.
    store.openSession({ host: "omp", sessionId: "ended", cwd: "/w" }, 200);
    store.closeSession("ended", 330);
    store.openSession({ host: "omp", sessionId: "unheard", cwd: "/w" }, 250);
    store.append({ sessionId: "long", eventId: "b", kind: "turn-end", observedAt: 500, payload: {} });
    const reader = closeAfterTest(new SqliteSessionReader(path));

    const pages: string[][] = [];
    let cursor: string | undefined;
    do {
      const page = reader.sessionPage({ limit: 1, ...(cursor === undefined ? {} : { cursor }) });
      pages.push(page.sessions.map(session => session.sessionId));
      cursor = page.nextCursor ?? undefined;
    } while (cursor !== undefined);
    expect(pages).toEqual([["long"], ["ended"], ["short"], ["unheard"]]);
    // A cursor of the start order an older daemon handed out is refused, not read as a last activity.
    const startOrderCursor = Buffer.from(JSON.stringify([300, "short"])).toString("base64url");
    expect(() => reader.sessionPage({ limit: 1, cursor: startOrderCursor })).toThrow("cursor is not a page cursor from this listing");

    // `since` keeps the sessions active since then, however long ago they started.
    expect(reader.sessionPage({ since: 400, limit: 50 })).toMatchObject({ sessions: [{ sessionId: "long", startedAt: 100, lastEventAt: 500 }], total: 1 });
    // A session's newest event dates it before its end, as the dashboard's row does: `short` was last active at 310.
    expect(reader.sessionPage({ since: 311, limit: 50 }).sessions.map(session => session.sessionId)).toEqual(["long", "ended"]);
    expect(reader.sessionPage({ since: 310, limit: 50 }).sessions.map(session => session.sessionId)).toEqual(["long", "ended", "short"]);
    expect(reader.activeSessionCount(310)).toBe(3);
    expect(reader.sessionCount(310)).toBe(0);
  });

  it("records the agent that started a session, keeps it when a later open does not tell it, and pages it", async () => {
    await temporaryDirectory();
    const path = defaultRerailDatabasePath();
    const store = closeAfterTest(new SqliteSessionStore(path, { repositoryId: "alpha" }));
    store.openSession({ host: "claude-code", sessionId: "worker", cwd: "/w", dispatchedBy: { sessionId: "orchestrator", agentId: "task-1" } }, 100);
    store.openSession({ host: "claude-code", sessionId: "child", cwd: "/w", dispatchedBy: { sessionId: "orchestrator" } }, 110);
    store.openSession({ host: "claude-code", sessionId: "orchestrator", cwd: "/w" }, 90);
    // Resumed by a hook that does not know its lineage: the row keeps what it had.
    store.openSession({ host: "claude-code", sessionId: "worker", cwd: "/w" }, 120);
    const reader = closeAfterTest(new SqliteSessionReader(path));
    expect(reader.session("worker")?.dispatchedBy).toEqual({ sessionId: "orchestrator", agentId: "task-1" });
    expect(reader.session("child")?.dispatchedBy).toEqual({ sessionId: "orchestrator" });
    expect(reader.session("orchestrator")?.dispatchedBy).toBeNull();
    expect(reader.sessionPage({ limit: 50 }).sessions.map(({ sessionId, dispatchedBy }) => ({ sessionId, dispatchedBy }))).toEqual([
      { sessionId: "child", dispatchedBy: { sessionId: "orchestrator" } },
      { sessionId: "worker", dispatchedBy: { sessionId: "orchestrator", agentId: "task-1" } },
      { sessionId: "orchestrator", dispatchedBy: null },
    ]);
  });

  it("dates the install by the database's earliest record, which a reset keeps", async () => {
    await temporaryDirectory();
    const path = defaultRerailDatabasePath();
    const database = openRerailDatabase(path);
    try {
      const created = database.select({ at: schema.schemaMigrations.appliedAt }).from(schema.schemaMigrations).all().map(row => row.at);
      expect(databaseInstalledAt(database)).toBe(Math.min(...created));
      // A file older than `schema_migrations` recorded its steps at its first upgrade; its first repository is older.
      database.insert(schema.repositories).values({ repositoryKey: "old", displayName: "old", createdAt: 7, updatedAt: 7 }).run();
      expect(databaseInstalledAt(database)).toBe(7);
      expect(resetRepositoryHistoryIn(database, ["old"])).toEqual({ sessions: 0, openSessions: 0 });
      expect(databaseInstalledAt(database)).toBe(7);
    } finally {
      database.$client.close();
    }
  });
});

describe("resetRepositoryHistory", () => {
  it("clears or explicitly keeps every session-keyed table, so a new one cannot slip past a reset", () => {
    const reset = new Set<SQLiteTable>(schema.SESSION_HISTORY_TABLES);
    // Handled by hand: ended sessions and their runtime ownership go, running ones stay. The derived audit history
    // goes with the audits it came from, through the triggers on `audits`, and an audit's claimants cascade with it.
    const handled = new Set<SQLiteTable>([schema.sessions, schema.policySessionOwners, ...schema.DERIVED_AUDIT_HISTORY_TABLES, schema.auditClaimants]);
    const exported: unknown[] = Object.values(schema);
    const tables = exported.filter((value): value is SQLiteTable => is(value, SQLiteTable));
    for (const table of tables) {
      const config = getTableConfig(table);
      if (config.columns.some(column => column.name === "session_id")) {
        expect(reset.has(table) || handled.has(table), `${config.name} is keyed by session but reset ignores it`).toBe(true);
      }
      for (const foreignKey of config.foreignKeys) {
        if (reset.has(foreignKey.reference().foreignTable)) {
          expect(foreignKey.onDelete, `${config.name} must cascade with the history it references`).toBe("cascade");
        }
      }
    }
    expect(tables).toContain(schema.auditResultPages);
  });

  // contract (`rerail reset`): one repository's history goes; its still-running sessions keep their rows; rules,
  // settings, and other repositories stay; the file is never unlinked.
  it("removes one repository's history under live connections and leaves rules and other repositories alone", async () => {
    const root = await temporaryDirectory();
    const path = defaultRerailDatabasePath();
    const running = { host: "omp" as const, sessionId: "running", cwd: root };
    const writer = new SqliteSessionStore(path, { repositoryId: "alpha" });
    const other = new SqliteSessionStore(path, { repositoryId: "beta" });
    const rules = openRerailDatabase(path);
    const preferences = new SqlitePresentationPreferenceStore(path);
    try {
      writer.openSession(running, 100);
      writer.append({ sessionId: "running", eventId: "before", kind: "user-prompt", observedAt: 110, payload: { text: "before" } }, running);
      writer.openSession({ host: "pi", sessionId: "finished", cwd: root }, 50);
      writer.append({ sessionId: "finished", eventId: "done", kind: "turn-end", observedAt: 60, payload: {} });
      writer.linkWork({ sessionId: "finished", kind: "git-branch", reference: "main" });
      writer.closeSession("finished", 90);
      other.openSession({ host: "codex", sessionId: "elsewhere", cwd: join(root, "beta") }, 70);
      other.append({ sessionId: "elsewhere", eventId: "kept", kind: "user-prompt", observedAt: 75, payload: {} });
      other.closeSession("elsewhere", 80);
      upsertLibraryRule(rules, loadRuleCatalog(), MOCK_CONVERSATION_RULES[0], "conversation");
      preferences.upsert({ repository: "", host: "", presence: "silent" });
      // Feedback notes: one on alpha's ended session, one alpha recorded with no steered session, one on beta.
      const note = (id: string, repositoryId: string, sessionId: string | null) => ({
        id, ruleId: "r", sessionId, repositoryId, reason: id, rerailVersion: "0", recordedAt: 1,
      });
      rules.insert(schema.steerFeedback).values([note("on-session", "alpha", "finished"), note("no-session", "alpha", null), note("kept", "beta", "elsewhere")]).run();
      const inode = (await stat(path)).ino;

      expect(resetRepositoryHistory(path, "alpha")).toEqual({ sessions: 1, openSessions: 1 });
      expect((await stat(path)).ino).toBe(inode);
      expect(listLibraryRules(rules).map(stored => stored.document.rule.id)).toEqual([MOCK_CONVERSATION_RULES[0]?.id]);
      expect(preferences.effective(root, "omp")).toBe("silent");
      const reader = closeAfterTest(new SqliteSessionReader(path));
      expect(reader.sessions()).toEqual([
        expect.objectContaining({ sessionId: "elsewhere", repositoryId: "beta", eventCount: 1 }),
        expect.objectContaining({ sessionId: "running", repositoryId: "alpha", startedAt: 100, endedAt: null, eventCount: 0 }),
      ]);
      expect(reader.workLinks("finished")).toEqual([]);
      expect(rules.select({ id: schema.steerFeedback.id }).from(schema.steerFeedback).all()).toEqual([{ id: "kept" }]);

      // The running session keeps recording through its existing connection.
      writer.append({ sessionId: "running", eventId: "before", kind: "user-prompt", observedAt: 130, payload: { text: "again" } });
      expect(reader.events("running").map(event => [event.eventId, event.observedAt])).toEqual([["before", 130]]);

      // Once the session has ended its row goes with the next reset; a writer holding the descriptor heals the row.
      writer.closeSession("running", 135);
      expect(resetRepositoryHistory(path, "alpha")).toEqual({ sessions: 1, openSessions: 0 });
      expect(() =>
        writer.append({ sessionId: "running", eventId: "orphan", kind: "turn-end", observedAt: 140, payload: {} }),
      ).toThrow(/FOREIGN KEY/u);
      writer.append({ sessionId: "running", eventId: "healed", kind: "turn-end", observedAt: 141, payload: {} }, running);
      expect(reader.session("running")).toMatchObject({ repositoryId: "alpha" });
      expect(reader.events("running").map(event => event.eventId)).toEqual(["healed"]);
      expect(reader.session("elsewhere")).toMatchObject({ eventCount: 1 });
    } finally {
      rules.$client.close();
      preferences.close();
      writer.close();
      other.close();
    }
  });
});
