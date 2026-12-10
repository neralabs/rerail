import { createConnection } from "node:net";
import { expect, it } from "vitest";
import { startEngineServer } from "../../src/runtime/engine-server.js";

const ANSWER_TIMEOUT_MS = 5_000;

it("answers a health request over its socket", async () => {
  const server = await startEngineServer();
  const socket = createConnection(server.socketPath);
  try {
    socket.write("GET /health HTTP/1.1\r\nHost: localhost\r\n\r\n");
    const reply = await new Promise<string>((resolve, reject) => {
      const deadline = setTimeout(() => reject(new Error("no answer")), ANSWER_TIMEOUT_MS);
      socket.once("data", data => {
        clearTimeout(deadline);
        resolve(String(data));
      });
      socket.once("error", reject);
    });
    expect(reply).toMatch(/^HTTP\/1\.1 200/u);
  } finally {
    socket.destroy();
    await server.close();
  }
});
