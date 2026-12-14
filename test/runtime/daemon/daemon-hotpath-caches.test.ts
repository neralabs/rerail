import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import Database from "better-sqlite3";
import { afterEach, describe, expect, it, vi } from "vitest";
import {
  CheckoutCatalogs,
  openRerailDatabase,
  recordCheckout,
  setUpRepository,
} from "../../../src/engine/index.js";
import { setRepositoryStarted } from "../../../src/runtime/index.js";
import { RepositoryStartWatch } from "../../../src/runtime/repository-start.js";
import { temporaryDirectories } from "../../support/hook-events.js";

const temporaryDirectory = temporaryDirectories("rerail-daemon-hotpath-caches-");

afterEach(() => {
  vi.restoreAllMocks();
});

const NO_DEBUGGER_RULE = {
  format: "rerail.policy/v1",
  id: "test:no-debugger",
  revision: 1,
  mode: "steer",
  title: "No debugger",
  scope: { include: ["**/*.ts"], exclude: [] },
  clauses: [
    {
      id: "no-debugger",
      violation: { code: "NO_DEBUGGER", anchor: "witness.span", message: "Remove debugger." },
      forbid: { ast: { language: "typescript", rule: { kind: "debugger_statement" } } },
    },
  ],
};

describe("daemon per-event hotpath caches", () => {
  it("caches RepositoryStartWatch.started() across unrelated event writes and invalidates on start/stop", async () => {
    const root = await temporaryDirectory();
    const workspace = join(root, "repo");
    mkdirSync(workspace, { recursive: true });
    const databasePath = join(root, "rerail.sqlite");
    const db = openRerailDatabase(databasePath);
    const { repositoryKey } = recordCheckout(db, workspace, "person");
    setRepositoryStarted(db, repositoryKey, true);

    const watch = new RepositoryStartWatch(databasePath, workspace);
    try {
      expect(watch.started()).toBe(true);

      // Unrelated event insert from another connection advances PRAGMA data_version.
      db.$client
        .prepare("INSERT INTO sessions (session_id, host, cwd, started_at) VALUES ('s-1', 'claude-code', ?, 1)")
        .run(workspace);
      db.$client
        .prepare("INSERT INTO events (session_id, event_id, kind, observed_at, payload_json) VALUES ('s-1', 'e-1', 'turn-end', 1, '{}')")
        .run();

      const prepareSpy = vi.spyOn(Database.prototype, "prepare");
      for (let i = 0; i < 5; i += 1) {
        expect(watch.started()).toBe(true);
      }
      expect(prepareSpy.mock.calls.length).toBe(0);
      prepareSpy.mockRestore();

      // External stop invalidates immediately.
      setRepositoryStarted(db, repositoryKey, false);
      expect(watch.started()).toBe(false);

      // External start invalidates immediately.
      setRepositoryStarted(db, repositoryKey, true);
      expect(watch.started()).toBe(true);
    } finally {
      watch.close();
      db.$client.close();
    }
  });

  it("caches CheckoutCatalogs signature and checkout reads across events and invalidates on external DB or rule-file edits", async () => {
    const root = await temporaryDirectory();
    const workspace = join(root, "repo");
    const rulesDir = join(workspace, ".rerail", "rules");
    mkdirSync(rulesDir, { recursive: true });
    const ruleFile = join(rulesDir, "no-debugger.json");
    writeFileSync(ruleFile, JSON.stringify(NO_DEBUGGER_RULE, null, 2));

    const databasePath = join(root, "rerail.sqlite");
    const external = openRerailDatabase(databasePath);
    const { repositoryKey } = recordCheckout(external, workspace, "person");
    setUpRepository(external, repositoryKey, { packs: [] });
    setRepositoryStarted(external, repositoryKey, true);

    const catalogs = new CheckoutCatalogs(databasePath, { listedPacks: false });
    try {
      const catalog = catalogs.catalog(workspace);
      // Warm across one event scope.
      await catalogs.withinSignatureScope(async () => {
        catalogs.refreshAll([workspace]);
        catalog.refresh();
      });

      // Unrelated event write bumps data_version without changing rules or checkouts.
      external.$client
        .prepare("INSERT INTO sessions (session_id, host, cwd, started_at) VALUES ('s-2', 'claude-code', ?, 1)")
        .run(workspace);
      external.$client
        .prepare("INSERT INTO events (session_id, event_id, kind, observed_at, payload_json) VALUES ('s-2', 'e-2', 'tool-call', 1, '{}')")
        .run();

      const probeStmt = external.$client.prepare("SELECT 1");
      const stmtProto = Object.getPrototypeOf(probeStmt) as {
        get: (...args: unknown[]) => unknown;
        all: (...args: unknown[]) => unknown;
      };
      let configOrCheckoutReads = 0;
      const origGet = stmtProto.get;
      const origAll = stmtProto.all;
      vi.spyOn(stmtProto, "get").mockImplementation(function (this: { source?: string }, ...args: unknown[]) {
        if (this.source !== undefined && (this.source.includes("rule_attachments") || this.source.includes("FROM checkouts"))) {
          configOrCheckoutReads += 1;
        }
        return origGet.apply(this, args);
      });
      vi.spyOn(stmtProto, "all").mockImplementation(function (this: { source?: string }, ...args: unknown[]) {
        if (this.source !== undefined && (this.source.includes("rule_attachments") || this.source.includes("FROM checkouts"))) {
          configOrCheckoutReads += 1;
        }
        return origAll.apply(this, args);
      });
      for (let i = 0; i < 5; i += 1) {
        await catalogs.withinSignatureScope(async () => {
          expect(catalogs.refreshAll([workspace]).get(workspace)).toBe("ok");
          expect(catalog.refresh()).toBe(false);
        });
      }
      // At most 2 reads: the single #ruleState() digest check after the external events insert (0 on the next 4 passes,
      // and 0 ruleConfigurationSignature or CheckoutsReader queries).
      expect(configOrCheckoutReads).toBeLessThanOrEqual(2);
      const afterFirstBatch = configOrCheckoutReads;
      for (let i = 0; i < 5; i += 1) {
        await catalogs.withinSignatureScope(async () => {
          expect(catalogs.refreshAll([workspace]).get(workspace)).toBe("ok");
          expect(catalog.refresh()).toBe(false);
        });
      }
      expect(configOrCheckoutReads).toBe(afterFirstBatch);
      vi.restoreAllMocks();

      // Second-writer edit to .rerail/rules/no-debugger.json must invalidate immediately.
      writeFileSync(ruleFile, JSON.stringify({ ...NO_DEBUGGER_RULE, revision: 2 }, null, 2));
      await catalogs.withinSignatureScope(async () => {
        expect(catalog.refresh()).toBe(true);
      });

      // External DB stop must invalidate immediately.
      setRepositoryStarted(external, repositoryKey, false);
      await catalogs.withinSignatureScope(async () => {
        expect(catalogs.refreshAll([workspace]).get(workspace)).toBe("stopped");
        expect(catalog.refresh()).toBe(true);
      });
    } finally {
      catalogs.close();
      external.$client.close();
    }
  });
});
