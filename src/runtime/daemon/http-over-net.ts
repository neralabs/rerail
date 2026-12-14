/**
 * Minimal HTTP/1.1 client built directly on `node:net` for one-shot hook processes so they avoid
 * loading `node:http` (~15-24 ms per process startup). Supports loopback TCP, Unix domain sockets,
 * Windows named pipes (including pre-connected `Socket` handles), keep-alive socket reuse,
 * `Content-Length`, `Transfer-Encoding: chunked`, response byte limits, timeouts, and abort signals.
 */
import { connect, type Socket } from "node:net";

export type NetHttpTarget =
  | { readonly socketPath: string }
  | { readonly host: string; readonly port: number }
  | { readonly socket: Socket };

export interface NetHttpRequestOptions {
  readonly target: NetHttpTarget;
  readonly method: "GET" | "POST" | "HEAD";
  readonly path: string;
  readonly headers?: Readonly<Record<string, string | number>> | undefined;
  readonly body?: string | Buffer | undefined;
  readonly keepAlive?: boolean | undefined;
  readonly timeoutMs?: number | undefined;
  readonly socketTimeoutMs?: number | undefined;
  readonly timeoutMessage?: string | undefined;
  readonly maxBytes?: number | undefined;
  readonly signal?: AbortSignal | undefined;
  readonly onWritten?: (() => void) | undefined;
}

export interface NetHttpResponse {
  readonly status: number;
  readonly headers: Readonly<Record<string, string>>;
  readonly body: Buffer;
}

const MAX_HEADER_BYTES = 64 * 1024;
const HEADER_SEPARATOR = Buffer.from("\r\n\r\n", "latin1");
const CRLF = Buffer.from("\r\n", "latin1");
const STATUS_LINE = /^HTTP\/(1\.[01]) (\d{3})(?: [^\r\n]*)?$/u;

function defaultHostHeader(target: NetHttpTarget): string {
  if ("host" in target) {
    const host = target.host.includes(":") && !target.host.startsWith("[") ? `[${target.host}]` : target.host;
    return `${host}:${target.port}`;
  }
  return "localhost";
}

function buildRequestBuffer(options: NetHttpRequestOptions, keepAlive: boolean): Buffer {
  const bodyBuf = options.body === undefined
    ? undefined
    : Buffer.isBuffer(options.body)
      ? options.body
      : Buffer.from(options.body, "utf8");
  const lines: string[] = [`${options.method} ${options.path} HTTP/1.1`];
  let hasHost = false;
  let hasConnection = false;
  let hasContentLength = false;
  if (options.headers !== undefined) {
    for (const [name, value] of Object.entries(options.headers)) {
      const lower = name.toLowerCase();
      if (lower === "host") hasHost = true;
      else if (lower === "connection") hasConnection = true;
      else if (lower === "content-length") hasContentLength = true;
      lines.push(`${name}: ${String(value)}`);
    }
  }
  if (!hasHost) lines.push(`Host: ${defaultHostHeader(options.target)}`);
  if (!hasConnection) lines.push(`Connection: ${keepAlive ? "keep-alive" : "close"}`);
  if (!hasContentLength && bodyBuf !== undefined) lines.push(`Content-Length: ${bodyBuf.byteLength}`);
  lines.push("", "");
  const head = Buffer.from(lines.join("\r\n"), "latin1");
  return bodyBuf === undefined || bodyBuf.byteLength === 0 ? head : Buffer.concat([head, bodyBuf]);
}

function openTargetSocket(target: NetHttpTarget): Socket {
  if ("socket" in target) return target.socket;
  if ("socketPath" in target) return connect(target.socketPath);
  return connect({ host: target.host, port: target.port });
}

interface ParsedHead {
  readonly version: string;
  readonly status: number;
  readonly headers: Record<string, string>;
  readonly bodyOffset: number;
}

function parseHead(buffer: Buffer): ParsedHead | undefined {
  const end = buffer.indexOf(HEADER_SEPARATOR);
  if (end < 0) {
    if (buffer.byteLength > MAX_HEADER_BYTES) throw new Error("HTTP response headers exceed limit");
    return undefined;
  }
  const headText = buffer.subarray(0, end).toString("latin1");
  const lines = headText.split("\r\n");
  const statusMatch = STATUS_LINE.exec(lines[0] ?? "");
  if (statusMatch === null) throw new Error(`Malformed HTTP status line: ${lines[0] ?? ""}`);
  const headers: Record<string, string> = {};
  for (let i = 1; i < lines.length; i += 1) {
    const line = lines[i]!;
    const colon = line.indexOf(":");
    if (colon <= 0) continue;
    const key = line.slice(0, colon).trim().toLowerCase();
    const val = line.slice(colon + 1).trim();
    headers[key] = key in headers ? `${headers[key]}, ${val}` : val;
  }
  return {
    version: statusMatch[1]!,
    status: Number(statusMatch[2]!),
    headers,
    bodyOffset: end + 4,
  };
}

class ChunkedDecoder {
  readonly #maxBytes: number | undefined;
  readonly #out: Buffer[] = [];
  #total = 0;
  #buf: Buffer = Buffer.alloc(0);
  #state: "size" | "data" | "data-crlf" | "trailers" | "done" = "size";
  #need = 0;

  constructor(maxBytes: number | undefined) {
    this.#maxBytes = maxBytes;
  }

  get done(): boolean {
    return this.#state === "done";
  }

  result(): Buffer {
    return Buffer.concat(this.#out, this.#total);
  }

  push(chunk: Buffer): boolean {
    if (chunk.byteLength > 0) {
      this.#buf = this.#buf.byteLength === 0 ? chunk : Buffer.concat([this.#buf, chunk]);
    }
    while (this.#state !== "done") {
      if (this.#state === "size") {
        const crlf = this.#buf.indexOf(CRLF);
        if (crlf < 0) return false;
        const sizeLine = this.#buf.subarray(0, crlf).toString("latin1");
        const semi = sizeLine.indexOf(";");
        const hex = (semi < 0 ? sizeLine : sizeLine.slice(0, semi)).trim();
        if (!/^[0-9a-fA-F]+$/u.test(hex)) throw new Error(`Malformed HTTP chunk size: ${hex}`);
        const size = Number.parseInt(hex, 16);
        this.#buf = this.#buf.subarray(crlf + 2);
        if (size === 0) {
          this.#state = "trailers";
        } else {
          if (this.#maxBytes !== undefined && this.#total + size > this.#maxBytes) {
            throw new Error("HTTP response body exceeds read budget");
          }
          this.#need = size;
          this.#state = "data";
        }
      } else if (this.#state === "data") {
        if (this.#buf.byteLength < this.#need) return false;
        this.#out.push(this.#buf.subarray(0, this.#need));
        this.#total += this.#need;
        this.#buf = this.#buf.subarray(this.#need);
        this.#state = "data-crlf";
      } else if (this.#state === "data-crlf") {
        if (this.#buf.byteLength < 2) return false;
        if (this.#buf[0] !== 13 || this.#buf[1] !== 10) throw new Error("Malformed HTTP chunk terminator");
        this.#buf = this.#buf.subarray(2);
        this.#state = "size";
      } else if (this.#state === "trailers") {
        if (this.#buf.byteLength >= 2 && this.#buf[0] === 13 && this.#buf[1] === 10) {
          this.#buf = this.#buf.subarray(2);
          this.#state = "done";
        } else {
          const end = this.#buf.indexOf(HEADER_SEPARATOR);
          if (end < 0) return false;
          this.#buf = this.#buf.subarray(end + 4);
          this.#state = "done";
        }
      }
    }
    return true;
  }
}

interface ExchangeResult {
  readonly response: NetHttpResponse;
  readonly reusable: boolean;
}

function runExchange(socket: Socket, options: NetHttpRequestOptions, keepAlive: boolean): Promise<ExchangeResult> {
  return new Promise<ExchangeResult>((resolvePromise, rejectPromise) => {
    let settled = false;
    let head: ParsedHead | undefined;
    let headBuf: Buffer = Buffer.alloc(0);
    let bodyMode: "none" | "length" | "chunked" | "eof" = "none";
    let expectedLength = 0;
    let bodyChunks: Buffer[] = [];
    let bodyBytes = 0;
    let chunked: ChunkedDecoder | undefined;
    let timer: NodeJS.Timeout | undefined;

    const cleanup = (): void => {
      if (timer !== undefined) {
        clearTimeout(timer);
        timer = undefined;
      }
      if (options.socketTimeoutMs !== undefined) {
        socket.setTimeout(0);
      }
      options.signal?.removeEventListener("abort", onAbort);
      socket.off("data", onData);
      socket.off("end", onEnd);
      socket.off("error", onError);
      socket.off("close", onClose);
    };

    const fail = (error: unknown): void => {
      if (settled) return;
      settled = true;
      cleanup();
      socket.destroy();
      rejectPromise(error instanceof Error ? error : new Error(String(error)));
    };

    const succeed = (body: Buffer, framed: boolean): void => {
      if (settled) return;
      settled = true;
      cleanup();
      const connection = head!.headers.connection?.toLowerCase() ?? "";
      const reusable = keepAlive && framed && head!.version === "1.1" && !connection.includes("close") && !socket.destroyed && socket.writable;
      if (!reusable) socket.destroy();
      resolvePromise({ response: { status: head!.status, headers: head!.headers, body }, reusable });
    };

    const onAbort = (): void => {
      const reason = options.signal?.reason;
      fail(reason instanceof Error ? reason : new Error(reason === undefined ? "Request aborted" : String(reason)));
    };

    const consumeBody = (chunk: Buffer): void => {
      if (bodyMode === "chunked") {
        if (chunked!.push(chunk)) succeed(chunked!.result(), true);
        return;
      }
      if (chunk.byteLength > 0) {
        if (options.maxBytes !== undefined && bodyBytes + chunk.byteLength > options.maxBytes) {
          fail(new Error("HTTP response body exceeds read budget"));
          return;
        }
        bodyChunks.push(chunk);
        bodyBytes += chunk.byteLength;
      }
      if (bodyMode === "length" && bodyBytes >= expectedLength) {
        const joined = bodyChunks.length === 1 ? bodyChunks[0]! : Buffer.concat(bodyChunks, bodyBytes);
        succeed(joined.byteLength === expectedLength ? joined : joined.subarray(0, expectedLength), true);
      }
    };

    const onData = (chunk: Buffer): void => {
      try {
        if (head === undefined) {
          headBuf = headBuf.byteLength === 0 ? chunk : Buffer.concat([headBuf, chunk]);
          for (;;) {
            const parsed = parseHead(headBuf);
            if (parsed === undefined) return;
            const remainder = headBuf.subarray(parsed.bodyOffset);
            // Skip 1xx interim responses (e.g. 100 Continue).
            if (parsed.status >= 100 && parsed.status < 200 && parsed.status !== 101) {
              headBuf = remainder;
              continue;
            }
            head = parsed;
            headBuf = Buffer.alloc(0);
            const noBody = options.method === "HEAD" || parsed.status === 204 || parsed.status === 304 || (parsed.status >= 100 && parsed.status < 200);
            if (noBody) {
              succeed(Buffer.alloc(0), true);
              return;
            }
            const te = parsed.headers["transfer-encoding"]?.toLowerCase() ?? "";
            if (te.includes("chunked")) {
              bodyMode = "chunked";
              chunked = new ChunkedDecoder(options.maxBytes);
              consumeBody(remainder);
              return;
            }
            if (parsed.headers["content-length"] !== undefined) {
              const len = Number.parseInt(parsed.headers["content-length"], 10);
              if (!Number.isFinite(len) || len < 0) {
                fail(new Error(`Invalid Content-Length: ${parsed.headers["content-length"]}`));
                return;
              }
              if (options.maxBytes !== undefined && len > options.maxBytes) {
                fail(new Error("HTTP response body exceeds read budget"));
                return;
              }
              bodyMode = "length";
              expectedLength = len;
              if (len === 0) {
                succeed(Buffer.alloc(0), true);
                return;
              }
              consumeBody(remainder);
              return;
            }
            bodyMode = "eof";
            consumeBody(remainder);
            return;
          }
        }
        consumeBody(chunk);
      } catch (error) {
        fail(error);
      }
    };

    const onEnd = (): void => {
      if (settled) return;
      if (head !== undefined && bodyMode === "eof") {
        succeed(bodyChunks.length === 1 ? bodyChunks[0]! : Buffer.concat(bodyChunks, bodyBytes), false);
        return;
      }
      fail(new Error("HTTP connection closed before response completed"));
    };

    const onError = (error: Error): void => fail(error);
    const onClose = (): void => {
      if (!settled) fail(new Error("HTTP socket closed unexpectedly"));
    };

    if (options.signal?.aborted) {
      onAbort();
      return;
    }
    options.signal?.addEventListener("abort", onAbort, { once: true });

    if (options.timeoutMs !== undefined) {
      const message = options.timeoutMessage ?? "HTTP request timed out";
      timer = setTimeout(() => fail(new Error(message)), Math.max(0, options.timeoutMs));
    }
    if (options.socketTimeoutMs !== undefined) {
      const message = options.timeoutMessage ?? "HTTP request timed out";
      socket.setTimeout(options.socketTimeoutMs, () => fail(new Error(message)));
    }

    socket.on("data", onData);
    socket.on("end", onEnd);
    socket.on("error", onError);
    socket.on("close", onClose);

    const payload = buildRequestBuffer(options, keepAlive);
    socket.write(payload, err => {
      if (err != null) {
        fail(err);
      } else {
        options.onWritten?.();
      }
    });
  });
}

/** Sends one HTTP/1.1 request over `node:net` and closes the socket once complete. */
export async function httpRequestOverNet(options: NetHttpRequestOptions): Promise<NetHttpResponse> {
  const socket = openTargetSocket(options.target);
  const { response } = await runExchange(socket, options, false);
  return response;
}

/**
 * Single-socket HTTP/1.1 keep-alive client over `node:net` (Unix socket, Windows pipe, or TCP).
 * Idle sockets are `unref()`ed so they never keep a short-lived hook process alive.
 */
export class KeepAliveHttpClient {
  readonly #target: { readonly socketPath: string } | { readonly host: string; readonly port: number };
  #idle: Socket | undefined;
  #onIdleDrop: (() => void) | undefined;

  constructor(target: { readonly socketPath: string } | { readonly host: string; readonly port: number }) {
    this.#target = target;
  }

  async request(options: Omit<NetHttpRequestOptions, "target" | "keepAlive">): Promise<NetHttpResponse> {
    const socket = this.#takeOrConnect();
    const { response, reusable } = await runExchange(socket, { ...options, target: this.#target }, true);
    if (reusable) this.#park(socket);
    return response;
  }

  close(): void {
    const idle = this.#idle;
    this.#clearIdle();
    idle?.destroy();
  }

  #takeOrConnect(): Socket {
    const idle = this.#idle;
    this.#clearIdle();
    if (idle !== undefined && !idle.destroyed && idle.readable && idle.writable) {
      idle.ref();
      return idle;
    }
    idle?.destroy();
    return openTargetSocket(this.#target);
  }

  #park(socket: Socket): void {
    this.#clearIdle();
    const drop = (): void => {
      if (this.#idle === socket) this.#clearIdle();
    };
    this.#idle = socket;
    this.#onIdleDrop = drop;
    socket.once("close", drop);
    socket.once("error", drop);
    socket.unref();
  }

  #clearIdle(): void {
    const idle = this.#idle;
    const drop = this.#onIdleDrop;
    this.#idle = undefined;
    this.#onIdleDrop = undefined;
    if (idle !== undefined && drop !== undefined) {
      idle.off("close", drop);
      idle.off("error", drop);
    }
  }
}
