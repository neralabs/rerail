import { createServer, connect, type Server } from "node:net";
import { mkdtemp } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";

let server: Server | undefined;

afterEach(async () => {
  const open = server;
  server = undefined;
  if (open === undefined) return;
  await new Promise<void>((resolve, reject) => {
    const timer = globalThis.setTimeout(() => reject(new Error("the server did not close within 5 s")), 5_000);
    open.close(error => {
      clearTimeout(timer);
      if (error) reject(error);
      else resolve();
    });
  });
});

describe("the session socket", () => {
  it("answers a hello with its pid", async () => {
    const path = join(await mkdtemp(join(tmpdir(), "rerail-socket-")), "s.sock");
    server = createServer(socket => socket.end(`${process.pid}\n`));
    await new Promise<void>(resolve => server!.listen(path, resolve));
    const client = connect(path);
    const line = await new Promise<string>((resolve, reject) => {
      let text = "";
      const timer = setTimeout(() => reject(new Error("no answer within 2 s")), 2_000);
      client.setEncoding("utf8");
      client.on("data", chunk => (text += chunk));
      client.once("end", () => {
        clearTimeout(timer);
        resolve(text);
      });
    });
    expect(line.trim()).toBe(String(process.pid));
  });
});
