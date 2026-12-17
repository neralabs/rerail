import { mkdirSync } from "node:fs";
import { join } from "node:path";
import Database from "better-sqlite3";
import { afterEach, describe, expect, it, vi } from "vitest";
import { openRerailDatabase, recordCheckout } from "../../../src/engine/index.js";
import { setRepositoryStarted } from "../../../src/runtime/index.js";
import { RepositoryStartWatch } from "../../../src/runtime/repository-start.js";
import { temporaryDirectories } from "../../support/hook-events.js";

const temporaryDirectory = temporaryDirectories("rerail-daemon-hotpath-caches-");

afterEach(() => {
  vi.restoreAllMocks();
});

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
});
