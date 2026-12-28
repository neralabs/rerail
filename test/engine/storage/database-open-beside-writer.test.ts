import { createHash } from "node:crypto";
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { mkdtemp } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import Database from "better-sqlite3";
import { afterEach, describe, expect, it, vi } from "vitest";
import { DatabaseUpgradeWaitError, UNNAMED_SCHEMA_STATEMENTS, openRerailDatabase } from "../../../src/engine/storage/database.js";
import { schemaUpgradeFile } from "../../../src/engine/storage/schema-upgrade.js";
import { RERAIL_MIGRATIONS, addColumn, type Migration } from "../../../src/engine/storage/migrations.js";
import { EVENT_KIND_INDEX_GENERATION } from "../../../src/engine/storage/schema.js";
import { RERAIL_SCHEMA_STATEMENTS } from "../../../src/engine/storage/schema-sql.generated.js";
import { removeFolder } from "../../support/platform/remove-folder.js";

const folders: string[] = [];
const closers: Array<() => void> = [];

afterEach(async () => {
  vi.restoreAllMocks();
  for (const close of closers.splice(0).reverse()) close();
  await Promise.all(folders.splice(0).map(folder => removeFolder(folder)));
});

/** The path of a database file not made yet, in a folder of its own. */
async function newPath(): Promise<string> {
  const folder = await mkdtemp(join(tmpdir(), "rerail-open-beside-writer-"));
  folders.push(folder);
  return join(folder, "rerail.sqlite");
}

/** A file in this build's shape, made by a writable open. */
async function currentFile(): Promise<string> {
  const path = await newPath();
  openRerailDatabase(path).$client.close();
  return path;
}

/** Another connection holding the write lock (`BEGIN IMMEDIATE`), as `rerail scrub`'s VACUUM or `rerail reset` does. */
function holdWriteLock(path: string): Database.Database {
  const holder = new Database(path);
  closers.push(() => holder.close());
  holder.exec("BEGIN IMMEDIATE");
  return holder;
}

/** A step this build's file has not run, adding `rule_settings.note`, counting its runs. */
function noteStep(runs: { count: number }): Migration {
  return {
    id: "add-rule-settings-note",
    up(database) {
      runs.count += 1;
      addColumn(database, "rule_settings", "note", "text");
    },
  };
}

function opened(path: string, migrations?: readonly Migration[]): Database.Database {
  const client = openRerailDatabase(path, migrations === undefined ? {} : { migrations }).$client;
  closers.push(() => client.close());
  return client;
}

/**
 * Makes this process's next `BEGIN IMMEDIATE` first open `path` writable on a connection of its own, so that open
 * runs and commits between the first opener's read of the file and its lock. Reads whether it ran.
 */
function openAgainBeforeTheLock(path: string, migrations?: readonly Migration[]): () => boolean {
  const prepare = Database.prototype.prepare;
  let other = false;
  vi.spyOn(Database.prototype, "prepare").mockImplementation(function (this: Database.Database, source: string) {
    if (source === "BEGIN IMMEDIATE" && !other) {
      other = true;
      opened(path, migrations);
    }
    return prepare.call(this, source);
  });
  return () => other;
}

function thrown(act: () => unknown): unknown {
  try {
    act();
  } catch (error) {
    return error;
  }
  return undefined;
}

function hasNote(path: string): boolean {
  const reader = new Database(path, { readonly: true });
  try {
    return (reader.prepare("SELECT name FROM pragma_table_info('rule_settings')").pluck().all() as string[]).includes("note");
  } finally {
    reader.close();
  }
}

describe("a writable open while another connection holds the database's write lock", () => {
  // Before, every writable open took the lock to run the schema's 73 statements, so this one waited 5 s and failed
  // with "database is locked".
  it("opens a file already in this build's shape without waiting, with a writer's settings", async () => {
    const path = await currentFile();
    holdWriteLock(path);

    const client = opened(path);

    expect({
      journal: client.pragma("journal_mode", { simple: true }),
      synchronous: client.pragma("synchronous", { simple: true }),
      foreignKeys: client.pragma("foreign_keys", { simple: true }),
      secureDelete: client.pragma("secure_delete", { simple: true }),
      repositories: client.prepare("SELECT count(*) FROM repositories").pluck().get(),
    }).toEqual({ journal: "wal", synchronous: 1, foreignKeys: 1, secureDelete: 1, repositories: 0 });
  });

  // A statement the shape check cannot name makes every writable open take the lock and run the DDL, so the case above
  // would wait 5 s and fail; this one names the statement.
  it("names every statement of this build's DDL, so a file in its shape needs no lock", () => {
    expect(UNNAMED_SCHEMA_STATEMENTS).toEqual([]);
  });

  it("still waits for the lock to run a step the file has not run, and runs it once the lock is given back", async () => {
    const path = await currentFile();
    const holder = holdWriteLock(path);
    const runs = { count: 0 };

    // After the 5 s wait: a readable message, not SQLite's bare busy error, which is kept as the cause (#1393).
    const error = thrown(() => opened(path, [...RERAIL_MIGRATIONS, noteStep(runs)]));
    expect(error).toBeInstanceOf(DatabaseUpgradeWaitError);
    expect(error).toMatchObject({
      message: "The database is locked by another process. Try again once it's done.",
      cause: { cause: { code: "SQLITE_BUSY" } },
    });
    expect({ runs: runs.count, note: hasNote(path) }).toEqual({ runs: 0, note: false });

    holder.exec("COMMIT");
    opened(path, [...RERAIL_MIGRATIONS, noteStep(runs)]);
    expect({ runs: runs.count, note: hasNote(path) }).toEqual({ runs: 1, note: true });
  }, 30_000);
});

describe("the event kind index across builds", () => {
  const index = "events_session_kind_sequence";
  const definition = (client: Database.Database) => client.prepare<[], { sql: string }>(`SELECT sql FROM sqlite_master WHERE name = '${index}'`).get()!.sql;

  it.each(["newer", "reformatted"])("keeps a %s event kind index without waiting for a writer", async change => {
    const path = await currentFile();
    const client = opened(path);
    const changed = change === "newer"
      ? `CREATE INDEX ${index} ON events(session_id, kind, sequence) WHERE /* event-kind-index:10 */ kind IN ('rule-coverage', 'call')`
      : definition(client).replace(" WHERE ", " WHERE   ");
    expect(changed).not.toBe(definition(client));
    client.exec(`DROP INDEX ${index}; ${changed}`);
    holdWriteLock(path);
    expect(definition(opened(path))).toBe(changed);
  });

  it("rebuilds the event kind index once when two openers find an older list", async () => {
    const path = await currentFile();
    const client = opened(path);
    const current = definition(client);
    client.exec(`DROP INDEX ${index}; CREATE INDEX ${index} ON events(session_id, kind, sequence) WHERE kind IN ('events-lost')`);
    const version = Number(client.pragma("schema_version", { simple: true }));
    const other = openAgainBeforeTheLock(path);
    const writer = opened(path);
    expect(other()).toBe(true);
    expect(definition(writer)).toBe(current);
    // SQLite advances the schema version once for DROP and once for CREATE.
    expect(writer.pragma("schema_version", { simple: true })).toBe(version + 2);
  });

  it("gives a changed event kind index a new generation", () => {
    // An upgraded file keeps the index its generation made: columns, condition and kind list, in the same order.
    const fingerprints: Record<number, string> = {
      1: "ac19fe0ac61d4586ffaf611a9d972f42a30ecfede7d84e1533214fab1df90f6e",
    };
    const statement = RERAIL_SCHEMA_STATEMENTS.find(text => text.includes(`\`${index}\``)) ?? "";
    expect(createHash("sha256").update(statement).digest("hex")).toBe(fingerprints[EVENT_KIND_INDEX_GENERATION]);
  });
});

describe("two openers that both find a step due", () => {
  // The first finds the step pending without the lock; the second opens, runs the step and commits before the first
  // takes the lock. The first reads the file again under the lock and runs nothing.
  it("run the step once between them", async () => {
    const path = await currentFile();
    const runs = { count: 0 };
    const migrations = [...RERAIL_MIGRATIONS, noteStep(runs)];
    const other = openAgainBeforeTheLock(path, migrations);

    opened(path, migrations);

    expect({ other: other(), runs: runs.count, note: hasNote(path) }).toEqual({ other: true, runs: 1, note: true });
  });
});

describe("two openers that both find the file new", () => {
  // Both read stamp 0 before either takes the lock. The first to take it makes the file and records every step; the
  // other must read the stamp again under the lock, or it records every step again and fails on the key.
  it("both open it and record each step once", async () => {
    const path = await newPath();
    const other = openAgainBeforeTheLock(path);

    opened(path);

    const reader = new Database(path, { readonly: true });
    closers.push(() => reader.close());
    expect({
      other: other(),
      ids: reader.prepare("SELECT id FROM schema_migrations ORDER BY rowid").pluck().all(),
    }).toEqual({ other: true, ids: RERAIL_MIGRATIONS.map(migration => migration.id) });
  });
});

/** Records an upgrade of the file at `path` as another process's, `pid`, begun `agoMs` ago. */
function recordUpgradeOf(path: string, pid: number, agoMs: number): void {
  writeFileSync(schemaUpgradeFile(path), JSON.stringify({ pid, since: Date.now() - agoMs, what: "this Rerail's schema steps (audit-attribution)" }));
}

/** A step this build's file has not run that reads what the upgrade record says while it runs, then fails or not. */
function readingStep(seen: { record?: unknown }, fails = false): Migration {
  return {
    id: "read-the-upgrade-record",
    up(database) {
      seen.record = JSON.parse(readFileSync(schemaUpgradeFile(database.$client.name), "utf8"));
      if (fails) throw new Error("this step fails");
    },
  };
}

describe("an open that needs a step while another process upgrades the file (#1391, #1393)", () => {
  // A running process that stands in for the upgrading daemon.
  const upgrader = process.ppid;

  // It still waits first: a stale record can name a reused pid.
  it("fails once its 5 s wait for the lock is over, naming the process and how long it has upgraded", async () => {
    const path = await currentFile();
    holdWriteLock(path);
    const recorded = Date.now();
    recordUpgradeOf(path, upgrader, 60_000);
    const runs = { count: 0 };

    const began = performance.now();
    const error = thrown(() => opened(path, [...RERAIL_MIGRATIONS, noteStep(runs)]));
    const waited = Math.ceil((Date.now() - recorded) / 1_000);

    expect(performance.now() - began).toBeGreaterThanOrEqual(4_500);
    expect(error).toBeInstanceOf(DatabaseUpgradeWaitError);
    // The record is read after the wait: the minute it had, the 5 s, and however long a busy runner's open took.
    const seconds = Number(/, 1 min (\d+) s so far\)/u.exec((error as Error).message)?.[1]);
    expect(seconds).toBeGreaterThanOrEqual(5);
    expect(seconds).toBeLessThanOrEqual(waited);
    expect((error as Error).message).toBe(
      `The database is being upgraded by another process (pid ${upgrader}, 1 min ${seconds} s so far). Try again once it's done.`,
    );
    expect(runs.count).toBe(0);
  }, 30_000);

  // `rerail status` opens read-only, which runs pending steps in a writable open first.
  it("fails the read-only open that would run the steps first the same way", async () => {
    const path = await currentFile();
    holdWriteLock(path);
    const recorded = Date.now();
    recordUpgradeOf(path, upgrader, 3_000);
    const runs = { count: 0 };

    const error = thrown(() => openRerailDatabase(path, { readonly: true, migrations: [...RERAIL_MIGRATIONS, noteStep(runs)] }));
    const waited = Math.ceil((Date.now() - recorded) / 1_000);

    expect(error).toBeInstanceOf(DatabaseUpgradeWaitError);
    expect(error).toMatchObject({ underway: { pid: upgrader } });
    // The 3 s it had, the 5 s wait, and however long a busy runner's open took.
    const seconds = Number(/, (\d+) s so far\)/u.exec((error as Error).message)?.[1]);
    expect(seconds).toBeGreaterThanOrEqual(8);
    expect(seconds).toBeLessThanOrEqual(3 + waited);
  }, 30_000);

  // A killed upgrader leaves its record behind, but the lock is free.
  it("runs the steps when the lock is free, whatever process the record left behind names", async () => {
    const path = await currentFile();
    recordUpgradeOf(path, upgrader, 60_000);
    const runs = { count: 0 };

    opened(path, [...RERAIL_MIGRATIONS, noteStep(runs)]);

    expect({ runs: runs.count, note: hasNote(path), record: existsSync(schemaUpgradeFile(path)) }).toEqual({ runs: 1, note: true, record: false });
  });
});

describe("an open that runs this build's steps", () => {
  it("records the upgrade while they run, says so on stderr first, and removes the record once they commit", async () => {
    const path = await currentFile();
    const stderr = vi.spyOn(process.stderr, "write").mockImplementation(() => true);
    const seen: { record?: unknown } = {};

    opened(path, [...RERAIL_MIGRATIONS, readingStep(seen)]);

    expect(seen.record).toEqual({ pid: process.pid, since: expect.any(Number), what: "this Rerail's schema steps (read-the-upgrade-record)" });
    expect(stderr).toHaveBeenCalledWith(
      "rerail: upgrading the database (read-the-upgrade-record); this can take minutes.\n",
    );
    expect(existsSync(schemaUpgradeFile(path))).toBe(false);
  });

  it("removes the record when a step fails, as the transaction rolls back", async () => {
    const path = await currentFile();
    vi.spyOn(process.stderr, "write").mockImplementation(() => true);
    const seen: { record?: unknown } = {};

    expect(thrown(() => opened(path, [...RERAIL_MIGRATIONS, readingStep(seen, true)]))).toMatchObject({ message: expect.stringContaining("this step fails") });

    expect({ ran: seen.record !== undefined, record: existsSync(schemaUpgradeFile(path)) }).toEqual({ ran: true, record: false });
  });

  it("neither says nor records anything on a file already in this build's shape", async () => {
    const path = await currentFile();
    const stderr = vi.spyOn(process.stderr, "write").mockImplementation(() => true);

    opened(path);

    expect({ said: stderr.mock.calls.length, record: existsSync(schemaUpgradeFile(path)) }).toEqual({ said: 0, record: false });
  });
});
