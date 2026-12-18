import { mkdir, mkdtemp, realpath } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import type { AdapterEvent } from "../../../src/engine/index.js";
import { SessionEndScans } from "../../../src/runtime/daemon/session-end-scans.js";
import { ingestEngineEvent, startEngineService, type EngineRuntimeConfiguration, type EngineService } from "../../../src/runtime/engine-service.js";
import { testEmbedder } from "../../support/hook-events.js";
import { removeFolder } from "../../support/platform/remove-folder.js";
import { setUpTestRepository } from "../../support/repository-rules.js";
import { startTestRepository } from "../../support/started-repository.js";

const roots: string[] = [];
const services: EngineService[] = [];
afterEach(async () => {
  await Promise.all(services.splice(0).map(service => service.close()));
  await Promise.all(roots.splice(0).map(root => removeFolder(root)));
});

/**
 * An engine service over a checkout Rerail is set up and started in, whose sessions are suspended after a minute of
 * `clock` without an event, and whose sessions' ends ask `requested` for scans.
 */
async function service() {
  const root = await realpath(await mkdtemp(join(tmpdir(), "rerail-end-scan-")));
  roots.push(root);
  const databasePath = join(root, "rerail.sqlite");
  const checkout = join(root, "checkout");
  await mkdir(checkout);
  setUpTestRepository(checkout, {}, databasePath);
  startTestRepository(checkout, databasePath);
  const requested: string[] = [];
  const socketPath = process.platform === "win32" ? `\\\\.\\pipe\\rerail-end-scan-${process.pid}-${Date.now()}` : join(root, "engine.sock");
  const clock = { now: 1_000_000 };
  const engine = await startEngineService({
    socketPath, storageRoot: join(root, "state"), databasePath, embedder: testEmbedder, idleSessionMs: 60_000, now: () => clock.now, needsRoom: () => false,
    sessionEndScans: new SessionEndScans(async scanned => { requested.push(scanned); }),
  });
  services.push(engine);
  const configured = (change: Partial<EngineRuntimeConfiguration> = {}): EngineRuntimeConfiguration =>
    ({ storageRoot: join(root, "state"), modelPath: resolve("model"), databasePath, workspaceRoot: checkout, ...change });
  const session = { host: "claude-code" as const, sessionId: "s", cwd: checkout };
  const send = (event: AdapterEvent, configuration = configured()) => ingestEngineEvent({ socketPath }, event, configuration);
  const start = () => send({ kind: "session-start", eventId: "s:start", session });
  const end = (configuration = configured()) => send({ kind: "session-end", eventId: "s:end", sessionId: "s", session }, configuration);
  /** Lets the session go as quiet, and closes the runtime it used. */
  const quiet = async () => {
    clock.now += 60_000;
    await engine.closeIdleSessions();
    await engine.closeUnusedRuntimes();
  };
  return { root, checkout, engine, requested, start, end, quiet };
}

describe("the scan at the end of a session the engine service let go", () => {
  it("asks for the checkout of a quiet session that ends, opened again to end", async () => {
    const p = await service();
    await p.start();
    await p.quiet();
    await p.end();
    expect(p.requested).toEqual([p.checkout]);
  }, 30_000);

  // Its runtime cannot be made, so the service ends the suspended session's record itself.
  it("asks for the checkout of a quiet session whose end cannot open it again", async () => {
    const p = await service();
    await p.start();
    await p.quiet();
    const configuration = { storageRoot: join(p.root, "state"), modelPath: join(p.root, "removed-model"), databasePath: join(p.root, "rerail.sqlite"), workspaceRoot: p.checkout };
    await expect(p.end(configuration)).rejects.toThrow();
    expect(p.requested).toEqual([p.checkout]);
  }, 30_000);

  it("asks for nothing for a quiet session still suspended when the service closes", async () => {
    const p = await service();
    await p.start();
    await p.quiet();
    await services.splice(services.indexOf(p.engine), 1)[0]!.close();
    expect(p.requested).toEqual([]);
  }, 30_000);
});
