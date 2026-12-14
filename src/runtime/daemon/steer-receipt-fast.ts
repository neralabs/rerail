import { existsSync } from "node:fs";
import { serialize } from "node:v8";
import { isBusy } from "../../engine/storage/sqlite-wal.js";
import type { SteerReceipt } from "./event-wire.js";

/**
 * Exact SQLite `PRAGMA user_version` floor this fast path understands (`RERAIL_SCHEMA_VERSION`).
 * Any database at another version falls back to full `openRerailDatabase` validation.
 */
export const FAST_RECEIPT_SCHEMA_VERSION = 3;

export type DirectReceiptResult = "written" | "busy" | "fallback";

const INSERT_STEER_RECEIPT_SQL =
  "INSERT OR IGNORE INTO events (session_id, event_id, kind, observed_at, payload_json, payload_v8) "
  + "VALUES (?, ?, 'steering-delivered', ?, ?, ?)";

function supportsBuiltinSqlite(): boolean {
  const major = Number(process.versions.node.split(".")[0]);
  return Number.isFinite(major) && major >= 24;
}

/**
 * Records a steer delivery receipt via Node's built-in `node:sqlite` (`DatabaseSync`) on Node 24+, avoiding loading
 * the native `better-sqlite3` addon (`dlopen` + `process.report.getReport()`) inside one-shot hooks.
 */
async function tryWriteWithBuiltinSqlite(databasePath: string, { session, receiptId, ruleIds }: SteerReceipt): Promise<DirectReceiptResult> {
  if (!existsSync(databasePath)) return "fallback";
  const { DatabaseSync } = await import("node:sqlite");
  let client: InstanceType<typeof DatabaseSync>;
  try {
    client = new DatabaseSync(databasePath);
  } catch (error) {
    return isBusy(error) ? "busy" : "fallback";
  }
  let inTransaction = false;
  try {
    const versionRow = client.prepare("PRAGMA user_version").get() as { user_version?: unknown } | undefined;
    if (versionRow?.user_version !== FAST_RECEIPT_SCHEMA_VERSION) return "fallback";
    client.exec("PRAGMA busy_timeout = 0; PRAGMA foreign_keys = ON; PRAGMA synchronous = NORMAL; PRAGMA secure_delete = ON;");
    client.exec("BEGIN IMMEDIATE");
    inTransaction = true;
    const exists = client.prepare("SELECT 1 AS found FROM sessions WHERE session_id = ?").get(session.sessionId);
    if (exists === undefined) {
      client.exec("ROLLBACK");
      inTransaction = false;
      return "fallback";
    }
    const payload = { ruleIds: [...ruleIds] };
    client.prepare(INSERT_STEER_RECEIPT_SQL).run(
      session.sessionId,
      `steering-delivered:${receiptId}`,
      Date.now(),
      JSON.stringify(payload),
      serialize(payload),
    );
    client.exec("COMMIT");
    inTransaction = false;
    return "written";
  } catch (error) {
    if (inTransaction) {
      try {
        client.exec("ROLLBACK");
      } catch {
        // Ignore rollback failure on an already aborted transaction.
      }
    }
    return isBusy(error) ? "busy" : "fallback";
  } finally {
    client.close();
  }
}

async function tryWriteWithBetterSqlite(databasePath: string, { session, receiptId, ruleIds }: SteerReceipt): Promise<DirectReceiptResult> {
  const { default: Database } = await import("better-sqlite3");
  let client: InstanceType<typeof Database>;
  try {
    client = new Database(databasePath, { fileMustExist: true });
  } catch (error) {
    return isBusy(error) ? "busy" : "fallback";
  }
  try {
    if (client.pragma("user_version", { simple: true }) !== FAST_RECEIPT_SCHEMA_VERSION) return "fallback";
    client.pragma("busy_timeout = 0");
    client.pragma("foreign_keys = ON");
    client.pragma("synchronous = NORMAL");
    client.pragma("secure_delete = ON");
    client.exec("BEGIN IMMEDIATE");
    const exists = client.prepare<[string], number>("SELECT 1 FROM sessions WHERE session_id = ?").pluck().get(session.sessionId);
    if (exists === undefined) {
      client.exec("ROLLBACK");
      return "fallback";
    }
    const payload = { ruleIds: [...ruleIds] };
    client.prepare<[string, string, number, string, Buffer]>(INSERT_STEER_RECEIPT_SQL).run(
      session.sessionId,
      `steering-delivered:${receiptId}`,
      Date.now(),
      JSON.stringify(payload),
      serialize(payload),
    );
    client.exec("COMMIT");
    return "written";
  } catch (error) {
    if (client.inTransaction) {
      try {
        client.exec("ROLLBACK");
      } catch {
        // Ignore rollback failure on an already aborted transaction.
      }
    }
    return isBusy(error) ? "busy" : "fallback";
  } finally {
    client.close();
  }
}

/**
 * Records a steer delivery receipt directly in SQLite when the database already holds the session row and the write
 * lock is free, avoiding loading Drizzle, Zod, `session-store.js`, and Git checkout resolution inside one-shot hooks.
 * Uses Node's built-in `node:sqlite` on Node 24+ and falls back to `better-sqlite3` on earlier Node versions.
 */
export async function tryWriteSteerReceiptDirect(databasePath: string, receipt: SteerReceipt): Promise<DirectReceiptResult> {
  if (supportsBuiltinSqlite()) return await tryWriteWithBuiltinSqlite(databasePath, receipt);
  return await tryWriteWithBetterSqlite(databasePath, receipt);
}
