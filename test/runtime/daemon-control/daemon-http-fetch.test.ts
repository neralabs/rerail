import { createServer, type RequestListener, type Server } from "node:http";
import { createRequire } from "node:module";
import type { AddressInfo } from "node:net";
import { afterEach, describe, expect, it, vi } from "vitest";
import { daemonFetch } from "../../../src/runtime/daemon-control.js";

const servers: Server[] = [];

async function startServer(
  handler: RequestListener,
): Promise<{ url: string; server: Server }> {
  const server = createServer(handler);
  servers.push(server);
  await new Promise<void>(resolve => server.listen(0, "127.0.0.1", resolve));
  const { port } = server.address() as AddressInfo;
  return { url: `http://127.0.0.1:${port}/`, server };
}

afterEach(async () => {
  vi.unstubAllGlobals();
  await Promise.all(servers.splice(0).map(s => new Promise<void>(resolve => s.close(() => resolve()))));
});

describe("daemonFetch over node:http", () => {
  it("routes unmocked http: requests through node:http without calling globalThis.fetch", async () => {
    const { url } = await startServer((req, res) => {
      res.writeHead(200, { "content-type": "application/json", "x-echo-auth": String(req.headers["x-rerail-access"] ?? "") });
      res.end(JSON.stringify({ ok: true, path: req.url }));
    });

    const nodeHttp = createRequire(import.meta.url)("node:http") as typeof import("node:http");
    const requestSpy = vi.spyOn(nodeHttp, "request");
    try {
      const transport = daemonFetch({ url });
      expect(transport).not.toBe(globalThis.fetch);
      const response = await transport(new URL("/healthz", url), {
        headers: { "x-rerail-access": "tok-123" },
        redirect: "error",
      });
      expect(requestSpy).toHaveBeenCalledTimes(1);
      expect(response.ok).toBe(true);
      expect(response.status).toBe(200);
      expect(response.headers.get("x-echo-auth")).toBe("tok-123");
      expect(await response.json()).toEqual({ ok: true, path: "/healthz" });
    } finally {
      requestSpy.mockRestore();
    }
  });

  it("supports streaming body.getReader(), POST bodies, empty statuses, redirect errors and AbortSignal", async () => {
    const { url } = await startServer((req, res) => {
      if (req.url === "/stream") {
        res.writeHead(200, { "content-type": "application/json" });
        res.write('{"part":1,');
        res.end('"part2":2}');
        return;
      }
      if (req.url === "/echo" && req.method === "POST") {
        const chunks: Buffer[] = [];
        req.on("data", (c: Buffer) => chunks.push(c));
        req.on("end", () => {
          res.writeHead(201, { "content-type": "text/plain" });
          res.end(Buffer.concat(chunks).toString("utf8"));
        });
        return;
      }
      if (req.url === "/empty") {
        res.writeHead(204);
        res.end();
        return;
      }
      if (req.url === "/redirect") {
        res.writeHead(302, { location: "/other" });
        res.end();
        return;
      }
      if (req.url === "/slow") {
        setTimeout(() => {
          if (!res.writableEnded) {
            res.writeHead(200);
            res.end("late");
          }
        }, 5_000).unref();
      }
    });

    const transport = daemonFetch({ url });

    // ReadableStream-style reader used by session-presentation.ts
    const streamed = await transport(new URL("/stream", url), {});
    expect(streamed.body).not.toBeNull();
    const reader = streamed.body!.getReader();
    const parts: Uint8Array[] = [];
    for (;;) {
      const next = await reader.read();
      if (next.done) break;
      parts.push(next.value);
    }
    reader.releaseLock();
    expect(JSON.parse(Buffer.concat(parts).toString("utf8"))).toEqual({ part: 1, part2: 2 });

    // POST body + text()
    const posted = await transport(new URL("/echo", url), { method: "POST", body: "hello-daemon", headers: { "content-type": "text/plain" } });
    expect(posted.status).toBe(201);
    expect(await posted.text()).toBe("hello-daemon");

    // 204 null body
    const empty = await transport(new URL("/empty", url), {});
    expect(empty.status).toBe(204);
    expect(empty.body).toBeNull();

    // redirect: "error" refuses 3xx
    await expect(transport(new URL("/redirect", url), { redirect: "error" })).rejects.toThrow(/redirect/iu);

    // AbortSignal cancels an in-flight request
    const ac = new AbortController();
    const pending = transport(new URL("/slow", url), { signal: ac.signal });
    ac.abort(new Error("cancelled"));
    await expect(pending).rejects.toThrow();
  });

  it("still respects a stubbed globalThis.fetch in tests", async () => {
    const stub = vi.fn(async () => new Response(JSON.stringify({ stubbed: true }), { status: 200 }));
    vi.stubGlobal("fetch", stub);
    const transport = daemonFetch({ url: "http://127.0.0.1:4737/" });
    const resp = await transport(new URL("http://127.0.0.1:4737/healthz"), {});
    expect(stub).toHaveBeenCalledTimes(1);
    expect(await resp.json()).toEqual({ stubbed: true });
  });

  it("refuses https: without a certificate fingerprint", async () => {
    const transport = daemonFetch({ url: "https://127.0.0.1:4737/" });
    await expect(transport(new URL("https://127.0.0.1:4737/healthz"), {})).rejects.toThrow(/fingerprint/iu);
  });

  it("avoids top-level ESM imports of node:http, node:https and node:tls in daemon-control and engine-proof", async () => {
    const { readFileSync } = await import("node:fs");
    for (const file of [
      "src/runtime/daemon-control.ts",
      "src/runtime/daemon/engine-proof.ts",
      "src/runtime/daemon/engine-link.ts",
      "src/runtime/engine-service.ts",
    ]) {
      const source = readFileSync(file, "utf8");
      // Only `import type` may reference node:http/https/tls at top level; runtime loads go through createRequire.
      const runtimeImports = source.match(/^import\s+(?!type\b)[^;\n]*from\s+"node:(?:http|https|tls)"/gmu) ?? [];
      expect(runtimeImports, file).toEqual([]);
    }
  });
});
