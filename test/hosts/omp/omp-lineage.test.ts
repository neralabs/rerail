import { afterEach, describe, expect, it, vi } from "vitest";
import { noteSubagentSpawn, takeSubagentSpawn } from "../../../src/hosts/omp/omp-lineage.js";

afterEach(() => {
  vi.useRealTimers();
  while (takeSubagentSpawn("drain") !== undefined);
});

describe("OMP's pending subagent spawns", () => {
  it("are taken once each, oldest first", () => {
    noteSubagentSpawn("parent");
    noteSubagentSpawn("other");
    expect(takeSubagentSpawn("child-1")).toEqual({ sessionId: "parent" });
    expect(takeSubagentSpawn("child-2")).toEqual({ sessionId: "other" });
    expect(takeSubagentSpawn("child-3")).toBeUndefined();
  });

  it("are never taken by the session that spawned", () => {
    noteSubagentSpawn("parent");
    noteSubagentSpawn("other");
    // The parent skips its own spawn and takes the next one; its own stays for its child.
    expect(takeSubagentSpawn("parent")).toEqual({ sessionId: "other" });
    expect(takeSubagentSpawn("parent")).toBeUndefined();
    expect(takeSubagentSpawn("child")).toEqual({ sessionId: "parent" });
  });

  it("are dropped once no session took them within a minute", () => {
    vi.useFakeTimers();
    noteSubagentSpawn("stale");
    vi.advanceTimersByTime(60_001);
    noteSubagentSpawn("fresh");
    expect(takeSubagentSpawn("child")).toEqual({ sessionId: "fresh" });
    noteSubagentSpawn("late");
    vi.advanceTimersByTime(60_001);
    expect(takeSubagentSpawn("child")).toBeUndefined();
  });

  it("are shared by every copy of the module in the process", async () => {
    // A second copy of the module, as a second bundle loaded in OMP's process has: only a fresh import makes one.
    vi.resetModules();
    const copy = await import("../../../src/hosts/omp/omp-lineage.js");
    copy.noteSubagentSpawn("parent");
    expect(takeSubagentSpawn("child")).toEqual({ sessionId: "parent" });
  });
});
