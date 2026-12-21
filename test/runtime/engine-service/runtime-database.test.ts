import { existsSync, realpathSync } from "node:fs";
import { mkdtemp } from "node:fs/promises";
import { join } from "node:path";
import { setImmediate } from "node:timers/promises";
import type Database from "better-sqlite3";
import { afterEach, expect, it, vi } from "vitest";
import { DatabaseApiStores } from "../../../src/api/index.js";
import { BUSY_TIMEOUT_MS, CheckoutCatalogs, openRecordWriter } from "../../../src/engine/index.js";
import { ingestEngineEvent, startEngineService } from "../../../src/runtime/engine-service.js";
import * as repositoryStart from "../../../src/runtime/repository-start.js";
import { RerailRuntime } from "../../../src/runtime/runtime.js";
import { openRuntimeDatabase, SqliteSessionReader, SqliteSessionStore } from "../../../src/runtime/session-store.js";
import { temporaryDirectories, testEmbedder } from "../../support/hook-events.js";
import { testEngineEndpoint } from "../../support/platform/engine-endpoint.js";
import { startTestRepository } from "../../support/started-repository.js";

// Track real clients from open, including readers that never start a transaction.
const clients = vi.hoisted(() => new Set<Database.Database>());
const trace = vi.hoisted((): Database.Options => ({}));
vi.mock("better-sqlite3", async importOriginal => {
  const actual = await importOriginal<{ default: typeof Database }>();
  return { ...actual, default: new Proxy(actual.default, {
    construct(target, args) {
      const client = Reflect.construct(target, [args[0], { ...args[1], ...trace }]);
      clients.add(client);
      return client;
    },
  }) };
});

const temporaryDirectory = temporaryDirectories("rerail-runtime-db-");

afterEach(() => {
  delete trace.verbose;
  vi.restoreAllMocks();
  for (const client of clients) if (client.open) client.close();
  clients.clear();
});

function connections(databasePath: string): Database.Database[] {
  const file = realpathSync.native(databasePath);
  return [...clients].filter(client => client.open && !client.memory && realpathSync.native(client.name) === file);
}

function live(databasePath: string): number {
  return connections(databasePath).length;
}

function failCatalogClose() {
  const close = CheckoutCatalogs.prototype.close;
  const openAtClose: boolean[] = [];
  vi.spyOn(CheckoutCatalogs.prototype, "close").mockImplementationOnce(function (this: CheckoutCatalogs) {
    close.call(this);
    openAtClose.push(this.database.$client.open);
    throw new Error("catalog close failed");
  });
  return openAtClose;
}

it("releases the database when runtime construction fails even if a store close throws", async () => {
  const root = await temporaryDirectory({ started: false });
  const databasePath = join(root, "rerail.sqlite");
  const controls = await vi.importActual<typeof import("../../../src/engine/audit/audit-control.js")>("../../../src/engine/audit/audit-control.js");
  const failure = new Error("controls unavailable");
  vi.spyOn(controls, "SqliteAuditControlStore").mockImplementationOnce(function () { throw failure; });
  // The catalog and watch hold no writer, so observe their closes if they open before the failure.
  const catalog = await vi.importActual<typeof import("../../../src/engine/code-rule/code-rule-dsl-catalog.js")>("../../../src/engine/code-rule/code-rule-dsl-catalog.js");
  const openAtClose = failCatalogClose();
  const catalogs = vi.spyOn(catalog, "CheckoutCatalogs");
  const closed = vi.spyOn(repositoryStart.RepositoryStartWatch.prototype, "close");
  const watches = vi.spyOn(repositoryStart, "RepositoryStartWatch");
  expect(() => new RerailRuntime({
    databasePath, workspaceRoot: root, storageRoot: join(root, "sessions"), embedder: testEmbedder, startGate: true,
  })).toThrow(failure);
  expect(openAtClose).toEqual(catalogs.mock.instances.map(() => true));
  for (const watch of watches.mock.instances) expect(closed.mock.contexts).toContain(watch);
  // An unclosed session store, audit store or checkout writer keeps the writer's connection open.
  expect(live(databasePath)).toBe(0);
});

it("releases the database after the stores close when a session rejects during disposal", async () => {
  const root = await temporaryDirectory();
  const databasePath = join(root, "rerail.sqlite");
  const failure = new Error("auditor close failed");
  let openWhileClosing: number | undefined;
  const close = vi.fn<() => Promise<void>>().mockRejectedValueOnce(failure).mockImplementationOnce(async () => {
    // Let the first rejection reach dispose while the other session still needs the connection.
    await setImmediate();
    openWhileClosing = live(databasePath);
  });
  const runtime = new RerailRuntime({
    databasePath, workspaceRoot: root, storageRoot: join(root, "sessions"), embedder: testEmbedder,
    createAuditor: () => ({
      openWorkspace: async () => undefined,
      acceptsPath: () => true,
      auditGeneratedEdits: async () => { throw new Error("unexpected edit"); },
      close,
    }),
  });
  for (const sessionId of ["a", "b"]) {
    await runtime.openSession({ host: "claude-code", sessionId, cwd: root });
    await runtime.codeRulesOpened(sessionId);
  }
  const openAtClose = failCatalogClose();
  await expect(runtime.dispose()).rejects.toBe(failure);
  expect(openWhileClosing).toBe(1);
  expect(openAtClose).toEqual([true]);
  expect(live(databasePath)).toBe(0);
});

it("keeps the other borrower's connection open after a duplicate release", async () => {
  const path = join(await temporaryDirectory({ started: false }), "rerail.sqlite");
  const first = openRuntimeDatabase(path);
  const second = openRuntimeDatabase(path);
  try {
    first.close();
    first.close();
    expect(second.database.$client.open).toBe(true);
  } finally {
    second.close();
  }
});

it("keeps the runtime connection's page cache across the hook events its session store records", async () => {
  const path = join(await temporaryDirectory({ started: false }), "rerail.sqlite");
  const runtime = openRuntimeDatabase(path);
  const store = new SqliteSessionStore(path, { database: runtime.database });
  try {
    store.openSession({ host: "claude-code", sessionId: "s", cwd: "/work" }, 1_000);
    // SQLite moves a connection's data_version each time it empties that connection's page cache, which it does at the
    // connection's next read after another connection committed (pager_reset).
    const cacheResets = runtime.database.$client.prepare<[], number>("PRAGMA data_version").pluck();
    const version = cacheResets.get();
    const events = runtime.database.$client.prepare<[], number>("SELECT count(*) FROM events").pluck();
    for (const count of [1, 2, 3]) {
      store.append({ sessionId: "s", eventId: `e${count}`, kind: "user-prompt", observedAt: 2_000, payload: { text: "edit" } });
      expect(events.get()).toBe(count);
      expect(cacheResets.get()).toBe(version);
    }
    // The runtime's own writes on the connection still wait for another process's lock, as on every Rerail connection.
    expect(runtime.database.$client.pragma("busy_timeout", { simple: true })).toBe(BUSY_TIMEOUT_MS);
  } finally {
    store.close();
    runtime.close();
  }
});

function apiStores(path: string) {
  return new DatabaseApiStores(path, {
    health: () => ({ pid: process.pid, database: { path, exists: true }, native: { ok: true } }),
    origin: () => "http://127.0.0.1:1",
  });
}

async function expectWriterConnection(path: string, stores: DatabaseApiStores) {
  let writer: Database.Database | undefined;
  await stores.writeWhenFree(({ $client }) => { writer = $client; });
  expect(stores.database().$client).toBe(writer);
  // The change feed may use one read-only connection to see the writer's commits.
  const observed = stores.dataVersion();
  const others = connections(path).filter(client => client !== writer);
  expect(others.every(client => client.readonly)).toBe(true);
  expect(others.length).toBeLessThanOrEqual(1);
  return observed;
}

it("opens the API's handle, session store and audit controls on the record writer's connection", async () => {
  const path = join(await temporaryDirectory({ started: false }), "rerail.sqlite");
  const stores = apiStores(path);
  function read() {
    stores.reader.session("s");
    stores.audits.list();
    stores.preferences().list();
  }
  try {
    read();
    expect(existsSync(path)).toBe(false);
    const store = stores.sessionStore();
    store.openSession({ host: "claude-code", sessionId: "s", cwd: "/work" }, 1_000);
    stores.auditControls();
    read();
    stores.preferences().upsert({ host: "", repository: "", presence: "silent" });
    const observed = await expectWriterConnection(path, stores);
    store.append({ sessionId: "s", eventId: "e1", kind: "user-prompt", observedAt: 2_000, payload: { text: "edit" } });
    expect(stores.dataVersion()).not.toBe(observed);
  } finally {
    stores.close();
  }
  expect(live(path)).toBe(0);
});

it("reads the session detail HUD with the same rule statements as a read-only viewer", async () => {
  const cwd = realpathSync(await temporaryDirectory({ started: false }));
  const path = join(cwd, "rerail.sqlite");
  const repositoryId = startTestRepository(cwd, path);
  const session = { host: "claude-code" as const, sessionId: "s", cwd };
  const statements: string[] = [];
  trace.verbose = sql => statements.push(String(sql));
  function ruleStatements(reader: SqliteSessionReader) {
    statements.length = 0;
    reader.hud(session.sessionId);
    // Match the first table, not the coverage signature's later subqueries.
    const tables = ["checkouts", "checkout_rule_files", "checkout_manifests"];
    return statements.filter(sql => tables.includes(sql.match(/\b(?:from|into|update)\s+"?(\w+)/iu)?.[1] ?? ""));
  }
  const viewer = new SqliteSessionReader(path);
  const stores = apiStores(path);
  try {
    const store = stores.sessionStore();
    store.openSession(session, 1_000, repositoryId);
    store.recordRuleCoverage(session, { repositoryId, ownerCheckoutPaths: [cwd], activeRuleCount: 1, ruleSignature: "old" });
    const expected = ruleStatements(viewer);
    expect(expected).not.toEqual([]);
    expect(ruleStatements(stores.reader)).toEqual(expected);
  } finally {
    viewer.close();
    stores.close();
  }
});

it("makes a record asked inside a transaction on the shared connection once that transaction ends", async () => {
  const path = join(await temporaryDirectory({ started: false }), "rerail.sqlite");
  const runtime = openRuntimeDatabase(path);
  const store = new SqliteSessionStore(path, { database: runtime.database });
  try {
    store.openSession({ host: "claude-code", sessionId: "s", cwd: "/work" }, 1_000);
    const events = runtime.database.$client.prepare<[], number>("SELECT count(*) FROM events").pluck();
    const inside: unknown[] = [];
    const append = runtime.database.$client.transaction(() => {
      store.append({ sessionId: "s", eventId: "e1", kind: "user-prompt", observedAt: 2_000, payload: { text: "edit" } });
      inside.push(events.get());
    });
    expect(() => append()).not.toThrow();
    expect(inside).toEqual([0]);
    // The write waits as for a held lock: the writer's lock wait finds the lock free once the transaction ended.
    const writer = openRecordWriter(path);
    try {
      await writer.settled();
    } finally {
      writer.close();
    }
    expect(events.get()).toBe(1);
  } finally {
    store.close();
    runtime.close();
  }
});

it("keeps databases with the same filename in different folders separate", async () => {
  const first = openRuntimeDatabase(join(await temporaryDirectory({ started: false }), "rerail.sqlite"));
  const otherPath = join(await temporaryDirectory({ started: false }), "rerail.sqlite");
  const second = openRuntimeDatabase(otherPath);
  try {
    expect(realpathSync.native(second.database.$client.name)).toBe(realpathSync.native(otherPath));
  } finally {
    second.close();
    first.close();
  }
});

it("shares one SQLite connection across six runtimes, the API and the record writer until the last closes", async () => {
  const root = await temporaryDirectory({ started: false });
  const databasePath = join(root, "rerail.sqlite");
  const socketPath = testEngineEndpoint(root);
  const service = await startEngineService({
    socketPath, databasePath, storageRoot: join(root, "sessions"), embedder: testEmbedder, needsRoom: () => false,
  });
  async function start(sessionId: string) {
    const cwd = await mkdtemp(join(root, "checkout-"));
    startTestRepository(cwd, databasePath);
    const session = { host: "claude-code" as const, sessionId, cwd };
    await ingestEngineEvent({ socketPath }, { kind: "session-start", eventId: `start-${sessionId}`, session });
    return () => ingestEngineEvent({ socketPath }, { kind: "session-end", eventId: `end-${sessionId}`, sessionId, session });
  }
  function expectOpen(runtimes: number, connections: number) {
    expect(service.openRuntimes()).toBe(runtimes);
    expect(live(databasePath)).toBe(connections);
  }
  try {
    const endFirst = await start("first");
    const others = [];
    for (let i = 0; i < 5; i += 1) others.push(await start(String(i)));
    const stores = apiStores(`${root}/./rerail.sqlite`);
    try {
      stores.sessionStore();
      await expectWriterConnection(databasePath, stores);
    } finally {
      stores.close();
    }
    expectOpen(6, 1);
    for (const end of others) await end();
    expectOpen(6, 1);
    await service.closeUnusedRuntimes();
    expectOpen(1, 1);
    await endFirst();
    expectOpen(1, 1);
    await service.closeUnusedRuntimes();
    expectOpen(0, 0);
  } finally {
    await service.close();
  }
});
