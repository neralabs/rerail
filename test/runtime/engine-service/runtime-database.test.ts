import { realpathSync } from "node:fs";
import { mkdtemp } from "node:fs/promises";
import { join } from "node:path";
import { setImmediate } from "node:timers/promises";
import type Database from "better-sqlite3";
import { afterEach, expect, it, vi } from "vitest";
import { CheckoutCatalogs } from "../../../src/engine/index.js";
import { ingestEngineEvent, startEngineService } from "../../../src/runtime/engine-service.js";
import * as repositoryStart from "../../../src/runtime/repository-start.js";
import { RerailRuntime } from "../../../src/runtime/runtime.js";
import { openRuntimeDatabase } from "../../../src/runtime/session-store.js";
import { temporaryDirectories, testEmbedder } from "../../support/hook-events.js";
import { testEngineEndpoint } from "../../support/platform/engine-endpoint.js";
import { startTestRepository } from "../../support/started-repository.js";

// Track real clients from open, including readers that never start a transaction.
const clients = vi.hoisted(() => new Set<Database.Database>());
vi.mock("better-sqlite3", async importOriginal => {
  const actual = await importOriginal<{ default: typeof Database }>();
  return { ...actual, default: new Proxy(actual.default, {
    construct(target, args) {
      const client = Reflect.construct(target, args);
      clients.add(client);
      return client;
    },
  }) };
});

const temporaryDirectory = temporaryDirectories("rerail-runtime-db-");

afterEach(() => {
  vi.restoreAllMocks();
  for (const client of clients) if (client.open) client.close();
  clients.clear();
});

function live(databasePath: string): number {
  const file = realpathSync.native(databasePath);
  return [...clients].filter(client => client.open && !client.memory && realpathSync.native(client.name) === file).length;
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
    // Let the first rejection reach dispose while the other session still needs both clients.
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
  expect(openWhileClosing).toBe(2);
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

it("shares one SQLite connection across six runtimes alongside the queued writer until the last closes", async () => {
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
    expectOpen(6, 2);
    for (const end of others) await end();
    expectOpen(6, 2);
    await service.closeUnusedRuntimes();
    expectOpen(1, 2);
    await endFirst();
    expectOpen(1, 2);
    await service.closeUnusedRuntimes();
    expectOpen(0, 0);
  } finally {
    await service.close();
  }
});
