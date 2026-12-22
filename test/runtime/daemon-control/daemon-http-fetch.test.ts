import { subscribe, unsubscribe } from "node:diagnostics_channel";
import { once } from "node:events";
import { createServer } from "node:http";
import type { AddressInfo } from "node:net";
import { expect, it, vi } from "vitest";
import { daemonFetch } from "../../../src/runtime/daemon-control.js";

it("reads an HTTP daemon's answer without starting a fetch request", async () => {
  const server = createServer((request, response) => response.end(JSON.stringify({ path: request.url })));
  await once(server.listen(0, "127.0.0.1"), "listening");
  const fetchRequest = vi.fn();
  subscribe("undici:request:create", fetchRequest);
  try {
    const url = `http://127.0.0.1:${(server.address() as AddressInfo).port}/`;
    const response = await daemonFetch({ url })(new URL("/healthz", url), { signal: AbortSignal.timeout(5_000) });
    expect(await response.json()).toEqual({ path: "/healthz" });
    expect(fetchRequest).not.toHaveBeenCalled();
  } finally {
    unsubscribe("undici:request:create", fetchRequest);
    server.closeAllConnections();
    await once(server.close(), "close");
  }
});
