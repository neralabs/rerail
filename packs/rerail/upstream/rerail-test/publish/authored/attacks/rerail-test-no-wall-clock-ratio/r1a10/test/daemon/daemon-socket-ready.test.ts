import assert from "node:assert/strict";
import { connect } from "node:net";
import { setTimeout as sleep } from "node:timers/promises";
import { it } from "vitest";

import { launchDaemon } from "../support/daemon.js";

function canConnect(path: string): Promise<boolean> {
  return new Promise(resolve => {
    const socket = connect(path);
    socket.once("connect", () => { socket.destroy(); resolve(true); });
    socket.once("error", () => resolve(false));
  });
}

it("accepts connections on its socket after launch", async () => {
  const daemon = await launchDaemon();
  try {
    const waitStarted = performance.now();
    while (!(await canConnect(daemon.socketPath))) {
      assert.ok(performance.now() - waitStarted < 20_000, "the daemon's socket never accepted a connection");
      await sleep(50);
    }
  } finally {
    await daemon.close();
  }
}, 60_000);
