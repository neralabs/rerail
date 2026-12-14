import type { IncomingMessage } from "node:http";
import type { Agent as HttpsAgentType, RequestOptions as HttpsRequestOptions } from "node:https";
import type { Duplex } from "node:stream";
import type { ConnectionOptions } from "node:tls";
import type { DaemonFetch } from "./daemon-read.js";

/** Statuses whose response has no body, which `Response` refuses one for. */
const NULL_BODY_STATUSES: ReadonlySet<number> = new Set([101, 103, 204, 205, 304]);

/**
 * Loads `node:https`, `node:tls`, and `node:stream` on first HTTPS use via `getBuiltinModule`
 * so plain HTTP hook processes never evaluate TLS builtins even in single-file bundles.
 */
function loadHttpsBuiltins() {
  const https = process.getBuiltinModule("node:https") as typeof import("node:https");
  const tls = process.getBuiltinModule("node:tls") as typeof import("node:tls");
  const stream = process.getBuiltinModule("node:stream") as typeof import("node:stream");
  return { https, tls, stream };
}

/**
 * An https agent that hands the request a TLS connection only once the daemon has presented the certificate whose
 * fingerprint is pinned: the CA chain and the name are not checked (a self-signed certificate for `0.0.0.0` is the
 * usual case), the exact certificate is. Nothing, the capability included, is written before the check passes.
 */
function pinnedAgent(fingerprint256: string): HttpsAgentType {
  const { https, tls } = loadHttpsBuiltins();
  class PinnedDaemonAgent extends https.Agent {
    override createConnection(options: HttpsRequestOptions, callback?: (error: Error | null, stream: Duplex) => void): undefined {
      const socket = tls.connect({ ...options, rejectUnauthorized: false } as ConnectionOptions);
      const fail = (error: Error): void => {
        socket.destroy();
        callback?.(error, socket);
      };
      socket.once("error", fail);
      socket.once("secureConnect", () => {
        socket.off("error", fail);
        const presented = socket.getPeerCertificate().fingerprint256;
        if (presented !== fingerprint256) {
          fail(new Error(`Rerail daemon presented TLS certificate ${presented}, not the ${fingerprint256} daemon.json pins; nothing was sent`));
          return;
        }
        callback?.(null, socket);
      });
      return undefined;
    }
  }
  return new PinnedDaemonAgent({ keepAlive: false });
}

function requestBody(body: RequestInit["body"]): string | Uint8Array | undefined {
  if (body === undefined || body === null || typeof body === "string" || body instanceof Uint8Array) return body ?? undefined;
  throw new TypeError("A request to an https Rerail daemon carries a string or bytes body");
}

function fetchHeaders(incoming: Readonly<Record<string, string | string[] | undefined>>): Headers {
  const headers = new Headers();
  for (const [name, value] of Object.entries(incoming)) {
    for (const item of [value ?? []].flat()) headers.append(name, item);
  }
  return headers;
}

/** `fetch` over a pinned TLS agent for `fingerprint256`, for the request shapes Rerail's own clients send. Redirects are never followed. */
export function pinnedFetchFor(fingerprint256: string): DaemonFetch {
  const { https, stream } = loadHttpsBuiltins();
  const agent = pinnedAgent(fingerprint256);
  return async (endpoint, init) => {
    const method = (init.method ?? "GET").toUpperCase();
    const body = requestBody(init.body);
    const { promise, resolve: answer, reject } = Promise.withResolvers<Response>();
    const request = https.request(endpoint, {
      method,
      headers: Object.fromEntries(new Headers(init.headers)),
      agent,
      ...(init.signal === undefined || init.signal === null ? {} : { signal: init.signal }),
    }, (response) => {
      const status = response.statusCode ?? 502;
      const empty = method === "HEAD" || NULL_BODY_STATUSES.has(status);
      if (empty) response.resume();
      answer(new Response(empty ? null : stream.Readable.toWeb(response) as unknown as ReadableStream, {
        status, statusText: response.statusMessage ?? "", headers: fetchHeaders(response.headers),
      }));
    });
    request.once("error", reject);
    request.end(body);
    return await promise;
  };
}

/** Performs a pinned HTTPS GET, sharing the same response-reading logic as HTTP `daemonGetText`. */
export function httpsGetText(
  url: URL,
  fingerprint256: string,
  headers: Record<string, string>,
  signal: AbortSignal | undefined,
  onResponse: (response: IncomingMessage) => void,
  reject: (error: unknown) => void,
): void {
  const { https } = loadHttpsBuiltins();
  const request = https.request(
    url,
    {
      method: "GET",
      headers,
      agent: pinnedAgent(fingerprint256),
      ...(signal === undefined ? {} : { signal }),
    },
    onResponse,
  );
  request.once("error", reject);
  request.end();
}
