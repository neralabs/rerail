/**
 * The candidate registry: an npm registry proxy that forwards every request to the real registry and rewrites one
 * thing, the dist-tags (`latest`, or a channel's) of the packages a journey names. Tarballs, signatures (`/-/npm/v1/keys`) and
 * attestations are npmjs's own bytes, so `npm audit signatures` in a managed install still checks the real thing, and a
 * journey sees npm as it will be after a promotion (or as it is today) without publishing anything.
 *
 * Engine packages are not rewritten: core pins each at its own exact version, so no tag selects them.
 *
 * Given a local build (local-build.ts), it also serves the build's packages as npmjs would once they are published to
 * `next`: each one's version in its packument, its tarball, and the key its signature verifies with among npmjs's own.
 * Everything else is still npmjs's.
 *
 * A journey can make it misbehave as npm sees a registry misbehave ({@link RegistryFault}), and reads the requests it
 * received, with when each came and when its answer ended.
 */
import { createServer, request as httpRequest, type IncomingHttpHeaders, type IncomingMessage, type OutgoingHttpHeaders, type Server, type ServerResponse } from "node:http";
import { request as httpsRequest } from "node:https";
import type { AddressInfo } from "node:net";
import { createReadStream } from "node:fs";
import { brotliDecompressSync, gunzipSync, inflateSync } from "node:zlib";
import { tarballPath, withBuildKey, withBuildVersion, type BuildPackage, type LocalBuild, type PackumentDocument } from "./local-build.js";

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
   * Sets `dist-tags[tag]` of each named package, replacing any earlier setting of that tag, as `setLatest` sets
   * `latest`: a channel (`next`, `canary`) a journey updates on then names the candidate.
   */
  setTag(tag: string, versions: Record<string, string>): void;
  /**
   * Makes every later request meet `kind` ({@link RegistryFault}); `undefined` ends the fault. A request held `offline`
   * stays unanswered until the registry closes.
   */
  fault(kind: RegistryFault | undefined, options?: { delayMs?: number }): void;
  /** Every request received so far, in the order they came (times of the registry's {@link RegistryClock}). */
  requests(): readonly RegistryRequest[];
  close(): Promise<void>;
}

/** Where the registry reads the time, and how it holds a `slow` answer back: the system's, unless a test gives its own. */
export interface RegistryClock {
  now(): number;
  /** Runs `run` once `ms` have passed. */
  after(ms: number, run: () => void): void;
}

const SYSTEM_CLOCK: RegistryClock = {
  now: () => Date.now(),
  after: (ms, run) => void setTimeout(run, ms),
};

/** How late a `slow` registry answers, unless the fault says. */
const SLOW_DELAY_MS = 2_000;

const NPMJS = "https://registry.npmjs.org";

/** Headers that describe one hop's connection, not the message. */
const HOP_HEADERS = new Set(["connection", "keep-alive", "proxy-connection", "transfer-encoding", "upgrade", "te", "trailer"]);

/** A package name as npm writes it in a path: `name`, or `@scope/name`. */
const PACKAGE_NAME = /^(@[^/]+\/)?[^/@][^/]*$/u;

/** Where a registry lists the keys it signs its packages with. */
const KEYS_PATH = "/-/npm/v1/keys";

/** The path a request names, decoded, without its query. */
function requestPath(url: string): string {
  return decodeURIComponent(url.split("?")[0] ?? "");
}

/** The package a packument request names (`/@scope%2fname`, `/@scope/name` or `/name`), or undefined for any other request. */
function packumentName(method: string | undefined, url: string): string | undefined {
  const path = requestPath(url).slice(1);
  return method === "GET" && PACKAGE_NAME.test(path) && !path.startsWith("-/") ? path : undefined;
}

/** `document` with dist-tag `tag` naming `version`, which the packument must hold. */
function withTag(document: PackumentDocument, name: string, tag: string, version: string): PackumentDocument {
  if (document.versions?.[version] === undefined) throw new Error(`${name} has no version ${version} to make ${tag}`);
  return { ...document, "dist-tags": { ...document["dist-tags"], [tag]: version } };
}

/**
 * A change to the JSON the upstream answers a request with. `absentOk` says the upstream may have no such document
 * (404), and the change then starts from none: a package of a local build that npmjs has never held.
 */
interface Rewrite {
  change(document: PackumentDocument | undefined): object;
  absentOk: boolean;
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

/** The headers of the upstream's `answer` that are passed on: all but the hop-by-hop ones. */
function answerHeaders(answer: IncomingMessage): OutgoingHttpHeaders {
  const headers: OutgoingHttpHeaders = {};
  for (const [header, value] of Object.entries(answer.headers)) if (!HOP_HEADERS.has(header)) headers[header] = value;
  return headers;
}

/** `headers` for the rewritten `body`; `absent` says the upstream had no document, so no JSON content type to keep. */
function rewrittenHeaders(headers: OutgoingHttpHeaders, body: Buffer, absent: boolean): OutgoingHttpHeaders {
  const kept = { ...headers };
  // The body changed: its length, encoding and entity tag no longer describe it.
  delete kept["content-encoding"];
  delete kept.etag;
  delete kept["last-modified"];
  // Never cached: the next `setLatest` must show on npm's next request.
  kept["cache-control"] = "no-cache, no-store";
  kept["content-length"] = body.length;
  if (absent) kept["content-type"] = "application/json";
  return kept;
}

/**
 * What the registry answers in place of the upstream's `answer`, whose body is `raw`: the document changed by
 * `rewrite`, or the answer as it came when it is no document (an error, or a 404 the rewrite does not allow).
 */
function rewrittenAnswer(answer: IncomingMessage, raw: Buffer, rewrite: Rewrite): { status: number; headers: OutgoingHttpHeaders; body: Buffer } {
  const status = answer.statusCode ?? 502;
  const headers = answerHeaders(answer);
  const absent = status === 404 && rewrite.absentOk;
  if (status !== 200 && !absent) return { status, headers, body: raw };
  const document = absent ? undefined : (JSON.parse(decompress(raw, answer.headers["content-encoding"]).toString("utf8")) as PackumentDocument);
  const body = Buffer.from(JSON.stringify(rewrite.change(document)));
  return { status: 200, headers: rewrittenHeaders(headers, body, absent), body };
}

/**
 * Starts the registry on a free local port. `upstream` is the registry it forwards to (default npmjs), and `build` a
 * local build whose packages it serves too. `clock` times the requests and holds `slow` answers (the system's by default).
 */
export async function startCandidateRegistry(options: { upstream?: string; build?: LocalBuild | undefined; clock?: RegistryClock | undefined } = {}): Promise<CandidateRegistry> {
  const upstream = new URL(options.upstream ?? NPMJS);
  const clock = options.clock ?? SYSTEM_CLOCK;
  const build = options.build;
  const built = new Map<string, BuildPackage>((build?.packages ?? []).map((each) => [each.name, each]));
  const tarballs = new Map<string, BuildPackage>((build?.packages ?? []).map((each) => [tarballPath(each), each]));
  const builtAt = build?.indexedAt ?? "";
  const send = upstream.protocol === "https:" ? httpsRequest : httpRequest;
  /** Each dist-tag set, with the version it names for each package. */
  const tags = new Map<string, Map<string, string>>();
  const sockets = new Set<import("node:net").Socket>();
  const received: RegistryRequest[] = [];
  let fault: { kind: RegistryFault; delayMs: number } | undefined;

  function fail(response: ServerResponse, error: unknown): void {
    const message = error instanceof Error ? error.message : String(error);
    if (response.headersSent) response.destroy();
    else response.writeHead(502, { "content-type": "text/plain" }).end(`candidate registry: ${message}`);
  }

  /** The upstream's JSON answer to `incoming`, with its body whole in memory, changed by `rewrite` and sent whole. */
  function rewritten(incoming: IncomingMessage, response: ServerResponse, rewrite: Rewrite): void {
    const upstreamRequest = send(
      { protocol: upstream.protocol, hostname: upstream.hostname, port: upstream.port, method: "GET", path: incoming.url ?? "/", headers: forwardedHeaders(incoming.headers, upstream.host, true) },
      (answer) => {
        const chunks: Buffer[] = [];
        answer.on("data", (chunk: Buffer) => chunks.push(chunk));
        answer.on("error", (error) => fail(response, error));
        answer.on("end", () => {
          try {
            const { status, headers, body } = rewrittenAnswer(answer, Buffer.concat(chunks), rewrite);
            response.writeHead(status, headers).end(body);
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
        response.writeHead(answer.statusCode ?? 502, answerHeaders(answer));
        answer.pipe(response);
        answer.on("error", () => response.destroy());
      },
    );
    upstreamRequest.on("error", (error) => fail(response, error));
    incoming.pipe(upstreamRequest);
  }

  /** The change to the packument of `name`: the build's version of it added, then each tag set, where either applies. */
  function packumentRewrite(name: string): Rewrite | undefined {
    const own = built.get(name);
    const moved = [...tags].flatMap(([tag, versions]) => {
      const version = versions.get(name);
      return version === undefined ? [] : [[tag, version] as const];
    });
    if (own === undefined && moved.length === 0) return undefined;
    return {
      absentOk: own !== undefined,
      change(document) {
        const held = own === undefined ? (document ?? {}) : withBuildVersion(document, own, builtAt);
        return moved.reduce((changed, [tag, version]) => withTag(changed, name, tag, version), held);
      },
    };
  }

  /** How the answer to `incoming` is changed, or undefined when it is the upstream's own. */
  function rewriteOf(incoming: IncomingMessage): Rewrite | undefined {
    if (incoming.method !== "GET") return undefined;
    const url = incoming.url ?? "/";
    if (build !== undefined && requestPath(url) === KEYS_PATH) return { absentOk: true, change: (listed) => withBuildKey(listed as { keys?: unknown[] } | undefined, build.key) };
    const name = packumentName(incoming.method, url);
    return name === undefined ? undefined : packumentRewrite(name);
  }

  /** A tarball of the local build, sent from its file: no registry has it. */
  function sendTarball(incoming: IncomingMessage, response: ServerResponse, own: BuildPackage): void {
    response.writeHead(200, { "content-type": "application/octet-stream", "content-length": own.size });
    if (incoming.method === "HEAD") return void response.end();
    createReadStream(own.file).on("error", (error) => fail(response, error)).pipe(response);
  }

  function answer(incoming: IncomingMessage, response: ServerResponse): void {
    try {
      const reading = incoming.method === "GET" || incoming.method === "HEAD";
      const own = reading ? tarballs.get(requestPath(incoming.url ?? "/")) : undefined;
      const rewrite = rewriteOf(incoming);
      if (own !== undefined) sendTarball(incoming, response, own);
      else if (rewrite !== undefined) rewritten(incoming, response, rewrite);
      else passThrough(incoming, response);
    } catch (error) {
      fail(response, error);
    }
  }

  const server: Server = createServer((incoming, response) => {
    const request: RegistryRequest = { method: incoming.method ?? "GET", path: incoming.url ?? "/", receivedAt: clock.now() };
    received.push(request);
    response.on("finish", () => {
      request.answeredAt = clock.now();
    });
    const now = fault;
    if (now?.kind === "offline") return;
    if (now?.kind === "error") return void incoming.socket.destroy();
    if (now?.kind === "slow") return clock.after(now.delayMs, () => answer(incoming, response));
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
      tags.set("latest", new Map(Object.entries(versions)));
    },
    setTag(tag, versions) {
      tags.set(tag, new Map(Object.entries(versions)));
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
