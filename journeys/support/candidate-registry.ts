/**
 * The candidate registry: an npm registry proxy that forwards every request to the real registry and rewrites one
 * thing, the `latest` dist-tag of the packages a journey names. Tarballs, signatures (`/-/npm/v1/keys`) and
 * attestations are npmjs's own bytes, so `npm audit signatures` in a managed install still checks the real thing, and a
 * journey sees npm as it will be after a promotion (or as it is today) without publishing anything.
 *
 * Engine packages are not rewritten: core pins each at its own exact version, so no tag selects them.
 *
 * A journey can make it misbehave as npm sees a registry misbehave ({@link RegistryFault}), and reads the requests it
 * received, with when each came and when its answer ended.
 */
import { createServer, request as httpRequest, type IncomingHttpHeaders, type IncomingMessage, type OutgoingHttpHeaders, type Server, type ServerResponse } from "node:http";
import { request as httpsRequest } from "node:https";
import type { AddressInfo } from "node:net";
import { brotliDecompressSync, gunzipSync, inflateSync } from "node:zlib";

/**
 * How the registry misbehaves, for every request it receives from then on:
 * - `offline`: it takes the connection and the request and never answers, as a network that accepts packets but leads
 *   nowhere does (airplane Wi-Fi before you pay, #633);
 * - `error`: it drops the connection as each request arrives, so npm reads `ECONNRESET` (#557);
 * - `slow`: it answers as usual, each answer `delayMs` late (2 s unless set).
 */
export type RegistryFault = "offline" | "error" | "slow";

/** A request the registry received: when it came, and when its answer ended, or none while it has had none. */
export interface RegistryRequest {
  method: string;
  path: string;
  receivedAt: number;
  answeredAt?: number;
}

export interface CandidateRegistry {
  /** Where npm reaches it, with no trailing slash. */
  url: string;
  /** Sets `dist-tags.latest` of each named package (by npm name, `@neralabs/rerail`), replacing any earlier setting. */
  setLatest(versions: Record<string, string>): void;
  /**
   * Makes every later request meet `kind` ({@link RegistryFault}); `undefined` ends the fault. A request held `offline`
   * stays unanswered until the registry closes.
   */
  fault(kind: RegistryFault | undefined, options?: { delayMs?: number }): void;
  /** Every request received so far, in the order they came (`Date.now()` times). */
  requests(): readonly RegistryRequest[];
  close(): Promise<void>;
}

/** How late a `slow` registry answers, unless the fault says. */
const SLOW_DELAY_MS = 2_000;

const NPMJS = "https://registry.npmjs.org";

/** Headers that describe one hop's connection, not the message. */
const HOP_HEADERS = new Set(["connection", "keep-alive", "proxy-connection", "transfer-encoding", "upgrade", "te", "trailer"]);

/** A package name as npm writes it in a path: `name`, or `@scope/name`. */
const PACKAGE_NAME = /^(@[^/]+\/)?[^/@][^/]*$/u;

/** The package a packument request names (`/@scope%2fname`, `/@scope/name` or `/name`), or undefined for any other request. */
function packumentName(method: string | undefined, url: string): string | undefined {
  const path = decodeURIComponent((url.split("?")[0] ?? "").slice(1));
  return method === "GET" && PACKAGE_NAME.test(path) && !path.startsWith("-/") ? path : undefined;
}

function decompress(body: Buffer, encoding: string | undefined): Buffer {
  switch (encoding) {
    case undefined:
    case "identity":
      return body;
    case "gzip":
      return gunzipSync(body);
    case "br":
      return brotliDecompressSync(body);
    case "deflate":
      return inflateSync(body);
    default:
      throw new Error(`the upstream registry answered with content-encoding ${encoding}`);
  }
}

/** Request headers that let upstream answer 304: a rewritten packument must always be sent whole, or npm keeps its old `latest`. */
const CONDITIONAL_HEADERS = new Set(["if-none-match", "if-modified-since", "if-match", "if-unmodified-since", "if-range"]);

/** What a rewriting request leaves out: compression and conditions. */
const REWRITE_DROPPED = new Set(["accept-encoding", ...CONDITIONAL_HEADERS]);

/** The request's headers for upstream; `rewriting` asks for an uncompressed, unconditional answer we can change. */
function forwardedHeaders(headers: IncomingHttpHeaders, host: string, rewriting: boolean): OutgoingHttpHeaders {
  const kept: OutgoingHttpHeaders = {};
  for (const [name, value] of Object.entries(headers)) {
    if (HOP_HEADERS.has(name) || name === "host" || (rewriting && REWRITE_DROPPED.has(name))) continue;
    kept[name] = value;
  }
  kept.host = host;
  return kept;
}

/** Starts the registry on a free local port. `upstream` is the registry it forwards to (default npmjs). */
export async function startCandidateRegistry(options: { upstream?: string } = {}): Promise<CandidateRegistry> {
  const upstream = new URL(options.upstream ?? NPMJS);
  const send = upstream.protocol === "https:" ? httpsRequest : httpRequest;
  const latest = new Map<string, string>();
  const sockets = new Set<import("node:net").Socket>();
  const received: RegistryRequest[] = [];
  let fault: { kind: RegistryFault; delayMs: number } | undefined;

  function fail(response: ServerResponse, error: unknown): void {
    const message = error instanceof Error ? error.message : String(error);
    if (response.headersSent) response.destroy();
    else response.writeHead(502, { "content-type": "text/plain" }).end(`candidate registry: ${message}`);
  }

  /** The upstream's answer to `incoming`, with its body whole in memory; for a packument we rewrite. */
  function packument(incoming: IncomingMessage, response: ServerResponse, name: string, version: string): void {
    const upstreamRequest = send(
      { protocol: upstream.protocol, hostname: upstream.hostname, port: upstream.port, method: "GET", path: incoming.url ?? "/", headers: forwardedHeaders(incoming.headers, upstream.host, true) },
      (answer) => {
        const chunks: Buffer[] = [];
        answer.on("data", (chunk: Buffer) => chunks.push(chunk));
        answer.on("error", (error) => fail(response, error));
        answer.on("end", () => {
          try {
            const raw = Buffer.concat(chunks);
            const headers: OutgoingHttpHeaders = {};
            for (const [header, value] of Object.entries(answer.headers)) if (!HOP_HEADERS.has(header)) headers[header] = value;
            if (answer.statusCode !== 200) {
              response.writeHead(answer.statusCode ?? 502, headers).end(raw);
              return;
            }
            const document = JSON.parse(decompress(raw, answer.headers["content-encoding"]).toString("utf8")) as { "dist-tags"?: Record<string, string>; versions?: Record<string, unknown> };
            if (document.versions?.[version] === undefined) throw new Error(`${name} has no version ${version} to make latest`);
            document["dist-tags"] = { ...document["dist-tags"], latest: version };
            const body = Buffer.from(JSON.stringify(document));
            // The body changed: its length, encoding and entity tag no longer describe it.
            delete headers["content-encoding"];
            delete headers.etag;
            delete headers["last-modified"];
            // Never cached: the next `setLatest` must show on npm's next request.
            headers["cache-control"] = "no-cache, no-store";
            headers["content-length"] = body.length;
            response.writeHead(200, headers).end(body);
          } catch (error) {
            fail(response, error);
          }
        });
      },
    );
    upstreamRequest.on("error", (error) => fail(response, error));
    upstreamRequest.end();
  }

  /** Everything else: the upstream's answer streamed back untouched, so tarballs and signatures keep their bytes. */
  function passThrough(incoming: IncomingMessage, response: ServerResponse): void {
    const upstreamRequest = send(
      { protocol: upstream.protocol, hostname: upstream.hostname, port: upstream.port, method: incoming.method, path: incoming.url ?? "/", headers: forwardedHeaders(incoming.headers, upstream.host, false) },
      (answer) => {
        const headers: OutgoingHttpHeaders = {};
        for (const [header, value] of Object.entries(answer.headers)) if (!HOP_HEADERS.has(header)) headers[header] = value;
        response.writeHead(answer.statusCode ?? 502, headers);
        answer.pipe(response);
        answer.on("error", () => response.destroy());
      },
    );
    upstreamRequest.on("error", (error) => fail(response, error));
    incoming.pipe(upstreamRequest);
  }

  function answer(incoming: IncomingMessage, response: ServerResponse): void {
    try {
      const name = packumentName(incoming.method, incoming.url ?? "/");
      const version = name === undefined ? undefined : latest.get(name);
      if (name !== undefined && version !== undefined) packument(incoming, response, name, version);
      else passThrough(incoming, response);
    } catch (error) {
      fail(response, error);
    }
  }

  const server: Server = createServer((incoming, response) => {
    const request: RegistryRequest = { method: incoming.method ?? "GET", path: incoming.url ?? "/", receivedAt: Date.now() };
    received.push(request);
    response.on("finish", () => {
      request.answeredAt = Date.now();
    });
    const now = fault;
    if (now?.kind === "offline") return;
    if (now?.kind === "error") return void incoming.socket.destroy();
    if (now?.kind === "slow") return void setTimeout(() => answer(incoming, response), now.delayMs);
    answer(incoming, response);
  });
  server.on("connection", (socket) => {
    sockets.add(socket);
    socket.on("close", () => sockets.delete(socket));
  });
  await new Promise<void>((resolve, reject) => {
    server.once("error", reject);
    server.listen(0, "127.0.0.1", () => resolve());
  });

  return {
    url: `http://127.0.0.1:${(server.address() as AddressInfo).port}`,
    setLatest(versions) {
      latest.clear();
      for (const [name, version] of Object.entries(versions)) latest.set(name, version);
    },
    fault(kind, options = {}) {
      fault = kind === undefined ? undefined : { kind, delayMs: options.delayMs ?? SLOW_DELAY_MS };
    },
    requests: () => received,
    close: () =>
      new Promise<void>((resolve) => {
        server.close(() => resolve());
        for (const socket of sockets) socket.destroy();
      }),
  };
}
