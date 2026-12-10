import { describe, expect, it } from "vitest";
import Database from "better-sqlite3";

function seed(db: Database.Database, count: number): void {
  db.exec("CREATE TABLE audits (audit_id TEXT PRIMARY KEY, began_at INTEGER, provenance TEXT)");
  const insert = db.prepare("INSERT INTO audits VALUES (?, ?, ?)");
  const all = db.transaction(() => {
    for (let i = 0; i < count; i++) insert.run(`audit-${i}`, i, "[]");
  });
  all();
}

describe("audit lookup", () => {
  it("finds the latest audit without scanning every row", () => {
    const db = new Database(":memory:");
    seed(db, 20_000);
    db.exec("CREATE INDEX audits_began ON audits (began_at)");
    const latest = db.prepare("SELECT audit_id FROM audits ORDER BY began_at DESC LIMIT 1");

    const startedAt = performance.now();
    const row = latest.get() as { audit_id: string } | undefined;
    const spent = performance.now() - startedAt;

    expect(row?.audit_id).toBe("audit-19999");
    expect(spent).toBeLessThan(5);
    db.close();
  }, 30_000);
});
