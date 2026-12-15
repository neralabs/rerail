import Database from "better-sqlite3";
import { afterEach, expect, it, vi } from "vitest";
import { defaultRerailDatabasePath } from "../../../src/engine/index.js";
import { flushRecordWrites, openRecordWriter } from "../../../src/engine/storage/record-writes.js";
import { temporaryDirectories } from "../../support/hook-events.js";
import { closeNativeTestDaemons, startNativeTestDaemon } from "../../support/native-daemon.js";

const directory = temporaryDirectories("rerail-damaged-write-");
afterEach(closeNativeTestDaemons);

it("reports damage from a record write after its caller returned", async () => {
  const root = await directory({ started: false });
  const daemon = await startNativeTestDaemon(root);
  const databasePath = defaultRerailDatabasePath();
  const holder = new Database(databasePath);
  const writer = openRecordWriter(databasePath);
  const stderr = vi.spyOn(process.stderr, "write").mockReturnValue(true);
  try {
    holder.exec("BEGIN IMMEDIATE");
    writer.write(() => { throw new Database.SqliteError("database disk image is malformed", "SQLITE_CORRUPT"); });
    holder.exec("ROLLBACK");
    flushRecordWrites(databasePath);
    expect(stderr.mock.calls.map(([chunk]) => String(chunk)).join("")).toBe(`rerail: SQLite reported damage in ${databasePath}: database disk image is malformed\n`);
    expect(daemon.health().database).toEqual({ path: databasePath, exists: true, damageObserved: true });
  } finally {
    stderr.mockRestore();
    holder.close();
    writer.close();
  }
});
