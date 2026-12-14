/**
 * Fast direct SQLite path for recording a one-shot hook's steer receipt without loading Drizzle,
 * migrations, or the full session store when the database is already openable at the current
 * schema baseline and the session row exists.
 *
 * In standalone one-shot hook processes where `better-sqlite3` has not been loaded into the
 * process, uses Node 24's built-in `node:sqlite` (`DatabaseSync`) to avoid ~15-20 ms of native
 * addon discovery and `dlopen` on every steered hook. When `better-sqlite3` is already loaded in
 * the same process (tests, embedded runtimes), reuses `better-sqlite3` so same-process connections
 * share SQLite's in-process lock table on POSIX.
 *
 * Any edge case (missing file, older or newer schema, missing session row after a reset, non-WAL
 * journal, or write error) returns `"fallback"` so the caller delegates to the full
 * `session-store` + `record-writes` path.
 */
import { accessSync, constants, existsSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname } from "node:path";
import type { DatabaseSync as NodeDatabaseSync } from "node:sqlite";
import { serialize } from "node:v8";
import type BetterDatabase from "better-sqlite3";
import { stableJsonText } from "../../engine/stable-json.js";
import { isBusy } from "../../engine/storage/sqlite-wal.js";
import type { SteerReceipt } from "./event-protocol-wire.js";

/** Schema compatibility floor matching `RERAIL_SCHEMA_VERSION` when no migration raises the floor. */
const FAST_RECEIPT_SCHEMA_VERSION = 3;

/** Busy timeout matching `BUSY_TIMEOUT_MS` in `src/engine/storage/database.ts`. */
const FAST_RECEIPT_BUSY_TIMEOUT_MS = 5_000;

/** Pauses matching SQLite's default busy handler (`src/engine/storage/write-lock-wait.ts`). */
const BUSY_PAUSES_MS = [1, 2, 5, 10, 15, 20, 25, 25, 25, 50, 50, 100] as const;
const LAST_BUSY_PAUSE_MS = 100;

const INSERT_RECEIPT_SQL =
  "INSERT OR IGNORE INTO events (session_id, event_id, kind, observed_at, payload_json, payload_v8) VALUES (?, ?, 'steering-delivered', ?, ?, ?)";

export type FastSteerReceiptOutcome = "written" | "busy" | "fallback";

export interface FastReceiptWriter {
  writeNow(): FastSteerReceiptOutcome;
  writeWhenFree(signal: AbortSignal): Promise<"written" | "timeout" | "fallback">;
  close(): void;
}

interface DirectSqliteHandle {
  exec(sql: string): void;
  pragmaScalar(name: string): unknown;
  insertReceipt(sessionId: string, eventId: string, observedAt: number, payloadJson: string, payloadV8: Buffer): void;
  close(): void;
}

const localRequire = createRequire(import.meta.url);

function isSqliteBusy(error: unknown): boolean {
  if (isBusy(error)) return true;
  if (typeof error === "object" && error !== null && "errcode" in error && typeof error.errcode === "number") {
    const primary = error.errcode & 0xff;
    return primary === 5 || primary === 6;
  }
  return false;
}

function hasLoadedBetterSqlite(): boolean {
  for (const key of Object.keys(localRequire.cache)) {
    if (key.includes("better-sqlite3") || key.endsWith("better_sqlite3.node")) return true;
  }
  return false;
}

function openNodeSqliteHandle(databasePath: string): DirectSqliteHandle | undefined {
  try {
    const mod = localRequire("node:sqlite") as { DatabaseSync?: typeof NodeDatabaseSync };
    if (typeof mod.DatabaseSync !== "function") return undefined;
    const db = new mod.DatabaseSync(databasePath);
    let insertStmt: ReturnType<NodeDatabaseSync["prepare"]> | undefined;
    return {
      exec(sql: string): void {
        db.exec(sql);
      },
      pragmaScalar(name: string): unknown {
        const row = db.prepare(`PRAGMA ${name}`).get() as Record<string, unknown> | undefined;
        return row === undefined ? undefined : Object.values(row)[0];
      },
      insertReceipt(sessionId, eventId, observedAt, payloadJson, payloadV8): void {
        insertStmt ??= db.prepare(INSERT_RECEIPT_SQL);
        insertStmt.run(sessionId, eventId, observedAt, payloadJson, payloadV8);
      },
      close(): void {
        db.close();
      },
    };
  } catch {
    return undefined;
  }
}

function openBetterSqliteHandle(databasePath: string): DirectSqliteHandle | undefined {
  try {
    const DatabaseCtor = localRequire("better-sqlite3") as typeof BetterDatabase;
    const db = new DatabaseCtor(databasePath);
    const begin = db.prepare("BEGIN IMMEDIATE");
    const commit = db.prepare("COMMIT");
    const rollback = db.prepare("ROLLBACK");
    let insertStmt: BetterDatabase.Statement | undefined;
    return {
      exec(sql: string): void {
        if (sql === "BEGIN IMMEDIATE") begin.run();
        else if (sql === "COMMIT") commit.run();
        else if (sql === "ROLLBACK") rollback.run();
        else db.exec(sql);
      },
      pragmaScalar(name: string): unknown {
        return db.pragma(name, { simple: true });
      },
      insertReceipt(sessionId, eventId, observedAt, payloadJson, payloadV8): void {
        insertStmt ??= db.prepare(INSERT_RECEIPT_SQL);
        insertStmt.run(sessionId, eventId, observedAt, payloadJson, payloadV8);
      },
      close(): void {
        db.close();
      },
    };
  } catch {
    return undefined;
  }
}

function openDirectSqlite(databasePath: string): DirectSqliteHandle | undefined {
  if (!hasLoadedBetterSqlite()) {
    const builtIn = openNodeSqliteHandle(databasePath);
    if (builtIn !== undefined) return builtIn;
  }
  return openBetterSqliteHandle(databasePath);
}

function busyPauseMs(tries: number): number {
  return BUSY_PAUSES_MS[tries] ?? LAST_BUSY_PAUSE_MS;
}

function pauseFor(ms: number, signal: AbortSignal): Promise<boolean> {
  return new Promise(resolve => {
    const aborted = (): void => {
      clearTimeout(timer);
      resolve(false);
    };
    const timer = setTimeout(() => {
      signal.removeEventListener("abort", aborted);
      resolve(true);
    }, ms);
    signal.addEventListener("abort", aborted, { once: true });
  });
}

function isExpectedDatabaseShape(handle: DirectSqliteHandle): boolean {
  const mode = handle.pragmaScalar("journal_mode");
  if (typeof mode !== "string" || mode.toLowerCase() !== "wal") return false;
  const version = handle.pragmaScalar("user_version");
  return version === FAST_RECEIPT_SCHEMA_VERSION;
}

/**
 * Opens a lightweight writer for one steer receipt against `databasePath`. Returns `undefined` when
 * the database needs creation, migration, WAL setup, permission tightening, or version refusal from
 * the full `openRerailDatabase` path.
 */
export function openFastReceiptWriter(databasePath: string, receipt: SteerReceipt): FastReceiptWriter | undefined {
  if (!existsSync(databasePath)) return undefined;
  try {
    accessSync(databasePath, constants.W_OK);
    accessSync(dirname(databasePath), constants.W_OK);
  } catch {
    return undefined;
  }

  const handle = openDirectSqlite(databasePath);
  if (handle === undefined) return undefined;

  let verified = false;
  try {
    handle.exec("PRAGMA busy_timeout = 0; PRAGMA foreign_keys = ON; PRAGMA synchronous = NORMAL; PRAGMA secure_delete = ON;");
    try {
      if (!isExpectedDatabaseShape(handle)) {
        handle.close();
        return undefined;
      }
      verified = true;
    } catch (error) {
      if (!isSqliteBusy(error)) {
        handle.close();
        return undefined;
      }
    }
  } catch {
    handle.close();
    return undefined;
  }

  let closed = false;

  const payload = { ruleIds: [...receipt.ruleIds] };
  const sessionId = receipt.session.sessionId;
  const eventId = `steering-delivered:${receipt.receiptId}`;
  const observedAt = Date.now();
  const payloadJson = stableJsonText(payload) ?? JSON.stringify({ encoding: "node:v8" });
  const payloadV8 = serialize(payload);

  const writeNow = (): FastSteerReceiptOutcome => {
    if (closed) throw new TypeError("The database connection is not open");
    try {
      handle.exec("BEGIN IMMEDIATE");
    } catch (error) {
      if (isSqliteBusy(error)) return "busy";
      return "fallback";
    }
    let inTx = true;
    try {
      if (!verified) {
        if (!isExpectedDatabaseShape(handle)) {
          handle.exec("ROLLBACK");
          inTx = false;
          return "fallback";
        }
        verified = true;
      }
      handle.insertReceipt(sessionId, eventId, observedAt, payloadJson, payloadV8);
      handle.exec("COMMIT");
      inTx = false;
      return "written";
    } catch (error) {
      if (inTx) {
        try {
          handle.exec("ROLLBACK");
        } catch {
          // Ignore rollback failure on an already aborted transaction.
        }
      }
      return isSqliteBusy(error) ? "busy" : "fallback";
    }
  };

  const writeWhenFree = async (signal: AbortSignal): Promise<"written" | "timeout" | "fallback"> => {
    const startedAt = performance.now();
    for (let tries = 0, due = 0; !signal.aborted; tries += 1) {
      const outcome = writeNow();
      if (outcome !== "busy") return outcome;
      if (due >= FAST_RECEIPT_BUSY_TIMEOUT_MS) return "timeout";
      due = Math.min(due + busyPauseMs(tries), FAST_RECEIPT_BUSY_TIMEOUT_MS);
      if (!await pauseFor(Math.max(0, startedAt + due - performance.now()), signal)) return "timeout";
    }
    return "timeout";
  };

  const close = (): void => {
    if (closed) return;
    closed = true;
    handle.close();
  };

  return { writeNow, writeWhenFree, close };
}
