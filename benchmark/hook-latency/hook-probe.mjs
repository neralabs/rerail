import { writeFileSync } from "node:fs";
import { createRequire, syncBuiltinESMExports } from "node:module";

const traceFile = process.env.RERAIL_BENCH_HOOK_TRACE_FILE;

if (traceFile) {
  const probeRequire = createRequire(import.meta.url);
  const http = probeRequire("node:http");
  const now = () => performance.timeOrigin + performance.now();
  const trace = {
    pid: process.pid,
    preloadAt: now(),
    moduleLoadedAt: null,
    stdinEndAt: null,
    stdoutWriteAt: null,
    stdoutDoneAt: null,
    exitAt: null,
    fetches: [],
    requests: [],
  };

  // Mark module load complete when the hook begins reading stdin.
  const origAsyncIter = process.stdin[Symbol.asyncIterator].bind(process.stdin);
  process.stdin[Symbol.asyncIterator] = function patchedAsyncIter() {
    if (trace.moduleLoadedAt === null) trace.moduleLoadedAt = now();
    const iter = origAsyncIter();
    const origNext = iter.next.bind(iter);
    iter.next = async function patchedNext(...args) {
      const res = await origNext(...args);
      if (res.done && trace.stdinEndAt === null) trace.stdinEndAt = now();
      return res;
    };
    return iter;
  };
  process.stdin.once("end", () => {
    if (trace.stdinEndAt === null) trace.stdinEndAt = now();
  });

  // Trace global fetch calls (e.g. GET /api/presentation, GET /healthz).
  const origFetch = globalThis.fetch;
  globalThis.fetch = async function patchedFetch(input, init) {
    const startAt = now();
    const urlStr = typeof input === "string" ? input : input instanceof URL ? input.href : input.url;
    let pathname = urlStr;
    try {
      pathname = new URL(urlStr).pathname;
    } catch {
      // keep raw
    }
    const rec = {
      method: (init?.method ?? "GET").toUpperCase(),
      path: pathname,
      startAt,
      headersAt: null,
      endAt: null,
      status: null,
      error: null,
    };
    trace.fetches.push(rec);
    try {
      const resp = await origFetch.call(this, input, init);
      rec.headersAt = now();
      rec.status = resp.status;
      if (resp.body !== null) {
        const origGetReader = resp.body.getReader.bind(resp.body);
        resp.body.getReader = function patchedGetReader(...args) {
          const reader = origGetReader(...args);
          const origRead = reader.read.bind(reader);
          reader.read = async function patchedRead(...readArgs) {
            const chunk = await origRead(...readArgs);
            if (chunk.done && rec.endAt === null) rec.endAt = now();
            return chunk;
          };
          return reader;
        };
        const origJson = resp.json.bind(resp);
        resp.json = async function patchedJson() {
          const data = await origJson();
          if (rec.endAt === null) rec.endAt = now();
          return data;
        };
        const origText = resp.text.bind(resp);
        resp.text = async function patchedText() {
          const data = await origText();
          if (rec.endAt === null) rec.endAt = now();
          return data;
        };
      } else {
        rec.endAt = rec.headersAt;
      }
      return resp;
    } catch (error) {
      rec.endAt = now();
      rec.error = error instanceof Error ? error.message : String(error);
      throw error;
    }
  };

  function wrapRequest(mod, protocol) {
    const origRequest = mod.request;
    mod.request = function patchedRequest(...args) {
      const startAt = now();
      const first = args[0];
      const second = args[1];
      let urlPath = "";
      let opts = {};
      if (typeof first === "string") {
        try {
          urlPath = new URL(first).pathname;
        } catch {
          urlPath = first;
        }
        opts = typeof second === "object" && second !== null ? second : {};
      } else if (first instanceof URL) {
        urlPath = first.pathname;
        opts = typeof second === "object" && second !== null ? second : {};
      } else {
        opts = first ?? {};
        urlPath = typeof opts.path === "string" ? opts.path.split("?")[0] : "";
      }
      const rec = {
        protocol,
        method: (opts.method ?? "GET").toUpperCase(),
        path: urlPath,
        socketPath: opts.socketPath ?? null,
        startAt,
        socketAssignedAt: null,
        connectAt: null,
        writtenAt: null,
        responseAt: null,
        endAt: null,
        status: null,
        eventId: null,
        error: null,
      };
      trace.requests.push(rec);

      const req = origRequest.apply(this, args);
      const bodyChunks = [];
      const origWrite = req.write.bind(req);
      req.write = function patchedWrite(chunk, ...args) {
        if (chunk !== undefined && chunk !== null) bodyChunks.push(Buffer.isBuffer(chunk) ? chunk : Buffer.from(String(chunk)));
        return origWrite(chunk, ...args);
      };
      const origEnd = req.end.bind(req);
      req.end = function patchedEnd(chunk, ...args) {
        if (typeof chunk === "string" || Buffer.isBuffer(chunk)) {
          bodyChunks.push(Buffer.isBuffer(chunk) ? chunk : Buffer.from(chunk));
        }
        if (rec.path === "/events" && bodyChunks.length > 0) {
          try {
            const parsed = JSON.parse(Buffer.concat(bodyChunks).toString("utf8"));
            if (typeof parsed?.event?.eventId === "string") rec.eventId = parsed.event.eventId;
          } catch {
            // ignore
          }
        }
        return origEnd(chunk, ...args);
      };

      req.once("socket", (socket) => {
        rec.socketAssignedAt = now();
        if (socket.connecting) {
          socket.once("connect", () => {
            rec.connectAt = now();
          });
        } else {
          rec.connectAt = rec.socketAssignedAt;
        }
      });
      req.once("finish", () => {
        rec.writtenAt = now();
      });
      req.once("response", (res) => {
        rec.responseAt = now();
        rec.status = res.statusCode ?? null;
        res.once("end", () => {
          rec.endAt = now();
        });
      });
      req.once("error", (error) => {
        rec.error = error instanceof Error ? error.message : String(error);
        if (rec.endAt === null) rec.endAt = now();
      });
      return req;
    };
  }

  wrapRequest(http, "http");
  syncBuiltinESMExports();

  // Trace stdout write for the hook's JSON answer.
  const origStdoutWrite = process.stdout.write.bind(process.stdout);
  process.stdout.write = function patchedStdoutWrite(chunk, encoding, callback) {
    if (trace.stdoutWriteAt === null) trace.stdoutWriteAt = now();
    const cb = typeof encoding === "function" ? encoding : callback;
    const wrappedCb = (err) => {
      trace.stdoutDoneAt = now();
      if (typeof cb === "function") cb(err);
    };
    if (typeof encoding === "function") return origStdoutWrite(chunk, wrappedCb);
    if (encoding !== undefined) return origStdoutWrite(chunk, encoding, wrappedCb);
    return origStdoutWrite(chunk, wrappedCb);
  };

  process.on("exit", () => {
    trace.exitAt = now();
    try {
      writeFileSync(traceFile, `${JSON.stringify(trace)}\n`);
    } catch {
      // ignore
    }
  });
}
