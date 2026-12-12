#!/usr/bin/env node
// Measures per-hook-kind latency breakdown on a fresh Rerail daemon serving a ~2,000-file repository with 20 linked
// worktrees, for 1, 4 and 8 concurrent sessions at a turn every 2.5 s, a full unprobed pass, and cold-start first hook
// with no daemon running. Shared between Claude Code and Codex seats (`--host claude-code|codex`).
//
// Usage:
//   node --import tsx benchmark/hook-latency/measure.ts [--out <dir>] [--turns-1 10] [--turns-4 8] [--turns-8 8]
//       [--cold-starts 5] [--turn-gap-ms 2500] [--files 2000] [--worktrees 20] [--scenarios 1,4,8,unprobed,cold]
//       [--host claude-code|codex] [--hook-shell direct|pwsh|powershell] [--hook-path <file>]
//       [--record-worktrees] [--timeline] [--single-session] [--skip-uninstrumented] [--keep]

import { type ChildProcess, spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { once } from "node:events";
import {
  closeSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  openSync,
  readFileSync,
  realpathSync,
  rmSync,
  statSync,
  writeFileSync,
} from "node:fs";
import { availableParallelism, cpus, loadavg, platform, release, tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { pathToFileURL } from "node:url";
import { parseArgs } from "node:util";

import { readHookFailures } from "../../src/engine/index.js";
import { DAEMON_ACCESS_HEADER } from "../../src/runtime/index.js";
import {
  chooseLaunch,
  type Daemon,
  DAEMON_START_TIMEOUT_MS,
  git,
  HEALTH_EVERY_MS,
  HOOK,
  HOOK_TIMEOUT_MS,
  inheritedEnv,
  killAllChildren,
  type Launch,
  liveDaemons,
  percentile,
  ROOT,
  round,
  setUpRepositories,
  startDaemon,
  stopDaemon,
  stopRecordedDaemon,
} from "../perf/daemon-harness.js";
import { query } from "../perf/verdicts.js";

// --import takes ESM specifiers, not paths with drive letters.
const HOOK_PROBE = new URL("./hook-probe.mjs", import.meta.url).href;
const DAEMON_PROBE = new URL("./daemon-probe.mjs", import.meta.url).href;

const PACKS = ["complexity", "javascript", "typescript"];

const APPENDIX_HOOK_KINDS = [
  "UserPromptSubmit",
  "PreToolUse:Read",
  "PostToolUse:Read",
  "PreToolUse:Edit",
  "PostToolUse:Edit",
  "PreToolUse:Write",
  "PostToolUse:Write",
  "PreToolUse:Bash",
  "PostToolUse:Bash",
  "Stop",
] as const;

const ALL_HOOK_KINDS = [
  "SessionStart",
  ...APPENDIX_HOOK_KINDS,
  "SessionEnd",
] as const;

type HookKind = (typeof ALL_HOOK_KINDS)[number];
type ScenarioKey = "1" | "4" | "8" | "unprobed" | "cold";
type HookShell = "direct" | "pwsh" | "powershell";
type BenchHost = "claude-code" | "codex";

interface Options {
  out: string;
  turns1: number;
  turns4: number;
  turns8: number;
  coldStarts: number;
  turnGapMs: number;
  files: number;
  worktrees: number;
  scenarios: ReadonlySet<ScenarioKey>;
  host: BenchHost;
  hookShell: HookShell;
  hookPath: string;
  recordWorktrees: boolean;
  timeline: boolean;
  keep: boolean;
}

function parseOptions(): Options {
  const { values } = parseArgs({
    options: {
      out: { type: "string" },
      "turns-1": { type: "string", default: "10" },
      "turns-4": { type: "string", default: "8" },
      "turns-8": { type: "string", default: "8" },
      "cold-starts": { type: "string", default: "5" },
      "turn-gap-ms": { type: "string", default: "2500" },
      files: { type: "string", default: "2000" },
      worktrees: { type: "string", default: "20" },
      scenarios: { type: "string" },
      host: { type: "string", default: "claude-code" },
      "hook-shell": { type: "string", default: "direct" },
      "hook-path": { type: "string" },
      "record-worktrees": { type: "boolean", default: false },
      timeline: { type: "boolean", default: false },
      "single-session": { type: "boolean", default: false },
      "skip-uninstrumented": { type: "boolean", default: false },
      keep: { type: "boolean", default: false },
    },
  });
  const num = (name: string, raw: string) => {
    const n = Number(raw);
    if (!Number.isInteger(n) || n < 1) throw new Error(`--${name} must be a positive integer, got ${raw}`);
    return n;
  };
  const host = values.host;
  if (host !== "claude-code" && host !== "codex") {
    throw new Error(`--host must be claude-code or codex, got ${host}`);
  }
  const hookShell = values["hook-shell"];
  if (hookShell !== "direct" && hookShell !== "pwsh" && hookShell !== "powershell") {
    throw new Error(`--hook-shell must be direct, pwsh, or powershell, got ${hookShell}`);
  }
  const defaultScenarios: ScenarioKey[] = values["single-session"]
    ? (values["skip-uninstrumented"] ? ["1"] : ["1", "unprobed"])
    : (values["skip-uninstrumented"] ? ["1", "4", "8", "cold"] : ["1", "4", "8", "unprobed", "cold"]);
  const scenarioList = values.scenarios
    ? values.scenarios.split(",").map((s) => s.trim()).filter(Boolean)
    : defaultScenarios;
  const scenarios = new Set<ScenarioKey>();
  for (const item of scenarioList) {
    if (item !== "1" && item !== "4" && item !== "8" && item !== "unprobed" && item !== "cold") {
      throw new Error(`Unknown scenario ${item}; expected one of 1, 4, 8, unprobed, cold`);
    }
    scenarios.add(item);
  }
  const defaultHook = host === "codex"
    ? join(ROOT, "dist", "hosts", "codex", "codex-hook.js")
    : HOOK;
  return {
    out: values.out ? resolve(values.out) : mkdtempSync(join(tmpdir(), "rerail-hook-latency-")),
    turns1: num("turns-1", values["turns-1"]),
    turns4: num("turns-4", values["turns-4"]),
    turns8: num("turns-8", values["turns-8"]),
    coldStarts: num("cold-starts", values["cold-starts"]),
    turnGapMs: num("turn-gap-ms", values["turn-gap-ms"]),
    files: num("files", values.files),
    worktrees: num("worktrees", values.worktrees),
    scenarios,
    host,
    hookShell,
    hookPath: values["hook-path"] ? resolve(values["hook-path"]) : defaultHook,
    recordWorktrees: values["record-worktrees"],
    timeline: values.timeline,
    keep: values.keep,
  };
}

/**
 * Returns a model directory the native ConversationEngine can load. In checkouts with Git LFS pulled, that is
 * `model/`; in offline containers where `model/model.safetensors` is an LFS pointer, builds a valid same-shape
 * (29528 x 256 int8) safetensors artifact beside `model/tokenizer.json` and `model/config.json` with a matching
 * `manifest.json` so the real native engine runs unmodified.
 */
function ensureModelDir(outDir: string): string {
  const repoModel = join(ROOT, "model");
  const weights = join(repoModel, "model.safetensors");
  if (existsSync(weights) && statSync(weights).size > 1024) return repoModel;
  const synthDir = join(outDir, "synthetic-model");
  if (existsSync(join(synthDir, "manifest.json"))) return synthDir;
  mkdirSync(synthDir, { recursive: true });
  const cfgBuf = readFileSync(join(repoModel, "config.json"));
  const tokBuf = readFileSync(join(repoModel, "tokenizer.json"));
  const tok = JSON.parse(tokBuf.toString("utf8")) as { model: { vocab: Record<string, number> } };
  const rows = Object.keys(tok.model.vocab).length;
  const cols = 256;
  const data = Buffer.alloc(rows * cols, 1);
  const header = Buffer.from(JSON.stringify({ embeddings: { dtype: "I8", shape: [rows, cols], data_offsets: [0, data.length] } }));
  const lenBuf = Buffer.alloc(8);
  lenBuf.writeBigUInt64LE(BigInt(header.length));
  const stBuf = Buffer.concat([lenBuf, header, data]);
  writeFileSync(join(synthDir, "config.json"), cfgBuf);
  writeFileSync(join(synthDir, "tokenizer.json"), tokBuf);
  writeFileSync(join(synthDir, "model.safetensors"), stBuf);
  const sha = (buf: Buffer) => createHash("sha256").update(buf).digest("hex");
  const manifest = {
    formatVersion: 1,
    modelId: "bench/synthetic-potion-base-8M",
    revision: "synthetic",
    dimensions: cols,
    files: {
      "config.json": { sha256: sha(cfgBuf) },
      "tokenizer.json": { sha256: sha(tokBuf) },
      "model.safetensors": { sha256: sha(stBuf) },
    },
  };
  writeFileSync(join(synthDir, "manifest.json"), `${JSON.stringify(manifest, null, 2)}\n`);
  return synthDir;
}

// ---------------------------------------------------------------- repository generation

function makeTsModule(dirIdx: number, fileIdx: number): string {
  const fnName = `compute_${dirIdx}_${fileIdx}`;
  return [
    `export interface Record_${dirIdx}_${fileIdx} {`,
    `  readonly id: string;`,
    `  readonly count: number;`,
    `  readonly tags: readonly string[];`,
    `}`,
    ``,
    `export function ${fnName}(items: readonly Record_${dirIdx}_${fileIdx}[]): number {`,
    `  let total = 0;`,
    `  for (const item of items) {`,
    `    if (item.count > 0 && item.tags.length > 0) {`,
    `      total += item.count * item.tags.length;`,
    `    }`,
    `  }`,
    `  return total;`,
    `}`,
    ``,
    `export function summarize_${dirIdx}_${fileIdx}(items: readonly Record_${dirIdx}_${fileIdx}[]): string {`,
    `  const sum = ${fnName}(items);`,
    `  return \`domain-${dirIdx}/file-${fileIdx}: \${items.length} items, sum=\${sum}\`;`,
    `}`,
    ``,
  ].join("\n");
}

function makeRepository(root: string, targetFiles: number, worktreeCount: number, env: Record<string, string>): { main: string; worktrees: string[]; trackedFiles: number } {
  const main = join(root, "repo");
  mkdirSync(main, { recursive: true });
  writeFileSync(
    join(main, ".gitignore"),
    ["dist/", "node_modules/", ".cache/", "*.log", "coverage/", "tmp/", ""].join("\n"),
  );
  writeFileSync(
    join(main, "package.json"),
    `${JSON.stringify({ name: "bench-repo", version: "1.0.0", type: "module" }, null, 2)}\n`,
  );
  writeFileSync(
    join(main, "tsconfig.json"),
    `${JSON.stringify({ compilerOptions: { target: "ES2022", module: "NodeNext", strict: true } }, null, 2)}\n`,
  );

  let created = 3;
  const domains = 40;
  const tsTarget = Math.max(domains, Math.floor((targetFiles - 3) * 0.9));
  const perDomain = Math.ceil(tsTarget / domains);
  for (let d = 0; d < domains && created < targetFiles - 100; d += 1) {
    const dir = join(main, "src", `domain-${String(d).padStart(2, "0")}`);
    mkdirSync(dir, { recursive: true });
    for (let f = 0; f < perDomain && created < targetFiles - 100; f += 1) {
      writeFileSync(join(dir, `module-${String(f).padStart(2, "0")}.ts`), makeTsModule(d, f));
      created += 1;
    }
  }
  const docsDir = join(main, "docs");
  mkdirSync(docsDir, { recursive: true });
  let docIdx = 0;
  while (created < targetFiles) {
    writeFileSync(join(docsDir, `note-${String(docIdx).padStart(3, "0")}.md`), `# Note ${docIdx}\n\nRepository benchmark file ${docIdx}.\n`);
    docIdx += 1;
    created += 1;
  }

  git(main, env, "init", "-q", "-b", "main");
  git(main, env, "config", "user.email", "bench@example.test");
  git(main, env, "config", "user.name", "Bench");
  git(main, env, "add", "-A");
  git(main, env, "commit", "-qm", "initial corpus");

  const worktrees: string[] = [];
  for (let w = 0; w < worktreeCount; w += 1) {
    const wt = join(root, "wt", `w${String(w).padStart(3, "0")}`);
    git(main, env, "worktree", "add", "-q", "-b", `wt-${w}`, wt);
    // Add realistic ignored files in each worktree (dist/ and node_modules/) so .gitignore filtering is exercised.
    const distDir = join(wt, "dist");
    const nmDir = join(wt, "node_modules", "fake-pkg");
    mkdirSync(distDir, { recursive: true });
    mkdirSync(nmDir, { recursive: true });
    for (let j = 0; j < 20; j += 1) {
      writeFileSync(join(distDir, `bundle-${j}.js`), `export const n = ${j};\n`);
      writeFileSync(join(nmDir, `dep-${j}.js`), `module.exports = ${j};\n`);
    }
    worktrees.push(realpathSync(wt));
  }

  return { main: realpathSync(main), worktrees, trackedFiles: created };
}

/** Records every worktree checkout in SQLite so `checkouts` holds all N worktrees for parentCheckouts scaling tests. */
async function recordWorktreesInDb(launch: Launch, env: Record<string, string>, worktrees: readonly string[]): Promise<void> {
  const script = `
const engine = await import(process.env.PERF_ENGINE);
const paths = JSON.parse(process.env.PERF_WORKTREES);
const database = engine.openRerailDatabase(engine.defaultRerailDatabasePath());
try {
  for (const wt of paths) engine.recordCheckout(database, wt, "person");
} finally {
  database.$client.close();
}
`;
  const child = spawn(process.execPath, [...launch.node, "--input-type=module", "-e", script], {
    cwd: worktrees[0] ?? ROOT,
    env: {
      ...env,
      PERF_ENGINE: pathToFileURL(launch.engineModule).href,
      PERF_WORKTREES: JSON.stringify(worktrees),
    },
    stdio: ["ignore", "pipe", "pipe"],
    windowsHide: true,
  });
  const [stderr, [code]] = await Promise.all([readStream(child.stderr), once(child, "close") as Promise<[number | null]>]);
  if (code !== 0) throw new Error(`recordWorktreesInDb failed (${String(code)}): ${stderr.trim()}`);
}

// ---------------------------------------------------------------- instrumented daemon

interface DaemonTraceRecord {
  method: string;
  path: string;
  url: string;
  reqInAt: number;
  reqInUs?: number;
  bodyEndAt: number | null;
  bodyEndUs?: number | null;
  resFinishAt: number | null;
  resFinishUs?: number | null;
  status: number | null;
  eventId: string | null;
  eventKind: string | null;
  toolName: string | null;
  sessionId?: string | null;
  lanes: Array<{ laneKey: string; queuedAt: number; enterAt: number | null; doneAt: number | null }>;
}

interface DaemonSummary {
  counters: {
    lstatCalls: number;
    opendirCalls: number;
    spawnSyncCalls: number;
    spawnCalls: number;
    execFileCalls: number;
    worktreeReads: number;
    worktreeFirstReads: number;
    worktreeChangedReads: number;
    worktreeTakeTurns: number;
    worktreeTakeWorktrees: number;
  };
  eventLoopDelayMs: {
    min: number;
    mean: number;
    p50: number;
    p95: number;
    p99: number;
    max: number;
  };
}

interface TimelineEntry {
  atMs: number;
  pid: number | null;
  line: string;
}

async function startInstrumentedDaemon(
  launch: Launch,
  env: Record<string, string>,
  runDir: string,
  rerailHome: string,
  cwd: string,
  daemonTraceFile: string,
  cpuProfileFile: string,
  daemonSummaryFile: string,
  timelineFile?: string,
): Promise<Daemon> {
  const stateFile = join(rerailHome, "daemon.json");
  const logPath = join(runDir, "daemon.log");
  const log = openSync(logPath, "a");
  const child: ChildProcess = spawn(
    process.execPath,
    ["--import", DAEMON_PROBE, ...launch.node, launch.daemonEntry, "--dev", "--port", "0", "--state-file", stateFile],
    {
      cwd,
      env: {
        ...env,
        RERAIL_BENCH_ROOT: ROOT,
        RERAIL_BENCH_DAEMON_TRACE_FILE: daemonTraceFile,
        RERAIL_BENCH_CPU_PROFILE: cpuProfileFile,
        RERAIL_BENCH_DAEMON_SUMMARY_FILE: daemonSummaryFile,
        ...(timelineFile === undefined ? {} : { RERAIL_TIMELINE: "1", RERAIL_BENCH_TIMELINE_FILE: timelineFile }),
      },
      detached: process.platform !== "win32",
      windowsHide: true,
      stdio: ["ignore", log, log, "ipc"],
    },
  );
  closeSync(log);
  const daemon: Daemon = { child, pid: child.pid!, origin: "", accessToken: "", kernelSocketPath: "", stateFile, exited: null };
  liveDaemons.add(daemon);
  child.once("exit", (code, signal) => {
    daemon.exited = signal ?? `exit ${String(code)}`;
  });
  try {
    await once(child, "spawn");
    const deadline = Date.now() + DAEMON_START_TIMEOUT_MS;
    while (Date.now() < deadline) {
      if (daemon.exited !== null) throw new Error(`daemon stopped early (${daemon.exited}); see ${logPath}`);
      if (daemon.origin === "" && existsSync(stateFile)) {
        const state = JSON.parse(readFileSync(stateFile, "utf8")) as { url: string; accessToken: string; kernelSocketPath: string; pid: number };
        const healthResp = await fetch(`${new URL(state.url).origin}/healthz`, {
          headers: { [DAEMON_ACCESS_HEADER]: state.accessToken },
        }).catch(() => undefined);
        if (healthResp?.ok === true) {
          Object.assign(daemon, { origin: new URL(state.url).origin, accessToken: state.accessToken, kernelSocketPath: state.kernelSocketPath });
        }
      }
      if (daemon.origin !== "") {
        const text = readFileSync(logPath, "utf8");
        if (/ rule packs: /.test(text)) return daemon;
      }
      await delay(HEALTH_EVERY_MS);
    }
    throw new Error(`daemon did not start within ${DAEMON_START_TIMEOUT_MS} ms; see ${logPath}`);
  } catch (error) {
    if (child.pid !== undefined) await stopDaemon(daemon, env);
    else liveDaemons.delete(daemon);
    throw error;
  }
}

async function controlProfile(daemon: Daemon, command: "start-profile" | "stop-profile", waitForFile: string): Promise<void> {
  await new Promise<void>((resolve, reject) => {
    daemon.child.send(command, (error) => error ? reject(error) : resolve());
  });
  const deadline = Date.now() + 15_000;
  while (Date.now() < deadline) {
    if (daemon.exited !== null) throw new Error(`daemon stopped during ${command} (${daemon.exited})`);
    if (existsSync(waitForFile)) return;
    await delay(50);
  }
  throw new Error(`daemon did not produce ${waitForFile} after ${command}`);
}

// ---------------------------------------------------------------- hook invocation & breakdown

interface HookTraceRecord {
  pid: number;
  preloadAt: number;
  moduleLoadedAt: number | null;
  stdinEndAt: number | null;
  stdoutWriteAt: number | null;
  stdoutDoneAt: number | null;
  exitAt: number | null;
  fetches: Array<{
    method: string;
    path: string;
    startAt: number;
    headersAt: number | null;
    endAt: number | null;
    status: number | null;
    error: string | null;
  }>;
  requests: Array<{
    protocol: string;
    method: string;
    path: string;
    socketPath: string | null;
    startAt: number;
    socketAssignedAt: number | null;
    connectAt: number | null;
    writtenAt: number | null;
    responseAt: number | null;
    endAt: number | null;
    status: number | null;
    eventId: string | null;
    error: string | null;
  }>;
}

interface HookSample {
  kind: HookKind;
  sessionId: string;
  turn: number;
  spawnAt: number;
  closeAt: number;
  wallMs: number;
  status: number | null;
  stderr: string;
  instrumented: boolean;
  trace?: HookTraceRecord | undefined;
  parts?: HookParts | undefined;
}

interface HookParts {
  totalMs: number;
  processStartMs: number;
  moduleLoadMs: number;
  preConnectMs: number;
  firstLineToSendMs: number;
  presentationCallMs: number;
  healthzCallMs: number;
  connectMs: number;
  daemonQueueMs: number;
  daemonEventWorkMs: number;
  answerBackMs: number;
  eventId: string | null;
}

async function readStream(stream: NodeJS.ReadableStream): Promise<string> {
  let out = "";
  for await (const chunk of stream) out += String(chunk);
  return out;
}

function psSingleQuote(value: string): string {
  return `'${value.replace(/'/g, "''")}'`;
}

function hookSpawnSpec(
  hookShell: HookShell,
  hookPath: string,
  instrumented: boolean,
): { command: string; args: string[] } {
  const nodeArgs = instrumented ? ["--import", HOOK_PROBE, hookPath] : [hookPath];
  if (hookShell === "direct") {
    return { command: process.execPath, args: nodeArgs };
  }
  const exe = hookShell === "pwsh" ? "pwsh" : "powershell.exe";
  const psCmd = `& ${psSingleQuote(process.execPath)} ${nodeArgs.map(psSingleQuote).join(" ")}`;
  return {
    command: exe,
    args: ["-NoProfile", "-NonInteractive", "-Command", psCmd],
  };
}

let traceSeq = 0;

interface HookRunContext {
  env: Record<string, string>;
  runDir: string;
  traceDir: string;
  instrumented: boolean;
  hookPath: string;
  hookShell: HookShell;
}

async function runHook(
  sessionId: string,
  worktree: string,
  kind: HookKind,
  turn: number,
  input: Record<string, unknown>,
  ctx: HookRunContext,
): Promise<HookSample> {
  const payload = {
    session_id: sessionId,
    transcript_path: join(ctx.runDir, "transcripts", `${sessionId}.jsonl`),
    cwd: worktree,
    permission_mode: "default",
    ...input,
  };
  const traceFile = ctx.instrumented ? join(ctx.traceDir, `hook-${++traceSeq}.json`) : undefined;
  const spec = hookSpawnSpec(ctx.hookShell, ctx.hookPath, ctx.instrumented);
  const spawnAt = performance.timeOrigin + performance.now();
  const child = spawn(spec.command, spec.args, {
    cwd: worktree,
    env: {
      ...ctx.env,
      CLAUDE_PROJECT_DIR: worktree,
      CLAUDE_PLUGIN_ROOT: ROOT,
      ...(traceFile === undefined ? {} : { RERAIL_BENCH_HOOK_TRACE_FILE: traceFile }),
    },
    stdio: ["pipe", "pipe", "pipe"],
    windowsHide: true,
    timeout: HOOK_TIMEOUT_MS,
  });
  child.stdin.end(JSON.stringify(payload));
  const [stdout, stderr, [code]] = await Promise.all([
    readStream(child.stdout),
    readStream(child.stderr),
    once(child, "close") as Promise<[number | null]>,
  ]);
  const closeAt = performance.timeOrigin + performance.now();
  if (code !== 0 || stdout.trim() === "") {
    throw new Error(`hook ${kind} (${sessionId}) failed code=${String(code)} stderr=${stderr.trim()}`);
  }
  const trace = traceFile === undefined ? undefined : (JSON.parse(readFileSync(traceFile, "utf8")) as HookTraceRecord);
  return {
    kind,
    sessionId,
    turn,
    spawnAt,
    closeAt,
    wallMs: closeAt - spawnAt,
    status: code,
    stderr,
    instrumented: ctx.instrumented,
    trace,
  };
}

function attachParts(samples: HookSample[], daemonRecords: readonly DaemonTraceRecord[]): void {
  const byEventId = new Map<string, DaemonTraceRecord>();
  for (const rec of daemonRecords) {
    if (rec.eventId !== null) byEventId.set(rec.eventId, rec);
  }
  for (const sample of samples) {
    const t = sample.trace;
    if (!t) continue;
    const eventReqs = t.requests.filter((r) => r.path === "/events");
    const mainReq = eventReqs[eventReqs.length - 1];
    const presFetch = t.fetches.filter((f) => f.path === "/api/presentation");
    const presReq = t.requests.filter((r) => r.path === "/api/presentation");
    const healthFetch = t.fetches.filter((f) => f.path === "/healthz");
    const healthReq = t.requests.filter((r) => r.path === "/healthz");
    const presentationCallMs = presFetch.reduce((s, f) => s + ((f.endAt ?? f.headersAt ?? f.startAt) - f.startAt), 0)
      + presReq.reduce((s, r) => s + ((r.endAt ?? r.responseAt ?? r.startAt) - r.startAt), 0);
    const healthzCallMs = healthFetch.reduce((s, f) => s + ((f.endAt ?? f.headersAt ?? f.startAt) - f.startAt), 0)
      + healthReq.reduce((s, r) => s + ((r.endAt ?? r.responseAt ?? r.startAt) - r.startAt), 0);

    const processStartMs = Math.max(0, t.preloadAt - sample.spawnAt);
    const moduleLoadMs = t.moduleLoadedAt !== null ? Math.max(0, t.moduleLoadedAt - t.preloadAt) : 0;

    let preConnectMs = 0;
    let firstLineToSendMs = moduleLoadMs;
    let connectMs = 0;
    let daemonQueueMs = 0;
    let daemonEventWorkMs = 0;
    let answerBackMs = 0;
    const eventId = mainReq?.eventId ?? null;

    if (mainReq) {
      const startRef = t.moduleLoadedAt ?? t.preloadAt;
      preConnectMs = Math.max(0, mainReq.startAt - startRef);
      firstLineToSendMs = Math.max(0, mainReq.startAt - t.preloadAt);
      connectMs = mainReq.connectAt !== null ? Math.max(0, mainReq.connectAt - mainReq.startAt) : 0;

      const dRec = eventId !== null ? byEventId.get(eventId) : undefined;
      if (dRec && dRec.resFinishAt !== null) {
        // Queue wait = socket/event-loop wait before daemon sees request + SessionLanes queue wait.
        const writtenOrConnect = mainReq.writtenAt ?? mainReq.connectAt ?? mainReq.startAt;
        const arrivalWait = Math.max(0, dRec.reqInAt - writtenOrConnect);
        const laneWait = dRec.lanes.reduce((sum, l) => sum + (l.enterAt !== null ? Math.max(0, l.enterAt - l.queuedAt) : 0), 0);
        const totalDaemonSpan = Math.max(0, dRec.resFinishAt - dRec.reqInAt);
        const clampedLaneWait = Math.min(laneWait, totalDaemonSpan);
        daemonQueueMs = arrivalWait + clampedLaneWait;
        daemonEventWorkMs = Math.max(0, totalDaemonSpan - clampedLaneWait);
        answerBackMs = Math.max(0, sample.closeAt - dRec.resFinishAt);
      } else {
        const respEnd = mainReq.endAt ?? mainReq.responseAt ?? mainReq.startAt;
        const writtenOrConnect = mainReq.writtenAt ?? mainReq.connectAt ?? mainReq.startAt;
        daemonEventWorkMs = Math.max(0, respEnd - writtenOrConnect);
        answerBackMs = Math.max(0, sample.closeAt - respEnd);
      }
    } else {
      const startRef = t.moduleLoadedAt ?? t.preloadAt;
      const doneRef = t.stdoutWriteAt ?? t.exitAt ?? sample.closeAt;
      preConnectMs = Math.max(0, doneRef - startRef);
      firstLineToSendMs = Math.max(0, doneRef - t.preloadAt);
      answerBackMs = Math.max(0, sample.closeAt - doneRef);
    }

    sample.parts = {
      totalMs: sample.wallMs,
      processStartMs,
      moduleLoadMs,
      preConnectMs,
      firstLineToSendMs,
      presentationCallMs,
      healthzCallMs,
      connectMs,
      daemonQueueMs,
      daemonEventWorkMs,
      answerBackMs,
      eventId,
    };
  }
}

// ---------------------------------------------------------------- CPU profile summarization (whole + per-event)

interface CpuProfileNode {
  id: number;
  callFrame: { functionName: string; url: string; lineNumber: number; columnNumber: number };
  hitCount?: number;
  children?: number[];
}

interface CpuProfile {
  nodes: CpuProfileNode[];
  startTime?: number;
  endTime?: number;
  samples?: number[];
  timeDeltas?: number[];
}

interface HotFunction {
  label: string;
  selfMs: number;
  selfPct: number;
  totalMs: number;
  totalPct: number;
}

interface EventCpuProfile {
  label: string;
  requestCount: number;
  activeMs: number;
  topSelf: HotFunction[];
  topTotal: HotFunction[];
}

function daemonRequestLabel(rec: DaemonTraceRecord): string {
  if (rec.path !== "/events") return `HTTP ${rec.path}`;
  switch (rec.eventKind) {
    case "session-start": return "SessionStart";
    case "session-end": return "SessionEnd";
    case "user-prompt": return "UserPromptSubmit";
    case "turn-end": return "Stop";
    case "assistant-message": return "Stop:assistant-message";
    case "call": return `PreToolUse:${rec.toolName ?? "unknown"}`;
    case "result": return `PostToolUse:${rec.toolName ?? "unknown"}`;
    default: return `Event:${rec.eventKind ?? "unknown"}`;
  }
}

function summarizeCpuProfile(
  profilePath: string,
  daemonRecords: readonly DaemonTraceRecord[],
): {
  totalMs: number;
  activeMs: number;
  idlePct: number;
  topSelf: HotFunction[];
  topTotal: HotFunction[];
  byEvent: EventCpuProfile[];
} {
  const profile = JSON.parse(readFileSync(profilePath, "utf8")) as CpuProfile;
  const nodesById = new Map<number, CpuProfileNode>();
  const parentOf = new Map<number, number>();
  for (const node of profile.nodes) {
    nodesById.set(node.id, node);
    for (const childId of node.children ?? []) parentOf.set(childId, node.id);
  }
  const samples = profile.samples ?? [];
  const deltas = profile.timeDeltas ?? [];
  const selfUs = new Map<string, number>();
  const totalUs = new Map<string, number>();
  let sumUs = 0;
  let idleUs = 0;

  // Per-event interval index sorted by start time (microseconds on hrtime monotonic clock, matching V8 startTime).
  const intervals = daemonRecords
    .filter((r) => typeof r.reqInUs === "number" && typeof r.resFinishUs === "number")
    .map((r) => ({ startUs: r.reqInUs!, endUs: r.resFinishUs!, label: daemonRequestLabel(r) }))
    .sort((a, b) => a.startUs - b.startUs);

  const reqCounts = new Map<string, number>();
  for (const iv of intervals) reqCounts.set(iv.label, (reqCounts.get(iv.label) ?? 0) + 1);

  interface EventBucket {
    activeUs: number;
    selfUs: Map<string, number>;
    totalUs: Map<string, number>;
  }
  const eventBuckets = new Map<string, EventBucket>();
  const bucketOf = (label: string): EventBucket => {
    let b = eventBuckets.get(label);
    if (!b) {
      b = { activeUs: 0, selfUs: new Map(), totalUs: new Map() };
      eventBuckets.set(label, b);
    }
    return b;
  };

  const shortUrl = (url: string): string => {
    if (!url) return "";
    const stripped = url.replace(/^file:\/\//, "");
    if (stripped.startsWith(ROOT)) return stripped.slice(ROOT.length + 1);
    return stripped;
  };
  const labelOf = (node: CpuProfileNode): string => {
    const fn = node.callFrame.functionName || "(anonymous)";
    const file = shortUrl(node.callFrame.url);
    return file ? `${fn} (${file}:${node.callFrame.lineNumber + 1})` : fn;
  };

  const hasClock = typeof profile.startTime === "number" && intervals.length > 0;
  let cursorUs = profile.startTime ?? 0;
  let scanStart = 0;

  for (let i = 0; i < samples.length; i += 1) {
    const id = samples[i]!;
    const dt = deltas[i] ?? 0;
    cursorUs += dt;
    sumUs += dt;
    const leaf = nodesById.get(id);
    if (!leaf) continue;
    const leafName = leaf.callFrame.functionName;
    if (leafName === "(idle)") {
      idleUs += dt;
      continue;
    }
    const leafLabel = labelOf(leaf);
    selfUs.set(leafLabel, (selfUs.get(leafLabel) ?? 0) + dt);
    const stackLabels: string[] = [];
    const seen = new Set<string>();
    let cur: number | undefined = id;
    while (cur !== undefined) {
      const node = nodesById.get(cur);
      if (node) {
        const lbl = labelOf(node);
        if (!seen.has(lbl)) {
          seen.add(lbl);
          stackLabels.push(lbl);
          totalUs.set(lbl, (totalUs.get(lbl) ?? 0) + dt);
        }
      }
      cur = parentOf.get(cur);
    }

    if (hasClock) {
      while (scanStart < intervals.length && intervals[scanStart]!.endUs < cursorUs) scanStart += 1;
      const activeLabels: string[] = [];
      for (let k = scanStart; k < intervals.length; k += 1) {
        const iv = intervals[k]!;
        if (iv.startUs > cursorUs) break;
        if (iv.endUs >= cursorUs) activeLabels.push(iv.label);
      }
      const targets = activeLabels.length > 0 ? activeLabels : ["(background)"];
      const share = dt / targets.length;
      for (const target of targets) {
        const b = bucketOf(target);
        b.activeUs += share;
        b.selfUs.set(leafLabel, (b.selfUs.get(leafLabel) ?? 0) + share);
        for (const lbl of stackLabels) {
          b.totalUs.set(lbl, (b.totalUs.get(lbl) ?? 0) + share);
        }
      }
    }
  }

  const buildList = (sMap: Map<string, number>, tMap: Map<string, number>, activeUs: number, limit: number): HotFunction[] =>
    [...tMap.entries()]
      .filter(([lbl]) => lbl !== "(root)" && lbl !== "(program)")
      .sort((a, b) => b[1] - a[1])
      .slice(0, limit)
      .map(([label]) => ({
        label,
        selfMs: round((sMap.get(label) ?? 0) / 1000, 1),
        selfPct: round(((sMap.get(label) ?? 0) / Math.max(1, activeUs)) * 100, 1),
        totalMs: round((tMap.get(label) ?? 0) / 1000, 1),
        totalPct: round(((tMap.get(label) ?? 0) / Math.max(1, activeUs)) * 100, 1),
      }));

  const buildSelfList = (sMap: Map<string, number>, tMap: Map<string, number>, activeUs: number, limit: number): HotFunction[] =>
    [...sMap.entries()]
      .filter(([lbl]) => lbl !== "(root)" && lbl !== "(program)")
      .sort((a, b) => b[1] - a[1])
      .slice(0, limit)
      .map(([label]) => ({
        label,
        selfMs: round((sMap.get(label) ?? 0) / 1000, 1),
        selfPct: round(((sMap.get(label) ?? 0) / Math.max(1, activeUs)) * 100, 1),
        totalMs: round((tMap.get(label) ?? 0) / 1000, 1),
        totalPct: round(((tMap.get(label) ?? 0) / Math.max(1, activeUs)) * 100, 1),
      }));

  const activeUs = Math.max(1, sumUs - idleUs);
  const byEvent: EventCpuProfile[] = [...eventBuckets.entries()]
    .sort((a, b) => b[1].activeUs - a[1].activeUs)
    .map(([label, b]) => ({
      label,
      requestCount: reqCounts.get(label) ?? 0,
      activeMs: round(b.activeUs / 1000, 1),
      topSelf: buildSelfList(b.selfUs, b.totalUs, b.activeUs, 8),
      topTotal: buildList(b.selfUs, b.totalUs, b.activeUs, 8),
    }));

  return {
    totalMs: round(sumUs / 1000, 1),
    activeMs: round((sumUs - idleUs) / 1000, 1),
    idlePct: sumUs > 0 ? round((idleUs / sumUs) * 100, 1) : 100,
    topSelf: buildSelfList(selfUs, totalUs, activeUs, 25),
    topTotal: buildList(selfUs, totalUs, activeUs, 25),
    byEvent,
  };
}

// ---------------------------------------------------------------- workload execution

async function runSessionTurns(
  sessionIndex: number,
  worktree: string,
  turns: number,
  turnGapMs: number,
  ctx: HookRunContext,
): Promise<HookSample[]> {
  const sessionId = `bench-s${sessionIndex}`;
  const samples: HookSample[] = [];
  samples.push(await runHook(sessionId, worktree, "SessionStart", 0, { hook_event_name: "SessionStart", source: "startup" }, ctx));

  for (let t = 1; t <= turns; t += 1) {
    if (t > 1) await delay(turnGapMs);
    const promptId = `p-${sessionIndex}-${t}`;
    const modDir = `src/domain-${String((sessionIndex * 7 + t) % 40).padStart(2, "0")}`;
    const readRel = `${modDir}/module-00.ts`;
    const editRel = `${modDir}/module-01.ts`;
    const writeRel = `${modDir}/generated-s${sessionIndex}-t${t}.ts`;
    const readAbs = join(worktree, readRel);
    const editAbs = join(worktree, editRel);
    const writeAbs = join(worktree, writeRel);

    samples.push(await runHook(sessionId, worktree, "UserPromptSubmit", t, {
      hook_event_name: "UserPromptSubmit",
      prompt_id: promptId,
      prompt: `Update ${editRel} and create ${writeRel} for turn ${t}`,
    }, ctx));

    // Read
    const readId = `read-${sessionIndex}-${t}`;
    samples.push(await runHook(sessionId, worktree, "PreToolUse:Read", t, {
      hook_event_name: "PreToolUse",
      tool_name: "Read",
      tool_use_id: readId,
      tool_input: { file_path: readAbs },
    }, ctx));
    const readContent = readFileSync(readAbs, "utf8");
    samples.push(await runHook(sessionId, worktree, "PostToolUse:Read", t, {
      hook_event_name: "PostToolUse",
      tool_name: "Read",
      tool_use_id: readId,
      tool_input: { file_path: readAbs },
      tool_response: { type: "text", file: { filePath: readAbs, content: readContent } },
    }, ctx));

    // Edit
    const editId = `edit-${sessionIndex}-${t}`;
    const beforeEdit = readFileSync(editAbs, "utf8");
    const editLine = `export const turnStamp_${sessionIndex}_${t} = ${t};\n`;
    const afterEdit = `${beforeEdit}${editLine}`;
    samples.push(await runHook(sessionId, worktree, "PreToolUse:Edit", t, {
      hook_event_name: "PreToolUse",
      tool_name: "Edit",
      tool_use_id: editId,
      tool_input: { file_path: editAbs, old_string: beforeEdit.slice(-40), new_string: `${beforeEdit.slice(-40)}${editLine}` },
    }, ctx));
    writeFileSync(editAbs, afterEdit);
    samples.push(await runHook(sessionId, worktree, "PostToolUse:Edit", t, {
      hook_event_name: "PostToolUse",
      tool_name: "Edit",
      tool_use_id: editId,
      tool_input: { file_path: editAbs, old_string: beforeEdit.slice(-40), new_string: `${beforeEdit.slice(-40)}${editLine}` },
      tool_response: { filePath: editAbs, originalFile: beforeEdit },
    }, ctx));

    // Write
    const writeId = `write-${sessionIndex}-${t}`;
    const writeBody = `export function generated_${sessionIndex}_${t}(x: number): number {\n  return x + ${t};\n}\n`;
    samples.push(await runHook(sessionId, worktree, "PreToolUse:Write", t, {
      hook_event_name: "PreToolUse",
      tool_name: "Write",
      tool_use_id: writeId,
      tool_input: { file_path: writeAbs, content: writeBody },
    }, ctx));
    writeFileSync(writeAbs, writeBody);
    samples.push(await runHook(sessionId, worktree, "PostToolUse:Write", t, {
      hook_event_name: "PostToolUse",
      tool_name: "Write",
      tool_use_id: writeId,
      tool_input: { file_path: writeAbs, content: writeBody },
      tool_response: { type: "create", filePath: writeAbs },
    }, ctx));

    // Bash (realistic shell command; every 3rd turn writes a tiny scratch file in the worktree too)
    const bashId = `bash-${sessionIndex}-${t}`;
    const cmd = t % 3 === 0 ? `echo "turn ${t}" > .bench-scratch-${sessionIndex}.txt` : `git status --short`;
    samples.push(await runHook(sessionId, worktree, "PreToolUse:Bash", t, {
      hook_event_name: "PreToolUse",
      tool_name: "Bash",
      tool_use_id: bashId,
      tool_input: { command: cmd },
    }, ctx));
    if (t % 3 === 0) writeFileSync(join(worktree, `.bench-scratch-${sessionIndex}.txt`), `turn ${t}\n`);
    samples.push(await runHook(sessionId, worktree, "PostToolUse:Bash", t, {
      hook_event_name: "PostToolUse",
      tool_name: "Bash",
      tool_use_id: bashId,
      tool_input: { command: cmd },
      tool_response: { stdout: "", stderr: "", interrupted: false },
    }, ctx));

    // Stop
    samples.push(await runHook(sessionId, worktree, "Stop", t, {
      hook_event_name: "Stop",
      prompt_id: promptId,
      last_assistant_message: `Completed turn ${t} in session ${sessionIndex}.`,
      background_tasks: [],
    }, ctx));
  }

  samples.push(await runHook(sessionId, worktree, "SessionEnd", turns + 1, { hook_event_name: "SessionEnd", reason: "clear" }, ctx));
  return samples;
}

interface StatPair {
  p50: number;
  p95: number;
  max: number;
}

function stats(values: readonly number[]): StatPair {
  if (values.length === 0) return { p50: 0, p95: 0, max: 0 };
  return {
    p50: round(percentile(values, 50), 1),
    p95: round(percentile(values, 95), 1),
    max: round(Math.max(...values), 1),
  };
}

interface KindBreakdown {
  kind: HookKind;
  count: number;
  total: StatPair;
  processStart: StatPair;
  moduleLoad: StatPair;
  preConnect: StatPair;
  firstLineToSend: StatPair;
  presentationCall: StatPair;
  healthzCall: StatPair;
  connect: StatPair;
  daemonQueue: StatPair;
  daemonEventWork: StatPair;
  answerBack: StatPair;
}

interface FirstEditBreakdown {
  firstEditPre: StatPair;
  steadyEditPre: StatPair;
  firstEditPostTotal: StatPair;
  firstEditPostDaemon: StatPair;
  steadyEditPostTotal: StatPair;
  steadyEditPostDaemon: StatPair;
  firstWritePostTotal: StatPair;
  firstWritePostDaemon: StatPair;
  steadyWritePostTotal: StatPair;
  steadyWritePostDaemon: StatPair;
  allEditWriteTotal: StatPair;
  allEditWriteDaemon: StatPair;
}

function summarizeScenario(samples: readonly HookSample[]): KindBreakdown[] {
  return ALL_HOOK_KINDS.map((kind) => {
    const rows = samples.filter((s) => s.kind === kind && s.parts !== undefined).map((s) => s.parts!);
    return {
      kind,
      count: rows.length,
      total: stats(rows.map((r) => r.totalMs)),
      processStart: stats(rows.map((r) => r.processStartMs)),
      moduleLoad: stats(rows.map((r) => r.moduleLoadMs)),
      preConnect: stats(rows.map((r) => r.preConnectMs)),
      firstLineToSend: stats(rows.map((r) => r.firstLineToSendMs)),
      presentationCall: stats(rows.map((r) => r.presentationCallMs)),
      healthzCall: stats(rows.map((r) => r.healthzCallMs)),
      connect: stats(rows.map((r) => r.connectMs)),
      daemonQueue: stats(rows.map((r) => r.daemonQueueMs)),
      daemonEventWork: stats(rows.map((r) => r.daemonEventWorkMs)),
      answerBack: stats(rows.map((r) => r.answerBackMs)),
    };
  });
}

function summarizeFirstEdits(samples: readonly HookSample[]): FirstEditBreakdown {
  const by = (kind: HookKind, first: boolean) =>
    samples.filter((s) => s.kind === kind && (first ? s.turn === 1 : s.turn > 1));
  const daemonOf = (list: readonly HookSample[]) =>
    list.filter((s) => s.parts !== undefined).map((s) => s.parts!.daemonEventWorkMs);
  const totalOf = (list: readonly HookSample[]) => list.map((s) => s.wallMs);
  const allEditWrite = samples.filter((s) => s.kind === "PostToolUse:Edit" || s.kind === "PostToolUse:Write");
  return {
    firstEditPre: stats(totalOf(by("PreToolUse:Edit", true))),
    steadyEditPre: stats(totalOf(by("PreToolUse:Edit", false))),
    firstEditPostTotal: stats(totalOf(by("PostToolUse:Edit", true))),
    firstEditPostDaemon: stats(daemonOf(by("PostToolUse:Edit", true))),
    steadyEditPostTotal: stats(totalOf(by("PostToolUse:Edit", false))),
    steadyEditPostDaemon: stats(daemonOf(by("PostToolUse:Edit", false))),
    firstWritePostTotal: stats(totalOf(by("PostToolUse:Write", true))),
    firstWritePostDaemon: stats(daemonOf(by("PostToolUse:Write", true))),
    steadyWritePostTotal: stats(totalOf(by("PostToolUse:Write", false))),
    steadyWritePostDaemon: stats(daemonOf(by("PostToolUse:Write", false))),
    allEditWriteTotal: stats(totalOf(allEditWrite)),
    allEditWriteDaemon: stats(daemonOf(allEditWrite)),
  };
}

function formatTable(rows: readonly KindBreakdown[]): string {
  const header = "| Hook kind | N | Total p50 / p95 | Proc start | Mod load | Pre-send (pres + healthz) | T5 (load+pre) | Connect | Queue | Daemon work | Answer back |";
  const sep = "|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|";
  const fmt = (s: StatPair) => `${s.p50} / ${s.p95}`;
  const lines = rows.map((r) =>
    `| ${r.kind} | ${r.count} | ${fmt(r.total)} | ${fmt(r.processStart)} | ${fmt(r.moduleLoad)} | ${fmt(r.preConnect)} (${r.presentationCall.p50}+${r.healthzCall.p50}) | ${fmt(r.firstLineToSend)} | ${fmt(r.connect)} | ${fmt(r.daemonQueue)} | ${fmt(r.daemonEventWork)} | ${fmt(r.answerBack)} |`,
  );
  return [header, sep, ...lines].join("\n");
}

function summarizeTimeline(timelineFile: string): Array<{ phase: string; count: number; totalCpuS: number; maxCpuS: number }> {
  if (!existsSync(timelineFile)) return [];
  const entries = readFileSync(timelineFile, "utf8")
    .trim()
    .split("\n")
    .filter(Boolean)
    .map((line) => JSON.parse(line) as TimelineEntry);
  const byPhase = new Map<string, { count: number; totalCpuS: number; maxCpuS: number }>();
  const pattern = /RERAIL_TIMELINE\s+(\S+)\s+([^:]+):\s+([0-9.]+)\s+s\s+CPU/;
  for (const entry of entries) {
    const m = pattern.exec(entry.line);
    if (!m) continue;
    const key = `${m[1]}:${m[2]!.trim()}`;
    const cpu = Number(m[3]);
    const prev = byPhase.get(key) ?? { count: 0, totalCpuS: 0, maxCpuS: 0 };
    prev.count += 1;
    prev.totalCpuS += cpu;
    prev.maxCpuS = Math.max(prev.maxCpuS, cpu);
    byPhase.set(key, prev);
  }
  return [...byPhase.entries()]
    .map(([phase, agg]) => ({ phase, count: agg.count, totalCpuS: round(agg.totalCpuS, 3), maxCpuS: round(agg.maxCpuS, 3) }))
    .sort((a, b) => b.totalCpuS - a.totalCpuS);
}

interface ScenarioResult {
  name: string;
  sessions: number;
  turns: number;
  trackedFiles: number;
  worktrees: number;
  recordedWorktrees: boolean;
  auditCounts: { total: number; completed: number; failed: number } | undefined;
  breakdown: KindBreakdown[];
  firstEdits: FirstEditBreakdown;
  appendixHookTotal: StatPair;
  allHookTotal: StatPair;
  t5FirstLineToSend: StatPair;
  processStartAll: StatPair;
  daemonSummary: DaemonSummary | null;
  cpuProfile: ReturnType<typeof summarizeCpuProfile> | null;
  timeline: ReturnType<typeof summarizeTimeline>;
}

async function runScenario(
  name: string,
  sessionCount: number,
  turns: number,
  opts: Options,
  launch: Launch,
): Promise<ScenarioResult> {
  const runDir = join(opts.out, name);
  const rerailHome = join(runDir, "home");
  const traceDir = join(runDir, "traces");
  mkdirSync(rerailHome, { recursive: true });
  mkdirSync(traceDir, { recursive: true });
  mkdirSync(join(runDir, "transcripts"), { recursive: true });

  const modelDir = ensureModelDir(opts.out);
  const env = { ...inheritedEnv(), RERAIL_HOME: rerailHome, RERAIL_AUTOSTART: "0", RERAIL_MODEL_PATH: modelDir };
  const { main, worktrees, trackedFiles } = makeRepository(runDir, opts.files, opts.worktrees, env);
  await setUpRepositories(launch, env, [{ main, packs: PACKS }]);
  if (opts.recordWorktrees) await recordWorktreesInDb(launch, env, worktrees);

  const daemonTraceFile = join(runDir, "daemon-trace.jsonl");
  const cpuProfileFile = join(runDir, "daemon.cpuprofile");
  const daemonSummaryFile = join(runDir, "daemon-summary.json");
  const timelineFile = opts.timeline ? join(runDir, "native-timeline.jsonl") : undefined;
  const daemon = await startInstrumentedDaemon(launch, env, runDir, rerailHome, main, daemonTraceFile, cpuProfileFile, daemonSummaryFile, timelineFile);

  let allSamples: HookSample[] = [];
  try {
    await delay(300);
    await controlProfile(daemon, "start-profile", `${daemonSummaryFile}.started`);

    const sessionPromises: Promise<HookSample[]>[] = [];
    for (let s = 0; s < sessionCount; s += 1) {
      const wt = worktrees[s % worktrees.length]!;
      sessionPromises.push(
        (async () => {
          if (s > 0) await delay(s * 400);
          return await runSessionTurns(s, wt, turns, opts.turnGapMs, {
            env,
            runDir,
            traceDir,
            instrumented: true,
            hookPath: opts.hookPath,
            hookShell: opts.hookShell,
          });
        })(),
      );
    }
    allSamples = (await Promise.all(sessionPromises)).flat();
    await controlProfile(daemon, "stop-profile", daemonSummaryFile);
  } finally {
    await stopDaemon(daemon, env);
  }

  const daemonRecords: DaemonTraceRecord[] = existsSync(daemonTraceFile)
    ? readFileSync(daemonTraceFile, "utf8")
        .trim()
        .split("\n")
        .filter(Boolean)
        .map((line) => JSON.parse(line) as DaemonTraceRecord)
    : [];
  const failedEvents = daemonRecords.filter((r) => r.path === "/events" && r.status !== 200);
  if (failedEvents.length > 0) {
    throw new Error(`${name}: ${failedEvents.length} /events requests returned non-200 (first: status=${String(failedEvents[0]?.status)} eventId=${String(failedEvents[0]?.eventId)})`);
  }
  const dbPath = join(rerailHome, "rerail.sqlite");
  const [auditCounts] = query<{ total: number; completed: number; failed: number }>(
    dbPath,
    "SELECT count(*) AS total, sum(CASE WHEN status = 'completed' THEN 1 ELSE 0 END) AS completed, sum(CASE WHEN status = 'failed' THEN 1 ELSE 0 END) AS failed FROM audits",
  );
  const { failures } = readHookFailures(rerailHome, 0);
  if (failures.length > 0) {
    throw new Error(`${name}: Rerail recorded ${failures.length} hook failures; first: ${failures[0]?.reason}`);
  }
  if (!auditCounts?.total || auditCounts.completed !== auditCounts.total || auditCounts.failed !== 0) {
    throw new Error(`${name}: expected every audit to complete, got ${JSON.stringify(auditCounts)}`);
  }
  attachParts(allSamples, daemonRecords);

  const breakdown = summarizeScenario(allSamples);
  const firstEdits = summarizeFirstEdits(allSamples);
  const appendixRows = allSamples.filter((s) => (APPENDIX_HOOK_KINDS as readonly string[]).includes(s.kind));
  const appendixHookTotal = stats(appendixRows.map((s) => s.wallMs));
  const allHookTotal = stats(allSamples.map((s) => s.wallMs));
  const t5FirstLineToSend = stats(appendixRows.filter((s) => s.parts !== undefined).map((s) => s.parts!.firstLineToSendMs));
  const processStartAll = stats(appendixRows.filter((s) => s.parts !== undefined).map((s) => s.parts!.processStartMs));

  const daemonSummary = existsSync(daemonSummaryFile)
    ? (JSON.parse(readFileSync(daemonSummaryFile, "utf8")) as DaemonSummary)
    : null;
  const cpuProfile = existsSync(cpuProfileFile) ? summarizeCpuProfile(cpuProfileFile, daemonRecords) : null;
  const timeline = timelineFile ? summarizeTimeline(timelineFile) : [];

  const result: ScenarioResult = {
    name,
    sessions: sessionCount,
    turns,
    trackedFiles,
    worktrees: worktrees.length,
    recordedWorktrees: opts.recordWorktrees,
    auditCounts,
    breakdown,
    firstEdits,
    appendixHookTotal,
    allHookTotal,
    t5FirstLineToSend,
    processStartAll,
    daemonSummary,
    cpuProfile,
    timeline,
  };
  writeFileSync(join(runDir, "results.json"), `${JSON.stringify(result, null, 2)}\n`);
  if (!opts.keep) {
    for (const sub of ["repo", "wt", "traces", "home"]) {
      rmSync(join(runDir, sub), { recursive: true, force: true });
    }
  }
  return result;
}

interface UnprobedResult {
  name: string;
  turns: number;
  auditCounts: { total: number; completed: number; failed: number } | undefined;
  appendixHookTotal: StatPair;
  allHookTotal: StatPair;
  byKind: Record<string, StatPair>;
  firstEdits: FirstEditBreakdown;
}

/** Runs one full 1-session pass with neither daemon-probe.mjs nor hook-probe.mjs to measure exact probe cost. */
async function runUnprobedPass(opts: Options, launch: Launch): Promise<UnprobedResult> {
  const name = "unprobed-1-session";
  const runDir = join(opts.out, name);
  const rerailHome = join(runDir, "home");
  const traceDir = join(runDir, "traces");
  mkdirSync(rerailHome, { recursive: true });
  mkdirSync(traceDir, { recursive: true });
  mkdirSync(join(runDir, "transcripts"), { recursive: true });

  const modelDir = ensureModelDir(opts.out);
  const env = { ...inheritedEnv(), RERAIL_HOME: rerailHome, RERAIL_AUTOSTART: "0", RERAIL_MODEL_PATH: modelDir };
  const { main, worktrees } = makeRepository(runDir, opts.files, opts.worktrees, env);
  await setUpRepositories(launch, env, [{ main, packs: PACKS }]);
  if (opts.recordWorktrees) await recordWorktreesInDb(launch, env, worktrees);

  const daemon = await startDaemon(launch, env, runDir, rerailHome, main);
  let samples: HookSample[] = [];
  try {
    await delay(300);
    samples = await runSessionTurns(0, worktrees[0]!, opts.turns1, opts.turnGapMs, {
      env,
      runDir,
      traceDir,
      instrumented: false,
      hookPath: opts.hookPath,
      hookShell: opts.hookShell,
    });
  } finally {
    await stopDaemon(daemon, env);
  }

  const dbPath = join(rerailHome, "rerail.sqlite");
  const [auditCounts] = query<{ total: number; completed: number; failed: number }>(
    dbPath,
    "SELECT count(*) AS total, sum(CASE WHEN status = 'completed' THEN 1 ELSE 0 END) AS completed, sum(CASE WHEN status = 'failed' THEN 1 ELSE 0 END) AS failed FROM audits",
  );
  const { failures } = readHookFailures(rerailHome, 0);
  if (failures.length > 0) {
    throw new Error(`${name}: Rerail recorded ${failures.length} hook failures; first: ${failures[0]?.reason}`);
  }
  if (!auditCounts?.total || auditCounts.completed !== auditCounts.total || auditCounts.failed !== 0) {
    throw new Error(`${name}: expected every audit to complete, got ${JSON.stringify(auditCounts)}`);
  }

  const byKind: Record<string, StatPair> = {};
  for (const kind of ALL_HOOK_KINDS) {
    const vals = samples.filter((s) => s.kind === kind).map((s) => s.wallMs);
    if (vals.length > 0) byKind[kind] = stats(vals);
  }
  const appendixRows = samples.filter((s) => (APPENDIX_HOOK_KINDS as readonly string[]).includes(s.kind));
  const result: UnprobedResult = {
    name,
    turns: opts.turns1,
    auditCounts,
    appendixHookTotal: stats(appendixRows.map((s) => s.wallMs)),
    allHookTotal: stats(samples.map((s) => s.wallMs)),
    byKind,
    firstEdits: summarizeFirstEdits(samples),
  };
  writeFileSync(join(runDir, "results.json"), `${JSON.stringify(result, null, 2)}\n`);
  if (!opts.keep) {
    for (const sub of ["repo", "wt", "traces", "home"]) {
      rmSync(join(runDir, sub), { recursive: true, force: true });
    }
  }
  return result;
}

interface ColdStartResult {
  runs: number;
  unprobed: StatPair;
  unprobedWallMs: number[];
  probed: StatPair;
  probedBreakdown: KindBreakdown | null;
  reusedUnprobed: StatPair;
  reusedUnprobedWallMs: number[];
  reusedProbed: StatPair;
  reusedProbedBreakdown: KindBreakdown | null;
}

/** Waits for an autostarted daemon to write `daemon.json` and answer `/healthz`, then stops it cleanly. */
async function waitAndStopAutostartedDaemon(rerailHome: string, env: Record<string, string>): Promise<void> {
  const stateFile = join(rerailHome, "daemon.json");
  const deadline = Date.now() + 15_000;
  while (Date.now() < deadline) {
    if (existsSync(stateFile)) {
      try {
        const state = JSON.parse(readFileSync(stateFile, "utf8")) as { url: string; accessToken: string };
        const resp = await fetch(`${new URL(state.url).origin}/healthz`, {
          headers: { [DAEMON_ACCESS_HEADER]: state.accessToken },
        }).catch(() => undefined);
        if (resp?.ok === true) break;
      } catch {
        // State file may still be updating.
      }
    }
    await delay(50);
  }
  await stopRecordedDaemon(rerailHome, env);
}

/** Measures T6: first hook of a session (`SessionStart`) while no daemon is running (`RERAIL_AUTOSTART=1`). */
async function runColdStarts(opts: Options, launch: Launch): Promise<ColdStartResult> {
  const runDir = join(opts.out, "cold-start");
  const traceDir = join(runDir, "traces");
  mkdirSync(traceDir, { recursive: true });
  mkdirSync(join(runDir, "transcripts"), { recursive: true });

  const modelDir = ensureModelDir(opts.out);
  const baseEnv = { ...inheritedEnv(), RERAIL_AUTOSTART: "1", RERAIL_MODEL_PATH: modelDir };
  const { main, worktrees } = makeRepository(runDir, Math.min(opts.files, 200), Math.min(opts.worktrees, 4), baseEnv);

  const unprobedWallMs: number[] = [];
  const probedSamples: HookSample[] = [];
  const reusedUnprobedWallMs: number[] = [];
  const reusedProbedSamples: HookSample[] = [];

  for (let i = 0; i < opts.coldStarts; i += 1) {
    const rerailHome = join(runDir, `home-u-${i}`);
    mkdirSync(rerailHome, { recursive: true });
    const env = { ...baseEnv, RERAIL_HOME: rerailHome };
    await setUpRepositories(launch, env, [{ main, packs: PACKS }]);
    try {
      const sample = await runHook(`cold-u-${i}`, worktrees[0]!, "SessionStart", 0, {
        hook_event_name: "SessionStart",
        source: "startup",
      }, { env, runDir, traceDir, instrumented: false, hookPath: opts.hookPath, hookShell: opts.hookShell });
      unprobedWallMs.push(round(sample.wallMs, 1));
    } finally {
      await waitAndStopAutostartedDaemon(rerailHome, env);
      if (!opts.keep) rmSync(rerailHome, { recursive: true, force: true });
    }
  }

  const probedCount = Math.min(3, opts.coldStarts);
  for (let i = 0; i < probedCount; i += 1) {
    const rerailHome = join(runDir, `home-p-${i}`);
    mkdirSync(rerailHome, { recursive: true });
    const env = { ...baseEnv, RERAIL_HOME: rerailHome };
    await setUpRepositories(launch, env, [{ main, packs: PACKS }]);
    try {
      const sample = await runHook(`cold-p-${i}`, worktrees[0]!, "SessionStart", 0, {
        hook_event_name: "SessionStart",
        source: "startup",
      }, { env, runDir, traceDir, instrumented: true, hookPath: opts.hookPath, hookShell: opts.hookShell });
      probedSamples.push(sample);
    } finally {
      await waitAndStopAutostartedDaemon(rerailHome, env);
      if (!opts.keep) rmSync(rerailHome, { recursive: true, force: true });
    }
  }

  // Reused home: one setup + one priming start/stop so pack_compile_checks is populated, matching a user restarting
  // after daemon stop or reboot rather than a brand-new empty Rerail home.
  const reusedHome = join(runDir, "home-reused");
  mkdirSync(reusedHome, { recursive: true });
  const reusedEnv = { ...baseEnv, RERAIL_HOME: reusedHome };
  await setUpRepositories(launch, reusedEnv, [{ main, packs: PACKS }]);
  try {
    await runHook("cold-reused-prime", worktrees[0]!, "SessionStart", 0, {
      hook_event_name: "SessionStart",
      source: "startup",
    }, { env: reusedEnv, runDir, traceDir, instrumented: false, hookPath: opts.hookPath, hookShell: opts.hookShell });
    await waitAndStopAutostartedDaemon(reusedHome, reusedEnv);

    for (let i = 0; i < opts.coldStarts; i += 1) {
      try {
        const sample = await runHook(`cold-ru-${i}`, worktrees[0]!, "SessionStart", 0, {
          hook_event_name: "SessionStart",
          source: "startup",
        }, { env: reusedEnv, runDir, traceDir, instrumented: false, hookPath: opts.hookPath, hookShell: opts.hookShell });
        reusedUnprobedWallMs.push(round(sample.wallMs, 1));
      } finally {
        await waitAndStopAutostartedDaemon(reusedHome, reusedEnv);
      }
    }

    for (let i = 0; i < probedCount; i += 1) {
      try {
        const sample = await runHook(`cold-rp-${i}`, worktrees[0]!, "SessionStart", 0, {
          hook_event_name: "SessionStart",
          source: "startup",
        }, { env: reusedEnv, runDir, traceDir, instrumented: true, hookPath: opts.hookPath, hookShell: opts.hookShell });
        reusedProbedSamples.push(sample);
      } finally {
        await waitAndStopAutostartedDaemon(reusedHome, reusedEnv);
      }
    }
  } finally {
    await waitAndStopAutostartedDaemon(reusedHome, reusedEnv);
    if (!opts.keep) rmSync(reusedHome, { recursive: true, force: true });
  }

  attachParts(probedSamples, []);
  attachParts(reusedProbedSamples, []);
  const probedBreakdown = summarizeScenario(probedSamples).find((r) => r.kind === "SessionStart") ?? null;
  const reusedProbedBreakdown = summarizeScenario(reusedProbedSamples).find((r) => r.kind === "SessionStart") ?? null;
  const result: ColdStartResult = {
    runs: opts.coldStarts,
    unprobed: stats(unprobedWallMs),
    unprobedWallMs,
    probed: stats(probedSamples.map((s) => s.wallMs)),
    probedBreakdown,
    reusedUnprobed: stats(reusedUnprobedWallMs),
    reusedUnprobedWallMs,
    reusedProbed: stats(reusedProbedSamples.map((s) => s.wallMs)),
    reusedProbedBreakdown,
  };
  writeFileSync(join(runDir, "results.json"), `${JSON.stringify(result, null, 2)}\n`);
  if (!opts.keep) {
    for (const sub of ["repo", "wt", "traces"]) {
      rmSync(join(runDir, sub), { recursive: true, force: true });
    }
  }
  return result;
}

async function main(): Promise<void> {
  const opts = parseOptions();
  mkdirSync(opts.out, { recursive: true });
  const { launch, notes } = chooseLaunch();
  for (const note of notes) console.error(note);

  const onExit = () => killAllChildren();
  process.on("SIGINT", () => {
    onExit();
    process.exit(130);
  });
  process.on("SIGTERM", () => {
    onExit();
    process.exit(143);
  });
  process.on("exit", onExit);

  console.error(`Output directory: ${opts.out}`);
  console.error(`Host: ${platform()} ${release()}, ${cpus()[0]?.model ?? "unknown"}, ${availableParallelism()} CPUs, load=${loadavg().map((n) => n.toFixed(2)).join(",")}`);
  console.error(`Config: host=${opts.host}, hookShell=${opts.hookShell}, files=${opts.files}, worktrees=${opts.worktrees}, recordWorktrees=${String(opts.recordWorktrees)}, scenarios=${[...opts.scenarios].join(",")}`);

  const s1 = opts.scenarios.has("1") ? await runScenario("1-session", 1, opts.turns1, opts, launch) : undefined;
  const s4 = opts.scenarios.has("4") ? await runScenario("4-sessions", 4, opts.turns4, opts, launch) : undefined;
  const s8 = opts.scenarios.has("8") ? await runScenario("8-sessions", 8, opts.turns8, opts, launch) : undefined;
  const unprobed = opts.scenarios.has("unprobed") ? await runUnprobedPass(opts, launch) : undefined;
  const cold = opts.scenarios.has("cold") ? await runColdStarts(opts, launch) : undefined;

  for (const res of [s1, s4, s8].filter((r): r is ScenarioResult => r !== undefined)) {
    console.log(`\n## ${res.name} (${res.sessions} session(s), ${res.turns} turns/session, ${res.trackedFiles} tracked files, ${res.worktrees} worktrees${res.recordedWorktrees ? ", all recorded in SQLite" : ""})`);
    console.log(`Appendix 10 kinds: p50=${res.appendixHookTotal.p50} ms, p95=${res.appendixHookTotal.p95} ms, max=${res.appendixHookTotal.max} ms`);
    console.log(`All 12 kinds (incl. SessionStart/End): p50=${res.allHookTotal.p50} ms, p95=${res.allHookTotal.p95} ms, max=${res.allHookTotal.max} ms; audits=${JSON.stringify(res.auditCounts)}`);
    console.log(`T5 (first line to request sent): p50=${res.t5FirstLineToSend.p50} ms, p95=${res.t5FirstLineToSend.p95} ms | Process start: p50=${res.processStartAll.p50} ms, p95=${res.processStartAll.p95} ms`);
    console.log(`T3 Edit+Write checks (all turns): total p50/p95=${res.firstEdits.allEditWriteTotal.p50}/${res.firstEdits.allEditWriteTotal.p95} ms, daemon p50/p95=${res.firstEdits.allEditWriteDaemon.p50}/${res.firstEdits.allEditWriteDaemon.p95} ms`);
    console.log(`First edit apart (turn 1 vs steady): PreToolUse:Edit ${res.firstEdits.firstEditPre.p50}/${res.firstEdits.firstEditPre.p95} vs ${res.firstEdits.steadyEditPre.p50}/${res.firstEdits.steadyEditPre.p95} ms | PostToolUse:Edit daemon ${res.firstEdits.firstEditPostDaemon.p50}/${res.firstEdits.firstEditPostDaemon.p95} vs ${res.firstEdits.steadyEditPostDaemon.p50}/${res.firstEdits.steadyEditPostDaemon.p95} ms | PostToolUse:Write daemon ${res.firstEdits.firstWritePostDaemon.p50}/${res.firstEdits.firstWritePostDaemon.p95} vs ${res.firstEdits.steadyWritePostDaemon.p50}/${res.firstEdits.steadyWritePostDaemon.p95} ms\n`);
    console.log(formatTable(res.breakdown));
    if (res.daemonSummary) {
      console.log("\nDaemon counters:", JSON.stringify(res.daemonSummary.counters));
      console.log("Daemon event-loop delay (ms):", JSON.stringify(res.daemonSummary.eventLoopDelayMs));
    }
    if (res.cpuProfile) {
      console.log(`\nDaemon CPU profile: total=${res.cpuProfile.totalMs} ms, active=${res.cpuProfile.activeMs} ms, idle=${res.cpuProfile.idlePct}%`);
      console.log("Top total functions:");
      for (const fn of res.cpuProfile.topTotal.slice(0, 12)) {
        console.log(`  total=${String(fn.totalMs).padStart(7)} ms (${String(fn.totalPct).padStart(5)}%)  self=${String(fn.selfMs).padStart(6)} ms (${String(fn.selfPct).padStart(5)}%)  ${fn.label}`);
      }
      console.log("Per-event daemon CPU functions:");
      for (const ev of res.cpuProfile.byEvent) {
        const top = ev.topTotal.slice(0, 4).map((f) => `${f.label} (${f.totalMs}ms)`).join("; ");
        console.log(`  ${ev.label.padEnd(24)} reqs=${String(ev.requestCount).padStart(3)} active=${String(ev.activeMs).padStart(6)} ms | ${top}`);
      }
    }
    if (res.timeline.length > 0) {
      console.log("\nNative RERAIL_TIMELINE phases (top 15 by CPU):");
      for (const item of res.timeline.slice(0, 15)) {
        console.log(`  ${item.phase.padEnd(36)} count=${String(item.count).padStart(3)} totalCpu=${item.totalCpuS}s maxCpu=${item.maxCpuS}s`);
      }
    }
  }

  if (unprobed) {
    console.log(`\n## Unprobed 1-session pass (${unprobed.turns} turns, no daemon-probe, no hook-probe)`);
    console.log(`Appendix 10 kinds: p50=${unprobed.appendixHookTotal.p50} ms, p95=${unprobed.appendixHookTotal.p95} ms, max=${unprobed.appendixHookTotal.max} ms`);
    console.log(`All 12 kinds: p50=${unprobed.allHookTotal.p50} ms, p95=${unprobed.allHookTotal.p95} ms, max=${unprobed.allHookTotal.max} ms; audits=${JSON.stringify(unprobed.auditCounts)}`);
    if (s1) {
      console.log(`Probe cost (probed - unprobed, 10 kinds): p50=${round(s1.appendixHookTotal.p50 - unprobed.appendixHookTotal.p50, 1)} ms, p95=${round(s1.appendixHookTotal.p95 - unprobed.appendixHookTotal.p95, 1)} ms`);
    }
    for (const kind of ALL_HOOK_KINDS) {
      const u = unprobed.byKind[kind];
      if (!u) continue;
      const p = s1?.breakdown.find((r) => r.kind === kind)?.total;
      const delta = p ? ` (probe delta p50=${round(p.p50 - u.p50, 1)} ms)` : "";
      console.log(`  ${kind.padEnd(20)} unprobed p50/p95=${u.p50}/${u.p95} ms${delta}`);
    }
  }

  if (cold) {
    console.log(`\n## Cold-start first hook with no daemon (T6, ${cold.runs} runs)`);
    console.log(`Fresh home unprobed SessionStart:  p50=${cold.unprobed.p50} ms, p95=${cold.unprobed.p95} ms, max=${cold.unprobed.max} ms (samples: ${cold.unprobedWallMs.join(", ")})`);
    console.log(`Fresh home probed SessionStart:    p50=${cold.probed.p50} ms, p95=${cold.probed.p95} ms, max=${cold.probed.max} ms`);
    if (cold.probedBreakdown) {
      console.log(formatTable([cold.probedBreakdown]));
    }
    console.log(`Reused home unprobed SessionStart: p50=${cold.reusedUnprobed.p50} ms, p95=${cold.reusedUnprobed.p95} ms, max=${cold.reusedUnprobed.max} ms (samples: ${cold.reusedUnprobedWallMs.join(", ")})`);
    console.log(`Reused home probed SessionStart:   p50=${cold.reusedProbed.p50} ms, p95=${cold.reusedProbed.p95} ms, max=${cold.reusedProbed.max} ms`);
    if (cold.reusedProbedBreakdown) {
      console.log(formatTable([cold.reusedProbedBreakdown]));
    }
  }

  writeFileSync(join(opts.out, "summary.json"), `${JSON.stringify({ s1, s4, s8, unprobed, cold }, null, 2)}\n`);
}

await main();
