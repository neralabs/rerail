import { mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { homeScans, SessionEndScans, sessionEndScanPayload, sessionEndScansOff } from "../../../src/runtime/daemon/session-end-scans.js";
import { removeFolderSync } from "../../support/platform/remove-folder.js";

const folders: string[] = [];
afterEach(() => {
  vi.restoreAllMocks();
  for (const folder of folders.splice(0)) removeFolderSync(folder);
});

/** A scan that runs until the test ends it; `started` resolves as the scan of a checkout begins. */
function heldScans() {
  const order: string[] = [];
  const running = new Map<string, { end: () => void; signal: AbortSignal }>();
  const begun = new Map<string, PromiseWithResolvers<void>>();
  const started = (checkout: string): Promise<void> => {
    const waiting = begun.get(checkout) ?? Promise.withResolvers<void>();
    begun.set(checkout, waiting);
    return waiting.promise;
  };
  const scan = (checkout: string, signal: AbortSignal): Promise<void> => {
    order.push(checkout);
    const { promise, resolve } = Promise.withResolvers<void>();
    signal.addEventListener("abort", () => resolve());
    running.set(checkout, { end: resolve, signal });
    void started(checkout);
    begun.get(checkout)!.resolve();
    begun.delete(checkout);
    return promise;
  };
  return { order, running, scan, started };
}

describe("SessionEndScans", () => {
  it("runs one scan at a time, each checkout waiting once, and one more after a scan asked for again while it ran", async () => {
    const held = heldScans();
    const scans = new SessionEndScans(held.scan);
    scans.request("/a");
    scans.request("/b");
    scans.request("/b");
    scans.request("/a");
    expect(held.order).toEqual(["/a"]);
    const b = held.started("/b");
    held.running.get("/a")!.end();
    await b;
    expect(held.order).toEqual(["/a", "/b"]);
    const again = held.started("/a");
    held.running.get("/b")!.end();
    await again;
    expect(held.order).toEqual(["/a", "/b", "/a"]);
    held.running.get("/a")!.end();
    await scans.stop();
    expect(held.order).toEqual(["/a", "/b", "/a"]);
  });

  it("stops the scan running at the stop, starts no other, and asks for none after", async () => {
    const held = heldScans();
    const scans = new SessionEndScans(held.scan);
    scans.request("/a");
    scans.request("/b");
    await scans.stop();
    expect(held.running.get("/a")!.signal.aborted).toBe(true);
    scans.request("/c");
    expect(held.order).toEqual(["/a"]);
  });

  it("goes on to the next checkout after a scan that failed", async () => {
    const held = heldScans();
    const written = vi.spyOn(process.stderr, "write").mockImplementation(() => true);
    const scans = new SessionEndScans(async (checkout, signal) => {
      if (checkout === "/a") throw new Error("the scan failed");
      await held.scan(checkout, signal);
    });
    const b = held.started("/b");
    scans.request("/a");
    scans.request("/b");
    await b;
    expect(written.mock.calls).toEqual([["rerail daemon: the scan of /a at a session's end failed: the scan failed\n"]]);
    await scans.stop();
  });
});

describe("the daemon's scans", () => {
  it("are off where RERAIL_SESSION_END_SCANS is off", () => {
    expect([sessionEndScansOff({ RERAIL_SESSION_END_SCANS: "off" }), sessionEndScansOff({}), sessionEndScansOff({ RERAIL_SESSION_END_SCANS: "on" })]).toEqual([true, false, false]);
  });

  it.each([
    ["no object", "1"],
    ["a relative checkout", JSON.stringify({ checkout: "repo", databasePath: "/home/rerail.sqlite" })],
    ["no database", JSON.stringify({ checkout: "/repo" })],
  ])("take no payload with %s", (_, text) => {
    expect(() => sessionEndScanPayload(text)).toThrow();
  });

  /** A child in place of the scan: it writes its pid and its own child's to `pids`, then runs until it is ended. */
  function lingeringChild(): { folder: string; entry: string; pids: () => number[] } {
    const folder = mkdtempSync(join(tmpdir(), "session-end-scan-"));
    folders.push(folder);
    const entry = join(folder, "scan.mjs");
    writeFileSync(entry, [
      "import { spawn } from 'node:child_process';",
      "import { writeFileSync } from 'node:fs';",
      "import { join } from 'node:path';",
      "const { checkout } = JSON.parse(process.argv[2]);",
      "const child = spawn(process.execPath, ['-e', 'setInterval(() => {}, 1000)'], { stdio: 'ignore' });",
      "writeFileSync(join(checkout, 'pids'), JSON.stringify([process.pid, child.pid]));",
      "setInterval(() => {}, 1000);",
    ].join("\n"));
    return { folder, entry, pids: () => JSON.parse(readFileSync(join(folder, "pids"), "utf8")) as number[] };
  }

  const alive = (pid: number): boolean => {
    try {
      process.kill(pid, 0);
      return true;
    } catch {
      return false;
    }
  };

  it("end the scan's child and what it started at the daemon's stop, which waits for the child to exit", async () => {
    const { folder, entry, pids } = lingeringChild();
    const scans = new SessionEndScans(homeScans(join(folder, "rerail.sqlite"), entry));
    scans.request(folder);
    await vi.waitFor(() => expect(pids()).toHaveLength(2), { timeout: 30_000, interval: 50 });
    const [child, grandchild] = pids() as [number, number];
    await scans.stop();
    // The stop came back once the child closed: it has exited.
    expect(alive(child)).toBe(false);
    await vi.waitFor(() => expect(alive(grandchild)).toBe(false), { timeout: 10_000, interval: 50 });
  }, 60_000);

  it("fail with what the child said last when it exits other than 0", async () => {
    const folder = mkdtempSync(join(tmpdir(), "session-end-scan-"));
    folders.push(folder);
    const entry = join(folder, "scan.mjs");
    writeFileSync(entry, "process.stderr.write('rerail: the scan at a session\\'s end failed: no rules\\n'); process.exitCode = 1;\n");
    await expect(homeScans(join(folder, "rerail.sqlite"), entry)(folder, new AbortController().signal))
      .rejects.toThrow("the scan ended with exit 1: rerail: the scan at a session's end failed: no rules");
  }, 30_000);
});
