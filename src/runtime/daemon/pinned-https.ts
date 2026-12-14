/**
 * Pinned-certificate HTTPS fetch client for reaching an HTTPS Rerail daemon, isolated in its own
 * lazy-loaded module so one-shot hooks communicating over loopback HTTP / Unix sockets never load
 * `node:https`, `node:tls`, or `node:stream` on startup.
 */
import { Agent as HttpsAgent, request as httpsRequest, type RequestOptions as HttpsRequestOptions } from "node:https";
import { Readable, type Duplex } from "node:stream";
import { connect as tlsConnect, type ConnectionOptions } from "node:tls";
import type { DaemonFetch } from "../daemon-control.js";

/**
 * An https agent that hands the request a TLS connection only once the daemon has presented the certificate whose
 * fingerprint is pinned: the CA chain and the name are not checked (a self-signed certificate for `0.0.0.0` is the
 * usual case), the exact certificate is. Nothing, the capability included, is written before the check passes.
 */
class PinnedDaemonAgent extends HttpsAgent {
  readonly #fingerprint256: string;

  constructor(fingerprint256: string) {
    super({ keepAlive: false });
    this.#fingerprint256 = fingerprint256;
  }

  override createConnection(options: HttpsRequestOptions, callback?: (error: Error | null, stream: Duplex) => void): undefined {
    const socket = tlsConnect({ ...options, rejectUnauthorized: false } as ConnectionOptions);
    const fail = (error: Error): void => {
      socket.destroy();
      callback?.(error, socket);
    };
    socket.once("error", fail);
    socket.once("secureConnect", () => {
      socket.off("error", fail);
      const presented = socket.getPeerCertificate().fingerprint256;
      if (presented !== this.#fingerprint256) {
        fail(new Error(`Rerail daemon presented TLS certificate ${presented}, not the ${this.#fingerprint256} daemon.json pins; nothing was sent`));
        return;
      }
      callback?.(null, socket);
    });
    return undefined;
  }
}

/** Statuses whose response has no body, which `Response` refuses one for. */
const NULL_BODY_STATUSES: ReadonlySet<number> = new Set([101, 103, 204, 205, 304]);

function requestBody(body: RequestInit["body"]): string | Uint8Array | undefined {
  if (body === undefined || body === null || typeof body === "string" || body instanceof Uint8Array) return body ?? undefined;
  throw new TypeError("A request to an https Rerail daemon carries a string or bytes body");
}

/** A Node response's headers as `fetch` gives them: each value of a header that repeats appended in turn. */
function fetchHeaders(incoming: Readonly<Record<string, string | string[] | undefined>>): Headers {
  const headers = new Headers();
  for (const [name, value] of Object.entries(incoming)) {
    for (const item of [value ?? []].flat()) headers.append(name, item);
  }
  return headers;
}

/** `fetch` over a pinned-certificate HTTPS agent, for the request shapes Rerail's own clients send. */
export function createPinnedFetch(fingerprint256: string): DaemonFetch {
  const agent = new PinnedDaemonAgent(fingerprint256);
  return async (endpoint, init) => {
    const method = (init.method ?? "GET").toUpperCase();
    const body = requestBody(init.body);
    const { promise, resolve: answer, reject } = Promise.withResolvers<Response>();
    const request = httpsRequest(endpoint, {
      method,
      headers: Object.fromEntries(new Headers(init.headers)),
      agent,
      ...(init.signal === undefined || init.signal === null ? {} : { signal: init.signal }),
    }, (response) => {
      const status = response.statusCode ?? 502;
      const empty = method === "HEAD" || NULL_BODY_STATUSES.has(status);
      if (empty) response.resume();
      answer(new Response(empty ? null : Readable.toWeb(response) as unknown as ReadableStream, {
        status, statusText: response.statusMessage ?? "", headers: fetchHeaders(response.headers),
      }));
    });
    request.once("error", reject);
    request.end(body);
    return await promise;
  };
}
