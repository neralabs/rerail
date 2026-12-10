import Database from "better-sqlite3";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { SqliteRuleStore } from "../../src/store/sqlite-rule-store.js";
import { startRuntime, type StartedRuntime } from "../support/runtime.js";

describe("Rule reloading when the store throws", () => {
  let started: StartedRuntime;

  beforeEach(async () => {
    vi.useFakeTimers({ toFake: ["setInterval", "clearInterval"] });
    started = await startRuntime(["a"]);
  });

  afterEach(async () => {
    await started.runtime.dispose();
    vi.restoreAllMocks();
    vi.useRealTimers();
  });

  it("keeps the loaded rules after a SQLite error", () => {
    const failure = new Database.SqliteError("database is locked", "SQLITE_BUSY");
    vi.spyOn(SqliteRuleStore.prototype, "listRules").mockImplementation(() => { throw failure; });
    vi.advanceTimersByTime(4 * 250);
    expect(started.runtime.rulesFor("a")).toEqual(started.initialRules);
    expect(started.logLines()).toEqual([`could not reload rules: ${failure.message}\n`]);
  });

  it("keeps the loaded rules after a type error", () => {
    const failure = new TypeError("rule.pattern is undefined");
    vi.spyOn(SqliteRuleStore.prototype, "listRules").mockImplementation(() => { throw failure; });
    vi.advanceTimersByTime(4 * 250);
    expect(started.runtime.rulesFor("a")).toEqual(started.initialRules);
    expect(started.logLines()).toEqual([`could not reload rules: ${failure.message}\n`]);
  });

  it("keeps the loaded rules after a plain error", () => {
    const failure = new Error("the rules could not be read");
    vi.spyOn(SqliteRuleStore.prototype, "listRules").mockImplementation(() => { throw failure; });
    vi.advanceTimersByTime(4 * 250);
    expect(started.runtime.rulesFor("a")).toEqual(started.initialRules);
    expect(started.logLines()).toEqual([`could not reload rules: ${failure.message}\n`]);
  });
});
