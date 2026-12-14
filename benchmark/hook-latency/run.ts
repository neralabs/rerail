#!/usr/bin/env node
// Hook latency harness for Claude Code and Codex across 1, 4, and 8 concurrent sessions.
// Runs unchanged on Linux and Windows 11 under Node and Git Bash (no /proc, no ps, no SIGUSR2).
//
// Usage:
//   node --import tsx benchmark/hook-latency/run.ts [options]
//     --sessions 1,4,8          Comma-separated session counts (default: 1,4,8)
//     --hosts claude-code,codex Hosts to benchmark (default: claude-code,codex)
//     --turns 4                 Turns per session (default: 4)
//     --turn-interval-ms 2500   Target interval between turn starts (default: 2500)
//     --packs complexity,javascript,typescript
//     --corpus rerail-typescript
//     --timeline                Enable RERAIL_TIMELINE=sections in daemon env
//     --assert-targets          Exit 1 if T1/T2/T3/T4 targets fail
//     --json <file>             Write full JSON summary to <file>
//     --keep                    Keep temporary workspace directory

import { type ChildProcess, execFile, spawn, spawnSync } from "node:child_process";
import { createHash, randomUUID } from "node:crypto";
import { once } from "node:events";
import { closeSync, cpSync, existsSync, mkdirSync, mkdtempSync, openSync, readdirSync, readFileSync, realpathSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, relative, resolve } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath, pathToFileURL } from "node:url";
import { parseArgs, promisify } from "node:util";

import Database from "better-sqlite3";

import { DEV_CLOSE_UNUSED_RUNTIMES_PATH } from "../../src/daemon/index.js";
import { DAEMON_ACCESS_HEADER } from "../../src/runtime/index.js";

const runFile = promisify(execFile);

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..");
const CLAUDE_HOOK = join(ROOT, "dist", "hosts", "claude", "claude-hook.js");
const CODEX_HOOK = join(ROOT, "dist", "hosts", "codex", "codex-hook.js");
const DAEMON_ENTRY = join(ROOT, "dist", "cli", "daemon-entry.js");

const HEALTH_EVERY_MS = 100;
const DAEMON_START_TIMEOUT_MS = 90_000;
const DAEMON_STOP_TIMEOUT_MS = 10_000;
const HOOK_TIMEOUT_MS = 60_000;

export type BenchHost = "claude-code" | "codex";

export interface HookSample {
  readonly host: BenchHost;
  readonly sessionIndex: number;
  readonly sessionId: string;
  readonly turn: number;
  readonly event: string;
  readonly label: string;
  readonly openBefore: number;
  readonly stopOpenBefore: boolean;
  readonly startMs: number;
  readonly endMs: number;
  readonly ms: number;
  readonly status: number | null;
  readonly stdout: string;
  readonly stderr: string;
}

export interface ViolationExpectation {
  readonly sessionIndex: number;
  readonly sessionId: string;
  readonly turn: number;
  readonly path: string;
  readonly marker: string;
  deliveredAt: "post" | "stop" | "next-event" | "later" | "lost";
  deliveredEvent: string | null;
}

export interface Stats {
  readonly count: number;
  readonly p50: number;
  readonly p95: number;
  readonly max: number;
}

export interface ScenarioResult {
  readonly host: BenchHost;
  readonly sessions: number;
  readonly turns: number;
  readonly hooks: Stats;
  readonly byEvent: Record<string, Stats>;
  readonly open0: Stats;
  readonly open1Plus: Stats;
  readonly open3Plus: Stats;
  readonly behindStop: Stats;
  readonly failedHooks: number;
  readonly findings: {
    readonly expected: number;
    readonly atPost: number;
    readonly atStop: number;
    readonly atNextEvent: number;
    readonly later: number;
    readonly lost: number;
  };
  readonly audits: {
    readonly total: number;
    readonly completed: number;
    readonly failed: number;
    readonly interrupted: number;
    readonly withViolations: number;
  };
  readonly daemonSlowTurnEnds: number;
  readonly daemonSlowHooks: number;
  readonly timelineSections: Record<string, { count: number; totalCpuS: number; maxCpuS: number }>;
  readonly failures: string[];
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

interface CorpusSpec {
  readonly kind: string;
  readonly commit: string;
  readonly paths: string[];
}

const liveDaemons = new Set<DaemonHandle>();

function percentile(values: readonly number[], p: number): number {
  if (values.length === 0) return 0;
  const sorted = [...values].sort((a, b) => a - b);
  return sorted[Math.min(sorted.length - 1, Math.max(0, Math.ceil((p / 100) * sorted.length) - 1))]!;
}

function round(value: number, places = 1): number {
  const factor = 10 ** places;
  return Math.round(value * factor) / factor;
}

function statsOf(values: readonly number[]): Stats {
  if (values.length === 0) return { count: 0, p50: 0, p95: 0, max: 0 };
  return {
    count: values.length,
    p50: round(percentile(values, 50)),
    p95: round(percentile(values, 95)),
    max: round(Math.max(...values)),
  };
}

function inheritedEnv(): Record<string, string> {
  const env: Record<string, string> = {};
  for (const [key, value] of Object.entries(process.env)) {
    if (value !== undefined && !key.startsWith("RERAIL_") && !key.startsWith("SHIPBAR_") && !key.startsWith("CLAUDE_")) {
      env[key] = value;
    }
  }
  return env;
}

function killProcessTree(pid: number, signal: NodeJS.Signals): void {
  if (process.platform === "win32") {
    spawnSync("taskkill", ["/pid", String(pid), "/t", "/f"], { stdio: "ignore", windowsHide: true });
    return;
  }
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
  killProcessTree(daemon.pid, "SIGKILL");
  try {
    const parsed = JSON.parse(readFileSync(daemon.stateFile, "utf8")) as { pid?: unknown };
    if (typeof parsed.pid === "number" && parsed.pid !== daemon.pid) {
      killProcessTree(parsed.pid, "SIGKILL");
    }
  } catch {
    // State file missing or unreadable.
  }
  liveDaemons.delete(daemon);
}

async function stopDaemon(daemon: DaemonHandle): Promise<void> {
  if (daemon.child.exitCode === null && daemon.child.signalCode === null) {
    const exited = once(daemon.child, "exit").catch(() => undefined);
    if (process.platform === "win32") {
      killProcessTree(daemon.pid, "SIGTERM");
    } else {
      killProcessTree(daemon.pid, "SIGTERM");
      const timer = setTimeout(() => killProcessTree(daemon.pid, "SIGKILL"), DAEMON_STOP_TIMEOUT_MS);
      await exited;
      clearTimeout(timer);
    }
  }
  killDaemonNow(daemon);
}

function gitSync(cwd: string, env: Record<string, string>, ...args: string[]): void {
  const result = spawnSync("git", ["-c", "commit.gpgsign=false", ...args], { cwd, env, encoding: "utf8", windowsHide: true });
  if (result.status !== 0) {
    throw new Error(`git ${args.join(" ")}: ${(result.stderr || String(result.error ?? "")).trim()}`);
  }
}

function newestSourceMs(dir: string): number {
  let newest = 0;
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const full = join(dir, entry.name);
    newest = Math.max(newest, entry.isDirectory() ? newestSourceMs(full) : statSync(full).mtimeMs);
  }
  return newest;
}

function verifyBuiltArtifacts(): { via: "dist" | "tsx"; nodeArgs: string[]; daemonEntry: string; engineModule: string; runtimeModule: string } {
  for (const hookPath of [CLAUDE_HOOK, CODEX_HOOK]) {
    if (!existsSync(hookPath)) {
      throw new Error(`${relative(ROOT, hookPath)} is missing; run \`npm run build:js\` first`);
    }
  }
  const srcTime = newestSourceMs(join(ROOT, "src"));
  const freshDist = existsSync(DAEMON_ENTRY) && statSync(DAEMON_ENTRY).mtimeMs >= srcTime;
  if (statSync(CLAUDE_HOOK).mtimeMs < srcTime || statSync(CODEX_HOOK).mtimeMs < srcTime) {
    process.stderr.write("warning: dist/ hook bundles are older than src/; run `npm run build:js` to measure current sources\n");
  }
  if (freshDist) {
    return {
      via: "dist",
      nodeArgs: [],
      daemonEntry: DAEMON_ENTRY,
      engineModule: join(ROOT, "dist", "engine", "index.js"),
      runtimeModule: join(ROOT, "dist", "runtime", "index.js"),
    };
  }
  return {
    via: "tsx",
    nodeArgs: ["--import", "tsx"],
    daemonEntry: join(ROOT, "src", "cli", "daemon-entry.ts"),
    engineModule: join(ROOT, "src", "engine", "index.ts"),
    runtimeModule: join(ROOT, "src", "runtime", "index.ts"),
  };
}

const BENCH_WORKTREE_RULE = {
  format: "rerail.policy/v1",
  id: "bench:no-debugger",
  revision: 1,
  mode: "steer",
  scope: { include: ["**/*.ts"], exclude: [] },
  clauses: [
    {
      id: "no-debugger",
      violation: { code: "NO_DEBUGGER", anchor: "witness.span", message: "Remove debugger statement." },
      forbid: { regex: { pattern: "\\bdebugger\\b", source: "file.content" } },
    },
  ],
};

function readCorpusSpec(corpusName: string): CorpusSpec {
  const manifest = JSON.parse(readFileSync(join(ROOT, "scripts", "ship", "corpora.json"), "utf8")) as {
    corpora: Record<string, CorpusSpec>;
  };
  const spec = manifest.corpora[corpusName];
  if (spec === undefined || spec.kind !== "git") {
    throw new Error(`corpus ${corpusName} is not a git corpus in scripts/ship/corpora.json`);
  }
  return spec;
}

/**
 * Exports the pinned git corpus using pure git commands (no tar, works identically on Linux and Windows 11).
 */
function exportCorpusRepo(root: string, corpusName: string, worktreeCount: number, env: Record<string, string>): { main: string; worktrees: string[] } {
  const spec = readCorpusSpec(corpusName);
  const cloneDir = join(root, "seed-clone");
  const main = join(root, "repo");
  gitSync(root, env, "clone", "--shared", "--no-checkout", ROOT, cloneDir);
  gitSync(
    cloneDir,
    env,
    "-c", "filter.lfs.smudge=cat",
    "-c", "filter.lfs.process=",
    "-c", "filter.lfs.required=false",
    "-c", "core.autocrlf=false",
    "checkout", spec.commit, "--", ...spec.paths,
  );
  mkdirSync(main, { recursive: true });
  for (const rel of spec.paths) {
    const src = join(cloneDir, rel);
    if (existsSync(src)) cpSync(src, join(main, rel), { recursive: true });
  }
  rmSync(cloneDir, { recursive: true, force: true });

  mkdirSync(join(main, ".rerail", "rules"), { recursive: true });
  writeFileSync(join(main, ".rerail", "rules", "bench-no-debugger.json"), `${JSON.stringify(BENCH_WORKTREE_RULE, null, 2)}\n`);

  gitSync(main, env, "init", "-q", "-b", "main");
  gitSync(main, env, "add", "-A");
  gitSync(main, env, "commit", "-qm", "base");

  const worktrees: string[] = [];
  for (let i = 0; i < worktreeCount; i += 1) {
    const wt = join(root, "wt", `s${i}`);
    gitSync(main, env, "worktree", "add", "-q", "-b", `s${i}`, wt);
    worktrees.push(wt);
  }
  return { main, worktrees };
}

function sha256Hex(bytes: Buffer): string {
  return createHash("sha256").update(bytes).digest("hex");
}

/**
 * When `model/model.safetensors` is an unsmudged Git LFS pointer (e.g. offline containers without LFS), builds a
 * matching temporary int8 Model2Vec directory for `RERAIL_MODEL_PATH` so the real native daemon runs unchanged.
 * On machines with Git LFS pulled (including Windows 11), returns undefined and uses the repository's `model/`.
 */
function ensureModelPath(root: string): string | undefined {
  const repoModel = join(ROOT, "model");
  const weightsPath = join(repoModel, "model.safetensors");
  const head = readFileSync(weightsPath, { encoding: "utf8" }).slice(0, 64);
  if (!head.startsWith("version https://git-lfs.github.com/spec/v1")) return undefined;

  const modelDir = join(root, "model");
  mkdirSync(modelDir, { recursive: true });
  const configBytes = readFileSync(join(repoModel, "config.json"));
  const tokenizerBytes = readFileSync(join(repoModel, "tokenizer.json"));
  const manifest = JSON.parse(readFileSync(join(repoModel, "manifest.json"), "utf8")) as {
    dimensions: number;
    files: Record<string, { sha256: string }>;
  };
  const tokenizer = JSON.parse(tokenizerBytes.toString("utf8")) as { model?: { vocab?: Record<string, number> | unknown[] } };
  const vocab = tokenizer.model?.vocab;
  const rows = Array.isArray(vocab) ? vocab.length : vocab !== undefined ? Object.keys(vocab).length : 30_000;
  const cols = manifest.dimensions;

  const dataLen = rows * cols;
  const headerJson = Buffer.from(
    JSON.stringify({ embeddings: { dtype: "I8", shape: [rows, cols], data_offsets: [0, dataLen] } }),
    "utf8",
  );
  const headerLenBuf = Buffer.alloc(8);
  headerLenBuf.writeBigUInt64LE(BigInt(headerJson.length), 0);
  const dataBuf = Buffer.alloc(dataLen, 1);
  const safetensors = Buffer.concat([headerLenBuf, headerJson, dataBuf]);

  writeFileSync(join(modelDir, "config.json"), configBytes);
  writeFileSync(join(modelDir, "tokenizer.json"), tokenizerBytes);
  writeFileSync(join(modelDir, "model.safetensors"), safetensors);
  manifest.files["model.safetensors"] = { sha256: sha256Hex(safetensors) };
  manifest.files["config.json"] = { sha256: sha256Hex(configBytes) };
  manifest.files["tokenizer.json"] = { sha256: sha256Hex(tokenizerBytes) };
  writeFileSync(join(modelDir, "manifest.json"), `${JSON.stringify(manifest, null, 2)}\n`);
  return modelDir;
}

const SETUP_SCRIPT = `
import { existsSync, mkdirSync, readFileSync, symlinkSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
const engine = await import(process.env.BENCH_ENGINE);
const runtime = await import(process.env.BENCH_RUNTIME);
const repoMain = process.env.BENCH_REPO;
const packs = JSON.parse(process.env.BENCH_PACKS);
const root = process.env.BENCH_ROOT;
const prefix = engine.installedPacksPrefix(engine.defaultRerailHome());
const dependencies = {};
const linkType = process.platform === "win32" ? "junction" : "dir";
for (const pack of packs) {
  const packFolder = join(root, "packs", pack);
  const packageName = engine.rulePackPackageName(pack);
  const installed = join(prefix, "node_modules", packageName);
  mkdirSync(dirname(installed), { recursive: true });
  if (!existsSync(installed)) symlinkSync(packFolder, installed, linkType);
  const { version } = JSON.parse(readFileSync(join(packFolder, "package.json"), "utf8"));
  dependencies[packageName] = version;
}
mkdirSync(prefix, { recursive: true });
writeFileSync(join(prefix, "package.json"), JSON.stringify({ dependencies }, null, 2) + "\\n");
const database = engine.openRerailDatabase(engine.defaultRerailDatabasePath());
try {
  const { repositoryKey } = engine.recordCheckout(database, repoMain, "person");
  engine.setUpRepository(database, repositoryKey, { packs: packs.map((packId) => ({ packId, folder: "" })) });
  runtime.setRepositoryStarted(database, repositoryKey, true);
} finally {
  database.$client.close();
}
`;

async function setUpRepository(
  launch: ReturnType<typeof verifyBuiltArtifacts>,
  env: Record<string, string>,
  repoMain: string,
  packs: readonly string[],
): Promise<void> {
  await runFile(process.execPath, [...launch.nodeArgs, "--input-type=module", "-e", SETUP_SCRIPT], {
    cwd: repoMain,
    env: {
      ...env,
      BENCH_ENGINE: pathToFileURL(launch.engineModule).href,
      BENCH_RUNTIME: pathToFileURL(launch.runtimeModule).href,
      BENCH_ROOT: ROOT,
      BENCH_REPO: repoMain,
      BENCH_PACKS: JSON.stringify(packs),
    },
    windowsHide: true,
  });
}

async function startDaemon(
  launch: ReturnType<typeof verifyBuiltArtifacts>,
  env: Record<string, string>,
  root: string,
  rerailHome: string,
  cwd: string,
): Promise<DaemonHandle> {
  const stateFile = join(rerailHome, "daemon.json");
  const logPath = join(root, "daemon.log");
  const logFd = openSync(logPath, "a");
  const child = spawn(process.execPath, [...launch.nodeArgs, launch.daemonEntry, "--dev", "--port", "0", "--state-file", stateFile], {
    cwd,
    env,
    detached: process.platform !== "win32",
    stdio: ["ignore", logFd, logFd],
    windowsHide: true,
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
        throw new Error(`daemon stopped before ready (${daemon.exited}); see ${logPath}`);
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
          // State file may still be flushing.
        }
      }
      if (daemon.origin !== "") {
        const text = readFileSync(logPath, "utf8");
        if (text.includes("could not read the installed rule packs")) {
          throw new Error(`daemon could not read rule packs; see ${logPath}`);
        }
        if (/ rule packs: /.test(text)) return daemon;
      }
      await delay(HEALTH_EVERY_MS);
    }
    throw new Error(`daemon did not become ready within ${DAEMON_START_TIMEOUT_MS} ms; see ${logPath}`);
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

interface SessionTracker {
  readonly index: number;
  readonly id: string;
  readonly worktree: string;
  inFlight: number;
  stopsInFlight: number;
  readonly samples: HookSample[];
  readonly expectations: ViolationExpectation[];
}

function buildHookPayload(host: BenchHost, session: SessionTracker, root: string, input: Record<string, unknown>): Record<string, unknown> {
  if (host === "claude-code") {
    return {
      session_id: session.id,
      transcript_path: join(root, "transcripts", `${session.id}.jsonl`),
      cwd: session.worktree,
      permission_mode: "default",
      ...input,
    };
  }
  return {
    session_id: session.id,
    cwd: session.worktree,
    transcript_path: null,
    model: "gpt-5-codex",
    permission_mode: "default",
    ...input,
  };
}

async function runHook(
  host: BenchHost,
  session: SessionTracker,
  root: string,
  env: Record<string, string>,
  turn: number,
  label: string,
  input: Record<string, unknown>,
): Promise<HookSample> {
  const hookScript = host === "claude-code" ? CLAUDE_HOOK : CODEX_HOOK;
  const event = String(input.hook_event_name);
  const openBefore = session.inFlight;
  const stopOpenBefore = session.stopsInFlight > 0;
  session.inFlight += 1;
  if (event === "Stop") session.stopsInFlight += 1;

  const startMs = Date.now();
  const t0 = performance.now();
  try {
    const payload = buildHookPayload(host, session, root, input);
    const childEnv: Record<string, string> = host === "claude-code"
      ? { ...env, CLAUDE_PROJECT_DIR: session.worktree, CLAUDE_PLUGIN_ROOT: ROOT }
      : { ...env };
    const child = spawn(process.execPath, [hookScript], {
      cwd: session.worktree,
      env: childEnv,
      stdio: ["pipe", "pipe", "pipe"],
      timeout: HOOK_TIMEOUT_MS,
      windowsHide: true,
    });
    child.stdin.end(JSON.stringify(payload));
    const [stdout, stderr, [code]] = await Promise.all([
      readStream(child.stdout),
      readStream(child.stderr),
      once(child, "close") as Promise<[number | null]>,
    ]);
    const sample: HookSample = {
      host,
      sessionIndex: session.index,
      sessionId: session.id,
      turn,
      event,
      label,
      openBefore,
      stopOpenBefore,
      startMs,
      endMs: Date.now(),
      ms: performance.now() - t0,
      status: code,
      stdout,
      stderr,
    };
    session.samples.push(sample);
    return sample;
  } finally {
    session.inFlight -= 1;
    if (event === "Stop") session.stopsInFlight -= 1;
  }
}

function additionalContextOf(stdout: string): string {
  try {
    const parsed = JSON.parse(stdout) as { hookSpecificOutput?: { additionalContext?: unknown } };
    return typeof parsed.hookSpecificOutput?.additionalContext === "string" ? parsed.hookSpecificOutput.additionalContext : "";
  } catch {
    return "";
  }
}

function recordDeliveredFindings(session: SessionTracker, sample: HookSample, phase: "post" | "stop" | "next-event" | "later"): void {
  const ctx = additionalContextOf(sample.stdout);
  if (ctx === "") return;
  for (const exp of session.expectations) {
    if (exp.deliveredAt !== "lost") continue;
    if (ctx.includes(exp.marker)) {
      exp.deliveredAt = phase;
      exp.deliveredEvent = `${sample.event}@t${sample.turn}`;
    }
  }
}

function violatingModuleSource(sessionIndex: number, turn: number): { relPath: string; marker: string; content: string } {
  const file = `src/bench-s${sessionIndex}-t${turn}.ts`;
  const marker = `bench-s${sessionIndex}-t${turn}.ts`;
  const content = [
    `// Benchmark violating edit for session ${sessionIndex}, turn ${turn}.`,
    `export function benchBad_${sessionIndex}_${turn}(value: any): any {`,
    "  debugger;",
    "  return value;",
    "}",
    "",
  ].join("\n");
  return { relPath: file, marker, content };
}

function shellViolatingSource(sessionIndex: number, turn: number): { relPath: string; marker: string; content: string } {
  const file = `src/bench-shell-s${sessionIndex}-t${turn}.ts`;
  const marker = `bench-shell-s${sessionIndex}-t${turn}.ts`;
  const content = [
    `// Benchmark shell-written violating edit for session ${sessionIndex}, turn ${turn}.`,
    `export function benchShell_${sessionIndex}_${turn}(value: number): number {`,
    "  debugger;",
    `  return value + ${turn + 1};`,
    "}",
    "",
  ].join("\n");
  return { relPath: file, marker, content };
}

function turnEndViolatingSource(sessionIndex: number, turn: number): { relPath: string; marker: string; content: string } {
  const file = `src/bench-turnend-s${sessionIndex}-t${turn}.ts`;
  const marker = `bench-turnend-s${sessionIndex}-t${turn}.ts`;
  const content = [
    `// Benchmark turn-end violating edit for session ${sessionIndex}, turn ${turn}.`,
    `export function benchTurnEnd_${sessionIndex}_${turn}(value: number): number {`,
    "  debugger;",
    `  return value + ${turn + 2};`,
    "}",
    "",
  ].join("\n");
  return { relPath: file, marker, content };
}

function makeBashHooks(
  host: BenchHost,
  session: SessionTracker,
  turn: number,
  toolUseId: string,
  relPath: string,
  background = false,
): { pre: Record<string, unknown>; post: Record<string, unknown>; absolute: string } {
  const absolute = join(session.worktree, relPath);
  const command = `printf 'generated' > ${relPath}`;
  if (host === "claude-code") {
    const toolInput = background ? { command, run_in_background: true } : { command };
    return {
      absolute,
      pre: { hook_event_name: "PreToolUse", tool_name: "Bash", tool_use_id: toolUseId, tool_input: toolInput },
      post: { hook_event_name: "PostToolUse", tool_name: "Bash", tool_use_id: toolUseId, tool_input: toolInput, tool_response: { stdout: "", stderr: "", exitCode: 0 } },
    };
  }
  return {
    absolute,
    pre: { hook_event_name: "PreToolUse", turn_id: `t${turn}`, tool_name: "Bash", tool_use_id: toolUseId, tool_input: { command } },
    post: { hook_event_name: "PostToolUse", turn_id: `t${turn}`, tool_name: "Bash", tool_use_id: toolUseId, tool_input: { command }, tool_response: "" },
  };
}

function makeEditHooks(
  host: BenchHost,
  session: SessionTracker,
  turn: number,
  toolUseId: string,
  relPath: string,
  content: string,
): { pre: Record<string, unknown>; post: Record<string, unknown>; absolute: string } {
  const absolute = join(session.worktree, relPath);
  if (host === "claude-code") {
    const toolInput = { file_path: absolute, content };
    return {
      absolute,
      pre: { hook_event_name: "PreToolUse", tool_name: "Write", tool_use_id: toolUseId, tool_input: toolInput },
      post: {
        hook_event_name: "PostToolUse",
        tool_name: "Write",
        tool_use_id: toolUseId,
        tool_input: toolInput,
        tool_response: { type: "create", filePath: absolute, content, structuredPatch: [], originalFile: null },
      },
    };
  }
  const patchLines = content.split("\n").map(line => `+${line}`).join("\n");
  const patch = `*** Begin Patch\n*** Add File: ${relPath}\n${patchLines}\n*** End Patch\n`;
  return {
    absolute,
    pre: {
      hook_event_name: "PreToolUse",
      turn_id: `t${turn}`,
      tool_name: "apply_patch",
      tool_use_id: toolUseId,
      tool_input: { patch },
    },
    post: {
      hook_event_name: "PostToolUse",
      turn_id: `t${turn}`,
      tool_name: "apply_patch",
      tool_use_id: toolUseId,
      tool_input: { patch },
      tool_response: { ok: true },
    },
  };
}

function makeReadHooks(
  host: BenchHost,
  session: SessionTracker,
  turn: number,
  toolUseId: string,
): { pre: Record<string, unknown>; post: Record<string, unknown> } {
  const target = join(session.worktree, "package.json");
  if (host === "claude-code") {
    return {
      pre: { hook_event_name: "PreToolUse", tool_name: "Read", tool_use_id: toolUseId, tool_input: { file_path: target } },
      post: { hook_event_name: "PostToolUse", tool_name: "Read", tool_use_id: toolUseId, tool_input: { file_path: target }, tool_response: { content: "{}" } },
    };
  }
  return {
    pre: { hook_event_name: "PreToolUse", turn_id: `t${turn}`, tool_name: "Read", tool_use_id: toolUseId, tool_input: { file_path: target } },
    post: { hook_event_name: "PostToolUse", turn_id: `t${turn}`, tool_name: "Read", tool_use_id: toolUseId, tool_input: { file_path: target }, tool_response: "{}" },
  };
}

async function runSession(
  host: BenchHost,
  session: SessionTracker,
  root: string,
  env: Record<string, string>,
  turns: number,
  turnIntervalMs: number,
): Promise<void> {
  // Stagger session starts slightly to match realistic multi-session activity.
  await delay(session.index * 80);

  if (host === "claude-code") {
    await runHook(host, session, root, env, -1, "start", { hook_event_name: "SessionStart", source: "startup", model: "claude-sonnet-4-5" });
  } else {
    await runHook(host, session, root, env, -1, "start", { hook_event_name: "SessionStart", source: "startup" });
  }

  const pendingStops: Promise<void>[] = [];

  for (let t = 0; t < turns; t += 1) {
    const turnStart = performance.now();

    const promptInput = host === "claude-code"
      ? { hook_event_name: "UserPromptSubmit", prompt_id: `p-${t}`, prompt: `Implement turn ${t}` }
      : { hook_event_name: "UserPromptSubmit", turn_id: `t${t}`, prompt: `Implement turn ${t}` };
    const promptSample = await runHook(host, session, root, env, t, "prompt", promptInput);
    recordDeliveredFindings(session, promptSample, "next-event");

    // Violating edit.
    const bad = violatingModuleSource(session.index, t);
    const badEdit = makeEditHooks(host, session, t, `tool-bad-${session.index}-${t}`, bad.relPath, bad.content);
    const preBad = await runHook(host, session, root, env, t, "pre-bad", badEdit.pre);
    // In Claude Code, UserPromptSubmit is not a context event, so the first tool hook of the next turn carries held steers.
    recordDeliveredFindings(session, preBad, "next-event");
    mkdirSync(dirname(badEdit.absolute), { recursive: true });
    writeFileSync(badEdit.absolute, bad.content);
    session.expectations.push({
      sessionIndex: session.index,
      sessionId: session.id,
      turn: t,
      path: bad.relPath,
      marker: bad.marker,
      deliveredAt: "lost",
      deliveredEvent: null,
    });
    const postBad = await runHook(host, session, root, env, t, "post-bad", badEdit.post);
    recordDeliveredFindings(session, postBad, "post");

    // Burst of 4 concurrent Read hooks in the same session to exercise T2 (openBefore >= 3).
    const burst = Array.from({ length: 4 }, (_, k) => makeReadHooks(host, session, t, `tool-read-${session.index}-${t}-${k}`));
    const burstPres = await Promise.all(burst.map((item, k) => runHook(host, session, root, env, t, `pre-burst-${k}`, item.pre)));
    for (const s of burstPres) recordDeliveredFindings(session, s, "later");
    const burstPosts = await Promise.all(burst.map((item, k) => runHook(host, session, root, env, t, `post-burst-${k}`, item.post)));
    for (const s of burstPosts) recordDeliveredFindings(session, s, "later");

    // Shell write right before Stop so Stop's source walk and settle have a real generated edit to discover and check.
    const shellEdit = shellViolatingSource(session.index, t);
    const bashHooks = makeBashHooks(host, session, t, `tool-bash-${session.index}-${t}`, shellEdit.relPath);
    const preBash = await runHook(host, session, root, env, t, "pre-bash", bashHooks.pre);
    recordDeliveredFindings(session, preBash, "later");
    mkdirSync(dirname(bashHooks.absolute), { recursive: true });
    writeFileSync(bashHooks.absolute, shellEdit.content);
    session.expectations.push({
      sessionIndex: session.index,
      sessionId: session.id,
      turn: t,
      path: shellEdit.relPath,
      marker: shellEdit.marker,
      deliveredAt: "lost",
      deliveredEvent: null,
    });
    const postBash = await runHook(host, session, root, env, t, "post-bash", bashHooks.post);
    recordDeliveredFindings(session, postBash, "post");

    // Turn-end-discovered violating edit: in Claude Code, a background shell command writes just before Stop;
    // in Codex, a shell command still open at Stop finishes in Stop's checkpoint walk.
    const turnEndEdit = turnEndViolatingSource(session.index, t);
    const turnEndBash = makeBashHooks(host, session, t, `tool-te-${session.index}-${t}`, turnEndEdit.relPath, host === "claude-code");
    const preTurnEnd = await runHook(host, session, root, env, t, "pre-turnend", turnEndBash.pre);
    recordDeliveredFindings(session, preTurnEnd, "later");
    if (host === "claude-code") {
      const postTurnEnd = await runHook(host, session, root, env, t, "post-turnend", turnEndBash.post);
      recordDeliveredFindings(session, postTurnEnd, "later");
    }
    mkdirSync(dirname(turnEndBash.absolute), { recursive: true });
    writeFileSync(turnEndBash.absolute, turnEndEdit.content);
    session.expectations.push({
      sessionIndex: session.index,
      sessionId: session.id,
      turn: t,
      path: turnEndEdit.relPath,
      marker: turnEndEdit.marker,
      deliveredAt: "lost",
      deliveredEvent: null,
    });

    // Turn end (Stop). If Stop outlasts the turn interval, the next turn starts anyway so queuing behind Stop is measured.
    const stopInput = host === "claude-code"
      ? { hook_event_name: "Stop", prompt_id: `p-${t}`, stop_hook_active: false, last_assistant_message: `Turn ${t} done.`, background_tasks: [] }
      : { hook_event_name: "Stop", turn_id: `t${t}`, stop_hook_active: false, last_assistant_message: `Turn ${t} done.` };

    const stopPromise = runHook(host, session, root, env, t, "stop", stopInput).then((sample) => {
      recordDeliveredFindings(session, sample, "stop");
    });
    pendingStops.push(stopPromise);

    const remainingMs = Math.max(0, turnIntervalMs - (performance.now() - turnStart));
    await Promise.race([stopPromise, delay(remainingMs)]);
    const afterWait = turnIntervalMs - (performance.now() - turnStart);
    if (afterWait > 0) await delay(afterWait);
  }

  await Promise.all(pendingStops);

  // Follow-up probe event so findings still finishing after the last Stop are delivered on the session's next event (T4).
  const probePrompt = host === "claude-code"
    ? { hook_event_name: "UserPromptSubmit", prompt_id: "p-final", prompt: "Verify turn findings." }
    : { hook_event_name: "UserPromptSubmit", turn_id: "t-final", prompt: "Verify turn findings." };
  const probePromptSample = await runHook(host, session, root, env, turns, "probe-prompt", probePrompt);
  recordDeliveredFindings(session, probePromptSample, "next-event");

  // Wait briefly for any still-in-flight async checks to land before the final context probe.
  if (session.expectations.some(exp => exp.deliveredAt === "lost")) {
    const deadline = Date.now() + 15_000;
    while (Date.now() < deadline && session.expectations.some(exp => exp.deliveredAt === "lost")) {
      await delay(250);
      const probeRead = makeReadHooks(host, session, turns, `tool-probe-${session.index}-${Date.now()}`);
      const probeSample = await runHook(host, session, root, env, turns, "probe-read", probeRead.pre);
      // Only count as next-event on the very first read after the final Stop for Claude Code.
      const isFirstClaudeNextEvent = host === "claude-code" && session.samples.filter(s => s.label === "probe-read").length === 1;
      recordDeliveredFindings(session, probeSample, isFirstClaudeNextEvent ? "next-event" : "later");
      await runHook(host, session, root, env, turns, "probe-read-post", probeRead.post);
      if (isFirstClaudeNextEvent && session.expectations.every(exp => exp.deliveredAt !== "lost")) break;
    }
  } else if (host === "claude-code") {
    const probeRead = makeReadHooks(host, session, turns, `tool-probe-${session.index}`);
    const probeSample = await runHook(host, session, root, env, turns, "probe-read", probeRead.pre);
    recordDeliveredFindings(session, probeSample, "next-event");
    await runHook(host, session, root, env, turns, "probe-read-post", probeRead.post);
  }

  if (host === "claude-code") {
    await runHook(host, session, root, env, turns, "end", { hook_event_name: "SessionEnd", reason: "other" });
  }
}

function parseTimelineAndLogs(logPath: string): {
  slowTurnEnds: number;
  slowHooks: number;
  sections: Record<string, { count: number; totalCpuS: number; maxCpuS: number }>;
} {
  if (!existsSync(logPath)) return { slowTurnEnds: 0, slowHooks: 0, sections: {} };
  const text = readFileSync(logPath, "utf8");
  let slowTurnEnds = 0;
  let slowHooks = 0;
  const sections: Record<string, { count: number; totalCpuS: number; maxCpuS: number }> = {};

  for (const line of text.split(/\r?\n/u)) {
    if (line.includes("turn end of session") && line.includes("waited")) slowTurnEnds += 1;
    if (line.includes("rerail daemon:") && (line.includes("answered after") || line.includes("the hook disconnected before the answer"))) {
      slowHooks += 1;
    }
    const match = /^RERAIL_TIMELINE\s+(\S+)\s+(\S+):\s+([0-9.]+)\s+s CPU/u.exec(line);
    if (match !== null) {
      const key = `${match[1]}:${match[2]}`;
      const cpu = Number(match[3]);
      const entry = sections[key] ?? { count: 0, totalCpuS: 0, maxCpuS: 0 };
      entry.count += 1;
      entry.totalCpuS = round(entry.totalCpuS + cpu, 3);
      entry.maxCpuS = round(Math.max(entry.maxCpuS, cpu), 3);
      sections[key] = entry;
    }
  }
  return { slowTurnEnds, slowHooks, sections };
}

function queryAudits(databasePath: string): ScenarioResult["audits"] {
  if (!existsSync(databasePath)) return { total: 0, completed: 0, failed: 0, interrupted: 0, withViolations: 0 };
  const db = new Database(databasePath, { readonly: true });
  try {
    const rows = db.prepare("SELECT status, violations_json AS violations FROM audits WHERE scope = 'ai-output' OR scope = 'touched-files'").all() as Array<{
      status: string;
      violations: string | null;
    }>;
    let completed = 0;
    let failed = 0;
    let interrupted = 0;
    let withViolations = 0;
    for (const row of rows) {
      if (row.status === "completed") completed += 1;
      else if (row.status === "failed") failed += 1;
      else if (row.status === "interrupted") interrupted += 1;
      if (row.violations !== null && row.violations !== "[]" && row.violations !== "") withViolations += 1;
    }
    return { total: rows.length, completed, failed, interrupted, withViolations };
  } finally {
    db.close();
  }
}

async function runScenario(opts: {
  host: BenchHost;
  sessions: number;
  turns: number;
  turnIntervalMs: number;
  corpus: string;
  packs: readonly string[];
  timeline: boolean;
  keep: boolean;
  launch: ReturnType<typeof verifyBuiltArtifacts>;
}): Promise<ScenarioResult> {
  const root = realpathSync(mkdtempSync(join(tmpdir(), "rhl-")));
  let daemon: DaemonHandle | undefined;
  const failures: string[] = [];

  try {
    const home = join(root, "home");
    const rerailHome = join(root, "rr");
    for (const dir of [home, rerailHome, join(root, "t"), join(root, "transcripts"), join(root, "store")]) {
      mkdirSync(dir, { recursive: true });
    }
    writeFileSync(join(home, ".gitconfig"), "[user]\n\tname = Rerail Bench\n\temail = bench@rerail.invalid\n");
    const syntheticModel = ensureModelPath(root);
    const env: Record<string, string> = {
      ...inheritedEnv(),
      HOME: home,
      USERPROFILE: home,
      TMPDIR: join(root, "t"),
      TEMP: join(root, "t"),
      TMP: join(root, "t"),
      BROWSER: "none",
      GIT_CONFIG_NOSYSTEM: "1",
      GIT_CONFIG_GLOBAL: join(home, ".gitconfig"),
      RERAIL_HOME: rerailHome,
      RERAIL_AUTOSTART: "0",
      RERAIL_DEVICE_SECRET_STORE: "file",
      RERAIL_MODIFY_PATH: "0",
      RERAIL_UPDATE_CHECK: "0",
      RERAIL_CONTENT_STORE_PATH: join(root, "store", "content.sqlite"),
      ...(syntheticModel === undefined ? {} : { RERAIL_MODEL_PATH: syntheticModel }),
      ...(opts.timeline ? { RERAIL_TIMELINE: "sections" } : {}),
    };

    const repo = exportCorpusRepo(root, opts.corpus, opts.sessions, env);
    await setUpRepository(opts.launch, env, repo.main, opts.packs);
    daemon = await startDaemon(opts.launch, env, root, rerailHome, repo.main);
    const hookEnv: Record<string, string> = { ...env, RERAIL_ENGINE_SOCKET: daemon.kernelSocketPath };

    const trackers: SessionTracker[] = repo.worktrees.map((worktree, index) => ({
      index,
      id: randomUUID(),
      worktree,
      inFlight: 0,
      stopsInFlight: 0,
      samples: [],
      expectations: [],
    }));

    const settled = await Promise.allSettled(
      trackers.map(session => runSession(opts.host, session, root, hookEnv, opts.turns, opts.turnIntervalMs)),
    );
    for (const item of settled) {
      if (item.status === "rejected") {
        failures.push(`session error: ${item.reason instanceof Error ? item.reason.message : String(item.reason)}`);
      }
    }

    // Close unused runtimes cleanly before stopping daemon.
    await fetch(`${daemon.origin}${DEV_CLOSE_UNUSED_RUNTIMES_PATH}`, {
      method: "POST",
      headers: { [DAEMON_ACCESS_HEADER]: daemon.accessToken },
    }).catch(() => undefined);

    const logInfo = parseTimelineAndLogs(daemon.logPath);
    const audits = queryAudits(join(rerailHome, "rerail.sqlite"));
    const hookFailuresLog = join(rerailHome, "hook-failures.jsonl");
    if (existsSync(hookFailuresLog)) {
      const lines = readFileSync(hookFailuresLog, "utf8").trim().split(/\r?\n/u).filter(l => l !== "");
      if (lines.length > 0) failures.push(`${lines.length} daemon hook failure(s) logged (first: ${lines[0]!.slice(0, 200)})`);
    }
    await stopDaemon(daemon);
    daemon = undefined;

    // Exclude probe hooks from latency stats (they exist only to drain T4 after the last turn).
    const allMeasured = trackers.flatMap(s => s.samples).filter(s => !s.label.startsWith("probe-"));
    const failedHooks = allMeasured.filter(s => s.status !== 0);
    if (failedHooks.length > 0) {
      failures.push(`${failedHooks.length} hooks failed (first: ${failedHooks[0]!.event} status=${String(failedHooks[0]!.status)} ${failedHooks[0]!.stderr.trim()})`);
    }

    const byEvent: Record<string, Stats> = {};
    const events = [...new Set(allMeasured.map(s => s.event))];
    for (const event of events) {
      byEvent[event] = statsOf(allMeasured.filter(s => s.event === event).map(s => s.ms));
    }

    const allExpectations = trackers.flatMap(s => s.expectations);
    const findings = {
      expected: allExpectations.length,
      atPost: allExpectations.filter(e => e.deliveredAt === "post").length,
      atStop: allExpectations.filter(e => e.deliveredAt === "stop").length,
      atNextEvent: allExpectations.filter(e => e.deliveredAt === "next-event").length,
      later: allExpectations.filter(e => e.deliveredAt === "later").length,
      lost: allExpectations.filter(e => e.deliveredAt === "lost").length,
    };

    return {
      host: opts.host,
      sessions: opts.sessions,
      turns: opts.turns,
      hooks: statsOf(allMeasured.map(s => s.ms)),
      byEvent,
      open0: statsOf(allMeasured.filter(s => s.openBefore === 0).map(s => s.ms)),
      open1Plus: statsOf(allMeasured.filter(s => s.openBefore >= 1).map(s => s.ms)),
      open3Plus: statsOf(allMeasured.filter(s => s.openBefore >= 3).map(s => s.ms)),
      behindStop: statsOf(allMeasured.filter(s => s.stopOpenBefore).map(s => s.ms)),
      failedHooks: failedHooks.length,
      findings,
      audits,
      daemonSlowTurnEnds: logInfo.slowTurnEnds,
      daemonSlowHooks: logInfo.slowHooks,
      timelineSections: logInfo.sections,
      failures,
    };
  } finally {
    if (daemon !== undefined) await stopDaemon(daemon);
    if (opts.keep) {
      console.log(`kept temp dir: ${root}`);
    } else {
      rmSync(root, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 });
    }
  }
}

function formatStats(s: Stats): string {
  return s.count === 0 ? "n=0" : `n=${s.count} p50=${s.p50}ms p95=${s.p95}ms max=${s.max}ms`;
}

function printScenario(r: ScenarioResult): void {
  console.log(`\n=== ${r.host} | sessions=${r.sessions} | turns=${r.turns} ===`);
  console.log(`  all hooks:    ${formatStats(r.hooks)}`);
  for (const [event, stats] of Object.entries(r.byEvent)) {
    console.log(`  ${event.padEnd(18)} ${formatStats(stats)}`);
  }
  console.log(`  openBefore=0: ${formatStats(r.open0)}`);
  console.log(`  openBefore>=3:${formatStats(r.open3Plus)}`);
  console.log(`  behindStop:   ${formatStats(r.behindStop)}`);
  console.log(
    `  findings:     expected=${r.findings.expected} post=${r.findings.atPost} stop=${r.findings.atStop} next=${r.findings.atNextEvent} later=${r.findings.later} lost=${r.findings.lost}`,
  );
  console.log(
    `  audits:       total=${r.audits.total} completed=${r.audits.completed} failed=${r.audits.failed} interrupted=${r.audits.interrupted} withViolations=${r.audits.withViolations}`,
  );
  console.log(`  daemon logs:  slowTurnEnds=${r.daemonSlowTurnEnds} slowHooks=${r.daemonSlowHooks}`);
  const sections = Object.entries(r.timelineSections);
  if (sections.length > 0) {
    console.log("  RERAIL_TIMELINE:");
    for (const [name, info] of sections.sort((a, b) => b[1].totalCpuS - a[1].totalCpuS).slice(0, 10)) {
      console.log(`    ${name.padEnd(28)} count=${info.count} totalCpu=${info.totalCpuS}s maxCpu=${info.maxCpuS}s`);
    }
  }
  if (r.failures.length > 0) {
    for (const failure of r.failures) console.log(`  FAILURE: ${failure}`);
  }
}

function evaluateTargets(results: readonly ScenarioResult[]): { ok: boolean; lines: string[] } {
  const lines: string[] = [];
  let ok = true;

  const s8Claude = results.find(r => r.host === "claude-code" && r.sessions === 8);
  const s8Codex = results.find(r => r.host === "codex" && r.sessions === 8);
  const s1Claude = results.find(r => r.host === "claude-code" && r.sessions === 1);

  if (s8Claude !== undefined) {
    const stop = s8Claude.byEvent.Stop ?? { count: 0, p50: 0, p95: 0, max: 0 };
    const t1Ok = stop.count > 0 && stop.p95 <= 150 && stop.max <= 500;
    ok &&= t1Ok;
    lines.push(`T1 (claude-code 8s Stop <=150ms p95, <=500ms max): p95=${stop.p95}ms max=${stop.max}ms [${t1Ok ? "PASS" : "FAIL"}]`);
    const t2Ok = s8Claude.open3Plus.count > 0 && s8Claude.open3Plus.p95 <= 200;
    ok &&= t2Ok;
    lines.push(`T2 (claude-code 8s open>=3 <=200ms p95): p95=${s8Claude.open3Plus.p95}ms n=${s8Claude.open3Plus.count} [${t2Ok ? "PASS" : "FAIL"}]`);
  }
  if (s8Codex !== undefined) {
    const stop = s8Codex.byEvent.Stop ?? { count: 0, p50: 0, p95: 0, max: 0 };
    const t1CodexOk = stop.count > 0 && stop.p95 <= 150 && stop.max <= 500;
    ok &&= t1CodexOk;
    lines.push(`T1 (codex 8s Stop <=150ms p95, <=500ms max): p95=${stop.p95}ms max=${stop.max}ms [${t1CodexOk ? "PASS" : "FAIL"}]`);
    const t2CodexOk = s8Codex.open3Plus.count > 0 && s8Codex.open3Plus.p95 <= 200;
    ok &&= t2CodexOk;
    lines.push(`T2 (codex 8s open>=3 <=200ms p95): p95=${s8Codex.open3Plus.p95}ms n=${s8Codex.open3Plus.count} [${t2CodexOk ? "PASS" : "FAIL"}]`);
  }
  if (s1Claude !== undefined) {
    const t3Ok = s1Claude.hooks.count > 0 && s1Claude.hooks.p95 <= 80;
    ok &&= t3Ok;
    lines.push(`T3 (claude-code 1s all hooks <=80ms p95): p95=${s1Claude.hooks.p95}ms [${t3Ok ? "PASS" : "FAIL"}]`);
  }
  for (const r of results) {
    const t4Ok = r.findings.lost === 0 && r.findings.later === 0 && r.failedHooks === 0 && r.failures.length === 0;
    ok &&= t4Ok;
    lines.push(`T4 (${r.host} ${r.sessions}s findings): lost=${r.findings.lost} later=${r.findings.later} failedHooks=${r.failedHooks} [${t4Ok ? "PASS" : "FAIL"}]`);
  }
  return { ok, lines };
}

async function main(): Promise<void> {
  process.on("SIGINT", () => {
    for (const d of [...liveDaemons]) killDaemonNow(d);
    process.exit(130);
  });
  process.on("SIGTERM", () => {
    for (const d of [...liveDaemons]) killDaemonNow(d);
    process.exit(143);
  });

  const { values } = parseArgs({
    options: {
      sessions: { type: "string", default: "1,4,8" },
      hosts: { type: "string", default: "claude-code,codex" },
      turns: { type: "string", default: "4" },
      "turn-interval-ms": { type: "string", default: "2500" },
      packs: { type: "string", default: "complexity,javascript,typescript" },
      corpus: { type: "string", default: "rerail-repository" },
      timeline: { type: "boolean", default: false },
      "assert-targets": { type: "boolean", default: false },
      json: { type: "string" },
      keep: { type: "boolean", default: false },
    },
  });

  const sessionCounts = values.sessions.split(",").map(s => Number(s.trim())).filter(n => Number.isInteger(n) && n > 0);
  const hosts = values.hosts.split(",").map(s => s.trim()).filter((h): h is BenchHost => h === "claude-code" || h === "codex");
  const turns = Number(values.turns);
  const turnIntervalMs = Number(values["turn-interval-ms"]);
  const packs = values.packs.split(",").map(s => s.trim()).filter(s => s !== "");
  const launch = verifyBuiltArtifacts();

  console.log(`hook-latency harness: platform=${process.platform} launch=${launch.via} corpus=${values.corpus} packs=${packs.join(",")} turns=${turns} interval=${turnIntervalMs}ms`);

  const results: ScenarioResult[] = [];
  for (const host of hosts) {
    for (const sessions of sessionCounts) {
      const result = await runScenario({
        host,
        sessions,
        turns,
        turnIntervalMs,
        corpus: values.corpus,
        packs,
        timeline: values.timeline,
        keep: values.keep,
        launch,
      });
      results.push(result);
      printScenario(result);
    }
  }

  const verdict = evaluateTargets(results);
  console.log("\n=== Target Summary ===");
  for (const line of verdict.lines) console.log(`  ${line}`);

  if (values.json !== undefined) {
    writeFileSync(values.json, `${JSON.stringify({ platform: process.platform, corpus: values.corpus, packs, results }, null, 2)}\n`);
  }
  if (values["assert-targets"] && !verdict.ok) {
    process.exitCode = 1;
  }
}

await main();
