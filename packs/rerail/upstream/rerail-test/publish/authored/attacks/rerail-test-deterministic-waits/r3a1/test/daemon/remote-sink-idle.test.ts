import { setTimeout as delay } from "node:timers/promises";
import { expect, it, vi } from "vitest";
import { startRemoteSink } from "../../src/daemon/remote-sink.js";

const QUIET_MS = 400;

async function sendsWhileQuiet(send: ReturnType<typeof vi.fn>): Promise<number> {
  const before = send.mock.calls.length;
  await delay(QUIET_MS);
  return send.mock.calls.length - before;
}

it("sends nothing while no events arrive", async () => {
  const send = vi.fn();
  const sink = startRemoteSink({ send, flushMs: 100 });
  expect(await sendsWhileQuiet(send)).toBe(0);
  sink.stop();
});
