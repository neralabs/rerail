import { createServer as createHttpServer, type IncomingMessage, type ServerResponse } from "node:http";
import { connect, createServer as createNetServer, type AddressInfo, type Socket } from "node:net";
import { mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { KeepAliveHttpClient, httpRequestOverNet } from "../../../src/runtime/daemon/http-over-net.js";
import { removeFolderSync } from "../../support/platform/remove-folder.js";

const closers: Array<() => Promise<void> | void> = [];
const dirs: string[] = [];

afterEach(async () => {
  for (const close of closers.splice(0).reverse()) await close();
  for (const dir of dirs.splice(0)) removeFolderSync(dir);
});

function tempDir(): string {
  const dir = mkdtempSync(join(tmpdir(), "rerail-http-net-"));
  dirs.push(dir);
  return dir;
}

async function startTcpHttp(handler: (req: IncomingMessage, res: ServerResponse) => void): Promise<{ port: number; connections: () => number }> {
  const sockets = new Set<Socket>();
  const server = createHttpServer((req, res) => {
    sockets.add(req.socket);
    handler(req, res);
  });
  await new Promise<void>(resolve => server.listen(0, "127.0.0.1", resolve));
  closers.push(async () => {
    server.closeAllConnections();
    await new Promise<void>(resolve => server.close(() => resolve()));
  });
  return { port: (server.address() as AddressInfo).port, connections: () => sockets.size };
}

describe("httpRequestOverNet and KeepAliveHttpClient", () => {
  it("handles Content-Length, chunked, 204 empty, and UTF-8 bodies over loopback TCP", async () => {
    const { port } = await startTcpHttp((req, res) => {
      if (req.url === "/utf8") {
        const body = JSON.stringify({ greeting: "héllo 🚀", auth: req.headers["x-token"] });
        res.writeHead(200, { "content-type": "application/json", "content-length": Buffer.byteLength(body) });
        res.end(body);
        return;
      }
      if (req.url === "/chunked") {
        res.writeHead(201, { "transfer-encoding": "chunked" });
        res.write("hello ");
        res.write("chunked ");
        res.end("world");
        return;
      }
      if (req.url === "/empty") {
        res.writeHead(204);
        res.end();
        return;
      }
      res.writeHead(404).end("nope");
    });

    const utf8 = await httpRequestOverNet({
      target: { host: "127.0.0.1", port },
      method: "GET",
      path: "/utf8",
      headers: { "x-token": "secret" },
    });
    expect(utf8.status).toBe(200);
    expect(JSON.parse(utf8.body.toString("utf8"))).toEqual({ greeting: "héllo 🚀", auth: "secret" });

    const chunked = await httpRequestOverNet({
      target: { host: "127.0.0.1", port },
      method: "GET",
      path: "/chunked",
    });
    expect(chunked.status).toBe(201);
    expect(chunked.body.toString("utf8")).toBe("hello chunked world");

    const empty = await httpRequestOverNet({
      target: { host: "127.0.0.1", port },
      method: "GET",
      path: "/empty",
    });
    expect(empty.status).toBe(204);
    expect(empty.body.byteLength).toBe(0);
  });

  it("reuses one keep-alive connection over a Unix socket and reconnects when the server closes it", async () => {
    const socketPath = join(tempDir(), "engine.sock");
    const sockets = new Set<Socket>();
    let count = 0;
    const server = createHttpServer((req, res) => {
      sockets.add(req.socket);
      count += 1;
      const chunks: Buffer[] = [];
      req.on("data", chunk => chunks.push(chunk as Buffer));
      req.on("end", () => {
        const body = Buffer.concat(chunks).toString("utf8");
        if (count === 2) res.setHeader("connection", "close");
        res.end(JSON.stringify({ count, echo: body }));
      });
    });
    await new Promise<void>(resolve => server.listen(socketPath, resolve));
    closers.push(async () => {
      server.closeAllConnections();
      await new Promise<void>(resolve => server.close(() => resolve()));
    });

    const client = new KeepAliveHttpClient({ socketPath });
    let wroteFirst = false;
    const first = await client.request({
      method: "POST",
      path: "/events",
      body: "one",
      onWritten: () => { wroteFirst = true; },
    });
    const second = await client.request({ method: "POST", path: "/events", body: "two" });
    expect(wroteFirst).toBe(true);
    expect(JSON.parse(first.body.toString("utf8"))).toEqual({ count: 1, echo: "one" });
    expect(JSON.parse(second.body.toString("utf8"))).toEqual({ count: 2, echo: "two" });
    expect(sockets.size).toBe(1);

    // After server sent Connection: close on response 2, request 3 transparently opens a fresh socket.
    const third = await client.request({ method: "POST", path: "/events", body: "three" });
    expect(JSON.parse(third.body.toString("utf8"))).toEqual({ count: 3, echo: "three" });
    expect(sockets.size).toBe(2);
    client.close();
  });

  it("enforces maxBytes, timeoutMs, AbortSignal, pre-connected sockets, and preserves ENOENT codes", async () => {
    const { port } = await startTcpHttp((req, res) => {
      if (req.url === "/big") {
        res.writeHead(200, { "transfer-encoding": "chunked" });
        res.write("x".repeat(200));
        res.end();
        return;
      }
      if (req.url === "/slow") {
        // Never responds.
        return;
      }
      res.writeHead(200, { "content-length": 2 }).end("ok");
    });

    await expect(httpRequestOverNet({
      target: { host: "127.0.0.1", port },
      method: "GET",
      path: "/big",
      maxBytes: 64,
    })).rejects.toThrow(/exceeds/u);

    await expect(httpRequestOverNet({
      target: { host: "127.0.0.1", port },
      method: "GET",
      path: "/slow",
      timeoutMs: 40,
    })).rejects.toThrow(/timed out/u);

    const abort = new AbortController();
    setTimeout(() => abort.abort(new Error("cancelled")), 25);
    await expect(httpRequestOverNet({
      target: { host: "127.0.0.1", port },
      method: "GET",
      path: "/slow",
      signal: abort.signal,
    })).rejects.toThrow(/cancelled/u);

    // Pre-connected raw socket works (used for Windows named pipes).
    const raw = createNetServer(sock => {
      sock.once("data", () => {
        sock.end("HTTP/1.1 200 OK\r\nConnection: close\r\n\r\neof-body");
      });
    });
    await new Promise<void>(resolve => raw.listen(0, "127.0.0.1", resolve));
    closers.push(async () => new Promise<void>(resolve => raw.close(() => resolve())));
    const rawPort = (raw.address() as AddressInfo).port;
    const preconnected = connect({ host: "127.0.0.1", port: rawPort });
    await new Promise<void>(resolve => preconnected.once("connect", resolve));
    const eofResp = await httpRequestOverNet({
      target: { socket: preconnected },
      method: "POST",
      path: "/proof",
      headers: { host: "localhost" },
    });
    expect(eofResp.status).toBe(200);
    expect(eofResp.body.toString("utf8")).toBe("eof-body");

    // Missing Unix socket preserves ENOENT error code for unreachable().
    const missing = join(tempDir(), "absent.sock");
    await expect(httpRequestOverNet({
      target: { socketPath: missing },
      method: "POST",
      path: "/events",
    })).rejects.toMatchObject({ code: "ENOENT" });
  });
});
