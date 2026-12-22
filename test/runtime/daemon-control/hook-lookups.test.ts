import { mkdir, mkdtemp, readFile, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, expect, it, vi } from "vitest";
import { leaveUntaken, PACKAGE_ROOT, UNTAKEN_EVENTS_DIR, UNTAKEN_WATCH_MARK } from "../../../src/engine/index.js";
import {
  DAEMON_STATE_FILE, daemonLeftEventUntaken, lookupDaemon,
  recordedDaemonStatusForEvent, runningDaemonEngineEndpoint, type DaemonState,
} from "../../../src/runtime/daemon-control.js";
import { HOOK_DAEMON_WAIT_MS } from "../../../src/runtime/daemon/daemon-waits.js";
import { fakeMachine } from "../../support/platform/daemon-machine.js";
import { removeFolder } from "../../support/platform/remove-folder.js";
import { stubDaemonRequest } from "../support/daemon-request.js";

vi.mock("node:fs/promises", { spy: true });

const homes: string[] = [];
afterEach(async () => {
  vi.restoreAllMocks();
  await Promise.all(homes.splice(0).map(root => removeFolder(root)));
});

async function recordDaemon(socketPath: string, untakenFolder?: string): Promise<{ home: string; state: DaemonState }> {
  const home = await mkdtemp(join(tmpdir(), "rerail-hook-lookups-"));
  homes.push(home);
  const state = {
    pid: process.pid, host: "127.0.0.1", port: 4737, url: "http://127.0.0.1:4737/", version: "0.2.0",
    databasePath: join(home, "rerail.sqlite"), kernelSocketPath: socketPath, ui: "bundled" as const,
    startedAt: Date.now(), packageRoot: PACKAGE_ROOT, accessToken: "test-engine-capability", ...(untakenFolder === undefined ? {} : { untakenFolder }),
  };
  await writeFile(join(home, DAEMON_STATE_FILE), JSON.stringify(state));
  return { home, state };
}

it("lists pipes and proves the Windows engine once for the start check and event lookup", async () => {
  const pipe = "rerail-hook-proof-test";
  const socketPath = `\\\\.\\pipe\\${pipe}`;
  const { home, state } = await recordDaemon(socketPath);
  stubDaemonRequest(async (url: URL) => {
    expect(url.pathname).toBe("/healthz");
    return Response.json({
      status: "ok", pid: state.pid, version: state.version, ui: state.ui, uptimeMs: 100,
      database: { path: state.databasePath, exists: true }, native: { ok: true, kernelVersion: "test" },
      model: { ok: true }, healthy: true, workspaceRoot: PACKAGE_ROOT, installedAt: null,
      experiments: [], update: null, updateChannel: null,
    });
  });
  const pipes = vi.fn(() => [pipe]);
  const capabilityProof = vi.fn(async () => "proved" as const);
  const machine = fakeMachine("win32", {
    env: { ...process.env, RERAIL_HOME: home }, kill: () => true, pipes, capabilityProof,
  });
  const deadline = Date.now() + HOOK_DAEMON_WAIT_MS;

  expect(await recordedDaemonStatusForEvent(state, machine)).toBe("alive");
  expect(await runningDaemonEngineEndpoint(deadline, machine)).toEqual({
    status: "running", endpoint: { socketPath, accessToken: state.accessToken },
  });
  expect({ listings: pipes.mock.calls.length, proofs: capabilityProof.mock.calls.length }).toEqual({ listings: 1, proofs: 1 });

  expect((await lookupDaemon(home, machine)).status).toBe("running");
  expect({ listings: pipes.mock.calls.length, proofs: capabilityProof.mock.calls.length }).toEqual({ listings: 2, proofs: 2 });

  const clock = vi.spyOn(Date, "now").mockReturnValue(Date.now() + HOOK_DAEMON_WAIT_MS + 1);
  try {
    expect((await runningDaemonEngineEndpoint(deadline, machine)).status).toBe("running");
    expect({ listings: pipes.mock.calls.length, proofs: capabilityProof.mock.calls.length }).toEqual({ listings: 3, proofs: 3 });
  } finally {
    clock.mockRestore();
  }
});

it("reads no daemon.json before an untaken event arrives, then finds the event on the next check", async () => {
  const pipe = "rerail-untaken-test";
  const { home, state } = await recordDaemon(`\\\\.\\pipe\\${pipe}`, "folder-1");
  const machine = fakeMachine("win32", { env: { ...process.env, RERAIL_HOME: home }, kill: () => true, pipes: () => [pipe] });
  const folder = join(home, UNTAKEN_EVENTS_DIR);
  await mkdir(folder);
  await writeFile(join(folder, UNTAKEN_WATCH_MARK), "folder-1");
  vi.mocked(readFile).mockClear();

  expect(await daemonLeftEventUntaken(machine)).toBeUndefined();
  expect(vi.mocked(readFile)).not.toHaveBeenCalled();

  await leaveUntaken(home, state.pid, "{}", Date.now());
  expect(await daemonLeftEventUntaken(machine)).toEqual(state);
  expect(vi.mocked(readFile)).toHaveBeenCalledTimes(1);
});
