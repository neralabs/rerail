import { AsyncLocalStorage } from "node:async_hooks";
import childProcess from "node:child_process";
import diagnosticsChannel from "node:diagnostics_channel";
import { appendFileSync, writeFileSync } from "node:fs";
import fs from "node:fs";
import fsPromises from "node:fs/promises";
import http from "node:http";
import { Session } from "node:inspector/promises";
import moduleApi, { syncBuiltinESMExports } from "node:module";
import { join } from "node:path";
import { monitorEventLoopDelay } from "node:perf_hooks";
import { pathToFileURL } from "node:url";

const traceFile = process.env.RERAIL_BENCH_DAEMON_TRACE_FILE;
const profileFile = process.env.RERAIL_BENCH_CPU_PROFILE;
const summaryFile = process.env.RERAIL_BENCH_DAEMON_SUMMARY_FILE;
const timelineFile = process.env.RERAIL_BENCH_TIMELINE_FILE;
const repoRoot = process.env.RERAIL_BENCH_ROOT;

if (traceFile && repoRoot) {
  const now = () => performance.timeOrigin + performance.now();
  const hrUs = () => Number(process.hrtime.bigint() / 1000n);
  const als = new AsyncLocalStorage();

  const counters = {
    lstatCalls: 0,
    opendirCalls: 0,
    spawnSyncCalls: 0,
    spawnCalls: 0,
    execFileCalls: 0,
    worktreeReads: 0,
    worktreeFirstReads: 0,
    worktreeChangedReads: 0,
    worktreeTakeTurns: 0,
    worktreeTakeWorktrees: 0,
  };
  let counting = false;

  const origLstat = fsPromises.lstat;
  fsPromises.lstat = function patchedLstat(...args) {
    if (counting) counters.lstatCalls += 1;
    return origLstat.apply(this, args);
  };
  const origOpendir = fsPromises.opendir;
  fsPromises.opendir = function patchedOpendir(...args) {
    if (counting) counters.opendirCalls += 1;
    return origOpendir.apply(this, args);
  };
  const origLstatSync = fs.lstatSync;
  fs.lstatSync = function patchedLstatSync(...args) {
    if (counting) counters.lstatCalls += 1;
    return origLstatSync.apply(this, args);
  };
  const origSpawnSync = childProcess.spawnSync;
  childProcess.spawnSync = function patchedSpawnSync(...args) {
    if (counting) counters.spawnSyncCalls += 1;
    return origSpawnSync.apply(this, args);
  };
  const origSpawn = childProcess.spawn;
  childProcess.spawn = function patchedSpawn(...args) {
    if (counting) counters.spawnCalls += 1;
    const child = origSpawn.apply(this, args);
    if (timelineFile && child?.stderr) {
      let pending = "";
      child.stderr.on("data", (chunk) => {
        pending += String(chunk);
        const lines = pending.split(/\r?\n/);
        pending = lines.pop() ?? "";
        for (const line of lines) {
          if (line.includes("RERAIL_TIMELINE")) {
            try {
              appendFileSync(timelineFile, `${JSON.stringify({ atMs: now(), pid: child.pid ?? null, line })}\n`);
            } catch {
              // ignore
            }
          }
        }
      });
    }
    return child;
  };
  const origExecFile = childProcess.execFile;
  childProcess.execFile = function patchedExecFile(...args) {
    if (counting) counters.execFileCalls += 1;
    return origExecFile.apply(this, args);
  };
  syncBuiltinESMExports();

  diagnosticsChannel.subscribe("rerail:worktree-walks", (msg) => {
    if (!counting || !msg || typeof msg !== "object") return;
    if (msg.kind === "read") {
      counters.worktreeReads += 1;
      if (msg.first) counters.worktreeFirstReads += 1;
      if (msg.changed) counters.worktreeChangedReads += 1;
    } else if (msg.kind === "take-turn") {
      counters.worktreeTakeTurns += 1;
      counters.worktreeTakeWorktrees += msg.worktrees ?? 0;
    }
  });

  function wrapSessionLanesClass(SessionLanesCtor) {
    if (!SessionLanesCtor?.prototype?.run || SessionLanesCtor.prototype.run.__rerailBenchWrapped) return;
    const origLaneRun = SessionLanesCtor.prototype.run;
    const wrapped = function patchedLaneRun(laneKey, operation) {
      const reqRec = als.getStore();
      const queuedAt = now();
      const entry = { laneKey, queuedAt, enterAt: null, doneAt: null };
      if (reqRec) reqRec.lanes.push(entry);
      return origLaneRun.call(this, laneKey, async () => {
        entry.enterAt = now();
        try {
          return await operation();
        } finally {
          entry.doneAt = now();
        }
      });
    };
    wrapped.__rerailBenchWrapped = true;
    SessionLanesCtor.prototype.run = wrapped;
  }

  // Expose wrapper for bundled dist/cli/daemon-entry.js via synchronous ESM load hook (no product test hooks).
  const WRAP_SYM = Symbol.for("rerail.bench.wrapSessionLanes");
  globalThis[WRAP_SYM] = wrapSessionLanesClass;
  if (typeof moduleApi.registerHooks === "function") {
    moduleApi.registerHooks({
      load(url, context, nextLoad) {
        const result = nextLoad(url, context);
        if (url.endsWith("/dist/cli/daemon-entry.js") && result.source !== undefined) {
          const text = typeof result.source === "string" ? result.source : Buffer.from(result.source).toString("utf8");
          const marker = "var SessionLanes = class {";
          const idx = text.indexOf(marker);
          if (idx !== -1) {
            // Find the end of the class body (matching closing brace) and wrap SessionLanes immediately after.
            let depth = 0;
            let pos = idx + marker.length - 1;
            for (; pos < text.length; pos += 1) {
              if (text[pos] === "{") depth += 1;
              else if (text[pos] === "}") {
                depth -= 1;
                if (depth === 0) break;
              }
            }
            const end = text[pos + 1] === ";" ? pos + 2 : pos + 1;
            const patched = `${text.slice(0, end)}\nglobalThis[Symbol.for("rerail.bench.wrapSessionLanes")]?.(SessionLanes);${text.slice(end)}`;
            return { ...result, source: patched };
          }
        }
        return result;
      },
    });
  }

  // Also wrap unbundled dist/runtime/session-lanes.js for tsx / unbundled runs.
  try {
    const lanesUrl = pathToFileURL(join(repoRoot, "dist", "runtime", "session-lanes.js")).href;
    const { SessionLanes } = await import(lanesUrl);
    wrapSessionLanesClass(SessionLanes);
  } catch {
    // Unbundled module may not exist in minimal layouts; bundled hook above covers dist/cli/daemon-entry.js.
  }

  // Wrap http.Server.prototype.emit to trace every incoming HTTP and engine-socket request.
  const origServerEmit = http.Server.prototype.emit;
  http.Server.prototype.emit = function patchedServerEmit(event, ...args) {
    if (event !== "request") return origServerEmit.call(this, event, ...args);
    const [incoming, response] = args;
    const reqInAt = now();
    const reqInUs = hrUs();
    const urlPath = (incoming.url ?? "").split("?")[0];
    const rec = {
      method: incoming.method ?? "",
      path: urlPath,
      url: incoming.url ?? "",
      reqInAt,
      reqInUs,
      bodyEndAt: null,
      bodyEndUs: null,
      resFinishAt: null,
      resFinishUs: null,
      status: null,
      eventId: null,
      eventKind: null,
      toolName: null,
      sessionId: null,
      lanes: [],
    };
    const isEvent = incoming.method === "POST" && urlPath === "/events";
    const chunks = [];
    if (isEvent) {
      incoming.on("data", (chunk) => {
        chunks.push(Buffer.isBuffer(chunk) ? chunk : Buffer.from(chunk));
      });
    }
    incoming.once("end", () => {
      rec.bodyEndAt = now();
      rec.bodyEndUs = hrUs();
      if (isEvent && chunks.length > 0) {
        try {
          const body = JSON.parse(Buffer.concat(chunks).toString("utf8"));
          rec.eventId = body?.event?.eventId ?? null;
          rec.eventKind = body?.event?.kind ?? null;
          rec.toolName = body?.event?.toolName ?? null;
          rec.sessionId = body?.event?.sessionId ?? body?.event?.session?.sessionId ?? null;
        } catch {
          // ignore
        }
      }
    });
    response.once("finish", () => {
      rec.resFinishAt = now();
      rec.resFinishUs = hrUs();
      rec.status = response.statusCode;
      try {
        appendFileSync(traceFile, `${JSON.stringify(rec)}\n`);
      } catch {
        // ignore
      }
    });
    return als.run(rec, () => origServerEmit.call(this, event, ...args));
  };

  // The parent starts and stops the profiler over the daemon child's IPC channel.
  const elDelay = monitorEventLoopDelay({ resolution: 1 });
  let inspectorSession = null;
  let profiling = false;

  async function startProfile() {
    if (profiling) return;
    profiling = true;
    counting = true;
    elDelay.reset();
    elDelay.enable();
    if (profileFile) {
      inspectorSession = new Session();
      inspectorSession.connect();
      await inspectorSession.post("Profiler.enable");
      await inspectorSession.post("Profiler.setSamplingInterval", { interval: 100 });
      await inspectorSession.post("Profiler.start");
    }
    if (summaryFile) writeFileSync(`${summaryFile}.started`, `${Date.now()}\n`);
  }

  async function stopProfile() {
    if (!profiling) return;
    profiling = false;
    counting = false;
    elDelay.disable();
    if (inspectorSession && profileFile) {
      try {
        const { profile } = await inspectorSession.post("Profiler.stop");
        writeFileSync(profileFile, JSON.stringify(profile));
      } finally {
        inspectorSession.disconnect();
        inspectorSession = null;
      }
    }
    if (summaryFile) {
      const summary = {
        counters,
        eventLoopDelayMs: {
          min: elDelay.min / 1e6,
          mean: elDelay.mean / 1e6,
          p50: elDelay.percentile(50) / 1e6,
          p95: elDelay.percentile(95) / 1e6,
          p99: elDelay.percentile(99) / 1e6,
          max: elDelay.max / 1e6,
        },
      };
      writeFileSync(summaryFile, `${JSON.stringify(summary, null, 2)}\n`);
    }
  }

  process.on("message", (command) => {
    if (command === "start-profile") void startProfile();
    if (command === "stop-profile") void stopProfile();
  });
  // The IPC listener must not keep the daemon alive after shutdown.
  process.channel?.unref();
}
