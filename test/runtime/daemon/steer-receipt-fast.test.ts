import { join } from "node:path";
import { deserialize } from "node:v8";
import Database from "better-sqlite3";
import { afterEach, describe, expect, it, vi } from "vitest";
import { openFastReceiptWriter } from "../../../src/runtime/daemon/steer-receipt-fast.js";
import type { SteerReceipt } from "../../../src/runtime/daemon/event-protocol-wire.js";
import { temporaryDirectories } from "../../support/hook-events.js";

const temporaryDirectory = temporaryDirectories("rerail-fast-receipt-");

afterEach(() => {
  vi.useRealTimers();
});

function seedSession(databasePath: string, sessionId: string, cwd: string): void {
  const database = new Database(databasePath);
  try {
    database
      .prepare("INSERT INTO sessions (session_id, host, cwd, started_at) VALUES (?, ?, ?, ?)")
      .run(sessionId, "claude-code", cwd, 1_000);
  } finally {
    database.close();
  }
}

function receiptFor(cwd: string, receiptId = "receipt-1", ruleIds: readonly string[] = ["rule:b", "rule:a"]): SteerReceipt {
  return {
    session: { host: "claude-code", sessionId: "session-1", cwd },
    receiptId,
    ruleIds: [...ruleIds],
  };
}

describe("openFastReceiptWriter", () => {
  it("writes the steering-delivered event row with matching JSON and v8 payloads and ignores duplicates", async () => {
    const root = await temporaryDirectory();
    const databasePath = join(root, "rerail.sqlite");
    seedSession(databasePath, "session-1", root);

    const writer = openFastReceiptWriter(databasePath, receiptFor(root));
    expect(writer).toBeDefined();
    try {
      expect(writer!.writeNow()).toBe("written");
      expect(writer!.writeNow()).toBe("written");
    } finally {
      writer!.close();
    }

    const database = new Database(databasePath, { readonly: true });
    try {
      const rows = database
        .prepare("SELECT session_id, event_id, kind, observed_at, payload_json, payload_v8 FROM events WHERE kind = 'steering-delivered'")
        .all() as Array<{
          session_id: string;
          event_id: string;
          kind: string;
          observed_at: number;
          payload_json: string;
          payload_v8: Buffer;
        }>;
      expect(rows).toHaveLength(1);
      expect(rows[0]!.session_id).toBe("session-1");
      expect(rows[0]!.event_id).toBe("steering-delivered:receipt-1");
      expect(rows[0]!.kind).toBe("steering-delivered");
      expect(rows[0]!.observed_at).toBeGreaterThan(0);
      expect(rows[0]!.payload_json).toBe('{"ruleIds":["rule:b","rule:a"]}');
      expect(deserialize(rows[0]!.payload_v8)).toEqual({ ruleIds: ["rule:b", "rule:a"] });
    } finally {
      database.close();
    }
  });

  it("returns fallback when the session row is missing instead of throwing a foreign-key error", async () => {
    const root = await temporaryDirectory();
    const databasePath = join(root, "rerail.sqlite");

    const writer = openFastReceiptWriter(databasePath, receiptFor(root));
    expect(writer).toBeDefined();
    try {
      expect(writer!.writeNow()).toBe("fallback");
    } finally {
      writer!.close();
    }
  });

  it("returns busy while another connection holds the write lock and writes once released", async () => {
    const root = await temporaryDirectory();
    const databasePath = join(root, "rerail.sqlite");
    seedSession(databasePath, "session-1", root);

    const holder = new Database(databasePath);
    holder.exec("BEGIN IMMEDIATE");
    const writer = openFastReceiptWriter(databasePath, receiptFor(root));
    expect(writer).toBeDefined();
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout", "performance"] });
    const stop = new AbortController();
    try {
      expect(writer!.writeNow()).toBe("busy");
      const waiting = writer!.writeWhenFree(stop.signal);
      await vi.advanceTimersByTimeAsync(15);
      holder.exec("ROLLBACK");
      holder.close();
      await vi.advanceTimersByTimeAsync(25);
      expect(await waiting).toBe("written");
      expect(vi.getTimerCount()).toBe(0);
    } finally {
      stop.abort();
      writer!.close();
      if (holder.open) {
        holder.exec("ROLLBACK");
        holder.close();
      }
    }
  });

  it("stops retrying immediately when aborted and clears pending timers", async () => {
    const root = await temporaryDirectory();
    const databasePath = join(root, "rerail.sqlite");
    seedSession(databasePath, "session-1", root);

    const holder = new Database(databasePath);
    holder.exec("BEGIN IMMEDIATE");
    const writer = openFastReceiptWriter(databasePath, receiptFor(root));
    expect(writer).toBeDefined();
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout", "performance"] });
    const stop = new AbortController();
    try {
      const waiting = writer!.writeWhenFree(stop.signal);
      expect(vi.getTimerCount()).toBe(1);
      stop.abort();
      expect(await waiting).toBe("timeout");
      expect(vi.getTimerCount()).toBe(0);
    } finally {
      writer!.close();
      holder.exec("ROLLBACK");
      holder.close();
    }
  });

  it("declines to open databases that are missing, not in WAL mode, or at an unexpected schema version", async () => {
    const root = await temporaryDirectory();
    expect(openFastReceiptWriter(join(root, "missing.sqlite"), receiptFor(root))).toBeUndefined();

    const wrongVersion = join(root, "v4.sqlite");
    const v4 = new Database(wrongVersion);
    v4.pragma("journal_mode = WAL");
    v4.pragma("user_version = 4");
    v4.close();
    expect(openFastReceiptWriter(wrongVersion, receiptFor(root))).toBeUndefined();

    const rollbackDb = join(root, "rollback.sqlite");
    const rollback = new Database(rollbackDb);
    rollback.pragma("journal_mode = DELETE");
    rollback.pragma("user_version = 3");
    rollback.close();
    expect(openFastReceiptWriter(rollbackDb, receiptFor(root))).toBeUndefined();
  });
});
