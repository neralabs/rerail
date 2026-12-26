import { accessSync, constants, existsSync, mkdirSync } from "node:fs";
import Database from "better-sqlite3";
import { openObservedSqlite } from "./damage/observed-sqlite.js";
import { basename, dirname } from "node:path";
import { sql } from "drizzle-orm";
import { drizzle, type BetterSQLite3Database } from "drizzle-orm/better-sqlite3";
import * as schema from "./schema.js";
import { RERAIL_BASELINE_SCHEMA_VERSION, RERAIL_MIGRATIONS, migrate, pendingMigrations, schemaVersionOf, type Migration } from "./migrations.js";
import { RERAIL_BASELINE_SCHEMA_STATEMENTS } from "./baseline-schema.js";
import { RERAIL_SCHEMA_STATEMENTS } from "./schema-sql.generated.js";
import { enableWal, isBusy } from "./sqlite-wal.js";
import { recordSchemaUpgrade, schemaUpgradeUnderway, type SchemaUpgrade } from "./schema-upgrade.js";
import { formatDuration } from "./duration.js";
import { defaultRerailDatabasePath, RERAIL_DATABASE_FILE } from "./rerail-home.js";
import { keepFilesPrivate, keepRerailHomeFilesPrivate, makeDatabaseFolder, type PrivateMachine } from "./private-files.js";
import { apartFromLockWaits } from "./write-lock-wait.js";

export type RerailDatabase = BetterSQLite3Database<typeof schema> & { readonly $client: Database.Database };

export interface OpenRerailDatabaseOptions {
  /** Open an existing database without write access; the schema version is checked but the schema is not applied. */
  readonly?: boolean;
  /** The migration steps a writable open runs: this build's (`RERAIL_MIGRATIONS`) unless a test passes its own. */
  migrations?: readonly Migration[];
  /** The system a writable open makes or keeps the folder holding the file private on (`makeDatabaseFolder`); tests pass their own. */
  machine?: PrivateMachine;
}

export { defaultRerailDatabasePath, RERAIL_DATABASE_FILE };

/**
 * How long a statement on a Rerail connection waits for another connection's write lock before it fails with
 * `SQLITE_BUSY` (`PRAGMA busy_timeout`, on every connection): so a write is not lost because another Rerail process
 * holds the lock for a moment. A record write waits in memory instead, its thread waiting no longer than this from
 * when it was asked (`record-writes.ts`).
 */
export const BUSY_TIMEOUT_MS = 5_000;

/**
 * A connection that has changed nothing on disk yet; a writable one creates the directory and an absent file. A
 * writable open of a file this process cannot write throws before anything else touches it: SQLite would quietly open
 * it read-only, and the writer would then change its mode before failing.
 */
function connectSqlite(path: string, readonly: boolean): RerailDatabase {
  if (!readonly && path !== ":memory:") {
    mkdirSync(dirname(path), { recursive: true, mode: 0o700 });
    // The folder too: SQLite writes its journal and WAL beside the file.
    for (const target of existsSync(path) ? [path, dirname(path)] : []) accessSync(target, constants.W_OK);
  }
  const client = openObservedSqlite(path, { readonly });
  try {
    const database = drizzle(client, { schema });
    client.pragma(`busy_timeout = ${String(BUSY_TIMEOUT_MS)}`);
    return database;
  } catch (error) {
    client.close();
    throw error;
  }
}

/** `synchronous` for every writer this process opens: NORMAL, or FULL once {@link commitEveryWriteDurably} ran. */
let writerSynchronous: "NORMAL" | "FULL" = "NORMAL";

/**
 * Makes every commit of every writer this process opens from then on wait for the disk, as {@link commitDurably} makes
 * one: for the `rerail` command, which runs no hook and no daemon, so each write it makes is a change a person asked for
 * (a rule added or turned off, a setting, a repository started or stopped, history reset) and is on the disk
 * before the command says it is made.
 */
export function commitEveryWriteDurably(): void {
  writerSynchronous = "FULL";
}

/**
 * What a writer owns: the WAL and the connection's integrity settings. Its caller has first taken any group or other
 * access from the file and every file named after it (WAL, journal, pre-update copies) (`keepFilesPrivate`); SQLite
 * gives a WAL it creates the database file's mode. `secure_delete` zeroes what a delete frees (cells and pages), so
 * deleted history does not linger in free space; it costs writes only on deletes.
 *
 * `synchronous = NORMAL`: a commit appends to the WAL and returns without waiting for the disk; the WAL reaches the disk
 * when a checkpoint copies it into the file, when the daemon syncs it (`startHistorySync`, about every 5 s while commits
 * wait), or when the operating system writes it back. What it keeps: the file is never damaged, each transaction is
 * kept whole or not at all, and the commits kept are the earliest ones (WAL frames carry a running checksum, so recovery
 * keeps a prefix of them, in order); when only Rerail's own process ends (killed, out of memory, crashed), nothing
 * committed is lost. What it does not keep: after a power cut or an operating system crash, the commits the log held
 * unsynced (about the last 5 s of history, more while the disk stalls a sync). `FULL` kept those too by waiting for the
 * disk at every commit, up to a second at a time while another program kept the disk busy, inside the hook that wrote.
 * What the next start and the session's next open repair of such a loss: `endSessionsOfEndedOwners`,
 * `keepEventNumbersPastRemotes` and the session's `lostEvents`; they record the loss, and nothing brings back what it
 * took. A change of rule configuration or of a setting is a person's decision, which must not roll back once Rerail
 * said it was made, so it waits for the disk where no hook waits: the `rerail` command's writers commit with `FULL`
 * ({@link commitEveryWriteDurably}), and the daemon's API answers a change only once the log is synced
 * (`invokeOperation`, `syncHistoryLog`). `docs/reference.md` (Rerail database) says the same, and a test holds the two
 * together.
 */
function prepareWriter(database: RerailDatabase, path: string, journalMode: "wal" | "delete" = "wal"): void {
  if (path !== ":memory:") {
    if (journalMode === "delete") database.run(sql`PRAGMA journal_mode = DELETE`);
    else enableWal(() => database.run(sql`PRAGMA journal_mode = WAL`));
  }
  database.run(sql`PRAGMA foreign_keys = ON`);
  database.run(sql.raw(`PRAGMA synchronous = ${writerSynchronous}`));
  database.run(sql`PRAGMA secure_delete = ON`);
}

/**
 * Runs `write` in one transaction of `client` whose commit waits for the disk (`synchronous = FULL` for it alone), and
 * gives the connection back its own setting however `write` ends: for the rare commit a power cut must not take, on a
 * connection whose other commits do not wait. A FULL commit in WAL mode also syncs every frame the log holds before it.
 * Call it outside a transaction: inside one, `write` would commit with the open transaction, which does not wait for
 * the disk, and SQLite refuses to change `synchronous` there, so it throws before `write` runs.
 */
export function commitDurably<T>(client: Database.Database, write: () => T): T {
  if (client.inTransaction) throw new Error("commitDurably must be called outside a transaction: inside one, its commit would not wait for the disk");
  const own = client.pragma("synchronous", { simple: true }) as number;
  client.pragma("synchronous = FULL");
  try {
    return client.transaction(write)();
  } finally {
    client.pragma(`synchronous = ${own}`);
  }
}

/** Open the Node-owned SQLite database without applying Rerail's project schema. */
export function openSqliteDatabase(path: string, options: OpenRerailDatabaseOptions & { journalMode?: "wal" | "delete" } = {}): RerailDatabase {
  const readonly = options.readonly === true;
  const database = connectSqlite(path, readonly);
  try {
    if (!readonly) {
      if (path !== ":memory:") keepFilesPrivate(dirname(path), [basename(path)]);
      prepareWriter(database, path, options.journalMode);
    }
    return database;
  } catch (error) {
    database.$client.close();
    throw error;
  }
}

/**
 * Runs `work` with the busy wait of `database`'s open connection off: a write fails at once (SQLITE_BUSY) while another
 * connection holds the write lock, where it would wait for the lock up to `busy_timeout` on the thread. The wait is put
 * back after.
 */
export function withoutBusyWait<Result>(database: RerailDatabase, work: () => Result): Result {
  const busyTimeout = Number(database.$client.pragma("busy_timeout", { simple: true }));
  database.$client.pragma("busy_timeout = 0");
  try {
    return work();
  } finally {
    database.$client.pragma(`busy_timeout = ${busyTimeout}`);
  }
}

/**
 * Throws SQLite's `SQLITE_BUSY` at once while another connection holds the write lock of the database at `path`, where
 * a write would wait for it up to `busy_timeout` (5 s) on the caller's thread; takes and gives back the lock otherwise.
 * For work that can wait for the lock without holding the thread: the daemon's reopen of a quiet session for a scan.
 * The take never meets a lock wait of this thread taking the lock to learn it is free (`apartFromLockWaits`).
 */
export function failWhileWriteLocked(path: string): void {
  const database = openSqliteDatabase(path);
  try {
    database.$client.pragma("busy_timeout = 0");
    apartFromLockWaits(path, () => {
      database.$client.exec("BEGIN IMMEDIATE");
      database.$client.exec("ROLLBACK");
    });
  } finally {
    database.$client.close();
  }
}

/** What a file on disk records about its schema. */
interface SchemaStamp {
  /** Whether the file holds any table; a file without one is new while it carries no stamp either. */
  readonly empty: boolean;
  /** `PRAGMA user_version`: the file's compatibility floor (`migrations.ts`), 0 when no Rerail stamped it. */
  readonly version: number;
  /** For a file stamped 1: whether it holds exactly the baseline's shape without `schema_migrations` (0.1.0-next.1). */
  readonly adoptable: boolean;
}

/** Every schema entry of `client`'s database as SQLite records it (type, name, table, CREATE statement), in order. */
function schemaEntries(client: Database.Database): string[] {
  return client.prepare("SELECT type || ' ' || name || ' ' || tbl_name || ' ' || ifnull(sql, '') FROM sqlite_master "
    + "WHERE name NOT LIKE 'sqlite_%' ORDER BY type, name").pluck().all() as string[];
}

let baselineWithoutRecord: readonly string[] | undefined;

/** The baseline's schema entries without `schema_migrations`: the shape 0.1.0-next.1 (main before the path) wrote. */
function stampOneShape(): readonly string[] {
  if (baselineWithoutRecord !== undefined) return baselineWithoutRecord;
  const memory = new Database(":memory:");
  try {
    for (const statement of RERAIL_BASELINE_SCHEMA_STATEMENTS) memory.exec(statement);
    baselineWithoutRecord = schemaEntries(memory).filter(entry => !/^\S+ \S+ schema_migrations /u.test(entry));
  } finally {
    memory.close();
  }
  return baselineWithoutRecord;
}

/**
 * The file's stamp, read as one snapshot: another opener adopting a file stamped 1 between reading its stamp and
 * reading its schema would otherwise make an adoptable file look like one in an unknown shape.
 */
function schemaStamp(database: RerailDatabase): SchemaStamp {
  return database.$client.transaction(() => {
    const tables = database.all<{ name: string }>(sql`SELECT name FROM sqlite_master WHERE type = 'table'`);
    const version = database.all<{ user_version: number }>(sql`PRAGMA user_version`)[0]?.user_version ?? 0;
    const adoptable = version === 1 && JSON.stringify(schemaEntries(database.$client)) === JSON.stringify(stampOneShape());
    return { empty: tables.length === 0, version, adoptable };
  })();
}

/** The refusal for a file that holds something other than a Rerail database this build can read. */
function unreadableDatabase(path: string, recorded: string, supported: number): string {
  return `${path} is not a database this build can open (${recorded}; this build reads schema v${supported}). `
    + "Move the file aside to start fresh.";
}

/** SQLite's "file is not a database", raised directly or as the cause of Drizzle's query error. */
function notADatabase(error: unknown): boolean {
  const notSqlite = (value: unknown): boolean => value instanceof Database.SqliteError && value.code === "SQLITE_NOTADB";
  return notSqlite(error) || (error instanceof Error && notSqlite(error.cause));
}

/** An error that says this process may not write the file or its folder. */
function cannotWrite(error: unknown): boolean {
  const code = (error as { code?: unknown } | undefined)?.code;
  return typeof code === "string" && (["EACCES", "EPERM", "EROFS"].includes(code) || code.startsWith("SQLITE_READONLY"));
}

/**
 * Why a build reading schemas up to `supported` cannot open a file stamped `stamp`, or undefined when it can: a
 * file stamped by a newer Rerail, a file that is not new and carries no Rerail stamp (a `user_version` below 1),
 * or a file from before the migration baseline other than one in 0.1.0-next.1's shape, which a writer adopts. Only
 * a file with neither a table nor a stamp is new; a stamped file is judged by its stamp even when it holds no table.
 */
function schemaRefusal(path: string, stamp: SchemaStamp, supported: number): string | undefined {
  if (stamp.version > supported) {
    return `${path} was written by a newer Rerail (schema v${stamp.version}); this Rerail supports schema v${supported}. `
      + "Update Rerail to open it, or move the file aside to start fresh.";
  }
  if (stamp.version === 0 && stamp.empty) return undefined;
  if (stamp.version < 1) return unreadableDatabase(path, "no Rerail schema version", supported);
  if (stamp.version === 1 && !stamp.adoptable) {
    return unreadableDatabase(path, "schema v1 in a shape this build does not know, such as 0.1.0-next.0's", supported);
  }
  if (stamp.version === 2) {
    return unreadableDatabase(path, "schema v2, from a development build before the migration baseline", supported);
  }
  return undefined;
}

/** The file's stamp, which throws {@link schemaRefusal}'s refusal for a file this build cannot open. */
function checkedStamp(database: RerailDatabase, path: string, supported: number): SchemaStamp {
  const stamp = schemaStamp(database);
  const refusal = schemaRefusal(path, stamp, supported);
  if (refusal !== undefined) throw new Error(refusal);
  return stamp;
}

/**
 * Open the Rerail database, creating the directory, file, and schema as needed.
 * Writers own the file mode (0600) and directory mode (0700) they create. A writable open keeps the Rerail home private
 * as a daemon start does (`makeRerailHome`), so every command that writes the home with no daemon running tightens a
 * home a person made with `mkdir`: the folder before it connects, with its ACL on Windows when the open made it, and
 * the private files once the file's stamp is checked. A folder `--database <file>` names keeps its own mode unless the
 * open makes it, since others may share it, and Rerail's own files in it are kept private all the same
 * (`makeDatabaseFolder`).
 *
 * `PRAGMA user_version` holds the file's compatibility floor. A file stamped by a newer Rerail, a file with
 * tables or a stamp no Rerail wrote, a file from before the migration baseline, and a file that is not SQLite at
 * all are refused, writable or read-only, and left untouched: a writable open checks the stamp before it sets
 * the file mode or switches the journal to WAL. Otherwise a writable open runs the migration steps the file has
 * not run and the current DDL, which is idempotent, and stamps the floor they reach (`migrations.ts`), under the
 * write lock; a file already in this build's shape it only reads, taking no lock.
 *
 * A read-only open never writes its own connection. Its readers query this build's shape, so when an existing file
 * is in 0.1.0-next.1's shape (stamped 1), or still lacks steps that keep the floor (columns and tables older builds
 * read correctly, the upgrade a new version makes when it first runs), a writable open adopts it or runs them first.
 * A reader that cannot write the file (permissions) is refused with the reason, since this build's readers would fail
 * on the shape it has; any other failure of that open is the open's own. A step that raises the floor waits for this
 * version's writer, since an older Rerail still running would misread the file after it, so a read-only open of a
 * file with one pending is refused, telling the person to run a Rerail command first. A read-only open of a file
 * whose creator has not committed the schema yet sees no table at all.
 */
export function openRerailDatabase(path: string, options: OpenRerailDatabaseOptions = {}): RerailDatabase {
  const readonly = options.readonly === true;
  const migrations = options.migrations ?? RERAIL_MIGRATIONS;
  const supported = schemaVersionOf(migrations);
  if (!readonly) {
    makeDatabaseFolder(dirname(path), options.machine);
    return openChecked(path, false, migrations, supported);
  }
  const database = openChecked(path, true, migrations, supported);
  let upgrade: string | undefined;
  try {
    upgrade = upgradeBeforeReading(path, database, migrations);
  } finally {
    if (upgrade !== undefined) database.$client.close();
  }
  if (upgrade === undefined) return database;
  makeDatabaseFolder(dirname(path), options.machine);
  try {
    openChecked(path, false, migrations, supported).$client.close();
  } catch (error) {
    refuseReader(path, upgrade, error);
  }
  return openChecked(path, true, migrations, supported);
}

/**
 * Throws for a reader's open whose writable open, run first to give the file `upgrade`, failed with `error`: that error,
 * or, when this process cannot write the file, one that says so and what to do.
 */
function refuseReader(path: string, upgrade: string, error: unknown): never {
  if (!cannotWrite(error)) throw error;
  throw new Error(
    `${path} needs ${upgrade} before it can be read, and this process cannot write it: `
      + `${error instanceof Error ? error.message : String(error)}. Run a rerail command as the file's owner, `
      + "or make it writable for this user.",
    { cause: error },
  );
}

/**
 * A read-only open that never changes the file: where `openRerailDatabase({ readonly: true })` would run this build's
 * schema steps first (a writable open), this refuses, saying so. For commands that only read the person's database
 * from another build or process (`rerail scan`), so a checkout build never migrates the installed Rerail's file. A
 * file newer than this build reads, or one this build cannot read at all, is refused as any open refuses it.
 */
export function openRerailDatabaseAsIs(path: string): RerailDatabase {
  const migrations = RERAIL_MIGRATIONS;
  const database = openChecked(path, true, migrations, schemaVersionOf(migrations));
  const upgrade = upgradeBeforeReading(path, database, migrations);
  if (upgrade === undefined) return database;
  database.$client.close();
  throw new Error(
    `${path} needs ${upgrade} before this Rerail can read it, and this command never changes it. Run it with the Rerail `
      + "this computer runs (rerail), or start Rerail first (rerail daemon start), which upgrades it.",
  );
}

/**
 * What a writable open must do before this build reads the file a read-only `database` holds, or undefined when it
 * reads the file as it is. Throws, closing `database`, for a pending step that raises the floor.
 */
function upgradeBeforeReading(path: string, database: RerailDatabase, migrations: readonly Migration[]): string | undefined {
  try {
    const stamp = schemaStamp(database);
    if (stamp.version < RERAIL_BASELINE_SCHEMA_VERSION && stamp.version !== 1) return undefined;
    const change = shapeChange(database, stamp.version, migrations);
    if (change !== undefined && change.raising.length > 0) {
      throw new Error(
        `${path} needs this Rerail's schema steps (${change.ids}) before it can be read, and ${change.raising.join(", ")} raise its `
          + "schema floor, which a read-only open does not do. Start Rerail first (rerail daemon start), which runs them.",
      );
    }
    return change?.what;
  } catch (error) {
    database.$client.close();
    throw error;
  }
}

/** What a writer changes in a file before this build reads it: in a person's words, and the pending steps by id. */
interface ShapeChange {
  readonly what: string;
  readonly ids: string;
  /** The pending steps that raise the file's floor. */
  readonly raising: readonly string[];
}

/**
 * What a writer of this build must change in the file `database` holds, stamped `version` and past the refusals, or
 * undefined when the file has this build's shape: every step recorded, and every table, index and trigger of the DDL.
 */
function shapeChange(database: RerailDatabase, version: number, migrations: readonly Migration[]): ShapeChange | undefined {
  if (version === 0) return { what: "this Rerail's schema", ids: "", raising: [] };
  // A file stamped 1 passes the checks only when adoptable; it has run no step.
  const pending = pendingMigrations(database, migrations);
  const ids = pending.map(migration => migration.id).join(", ");
  const raising = pending.filter(migration => migration.floor !== undefined).map(migration => migration.id);
  if (version === 1) return { what: "adopting at the migration baseline", ids, raising };
  if (pending.length > 0) return { what: `this Rerail's schema steps (${ids})`, ids, raising };
  // A table or index the DDL alone adds (no step needed) is also this build's shape.
  const missing = missingSchemaObjects(database);
  return missing.length === 0 ? undefined : { what: `this Rerail's tables and indexes (${missing.join(", ")})`, ids, raising };
}

const SCHEMA_OBJECT_NAME = /^CREATE (?:UNIQUE )?(?:TABLE|INDEX|TRIGGER) IF NOT EXISTS `([^`]+)`/u;

/** The tables, indexes and triggers this build's DDL creates, by name. */
const SCHEMA_OBJECTS = RERAIL_SCHEMA_STATEMENTS
  .map(statement => SCHEMA_OBJECT_NAME.exec(statement)?.[1])
  .filter(name => name !== undefined);

/**
 * The statements of this build's DDL that create no table, index or trigger {@link SCHEMA_OBJECTS} names (a view, a
 * seed row): the shape check cannot tell whether a file holds what they make, so while one is left every writable
 * open runs the DDL under the write lock.
 */
export const UNNAMED_SCHEMA_STATEMENTS: readonly string[] = RERAIL_SCHEMA_STATEMENTS.filter(statement => !SCHEMA_OBJECT_NAME.test(statement));

/**
 * Builds sharing a database must not take turns replacing this index. Keep its name for builds that check only
 * names. An unmarked index predates the partial index. Replace only older generations, never a different rendering.
 */
const EVENT_KIND_INDEX = "events_session_kind_sequence";
const TAG_AT = sql`instr(sql, ${schema.EVENT_KIND_INDEX_TAG})`;
const STALE_EVENT_KIND_INDEX = sql`type = 'index' AND name = ${EVENT_KIND_INDEX} AND (
  ${TAG_AT} = 0 OR CAST(substr(sql, ${TAG_AT} + ${schema.EVENT_KIND_INDEX_TAG.length}) AS INTEGER) < ${schema.EVENT_KIND_INDEX_GENERATION}
)`;

/** A reader whose kind list differs can still read the rows through events_session_sequence. */
function missingSchemaObjects(database: RerailDatabase): string[] {
  const current = database.$client.readonly ? sql`` : sql`WHERE NOT (${STALE_EVENT_KIND_INDEX})`;
  const present = new Set(database.all<{ name: string }>(sql`SELECT name FROM sqlite_master ${current}`).map(row => row.name));
  return SCHEMA_OBJECTS.filter(name => !present.has(name));
}

/** Check again under the write lock. CREATE INDEX IF NOT EXISTS cannot replace an index with the same name. */
function dropStaleEventKindIndex(database: RerailDatabase): void {
  if (database.all(sql`SELECT 1 FROM sqlite_master WHERE ${STALE_EVENT_KIND_INDEX}`).length > 0) {
    database.run(sql`DROP INDEX ${sql.identifier(EVENT_KIND_INDEX)}`);
  }
}

function openChecked(path: string, readonly: boolean, migrations: readonly Migration[], supported: number): RerailDatabase {
  let database: RerailDatabase;
  try {
    database = connectSqlite(path, readonly);
  } catch (error) {
    throw notADatabase(error) ? new Error(unreadableDatabase(path, "not an SQLite database", supported)) : error;
  }
  try {
    if (!readonly) checkBeforeWriting(database, path, supported);
  } catch (error) {
    closeAndRethrow(database, path, error, supported);
  }
  try {
    applySchema(database, path, readonly ? undefined : migrations, supported);
  } catch (error) {
    if (!readonly) rollbackQuietly(database);
    closeAndRethrow(database, path, error, supported);
  }
  return database;
}

/**
 * A writable open checks the stamp before it sets the file mode or switches the journal to WAL, and before it keeps
 * Rerail's own files in the file's folder private, the file among them: a file it refuses keeps its mode.
 */
function checkBeforeWriting(database: RerailDatabase, path: string, supported: number): void {
  // A plain read: the WAL switch cannot run inside a transaction, so the stamp is read again under the lock.
  const refusal = schemaRefusal(path, schemaStamp(database), supported);
  if (refusal !== undefined) throw new Error(refusal);
  if (path !== ":memory:") keepRerailHomeFilesPrivate(dirname(path), [basename(path)]);
  prepareWriter(database, path);
}

/**
 * Migration steps, DDL and stamp run under one write lock, so concurrent openers agree on the file's shape and a
 * step that fails leaves the file as it was. A file already in this build's shape, read with its stamp as one
 * snapshot, has nothing to change, so its open takes no lock and never waits behind another process's write; one that
 * needs a change is read again under the lock, where another opener may have made it first. A statement the check
 * cannot name ({@link UNNAMED_SCHEMA_STATEMENTS}) counts as a change on every file. `migrations` is undefined for a
 * read-only open, which only checks.
 */
function applySchema(database: RerailDatabase, path: string, migrations: readonly Migration[] | undefined, supported: number): void {
  const change = database.$client.transaction(() => {
    const { version } = checkedStamp(database, path, supported);
    return migrations === undefined ? undefined : shapeChange(database, version, migrations);
  })();
  if (migrations === undefined || (change === undefined && UNNAMED_SCHEMA_STATEMENTS.length === 0)) return;
  beginUpgrade(database, path, change);
  const said = runSteps(database, path, migrations, checkedStamp(database, path, supported).version);
  // Said only now that the steps committed; a failed open said only that the upgrade began.
  for (const message of said) process.stderr.write(`${upgradeLine(database, message)}\n`);
}

/** The file can move after the upgrade. Name the database this process opened. */
function upgradeLine(database: RerailDatabase, message: string): string {
  return `rerail: ${database.$client.name}: ${message}`;
}

/** A hook can run the upgrade before any process whose error output the person sees. */
export function upgradeNoticeLines(database: RerailDatabase): string[] {
  return database.select().from(schema.upgradeNotices).orderBy(schema.upgradeNotices.id).all()
    .map(row => upgradeLine(database, row.message));
}

/**
 * Runs this build's steps and DDL on the file at `path`, stamped `version`, in the open's transaction, commits, and
 * returns the lines the steps said. The change is read again under the lock, since another opener may have made it.
 * An upgrade of an existing file is announced and recorded while it runs; a new file (stamp 0) is no upgrade.
 */
function runSteps(database: RerailDatabase, path: string, migrations: readonly Migration[], version: number): string[] {
  const upgrading = version === 0 ? undefined : shapeChange(database, version, migrations);
  const ended = upgrading === undefined ? () => undefined : announceUpgrade(path, upgrading);
  const said: (typeof schema.upgradeNotices.$inferInsert)[] = [];
  try {
    dropStaleEventKindIndex(database);
    const floor = migrate(database, { fresh: version === 0, floor: version, say: (message, source) => said.push({ message, ...source }) }, RERAIL_SCHEMA_STATEMENTS, migrations);
    // The DDL has created the table. Keep each omission in the same commit as the step that will not run again.
    for (const notice of said) database.insert(schema.upgradeNotices).values(notice).run();
    if (floor !== version) database.run(sql.raw(`PRAGMA user_version = ${floor}`));
    database.run(sql.raw("COMMIT"));
  } catch (error) {
    // Roll back before removing the record: on a large file that takes a while too.
    rollbackQuietly(database);
    throw error;
  } finally {
    ended();
  }
  return said.map(notice => notice.message);
}

/**
 * Takes the write lock to apply `change` to the file at `path`. A lock still held after `busy_timeout` throws
 * {@link DatabaseUpgradeWaitError} instead of SQLite's bare busy error. The upgrade record is read only after the wait:
 * a stale record can name a reused pid, and must not fail an open that a briefly held lock would have let through.
 */
function beginUpgrade(database: RerailDatabase, path: string, change: ShapeChange | undefined): void {
  try {
    database.run(sql.raw("BEGIN IMMEDIATE"));
  } catch (error) {
    if (change === undefined || !isBusy(error)) throw error;
    throw new DatabaseUpgradeWaitError(path, change.what, schemaUpgradeUnderway(path), { cause: error });
  }
}

/** Logs that this process upgrades the file at `path` (the daemon's stderr is daemon.log), naming the steps, and records it until the returned call. */
function announceUpgrade(path: string, change: ShapeChange): () => void {
  process.stderr.write(`rerail: upgrading the database (${change.ids === "" ? change.what : change.ids}); this can take minutes.\n`);
  return recordSchemaUpgrade(path, change.what);
}

/**
 * An open that needed a schema change but found the write lock held past its wait. `underway` is the other process's
 * upgrade record, when it has one.
 */
export class DatabaseUpgradeWaitError extends Error {
  override readonly name = "DatabaseUpgradeWaitError";
  readonly path: string;
  readonly underway: SchemaUpgrade | undefined;

  constructor(path: string, what: string, underway: SchemaUpgrade | undefined, options?: ErrorOptions) {
    super(upgradeWaitMessage(underway), options);
    this.path = path;
    this.underway = underway;
  }
}

/** What {@link DatabaseUpgradeWaitError} says. */
function upgradeWaitMessage(underway: SchemaUpgrade | undefined): string {
  if (underway === undefined) return "The database is locked by another process. Try again once it's done.";
  return `The database is being upgraded by another process (pid ${underway.pid}, `
    + `${formatDuration(Math.max(0, Date.now() - underway.since))} so far). Try again once it's done.`;
}

function rollbackQuietly(database: RerailDatabase): void {
  try {
    database.run(sql.raw("ROLLBACK"));
  } catch {
    // Already rolled back, or the connection failed before the transaction began.
  }
}

/** Closes the connection, then rethrows; a file that is not SQLite is reported as unreadable. */
function closeAndRethrow(database: RerailDatabase, path: string, error: unknown, supported: number): never {
  database.$client.close();
  throw notADatabase(error) ? new Error(unreadableDatabase(path, "not an SQLite database", supported)) : error;
}

/** A caller releases its use of the database with `close`, even when other callers share the connection. */
export interface DatabaseConnection {
  readonly database: RerailDatabase;
  close(): void;
}

export type OpenReader = (path: string) => DatabaseConnection;

function openReadonlyConnection(path: string): DatabaseConnection {
  const database = openRerailDatabase(path, { readonly: true });
  return { database, close: () => database.$client.close() };
}

/**
 * Viewers wait for the file to exist. The daemon borrows its writer's connection; standalone viewers open read-only.
 * With `borrowConnection` the connection is writable, so a reader using it must not call `recordedRuleFiles`,
 * `recordRepositoryRules` or `recordCheckoutRules`.
 */
export class LazyReadonlyRerailDatabase {
  readonly path: string;
  readonly #opener: OpenReader;
  #connection: DatabaseConnection | undefined;

  constructor(path: string, opener: OpenReader = openReadonlyConnection) {
    this.path = path;
    this.#opener = opener;
  }

  open(): RerailDatabase | undefined {
    if (this.#connection !== undefined) return this.#connection.database;
    if (!existsSync(this.path)) return undefined;
    this.#connection = this.#opener(this.path);
    return this.#connection.database;
  }

  close(): void {
    this.#connection?.close();
    this.#connection = undefined;
  }
}

/**
 * When Rerail was installed on this machine (epoch ms): the earliest of the database's own records. A database
 * created by this build records every migration step at creation, so `schema_migrations` dates it; a file that
 * predates that table records its steps at its first upgrade instead, so the first repository and checkout Rerail
 * recorded date it there. Reset never deletes these rows. Null when none exist yet.
 */
export function databaseInstalledAt(database: RerailDatabase): number | null {
  return database.all<{ installedAt: number | null }>(sql`
    SELECT min(at) AS installedAt FROM (
      SELECT min(${schema.schemaMigrations.appliedAt}) AS at FROM ${schema.schemaMigrations}
      UNION ALL SELECT min(${schema.repositories.createdAt}) FROM ${schema.repositories}
      UNION ALL SELECT min(${schema.checkouts.createdAt}) FROM ${schema.checkouts}
    )
  `)[0]?.installedAt ?? null;
}

export interface HistoryResetReport {
  /** Ended sessions removed together with all of their history. */
  sessions: number;
  /** Sessions that were still open (`ended_at IS NULL`): their rows and runtime ownership stay, their history goes. */
  openSessions: number;
}

/**
 * `rerail reset` for one repository id over its own connection; see {@link resetRepositoryHistoryIn}.
 */
export function resetRepositoryHistory(path: string, repositoryId: string): HistoryResetReport {
  const database = openRerailDatabase(path);
  try {
    return resetRepositoryHistoryIn(database, [repositoryId]);
  } finally {
    database.$client.close();
  }
}

/**
 * Delete the execution history recorded under `repositoryIds` (one repository's key, aliases and clone ids) in ONE
 * write transaction. Events, work links, steer feedback notes, audits, audit requests, and repository audits of those
 * sessions go; ended sessions go with them, with Merge Assist's record of the conflict notes each was handed.
 * Still-running sessions keep their row and runtime ownership claim so live processes carry on recording. Rules, other
 * repositories' history, audit settings, and presentation preferences are untouched. The file is never unlinked or
 * rebuilt, so every connection holding it open keeps working.
 */
export function resetRepositoryHistoryIn(database: RerailDatabase, repositoryIds: readonly string[]): HistoryResetReport {
  return database.transaction(() => {
    let sessions = 0;
    let openSessions = 0;
    for (const repositoryId of repositoryIds) {
      const counts = database.all<{ ended: number; open: number }>(sql`
        SELECT count(*) FILTER (WHERE ended_at IS NOT NULL) AS ended, count(*) FILTER (WHERE ended_at IS NULL) AS open
        FROM ${schema.sessions} WHERE ${schema.sessions.repositoryId} = ${repositoryId}
      `)[0]!;
      for (const table of schema.SESSION_HISTORY_TABLES) {
        database.run(sql`DELETE FROM ${table} WHERE ${table.sessionId} IN (${schema.sessionsOfRepository(repositoryId)})`);
      }
      // A note names its repository as well as any session, so one recorded where no session was steered goes too.
      database.run(sql`DELETE FROM ${schema.steerFeedback} WHERE ${schema.steerFeedback.repositoryId} = ${repositoryId}`);
      // So do the audits the repository owns, which name no session.
      database.run(sql`DELETE FROM ${schema.audits} WHERE ${schema.audits.sessionId} IS NULL AND ${schema.audits.repositoryId} = ${repositoryId}`);
      const ended = schema.sessionsOfRepository(repositoryId, { ended: true });
      database.run(sql`DELETE FROM ${schema.policySessionOwners} WHERE ${schema.policySessionOwners.sessionId} IN (${ended})`);
      // Merge Assist's record of the conflict notes each of those sessions was handed (`delivered:<session id>`).
      database.run(sql`DELETE FROM ${schema.mergeAssistState} WHERE ${schema.mergeAssistState.key} IN (SELECT 'delivered:' || session_id FROM (${ended}))`);
      database.run(sql`DELETE FROM ${schema.sessions} WHERE ${schema.sessions.sessionId} IN (${ended})`);
      sessions += counts.ended;
      openSessions += counts.open;
    }
    return { sessions, openSessions };
  }, { behavior: "immediate" });
}

/**
 * Rewrite the file so what deletes freed is gone from disk, not only from queries: checkpoint the WAL into the file and
 * empty it, `VACUUM` (same file, same inode, so connections holding it keep working), then checkpoint and empty the WAL
 * that `VACUUM` filled. False when another connection's read kept the WAL from being emptied: until it is, earlier
 * frames of the deleted rows may still be in `-wal`. Runs on `database`'s own connection, never a second descriptor.
 */
export function eraseFreedPages(database: RerailDatabase): boolean {
  const client = database.$client;
  client.pragma("wal_checkpoint(TRUNCATE)");
  client.exec("VACUUM");
  const [result] = client.pragma("wal_checkpoint(TRUNCATE)") as Array<{ busy: number }>;
  return result !== undefined && result.busy === 0;
}
