import { describe, expect, it, vi } from "vitest";
import { SessionEndScans } from "../../../src/runtime/daemon/session-end-scans.js";

/** A scan that runs until the test ends it, and the scans started, in order. */
function heldScans() {
  const started: string[] = [];
  const running = new Map<string, { end: () => void; signal: AbortSignal }>();
  const scan = (checkout: string, signal: AbortSignal): Promise<void> => {
    started.push(checkout);
    const { promise, resolve } = Promise.withResolvers<void>();
    signal.addEventListener("abort", () => resolve());
    running.set(checkout, { end: resolve, signal });
    return promise;
  };
  /** Ends `checkout`'s scan and lets the next start. */
  const end = async (checkout: string): Promise<void> => {
    running.get(checkout)!.end();
    await new Promise(setImmediate);
  };
  return { started, running, scan, end };
}

describe("SessionEndScans", () => {
  it("runs one scan at a time, each checkout waiting once, and one more after a scan asked for again while it ran", async () => {
    const held = heldScans();
    const scans = new SessionEndScans(held.scan);
    scans.request("/a");
    scans.request("/b");
    scans.request("/b");
    scans.request("/a");
    expect(held.started).toEqual(["/a"]);
    await held.end("/a");
    expect(held.started).toEqual(["/a", "/b"]);
    await held.end("/b");
    expect(held.started).toEqual(["/a", "/b", "/a"]);
    await held.end("/a");
    expect(held.started).toEqual(["/a", "/b", "/a"]);
  });

  it("stops the scan running at the stop, starts no other, and asks for none after", async () => {
    const held = heldScans();
    const scans = new SessionEndScans(held.scan);
    scans.request("/a");
    scans.request("/b");
    await scans.stop();
    expect(held.running.get("/a")!.signal.aborted).toBe(true);
    scans.request("/c");
    await new Promise(setImmediate);
    expect(held.started).toEqual(["/a"]);
  });

  it("goes on to the next checkout after a scan that failed", async () => {
    const started: string[] = [];
    const scans = new SessionEndScans(async checkout => {
      started.push(checkout);
      if (checkout === "/a") throw new Error("the scan failed");
    });
    const written = vi.spyOn(process.stderr, "write").mockImplementation(() => true);
    scans.request("/a");
    scans.request("/b");
    await new Promise(setImmediate);
    await new Promise(setImmediate);
    expect(started).toEqual(["/a", "/b"]);
    expect(written.mock.calls).toEqual([["rerail daemon: the scan of /a at a session's end failed: the scan failed\n"]]);
    written.mockRestore();
  });
});
