import { once } from "node:events";
import { mkdir, mkdtemp } from "node:fs/promises";
import type { IncomingMessage } from "node:http";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { expect, it, onTestFinished } from "vitest";
import type { AdapterEvent } from "../../../src/engine/index.js";
import type { DaemonState } from "../../../src/runtime/daemon-control.js";
import { ADMISSION_CUT, engineLink, openHookRequest } from "../../../src/runtime/daemon/engine-link.js";
import { startEngineService, type EngineService } from "../../../src/runtime/engine-service.js";
import { testEmbedder } from "../../support/hook-events.js";
import { daemonRequests } from "../../support/native-daemon.js";
import { testEngineEndpoint } from "../../support/platform/engine-endpoint.js";
import { removeFolder } from "../../support/platform/remove-folder.js";
import { startTestRepository } from "../../support/started-repository.js";

const ACCESS = "capability";

/**
 * The engine service as the daemon starts it, over one started checkout: it holds {@link ACCESS} and answers every start
 * check with 102. `close` and `start` stop it and start the next one on the same socket, as a daemon's restart does.
 */
async function hookService() {
  const root = await mkdtemp(join(tmpdir(), "rerail-hook-start-"));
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
  const start = async (): Promise<void> => {
    service = await startEngineService({
      socketPath, storageRoot: join(root, "state"), databasePath, embedder: testEmbedder, accessToken: ACCESS, hookStarted: () => true,
      createAuditor: () => ({
        openWorkspace: async () => undefined,
        acceptsPath: () => true,
        auditGeneratedEdits: async (_sessionId, batch) => ({ revision: batch.revision, disposition: "continue" as const, violations: [], failures: [] }),
        close: async () => undefined,
      }),
    });
  };
  onTestFinished(async () => {
    await close();
    await removeFolder(root);
  });
  await start();
  return { checkout, socketPath, close, start };
}

/** The record of a daemon of this process whose engine listens on `socketPath`, as a hook reads it. */
function daemonRecord(socketPath: string): DaemonState {
  return {
    pid: process.pid, host: "127.0.0.1", port: 1, url: "http://127.0.0.1:1/", version: "test", databasePath: "", kernelSocketPath: socketPath,
    ui: "bundled", startedAt: Date.now(), packageRoot: "", accessToken: ACCESS,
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
  const { checkout, socketPath, close, start } = await hookService();
  const first = await admitted(socketPath, checkout, async (opened, taken) => {
    // What the daemon's close does to an admitted request that has sent no event yet.
    taken.socket.destroy();
    if (!opened.sent.destroyed) await once(opened.sent, "close");
    return opened;
  });
  await close();
  if (restarts) await start();
  const { result, requests } = await daemonRequests(() => engineLink(first.endpoint, first).ingest(sessionStart(checkout)).then(
    answer => answer.deliveries,
    (error: unknown) => error,
  ));
  // With none, the failure a hook reads as no daemon listening (`unreachable`), as main's post after the lock met.
  expect(result).toEqual(restarts ? [] : expect.objectContaining({ code: "ENOENT", message: `connect ENOENT ${socketPath}` }));
  expect(requests).toEqual(restarts ? ["POST /events"] : []);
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
