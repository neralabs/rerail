import { serialize } from "node:v8";
import Database from "better-sqlite3";
import { isBusy } from "../../engine/storage/sqlite-wal.js";
import type { SteerReceipt } from "./event-wire.js";

/**
 * Exact SQLite `PRAGMA user_version` floor this fast path understands (`RERAIL_SCHEMA_VERSION`).
 * Any database at another version falls back to full `openRerailDatabase` validation.
 */
export const FAST_RECEIPT_SCHEMA_VERSION = 3;

export type DirectReceiptResult = "written" | "busy" | "fallback";

/**
 * Records a steer delivery receipt directly in SQLite when the database already holds the session row and the write
 * lock is free, avoiding loading Drizzle, Zod, `session-store.js`, and Git checkout resolution inside one-shot hooks.
 * Falls back on missing session rows, schema mismatches, or any unexpected error so the full writer handles recovery.
 */
export function tryWriteSteerReceiptDirect(databasePath: string, { session, receiptId, ruleIds }: SteerReceipt): DirectReceiptResult {
  let client: Database.Database;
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
    client.prepare<[string, string, number, string, Buffer]>(
      "INSERT OR IGNORE INTO events (session_id, event_id, kind, observed_at, payload_json, payload_v8) "
      + "VALUES (?, ?, 'steering-delivered', ?, ?, ?)",
    ).run(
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
