import { mkdirSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import type { AddressInfo } from "node:net";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { PACKAGE_ROOT, UNTAKEN_EVENTS_DIR, UNTAKEN_WATCH_MARK } from "../../../src/engine/index.js";
import { DAEMON_STATE_FILE } from "../../../src/runtime/index.js";
import {
  cachedDaemonState,
  createHookDaemonCache,
  DAEMON_ACCESS_HEADER,
  hookDaemonLeftEventUntaken,
  hookDaemonUpgrading,
  hookEngineEndpointAt,
  hookRecordedDaemonStatus,
  hookRunningDaemonEndpoint,
  type DaemonState,
} from "../../../src/runtime/daemon/hook-daemon-state.js";
import { temporaryDirectories } from "../../support/hook-events.js";

const temporaryDirectory = temporaryDirectories("rerail-hook-daemon-state-");
const savedHome = process.env.RERAIL_HOME;

afterEach(() => {
  if (savedHome === undefined) delete process.env.RERAIL_HOME;
  else process.env.RERAIL_HOME = savedHome;
});

function sampleState(home: string, overrides: Partial<DaemonState> = {}): DaemonState {
  return {
    pid: process.pid,
    host: "127.0.0.1",
    port: 4242,
    url: "http://127.0.0.1:4242",
    version: "0.2.7",
    databasePath: join(home, "rerail.sqlite"),
    kernelSocketPath: join(home, "engine.sock"),
    ui: "bundled",
    startedAt: Date.now() - 1_000,
    packageRoot: PACKAGE_ROOT,
    accessToken: "test-cap-token",
    ...overrides,
  };
}

describe("hook-daemon-state lightweight hot paths", () => {
  it("reports live POSIX pid as alive and non-existent pid as gone", async () => {
    const home = await temporaryDirectory();
    if (process.platform === "win32") return;
    expect(await hookRecordedDaemonStatus(sampleState(home, { pid: process.pid }))).toBe("alive");
    expect(await hookRecordedDaemonStatus(sampleState(home, { pid: 2_147_483_640 }))).toBe("gone");
  });

  it("caches daemon.json reads and untaken checks per hook invocation", async () => {
    const home = await temporaryDirectory();
    process.env.RERAIL_HOME = home;
    const state = sampleState(home, { untakenFolder: "folder-1" });
    writeFileSync(join(home, DAEMON_STATE_FILE), JSON.stringify(state));

    const cache = createHookDaemonCache(home);
    const first = await cachedDaemonState(cache);
    expect(first?.accessToken).toBe("test-cap-token");
    expect(await hookDaemonLeftEventUntaken(cache)).toBeUndefined();

    // Mutate disk after caching to verify the per-invocation cache reuses its in-memory result.
    writeFileSync(join(home, DAEMON_STATE_FILE), JSON.stringify({ ...state, accessToken: "mutated" }));
    const second = await cachedDaemonState(cache);
    expect(second?.accessToken).toBe("test-cap-token");

    // A fresh invocation sees the updated state and detects an untaken event in the watched folder.
    const untakenDir = join(home, UNTAKEN_EVENTS_DIR);
    mkdirSync(untakenDir, { recursive: true });
    writeFileSync(join(untakenDir, UNTAKEN_WATCH_MARK), "folder-1");
    writeFileSync(join(untakenDir, `${String(Date.now()).padStart(13, "0")}-${process.pid}-1-1-2.json`), "{}");

    // Create a Unix socket so Linux recordedDaemonMayRun sees a live listener on kernelSocketPath.
    const sockServer = createServer();
    await new Promise<void>(resolve => sockServer.listen(state.kernelSocketPath, resolve));
    try {
      const detected = await hookDaemonLeftEventUntaken(createHookDaemonCache(home));
      expect(detected?.pid).toBe(process.pid);
    } finally {
      await new Promise<void>(resolve => sockServer.close(() => resolve()));
    }
  });

  it("skips daemonUpgrading when no daemon is starting and resolves named socket capability", async () => {
    const home = await temporaryDirectory();
    process.env.RERAIL_HOME = home;
    const state = sampleState(home);
    writeFileSync(join(home, DAEMON_STATE_FILE), JSON.stringify(state));
    expect(await hookDaemonUpgrading(home)).toBeUndefined();

    mkdirSync(join(home, "locks"), { recursive: true });
    writeFileSync(join(home, "locks", "daemon.json"), JSON.stringify({ pid: process.pid, starting: false, logOffset: 0 }));
    expect(await hookDaemonUpgrading(home)).toBeUndefined();

    if (process.platform === "win32") return;
    const cache = createHookDaemonCache(home);
    const matched = await hookEngineEndpointAt(state.kernelSocketPath, undefined, cache);
    expect(matched).toEqual({ socketPath: state.kernelSocketPath, accessToken: "test-cap-token" });
    const other = await hookEngineEndpointAt(join(home, "other.sock"), undefined, cache);
    expect(other).toEqual({ socketPath: join(home, "other.sock") });
  });

  it("resolves a warm loopback daemon via /healthz without falling back to daemon-control", async () => {
    if (process.platform === "win32") return;
    const home = await temporaryDirectory();
    process.env.RERAIL_HOME = home;
    let seenToken: string | undefined;
    const server = createServer((req, res) => {
      if (req.url === "/healthz") {
        seenToken = typeof req.headers[DAEMON_ACCESS_HEADER] === "string" ? req.headers[DAEMON_ACCESS_HEADER] : undefined;
        res.writeHead(200, { "content-type": "application/json" });
        res.end(JSON.stringify({ status: "ok", pid: process.pid }));
        return;
      }
      res.writeHead(404).end();
    });
    await new Promise<void>(resolve => server.listen(0, "127.0.0.1", resolve));
    const { port } = server.address() as AddressInfo;
    try {
      const state = sampleState(home, { port, url: `http://127.0.0.1:${port}` });
      writeFileSync(join(home, DAEMON_STATE_FILE), JSON.stringify(state));
      const found = await hookRunningDaemonEndpoint(Date.now() + 5_000, createHookDaemonCache(home));
      expect(found).toEqual({
        status: "running",
        endpoint: { socketPath: state.kernelSocketPath, accessToken: "test-cap-token" },
      });
      expect(seenToken).toBe("test-cap-token");
    } finally {
      await new Promise<void>(resolve => server.close(() => resolve()));
    }
  });
});
