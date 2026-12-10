import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { startRuntime, type StartedRuntime } from "../support/runtime.js";

describe("Closing a session", () => {
  let started: StartedRuntime;

  beforeEach(async () => {
    vi.useFakeTimers({ toFake: ["setInterval", "clearInterval"] });
    started = await startRuntime(["a", "b"]);
  });

  afterEach(async () => {
    await started.runtime.dispose();
    vi.useRealTimers();
  });

  it("drops the queued scans of the closed session and keeps the other's", async () => {
    await started.store.requestAudit("a", { scope: "repository" });
    const kept = await started.store.requestAudit("b", { scope: "repository" });
    await started.runtime.ingest({ kind: "session-end", eventId: "end-a", sessionId: "a" });
    expect(started.store.listAuditRequests("a")).toEqual([]);
    expect(started.store.listAuditRequests("b").map(request => request.id)).toEqual([kept.id]);
  });

  it("stops reading the closed session's settings at the next tick", async () => {
    const reads = vi.spyOn(started.store, "getWorkspaceSettings");
    await started.runtime.ingest({ kind: "session-end", eventId: "end-a", sessionId: "a" });
    vi.advanceTimersByTime(250);
    expect(reads.mock.calls.map(([cwd]) => cwd)).toEqual([started.folderOf("b")]);
  });

  it("lets a session opened again with the same id start from fresh settings", async () => {
    started.store.updateSettings("a", { mode: "log" });
    await started.runtime.ingest({ kind: "session-end", eventId: "end-a", sessionId: "a" });
    await started.runtime.ingest({ kind: "session-start", eventId: "start-a2", session: { host: "claude-code", sessionId: "a", cwd: started.folderOf("a") } });
    vi.advanceTimersByTime(250);
    expect(started.runtime.settingsFor("a").mode).toBe("log");
  });
});
