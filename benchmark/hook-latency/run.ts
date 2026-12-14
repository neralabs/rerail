// Cross-platform hook-latency and seeded-break delivery benchmark (Linux, macOS, Windows 11 under Node and Git Bash).
// Uses no /proc, no ps, and no SIGUSR2.
//
// Usage:
//   node --import tsx benchmark/hook-latency/run.ts [options]
//
// Options:
//   --sessions <list>         Comma-separated session counts, e.g. 1,4,8 (default: 8)
//   --turns <n>               Active turns per session (default: 5)
//   --edits-per-turn <n>      File writes per turn per session (default: 4)
//   --turn-interval-ms <ms>   Target cadence between turns per session (default: 2500)
//   --host <name>             claude-code | codex | both (default: claude-code)
//   --mode <name>             seeded-breaks | standard (default: seeded-breaks)
//   --local-workers <n>       Optional RERAIL_RR_LOCAL_WORKERS override
//   --local-deadline-ms <ms>  Optional RERAIL_RR_DEADLINE_MS override
//   --shared-checkout         Run all sessions in one checkout instead of per-session worktrees
//   --timeline                Pass RERAIL_TIMELINE=1 to the daemon and summarize native phases
//   --drain-ms <ms>           Max wait after turns finish for background checks (default: 90000)
//   --json <path>             Write structured JSON results to <path>
//   --assert-targets          Exit 1 if any target (T1-T3) fails at 8 sessions

import { type ChildProcess, spawn, spawnSync } from "node:child_process";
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
import { availableParallelism, tmpdir } from "node:os";
import { dirname, join, relative, resolve } from "node:path";
import { DatabaseSync } from "node:sqlite";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath, pathToFileURL } from "node:url";

import { DAEMON_ACCESS_HEADER } from "../../src/runtime/index.js";

const HERE = dirname(fileURLToPath(import.meta.url));
const ROOT = resolve(HERE, "..", "..");
const CLAUDE_HOOK = join(ROOT, "dist", "hosts", "claude", "claude-hook.js");
const CODEX_HOOK = join(ROOT, "dist", "hosts", "codex", "codex-hook.js");
const DAEMON_ENTRY = join(ROOT, "dist", "cli", "daemon-entry.js");
const ENGINE_MODULE = join(ROOT, "dist", "engine", "index.js");
const RUNTIME_MODULE = join(ROOT, "dist", "runtime", "index.js");

const RULE_ID = "bandit-b101-assert-used";
const DAEMON_START_TIMEOUT_MS = 90_000;
const DAEMON_STOP_TIMEOUT_MS = 10_000;
const HOOK_TIMEOUT_MS = 120_000;
const SEEDED_BREAK_TOTAL = 21;
const APPEND_BREAK_COUNT = 7;

type HostName = "claude-code" | "codex";
type Mode = "seeded-breaks" | "standard";

interface CliOptions {
  sessions: number[];
  turns: number;
  editsPerTurn: number;
  turnIntervalMs: number;
  hosts: HostName[];
  mode: Mode;
  localWorkers: number | undefined;
  localDeadlineMs: number | undefined;
  sharedCheckout: boolean;
  timeline: boolean;
  drainMs: number;
  jsonPath: string | undefined;
  assertTargets: boolean;
}

interface DaemonHandle {
  child: ChildProcess;
  pid: number;
  origin: string;
  accessToken: string;
  kernelSocketPath: string;
  stateFile: string;
  logPath: string;
  exited: string | null;
}

interface HookRecord {
  index: number;
  event: string;
  canShowSteer: boolean;
  startMs: number;
  endMs: number;
  wallMs: number;
  status: number | null;
  stdout: string;
  stderr: string;
  additionalContext: string;
}

interface SeededBreakSpec {
  id: string;
  sessionIndex: number;
  sessionId: string;
  worktree: string;
  file: string;
  line: number;
  kind: "no-later-write" | "append-after-break";
  createdAtMs: number;
  postStartMs: number;
  postEndMs: number;
  appendPostEndMs: number | undefined;
}

interface FixedControlSpec {
  sessionIndex: number;
  sessionId: string;
  file: string;
  line: number;
  fixedPostHookIndex: number;
}

interface LocalAuditRow {
  auditId: string;
  sessionId: string;
  workspaceRoot: string;
  paths: string[];
  startedAt: number;
  finishedAt: number | null;
  status: string;
  violations: Array<{ ruleId?: string; path?: string; span?: { startLine?: number } }>;
  failures: Array<{ code?: string; message?: string }>;
}

interface BreakVerdict {
  id: string;
  sessionId: string;
  file: string;
  line: number;
  kind: "no-later-write" | "append-after-break";
  steered: boolean;
  deliveries: number;
  firstDeliveryEvent: string | null;
  firstDeliveryHookIndex: number | null;
  checkFinishedAt: number | null;
  firstEligibleHookIndex: number | null;
  firstEligibleEvent: string | null;
  steeredAtFirstEvent: boolean;
  skippedEligibleEvents: number;
  receiptCountedDelivered: boolean;
}

interface HookBreakdownRow {
  event: string;
  count: number;
  p50Ms: number;
  p95Ms: number;
  maxMs: number;
}

interface ScenarioResult {
  host: HostName;
  mode: Mode;
  sessions: number;
  turnsPerSession: number;
  editsPerTurn: number;
  turnIntervalMs: number;
  effectiveLocalWorkers: number;
  sharedCheckout: boolean;
  caveats: string[];
  targets: {
    t1SeededBreaksNeverSteered: number;
    t1TotalSeededBreaks: number;
    t1NoLaterWriteNeverSteered: number;
    t1AppendAfterBreakNeverSteered: number;
    t2SeededBreaksSteeredAtFirstEvent: number;
    t2DuplicateDeliveries: number;
    t2FixedControlFalseSteers: number;
    t3LocalQueueWaitP95Ms: number;
    t3LocalQueueWaitP50Ms: number;
    t3LocalQueueWaitMaxMs: number;
    t3LocalAuditTotalP95Ms: number;
    t3LocalExpiries: number;
    t4TurnEndP95Ms: number;
    t4TurnEndP50Ms: number;
  };
  receiptMaskingCount: number;
  hookBreakdown: HookBreakdownRow[];
  localAuditCount: number;
  crossFileExpiries: number;
  timelineSummary: Record<string, { count: number; totalSec: number }> | null;
  breaks: BreakVerdict[];
}

const liveDaemons = new Set<DaemonHandle>();

function parseArgs(argv: readonly string[]): CliOptions {
  const options: CliOptions = {
    sessions: [8],
    turns: 5,
    editsPerTurn: 4,
    turnIntervalMs: 2500,
    hosts: ["claude-code"],
    mode: "seeded-breaks",
    localWorkers: undefined,
    localDeadlineMs: undefined,
    sharedCheckout: false,
    timeline: false,
    drainMs: 90_000,
    jsonPath: undefined,
    assertTargets: false,
  };
  for (let i = 0; i < argv.length; i += 1) {
    const arg = argv[i]!;
    const next = (): string => {
      const value = argv[++i];
      if (value === undefined) throw new Error(`${arg} requires a value`);
      return value;
    };
    if (arg === "--sessions") {
      options.sessions = next().split(",").map(part => {
        const value = Number(part.trim());
        if (!Number.isInteger(value) || value < 1) throw new Error(`invalid session count: ${part}`);
        return value;
      });
    } else if (arg === "--turns") {
      options.turns = Number(next());
    } else if (arg === "--edits-per-turn") {
      options.editsPerTurn = Number(next());
    } else if (arg === "--turn-interval-ms") {
      options.turnIntervalMs = Number(next());
    } else if (arg === "--host") {
      const host = next();
      if (host === "both") options.hosts = ["claude-code", "codex"];
      else if (host === "claude-code" || host === "codex") options.hosts = [host];
      else throw new Error(`unsupported host: ${host}`);
    } else if (arg === "--mode") {
      const mode = next();
      if (mode !== "seeded-breaks" && mode !== "standard") throw new Error(`unsupported mode: ${mode}`);
      options.mode = mode;
    } else if (arg === "--local-workers") {
      options.localWorkers = Number(next());
    } else if (arg === "--local-deadline-ms") {
      options.localDeadlineMs = Number(next());
    } else if (arg === "--shared-checkout") {
      options.sharedCheckout = true;
    } else if (arg === "--timeline") {
      options.timeline = true;
    } else if (arg === "--drain-ms") {
      options.drainMs = Number(next());
    } else if (arg === "--json") {
      options.jsonPath = resolve(next());
    } else if (arg === "--assert-targets") {
      options.assertTargets = true;
    } else {
      throw new Error(`unknown option: ${arg}`);
    }
  }
  return options;
}

function percentile(values: readonly number[], p: number): number {
  if (values.length === 0) return 0;
  const sorted = [...values].sort((a, b) => a - b);
  const idx = Math.min(sorted.length - 1, Math.max(0, Math.ceil((p / 100) * sorted.length) - 1));
  return Math.round(sorted[idx]! * 10) / 10;
}

function cleanEnv(): Record<string, string> {
  const out: Record<string, string> = {};
  for (const [key, value] of Object.entries(process.env)) {
    if (value === undefined) continue;
    if (key.startsWith("RERAIL_") || key.startsWith("SHIPBAR_") || key.startsWith("CLAUDE_")) continue;
    out[key] = value;
  }
  return out;
}

function killTree(pid: number, force: boolean): void {
  if (process.platform === "win32") {
    spawnSync("taskkill", ["/pid", String(pid), "/T", ...(force ? ["/F"] : [])], { stdio: "ignore" });
    return;
  }
  const signal: NodeJS.Signals = force ? "SIGKILL" : "SIGTERM";
  try {
    process.kill(-pid, signal);
  } catch {
    try {
      process.kill(pid, signal);
    } catch {
      // Already exited.
    }
  }
}

function killDaemonNow(daemon: DaemonHandle): void {
  killTree(daemon.pid, true);
  try {
    const parsed = JSON.parse(readFileSync(daemon.stateFile, "utf8")) as { pid?: number };
    if (typeof parsed.pid === "number" && parsed.pid !== daemon.pid) killTree(parsed.pid, true);
  } catch {
    // State file absent or unreadable.
  }
  liveDaemons.delete(daemon);
}

async function stopDaemon(daemon: DaemonHandle): Promise<void> {
  if (daemon.child.exitCode === null && daemon.child.signalCode === null) {
    const exited = once(daemon.child, "exit").catch(() => undefined);
    killTree(daemon.pid, false);
    const timer = setTimeout(() => killTree(daemon.pid, true), DAEMON_STOP_TIMEOUT_MS);
    timer.unref();
    await exited;
    clearTimeout(timer);
  }
  killDaemonNow(daemon);
}

function git(cwd: string, env: Record<string, string>, ...args: string[]): void {
  const result = spawnSync("git", ["-c", "commit.gpgsign=false", "-c", "core.autocrlf=false", ...args], {
    cwd,
    env,
    encoding: "utf8",
  });
  if (result.status !== 0) throw new Error(`git ${args.join(" ")} failed: ${result.stderr.trim()}`);
}

function isLfsPointerFile(filePath: string): boolean {
  if (!existsSync(filePath)) return false;
  const info = statSync(filePath);
  if (!info.isFile() || info.size > 1024) return false;
  return readFileSync(filePath, "utf8").startsWith("version https://git-lfs");
}

function detectEnvironmentShims(tempRoot: string): { extraEnv: Record<string, string>; caveats: string[] } {
  const extraEnv: Record<string, string> = {};
  const caveats: string[] = [];

  // 1. Model weights: if the checkout holds an LFS pointer, use RERAIL_MODEL_PATH or an installed model copy.
  const repoModel = join(ROOT, "model", "model.safetensors");
  if (isLfsPointerFile(repoModel)) {
    const envModel = process.env.RERAIL_MODEL_PATH;
    const candidates = [envModel, "/opt/rerail/current/model"].filter((p): p is string => typeof p === "string" && p.length > 0);
    const usable = candidates.find(dir => existsSync(join(dir, "model.safetensors")) && !isLfsPointerFile(join(dir, "model.safetensors")));
    if (usable !== undefined) {
      extraEnv.RERAIL_MODEL_PATH = usable;
      caveats.push(`model/model.safetensors is a Git LFS pointer in this checkout; benchmark used ${usable}`);
    }
  }

  // 2. Native addon ABI: if the local prebuilt .node lacks RrSession.retireOutput (an older release binary),
  // wrap only that missing method so the real native engine runs without altering product code.
  const probe = spawnSync(
    process.execPath,
    [
      "--input-type=module",
      "-e",
      `import { createRequire } from "node:module";
       const engine = await import(${JSON.stringify(pathToFileURL(ENGINE_MODULE).href)});
       const binding = engine.loadNativeBinding();
       const hasRetire = typeof binding.RrSession?.prototype?.retireOutput === "function";
       process.stdout.write(JSON.stringify({ hasRetire }));`,
    ],
    { cwd: ROOT, encoding: "utf8" },
  );
  if (probe.status === 0) {
    const { hasRetire } = JSON.parse(probe.stdout.trim()) as { hasRetire: boolean };
    if (!hasRetire) {
      const nativeDir = join(ROOT, "native");
      const addonCandidates = [
        `rerail_engine.${process.platform}-${process.arch}-gnu.node`,
        `rerail_engine.${process.platform}-${process.arch}-msvc.node`,
        `rerail_engine.${process.platform}-${process.arch}.node`,
      ].map(name => join(nativeDir, name));
      const realAddon = addonCandidates.find(candidate => existsSync(candidate));
      if (realAddon !== undefined) {
        const shimPath = join(tempRoot, "engine-retire-compat.cjs");
        writeFileSync(
          shimPath,
          `"use strict";
const real = require(${JSON.stringify(realAddon)});
const BaseSession = real.RrSession;
class CompatRrSession extends BaseSession {
  retireOutput() { return Promise.resolve(); }
}
module.exports = new Proxy(real, {
  get(target, prop, receiver) {
    if (prop === "RrSession") return CompatRrSession;
    return Reflect.get(target, prop, receiver);
  },
});
`,
        );
        extraEnv.RERAIL_ENGINE_PATH = shimPath;
        caveats.push(`native addon ${relative(ROOT, realAddon)} lacks RrSession.retireOutput; benchmark wrapped retireOutput as a no-op`);
      }
    }
  }
  return { extraEnv, caveats };
}

async function setUpPythonRepo(
  env: Record<string, string>,
  repoMain: string,
): Promise<void> {
  const script = `
import { existsSync, mkdirSync, readFileSync, symlinkSync, cpSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
const engine = await import(process.env.BENCH_ENGINE);
const runtime = await import(process.env.BENCH_RUNTIME);
const root = process.env.BENCH_ROOT;
const repoMain = process.env.BENCH_REPO;
const prefix = engine.installedPacksPrefix(engine.defaultRerailHome());
const packFolder = join(root, "packs", "python");
const packageName = engine.rulePackPackageName("python");
const installed = join(prefix, "node_modules", packageName);
mkdirSync(dirname(installed), { recursive: true });
if (!existsSync(installed)) {
  try {
    symlinkSync(packFolder, installed, process.platform === "win32" ? "junction" : "dir");
  } catch {
    cpSync(packFolder, installed, { recursive: true });
  }
}
const { version } = JSON.parse(readFileSync(join(packFolder, "package.json"), "utf8"));
mkdirSync(prefix, { recursive: true });
writeFileSync(join(prefix, "package.json"), JSON.stringify({ dependencies: { [packageName]: version } }, null, 2) + "\\n");
const database = engine.openRerailDatabase(engine.defaultRerailDatabasePath());
try {
  const { repositoryKey } = engine.recordCheckout(database, repoMain, "person");
  engine.setUpRepository(database, repositoryKey, { packs: [{ packId: "python", folder: "" }] });
  runtime.setRepositoryStarted(database, repositoryKey, true);
} finally {
  database.$client.close();
}
`;
  const result = spawnSync(process.execPath, ["--input-type=module", "-e", script], {
    cwd: repoMain,
    env: {
      ...env,
      BENCH_ENGINE: pathToFileURL(ENGINE_MODULE).href,
      BENCH_RUNTIME: pathToFileURL(RUNTIME_MODULE).href,
      BENCH_ROOT: ROOT,
      BENCH_REPO: repoMain,
    },
    encoding: "utf8",
  });
  if (result.status !== 0) {
    throw new Error(`repository setup failed: ${result.stderr || result.stdout}`);
  }
}

async function startDaemon(
  env: Record<string, string>,
  tempRoot: string,
  rerailHome: string,
  cwd: string,
): Promise<DaemonHandle> {
  const stateFile = join(rerailHome, "daemon.json");
  const logPath = join(tempRoot, "daemon.log");
  const logFd = openSync(logPath, "a");
  const child = spawn(process.execPath, [DAEMON_ENTRY, "--dev", "--port", "0", "--state-file", stateFile], {
    cwd,
    env,
    detached: process.platform !== "win32",
    stdio: ["ignore", logFd, logFd],
  });
  closeSync(logFd);
  const daemon: DaemonHandle = {
    child,
    pid: child.pid!,
    origin: "",
    accessToken: "",
    kernelSocketPath: "",
    stateFile,
    logPath,
    exited: null,
  };
  liveDaemons.add(daemon);
  child.once("exit", (code, signal) => {
    daemon.exited = signal ?? `exit ${String(code)}`;
  });
  try {
    const deadline = Date.now() + DAEMON_START_TIMEOUT_MS;
    while (Date.now() < deadline) {
      if (daemon.exited !== null) {
        const logTail = existsSync(logPath) ? readFileSync(logPath, "utf8").slice(-2000) : "";
        throw new Error(`daemon exited before ready (${daemon.exited}):\n${logTail}`);
      }
      if (daemon.origin === "" && existsSync(stateFile)) {
        try {
          const state = JSON.parse(readFileSync(stateFile, "utf8")) as {
            url: string;
            accessToken: string;
            kernelSocketPath: string;
            pid: number;
          };
          const resp = await fetch(`${new URL(state.url).origin}/healthz`, {
            headers: { [DAEMON_ACCESS_HEADER]: state.accessToken },
          }).catch(() => undefined);
          if (resp?.ok === true) {
            daemon.origin = new URL(state.url).origin;
            daemon.accessToken = state.accessToken;
            daemon.kernelSocketPath = state.kernelSocketPath;
          }
        } catch {
          // State file partially written; retry.
        }
      }
      if (daemon.origin !== "") {
        const logText = readFileSync(logPath, "utf8");
        if (logText.includes("could not read the installed rule packs")) {
          throw new Error(`daemon could not read rule packs:\n${logText.slice(-2000)}`);
        }
        if (/ rule packs: /.test(logText)) return daemon;
      }
      await delay(100);
    }
    throw new Error(`daemon did not become ready within ${DAEMON_START_TIMEOUT_MS} ms`);
  } catch (error) {
    await stopDaemon(daemon);
    throw error;
  }
}

async function readStream(stream: NodeJS.ReadableStream): Promise<string> {
  let out = "";
  for await (const chunk of stream) out += String(chunk);
  return out;
}

function extractAdditionalContext(stdout: string): string {
  const trimmed = stdout.trim();
  if (trimmed === "") return "";
  try {
    const parsed = JSON.parse(trimmed) as { hookSpecificOutput?: { additionalContext?: unknown } };
    return typeof parsed.hookSpecificOutput?.additionalContext === "string"
      ? parsed.hookSpecificOutput.additionalContext
      : "";
  } catch {
    return "";
  }
}

function hookCanShowSteer(host: HostName, event: string, stopHookActive = false): boolean {
  if (host === "claude-code") {
    if (event === "Stop" || event === "SubagentStop") return !stopHookActive;
    return event === "SessionStart" || event === "PreToolUse" || event === "PostToolUse" || event === "PostToolUseFailure";
  }
  return event === "SessionStart" || event === "UserPromptSubmit" || event === "PreToolUse" || event === "PostToolUse";
}

async function runHook(
  host: HostName,
  worktree: string,
  env: Record<string, string>,
  payload: Record<string, unknown>,
  hooks: HookRecord[],
): Promise<HookRecord> {
  const hookBin = host === "claude-code" ? CLAUDE_HOOK : CODEX_HOOK;
  const hookEnv = host === "claude-code"
    ? { ...env, CLAUDE_PROJECT_DIR: worktree, CLAUDE_PLUGIN_ROOT: ROOT }
    : env;
  const event = String(payload.hook_event_name);
  const startMs = Date.now();
  const t0 = performance.now();
  const child = spawn(process.execPath, [hookBin], {
    cwd: worktree,
    env: hookEnv,
    stdio: ["pipe", "pipe", "pipe"],
    timeout: HOOK_TIMEOUT_MS,
  });
  child.stdin.end(JSON.stringify(payload));
  const [stdout, stderr, [status]] = await Promise.all([
    readStream(child.stdout),
    readStream(child.stderr),
    once(child, "close") as Promise<[number | null]>,
  ]);
  const endMs = Date.now();
  const wallMs = performance.now() - t0;
  const record: HookRecord = {
    index: hooks.length,
    event,
    canShowSteer: hookCanShowSteer(host, event, payload.stop_hook_active === true),
    startMs,
    endMs,
    wallMs,
    status,
    stdout,
    stderr,
    additionalContext: extractAdditionalContext(stdout),
  };
  hooks.push(record);
  return record;
}

function buildRepoFixture(repoMain: string, env: Record<string, string>): void {
  mkdirSync(join(repoMain, "app"), { recursive: true });
  for (let i = 0; i < 12; i += 1) {
    writeFileSync(
      join(repoMain, "app", `service_${i}.py`),
      [
        `"""Service module ${i}."""`,
        "",
        `def compute_${i}(value: int) -> int:`,
        `    if value < 0:`,
        `        raise ValueError("value must be non-negative")`,
        `    return value + ${i}`,
        "",
      ].join("\n"),
    );
  }
  writeFileSync(join(repoMain, "app", "__init__.py"), '"""Application package."""\n');
  git(repoMain, env, "init", "-q", "-b", "main");
  git(repoMain, env, "config", "user.email", "bench@example.com");
  git(repoMain, env, "config", "user.name", "Bench");
  git(repoMain, env, "add", "-A");
  git(repoMain, env, "commit", "-qm", "base");
}

function buildSeededBreakSchedule(
  sessionCount: number,
  turns: number,
  mode: Mode,
): Map<string, { id: string; kind: "no-later-write" | "append-after-break" }> {
  const schedule = new Map<string, { id: string; kind: "no-later-write" | "append-after-break" }>();
  if (mode !== "seeded-breaks") return schedule;
  const candidateSlots: Array<{ s: number; turn: number }> = [];
  for (let turn = 0; turn < turns; turn += 1) {
    for (let s = 0; s < sessionCount; s += 1) {
      candidateSlots.push({ s, turn });
    }
  }
  const targetTotal = sessionCount === 8 && turns >= 3
    ? Math.min(SEEDED_BREAK_TOTAL, candidateSlots.length)
    : Math.min(SEEDED_BREAK_TOTAL, Math.max(sessionCount, Math.floor(candidateSlots.length * 0.65)));
  const appendTarget = targetTotal === SEEDED_BREAK_TOTAL ? APPEND_BREAK_COUNT : Math.floor(targetTotal / 3);

  // Pick targetTotal slots evenly spaced across all turns and sessions (follow-up drain reads follow the last turn).
  const chosen: Array<{ s: number; turn: number }> = [];
  for (let k = 0; k < targetTotal; k += 1) {
    const idx = Math.floor((k * candidateSlots.length) / targetTotal);
    chosen.push(candidateSlots[idx]!);
  }
  let appends = 0;
  for (let i = 0; i < chosen.length; i += 1) {
    const slot = chosen[i]!;
    const isAppend = appends < appendTarget && ((i + 1) % 3 === 0 || chosen.length - i <= appendTarget - appends);
    if (isAppend) appends += 1;
    schedule.set(`${slot.s}:${slot.turn}`, {
      id: `B${String(i + 1).padStart(2, "0")}`,
      kind: isAppend ? "append-after-break" : "no-later-write",
    });
  }
  return schedule;
}

function cleanModuleText(sessionIndex: number, turn: number): string {
  return [
    `"""Session ${sessionIndex} turn ${turn}."""`,
    "",
    `def handler_${sessionIndex}_${turn}(item: int) -> int:`,
    `    if item < 0:`,
    `        raise ValueError("negative item")`,
    `    return item * 2 + ${turn}`,
    "",
  ].join("\n");
}

function brokenModuleText(sessionIndex: number, turn: number, breakId: string): string {
  return [
    `"""Session ${sessionIndex} break ${breakId}."""`,
    "",
    `def validate_${sessionIndex}_${turn}(item: object) -> object:`,
    `    assert item is not None`,
    `    return item`,
    "",
  ].join("\n");
}

function appendedCleanSuffix(turn: number): string {
  return [
    "",
    `def helper_after_${turn}(count: int) -> int:`,
    `    if count < 0:`,
    `        raise ValueError("negative count")`,
    `    return count + 1`,
    "",
  ].join("\n");
}

function unifiedUpdatePatch(file: string, oldLines: readonly string[], newLines: readonly string[]): string {
  return [
    "*** Begin Patch",
    `*** Update File: ${file}`,
    "@@",
    ...oldLines.map(line => `-${line}`),
    ...newLines.map(line => `+${line}`),
    "*** End Patch",
  ].join("\n");
}

function unifiedAddPatch(file: string, content: string): string {
  return [
    "*** Begin Patch",
    `*** Add File: ${file}`,
    ...content.replace(/\n$/u, "").split("\n").map(line => `+${line}`),
    "*** End Patch",
  ].join("\n");
}

async function performWriteTool(
  host: HostName,
  sessionId: string,
  worktree: string,
  env: Record<string, string>,
  transcriptPath: string,
  relFile: string,
  content: string,
  previousText: string | undefined,
  toolId: string,
  hooks: HookRecord[],
): Promise<{ postStartMs: number; postEndMs: number }> {
  const absFile = join(worktree, relFile);
  mkdirSync(dirname(absFile), { recursive: true });
  const isNew = previousText === undefined;
  if (host === "claude-code") {
    const toolName = isNew ? "Write" : "Edit";
    const toolInput = isNew
      ? { file_path: absFile, content }
      : content.startsWith(previousText)
        ? {
            file_path: absFile,
            old_string: previousText.trimEnd().split("\n").at(-1)!,
            new_string: `${previousText.trimEnd().split("\n").at(-1)!}\n${content.slice(previousText.length).trimEnd()}`,
            replace_all: false,
          }
        : {
            file_path: absFile,
            old_string: previousText,
            new_string: content,
            replace_all: false,
          };
    await runHook(host, worktree, env, {
      session_id: sessionId,
      transcript_path: transcriptPath,
      cwd: worktree,
      permission_mode: "default",
      hook_event_name: "PreToolUse",
      tool_name: toolName,
      tool_use_id: toolId,
      tool_input: toolInput,
    }, hooks);
    writeFileSync(absFile, content, "utf8");
    const toolResponse = isNew
      ? { type: "create", filePath: absFile, content }
      : { filePath: absFile, originalFile: previousText };
    const post = await runHook(host, worktree, env, {
      session_id: sessionId,
      transcript_path: transcriptPath,
      cwd: worktree,
      permission_mode: "default",
      hook_event_name: "PostToolUse",
      tool_name: toolName,
      tool_use_id: toolId,
      tool_input: toolInput,
      tool_response: toolResponse,
    }, hooks);
    return { postStartMs: post.startMs, postEndMs: post.endMs };
  }

  // Codex: apply_patch with PreToolUse -> write -> PostToolUse.
  const patch = isNew
    ? unifiedAddPatch(relFile, content)
    : unifiedUpdatePatch(relFile, previousText.replace(/\n$/u, "").split("\n"), content.replace(/\n$/u, "").split("\n"));
  const toolInput = { patch };
  await runHook(host, worktree, env, {
    session_id: sessionId,
    cwd: worktree,
    hook_event_name: "PreToolUse",
    tool_name: "apply_patch",
    tool_use_id: toolId,
    tool_input: toolInput,
  }, hooks);
  writeFileSync(absFile, content, "utf8");
  const post = await runHook(host, worktree, env, {
    session_id: sessionId,
    cwd: worktree,
    hook_event_name: "PostToolUse",
    tool_name: "apply_patch",
    tool_use_id: toolId,
    tool_input: toolInput,
    tool_response: "Success.",
  }, hooks);
  return { postStartMs: post.startMs, postEndMs: post.endMs };
}

async function performReadTool(
  host: HostName,
  sessionId: string,
  worktree: string,
  env: Record<string, string>,
  transcriptPath: string,
  relFile: string,
  toolId: string,
  hooks: HookRecord[],
): Promise<void> {
  const absFile = join(worktree, relFile);
  if (host === "claude-code") {
    const toolInput = { file_path: absFile };
    await runHook(host, worktree, env, {
      session_id: sessionId,
      transcript_path: transcriptPath,
      cwd: worktree,
      permission_mode: "default",
      hook_event_name: "PreToolUse",
      tool_name: "Read",
      tool_use_id: toolId,
      tool_input: toolInput,
    }, hooks);
    await runHook(host, worktree, env, {
      session_id: sessionId,
      transcript_path: transcriptPath,
      cwd: worktree,
      permission_mode: "default",
      hook_event_name: "PostToolUse",
      tool_name: "Read",
      tool_use_id: toolId,
      tool_input: toolInput,
      tool_response: { filePath: absFile },
    }, hooks);
    return;
  }
  const toolInput = { file_path: absFile };
  await runHook(host, worktree, env, {
    session_id: sessionId,
    cwd: worktree,
    hook_event_name: "PreToolUse",
    tool_name: "Read",
    tool_use_id: toolId,
    tool_input: toolInput,
  }, hooks);
  await runHook(host, worktree, env, {
    session_id: sessionId,
    cwd: worktree,
    hook_event_name: "PostToolUse",
    tool_name: "Read",
    tool_use_id: toolId,
    tool_input: toolInput,
    tool_response: "ok",
  }, hooks);
}

function queryLocalAudits(databasePath: string): {
  localAudits: LocalAuditRow[];
  localExpiries: number;
  crossFileExpiries: number;
  deliveredReceiptsBySession: Map<string, number[]>;
} {
  const database = new DatabaseSync(databasePath, { readOnly: true });
  try {
    const rows = database.prepare(`
      SELECT audit_id, session_id, workspace_root, paths_json, started_at, finished_at, status,
             violations_json, failures_json, rule_revisions_json
      FROM audits
      WHERE scope = 'ai-output'
      ORDER BY started_at ASC
    `).all() as Array<{
      audit_id: string;
      session_id: string;
      workspace_root: string;
      paths_json: string;
      started_at: number;
      finished_at: number | null;
      status: string;
      violations_json: string;
      failures_json: string;
      rule_revisions_json: string;
    }>;

    const localAudits: LocalAuditRow[] = [];
    let localExpiries = 0;
    let crossFileExpiries = 0;

    for (const row of rows) {
      const ruleRevisions = JSON.parse(row.rule_revisions_json || "[]") as Array<{ ruleId?: string }>;
      const isLocal = ruleRevisions.some(r => r.ruleId === RULE_ID);
      const failures = JSON.parse(row.failures_json || "[]") as Array<{ code?: string; message?: string }>;
      const isWaitedExpiry = failures.some(f => f.code === "budget-exceeded" && typeof f.message === "string" && f.message.includes("waited"));
      if (isLocal) {
        if (isWaitedExpiry) localExpiries += 1;
        localAudits.push({
          auditId: row.audit_id,
          sessionId: row.session_id,
          workspaceRoot: row.workspace_root,
          paths: JSON.parse(row.paths_json || "[]") as string[],
          startedAt: row.started_at,
          finishedAt: row.finished_at,
          status: row.status,
          violations: JSON.parse(row.violations_json || "[]") as LocalAuditRow["violations"],
          failures,
        });
      } else if (isWaitedExpiry) {
        crossFileExpiries += 1;
      }
    }

    const receiptRows = database.prepare(`
      SELECT session_id, observed_at, payload_json
      FROM events
      WHERE kind = 'steering-delivered'
      ORDER BY observed_at ASC
    `).all() as Array<{ session_id: string; observed_at: number; payload_json: string }>;
    const deliveredReceiptsBySession = new Map<string, number[]>();
    for (const receipt of receiptRows) {
      try {
        const parsed = JSON.parse(receipt.payload_json) as { ruleIds?: unknown };
        if (Array.isArray(parsed.ruleIds) && parsed.ruleIds.includes(RULE_ID)) {
          const list = deliveredReceiptsBySession.get(receipt.session_id) ?? [];
          list.push(receipt.observed_at);
          deliveredReceiptsBySession.set(receipt.session_id, list);
        }
      } catch {
        // Ignore unparseable receipts.
      }
    }

    return { localAudits, localExpiries, crossFileExpiries, deliveredReceiptsBySession };
  } finally {
    database.close();
  }
}

async function detectLocalWorkerCount(override: number | undefined): Promise<number> {
  if (override !== undefined) return override;
  const budgetsPath = join(ROOT, "dist", "engine", "rr", "rr-budgets.js");
  if (existsSync(budgetsPath)) {
    try {
      const mod = (await import(pathToFileURL(budgetsPath).href)) as {
        localBurstWorkerCount?: () => number;
        localWorkerCount?: () => number;
      };
      if (typeof mod.localBurstWorkerCount === "function") return mod.localBurstWorkerCount();
      if (typeof mod.localWorkerCount === "function") return mod.localWorkerCount();
    } catch {
      // Fall back to default formula.
    }
  }
  return Math.max(1, Math.min(4, Math.floor(availableParallelism() / 4)));
}

/**
 * Estimates per-check queue wait in ms from file-local audit intervals and worker count, without product test hooks.
 * For any check that expired waiting in the queue, uses the exact elapsed wait (`finishedAt - startedAt`).
 * Audits for the same workspace finishing within 25 ms of each other are treated as one batched worker run.
 */
function estimateLocalQueueWaits(localAudits: readonly LocalAuditRow[], workerLimit: number): {
  queueWaitsMs: number[];
  totalWallMs: number[];
} {
  const queueWaitsMs: number[] = [];
  const totalWallMs: number[] = [];
  const workerFreeAt: number[] = Array.from({ length: Math.max(1, workerLimit) }, () => 0);

  // Group completed audits into execution units (single runs or same-root batches finishing together).
  const completed: LocalAuditRow[] = [];
  for (const audit of localAudits) {
    if (audit.finishedAt === null) continue;
    const total = Math.max(0, audit.finishedAt - audit.startedAt);
    totalWallMs.push(total);
    const waitedFailure = audit.failures.find(f => f.code === "budget-exceeded" && typeof f.message === "string" && f.message.includes("waited"));
    if (waitedFailure !== undefined) {
      queueWaitsMs.push(total);
      continue;
    }
    if (audit.status === "superseded" && total < 5) continue;
    completed.push(audit);
  }

  const assigned = new Set<string>();
  for (let i = 0; i < completed.length; i += 1) {
    const head = completed[i]!;
    if (assigned.has(head.auditId)) continue;
    const batch = [head];
    assigned.add(head.auditId);
    for (let j = i + 1; j < completed.length; j += 1) {
      const other = completed[j]!;
      if (assigned.has(other.auditId)) continue;
      if (
        other.workspaceRoot === head.workspaceRoot
        && Math.abs(other.finishedAt! - head.finishedAt!) <= 25
        && other.startedAt <= head.finishedAt!
      ) {
        batch.push(other);
        assigned.add(other.auditId);
      }
    }
    const batchReadyAt = Math.max(...batch.map(a => a.startedAt));
    const batchFinishedAt = Math.max(...batch.map(a => a.finishedAt!));
    let earliestIdx = 0;
    for (let w = 1; w < workerFreeAt.length; w += 1) {
      if (workerFreeAt[w]! < workerFreeAt[earliestIdx]!) earliestIdx = w;
    }
    const freeAt = workerFreeAt[earliestIdx]!;
    const execStart = Math.max(batchReadyAt, freeAt);
    for (const audit of batch) {
      const total = Math.max(0, audit.finishedAt! - audit.startedAt);
      const waitMs = Math.max(0, Math.min(total, execStart - audit.startedAt));
      queueWaitsMs.push(waitMs);
    }
    workerFreeAt[earliestIdx] = Math.max(freeAt, batchFinishedAt);
  }

  return { queueWaitsMs, totalWallMs };
}

function parseTimelineSummary(logPath: string): Record<string, { count: number; totalSec: number }> | null {
  if (!existsSync(logPath)) return null;
  const text = readFileSync(logPath, "utf8");
  const phases: Record<string, { count: number; totalSec: number }> = {};
  let matched = false;
  for (const line of text.split("\n")) {
    const match = /RERAIL_TIMELINE main (\w+): ([0-9.]+) s CPU/.exec(line);
    if (match === null) continue;
    matched = true;
    const phase = match[1]!;
    const seconds = Number(match[2]!);
    const bucket = phases[phase] ?? { count: 0, totalSec: 0 };
    bucket.count += 1;
    bucket.totalSec = Math.round((bucket.totalSec + seconds) * 1000) / 1000;
    phases[phase] = bucket;
  }
  return matched ? phases : null;
}

function normalizePath(pathText: string): string {
  return pathText.replaceAll("\\", "/");
}

function contextMentionsBreak(context: string, relFile: string, line: number): boolean {
  if (!context.includes(RULE_ID)) return false;
  const normalized = normalizePath(context);
  const target = normalizePath(relFile);
  return normalized.includes(`${target}:${line}:`) || normalized.includes(`${target}:${line} `) || (normalized.includes(target) && normalized.includes(`:${line}:`));
}

async function waitForLocalAuditsQuiet(databasePath: string, maxMs: number): Promise<void> {
  const deadline = Date.now() + maxMs;
  let lastCount = -1;
  let quietSince = Date.now();
  while (Date.now() < deadline) {
    let open = 0;
    let total = 0;
    try {
      const db = new DatabaseSync(databasePath, { readOnly: true });
      try {
        const row = db.prepare(`
          SELECT
            count(*) AS total,
            sum(CASE WHEN finished_at IS NULL AND instr(rule_revisions_json, ?) > 0 THEN 1 ELSE 0 END) AS open_local
          FROM audits
          WHERE scope = 'ai-output'
        `).get(RULE_ID) as { total: number; open_local: number | null };
        total = row.total;
        open = row.open_local ?? 0;
      } finally {
        db.close();
      }
    } catch {
      // SQLite busy; retry.
    }
    if (total !== lastCount || open > 0) {
      lastCount = total;
      quietSince = Date.now();
    } else if (Date.now() - quietSince >= 1500) {
      return;
    }
    await delay(250);
  }
}

async function runScenario(
  host: HostName,
  sessionCount: number,
  options: CliOptions,
): Promise<ScenarioResult> {
  const tempRoot = realpathSync(mkdtempSync(join(tmpdir(), `rerail-hook-latency-${host}-s${sessionCount}-`)));
  const rerailHome = join(tempRoot, "home");
  const repoMain = join(tempRoot, "repo");
  const transcriptsDir = join(tempRoot, "transcripts");
  mkdirSync(rerailHome, { recursive: true });
  mkdirSync(transcriptsDir, { recursive: true });

  const { extraEnv, caveats } = detectEnvironmentShims(tempRoot);
  const baseEnv: Record<string, string> = {
    ...cleanEnv(),
    ...extraEnv,
    RERAIL_HOME: rerailHome,
    RERAIL_AUTOSTART: "0",
    ...(options.localWorkers !== undefined ? { RERAIL_RR_LOCAL_WORKERS: String(options.localWorkers) } : {}),
    ...(options.localDeadlineMs !== undefined ? { RERAIL_RR_DEADLINE_MS: String(options.localDeadlineMs) } : {}),
    ...(options.timeline ? { RERAIL_TIMELINE: "1" } : {}),
  };

  let daemon: DaemonHandle | undefined;
  try {
    buildRepoFixture(repoMain, baseEnv);
    const worktrees: string[] = [];
    for (let s = 0; s < sessionCount; s += 1) {
      if (options.sharedCheckout) {
        worktrees.push(repoMain);
      } else {
        const wt = join(tempRoot, "wt", `s${s}`);
        git(repoMain, baseEnv, "worktree", "add", "-q", "-b", `bench-s${s}`, wt);
        worktrees.push(wt);
      }
    }

    await setUpPythonRepo(baseEnv, repoMain);
    daemon = await startDaemon(baseEnv, tempRoot, rerailHome, repoMain);
    const hookEnv: Record<string, string> = {
      ...baseEnv,
      RERAIL_ENGINE_SOCKET: daemon.kernelSocketPath,
    };

    const sessionHooks = new Map<string, HookRecord[]>();
    const seededBreaks: SeededBreakSpec[] = [];
    const fixedControls: FixedControlSpec[] = [];
    const breakSchedule = buildSeededBreakSchedule(sessionCount, options.turns, options.mode);

    const sessionIds = Array.from({ length: sessionCount }, (_, s) => `bench-${host}-s${s}`);
    for (const id of sessionIds) sessionHooks.set(id, []);

    // Start all sessions first.
    await Promise.all(sessionIds.map(async (sessionId, s) => {
      const worktree = worktrees[s]!;
      const hooks = sessionHooks.get(sessionId)!;
      const transcriptPath = join(transcriptsDir, `${sessionId}.jsonl`);
      const payload = host === "claude-code"
        ? { session_id: sessionId, transcript_path: transcriptPath, cwd: worktree, permission_mode: "default", hook_event_name: "SessionStart", source: "startup" }
        : { session_id: sessionId, cwd: worktree, hook_event_name: "SessionStart", source: "startup" };
      await runHook(host, worktree, hookEnv, payload, hooks);
    }));

    // Run staggered turns across all sessions.
    await Promise.all(sessionIds.map(async (sessionId, s) => {
      const worktree = worktrees[s]!;
      const hooks = sessionHooks.get(sessionId)!;
      const transcriptPath = join(transcriptsDir, `${sessionId}.jsonl`);
      const staggerMs = Math.round((s * options.turnIntervalMs) / Math.max(1, sessionCount));
      await delay(staggerMs);

      for (let turn = 0; turn < options.turns; turn += 1) {
        const turnStartedAt = performance.now();
        const promptId = `p-${s}-${turn}`;
        if (host === "claude-code") {
          await runHook(host, worktree, hookEnv, {
            session_id: sessionId,
            transcript_path: transcriptPath,
            cwd: worktree,
            permission_mode: "default",
            hook_event_name: "UserPromptSubmit",
            prompt_id: promptId,
            prompt: `Implement step ${turn} for session ${s}`,
          }, hooks);
        } else {
          await runHook(host, worktree, hookEnv, {
            session_id: sessionId,
            cwd: worktree,
            hook_event_name: "UserPromptSubmit",
            turn_id: promptId,
            prompt: `Implement step ${turn} for session ${s}`,
          }, hooks);
        }

        const scheduledBreak = breakSchedule.get(`${s}:${turn}`);
        const totalEdits = Math.max(1, options.editsPerTurn);
        if (scheduledBreak !== undefined) {
          const breakSlot = (s + turn) % totalEdits;
          const remainingPeers = scheduledBreak.kind === "append-after-break" ? Math.max(0, totalEdits - 2) : Math.max(0, totalEdits - 1);
          const beforeCount = Math.min(breakSlot, remainingPeers);
          const afterCount = remainingPeers - beforeCount;
          for (let p = 0; p < beforeCount; p += 1) {
            const peerFile = `app/s${s}_peer_${turn}_${p}.py`;
            await performWriteTool(
              host,
              sessionId,
              worktree,
              hookEnv,
              transcriptPath,
              peerFile,
              cleanModuleText(s, turn * 10 + p),
              undefined,
              `t-${s}-${turn}-peer-${p}`,
              hooks,
            );
          }
          const relFile = `app/s${s}_${scheduledBreak.id.toLowerCase()}.py`;
          const brokenText = brokenModuleText(s, turn, scheduledBreak.id);
          const { postStartMs, postEndMs } = await performWriteTool(
            host,
            sessionId,
            worktree,
            hookEnv,
            transcriptPath,
            relFile,
            brokenText,
            undefined,
            `t-${s}-${turn}-break`,
            hooks,
          );
          let appendPostEndMs: number | undefined;
          if (scheduledBreak.kind === "append-after-break") {
            // Append a clean function while leaving the assert line untouched.
            const appendedText = `${brokenText}${appendedCleanSuffix(turn)}`;
            const appendResult = await performWriteTool(
              host,
              sessionId,
              worktree,
              hookEnv,
              transcriptPath,
              relFile,
              appendedText,
              brokenText,
              `t-${s}-${turn}-append`,
              hooks,
            );
            appendPostEndMs = appendResult.postEndMs;
          }
          seededBreaks.push({
            id: scheduledBreak.id,
            sessionIndex: s,
            sessionId,
            worktree,
            file: relFile,
            line: 4,
            kind: scheduledBreak.kind,
            createdAtMs: postStartMs,
            postStartMs,
            postEndMs,
            appendPostEndMs,
          });
          for (let p = 0; p < afterCount; p += 1) {
            const idx = beforeCount + p;
            const peerFile = `app/s${s}_peer_${turn}_${idx}.py`;
            await performWriteTool(
              host,
              sessionId,
              worktree,
              hookEnv,
              transcriptPath,
              peerFile,
              cleanModuleText(s, turn * 10 + idx),
              undefined,
              `t-${s}-${turn}-peer-${idx}`,
              hooks,
            );
          }
        } else {
          for (let p = 0; p < totalEdits; p += 1) {
            const relFile = p === 0 ? `app/s${s}_clean_${turn}.py` : `app/s${s}_peer_${turn}_${p}.py`;
            const cleanText = cleanModuleText(s, turn * 10 + p);
            await performWriteTool(
              host,
              sessionId,
              worktree,
              hookEnv,
              transcriptPath,
              relFile,
              cleanText,
              undefined,
              `t-${s}-${turn}-clean-${p}`,
              hooks,
            );
          }
        }

        // Stop (turn end)
        if (host === "claude-code") {
          await runHook(host, worktree, hookEnv, {
            session_id: sessionId,
            transcript_path: transcriptPath,
            cwd: worktree,
            permission_mode: "default",
            hook_event_name: "Stop",
            prompt_id: promptId,
            stop_hook_active: false,
            last_assistant_message: `Completed step ${turn}.`,
          }, hooks);
        } else {
          await runHook(host, worktree, hookEnv, {
            session_id: sessionId,
            cwd: worktree,
            hook_event_name: "Stop",
            turn_id: promptId,
            stop_hook_active: false,
            last_assistant_message: `Completed step ${turn}.`,
          }, hooks);
        }

        const remainingMs = options.turnIntervalMs - (performance.now() - turnStartedAt);
        if (remainingMs > 0) await delay(remainingMs);
      }

      // On session 0 in seeded-breaks mode, exercise a real broken write immediately followed by a fixing write:
      // once the fixing PostToolUse runs, no hook from that point onward may falsely steer the fixed line.
      if (options.mode === "seeded-breaks" && s === 0) {
        const controlFile = `app/s0_fixed_control.py`;
        const broken = brokenModuleText(0, 99, "FIXED");
        const fixed = cleanModuleText(0, 99);
        await performWriteTool(host, sessionId, worktree, hookEnv, transcriptPath, controlFile, broken, undefined, `t-0-broken`, hooks);
        await performWriteTool(host, sessionId, worktree, hookEnv, transcriptPath, controlFile, fixed, broken, `t-0-fixed`, hooks);
        fixedControls.push({ sessionIndex: 0, sessionId, file: controlFile, line: 4, fixedPostHookIndex: hooks.length - 1 });
      }
    }));

    // Wait for any queued/retrying file-local checks to finish, then send follow-up context events so any
    // check that finished in the background has an event that can show its steer.
    const databasePath = join(rerailHome, "rerail.sqlite");
    await waitForLocalAuditsQuiet(databasePath, options.drainMs);

    await Promise.all(sessionIds.map(async (sessionId, s) => {
      const worktree = worktrees[s]!;
      const hooks = sessionHooks.get(sessionId)!;
      const transcriptPath = join(transcriptsDir, `${sessionId}.jsonl`);
      await performReadTool(host, sessionId, worktree, hookEnv, transcriptPath, "app/service_0.py", `t-${s}-drain-read-1`, hooks);
      await performReadTool(host, sessionId, worktree, hookEnv, transcriptPath, "app/service_1.py", `t-${s}-drain-read-2`, hooks);
      if (host === "claude-code") {
        await runHook(host, worktree, hookEnv, {
          session_id: sessionId,
          transcript_path: transcriptPath,
          cwd: worktree,
          permission_mode: "default",
          hook_event_name: "SessionEnd",
        }, hooks);
      }
    }));

    await waitForLocalAuditsQuiet(databasePath, 5_000);
    await stopDaemon(daemon);
    daemon = undefined;

    // Score everything from recorded hook outputs + SQLite audits.
    const { localAudits, localExpiries, crossFileExpiries, deliveredReceiptsBySession } = queryLocalAudits(databasePath);
    const effectiveWorkers = await detectLocalWorkerCount(options.localWorkers);
    const { queueWaitsMs, totalWallMs } = estimateLocalQueueWaits(localAudits, effectiveWorkers);

    const allHooks = [...sessionHooks.values()].flat();
    const byEvent = new Map<string, number[]>();
    for (const h of allHooks) {
      const list = byEvent.get(h.event) ?? [];
      list.push(h.wallMs);
      byEvent.set(h.event, list);
    }
    const eventOrder = ["SessionStart", "UserPromptSubmit", "PreToolUse", "PostToolUse", "Stop", "SessionEnd"];
    const hookBreakdown: HookBreakdownRow[] = eventOrder
      .filter(name => byEvent.has(name))
      .map(event => {
        const samples = byEvent.get(event)!;
        return {
          event,
          count: samples.length,
          p50Ms: percentile(samples, 50),
          p95Ms: percentile(samples, 95),
          maxMs: percentile(samples, 100),
        };
      });
    const stopSamples = byEvent.get("Stop") ?? [];

    const breakVerdicts: BreakVerdict[] = [];
    let duplicateDeliveries = 0;
    let receiptMaskingCount = 0;

    for (const spec of seededBreaks) {
      const hooks = sessionHooks.get(spec.sessionId) ?? [];
      const matchingHooks = hooks.filter(h => contextMentionsBreak(h.additionalContext, spec.file, spec.line));
      const steered = matchingHooks.length > 0;
      if (matchingHooks.length > 1) duplicateDeliveries += matchingHooks.length - 1;

      // Find the earliest completed local audit that found this break.
      const matchingAudits = localAudits.filter(audit =>
        audit.sessionId === spec.sessionId
        && audit.status === "completed"
        && audit.finishedAt !== null
        && audit.paths.some(p => normalizePath(p) === normalizePath(spec.file))
        && audit.violations.some(v => v.ruleId === RULE_ID && normalizePath(v.path ?? "") === normalizePath(spec.file)),
      );
      const firstAudit = matchingAudits[0];
      const checkFinishedAt = firstAudit?.finishedAt ?? null;

      // Check whether SQLite rule-level receipts would count this audit as delivered.
      const sessionReceipts = deliveredReceiptsBySession.get(spec.sessionId) ?? [];
      const latestReceiptAt = sessionReceipts.at(-1);
      const receiptCountedDelivered = checkFinishedAt !== null && latestReceiptAt !== undefined && checkFinishedAt <= latestReceiptAt;
      if (!steered && receiptCountedDelivered) receiptMaskingCount += 1;

      let firstEligibleHook: HookRecord | undefined;
      if (checkFinishedAt !== null) {
        // First context-capable hook that started at or after checkFinishedAt (a hook that was already in flight
        // and answered before checkFinishedAt cannot carry it; a waiting hook that carried it satisfies index <= firstEligible).
        firstEligibleHook = hooks.find(h => h.canShowSteer && h.startMs >= checkFinishedAt);
      }
      const firstDelivery = matchingHooks[0];
      let skippedEligibleEvents = 0;
      let steeredAtFirstEvent = false;
      if (steered && firstDelivery !== undefined) {
        if (firstEligibleHook === undefined) {
          steeredAtFirstEvent = checkFinishedAt !== null && firstDelivery.endMs >= checkFinishedAt;
        } else if (firstDelivery.index <= firstEligibleHook.index) {
          steeredAtFirstEvent = true;
        } else {
          skippedEligibleEvents = hooks.filter(
            h => h.canShowSteer && h.index >= firstEligibleHook.index && h.index < firstDelivery.index,
          ).length;
          steeredAtFirstEvent = skippedEligibleEvents === 0;
        }
      }

      breakVerdicts.push({
        id: spec.id,
        sessionId: spec.sessionId,
        file: spec.file,
        line: spec.line,
        kind: spec.kind,
        steered,
        deliveries: matchingHooks.length,
        firstDeliveryEvent: firstDelivery?.event ?? null,
        firstDeliveryHookIndex: firstDelivery?.index ?? null,
        checkFinishedAt,
        firstEligibleHookIndex: firstEligibleHook?.index ?? null,
        firstEligibleEvent: firstEligibleHook?.event ?? null,
        steeredAtFirstEvent,
        skippedEligibleEvents,
        receiptCountedDelivered,
      });
    }

    let fixedControlFalseSteers = 0;
    for (const control of fixedControls) {
      const hooks = sessionHooks.get(control.sessionId) ?? [];
      if (hooks.some(h => h.index >= control.fixedPostHookIndex && contextMentionsBreak(h.additionalContext, control.file, control.line))) {
        fixedControlFalseSteers += 1;
      }
    }

    const neverSteered = breakVerdicts.filter(v => !v.steered);
    const steeredAtFirst = breakVerdicts.filter(v => v.steeredAtFirstEvent);

    return {
      host,
      mode: options.mode,
      sessions: sessionCount,
      turnsPerSession: options.turns,
      editsPerTurn: options.editsPerTurn,
      turnIntervalMs: options.turnIntervalMs,
      effectiveLocalWorkers: effectiveWorkers,
      sharedCheckout: options.sharedCheckout,
      caveats,
      targets: {
        t1SeededBreaksNeverSteered: neverSteered.length,
        t1TotalSeededBreaks: breakVerdicts.length,
        t1NoLaterWriteNeverSteered: neverSteered.filter(v => v.kind === "no-later-write").length,
        t1AppendAfterBreakNeverSteered: neverSteered.filter(v => v.kind === "append-after-break").length,
        t2SeededBreaksSteeredAtFirstEvent: steeredAtFirst.length,
        t2DuplicateDeliveries: duplicateDeliveries,
        t2FixedControlFalseSteers: fixedControlFalseSteers,
        t3LocalQueueWaitP95Ms: percentile(queueWaitsMs, 95),
        t3LocalQueueWaitP50Ms: percentile(queueWaitsMs, 50),
        t3LocalQueueWaitMaxMs: percentile(queueWaitsMs, 100),
        t3LocalAuditTotalP95Ms: percentile(totalWallMs, 95),
        t3LocalExpiries: localExpiries,
        t4TurnEndP95Ms: percentile(stopSamples, 95),
        t4TurnEndP50Ms: percentile(stopSamples, 50),
      },
      receiptMaskingCount,
      hookBreakdown,
      localAuditCount: localAudits.length,
      crossFileExpiries,
      timelineSummary: options.timeline ? parseTimelineSummary(join(tempRoot, "daemon.log")) : null,
      breaks: breakVerdicts,
    };
  } finally {
    if (daemon !== undefined) await stopDaemon(daemon);
    rmSync(tempRoot, { recursive: true, force: true, maxRetries: 5 });
  }
}

function printScenario(result: ScenarioResult): void {
  console.log(`\n=== ${result.host} | mode=${result.mode} | sessions=${result.sessions} | turns=${result.turnsPerSession} | edits/turn=${result.editsPerTurn} | workers=${result.effectiveLocalWorkers} ===`);
  for (const note of result.caveats) console.log(`  note: ${note}`);
  const t = result.targets;
  console.log(`  T1 Seeded breaks never steered:        ${t.t1SeededBreaksNeverSteered}/${t.t1TotalSeededBreaks} (no-later-write: ${t.t1NoLaterWriteNeverSteered}, append-after-break: ${t.t1AppendAfterBreakNeverSteered})`);
  console.log(`  T2 Steered at first eligible event:    ${t.t2SeededBreaksSteeredAtFirstEvent}/${t.t1TotalSeededBreaks} (duplicates: ${t.t2DuplicateDeliveries}, fixed-control false steers: ${t.t2FixedControlFalseSteers})`);
  console.log(`  T3 File-local queue wait p50/p95/max:  ${t.t3LocalQueueWaitP50Ms} / ${t.t3LocalQueueWaitP95Ms} / ${t.t3LocalQueueWaitMaxMs} ms (audit total p95: ${t.t3LocalAuditTotalP95Ms} ms, expiries: ${t.t3LocalExpiries})`);
  console.log(`  T4 Turn end (Stop) p50/p95:            ${t.t4TurnEndP50Ms} / ${t.t4TurnEndP95Ms} ms`);
  console.log(`  Diagnostics:                           localAudits=${result.localAuditCount}, crossFileExpiries=${result.crossFileExpiries}, receiptMaskedDrops=${result.receiptMaskingCount}`);
  console.log("  Per-hook breakdown:");
  for (const row of result.hookBreakdown) {
    console.log(`    ${row.event.padEnd(18)} n=${String(row.count).padStart(3)}  p50=${String(row.p50Ms).padStart(7)} ms  p95=${String(row.p95Ms).padStart(7)} ms  max=${String(row.maxMs).padStart(7)} ms`);
  }
  const missed = result.breaks.filter(b => !b.steered || !b.steeredAtFirstEvent);
  if (missed.length > 0) {
    console.log("  Missed or delayed breaks:");
    for (const b of missed) {
      console.log(`    ${b.id} (${b.sessionId}, ${b.file}:${b.line}, ${b.kind}): steered=${b.steered} deliveries=${b.deliveries} firstEvent=${b.firstDeliveryEvent ?? "none"} skipped=${b.skippedEligibleEvents} receiptCounted=${b.receiptCountedDelivered}`);
    }
  }
}

function assertBuilt(): void {
  const missing = [DAEMON_ENTRY, CLAUDE_HOOK, CODEX_HOOK].filter(file => !existsSync(file));
  if (missing.length > 0) {
    throw new Error(`missing build artifacts (${missing.map(f => relative(ROOT, f)).join(", ")}): run npm run build:ts && npm run build:claude && npm run build:codex`);
  }
}

async function main(): Promise<void> {
  process.on("exit", () => {
    for (const daemon of [...liveDaemons]) killDaemonNow(daemon);
  });
  for (const signal of ["SIGINT", "SIGTERM"] as const) {
    process.on(signal, () => {
      for (const daemon of [...liveDaemons]) killDaemonNow(daemon);
      process.exit(130);
    });
  }

  assertBuilt();
  const options = parseArgs(process.argv.slice(2));
  const results: ScenarioResult[] = [];
  for (const host of options.hosts) {
    for (const sessionCount of options.sessions) {
      const result = await runScenario(host, sessionCount, options);
      results.push(result);
      printScenario(result);
    }
  }

  if (options.jsonPath !== undefined) {
    mkdirSync(dirname(options.jsonPath), { recursive: true });
    writeFileSync(options.jsonPath, JSON.stringify(results, null, 2) + "\n", "utf8");
  }

  if (options.assertTargets) {
    const failed: string[] = [];
    for (const r of results) {
      if (r.mode !== "seeded-breaks") continue;
      if (r.targets.t1SeededBreaksNeverSteered > 0) failed.push(`${r.host}@${r.sessions}: T1=${r.targets.t1SeededBreaksNeverSteered}`);
      if (r.targets.t2SeededBreaksSteeredAtFirstEvent !== r.targets.t1TotalSeededBreaks) {
        failed.push(`${r.host}@${r.sessions}: T2=${r.targets.t2SeededBreaksSteeredAtFirstEvent}/${r.targets.t1TotalSeededBreaks}`);
      }
      if (r.targets.t2DuplicateDeliveries > 0) failed.push(`${r.host}@${r.sessions}: duplicates=${r.targets.t2DuplicateDeliveries}`);
      if (r.targets.t2FixedControlFalseSteers > 0) failed.push(`${r.host}@${r.sessions}: fixedFalseSteers=${r.targets.t2FixedControlFalseSteers}`);
      if (r.targets.t3LocalExpiries > 0 || r.targets.t3LocalQueueWaitP95Ms > 500) {
        failed.push(`${r.host}@${r.sessions}: T3=${r.targets.t3LocalQueueWaitP95Ms}ms, expiries=${r.targets.t3LocalExpiries}`);
      }
    }
    if (failed.length > 0) {
      console.error(`\nTarget assertion failed: ${failed.join("; ")}`);
      process.exitCode = 1;
    }
  }
}

await main();
