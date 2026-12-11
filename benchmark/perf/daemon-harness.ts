// Shared daemon-slice harness used by `worktrees.ts` (worktree-count scaling) and `realistic.ts` (real-size multi-repo
// concurrency, short-lived subagents with worktree removal, rapid same-file edits, and competing CPU load).

import { type ChildProcess, execFile, spawn, spawnSync } from "node:child_process";
import { once } from "node:events";
import { closeSync, existsSync, mkdirSync, openSync, readdirSync, readFileSync, statSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath, pathToFileURL } from "node:url";
import { promisify } from "node:util";

import { z } from "zod";

import { DAEMON_ACCESS_HEADER } from "../../src/runtime/index.js";
import type { Unit } from "./record.js";
import { covers, type Edit, editChecks, query } from "./verdicts.js";

export const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..");
export const HOOK = join(ROOT, "dist", "hosts", "claude", "claude-hook.js");

export const HEALTH_EVERY_MS = 100;
export const RSS_EVERY_MS = 200;
export const DAEMON_START_TIMEOUT_MS = 90_000;
export const DAEMON_STOP_TIMEOUT_MS = 10_000;
export const HOOK_TIMEOUT_MS = 120_000;
/** No new audit or event for this long: the store is quiet. */
export const QUIET_MS = 1_000;

export const UNITS: Record<string, Unit> = {
  "attach-p50": "ms",
  "attach-p95": "ms",
  "attach-max": "ms",
  "verdict-p50": "ms",
  "verdict-p95": "ms",
  "verdicts-missing": "count",
  "verdicts-coverage-gap": "count",
  "verdicts-interrupted": "count",
  "verdicts-over-hook-budget": "count",
  "hook-wall-p95": "ms",
  "rss-idle": "mb",
  "rss-steady": "mb",
  "rss-peak": "mb",
  "rss-after-close": "mb",
  "rss-per-worktree": "mb",
  "healthz-p95": "ms",
  "store-bytes": "bytes",
};

const run = promisify(execFile);

/** This process's environment less the variables that steer Rerail, a harness or a Claude Code session around it. */
export function inheritedEnv(): Record<string, string> {
  const env: Record<string, string> = {};
  for (const [key, value] of Object.entries(process.env)) {
    if (value !== undefined && !key.startsWith("RERAIL_") && !key.startsWith("SHIPBAR_") && !key.startsWith("CLAUDE_")) env[key] = value;
  }
  return env;
}

// ---------------------------------------------------------------- the build

/** How the daemon and the set-up run: from dist/ when it is newer than the sources, else from them through tsx. */
export interface Launch {
  via: "dist" | "tsx";
  /** node's arguments before the entry point's. */
  node: string[];
  daemonEntry: string;
  engineModule: string;
  runtimeModule: string;
}

function newestSource(dir: string): number {
  let newest = 0;
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const path = join(dir, entry.name);
    newest = Math.max(newest, entry.isDirectory() ? newestSource(path) : statSync(path).mtimeMs);
  }
  return newest;
}

export function chooseLaunch(): { launch: Launch; notes: string[] } {
  const sources = newestSource(join(ROOT, "src"));
  const builtEntry = join(ROOT, "dist", "cli", "daemon-entry.js");
  const fresh = existsSync(builtEntry) && statSync(builtEntry).mtimeMs >= sources;
  if (!existsSync(HOOK)) throw new Error(`${relative(ROOT, HOOK)} is missing: npm run build:ts && npm run build:claude`);
  const notes = [
    fresh
      ? "daemon: dist/cli/daemon-entry.js (built after every source)"
      : `daemon: src/cli/daemon-entry.ts through tsx (dist/cli/daemon-entry.js ${existsSync(builtEntry) ? "is older than src/" : "is missing"})`,
  ];
  if (statSync(HOOK).mtimeMs < sources) {
    notes.push(`hook: ${relative(ROOT, HOOK)} is older than src/; rebuild it (npm run build:claude) to measure the sources`);
  }
  const launch: Launch = fresh
    ? {
        via: "dist",
        node: [],
        daemonEntry: builtEntry,
        engineModule: join(ROOT, "dist", "engine", "index.js"),
        runtimeModule: join(ROOT, "dist", "runtime", "index.js"),
      }
    : {
        via: "tsx",
        node: ["--import", "tsx"],
        daemonEntry: join(ROOT, "src", "cli", "daemon-entry.ts"),
        engineModule: join(ROOT, "src", "engine", "index.ts"),
        runtimeModule: join(ROOT, "src", "runtime", "index.ts"),
      };
  return { launch, notes };
}

// ---------------------------------------------------------------- git & setup

export function git(cwd: string, env: Record<string, string>, ...args: string[]): void {
  const result = spawnSync("git", ["-c", "commit.gpgsign=false", ...args], { cwd, env, encoding: "utf8" });
  if (result.status !== 0) throw new Error(`git ${args.join(" ")}: ${result.stderr.trim()}`);
}

/** Async git command for mid-run operations (such as worktree removal) that must not block the event loop. */
export async function gitAsync(cwd: string, env: Record<string, string>, ...args: string[]): Promise<void> {
  try {
    await run("git", ["-c", "commit.gpgsign=false", ...args], { cwd, env, encoding: "utf8" });
  } catch (error) {
    const stderr = typeof (error as { stderr?: unknown }).stderr === "string" ? (error as { stderr: string }).stderr.trim() : "";
    throw new Error(`git ${args.join(" ")}: ${stderr || (error instanceof Error ? error.message : String(error))}`, { cause: error });
  }
}

export interface RepositorySetup {
  main: string;
  packs: string[];
}

/**
 * Installs every pack listed across `repos` into the private Rerail home, records each repository's main checkout,
 * enables its packs, and marks it started — exactly as `rerail start` records a person's set-up.
 */
const SETUP = `
import { existsSync, mkdirSync, readFileSync, symlinkSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
const engine = await import(process.env.PERF_ENGINE);
const runtime = await import(process.env.PERF_RUNTIME);
const repos = JSON.parse(process.env.PERF_REPOS);
const root = process.env.PERF_ROOT;
const prefix = engine.installedPacksPrefix(engine.defaultRerailHome());
const dependencies = {};
const allPacks = [...new Set(repos.flatMap((r) => r.packs))];
for (const pack of allPacks) {
  const packFolder = join(root, "packs", pack);
  const packageName = engine.rulePackPackageName(pack);
  const installed = join(prefix, "node_modules", packageName);
  mkdirSync(dirname(installed), { recursive: true });
  if (!existsSync(installed)) symlinkSync(packFolder, installed, process.platform === "win32" ? "junction" : "dir");
  const { version } = JSON.parse(readFileSync(join(packFolder, "package.json"), "utf8"));
  dependencies[packageName] = version;
}
mkdirSync(prefix, { recursive: true });
writeFileSync(join(prefix, "package.json"), JSON.stringify({ dependencies }, null, 2) + "\\n");
const database = engine.openRerailDatabase(engine.defaultRerailDatabasePath());
try {
  for (const repo of repos) {
    const { repositoryKey } = engine.recordCheckout(database, repo.main, "person");
    engine.setUpRepository(database, repositoryKey, { packs: repo.packs.map((packId) => ({ packId, folder: "" })) });
    runtime.setRepositoryStarted(database, repositoryKey, true);
  }
} finally {
  database.$client.close();
}
`;

export async function setUpRepositories(launch: Launch, env: Record<string, string>, repos: readonly RepositorySetup[]): Promise<void> {
  if (repos.length === 0) throw new Error("setUpRepositories: at least one repository is required");
  await run(process.execPath, [...launch.node, "--input-type=module", "-e", SETUP], {
    cwd: repos[0]!.main,
    env: {
      ...env,
      PERF_ENGINE: pathToFileURL(launch.engineModule).href,
      PERF_RUNTIME: pathToFileURL(launch.runtimeModule).href,
      PERF_ROOT: ROOT,
      PERF_REPOS: JSON.stringify(repos),
    },
  });
}

// ---------------------------------------------------------------- the daemon

export interface Daemon {
  child: ChildProcess;
  pid: number;
  origin: string;
  accessToken: string;
  kernelSocketPath: string;
  stateFile: string;
  /** Set once the process exits. */
  exited: string | null;
}

/** Every daemon started and not yet stopped: killNow ends them on any way out of this process, so none outlives it. */
export const liveDaemons = new Set<Daemon>();

/** Every background CPU-load worker started and not yet stopped: killed synchronously on any exit. */
export const liveBurners = new Set<ChildProcess>();

/** The pid daemon.json names. */
const DaemonStatePid = z.object({ pid: z.number().optional() });

function killGroup(pid: number, signal: NodeJS.Signals): void {
  try {
    process.kill(-pid, signal);
  } catch {
    // Gone already.
  }
}

/** End the daemon tree. On Unix also check for a daemon relaunched at its memory ceiling. */
export function killNow(daemon: Daemon): void {
  liveDaemons.delete(daemon);
  if (process.platform === "win32") {
    if (daemon.child.exitCode === null && daemon.child.signalCode === null) {
      const result = spawnSync("taskkill.exe", ["/PID", String(daemon.pid), "/T", "/F"], { timeout: 5_000, windowsHide: true });
      if (result.status !== 0) daemon.child.kill();
    }
    return;
  }
  killGroup(daemon.pid, "SIGKILL");
  try {
    const recorded = DaemonStatePid.parse(JSON.parse(readFileSync(daemon.stateFile, "utf8"))).pid;
    // A daemon its memory ceiling relaunched runs in a process group of its own.
    if (recorded !== undefined && recorded !== daemon.pid) killGroup(recorded, "SIGKILL");
  } catch {
    // No state, or none naming a pid: nothing else to stop.
  }
}

/** Ends every live daemon and background CPU burner before the harness exits. */
export function killAllChildren(): void {
  for (const daemon of [...liveDaemons]) killNow(daemon);
  for (const burner of [...liveBurners]) {
    try {
      burner.kill("SIGKILL");
    } catch {
      // Gone already.
    }
    liveBurners.delete(burner);
  }
}

async function stopWindowsDaemon(daemon: Daemon, env: Record<string, string>): Promise<void> {
  try {
    if (existsSync(daemon.stateFile)) {
      await run(process.execPath, [join(ROOT, "dist", "cli", "cli.js"), "daemon", "stop"], {
        env: { ...env, RERAIL_HOME: dirname(daemon.stateFile) },
        timeout: 30_000,
        windowsHide: true,
      });
    }
  } finally {
    killNow(daemon);
    if (daemon.child.exitCode === null && daemon.child.signalCode === null) {
      await once(daemon.child, "exit", { signal: AbortSignal.timeout(DAEMON_STOP_TIMEOUT_MS) });
    }
  }
}

/** Ask the daemon to shut down cleanly, then end the process tree if it is still running. */
export async function stopDaemon(daemon: Daemon, env = inheritedEnv()): Promise<void> {
  if (process.platform === "win32") return stopWindowsDaemon(daemon, env);
  if (daemon.child.exitCode === null && daemon.child.signalCode === null) {
    const exited = once(daemon.child, "exit");
    killGroup(daemon.pid, "SIGTERM");
    const timer = setTimeout(() => killGroup(daemon.pid, "SIGKILL"), DAEMON_STOP_TIMEOUT_MS);
    await exited;
    clearTimeout(timer);
  }
  killNow(daemon);
}

/**
 * Stops a daemon recorded in `rerailHome/daemon.json` that another process (such as a cold-start hook) launched: asks
 * the CLI to stop it cleanly, then falls back to killing its process tree on Windows (`taskkill /T /F`) or its pid on
 * Unix (never a negative pid on Windows).
 */
export async function stopRecordedDaemon(rerailHome: string, env = inheritedEnv()): Promise<void> {
  const stateFile = join(rerailHome, "daemon.json");
  let recordedPid: number | undefined;
  try {
    recordedPid = DaemonStatePid.parse(JSON.parse(readFileSync(stateFile, "utf8"))).pid;
  } catch {
    // No state file yet, or unreadable.
  }
  try {
    if (existsSync(stateFile)) {
      await run(process.execPath, [join(ROOT, "dist", "cli", "cli.js"), "daemon", "stop"], {
        env: { ...env, RERAIL_HOME: rerailHome },
        timeout: 30_000,
        windowsHide: true,
      });
    }
  } catch {
    // Fall through to process-tree cleanup below.
  }
  if (recordedPid === undefined || recordedPid <= 0) return;
  if (process.platform === "win32") {
    spawnSync("taskkill.exe", ["/PID", String(recordedPid), "/T", "/F"], { timeout: 5_000, windowsHide: true });
    return;
  }
  try {
    process.kill(recordedPid, "SIGTERM");
  } catch {
    return;
  }
  const deadline = Date.now() + 3_000;
  while (Date.now() < deadline) {
    try {
      process.kill(recordedPid, 0);
    } catch {
      return;
    }
    await delay(50);
  }
  try {
    process.kill(recordedPid, "SIGKILL");
  } catch {
    // Already exited.
  }
}

/**
 * The daemon as its own process group, once its state file is written, it answers the authenticated /healthz, and it
 * has read the installed packs' rule files (daemon.log says `rule packs: ...`): a session opened while it still reads
 * them can go on with no rule at all. A start that fails stops what it started.
 */
export async function startDaemon(
  launch: Launch,
  env: Record<string, string>,
  root: string,
  rerailHome: string,
  cwd: string,
): Promise<Daemon> {
  const stateFile = join(rerailHome, "daemon.json");
  const logPath = join(root, "daemon.log");
  const log = openSync(logPath, "a");
  const child = spawn(process.execPath, [...launch.node, launch.daemonEntry, "--dev", "--port", "0", "--state-file", stateFile], {
    cwd,
    env,
    detached: process.platform !== "win32",
    windowsHide: true,
    stdio: ["ignore", log, log],
  });
  closeSync(log);
  const daemon: Daemon = { child, pid: child.pid!, origin: "", accessToken: "", kernelSocketPath: "", stateFile, exited: null };
  liveDaemons.add(daemon);
  child.once("exit", (code, signal) => {
    daemon.exited = signal ?? `exit ${String(code)}`;
  });
  try {
    const deadline = Date.now() + DAEMON_START_TIMEOUT_MS;
    while (Date.now() < deadline) {
      if (daemon.exited !== null) throw new Error(`the daemon stopped before answering (${daemon.exited}); see ${logPath}`);
      if (daemon.origin === "" && existsSync(stateFile)) {
        const state = JSON.parse(readFileSync(stateFile, "utf8")) as { url: string; accessToken: string; kernelSocketPath: string; pid: number };
        const healthResp = await fetch(`${new URL(state.url).origin}/healthz`, { headers: { [DAEMON_ACCESS_HEADER]: state.accessToken } }).catch(
          () => undefined,
        );
        if (healthResp?.ok === true) {
          if (state.pid !== daemon.pid) throw new Error(`daemon.json names pid ${state.pid}, not the started daemon's ${daemon.pid}`);
          Object.assign(daemon, { origin: new URL(state.url).origin, accessToken: state.accessToken, kernelSocketPath: state.kernelSocketPath });
        }
      }
      if (daemon.origin !== "") {
        const text = readFileSync(logPath, "utf8");
        if (text.includes("could not read the installed rule packs")) throw new Error(`the daemon could not read its rule packs; see ${logPath}`);
        if (/ rule packs: /.test(text)) return daemon;
      }
      await delay(HEALTH_EVERY_MS);
    }
    throw new Error(`the daemon did not answer /healthz and read its rule packs within ${DAEMON_START_TIMEOUT_MS} ms; see ${logPath}`);
  } catch (error) {
    await stopDaemon(daemon);
    throw error;
  }
}

// ---------------------------------------------------------------- background CPU load

const CPU_BURNER_SCRIPT = "let x = 1; while (true) { x = (Math.imul(x, 1664525) + 1013904223) >>> 0; }";

/**
 * Starts `count` deterministic pure-CPU Node worker processes that simulate competing agent builds/tests on the host
 * without allocating memory or touching disk. Every worker is tracked in `liveBurners` and killed on `stop()` or exit.
 */
export function startCpuBurners(count: number): { stop: () => Promise<void> } {
  const workers: ChildProcess[] = [];
  for (let i = 0; i < count; i += 1) {
    const child = spawn(process.execPath, ["-e", CPU_BURNER_SCRIPT], { stdio: "ignore" });
    liveBurners.add(child);
    child.once("exit", () => liveBurners.delete(child));
    workers.push(child);
  }
  return {
    stop: async () => {
      await Promise.all(
        workers.map(async (worker) => {
          if (worker.exitCode === null && worker.signalCode === null) {
            const exited = once(worker, "exit").catch(() => undefined);
            try {
              worker.kill("SIGKILL");
            } catch {
              // Gone already.
            }
            await exited;
          }
          liveBurners.delete(worker);
        }),
      );
    },
  };
}

// ---------------------------------------------------------------- sampling & store

/**
 * The resident memory in MB of the process and every process below it: the daemon runs rules in child processes
 * (`.rerail` children, under a memory budget of their own), so the daemon's own RSS leaves most of a worktree's cost out.
 * From `ps` (on Linux its rss is /proc's VmRSS); null once the process is gone.
 */
export async function rssMb(pid: number): Promise<number | null> {
  let stdout: string;
  try {
    ({ stdout } = await run("ps", ["-A", "-o", "pid=,ppid=,rss="]));
  } catch {
    return null;
  }
  const rows = stdout
    .trim()
    .split("\n")
    .map((line) => line.trim().split(/\s+/).map(Number) as [number, number, number]);
  if (!rows.some(([p]) => p === pid)) return null;
  const tree = new Set([pid]);
  for (let grew = true; grew; ) {
    grew = false;
    for (const [p, parent] of rows) {
      if (tree.has(parent) && !tree.has(p)) {
        tree.add(p);
        grew = true;
      }
    }
  }
  return rows.reduce((kb, [p, , rss]) => (tree.has(p) ? kb + rss : kb), 0) / 1024;
}

/** Nearest-rank percentile. */
export function percentile(values: readonly number[], p: number): number {
  if (values.length === 0) throw new Error("percentile of no values");
  const sorted = [...values].sort((a, b) => a - b);
  return sorted[Math.min(sorted.length - 1, Math.max(0, Math.ceil((p / 100) * sorted.length) - 1))]!;
}

export const round = (value: number, places = 1): number => Math.round(value * 10 ** places) / 10 ** places;

/** The daemon's resident memory: the median of five samples taken a sample interval apart. */
export async function settledRss(pid: number): Promise<number> {
  const samples: number[] = [];
  for (let i = 0; i < 5; i += 1) {
    if (i > 0) await delay(RSS_EVERY_MS);
    const mb = await rssMb(pid);
    if (mb === null) throw new Error(`the daemon (pid ${pid}) is gone`);
    samples.push(mb);
  }
  return percentile(samples, 50);
}

/** The pid /healthz names. */
const HealthPid = z.object({ pid: z.number() });

/** The authenticated /healthz: its latency and the pid it names. */
export async function health(daemon: Daemon): Promise<{ ms: number; pid: number }> {
  const started = performance.now();
  const response = await fetch(`${daemon.origin}/healthz`, { headers: { [DAEMON_ACCESS_HEADER]: daemon.accessToken } });
  if (!response.ok) throw new Error(`/healthz answered ${response.status}`);
  const { pid } = HealthPid.parse(await response.json());
  return { ms: performance.now() - started, pid };
}

/** Runs `sample` every `everyMs` until stopped; each run starts a whole interval after the last one's start, never overlapping. */
export function every(everyMs: number, sample: () => Promise<void>): { stop: () => Promise<void> } {
  let running = true;
  const loop = (async () => {
    while (running) {
      const started = performance.now();
      await sample();
      await delay(Math.max(0, everyMs - (performance.now() - started)));
    }
  })();
  return {
    stop: async () => {
      running = false;
      await loop;
    },
  };
}

// ---------------------------------------------------------------- hooks

export interface Hook {
  event: string;
  start: number;
  end: number;
  ms: number;
  status: number | null;
  stdout: string;
  stderr: string;
}

export interface Session {
  index: number;
  id: string;
  worktree: string;
  hooks: Hook[];
  edits: Edit[];
}

async function text(stream: NodeJS.ReadableStream): Promise<string> {
  let out = "";
  for await (const chunk of stream) out += String(chunk);
  return out;
}

/** At most `size` hook processes at once: the rest wait their turn, first come first served. */
export class Slots {
  #free: number;
  readonly #waiting: (() => void)[] = [];

  constructor(size: number) {
    this.#free = size;
  }

  async run<T>(work: () => Promise<T>): Promise<T> {
    if (this.#free > 0) this.#free -= 1;
    else {
      const { promise, resolve } = Promise.withResolvers<void>();
      this.#waiting.push(resolve);
      await promise;
    }
    try {
      return await work();
    } finally {
      const next = this.#waiting.shift();
      if (next === undefined) this.#free += 1;
      else next();
    }
  }
}

/** What every hook of a repetition runs with. */
export interface HookContext {
  env: Record<string, string>;
  root: string;
  slots: Slots;
}

/**
 * One Claude Code hook event in its own process, as Claude Code runs it: the event's JSON on stdin. Its times start
 * once it has a slot, as Claude Code would have started it then.
 */
export async function hook(session: Session, context: HookContext, input: Record<string, unknown>): Promise<Hook> {
  const payload = {
    session_id: session.id,
    transcript_path: join(context.root, "transcripts", `${session.id}.jsonl`),
    cwd: session.worktree,
    permission_mode: "default",
    ...input,
  };
  const result = await context.slots.run(async (): Promise<Hook> => {
    const start = Date.now();
    const t0 = performance.now();
    const child = spawn(process.execPath, [HOOK], {
      cwd: session.worktree,
      env: { ...context.env, CLAUDE_PROJECT_DIR: session.worktree, CLAUDE_PLUGIN_ROOT: ROOT },
      stdio: ["pipe", "pipe", "pipe"],
      timeout: HOOK_TIMEOUT_MS,
    });
    child.stdin.end(JSON.stringify(payload));
    const [stdout, stderr, [code]] = await Promise.all([text(child.stdout), text(child.stderr), once(child, "close") as Promise<[number | null]>]);
    return { event: String(input.hook_event_name), start, end: Date.now(), ms: performance.now() - t0, status: code, stdout, stderr };
  });
  session.hooks.push(result);
  return result;
}

// ---------------------------------------------------------------- store polling

function storeMark(databasePath: string): string {
  const [audits] = query<{ n: number; f: number | null }>(databasePath, "SELECT count(*) AS n, max(coalesce(finished_at, 0)) AS f FROM audits");
  const [events] = query<{ s: number | null }>(databasePath, "SELECT max(sequence) AS s FROM events");
  return `${audits?.n}:${audits?.f}:${events?.s}`;
}

/** Until nothing new reaches the store for QUIET_MS (at most a minute). */
export async function quiet(databasePath: string, maxMs = 60_000): Promise<void> {
  const deadline = Date.now() + maxMs;
  let last = storeMark(databasePath);
  let since = Date.now();
  while (Date.now() < deadline && Date.now() - since < QUIET_MS) {
    await delay(100);
    const mark = storeMark(databasePath);
    if (mark !== last) {
      last = mark;
      since = Date.now();
    }
  }
}

/** Until every edit has a finished check begun after its PreToolUse, or `timeoutMs` passed; then until the store is quiet. */
export async function awaitChecks(
  databasePath: string,
  edits: readonly Edit[],
  since: number,
  timeoutMs: number,
  quietMs = 60_000,
): Promise<void> {
  const deadline = Date.now() + timeoutMs;
  while (Date.now() < deadline) {
    const checks = editChecks(databasePath, since);
    if (edits.every((e) => checks.some((c) => c.finished !== null && c.status !== "superseded" && c.started >= e.preStart && covers(c, e)))) break;
    await delay(250);
  }
  await quiet(databasePath, quietMs);
}

export function storeBytes(rerailHome: string): number {
  return ["rerail.sqlite", "rerail.sqlite-wal"].reduce(
    (sum, name) => sum + (existsSync(join(rerailHome, name)) ? statSync(join(rerailHome, name)).size : 0),
    0,
  );
}
