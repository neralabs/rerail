import { connect } from "node:net";
import { setTimeout as sleep } from "node:timers/promises";
import { expect, it } from "vitest";

import { startApiServer } from "../../src/api/server.js";

function reachable(port: number): Promise<boolean> {
  return new Promise(resolve => {
    const socket = connect(port, "127.0.0.1");
    socket.once("connect", () => { socket.end(); resolve(true); });
    socket.once("error", () => resolve(false));
  });
}

/** Waits for `port` to accept a connection, trying every 50 ms, for at most 10 s. */
async function waitForPort(port: number): Promise<void> {
  const started = Date.now();
  async function attempt(): Promise<void> {
    if (await reachable(port)) return;
    if (Date.now() - started > 10_000) throw new Error(`port ${port} did not open within 10 s`);
    await sleep(50);
    return attempt();
  }
  return attempt();
}

it("answers health checks once it listens", async () => {
  const server = await startApiServer({ port: 0 });
  try {
    await waitForPort(server.port);
    const response = await fetch(`http://127.0.0.1:${server.port}/health`);
    expect(response.status).toBe(200);
  } finally {
    await server.close();
  }
}, 60_000);
