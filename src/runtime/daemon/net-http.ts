import { connect, type Socket } from "node:net";

const HEADER_END = Buffer.from("\r\n\r\n");
const CRLF = Buffer.from("\r\n");
const MAX_HEADER_BYTES = 64 * 1024;
const STATUS_LINE_PATTERN = /^HTTP\/1\.([01]) (\d{3})(?: [^\r\n]*)?$/u;
const CHUNK_SIZE_PATTERN = /^[0-9a-fA-F]+$/u;

export type NetHttpTarget =
  | { readonly socketPath: string }
  | { readonly host: string; readonly port: number }
  | { readonly socket: Socket };

export interface NetHttpRequestOptions {
  readonly target: NetHttpTarget;
  readonly method: "GET" | "POST";
  readonly path: string;
  readonly hostHeader: string;
  readonly headers?: Readonly<Record<string, string | number>>;
  readonly body?: string | Buffer;
  readonly pool?: NetHttpPool;
  readonly poolKey?: string;
  readonly maxBytes?: number;
  readonly rejectRedirects?: boolean;
  readonly skipBodyIfNotOk?: boolean;
  readonly retryStaleSocket?: boolean;
  readonly signal?: AbortSignal;
  readonly timeoutMs?: number;
  readonly idleTimeoutMs?: number;
  readonly timeoutMessage?: string;
  readonly onWritten?: () => void;
}

export interface NetHttpResponse {
  readonly status: number;
  readonly body: Buffer;
}

/** Error tagged when an HTTP request exceeds its wall or idle timeout. */
export class NetHttpTimeoutError extends Error {
  override readonly name = "NetHttpTimeoutError";
}

/**
 * Lightweight keep-alive socket pool over `node:net` so one-shot hooks reuse TCP/IPC connections without cold-loading
 * `node:http` (~20-25 ms startup savings per spawned hook process). Idle sockets are unref'd so they never hold the
 * process open.
 */
export class NetHttpPool {
  readonly #maxSockets: number;
  readonly #idle = new Map<string, Socket[]>();
  readonly #idleCleanups = new WeakMap<Socket, () => void>();
  #destroyed = false;

  constructor(maxSockets = 2) {
    this.#maxSockets = maxSockets;
  }

  take(key: string): Socket | undefined {
    if (this.#destroyed) return undefined;
    const list = this.#idle.get(key);
    if (list === undefined) return undefined;
    while (list.length > 0) {
      const socket = list.pop()!;
      this.#idleCleanups.get(socket)?.();
      this.#idleCleanups.delete(socket);
      if (list.length === 0) this.#idle.delete(key);
      if (!socket.destroyed && socket.readable && socket.writable) {
        socket.ref();
        return socket;
      }
      socket.destroy();
    }
    return undefined;
  }

  release(key: string, socket: Socket): void {
    if (this.#destroyed || socket.destroyed || !socket.readable || !socket.writable) {
      socket.destroy();
      return;
    }
    const list = this.#idle.get(key) ?? [];
    if (list.length >= this.#maxSockets) {
      socket.destroy();
      return;
    }
    const evict = (): void => {
      cleanup();
      const current = this.#idle.get(key);
      if (current !== undefined) {
        const idx = current.indexOf(socket);
        if (idx >= 0) current.splice(idx, 1);
        if (current.length === 0) this.#idle.delete(key);
      }
      socket.destroy();
    };
    const cleanup = (): void => {
      socket.off("close", evict);
      socket.off("end", evict);
      socket.off("error", evict);
      socket.off("data", evict);
    };
    this.#idleCleanups.set(socket, cleanup);
    socket.once("close", evict);
    socket.once("end", evict);
    socket.once("error", evict);
    socket.once("data", evict);
    socket.unref();
    list.push(socket);
    this.#idle.set(key, list);
  }

  destroy(): void {
    this.#destroyed = true;
    for (const list of this.#idle.values()) {
      for (const socket of list) {
        this.#idleCleanups.get(socket)?.();
        this.#idleCleanups.delete(socket);
        socket.destroy();
      }
    }
    this.#idle.clear();
  }
}

interface ParsedHeaders {
  readonly status: number;
  readonly contentLength: number | undefined;
  readonly chunked: boolean;
  readonly connectionClose: boolean;
}

function parseHeaders(headerText: string): ParsedHeaders | undefined {
  const lines = headerText.split("\r\n");
  const statusLine = lines[0];
  if (statusLine === undefined) return undefined;
  const match = STATUS_LINE_PATTERN.exec(statusLine);
  if (match === null) return undefined;
  const minor = match[1];
  const status = Number(match[2]);
  let contentLength: number | undefined;
  let chunked = false;
  let connectionClose = false;
  let connectionKeepAlive = false;
  for (let i = 1; i < lines.length; i += 1) {
    const line = lines[i]!;
    const colon = line.indexOf(":");
    if (colon <= 0) continue;
    const name = line.slice(0, colon).trim().toLowerCase();
    const value = line.slice(colon + 1).trim();
    if (name === "transfer-encoding") {
      if (value.toLowerCase().includes("chunked")) chunked = true;
    } else if (name === "content-length") {
      if (!/^\d+$/u.test(value)) return undefined;
      contentLength = Number(value);
    } else if (name === "connection") {
      const tokens = value.toLowerCase().split(",").map(part => part.trim());
      if (tokens.includes("close")) connectionClose = true;
      if (tokens.includes("keep-alive")) connectionKeepAlive = true;
    }
  }
  const close = connectionClose || (minor === "0" && !connectionKeepAlive);
  return { status, contentLength: chunked ? undefined : contentLength, chunked, connectionClose: close };
}

function encodeRequest(options: NetHttpRequestOptions, keepAlive: boolean): Buffer {
  const bodyBuf = options.body === undefined
    ? undefined
    : (typeof options.body === "string" ? Buffer.from(options.body, "utf8") : options.body);
  const lines: string[] = [`${options.method} ${options.path} HTTP/1.1`];
  let hasHost = false;
  let hasConnection = false;
  let hasContentLength = false;
  if (options.headers !== undefined) {
    for (const [key, value] of Object.entries(options.headers)) {
      const lower = key.toLowerCase();
      if (lower === "host") hasHost = true;
      else if (lower === "connection") hasConnection = true;
      else if (lower === "content-length") hasContentLength = true;
      lines.push(`${key}: ${String(value)}`);
    }
  }
  if (!hasHost) lines.push(`Host: ${options.hostHeader}`);
  if (!hasConnection) lines.push(`Connection: ${keepAlive ? "keep-alive" : "close"}`);
  if (!hasContentLength && bodyBuf !== undefined) lines.push(`Content-Length: ${bodyBuf.byteLength}`);
  lines.push("", "");
  const head = Buffer.from(lines.join("\r\n"), "latin1");
  return bodyBuf === undefined ? head : Buffer.concat([head, bodyBuf]);
}

function openTarget(target: NetHttpTarget): Socket {
  if ("socket" in target) return target.socket;
  if ("socketPath" in target) return connect(target.socketPath);
  return connect({ host: target.host, port: target.port });
}

class StaleSocketError extends Error {}

function executeOnce(options: NetHttpRequestOptions, socket: Socket, reused: boolean): Promise<NetHttpResponse> {
  const keepAlive = options.pool !== undefined && options.poolKey !== undefined && !("socket" in options.target);
  const requestBuf = encodeRequest(options, keepAlive);

  return new Promise<NetHttpResponse>((resolve, reject) => {
    let settled = false;
    let receivedAnyByte = false;
    let headerBuf: Buffer = Buffer.alloc(0);
    let parsed: ParsedHeaders | undefined;
    const bodyChunks: Buffer[] = [];
    let bodyBytes = 0;
    let chunkPending: Buffer = Buffer.alloc(0);
    let wallTimer: NodeJS.Timeout | undefined;

    const cleanup = (reusable: boolean): void => {
      if (wallTimer !== undefined) {
        clearTimeout(wallTimer);
        wallTimer = undefined;
      }
      if (options.idleTimeoutMs !== undefined && !socket.destroyed) socket.setTimeout(0);
      options.signal?.removeEventListener("abort", onAbort);
      socket.off("data", onData);
      socket.off("end", onEnd);
      socket.off("close", onClose);
      socket.off("error", onError);
      socket.off("timeout", onIdleTimeout);
      if (reusable && keepAlive && !parsed?.connectionClose) {
        options.pool!.release(options.poolKey!, socket);
      } else {
        socket.destroy();
      }
    };

    const fail = (error: unknown): void => {
      if (settled) return;
      settled = true;
      cleanup(false);
      reject(error);
    };

    const succeed = (status: number, body: Buffer, reusable: boolean): void => {
      if (settled) return;
      settled = true;
      cleanup(reusable);
      resolve({ status, body });
    };

    const onAbort = (): void => {
      fail(options.signal?.reason ?? new Error("Request aborted"));
    };

    const onIdleTimeout = (): void => {
      fail(new NetHttpTimeoutError(options.timeoutMessage ?? "Request timed out"));
    };

    const onError = (error: Error): void => {
      if (reused && !receivedAnyByte) fail(new StaleSocketError(error.message));
      else fail(error);
    };

    const onEnd = (): void => {
      if (settled) return;
      if (parsed === undefined) {
        if (reused && !receivedAnyByte) fail(new StaleSocketError("Socket closed before response"));
        else fail(new Error("Rerail daemon closed the response early"));
        return;
      }
      if (!parsed.chunked && parsed.contentLength === undefined) {
        succeed(parsed.status, Buffer.concat(bodyChunks, bodyBytes), false);
        return;
      }
      fail(new Error("Rerail daemon closed the response early"));
    };

    const onClose = (): void => {
      if (settled) return;
      if (reused && !receivedAnyByte) fail(new StaleSocketError("Socket closed before response"));
      else fail(new Error("Rerail daemon closed the response early"));
    };

    const consumeChunked = (incoming: Buffer): void => {
      if (incoming.byteLength > 0) {
        chunkPending = chunkPending.byteLength === 0 ? incoming : Buffer.concat([chunkPending, incoming]);
      }
      for (;;) {
        const lineEnd = chunkPending.indexOf(CRLF);
        if (lineEnd < 0) {
          if (chunkPending.byteLength > MAX_HEADER_BYTES) fail(new Error("Malformed chunked HTTP response"));
          return;
        }
        const rawLine = chunkPending.subarray(0, lineEnd).toString("latin1");
        const semi = rawLine.indexOf(";");
        const sizeHex = (semi < 0 ? rawLine : rawLine.slice(0, semi)).trim();
        if (!CHUNK_SIZE_PATTERN.test(sizeHex)) {
          fail(new Error("Malformed chunked HTTP response"));
          return;
        }
        const chunkSize = Number.parseInt(sizeHex, 16);
        if (chunkSize === 0) {
          const afterZero = lineEnd + 2;
          if (chunkPending.byteLength < afterZero + 2) return;
          if (chunkPending[afterZero] === 13 && chunkPending[afterZero + 1] === 10) {
            const leftover = chunkPending.byteLength - (afterZero + 2);
            succeed(parsed!.status, Buffer.concat(bodyChunks, bodyBytes), leftover === 0);
            return;
          }
          const trailerEnd = chunkPending.indexOf(HEADER_END, lineEnd);
          if (trailerEnd < 0) {
            if (chunkPending.byteLength > MAX_HEADER_BYTES) fail(new Error("Malformed chunked HTTP response"));
            return;
          }
          const leftover = chunkPending.byteLength - (trailerEnd + 4);
          succeed(parsed!.status, Buffer.concat(bodyChunks, bodyBytes), leftover === 0);
          return;
        }
        if (options.maxBytes !== undefined && bodyBytes + chunkSize > options.maxBytes) {
          fail(new Error("Rerail response exceeds read budget"));
          return;
        }
        const chunkStart = lineEnd + 2;
        const chunkEnd = chunkStart + chunkSize;
        if (chunkPending.byteLength < chunkEnd + 2) return;
        if (chunkPending[chunkEnd] !== 13 || chunkPending[chunkEnd + 1] !== 10) {
          fail(new Error("Malformed chunked HTTP response"));
          return;
        }
        bodyChunks.push(chunkPending.subarray(chunkStart, chunkEnd));
        bodyBytes += chunkSize;
        chunkPending = chunkPending.subarray(chunkEnd + 2);
      }
    };

    const consumeBody = (chunk: Buffer): void => {
      if (parsed!.chunked) {
        consumeChunked(chunk);
        return;
      }
      if (parsed!.contentLength !== undefined) {
        if (chunk.byteLength > 0) {
          const remaining = parsed!.contentLength - bodyBytes;
          const take = Math.min(chunk.byteLength, remaining);
          if (take > 0) {
            bodyChunks.push(take === chunk.byteLength ? chunk : chunk.subarray(0, take));
            bodyBytes += take;
          }
          if (bodyBytes >= parsed!.contentLength) {
            const leftover = chunk.byteLength - take;
            succeed(parsed!.status, Buffer.concat(bodyChunks, bodyBytes), leftover === 0);
          }
        } else if (bodyBytes >= parsed!.contentLength) {
          succeed(parsed!.status, Buffer.concat(bodyChunks, bodyBytes), true);
        }
        return;
      }
      if (chunk.byteLength > 0) {
        bodyBytes += chunk.byteLength;
        if (options.maxBytes !== undefined && bodyBytes > options.maxBytes) {
          fail(new Error("Rerail response exceeds read budget"));
          return;
        }
        bodyChunks.push(chunk);
      }
    };

    const onData = (chunk: Buffer): void => {
      if (settled) return;
      receivedAnyByte = true;
      if (parsed !== undefined) {
        consumeBody(chunk);
        return;
      }
      headerBuf = headerBuf.byteLength === 0 ? chunk : Buffer.concat([headerBuf, chunk]);
      const endIndex = headerBuf.indexOf(HEADER_END);
      if (endIndex < 0) {
        if (headerBuf.byteLength > MAX_HEADER_BYTES) fail(new Error("HTTP response headers exceed limit"));
        return;
      }
      const headerText = headerBuf.subarray(0, endIndex).toString("latin1");
      const rest = headerBuf.subarray(endIndex + 4);
      headerBuf = Buffer.alloc(0);
      const info = parseHeaders(headerText);
      if (info === undefined) {
        fail(new Error("Malformed HTTP response"));
        return;
      }
      parsed = info;
      if (options.rejectRedirects === true && info.status >= 300 && info.status < 400) {
        fail(new Error("Rerail daemon redirected"));
        return;
      }
      if (options.skipBodyIfNotOk === true && (info.status < 200 || info.status >= 300)) {
        const reusable = info.contentLength === 0 && rest.byteLength === 0;
        succeed(info.status, Buffer.alloc(0), reusable);
        return;
      }
      if (info.status === 204 || info.status === 304) {
        succeed(info.status, Buffer.alloc(0), rest.byteLength === 0);
        return;
      }
      if (info.contentLength !== undefined && options.maxBytes !== undefined && info.contentLength > options.maxBytes) {
        fail(new Error("Rerail response exceeds read budget"));
        return;
      }
      consumeBody(rest);
    };

    if (options.signal?.aborted) {
      fail(options.signal.reason ?? new Error("Request aborted"));
      return;
    }
    options.signal?.addEventListener("abort", onAbort, { once: true });
    if (options.timeoutMs !== undefined) {
      wallTimer = setTimeout(() => fail(new NetHttpTimeoutError(options.timeoutMessage ?? "Request timed out")), Math.max(0, options.timeoutMs));
    }
    if (options.idleTimeoutMs !== undefined) {
      socket.setTimeout(options.idleTimeoutMs, onIdleTimeout);
    }
    socket.on("data", onData);
    socket.once("end", onEnd);
    socket.once("close", onClose);
    socket.once("error", onError);

    socket.write(requestBuf, (err) => {
      if (err == null && !settled) options.onWritten?.();
    });
  });
}

/** Sends one HTTP/1.1 request over `node:net`, optionally reusing an idle socket from `options.pool`. */
export async function netHttpRequest(options: NetHttpRequestOptions): Promise<NetHttpResponse> {
  const pooled = options.pool !== undefined && options.poolKey !== undefined && !("socket" in options.target)
    ? options.pool.take(options.poolKey)
    : undefined;
  if (pooled !== undefined) {
    try {
      return await executeOnce(options, pooled, true);
    } catch (error) {
      if (error instanceof StaleSocketError && options.retryStaleSocket === true) {
        return await executeOnce(options, openTarget(options.target), false);
      }
      throw error;
    }
  }
  return await executeOnce(options, openTarget(options.target), false);
}
