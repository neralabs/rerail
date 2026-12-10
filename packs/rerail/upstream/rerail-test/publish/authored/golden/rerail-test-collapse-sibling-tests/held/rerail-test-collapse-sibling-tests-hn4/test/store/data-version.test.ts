import { describe, expect, it } from "vitest";
import { SqliteAuditControlStore } from "../../src/store/sqlite-audit-control-store.js";
import { freshDatabase } from "../support/database.js";

describe("dataVersion", () => {
  it("stays the same after a commit on its own connection", async () => {
    const store = new SqliteAuditControlStore(await freshDatabase());
    const before = store.dataVersion();
    store.updateSettings("a", { mode: "log" });
    expect(store.dataVersion()).toBe(before);
    store.close();
  });

  it("moves after a commit on another connection", async () => {
    const path = await freshDatabase();
    const store = new SqliteAuditControlStore(path);
    const other = new SqliteAuditControlStore(path);
    const before = store.dataVersion();
    other.updateSettings("a", { mode: "log" });
    expect(store.dataVersion()).not.toBe(before);
    other.close();
    store.close();
  });
});
