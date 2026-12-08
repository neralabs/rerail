#!/usr/bin/env node
// The daemon's performance (the daemon slice): one daemon process serving many worktrees of one repository while
// several Claude Code sessions send it hook events at once. One suite, worktrees, appends rerail-perf/v1 records
// (record.ts) to <out>/records.jsonl, per worktree count N under the workload n<N>-k<K>, K the sessions it ran:
// max(--sessions, N), so --sessions is the least number of sessions and every worktree gets at least one (the daemon
// watches and indexes only the worktrees live sessions registered).
//
//   Each repetition starts from nothing: a private Rerail home, a fresh git repository of the nine-file CPython fixture
//   with N linked worktrees (`git worktree add`, one object store), the Python pack added and the repository started
//   as a person's set-up records it, and the daemon (`daemon-entry --dev --port 0`) as its own process. K sessions,
//   dealt round-robin over the worktrees, each replay a Claude Code hook sequence through the built hook
//   (dist/hosts/claude/claude-hook.js, one process per event, RERAIL_ENGINE_SOCKET naming the daemon): SessionStart,
//   a prompt, --edits Write and Edit calls (PreToolUse, the file written, PostToolUse) on the session's own files in
//   its worktree, every third one an eval() the pack steers on, and Stop. Events are ordered within a session and
//   concurrent across sessions, at most --hooks-at-once (16) hook processes at a time: a hook past that waits for a
//   slot, and its times start once it has one. Once every edit's check finished the sessions end (SessionEnd), the
//   daemon is asked to close the runtimes no session uses (its dev-only DEV_CLOSE_UNUSED_RUNTIMES_PATH), and the store
//   is measured.
//
//   attach-p50, -p95, -max  per worktree: from its first SessionStart to the first finished check of any
//                           of its edits (or that edit's PostToolUse answer, if later): its rules opened and ran
//   verdict-p50, -p95       per edit: from its PostToolUse to its verdict, the later of its edit check's finish and the
//                           PostToolUse answer (scripts/ship/waits.ts editVerdicts: a delayed or unmatched check counts)
//   verdicts-missing        edits with no completed check (none finished, or it failed or was interrupted; a check
//                           the daemon superseded hands over to the next one), or whose PostToolUse failed; any fails
//                           the run
//   hook-wall-p95           every hook process's own wall time
//   rss-idle                the resident memory of the daemon and its child processes (which run the rules) once it
//                           answers, before any session
//   rss-steady              once every edit is checked, every session still open
//   rss-peak                the most sampled (every 200 ms) from the start to the end of the repetition
//   rss-after-close         once every session ended and the daemon closed its unused runtimes
//   rss-per-worktree        (rss-steady - rss-idle) / N
//   healthz-p95             the authenticated /healthz, asked every 100 ms while the sessions run
//   store-bytes             the store (rerail.sqlite) and its WAL after the run
//
//   node --import tsx benchmark/perf/worktrees.ts --out <dir> [--worktrees 1,10,50] [--sessions 4] [--edits 20]
//       [--repeats 3] [--hooks-at-once 16] [--keep]
//
// It runs the daemon from dist/ when dist/cli/daemon-entry.js is newer than every file under src/, else from the
// sources through tsx, and says which; the hook always runs built (npm run build:ts, npm run build:claude), and is
// reported stale when older than src/. Sessions start once the daemon has read its packs' rule files. The records'
// findings hash the (rule, worktree-relative path, line) findings the store records for the sessions' edits, each
// session's folder written perf/s* (each repetition's listing in <out>/findings/): the same for every session, in every
// repetition and for every N, or the run fails. A run also fails when the daemon's process changes under it (its memory
// ceiling restarted it, src/daemon/memory-ceiling.ts).
// The exit status is 1 when any worktree count failed; the records of the others are still written. --keep leaves each
// repetition's folder (its homes, store, repository and daemon.log) in place, its daemon stopped, and names it.
// RERAIL_PERF_MACHINE_CLASS names the machine's series (record.ts machineOf).

import { type ChildProcess, execFile, spawn, spawnSync } from "node:child_process";
import { once } from "node:events";
import { closeSync, existsSync, mkdirSync, mkdtempSync, openSync, readdirSync, readFileSync, realpathSync, rmSync, statSync, writeFileSync } from "node:fs";
import { loadavg } from "node:os";
import { dirname, isAbsolute, join, relative, resolve } from "node:path";
import { DatabaseSync } from "node:sqlite";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath, pathToFileURL } from "node:url";
import { parseArgs, promisify } from "node:util";
import { zstdDecompressSync } from "node:zlib";

import { z } from "zod";

import { openPlatform } from "../../scripts/ship/platform.js";
import { DEV_CLOSE_UNUSED_RUNTIMES_PATH } from "../../src/daemon/index.js";
import { DAEMON_ACCESS_HEADER } from "../../src/runtime/index.js";
import { appendRecords, type Context, findingsHash, machineOf, type PerfRecord, record, refSubject, type Unit } from "./record.js";

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..");
const FIXTURE = join(ROOT, "native/src/code_rule_dsl/facts/vtab/golden/corpus.json.zst");
const HOOK = join(ROOT, "dist", "hosts", "claude", "claude-hook.js");
const SUITE = "worktrees";
const PACK = "python";

const HEALTH_EVERY_MS = 100;
const RSS_EVERY_MS = 200;
const DAEMON_START_TIMEOUT_MS = 90_000;
const DAEMON_STOP_TIMEOUT_MS = 10_000;
const HOOK_TIMEOUT_MS = 120_000;
/**
 * How long every edit's check is waited for once the sessions stopped; one unfinished then never arrives (SessionEnd
 * interrupts it). Cold checks of many worktrees at once take minutes.
 */
const CHECKS_TIMEOUT_MS = 900_000;
/** No new audit or event for this long: the store is quiet. */
const QUIET_MS = 1_000;

const run = promisify(execFile);

interface Options {
  out: string;
  worktrees: number[];
  sessions: number;
  edits: number;
  repeats: number;
  keep: boolean;
  hooksAtOnce: number;
}

function options(): Options {
  const { values } = parseArgs({
    options: {
      out: { type: "string" },
      worktrees: { type: "string", default: "1,10,50" },
      sessions: { type: "string", default: "4" },
      edits: { type: "string", default: "20" },
      repeats: { type: "string", default: "3" },
      "hooks-at-once": { type: "string", default: "16" },
      keep: { type: "boolean", default: false },
    },
  });
  if (values.out === undefined) throw new Error("--out is required");
  const count = (name: string, text: string): number => {
    const n = Number(text);
    if (!Number.isInteger(n) || n < 1) throw new Error(`--${name} ${text}: a whole number of at least 1`);
    return n;
  };
  return {
    out: resolve(values.out),
    worktrees: values.worktrees.split(",").map((n) => count("worktrees", n.trim())),
    sessions: count("sessions", values.sessions),
    edits: count("edits", values.edits),
    repeats: count("repeats", values.repeats),
    hooksAtOnce: count("hooks-at-once", values["hooks-at-once"]),
    keep: values.keep,
  };
}

/** This process's environment less the variables that steer Rerail, a harness or a Claude Code session around it. */
function inheritedEnv(): Record<string, string> {
  const env: Record<string, string> = {};
  for (const [key, value] of Object.entries(process.env)) {
    if (value !== undefined && !key.startsWith("RERAIL_") && !key.startsWith("SHIPBAR_") && !key.startsWith("CLAUDE_")) env[key] = value;
  }
  return env;
}

// ---------------------------------------------------------------- the build

/** How the daemon and the set-up run: from dist/ when it is newer than the sources, else from them through tsx. */
interface Launch {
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

function chooseLaunch(): { launch: Launch; notes: string[] } {
  const sources = newestSource(join(ROOT, "src"));
  const builtEntry = join(ROOT, "dist", "cli", "daemon-entry.js");
  const fresh = existsSync(builtEntry) && statSync(builtEntry).mtimeMs >= sources;
  if (!existsSync(HOOK)) throw new Error(`${relative(ROOT, HOOK)} is missing: npm run build:ts && npm run build:claude`);
  const notes = [fresh ? "daemon: dist/cli/daemon-entry.js (built after every source)" : `daemon: src/cli/daemon-entry.ts through tsx (dist/cli/daemon-entry.js ${existsSync(builtEntry) ? "is older than src/" : "is missing"})`];
  if (statSync(HOOK).mtimeMs < sources) notes.push(`hook: ${relative(ROOT, HOOK)} is older than src/; rebuild it (npm run build:claude) to measure the sources`);
  const launch: Launch = fresh
    ? { via: "dist", node: [], daemonEntry: builtEntry, engineModule: join(ROOT, "dist", "engine", "index.js"), runtimeModule: join(ROOT, "dist", "runtime", "index.js") }
    : { via: "tsx", node: ["--import", "tsx"], daemonEntry: join(ROOT, "src", "cli", "daemon-entry.ts"), engineModule: join(ROOT, "src", "engine", "index.ts"), runtimeModule: join(ROOT, "src", "runtime", "index.ts") };
  return { launch, notes };
}

// ---------------------------------------------------------------- the repository

/** The nine-file CPython fixture, written out under `dir`. */
function writeFixture(dir: string): void {
  const files = JSON.parse(zstdDecompressSync(readFileSync(FIXTURE)).toString("utf8")) as [string, string][];
  for (const [path, source] of files) {
    mkdirSync(dirname(join(dir, path)), { recursive: true });
    writeFileSync(join(dir, path), source);
  }
}

function git(cwd: string, env: Record<string, string>, ...args: string[]): void {
  const result = spawnSync("git", ["-c", "commit.gpgsign=false", ...args], { cwd, env, encoding: "utf8" });
  if (result.status !== 0) throw new Error(`git ${args.join(" ")}: ${result.stderr.trim()}`);
}

/** The repository's main checkout and its `n` linked worktrees, each on its own branch, all sharing one object store. */
function makeRepository(root: string, n: number, env: Record<string, string>): { main: string; worktrees: string[] } {
  const main = join(root, "repo");
  writeFixture(main);
  git(main, env, "init", "-q", "-b", "main");
  git(main, env, "add", "-A");
  git(main, env, "commit", "-qm", "base");
  const worktrees: string[] = [];
  for (let w = 0; w < n; w += 1) {
    const path = join(root, "wt", `w${w}`);
    git(main, env, "worktree", "add", "-q", "-b", `w${w}`, path);
    worktrees.push(path);
  }
  return { main, worktrees };
}

/**
 * The repository set up as a person's set-up records it, with the build the daemon runs (its modules are chosen at run
 * time, so imported by URL): this checkout's pack installed in the home as `rerail packs add <id>` installs Rerail's own
 * from the registry (as e2e/support/scenarios.ts installPacks does), the main checkout recorded, the pack added to the
 * whole repository, and the repository started (as its setUpAndStart does). The linked worktrees are left for the
 * hooks to record, as a started repository's are.
 */
const SETUP = `
import { mkdirSync, readFileSync, symlinkSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
const engine = await import(process.env.PERF_ENGINE);
const runtime = await import(process.env.PERF_RUNTIME);
const pack = process.env.PERF_PACK;
const prefix = engine.installedPacksPrefix(engine.defaultRerailHome());
const packageName = engine.rulePackPackageName(pack);
const installed = join(prefix, "node_modules", packageName);
mkdirSync(dirname(installed), { recursive: true });
symlinkSync(process.env.PERF_PACK_FOLDER, installed, "dir");
const { version } = JSON.parse(readFileSync(join(process.env.PERF_PACK_FOLDER, "package.json"), "utf8"));
writeFileSync(join(prefix, "package.json"), JSON.stringify({ dependencies: { [packageName]: version } }, null, 2) + "\\n");
const database = engine.openRerailDatabase(engine.defaultRerailDatabasePath());
try {
  const { repositoryKey } = engine.recordCheckout(database, process.env.PERF_MAIN, "person");
  engine.setUpRepository(database, repositoryKey, { packs: [{ packId: pack, folder: "" }] });
  runtime.setRepositoryStarted(database, repositoryKey, true);
} finally {
  database.$client.close();
}
`;

async function setUp(launch: Launch, env: Record<string, string>, main: string): Promise<void> {
  await run(process.execPath, [...launch.node, "--input-type=module", "-e", SETUP], {
    cwd: main,
    env: {
      ...env, PERF_ENGINE: pathToFileURL(launch.engineModule).href, PERF_RUNTIME: pathToFileURL(launch.runtimeModule).href, PERF_MAIN: main,
      PERF_PACK: PACK, PERF_PACK_FOLDER: join(ROOT, "packs", PACK),
    },
  });
}

// ---------------------------------------------------------------- the daemon

interface Daemon {
  child: ChildProcess;
  pid: number;
  origin: string;
  accessToken: string;
  kernelSocketPath: string;
  stateFile: string;
  /** Set once the process exits. */
  exited: string | null;
}

/**
 * The daemon as its own process group, once its state file is written, it answers the authenticated /healthz, and it
 * has read the installed packs' rule files (daemon.log says `rule packs: ...`): a session opened while it still reads
 * them can go on with no rule at all. A start that fails stops what it started.
 */
async function startDaemon(launch: Launch, env: Record<string, string>, root: string, rerailHome: string, cwd: string): Promise<Daemon> {
  const stateFile = join(rerailHome, "daemon.json");
  const logPath = join(root, "daemon.log");
  const log = openSync(logPath, "a");
  const child = spawn(process.execPath, [...launch.node, launch.daemonEntry, "--dev", "--port", "0", "--state-file", stateFile], {
    cwd, env, detached: true, stdio: ["ignore", log, log],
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
        const health = await fetch(`${new URL(state.url).origin}/healthz`, { headers: { [DAEMON_ACCESS_HEADER]: state.accessToken } }).catch(() => undefined);
        if (health?.ok === true) {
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

function killGroup(pid: number, signal: NodeJS.Signals): void {
  try {
    process.kill(-pid, signal);
  } catch {
    // Gone already.
  }
}

/** Every daemon started and not yet stopped: killNow ends them on any way out of this process, so none outlives it. */
const liveDaemons = new Set<Daemon>();

/** The pid daemon.json names. */
const DaemonStatePid = z.object({ pid: z.number().optional() });

/** SIGKILL to the daemon's process group and to any daemon its state names (its memory ceiling's relaunch). Synchronous. */
function killNow(daemon: Daemon): void {
  killGroup(daemon.pid, "SIGKILL");
  try {
    const recorded = DaemonStatePid.parse(JSON.parse(readFileSync(daemon.stateFile, "utf8"))).pid;
    // A daemon its memory ceiling relaunched runs in a process group of its own.
    if (recorded !== undefined && recorded !== daemon.pid) killGroup(recorded, "SIGKILL");
  } catch {
    // No state, or none naming a pid: nothing else to stop.
  }
  liveDaemons.delete(daemon);
}

/** SIGTERM to the daemon's process group (its clean shutdown), then SIGKILL to it and any daemon its state names. */
async function stopDaemon(daemon: Daemon): Promise<void> {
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
 * The resident memory in MB of the process and every process below it: the daemon runs rules in child processes
 * (`.rerail` children, under a memory budget of their own), so the daemon's own RSS leaves most of a worktree's cost out.
 * From `ps` (on Linux its rss is /proc's VmRSS); null once the process is gone.
 */
async function rssMb(pid: number): Promise<number | null> {
  let stdout: string;
  try {
    ({ stdout } = await run("ps", ["-A", "-o", "pid=,ppid=,rss="]));
  } catch {
    return null;
  }
  const rows = stdout.trim().split("\n").map((line) => line.trim().split(/\s+/).map(Number) as [number, number, number]);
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

/** The daemon's resident memory: the median of five samples taken a sample interval apart. */
async function settledRss(pid: number): Promise<number> {
  const samples: number[] = [];
  for (let i = 0; i < 5; i += 1) {
    if (i > 0) await delay(RSS_EVERY_MS);
    const mb = await rssMb(pid);
    if (mb === null) throw new Error(`the daemon (pid ${pid}) is gone`);
    samples.push(mb);
  }
  return percentile(samples, 50);
}

/** The authenticated /healthz: its latency and the pid it names. */
async function health(daemon: Daemon): Promise<{ ms: number; pid: number }> {
  const started = performance.now();
  const response = await fetch(`${daemon.origin}/healthz`, { headers: { [DAEMON_ACCESS_HEADER]: daemon.accessToken } });
  if (!response.ok) throw new Error(`/healthz answered ${response.status}`);
  const { pid } = HealthPid.parse(await response.json());
  return { ms: performance.now() - started, pid };
}

/** The pid /healthz names. */
const HealthPid = z.object({ pid: z.number() });

/** Runs `sample` every `everyMs` until stopped; each run starts a whole interval after the last one's start, never overlapping. */
function every(everyMs: number, sample: () => Promise<void>): { stop: () => Promise<void> } {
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

// ---------------------------------------------------------------- the sessions

interface Hook {
  event: string;
  start: number;
  end: number;
  ms: number;
  status: number | null;
  stdout: string;
  stderr: string;
}

interface Edit {
  worktree: string;
  /** Relative to the worktree. */
  path: string;
  preStart: number;
  postStart: number;
  postEnd: number;
  postMs: number;
  postOk: boolean;
}

interface Session {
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
class Slots {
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
interface HookContext {
  env: Record<string, string>;
  root: string;
  slots: Slots;
}

/**
 * One Claude Code hook event in its own process, as Claude Code runs it: the event's JSON on stdin. Its times start
 * once it has a slot, as Claude Code would have started it then.
 */
async function hook(session: Session, context: HookContext, input: Record<string, unknown>): Promise<Hook> {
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

/** The session's i-th edit: a Write of a new file at even i, an Edit appending to that file at odd i; every third one an eval(). */
function editOf(session: Session, i: number): { tool: string; path: string; before: string | null; after: string; input: Record<string, unknown> } {
  const write = i % 2 === 0;
  const file = `perf/s${session.index}/m${write ? i : i - 1}.py`;
  const body = i % 3 === 0
    ? `\n\ndef run_${i}(text: str) -> object:\n    return eval(text)\n`
    : `\n\ndef add_${i}(value: int) -> int:\n    return value + ${i}\n`;
  if (write) {
    const after = `"""Session ${session.index}'s module ${i}."""${body}`;
    return { tool: "Write", path: file, before: null, after, input: { file_path: join(session.worktree, file), content: after } };
  }
  const before = readFileSync(join(session.worktree, file), "utf8");
  const last = before.trimEnd().split("\n").at(-1)!;
  return {
    tool: "Edit", path: file, before, after: `${before.trimEnd()}${body}`,
    input: { file_path: join(session.worktree, file), old_string: last, new_string: `${last}${body.trimEnd()}`, replace_all: false },
  };
}

/** SessionStart, a prompt, the edits and Stop, in order, then `stopped`; once `ending` settles, SessionEnd. */
async function replay(session: Session, edits: number, context: HookContext, stopped: () => void, ending: Promise<void>): Promise<void> {
  await hook(session, context, { hook_event_name: "SessionStart", source: "startup", model: "claude-sonnet-4-5" });
  await hook(session, context, { hook_event_name: "UserPromptSubmit", prompt_id: "prompt-1", prompt: "Write the session's modules." });
  for (let i = 0; i < edits; i += 1) {
    const e = editOf(session, i);
    const tool = { tool_name: e.tool, tool_use_id: `toolu_perf_s${session.index}_${i}`, tool_input: e.input };
    const pre = await hook(session, context, { hook_event_name: "PreToolUse", ...tool });
    const absolute = join(session.worktree, e.path);
    mkdirSync(dirname(absolute), { recursive: true });
    writeFileSync(absolute, e.after);
    const response = e.before === null
      ? { type: "create", filePath: absolute, content: e.after, structuredPatch: [], originalFile: null }
      : { filePath: absolute, oldString: e.input.old_string, newString: e.input.new_string, originalFile: e.before, structuredPatch: [], userModified: false, replaceAll: false };
    const post = await hook(session, context, { hook_event_name: "PostToolUse", ...tool, tool_response: response });
    session.edits.push({ worktree: session.worktree, path: e.path, preStart: pre.start, postStart: post.start, postEnd: post.end, postMs: post.ms, postOk: post.status === 0 });
  }
  await hook(session, context, { hook_event_name: "Stop", prompt_id: "prompt-1", stop_hook_active: false, last_assistant_message: "Done." });
  stopped();
  await ending;
  await hook(session, context, { hook_event_name: "SessionEnd", reason: "other" });
}

// ---------------------------------------------------------------- the store

interface Check {
  workspaceRoot: string;
  paths: string[];
  started: number;
  finished: number | null;
  status: string;
  /** As code-rule.ts CodeRuleViolation stores them; `startLine` counts from 0. */
  violations: { ruleId?: string; path?: string; span?: { startLine?: number } }[];
}

function query<T>(databasePath: string, sql: string, ...params: (string | number)[]): T[] {
  if (!existsSync(databasePath)) return [];
  const database = new DatabaseSync(databasePath, { readOnly: true });
  try {
    return database.prepare(sql).all(...params) as T[];
  } finally {
    database.close();
  }
}

/** The edit checks (`ai-output` audits) begun at or after `since`, in order, with every violation they recorded. */
function editChecks(databasePath: string, since: number): Check[] {
  const rows = query<{ audit_id: string; workspace_root: string; paths_json: string; started_at: number; finished_at: number | null; status: string; violations_json: string }>(
    databasePath,
    "SELECT audit_id, workspace_root, paths_json, started_at, finished_at, status, violations_json FROM audits WHERE scope = 'ai-output' AND started_at >= ? ORDER BY started_at",
    since,
  );
  const pages = new Map<string, string[]>();
  for (const page of query<{ audit_id: string; violations_json: string }>(databasePath, "SELECT p.audit_id, p.violations_json FROM audit_result_pages p JOIN audits a USING (audit_id) WHERE a.scope = 'ai-output' AND a.started_at >= ? ORDER BY p.page_index", since)) {
    pages.set(page.audit_id, [...(pages.get(page.audit_id) ?? []), page.violations_json]);
  }
  return rows.map((row) => ({
    workspaceRoot: row.workspace_root,
    paths: JSON.parse(row.paths_json) as string[],
    started: row.started_at,
    finished: row.finished_at,
    status: row.status,
    violations: [row.violations_json, ...(pages.get(row.audit_id) ?? [])].flatMap((json) => JSON.parse(json) as Check["violations"]),
  }));
}

/** Whether `check` checked `edit`'s file. */
function covers(check: Check, edit: Edit): boolean {
  return check.workspaceRoot === edit.worktree && check.paths.some((path) => path === edit.path || path === join(edit.worktree, edit.path));
}

function storeMark(databasePath: string): string {
  const [audits] = query<{ n: number; f: number | null }>(databasePath, "SELECT count(*) AS n, max(coalesce(finished_at, 0)) AS f FROM audits");
  const [events] = query<{ s: number | null }>(databasePath, "SELECT max(sequence) AS s FROM events");
  return `${audits?.n}:${audits?.f}:${events?.s}`;
}

/** Until nothing new reaches the store for QUIET_MS (at most a minute). */
async function quiet(databasePath: string): Promise<void> {
  const deadline = Date.now() + 60_000;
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

/** Until every edit has a finished check begun after its PreToolUse, or CHECKS_TIMEOUT_MS passed; then until the store is quiet. */
async function awaitChecks(databasePath: string, edits: readonly Edit[], since: number): Promise<void> {
  const deadline = Date.now() + CHECKS_TIMEOUT_MS;
  while (Date.now() < deadline) {
    const checks = editChecks(databasePath, since);
    if (edits.every((e) => checks.some((c) => c.finished !== null && c.status !== "superseded" && c.started >= e.preStart && covers(c, e)))) break;
    await delay(250);
  }
  await quiet(databasePath);
}

/**
 * Each edit's verdict as scripts/ship/waits.ts editVerdicts has it: its check (the first finished edit check of its
 * file begun after its PreToolUse and before the file's next edit), or its PostToolUse answer if that came later;
 * with no such check (unmatched: a later check took it), the answer. A check the daemon superseded (a newer edit of
 * the same file arrived while it was queued or running) hands the edit to the first completed check of the file begun
 * after it, which checks the edit's content or a newer one. In ms from the PostToolUse's start. `checked`: when any
 * completed check of the file begun after the edit first finished, or the PostToolUse answered if later; null with
 * none. Missing: no completed check of the file ever began after the edit, its own check (or the one that superseded
 * it) failed or was interrupted, or its PostToolUse failed.
 */
function verdicts(edits: readonly Edit[], checks: readonly Check[]): { ms: number[]; checked: (number | null)[]; missing: number; unmatched: number } {
  const ms: number[] = [];
  const checked: (number | null)[] = [];
  let missing = 0;
  let unmatched = 0;
  edits.forEach((e, i) => {
    const next = edits.slice(i + 1).find((other) => other.worktree === e.worktree && other.path === e.path)?.preStart ?? Number.POSITIVE_INFINITY;
    const finished = checks.filter((c) => c.finished !== null && c.started >= e.preStart && covers(c, e));
    const completed = finished.filter((c) => c.status === "completed");
    const own = finished.find((c) => c.started < next);
    const check = own?.status === "superseded" ? (finished.find((c) => c.started > own.started && c.status !== "superseded") ?? own) : own;
    if (!e.postOk || completed.length === 0 || (check !== undefined && check.status !== "completed")) missing += 1;
    if (check === undefined) unmatched += 1;
    ms.push(check === undefined || check.finished! <= e.postEnd ? e.postMs : check.finished! - e.postStart);
    checked.push(completed.length === 0 ? null : Math.max(e.postEnd, Math.min(...completed.map((c) => c.finished!))));
  });
  return { ms, checked, missing, unmatched };
}

/**
 * The (rule, path, line) findings the edit checks recorded, each once, as findingsHash lines: the path relative to its
 * worktree, its session's folder (`perf/s<k>/`) as `perf/s*` so the listing does not depend on how many sessions ran.
 * Every session makes the same edits, so each of the `sessions` sessions' own listing must be the same: `differs`
 * says which is not.
 */
function findingLines(checks: readonly Check[], worktrees: readonly string[], sessions: number): { lines: string[]; differs: string | null } {
  const bySession = new Map(Array.from({ length: sessions }, (_, k) => [`s${k}`, new Set<string>()]));
  const lines = new Set<string>();
  for (const check of checks) {
    if (!worktrees.includes(check.workspaceRoot)) continue;
    for (const v of check.violations) {
      const path = v.path === undefined ? "" : isAbsolute(v.path) ? relative(check.workspaceRoot, v.path) : v.path;
      const line = `${v.ruleId ?? ""}\t${path.replace(/^perf\/s\d+\//, "perf/s*/")}\t${v.span?.startLine ?? ""}`;
      lines.add(line);
      bySession.get(/^perf\/(s\d+)\//.exec(path)?.[1] ?? "")?.add(line);
    }
  }
  const listings = [...bySession].map(([session, own]) => [session, [...own].sort().join("\n")] as const);
  const odd = listings.find(([, listing]) => listing !== listings[0]![1]);
  return { lines: [...lines], differs: odd === undefined ? null : `session ${odd[0]}'s findings differ from session ${listings[0]![0]}'s` };
}

function storeBytes(rerailHome: string): number {
  return ["rerail.sqlite", "rerail.sqlite-wal"].reduce((sum, name) => sum + (existsSync(join(rerailHome, name)) ? statSync(join(rerailHome, name)).size : 0), 0);
}

// ---------------------------------------------------------------- one repetition

/** Nearest-rank percentile. */
function percentile(values: readonly number[], p: number): number {
  if (values.length === 0) throw new Error("percentile of no values");
  const sorted = [...values].sort((a, b) => a - b);
  return sorted[Math.min(sorted.length - 1, Math.max(0, Math.ceil((p / 100) * sorted.length) - 1))]!;
}

const round = (value: number, places = 1): number => Math.round(value * 10 ** places) / 10 ** places;

/** One repetition's measurements, metric to value. */
type Measured = Record<string, number>;

interface Repetition {
  measured: Measured;
  findings: string;
  /** What `findings` hashes, sorted: one (rule, path, line) per line. */
  findingLines: string[];
  load: number | null;
  /** Why the repetition fails, when it does; its measurements are still kept. */
  failures: string[];
}

/** Whatever a repetition leaves running or on disk, undone on any exit. */
const cleanups = new Set<() => Promise<void>>();

async function repetition(o: Options, launch: Launch, n: number): Promise<Repetition> {
  const load = process.platform === "win32" ? null : loadavg()[0]!;
  // A short root: the daemon's socket lives under it, and a Unix socket path is at most 104 bytes on macOS.
  const root = realpathSync(mkdtempSync(join(process.platform === "win32" ? (process.env.TEMP ?? "C:\\Temp") : "/tmp", "rpw-")));
  let daemon: Daemon | undefined;
  const samplers: { stop: () => Promise<void> }[] = [];
  const cleanup = async (): Promise<void> => {
    await Promise.all(samplers.map((sampler) => sampler.stop()));
    if (daemon !== undefined) await stopDaemon(daemon);
    if (o.keep) console.log(`  kept ${root}`);
    else rmSync(root, { recursive: true, force: true, maxRetries: 3 });
  };
  cleanups.add(cleanup);
  try {
    const home = join(root, "home");
    const rerailHome = join(root, "rerail");
    for (const dir of [home, rerailHome, join(root, "t"), join(root, "transcripts"), join(root, "store")]) mkdirSync(dir, { recursive: true });
    writeFileSync(join(home, ".gitconfig"), "[user]\n\tname = Rerail perf\n\temail = perf@rerail.invalid\n");
    const env: Record<string, string> = {
      ...inheritedEnv(),
      HOME: home,
      TMPDIR: join(root, "t"),
      BROWSER: "none",
      GIT_CONFIG_NOSYSTEM: "1",
      GIT_CONFIG_GLOBAL: join(home, ".gitconfig"),
      RERAIL_HOME: rerailHome,
      RERAIL_AUTOSTART: "0",
      RERAIL_DEVICE_SECRET_STORE: "file",
      RERAIL_MODIFY_PATH: "0",
      RERAIL_UPDATE_CHECK: "0",
      RERAIL_CONTENT_STORE_PATH: join(root, "store", "content.sqlite"),
    };
    const { main, worktrees } = makeRepository(root, n, env);
    await setUp(launch, env, main);
    const databasePath = join(rerailHome, "rerail.sqlite");

    daemon = await startDaemon(launch, env, root, rerailHome, main);
    const d = daemon;
    const failures: string[] = [];
    const rss: number[] = [];
    const rssSampler = every(RSS_EVERY_MS, async () => {
      const mb = await rssMb(d.pid);
      if (mb !== null) rss.push(mb);
    });
    samplers.push(rssSampler);
    const idle = await settledRss(d.pid);
    rss.push(idle);

    const context: HookContext = { env: { ...env, RERAIL_ENGINE_SOCKET: d.kernelSocketPath }, root, slots: new Slots(o.hooksAtOnce) };
    // Every worktree gets a session: the daemon watches and indexes only the worktrees live sessions registered.
    const sessions: Session[] = Array.from({ length: Math.max(o.sessions, n) }, (_, k) => ({ index: k, id: crypto.randomUUID(), worktree: worktrees[k % n]!, hooks: [], edits: [] }));
    const since = Date.now();
    const healthMs: number[] = [];
    const pids = new Set<number>();
    const healthSampler = every(HEALTH_EVERY_MS, async () => {
      try {
        const answer = await health(d);
        healthMs.push(answer.ms);
        pids.add(answer.pid);
      } catch (error) {
        failures.push(`/healthz: ${error instanceof Error ? error.message : String(error)}`);
      }
    });
    samplers.push(healthSampler);
    const { promise: ending, resolve: end } = Promise.withResolvers<void>();
    const stops = sessions.map(() => Promise.withResolvers<void>());
    // A failed session counts as stopped, so the run goes on to report it.
    const replays = Promise.allSettled(sessions.map((s, k) => replay(s, o.edits, context, stops[k]!.resolve, ending).finally(stops[k]!.resolve)));
    // Every session at its Stop before the store is read; SessionEnd waits for `ending`.
    await Promise.all(stops.map((stop) => stop.promise));
    await healthSampler.stop();
    const edits = sessions.flatMap((s) => s.edits);
    await awaitChecks(databasePath, edits, since);
    const steady = await settledRss(d.pid);
    end();
    const replayed = await replays;
    for (const outcome of replayed) if (outcome.status === "rejected") failures.push(`a session failed: ${outcome.reason instanceof Error ? outcome.reason.message : String(outcome.reason)}`);
    await quiet(databasePath);
    const closed = await fetch(`${d.origin}${DEV_CLOSE_UNUSED_RUNTIMES_PATH}`, { method: "POST", headers: { [DAEMON_ACCESS_HEADER]: d.accessToken } });
    if (!closed.ok) throw new Error(`${DEV_CLOSE_UNUSED_RUNTIMES_PATH} answered ${closed.status}: this daemon does not serve it`);
    // Every session ended, so none should hold a runtime: one still open is memory rss-after-close would not show freed.
    const { openRuntimes } = (await closed.json()) as { openRuntimes: number };
    if (openRuntimes !== 0) failures.push(`${openRuntimes} runtimes still open once every session ended and unused ones were closed`);
    const afterClose = await settledRss(d.pid);
    await rssSampler.stop();
    pids.add((await health(d)).pid);
    if (d.exited !== null || pids.size !== 1 || !pids.has(d.pid)) failures.push(`the daemon's process changed mid-run (started as ${d.pid}; /healthz named ${[...pids].join(", ")}${d.exited === null ? "" : `; it exited: ${d.exited}`}): see daemon.log for its memory ceiling`);

    const checks = editChecks(databasePath, since);
    const v = verdicts(edits, checks);
    if (v.missing > 0) failures.push(`${v.missing} of ${edits.length} edits have no verdict`);
    const failedHooks = sessions.flatMap((s) => s.hooks.filter((h) => h.status !== 0).map((h) => `${h.event} exited ${h.status}: ${h.stderr.trim().split("\n").at(-1) ?? ""}`));
    if (failedHooks.length > 0) failures.push(`${failedHooks.length} hooks failed, first: ${failedHooks[0]}`);

    const attach: number[] = [];
    for (const worktree of new Set(sessions.map((s) => s.worktree))) {
      const own = sessions.filter((s) => s.worktree === worktree);
      const firstStart = Math.min(...own.map((s) => s.hooks.find((h) => h.event === "SessionStart")!.start));
      const checkedAt = edits.flatMap((e, i) => {
        const at = v.checked[i];
        return e.worktree === worktree && at != null ? [at] : [];
      });
      if (checkedAt.length > 0) attach.push(Math.min(...checkedAt) - firstStart);
    }
    if (attach.length === 0) throw new Error(`no worktree's edits got a completed check (${failures.join("; ")})`);
    const hookMs = sessions.flatMap((s) => s.hooks.map((h) => h.ms));
    const measured: Measured = {
      "attach-p50": round(percentile(attach, 50)),
      "attach-p95": round(percentile(attach, 95)),
      "attach-max": round(Math.max(...attach)),
      "verdict-p50": round(percentile(v.ms, 50)),
      "verdict-p95": round(percentile(v.ms, 95)),
      "verdicts-missing": v.missing,
      "hook-wall-p95": round(percentile(hookMs, 95)),
      "rss-idle": round(idle),
      "rss-steady": round(steady),
      "rss-peak": round(Math.max(...rss)),
      "rss-after-close": round(afterClose),
      "rss-per-worktree": round((steady - idle) / n, 2),
      "healthz-p95": round(percentile(healthMs, 95), 2),
      "store-bytes": storeBytes(rerailHome),
    };
    console.log(`  n=${n} k=${sessions.length}: ${edits.length} edits, ${v.unmatched} unmatched, ${v.missing} missing; ${hookMs.length} hooks; ${healthMs.length} /healthz samples; ${rss.length} RSS samples`);
    const found = findingLines(checks, worktrees, sessions.length);
    if (found.differs !== null) failures.push(found.differs);
    const lines = found.lines.sort();
    return { measured, findings: findingsHash(lines), findingLines: lines, load, failures };
  } finally {
    cleanups.delete(cleanup);
    await cleanup();
  }
}

// ---------------------------------------------------------------- main

const UNITS: Record<string, Unit> = {
  "attach-p50": "ms", "attach-p95": "ms", "attach-max": "ms", "verdict-p50": "ms", "verdict-p95": "ms", "verdicts-missing": "count",
  "hook-wall-p95": "ms", "rss-idle": "mb", "rss-steady": "mb", "rss-peak": "mb", "rss-after-close": "mb", "rss-per-worktree": "mb",
  "healthz-p95": "ms", "store-bytes": "bytes",
};

/** The N worktrees' records over every repetition that measured, kept by `keep` even when one failed; why it failed. */
async function worktreeCount(o: Options, launch: Launch, context: Context, n: number, keep: (records: PerfRecord[]) => void): Promise<string[]> {
  const workload = `n${n}-k${Math.max(o.sessions, n)}`;
  const runs: Repetition[] = [];
  const failures: string[] = [];
  try {
    for (let rep = 0; rep < o.repeats; rep += 1) {
      const started = Date.now();
      const r = await repetition(o, launch, n);
      runs.push(r);
      failures.push(...r.failures.map((f) => `repetition ${rep}: ${f}`));
      // The listing a hash stands for, so a change of findings can be read.
      mkdirSync(join(o.out, "findings"), { recursive: true });
      writeFileSync(join(o.out, "findings", `${workload}-r${rep}.tsv`), r.findingLines.map((line) => `${line}\n`).join(""));
      console.log(`  ${workload} repetition ${rep}: ${Math.round((Date.now() - started) / 1000)} s, findings ${r.findings.slice(0, 12)} (${r.findingLines.length})`);
    }
  } catch (error) {
    failures.push(error instanceof Error ? error.message : String(error));
  }
  const hashes = new Set(runs.map((r) => r.findings));
  if (hashes.size > 1) failures.push(`the findings differ between repetitions (${[...hashes].map((h) => h.slice(0, 12)).join(", ")})`);
  if (runs.length > 0) {
    const loads = runs.flatMap((r) => (r.load === null ? [] : [r.load]));
    const fields = { suite: SUITE, workload, load: loads.length === 0 ? null : round(Math.max(...loads), 2), findings: hashes.size === 1 ? [...hashes][0]! : null };
    keep(Object.entries(UNITS).map(([metric, unit]) => record(context, { ...fields, metric, unit, samples: runs.map((r) => r.measured[metric]!) })));
  }
  return failures;
}

async function main(): Promise<void> {
  const platform = openPlatform(join(process.env.TMPDIR ?? "/tmp", "rerail-perf-platform"));
  const o = options();
  const { launch, notes } = chooseLaunch();
  for (const note of notes) console.log(note);
  mkdirSync(o.out, { recursive: true });
  const context: Context = { slice: "daemon", subject: refSubject(ROOT), machine: machineOf(platform.machine()), started_at: new Date().toISOString(), run_id: process.env.GITHUB_RUN_ID ?? null };
  const recordsPath = join(o.out, "records.jsonl");
  rmSync(recordsPath, { force: true });
  const keep = (records: PerfRecord[]): void => appendRecords(recordsPath, records);
  // Every daemon is killed synchronously first, on a signal, an uncaught error or any exit: a step timeout may follow
  // its SIGTERM with SIGKILL before an awaited stop ends, and a daemon left running would weigh on every later run.
  const killAll = (): void => {
    for (const daemon of [...liveDaemons]) killNow(daemon);
  };
  process.on("exit", killAll);
  const interrupted = (signal: NodeJS.Signals): void => {
    killAll();
    void Promise.allSettled([...cleanups].map((cleanup) => cleanup())).then(() => process.exit(signal === "SIGINT" ? 130 : 143));
  };
  process.once("SIGINT", interrupted);
  process.once("SIGTERM", interrupted);
  process.once("uncaughtException", (error) => {
    killAll();
    console.error(error);
    process.exit(1);
  });
  const failed: string[] = [];
  const findings = new Map<number, string | null>();
  for (const n of o.worktrees) {
    const started = Date.now();
    console.log(`perf ${SUITE} n${n}-k${Math.max(o.sessions, n)}:`);
    const failures = await worktreeCount(o, launch, context, n, (records) => {
      findings.set(n, records[0]?.findings ?? null);
      keep(records);
    });
    if (failures.length > 0) {
      failed.push(`n${n}`);
      for (const failure of failures) console.error(`perf ${SUITE} n${n} failed: ${failure}`);
    } else console.log(`perf ${SUITE} n${n}: ${Math.round((Date.now() - started) / 1000)} s`);
  }
  // The sessions' files and edits do not depend on N, so neither do their findings.
  const across = new Set([...findings.values()].filter((hash) => hash !== null));
  if (across.size > 1) {
    failed.push("findings");
    console.error(`perf ${SUITE} failed: the findings differ between worktree counts`);
  }
  console.log(`perf: ${recordsPath}${failed.length === 0 ? "" : `; failed: ${failed.join(", ")}`}`);
  if (failed.length > 0) process.exitCode = 1;
}

await main();
