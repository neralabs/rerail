/**
 * Fast direct SQLite path for recording a one-shot hook's steer receipt without loading Drizzle,
 * migrations, or the full session store when the database is already openable at the current
 * schema baseline and the session row exists. Any edge case (missing file, older or newer schema,
 * missing session row after a reset, non-WAL journal, or write error) returns `"fallback"` so the
 * caller delegates to the full `session-store` + `record-writes` path.
 */
import { accessSync, constants, existsSync } from "node:fs";
import { dirname } from "node:path";
import { serialize } from "node:v8";
import Database from "better-sqlite3";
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

function isExpectedDatabaseShape(client: Database.Database): boolean {
  const mode = client.pragma("journal_mode", { simple: true });
  if (typeof mode !== "string" || mode.toLowerCase() !== "wal") return false;
  const version = client.pragma("user_version", { simple: true });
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

  let client: Database.Database;
  try {
    client = new Database(databasePath);
  } catch {
    return undefined;
  }

  let verified = false;
  try {
    client.pragma("busy_timeout = 0");
    client.pragma("foreign_keys = ON");
    client.pragma("synchronous = NORMAL");
    client.pragma("secure_delete = ON");
    try {
      if (!isExpectedDatabaseShape(client)) {
        client.close();
        return undefined;
      }
      verified = true;
    } catch (error) {
      if (!isBusy(error)) {
        client.close();
        return undefined;
      }
    }
  } catch {
    client.close();
    return undefined;
  }

  const begin = client.prepare("BEGIN IMMEDIATE");
  const commit = client.prepare("COMMIT");
  const rollback = client.prepare("ROLLBACK");
  let insert: Database.Statement | undefined;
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
      begin.run();
    } catch (error) {
      if (isBusy(error)) return "busy";
      return "fallback";
    }
    try {
      if (!verified) {
        if (!isExpectedDatabaseShape(client)) {
          rollback.run();
          return "fallback";
        }
        verified = true;
      }
      insert ??= client.prepare(INSERT_RECEIPT_SQL);
      insert.run(sessionId, eventId, observedAt, payloadJson, payloadV8);
      commit.run();
      return "written";
    } catch (error) {
      if (client.inTransaction) rollback.run();
      return isBusy(error) ? "busy" : "fallback";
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
    client.close();
  };

  return { writeNow, writeWhenFree, close };
}
