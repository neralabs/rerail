import type { ClientRequest, IncomingMessage, RequestOptions } from "node:http";
import type { Agent } from "node:https";

/** Load a built-in on first use, without building its ES module namespace when a hook starts. */
export function lazyBuiltin<T>(load: () => T): () => T {
  let loaded: T | undefined;
  return () => loaded ??= load();
}

export const nodeHttp = lazyBuiltin(() => process.getBuiltinModule("node:http"));
const streams = lazyBuiltin(() => process.getBuiltinModule("node:stream"));
const consumers = lazyBuiltin(() => process.getBuiltinModule("node:stream/consumers"));

/** A daemon client reads the answer once, either as a stream or as a whole. */
export type DaemonResponse = Pick<Response, "ok" | "status" | "body" | "text" | "json"> & { headers: Pick<Headers, "get"> };

const NULL_BODY_STATUSES: ReadonlySet<number> = new Set([101, 103, 204, 205, 304]);
const REDIRECT_STATUSES: ReadonlySet<number> = new Set([301, 302, 303, 307, 308]);

function daemonResponse(response: IncomingMessage, method: string, status: number): DaemonResponse {
  const empty = method === "HEAD" || NULL_BODY_STATUSES.has(status);
  if (empty) response.resume();
  const body = empty ? null : streams().Readable.toWeb(response);
  const text = async () => body === null ? "" : consumers().text(body);
  return {
    ok: status >= 200 && status < 300,
    status,
    // Node and the DOM declare different stream types for the same web stream.
    body: body as unknown as Response["body"],
    headers: { get(name) {
      const value = response.headers[name.toLowerCase()];
      return Array.isArray(value) ? value.join(", ") : value ?? null;
    } },
    text,
    json: async () => JSON.parse(await text()) as unknown,
  };
}

function requestBody(body: RequestInit["body"]): string | Uint8Array | undefined {
  if (body === undefined || body === null || typeof body === "string" || body instanceof Uint8Array) return body ?? undefined;
  throw new TypeError("A request to a Rerail daemon carries a string or bytes body");
}

/** Rerail sends plain header records. Only other HeadersInit forms need Node's fetch implementation. */
function requestHeaders(headers: RequestInit["headers"]): Record<string, string> {
  if (headers === undefined) return {};
  if (Symbol.iterator in headers) return Object.fromEntries(new Headers(headers));
  return { ...headers };
}

type Request = (url: URL, options: RequestOptions, answer: (response: IncomingMessage) => void) => ClientRequest;

/** Send one request. Node owns aborts and backpressure. A redirect never gets the daemon's request headers. */
export async function requestDaemon(
  endpoint: URL, init: RequestInit, request: Request = nodeHttp().request, agent: Agent | false = false,
): Promise<DaemonResponse> {
  const method = (init.method ?? "GET").toUpperCase();
  const body = requestBody(init.body);
  const headers = requestHeaders(init.headers);
  if (body !== undefined) headers["content-length"] ??= String(Buffer.byteLength(body));
  const { promise, resolve, reject } = Promise.withResolvers<DaemonResponse>();
  const outgoing = request(endpoint, { method, headers, agent, signal: init.signal ?? undefined }, response => {
    const status = response.statusCode ?? 502;
    if (init.redirect === "error" && REDIRECT_STATUSES.has(status)) {
      response.resume();
      reject(new TypeError("fetch failed"));
      return;
    }
    resolve(daemonResponse(response, method, status));
  });
  outgoing.once("error", reject);
  outgoing.end(body);
  return await promise;
}
