import { once } from "node:events";
import { mkdir, mkdtemp, writeFile } from "node:fs/promises";
import { type IncomingMessage, request } from "node:http";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { setImmediate } from "node:timers/promises";
import { expect, it, onTestFinished, vi } from "vitest";
import { PACKAGE_ROOT, type AdapterEvent } from "../../../src/engine/index.js";
import { DAEMON_ACCESS_HEADER, DAEMON_STATE_FILE, hookAddress, type DaemonState } from "../../../src/runtime/daemon-control.js";
import {
  ADMISSION_CUT, engineLink, engineRequestBody, EVENTS_PATH, HOOK_START_HEADER, openHookRequest,
} from "../../../src/runtime/daemon/engine-link.js";
import { startEngineService, type EngineService } from "../../../src/runtime/engine-service.js";
import { testEmbedder } from "../../support/hook-events.js";
import { daemonRequests, eventRequests } from "../../support/native-daemon.js";
import { testEngineEndpoint } from "../../support/platform/engine-endpoint.js";
import { removeFolder } from "../../support/platform/remove-folder.js";
import { startTestRepository } from "../../support/started-repository.js";

const ACCESS = "capability";

/**
 * The engine service as the daemon starts it, over one started checkout in a Rerail home of its own: it holds
 * {@link ACCESS} and answers every start check with 102. `close` stops it; `restart` starts the next one on the same
 * socket with the capability it is given, recorded in the home's daemon.json, as a daemon's restart does.
 */
async function hookService() {
  const root = await mkdtemp(join(tmpdir(), "rerail-hook-start-"));
  const home = join(root, "home");
  vi.stubEnv("RERAIL_HOME", home);
  const checkout = join(root, "checkout");
  await mkdir(checkout);
  const databasePath = join(root, "rerail.sqlite");
  startTestRepository(checkout, databasePath);
  const socketPath = testEngineEndpoint(root);
  let service: EngineService | undefined;
  const close = async (): Promise<void> => {
    await service?.close();
    service = undefined;
  };
  const start = async (accessToken: string): Promise<void> => {
    service = await startEngineService({
      socketPath, storageRoot: join(root, "state"), databasePath, embedder: testEmbedder, accessToken, hookStarted: () => true,
      createAuditor: () => ({
        openWorkspace: async () => undefined,
        acceptsPath: () => true,
        auditGeneratedEdits: async (_sessionId, batch) => ({ revision: batch.revision, disposition: "continue" as const, violations: [], failures: [] }),
        close: async () => undefined,
      }),
    });
  };
  const restart = async (accessToken: string): Promise<void> => {
    await start(accessToken);
    const state = daemonRecord(socketPath, accessToken);
    await mkdir(home, { recursive: true });
    await writeFile(join(home, DAEMON_STATE_FILE), JSON.stringify({ ...state, hookAddress: hookAddress(state) }));
  };
  onTestFinished(async () => {
    vi.unstubAllEnvs();
    await close();
    await removeFolder(root);
  });
  await start(ACCESS);
  return { checkout, socketPath, close, restart };
}

/** The record of a daemon of this process and package whose engine listens on `socketPath`, as a hook reads it. */
function daemonRecord(socketPath: string, accessToken = ACCESS): DaemonState {
  return {
    pid: process.pid, host: "127.0.0.1", port: 1, url: "http://127.0.0.1:1/", version: "test", databasePath: "", kernelSocketPath: socketPath,
    ui: "bundled", startedAt: Date.now(), packageRoot: PACKAGE_ROOT, accessToken,
  };
}

const sessionStart = (cwd: string): AdapterEvent => ({ kind: "session-start", eventId: "start", session: { host: "claude-code", sessionId: "s", cwd } });

type Admitted = Exclude<Awaited<ReturnType<typeof openHookRequest>>, false | undefined>;

/** Opens a hook's start check on the service and gives the request as the service took it to `cut` once admitted. */
async function admitted<T>(socketPath: string, checkout: string, cut: (first: Admitted, taken: IncomingMessage) => Promise<T>) {
  let taken: IncomingMessage | undefined;
  const { result } = await daemonRequests(async () => {
    const first = await openHookRequest(daemonRecord(socketPath), checkout);
    if (!first || taken === undefined) throw new Error("The service admitted no request");
    return await cut(first, taken);
  }, incoming => {
    taken = incoming;
  });
  return result;
}

it.each([
  { there: "another daemon", restarts: true },
  { there: "no daemon", restarts: false },
])("sends the event on a new connection once the daemon closed its admitted request, with $there listening", async ({ restarts }) => {
  const { checkout, socketPath, close, restart } = await hookService();
  const first = await admitted(socketPath, checkout, async (opened, taken) => {
    // The request reports the cut as an error before its close, so the wait listens for the close alone.
    const closed = new Promise(resolve => opened.sent.once("close", resolve));
    // What the daemon's close does to an admitted request that has sent no event yet.
    taken.socket.destroy();
    await closed;
    return opened;
  });
  await close();
  // Each start of a daemon mints a new capability.
  if (restarts) await restart("next capability");
  const { result, requests } = await daemonRequests(() => engineLink(first.endpoint, first).ingest(sessionStart(checkout)).then(
    answer => answer.deliveries,
    (error: unknown) => error,
  ));
  // With none, the failure a hook reads as no daemon listening (`unreachable`), as main's post after the lock met.
  expect(result).toEqual(restarts ? [] : expect.objectContaining({ code: "ENOENT", message: `connect ENOENT ${socketPath}` }));
  expect(requests).toEqual(restarts ? eventRequests : []);
});

it("fails as a cut admitted request when the daemon closes it as the hook writes its event", async () => {
  const { checkout, socketPath } = await hookService();
  const failure = await admitted(socketPath, checkout, async (first, taken) => {
    // In the same turn, so the hook has not read the close when it writes.
    taken.socket.destroy();
    return await engineLink(first.endpoint, first).ingest(sessionStart(checkout)).catch((error: unknown) => error);
  });
  expect(failure).toMatchObject({ code: ADMISSION_CUT });
});

/** A POST /events to the service at `socketPath`; with `pid`, its headers ask the start check first; without `access`, no capability. */
function postEvent(socketPath: string, pid?: number, access = true) {
  const start = pid === undefined ? {} : { [HOOK_START_HEADER]: new URLSearchParams({ pid: String(pid), repository: tmpdir() }).toString() };
  return request({
    socketPath, method: "POST", path: EVENTS_PATH, agent: false,
    headers: { ...(access ? { [DAEMON_ACCESS_HEADER]: ACCESS } : {}), ...start },
  });
}

it("refuses a start check for another pid before asking for an event", async () => {
  const { checkout, socketPath } = await hookService();
  const sent = postEvent(socketPath, process.pid + 1);
  const statuses: number[] = [];
  sent.on("information", info => statuses.push(info.statusCode));
  const response = Promise.withResolvers<IncomingMessage>();
  sent.on("response", response.resolve).on("error", response.reject).end(engineRequestBody(sessionStart(checkout)));
  const answer = await response.promise;
  answer.resume();
  expect([...statuses, answer.statusCode]).toEqual([400]);
});

// `cutMs` counts from the headers; with no `firstByteMs` the sender never sends a byte of its body.
it.each([
  { request: "an ordinary event late to its body", from: "its headers", pid: undefined, access: true, firstByteMs: 29_000, cutMs: 30_000 },
  { request: "a request that stops after its headers", from: "its headers", pid: undefined, access: true, firstByteMs: undefined, cutMs: 30_000 },
  { request: "a request refused with 401", from: "its headers", pid: undefined, access: false, firstByteMs: undefined, cutMs: 30_000 },
  { request: "an event after its start check", from: "its first byte", pid: process.pid, access: true, firstByteMs: 29_000, cutMs: 59_000 },
])("cuts off $request 30 seconds after $from", async ({ pid, access, firstByteMs, cutMs }) => {
  const { socketPath } = await hookService();
  const sent = postEvent(socketPath, pid, access);
  sent.on("error", () => {}); // The service will close the unfinished request.
  const arrived = Promise.withResolvers<IncomingMessage>();
  vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
  try {
    await daemonRequests(async () => {
      sent.flushHeaders();
      const incoming = await arrived.promise;
      if (firstByteMs !== undefined) {
        vi.advanceTimersByTime(firstByteMs);
        const body = once(incoming, "readable");
        sent.write("{");
        await body;
        await setImmediate();
      }
      vi.advanceTimersByTime(cutMs - (firstByteMs ?? 0) - 1);
      expect(incoming.destroyed).toBe(false);
      vi.advanceTimersByTime(1);
      expect(incoming.destroyed).toBe(true);
    }, arrived.resolve);
  } finally {
    vi.useRealTimers();
    sent.destroy();
  }
});
