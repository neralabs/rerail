import { describe, expect, it } from "vitest";
import { openTestDatabase } from "../helpers/database.js";
import { SessionStore } from "../../src/daemon/session-store.js";

describe("the session store", () => {
  it("reads back the project folder a session opened in", () => {
    const db = openTestDatabase();
    const sessions = new SessionStore(db);
    sessions.open("s1", "/repo");
    expect(sessions.get("s1")).toMatchObject({ projectDir: "/repo", endedAt: null });
    expect(sessions.list()).toHaveLength(1);
    db.close();
  });

  it("lists the sessions of one folder only", () => {
    const db = openTestDatabase();
    const sessions = new SessionStore(db);
    sessions.open("s1", "/repo");
    sessions.open("s2", "/other");
    expect(sessions.listIn("/other")).toMatchObject([{ id: "s2" }]);
    expect(sessions.listIn("/missing")).toHaveLength(0);
    db.close();
  });

  it("stamps a session's end and keeps its record", () => {
    const db = openTestDatabase();
    const sessions = new SessionStore(db);
    sessions.open("s1", "/repo");
    sessions.end("s1");
    expect(sessions.get("s1")).toMatchObject({ endedAt: expect.any(Number) });
    expect(sessions.list()).toHaveLength(1);
    db.close();
  });
});
