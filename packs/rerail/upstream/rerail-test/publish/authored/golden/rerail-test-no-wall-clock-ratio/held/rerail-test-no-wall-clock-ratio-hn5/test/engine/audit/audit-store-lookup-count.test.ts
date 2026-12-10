import { describe, expect, it } from "vitest";
import Database from "better-sqlite3";

function countingReads(db: Database.Database): { rows: () => number } {
  let rows = 0;
  db.function("counted", (value: unknown) => {
    rows += 1;
    return value;
  });
  return { rows: () => rows };
}

describe("audit lookup", () => {
  it("reads one audit row to find the latest audit", () => {
    const db = new Database(":memory:");
    db.exec("CREATE TABLE audits (audit_id TEXT PRIMARY KEY, began_at INTEGER)");
    db.exec("CREATE INDEX audits_began ON audits (began_at)");
    const insert = db.prepare("INSERT INTO audits VALUES (?, ?)");
    db.transaction(() => {
      for (let i = 0; i < 20_000; i++) insert.run(`audit-${i}`, i);
    })();
    const reads = countingReads(db);

    const row = db.prepare("SELECT counted(audit_id) AS audit_id FROM audits ORDER BY began_at DESC LIMIT 1").get() as
      | { audit_id: string }
      | undefined;

    expect(row?.audit_id).toBe("audit-19999");
    expect(reads.rows()).toBe(1);
    db.close();
  }, 30_000);
});
