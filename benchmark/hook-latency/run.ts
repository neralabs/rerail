#!/usr/bin/env node
// Hook-latency benchmark harness for Rerail.
//
// Measures Claude Code and Codex hook wall-clock latency across 1, 4, and 8 concurrent sessions against a real daemon
// and a real TypeScript repository corpus exported from local git history (no network or S3 fixtures needed).
// Runs unchanged on Linux, macOS, and Windows 11 under node and Git Bash (no /proc, no ps, no SIGUSR2).
//
// Usage:
//   node --import tsx benchmark/hook-latency/run.ts [options]
//     --sessions 1,4,8        Comma-separated session counts to run (default: 1,4,8)
//     --turns 3               Number of turns per session (default: 3)
//     --turn-ms 2500          Target interval between turn starts in ms (default: 2500)
//     --host claude-code      Host hook binary to exercise: claude-code | codex (default: claude-code)
//     --mode hook             Transport: hook (spawn real hook binary) | socket (engine socket directly) (default: hook)
//     --timeline              Pass RERAIL_TIMELINE=sections to the daemon
//     --assert                Exit non-zero if any target (T1..T4) is missed
//     --json <path>           Write full JSON summary to <path>
//     --keep                  Keep temporary workspace and daemon logs

import { type ChildProcess, execFile, spawn, spawnSync } from "node:child_process";
import { once } from "node:events";
import {
  closeSync,
  cpSync,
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
import { tmpdir } from "node:os";
import { dirname, join, relative, resolve } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath, pathToFileURL } from "node:url";
import { promisify } from "node:util";

import { DAEMON_ACCESS_HEADER, ingestEngineEvent } from "../../src/runtime/index.js";
import type { AdapterDelivery, AdapterEvent } from "../../src/engine/index.js";

const runAsync = promisify(execFile);

const HERE = dirname(fileURLToPath(import.meta.url));
const ROOT = resolve(HERE, "..", "..");
const DAEMON_ENTRY = join(ROOT, "dist", "cli", "daemon-entry.js");
const CLAUDE_HOOK = join(ROOT, "dist", "hosts", "claude", "claude-hook.js");
const CODEX_HOOK = join(ROOT, "dist", "hosts", "codex", "codex-hook.js");
const ENGINE_INDEX = join(ROOT, "dist", "engine", "index.js");
const RUNTIME_INDEX = join(ROOT, "dist", "runtime", "index.js");

const CORPUS_NAME = "rerail-typescript";
const PACKS = ["complexity", "javascript", "typescript"] as const;
const DAEMON_START_TIMEOUT_MS = 90_000;
const DAEMON_STOP_TIMEOUT_MS = 10_000;
const HOOK_TIMEOUT_MS = 60_000;

const TARGETS = {
  t1StopP95Ms: 150,
  t1StopMaxMs: 500,
  t2Open3P95Ms: 200,
  t3OneSessionAllP95Ms: 80,
} as const;

type HookHostKind = "claude-code" | "codex";
type TransportMode = "hook" | "socket";

interface Options {
  sessions: number[];
  turns: number;
  turnMs: number;
  host: HookHostKind;
  mode: TransportMode;
  timeline: boolean;
  assert: boolean;
  jsonPath: string | undefined;
  keep: boolean;
}

interface HookSample {
  sessionId: string;
  event: string;
  turn: number;
  start: number;
  end: number;
  ms: number;
  earlierOpen: number;
  status: number | null;
  stdout: string;
  stderr: string;
  deliveredRules: string[];
}

interface TurnExpectation {
  sessionId: string;
  turn: number;
  file: string;
  expectedRule: string;
  deliveredAtTurn: number | null;
  deliveredAtEvent: string | null;
}

interface DaemonHandle {
  child: ChildProcess;
  pid: number;
  origin: string;
  accessToken: string;
  nativeToken: string;
  kernelSocketPath: string;
  stateFile: string;
  logPath: string;
  exited: string | null;
}

interface CorpusSpec {
  kind: string;
  commit: string;
  paths: string[];
  files: number;
}

interface KindStats {
  count: number;
  p50: number;
  p95: number;
  max: number;
}

interface ScenarioSummary {
  sessionCount: number;
  host: HookHostKind;
  totalHooks: number;
  failedHooks: number;
  allHooks: KindStats;
  byKind: Record<string, KindStats>;
  open0: KindStats | null;
  open3Plus: KindStats | null;
  findings: {
    expected: number;
    deliveredSameTurn: number;
    deliveredNextEvent: number;
    deliveredLate: number;
    missing: number;
    details: TurnExpectation[];
  };
  daemonLogSlowLines: string[];
}

interface SecondWriterSummary {
  externalFile: string;
  daemonAuditedViolations: string[];
  freshAnalysisViolations: string[];
  matched: boolean;
}

function parseArgs(argv: readonly string[]): Options {
  const options: Options = {
    sessions: [1, 4, 8],
    turns: 3,
    turnMs: 2500,
    host: "claude-code",
    mode: "hook",
    timeline: process.env.RERAIL_TIMELINE !== undefined,
    assert: false,
    jsonPath: undefined,
    keep: false,
  };
  for (let i = 0; i < argv.length; i += 1) {
    const arg = argv[i]!;
    if (arg === "--sessions") {
      options.sessions = (argv[++i] ?? "").split(",").map((s) => Number(s.trim())).filter((n) => Number.isInteger(n) && n > 0);
    } else if (arg === "--turns") {
      options.turns = Number(argv[++i]);
    } else if (arg === "--turn-ms") {
      options.turnMs = Number(argv[++i]);
    } else if (arg === "--host") {
      const value = argv[++i];
      if (value !== "claude-code" && value !== "codex") throw new Error(`unsupported host: ${String(value)}`);
      options.host = value;
    } else if (arg === "--mode") {
      const value = argv[++i];
      if (value !== "hook" && value !== "socket") throw new Error(`unsupported mode: ${String(value)}`);
      options.mode = value;
    } else if (arg === "--timeline") {
      options.timeline = true;
    } else if (arg === "--assert") {
      options.assert = true;
    } else if (arg === "--json") {
      options.jsonPath = argv[++i];
    } else if (arg === "--keep") {
      options.keep = true;
    } else {
      throw new Error(`unknown argument: ${arg}`);
    }
  }
  if (options.sessions.length === 0) throw new Error("--sessions must specify at least one positive integer");
  return options;
}

function percentile(values: readonly number[], p: number): number {
  if (values.length === 0) return 0;
  const sorted = [...values].sort((a, b) => a - b);
  const idx = Math.min(sorted.length - 1, Math.max(0, Math.ceil((p / 100) * sorted.length) - 1));
  return sorted[idx]!;
}

function round(value: number, places = 1): number {
  const factor = 10 ** places;
  return Math.round(value * factor) / factor;
}

function summarize(values: readonly number[]): KindStats {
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
    if (value !== undefined && !key.startsWith("RERAIL_") && !key.startsWith("CLAUDE_") && !key.startsWith("CODEX_")) {
      env[key] = value;
    }
  }
  const modelPath = resolveModelPath();
  if (modelPath !== undefined) env.RERAIL_MODEL_PATH = modelPath;
  return env;
}

function resolveModelPath(): string | undefined {
  if (process.env.RERAIL_MODEL_PATH !== undefined && process.env.RERAIL_MODEL_PATH !== "") {
    return process.env.RERAIL_MODEL_PATH;
  }
  const repoModel = join(ROOT, "model", "model.safetensors");
  if (existsSync(repoModel) && statSync(repoModel).size > 1024) return undefined;
  const installedModel = join("/opt/rerail/current/model");
  if (existsSync(join(installedModel, "model.safetensors")) && statSync(join(installedModel, "model.safetensors")).size > 1024) {
    return installedModel;
  }
  return undefined;
}

function git(cwd: string, env: Record<string, string>, ...args: string[]): void {
  const result = spawnSync("git", ["-c", "commit.gpgsign=false", ...args], { cwd, env, encoding: "utf8" });
  if (result.status !== 0) throw new Error(`git ${args.join(" ")} failed: ${result.stderr.trim()}`);
}

function checkBuilt(): void {
  for (const file of [DAEMON_ENTRY, CLAUDE_HOOK, CODEX_HOOK, ENGINE_INDEX, RUNTIME_INDEX]) {
    if (!existsSync(file)) {
      throw new Error(`${relative(ROOT, file)} is missing; run \`npm run build:js\` first`);
    }
  }
}

function exportCorpus(destDir: string): void {
  const manifest = JSON.parse(readFileSync(join(ROOT, "scripts", "ship", "corpora.json"), "utf8")) as {
    corpora: Record<string, CorpusSpec>;
  };
  const spec = manifest.corpora[CORPUS_NAME];
  if (spec === undefined || spec.kind !== "git") throw new Error(`corpus ${CORPUS_NAME} missing from corpora.json`);
  mkdirSync(destDir, { recursive: true });
  const tarPath = `${destDir}.tar`;
  const archived = spawnSync("git", ["-C", ROOT, "archive", "-o", tarPath, spec.commit, "--", ...spec.paths], { encoding: "utf8" });
  if (archived.status !== 0) throw new Error(`git archive ${spec.commit} failed: ${archived.stderr.trim()}`);
  const extracted = spawnSync("tar", ["-xf", tarPath, "-C", destDir], { encoding: "utf8" });
  rmSync(tarPath, { force: true });
  if (extracted.status !== 0) throw new Error(`tar extract failed: ${extracted.stderr.trim()}`);
}

const WORKTREE_RULE_ID = "bench-no-debugger";
const WORKTREE_RULE_DOC = {
  format: "rerail.policy/v1",
  id: WORKTREE_RULE_ID,
  revision: 1,
  mode: "steer",
  description: "Do not leave debugger statements in TypeScript code.",
  scope: { include: ["**/*.ts"], exclude: [] },
  clauses: [
    {
      id: "no-debugger",
      forbid: {
        ast: {
          language: "typescript",
          rule: { kind: "debugger_statement" },
        },
      },
      violation: {
        anchor: "witness.span",
        code: "no-debugger",
        message: "Remove debugger statements before finishing.",
      },
    },
  ],
};

function makeRepoWithWorktrees(root: string, corpusDir: string, worktreeCount: number, env: Record<string, string>): { main: string; worktrees: string[] } {
  const main = join(root, "repo");
  cpSync(corpusDir, main, { recursive: true });
  const rulesDir = join(main, ".rerail", "rules");
  mkdirSync(rulesDir, { recursive: true });
  writeFileSync(join(rulesDir, `${WORKTREE_RULE_ID}.json`), `${JSON.stringify(WORKTREE_RULE_DOC, null, 2)}\n`);
  git(main, env, "init", "-q", "-b", "main");
  git(main, env, "config", "user.name", "Rerail Bench");
  git(main, env, "config", "user.email", "bench@example.invalid");
  git(main, env, "add", "-A");
  git(main, env, "commit", "-qm", "base");
  const worktrees: string[] = [];
  for (let i = 0; i < worktreeCount; i += 1) {
    const wt = join(root, "wt", `w${i}`);
    git(main, env, "worktree", "add", "-q", "-b", `w${i}`, wt);
    worktrees.push(wt);
  }
  return { main, worktrees };
}

const SETUP_SCRIPT = `
import { cpSync, existsSync, mkdirSync, readFileSync, symlinkSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
const engine = await import(process.env.BENCH_ENGINE);
const runtime = await import(process.env.BENCH_RUNTIME);
const root = process.env.BENCH_ROOT;
const mainRepo = process.env.BENCH_MAIN;
const packs = JSON.parse(process.env.BENCH_PACKS);
const prefix = engine.installedPacksPrefix(engine.defaultRerailHome());
const dependencies = {};
for (const pack of packs) {
  const packFolder = join(root, "packs", pack);
  const packageName = engine.rulePackPackageName(pack);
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
  dependencies[packageName] = version;
}
mkdirSync(prefix, { recursive: true });
writeFileSync(join(prefix, "package.json"), JSON.stringify({ dependencies }, null, 2) + "\\n");
const database = engine.openRerailDatabase(engine.defaultRerailDatabasePath());
try {
  const { repositoryKey } = engine.recordCheckout(database, mainRepo, "person");
  engine.setUpRepository(database, repositoryKey, { packs: packs.map((packId) => ({ packId, folder: "" })) });
  runtime.setRepositoryStarted(database, repositoryKey, true);
} finally {
  database.$client.close();
}
`;

async function setUpHome(mainRepo: string, env: Record<string, string>): Promise<void> {
  await runAsync(process.execPath, ["--input-type=module", "-e", SETUP_SCRIPT], {
    cwd: mainRepo,
    env: {
      ...env,
      BENCH_ENGINE: pathToFileURL(ENGINE_INDEX).href,
      BENCH_RUNTIME: pathToFileURL(RUNTIME_INDEX).href,
      BENCH_ROOT: ROOT,
      BENCH_MAIN: mainRepo,
      BENCH_PACKS: JSON.stringify(PACKS),
    },
  });
}

async function startDaemon(env: Record<string, string>, root: string, rerailHome: string, cwd: string): Promise<DaemonHandle> {
  const stateFile = join(rerailHome, "daemon.json");
  const logPath = join(root, "daemon.log");
  const fd = openSync(logPath, "a");
  const child = spawn(process.execPath, [DAEMON_ENTRY, "--dev", "--port", "0", "--state-file", stateFile], {
    cwd,
    env,
    stdio: ["ignore", fd, fd],
  });
  closeSync(fd);
  const handle: DaemonHandle = {
    child,
    pid: child.pid!,
    origin: "",
    accessToken: "",
    nativeToken: "",
    kernelSocketPath: "",
    stateFile,
    logPath,
    exited: null,
  };
  child.once("exit", (code, signal) => {
    handle.exited = signal ?? `exit ${String(code)}`;
  });
  try {
    const deadline = Date.now() + DAEMON_START_TIMEOUT_MS;
    while (Date.now() < deadline) {
      if (handle.exited !== null) throw new Error(`daemon exited before ready (${handle.exited}); see ${logPath}`);
      if (handle.origin === "" && existsSync(stateFile)) {
        const state = JSON.parse(readFileSync(stateFile, "utf8")) as {
          url: string;
          accessToken: string;
          nativeToken?: string;
          kernelSocketPath?: string;
        };
        const resp = await fetch(`${new URL(state.url).origin}/healthz`, {
          headers: { [DAEMON_ACCESS_HEADER]: state.accessToken },
        }).catch(() => undefined);
        if (resp?.ok === true) {
          handle.origin = new URL(state.url).origin;
          handle.accessToken = state.accessToken;
          handle.nativeToken = state.nativeToken ?? "";
          handle.kernelSocketPath = state.kernelSocketPath ?? "";
        }
      }
      if (handle.origin !== "") {
        const text = readFileSync(logPath, "utf8");
        if (text.includes("could not read the installed rule packs")) throw new Error(`daemon could not read rule packs; see ${logPath}`);
        if (/ rule packs: /.test(text)) return handle;
      }
      await delay(100);
    }
    throw new Error(`daemon did not become ready within ${DAEMON_START_TIMEOUT_MS} ms; see ${logPath}`);
  } catch (error) {
    await stopDaemon(handle);
    throw error;
  }
}

async function stopDaemon(daemon: DaemonHandle): Promise<void> {
  if (daemon.child.exitCode !== null || daemon.child.signalCode !== null) return;
  const exited = once(daemon.child, "exit").catch(() => undefined);
  if (daemon.origin !== "" && daemon.nativeToken !== "") {
    await fetch(`${daemon.origin}/native/shutdown`, {
      method: "POST",
      headers: {
        [DAEMON_ACCESS_HEADER]: daemon.accessToken,
        authorization: `Bearer ${daemon.nativeToken}`,
      },
    }).catch(() => undefined);
  } else {
    try {
      daemon.child.kill("SIGTERM");
    } catch {
      // Already exited.
    }
  }
  const timer = setTimeout(() => {
    try {
      daemon.child.kill("SIGKILL");
    } catch {
      // Already exited.
    }
  }, DAEMON_STOP_TIMEOUT_MS);
  timer.unref();
  await exited;
  clearTimeout(timer);
}

async function readStream(stream: NodeJS.ReadableStream): Promise<string> {
  let out = "";
  for await (const chunk of stream) out += String(chunk);
  return out;
}

function extractDeliveredRules(stdout: string): string[] {
  const rules = new Set<string>();
  const trimmed = stdout.trim();
  if (trimmed === "" || trimmed === "{}") return [];
  try {
    const parsed = JSON.parse(trimmed) as {
      systemMessage?: string;
      hookSpecificOutput?: { additionalContext?: string };
    };
    const combined = `${parsed.systemMessage ?? ""}\n${parsed.hookSpecificOutput?.additionalContext ?? ""}`;
    for (const match of combined.matchAll(/\b(?:bench-no-debugger|no-debugger|no-explicit-any|eslint-no-debugger|typescript-eslint-no-explicit-any)\b/g)) {
      rules.add(match[0]);
    }
    if (combined.includes("debugger")) rules.add(WORKTREE_RULE_ID);
  } catch {
    // Non-JSON hook stdout ignored.
  }
  return [...rules];
}

async function runHookProcess(
  host: HookHostKind,
  worktree: string,
  env: Record<string, string>,
  payload: Record<string, unknown>,
  sessionId: string,
  turn: number,
  samples: HookSample[],
): Promise<HookSample> {
  const hookScript = host === "claude-code" ? CLAUDE_HOOK : CODEX_HOOK;
  const start = performance.now();
  const child = spawn(process.execPath, [hookScript], {
    cwd: worktree,
    env: host === "claude-code" ? { ...env, CLAUDE_PROJECT_DIR: worktree, CLAUDE_PLUGIN_ROOT: ROOT } : env,
    stdio: ["pipe", "pipe", "pipe"],
    timeout: HOOK_TIMEOUT_MS,
  });
  child.stdin.end(JSON.stringify(payload));
  const [stdout, stderr, [code]] = await Promise.all([
    readStream(child.stdout),
    readStream(child.stderr),
    once(child, "close") as Promise<[number | null]>,
  ]);
  const end = performance.now();
  const sample: HookSample = {
    sessionId,
    event: String(payload.hook_event_name),
    turn,
    start,
    end,
    ms: end - start,
    earlierOpen: 0,
    status: code,
    stdout,
    stderr,
    deliveredRules: extractDeliveredRules(stdout),
  };
  samples.push(sample);
  return sample;
}

function computeEarlierOpen(samples: HookSample[]): void {
  const bySession = new Map<string, HookSample[]>();
  for (const s of samples) {
    const list = bySession.get(s.sessionId) ?? [];
    list.push(s);
    bySession.set(s.sessionId, list);
  }
  for (const list of bySession.values()) {
    list.sort((a, b) => a.start - b.start);
    for (let i = 0; i < list.length; i += 1) {
      const cur = list[i]!;
      let open = 0;
      for (let j = 0; j < i; j += 1) {
        if (list[j]!.end > cur.start) open += 1;
      }
      cur.earlierOpen = open;
    }
  }
}

function hookPayload(
  host: HookHostKind,
  sessionId: string,
  worktree: string,
  transcriptPath: string,
  fields: Record<string, unknown>,
): Record<string, unknown> {
  if (host === "claude-code") {
    return {
      session_id: sessionId,
      transcript_path: transcriptPath,
      cwd: worktree,
      permission_mode: "default",
      ...fields,
    };
  }
  return {
    session_id: sessionId,
    transcript_path: transcriptPath,
    cwd: worktree,
    model: "gpt-5-codex",
    ...fields,
  };
}

function deliveryRulesList(deliveries: readonly AdapterDelivery[]): string[] {
  const rules = new Set<string>();
  for (const d of deliveries) {
    for (const id of d.ruleIds) rules.add(id);
    if (d.content.includes("debugger")) rules.add(WORKTREE_RULE_ID);
  }
  return [...rules];
}

function adapterEventFor(
  host: HookHostKind,
  sessionId: string,
  worktree: string,
  fields: Record<string, unknown>,
  seq: number,
): AdapterEvent {
  const session = { host, sessionId, cwd: worktree };
  const hook = String(fields.hook_event_name);
  const id = `${sessionId}:sock:${seq}:${hook}`;
  if (hook === "SessionStart") return { kind: "session-start", eventId: id, session };
  if (hook === "SessionEnd") return { kind: "session-end", eventId: id, sessionId, session };
  if (hook === "UserPromptSubmit") return { kind: "user-prompt", eventId: id, sessionId, session, text: String(fields.prompt ?? "") };
  if (hook === "Stop") return { kind: "turn-end", eventId: id, sessionId, session, text: String(fields.last_assistant_message ?? "") };
  if (hook === "PreToolUse") {
    const toolName = String(fields.tool_name);
    const input = (fields.tool_input ?? {}) as Record<string, unknown>;
    const filePath = typeof input.file_path === "string" ? input.file_path : undefined;
    const effect =
      toolName === "Write" || toolName === "Edit"
        ? { kind: "edit" as const, files: filePath === undefined ? [] : [filePath] }
        : toolName === "Read"
          ? { kind: "read" as const }
          : { kind: "other" as const };
    const agentId = typeof fields.agent_id === "string" ? fields.agent_id : undefined;
    return {
      kind: "call",
      eventId: id,
      sessionId,
      session,
      toolCallId: String(fields.tool_use_id),
      toolName,
      input,
      effect,
      ...(agentId === undefined ? {} : { agentId }),
    };
  }
  return {
    kind: "result",
    eventId: id,
    sessionId,
    session,
    toolCallId: String(fields.tool_use_id),
    toolName: String(fields.tool_name),
    output: fields.tool_response ?? "ok",
  };
}

async function runSocketEvent(
  daemon: DaemonHandle,
  host: HookHostKind,
  worktree: string,
  env: Record<string, string>,
  fields: Record<string, unknown>,
  sessionId: string,
  turn: number,
  seq: number,
  samples: HookSample[],
): Promise<HookSample> {
  const event = adapterEventFor(host, sessionId, worktree, fields, seq);
  const start = performance.now();
  let status = 0;
  let stdout = "";
  let stderr = "";
  let deliveredRules: string[] = [];
  try {
    const deliveries = await ingestEngineEvent(
      { socketPath: daemon.kernelSocketPath, accessToken: daemon.accessToken },
      event,
      {
        storageRoot: join(worktree, ".rerail", "sessions"),
        modelPath: env.RERAIL_MODEL_PATH ?? join(ROOT, "model"),
        databasePath: join(dirname(daemon.stateFile), "rerail.sqlite"),
        workspaceRoot: worktree,
      },
    );
    stdout = deliveries.map((d) => d.content).join("\n");
    deliveredRules = deliveryRulesList(deliveries);
  } catch (error) {
    status = 1;
    stderr = error instanceof Error ? error.message : String(error);
  }
  const end = performance.now();
  const sample: HookSample = {
    sessionId,
    event: String(fields.hook_event_name),
    turn,
    start,
    end,
    ms: end - start,
    earlierOpen: 0,
    status,
    stdout,
    stderr,
    deliveredRules,
  };
  samples.push(sample);
  return sample;
}

async function runSessionWorkload(
  daemon: DaemonHandle,
  host: HookHostKind,
  mode: TransportMode,
  sessionIndex: number,
  worktree: string,
  transcriptDir: string,
  env: Record<string, string>,
  turns: number,
  turnMs: number,
  samples: HookSample[],
  expectations: TurnExpectation[],
): Promise<void> {
  const sessionId = `bench-s${sessionIndex}`;
  const transcriptPath = join(transcriptDir, `${sessionId}.jsonl`);
  let seq = 0;
  const fire = (turn: number, fields: Record<string, unknown>) =>
    mode === "socket"
      ? runSocketEvent(daemon, host, worktree, env, fields, sessionId, turn, ++seq, samples)
      : runHookProcess(host, worktree, env, hookPayload(host, sessionId, worktree, transcriptPath, fields), sessionId, turn, samples);

  await fire(-1, { hook_event_name: "SessionStart", source: "startup", ...(host === "claude-code" ? { model: "claude-sonnet-4-5" } : {}) });

  // Track previous Stop promise so when a turn overruns turnMs (or parallel subagent hooks fire during Stop),
  // we do not artificially hide session serialization behind sequential awaiting in the client harness.
  let priorStop: Promise<HookSample> = Promise.resolve({} as HookSample);
  const backgroundHooks: Promise<HookSample>[] = [];

  for (let turn = 0; turn < turns; turn += 1) {
    const turnStarted = performance.now();
    const promptFields =
      host === "claude-code"
        ? { hook_event_name: "UserPromptSubmit", prompt_id: `p-${sessionIndex}-${turn}`, prompt: `Implement feature ${turn} cleanly.` }
        : { hook_event_name: "UserPromptSubmit", turn_id: `p-${sessionIndex}-${turn}`, prompt: `Implement feature ${turn} cleanly.` };
    await fire(turn, promptFields);

    // 1) Primary edit introducing a deterministic default-on violation (`debugger;`).
    const relFile = `src/bench-s${sessionIndex}-t${turn}.ts`;
    const absFile = join(worktree, relFile);
    const badText = `// Bench session ${sessionIndex} turn ${turn}\nexport function benchRun_${sessionIndex}_${turn}(x: number): number {\n  debugger;\n  return x + ${turn};\n}\n`;
    const editToolId = `toolu_edit_${sessionIndex}_${turn}`;
    const writeInput = { file_path: absFile, content: badText };

    if (host === "claude-code") {
      await fire(turn, { hook_event_name: "PreToolUse", tool_name: "Write", tool_use_id: editToolId, tool_input: writeInput });
      mkdirSync(dirname(absFile), { recursive: true });
      writeFileSync(absFile, badText);
      const editPost = fire(turn, {
        hook_event_name: "PostToolUse",
        tool_name: "Write",
        tool_use_id: editToolId,
        tool_input: writeInput,
        tool_response: { type: "create", filePath: absFile, content: badText, structuredPatch: [], originalFile: null },
      });

      // 2) Parallel tool burst (3 concurrent Read calls + 1 Edit) fired while editPost is in flight,
      // mirroring Claude Code's parallel tool execution and exercising earlierOpen >= 3.
      const parallelBurst: Promise<HookSample>[] = [editPost];
      const readTargets = ["package.json", "tsconfig.json", relFile];
      for (let r = 0; r < readTargets.length; r += 1) {
        const readId = `toolu_read_${sessionIndex}_${turn}_${r}`;
        const readInput = { file_path: join(worktree, readTargets[r]!) };
        parallelBurst.push(
          (async () => {
            await delay(10 * (r + 1));
            await fire(turn, { hook_event_name: "PreToolUse", tool_name: "Read", tool_use_id: readId, tool_input: readInput });
            return await fire(turn, {
              hook_event_name: "PostToolUse",
              tool_name: "Read",
              tool_use_id: readId,
              tool_input: readInput,
              tool_response: { content: "ok" },
            });
          })(),
        );
      }
      await Promise.all(parallelBurst);
    } else {
      const cmd = `node -e "require('node:fs').writeFileSync(${JSON.stringify(absFile)}, ${JSON.stringify(badText)})"`;
      await fire(turn, { hook_event_name: "PreToolUse", tool_name: "Bash", tool_use_id: editToolId, tool_input: { command: cmd } });
      mkdirSync(dirname(absFile), { recursive: true });
      writeFileSync(absFile, badText);
      const editPost = fire(turn, {
        hook_event_name: "PostToolUse",
        tool_name: "Bash",
        tool_use_id: editToolId,
        tool_input: { command: cmd },
        tool_response: { stdout: "", stderr: "", exitCode: 0 },
      });
      const readBurst: Promise<HookSample>[] = [editPost];
      for (let r = 0; r < 3; r += 1) {
        const readId = `toolu_read_${sessionIndex}_${turn}_${r}`;
        readBurst.push(
          (async () => {
            await delay(10 * (r + 1));
            await fire(turn, { hook_event_name: "PreToolUse", tool_name: "Read", tool_use_id: readId, tool_input: { file_path: join(worktree, "package.json") } });
            return await fire(turn, {
              hook_event_name: "PostToolUse",
              tool_name: "Read",
              tool_use_id: readId,
              tool_input: { file_path: join(worktree, "package.json") },
              tool_response: "ok",
            });
          })(),
        );
      }
      await Promise.all(readBurst);
    }

    expectations.push({
      sessionId,
      turn,
      file: relFile,
      expectedRule: WORKTREE_RULE_ID,
      deliveredAtTurn: null,
      deliveredAtEvent: null,
    });

    // 3) Stop hook for this turn, plus realistic concurrent same-session subagent/tool activity arriving right after Stop starts.
    const stopFields =
      host === "claude-code"
        ? { hook_event_name: "Stop", prompt_id: `p-${sessionIndex}-${turn}`, stop_hook_active: false, last_assistant_message: `Completed turn ${turn}.` }
        : { hook_event_name: "Stop", turn_id: `p-${sessionIndex}-${turn}`, stop_hook_active: false, last_assistant_message: `Completed turn ${turn}.` };
    const thisStop = fire(turn, stopFields);
    priorStop = thisStop;

    if (host === "claude-code") {
      // Simulate 3 concurrent tool hooks arriving on this session while Stop may still be waiting (subagent or overlapping turn).
      for (let k = 0; k < 3; k += 1) {
        const subId = `toolu_during_stop_${sessionIndex}_${turn}_${k}`;
        backgroundHooks.push(
          (async () => {
            await delay(15 + k * 15);
            return await fire(turn, {
              hook_event_name: "PreToolUse",
              agent_id: `sub-${sessionIndex}`,
              tool_name: "Read",
              tool_use_id: subId,
              tool_input: { file_path: join(worktree, "package.json") },
            });
          })(),
        );
      }
    }

    // Pace to turnMs: if Stop is still running past turnMs, the next turn's prompt starts anyway (measuring T2 contention behind Stop).
    const remaining = turnMs - (performance.now() - turnStarted);
    if (remaining > 0) {
      await Promise.race([thisStop, delay(remaining)]);
    }
    const afterWait = turnMs - (performance.now() - turnStarted);
    if (afterWait > 0) await delay(afterWait);
  }

  await priorStop;
  await Promise.all(backgroundHooks);

  // Follow-up probe event after the last turn so any finding held past Stop can be delivered and accounted for.
  const probeTurn = turns;
  const probePrompt =
    host === "claude-code"
      ? { hook_event_name: "UserPromptSubmit", prompt_id: `p-${sessionIndex}-probe`, prompt: "Verify findings." }
      : { hook_event_name: "UserPromptSubmit", turn_id: `p-${sessionIndex}-probe`, prompt: "Verify findings." };
  await fire(probeTurn, probePrompt);
  await fire(probeTurn, {
    hook_event_name: "PreToolUse",
    tool_name: "Read",
    tool_use_id: `toolu_probe_${sessionIndex}`,
    tool_input: { file_path: join(worktree, "package.json") },
  });
  await fire(probeTurn, {
    hook_event_name: "PostToolUse",
    tool_name: "Read",
    tool_use_id: `toolu_probe_${sessionIndex}`,
    tool_input: { file_path: join(worktree, "package.json") },
    tool_response: { content: "ok" },
  });

  if (host === "claude-code") {
    await fire(probeTurn, { hook_event_name: "SessionEnd", reason: "other" });
  }
}

function evaluateFindings(samples: readonly HookSample[], expectations: TurnExpectation[]): ScenarioSummary["findings"] {
  const bySession = new Map<string, HookSample[]>();
  for (const s of samples) {
    const list = bySession.get(s.sessionId) ?? [];
    list.push(s);
    bySession.set(s.sessionId, list);
  }
  for (const list of bySession.values()) list.sort((a, b) => a.end - b.end);

  let deliveredSameTurn = 0;
  let deliveredNextEvent = 0;
  let deliveredLate = 0;
  let missing = 0;

  for (const exp of expectations) {
    const sessionHooks = bySession.get(exp.sessionId) ?? [];
    const match = sessionHooks.find(
      (h) => h.turn >= exp.turn && h.stdout.includes(exp.file) && h.deliveredRules.includes(exp.expectedRule),
    );
    if (match === undefined) {
      missing += 1;
      continue;
    }
    exp.deliveredAtTurn = match.turn;
    exp.deliveredAtEvent = match.event;
    if (match.turn === exp.turn) {
      deliveredSameTurn += 1;
    } else if (match.turn === exp.turn + 1 && (match.event === "UserPromptSubmit" || match.event === "PreToolUse" || match.event === "PostToolUse")) {
      deliveredNextEvent += 1;
    } else {
      deliveredLate += 1;
    }
  }
  return {
    expected: expectations.length,
    deliveredSameTurn,
    deliveredNextEvent,
    deliveredLate,
    missing,
    details: expectations,
  };
}

function extractSlowDaemonLines(logPath: string): string[] {
  if (!existsSync(logPath)) return [];
  const text = readFileSync(logPath, "utf8");
  return text
    .split(/\r?\n/)
    .filter((line) => line.includes("waited") || line.includes("hook event") || line.includes("RERAIL_TIMELINE"))
    .slice(0, 40);
}

const QUERY_AUDIT_SCRIPT = `
import { openRerailDatabase } from ${JSON.stringify(pathToFileURL(ENGINE_INDEX).href)};
const dbPath = process.env.BENCH_DB;
const targetFile = process.env.BENCH_FILE;
const db = openRerailDatabase(dbPath, { readonly: true });
try {
  const rows = db.$client.prepare("SELECT audit_id, violations_json FROM audits WHERE status = 'completed' ORDER BY started_at ASC").all();
  const pages = db.$client.prepare("SELECT audit_id, violations_json FROM audit_result_pages ORDER BY page_index ASC").all();
  const byAudit = new Map();
  for (const p of pages) {
    const list = byAudit.get(p.audit_id) ?? [];
    list.push(p.violations_json);
    byAudit.set(p.audit_id, list);
  }
  const rules = new Set();
  for (const row of rows) {
    for (const json of [row.violations_json, ...(byAudit.get(row.audit_id) ?? [])]) {
      if (!json) continue;
      for (const v of JSON.parse(json)) {
        if (v.path && v.path.replaceAll("\\\\", "/").endsWith(targetFile)) rules.add(v.ruleId);
      }
    }
  }
  process.stdout.write(JSON.stringify([...rules].sort()));
} finally {
  db.$client.close();
}
`;

async function queryViolationsForFile(dbPath: string, relFile: string, env: Record<string, string>): Promise<string[]> {
  const { stdout } = await runAsync(process.execPath, ["--input-type=module", "-e", QUERY_AUDIT_SCRIPT], {
    env: { ...env, BENCH_DB: dbPath, BENCH_FILE: relFile.replaceAll("\\", "/") },
  });
  return JSON.parse(stdout) as string[];
}

async function runSecondWriterCase(corpusDir: string, options: Options): Promise<SecondWriterSummary> {
  const root = realpathSync(mkdtempSync(join(tmpdir(), "rerail-hook-lat-sw-")));
  const rerailHome = join(root, "home");
  const transcriptDir = join(root, "transcripts");
  mkdirSync(rerailHome, { recursive: true });
  mkdirSync(transcriptDir, { recursive: true });
  const env: Record<string, string> = {
    ...inheritedEnv(),
    RERAIL_HOME: rerailHome,
    ...(options.timeline ? { RERAIL_TIMELINE: process.env.RERAIL_TIMELINE ?? "sections" } : {}),
  };

  let daemon: DaemonHandle | undefined;
  try {
    const { main, worktrees } = makeRepoWithWorktrees(root, corpusDir, 1, env);
    await setUpHome(main, env);
    daemon = await startDaemon(env, root, rerailHome, main);

    const wt = worktrees[0]!;
    const samples: HookSample[] = [];
    const sessionId = "bench-second-writer";
    const transcriptPath = join(transcriptDir, `${sessionId}.jsonl`);
    const fire = (turn: number, fields: Record<string, unknown>) =>
      runHookProcess("claude-code", wt, env, hookPayload("claude-code", sessionId, wt, transcriptPath, fields), sessionId, turn, samples);

    await fire(-1, { hook_event_name: "SessionStart", source: "startup", model: "claude-sonnet-4-5" });
    await fire(0, { hook_event_name: "UserPromptSubmit", prompt_id: "sw-p0", prompt: "Warm session." });

    // Edit one file via hook first so session evaluator and watches are active.
    const watchedRel = "src/second-writer-target.ts";
    const watchedAbs = join(wt, watchedRel);
    const cleanText = "export function cleanHelper(n: number): number {\n  return n + 1;\n}\n";
    await fire(0, { hook_event_name: "PreToolUse", tool_name: "Write", tool_use_id: "sw-t0", tool_input: { file_path: watchedAbs, content: cleanText } });
    writeFileSync(watchedAbs, cleanText);
    await fire(0, {
      hook_event_name: "PostToolUse",
      tool_name: "Write",
      tool_use_id: "sw-t0",
      tool_input: { file_path: watchedAbs, content: cleanText },
      tool_response: { type: "create", filePath: watchedAbs, content: cleanText, structuredPatch: [], originalFile: null },
    });
    await fire(0, { hook_event_name: "Stop", prompt_id: "sw-p0", stop_hook_active: false, last_assistant_message: "Done." });

    // External second process edits the watched file completely outside any hook.
    const externalText = "export function cleanHelper(n: any): any {\n  debugger;\n  return n + 1;\n}\n";
    const writer = spawnSync(
      process.execPath,
      ["-e", `require('node:fs').writeFileSync(${JSON.stringify(watchedAbs)}, ${JSON.stringify(externalText)})`],
      { cwd: wt, encoding: "utf8" },
    );
    if (writer.status !== 0) throw new Error(`external writer failed: ${writer.stderr}`);

    // Next turn triggers source walk / checkpoint so Rerail discovers the external edit.
    await delay(100);
    await fire(1, { hook_event_name: "UserPromptSubmit", prompt_id: "sw-p1", prompt: "Check repository state." });
    await fire(1, { hook_event_name: "Stop", prompt_id: "sw-p1", stop_hook_active: false, last_assistant_message: "Checked." });
    await delay(500);

    const dbPath = join(rerailHome, "rerail.sqlite");
    const daemonAuditedViolations = await queryViolationsForFile(dbPath, watchedRel, env);

    // Compare against a fresh full analysis in a clean Rerail home over the exact same edited file.
    const freshRoot = realpathSync(mkdtempSync(join(tmpdir(), "rerail-hook-lat-fresh-")));
    const freshHome = join(freshRoot, "home");
    mkdirSync(freshHome, { recursive: true });
    const freshEnv: Record<string, string> = { ...inheritedEnv(), RERAIL_HOME: freshHome };
    let freshDaemon: DaemonHandle | undefined;
    let freshAnalysisViolations: string[] = [];
    try {
      const freshRepo = makeRepoWithWorktrees(freshRoot, corpusDir, 1, freshEnv);
      await setUpHome(freshRepo.main, freshEnv);
      freshDaemon = await startDaemon(freshEnv, freshRoot, freshHome, freshRepo.main);
      const freshWt = freshRepo.worktrees[0]!;
      const freshAbs = join(freshWt, watchedRel);
      const freshSamples: HookSample[] = [];
      const freshId = "bench-fresh";
      const freshTranscript = join(freshRoot, "fresh.jsonl");
      const fireFresh = (fields: Record<string, unknown>) =>
        runHookProcess("claude-code", freshWt, freshEnv, hookPayload("claude-code", freshId, freshWt, freshTranscript, fields), freshId, 0, freshSamples);
      await fireFresh({ hook_event_name: "SessionStart", source: "startup", model: "claude-sonnet-4-5" });
      await fireFresh({ hook_event_name: "PreToolUse", tool_name: "Write", tool_use_id: "f-t0", tool_input: { file_path: freshAbs, content: externalText } });
      writeFileSync(freshAbs, externalText);
      await fireFresh({
        hook_event_name: "PostToolUse",
        tool_name: "Write",
        tool_use_id: "f-t0",
        tool_input: { file_path: freshAbs, content: externalText },
        tool_response: { type: "create", filePath: freshAbs, content: externalText, structuredPatch: [], originalFile: null },
      });
      await fireFresh({ hook_event_name: "Stop", prompt_id: "f-p0", stop_hook_active: false, last_assistant_message: "Done." });
      await delay(500);
      freshAnalysisViolations = await queryViolationsForFile(join(freshHome, "rerail.sqlite"), watchedRel, freshEnv);
    } finally {
      if (freshDaemon !== undefined) await stopDaemon(freshDaemon);
      if (!options.keep) rmSync(freshRoot, { recursive: true, force: true });
    }

    return {
      externalFile: watchedRel,
      daemonAuditedViolations,
      freshAnalysisViolations,
      matched:
        freshAnalysisViolations.length > 0 &&
        JSON.stringify(daemonAuditedViolations) === JSON.stringify(freshAnalysisViolations),
    };
  } finally {
    if (daemon !== undefined) await stopDaemon(daemon);
    if (!options.keep) rmSync(root, { recursive: true, force: true });
  }
}

async function runScenario(corpusDir: string, sessionCount: number, options: Options): Promise<ScenarioSummary> {
  const root = realpathSync(mkdtempSync(join(tmpdir(), `rerail-hook-lat-s${sessionCount}-`)));
  const rerailHome = join(root, "home");
  const transcriptDir = join(root, "transcripts");
  mkdirSync(rerailHome, { recursive: true });
  mkdirSync(transcriptDir, { recursive: true });

  const env: Record<string, string> = {
    ...inheritedEnv(),
    RERAIL_HOME: rerailHome,
    ...(options.timeline ? { RERAIL_TIMELINE: process.env.RERAIL_TIMELINE ?? "sections" } : {}),
  };

  let daemon: DaemonHandle | undefined;
  try {
    const { main, worktrees } = makeRepoWithWorktrees(root, corpusDir, sessionCount, env);
    await setUpHome(main, env);
    daemon = await startDaemon(env, root, rerailHome, main);

    const samples: HookSample[] = [];
    const expectations: TurnExpectation[] = [];
    const runningDaemon = daemon;
    await Promise.all(
      worktrees.map((wt, idx) =>
        runSessionWorkload(runningDaemon, options.host, options.mode, idx, wt, transcriptDir, env, options.turns, options.turnMs, samples, expectations),
      ),
    );

    computeEarlierOpen(samples);

    const byKind: Record<string, KindStats> = {};
    const kinds = [...new Set(samples.map((s) => s.event))].sort();
    for (const kind of kinds) {
      byKind[kind] = summarize(samples.filter((s) => s.event === kind).map((s) => s.ms));
    }

    const open0Values = samples.filter((s) => s.earlierOpen === 0).map((s) => s.ms);
    const open3Values = samples.filter((s) => s.earlierOpen >= 3).map((s) => s.ms);
    const findings = evaluateFindings(samples, expectations);
    const daemonLogSlowLines = extractSlowDaemonLines(daemon.logPath);

  const hookFailuresPath = join(rerailHome, "hook-failures.jsonl");
  const hookFailureCount = existsSync(hookFailuresPath)
    ? readFileSync(hookFailuresPath, "utf8").split(/\r?\n/).filter((line) => line.trim() !== "").length
    : 0;

    return {
      sessionCount,
      host: options.host,
      totalHooks: samples.length,
      failedHooks: samples.filter((s) => s.status !== 0).length + hookFailureCount,
      allHooks: summarize(samples.map((s) => s.ms)),
      byKind,
      open0: open0Values.length > 0 ? summarize(open0Values) : null,
      open3Plus: open3Values.length > 0 ? summarize(open3Values) : null,
      findings,
      daemonLogSlowLines,
    };
  } finally {
    if (daemon !== undefined) await stopDaemon(daemon);
    if (!options.keep) rmSync(root, { recursive: true, force: true });
  }
}

function printScenario(summary: ScenarioSummary): void {
  console.log(`\n=== ${summary.sessionCount} session(s) [${summary.host}] (${summary.totalHooks} hooks, ${summary.failedHooks} failed) ===`);
  console.log(`  All hooks:       p50=${summary.allHooks.p50} ms  p95=${summary.allHooks.p95} ms  max=${summary.allHooks.max} ms`);
  for (const [kind, stats] of Object.entries(summary.byKind)) {
    console.log(`  ${kind.padEnd(17)} n=${String(stats.count).padEnd(4)} p50=${stats.p50} ms  p95=${stats.p95} ms  max=${stats.max} ms`);
  }
  if (summary.open0 !== null) {
    console.log(`  earlierOpen=0:   n=${String(summary.open0.count).padEnd(4)} p50=${summary.open0.p50} ms  p95=${summary.open0.p95} ms  max=${summary.open0.max} ms`);
  }
  if (summary.open3Plus !== null) {
    console.log(`  earlierOpen>=3:  n=${String(summary.open3Plus.count).padEnd(4)} p50=${summary.open3Plus.p50} ms  p95=${summary.open3Plus.p95} ms  max=${summary.open3Plus.max} ms`);
  }
  const f = summary.findings;
  console.log(`  Findings (T4):   expected=${f.expected} sameTurn=${f.deliveredSameTurn} nextEvent=${f.deliveredNextEvent} late=${f.deliveredLate} missing=${f.missing}`);
  if (summary.daemonLogSlowLines.length > 0) {
    console.log(`  Daemon slow/timeline lines (${summary.daemonLogSlowLines.length}):`);
    for (const line of summary.daemonLogSlowLines.slice(0, 10)) console.log(`    ${line}`);
  }
}

async function main(): Promise<void> {
  checkBuilt();
  const options = parseArgs(process.argv.slice(2));
  const corpusRoot = realpathSync(mkdtempSync(join(tmpdir(), "rerail-hook-lat-corpus-")));
  const corpusDir = join(corpusRoot, CORPUS_NAME);
  try {
    exportCorpus(corpusDir);
    const scenarios: ScenarioSummary[] = [];
    for (const count of options.sessions) {
      const summary = await runScenario(corpusDir, count, options);
      scenarios.push(summary);
      printScenario(summary);
    }
    const secondWriter = await runSecondWriterCase(corpusDir, options);
    console.log(
      `\n=== Second-writer parity ===\n  file=${secondWriter.externalFile} daemon=${JSON.stringify(secondWriter.daemonAuditedViolations)} fresh=${JSON.stringify(secondWriter.freshAnalysisViolations)} matched=${String(secondWriter.matched)}`,
    );

    const s1 = scenarios.find((s) => s.sessionCount === 1);
    const s8 = scenarios.find((s) => s.sessionCount === 8) ?? scenarios.at(-1);
    const open3All = scenarios.map((s) => s.open3Plus).filter((x): x is KindStats => x !== null);
    const worstOpen3P95 = open3All.length > 0 ? Math.max(...open3All.map((x) => x.p95)) : 0;
    const totalMissing = scenarios.reduce((sum, s) => sum + s.findings.missing, 0);
    const totalLate = scenarios.reduce((sum, s) => sum + s.findings.deliveredLate, 0);

    const targetVerdicts = {
      T1_stop_8s_p95: s8?.byKind.Stop?.p95 ?? null,
      T1_stop_8s_max: s8?.byKind.Stop?.max ?? null,
      T1_met: (s8?.byKind.Stop?.p95 ?? Infinity) <= TARGETS.t1StopP95Ms && (s8?.byKind.Stop?.max ?? Infinity) <= TARGETS.t1StopMaxMs,
      T2_open3_p95: worstOpen3P95,
      T2_met: open3All.length > 0 && worstOpen3P95 <= TARGETS.t2Open3P95Ms,
      T3_1s_all_p95: s1?.allHooks.p95 ?? null,
      T3_met: s1 !== undefined && s1.allHooks.p95 <= TARGETS.t3OneSessionAllP95Ms,
      T4_missing: totalMissing,
      T4_late: totalLate,
      T4_met: totalMissing === 0 && totalLate === 0,
      second_writer_met: secondWriter.matched,
    };

    console.log("\n=== Target verdicts ===");
    console.log(JSON.stringify(targetVerdicts, null, 2));

    const output = {
      commit: spawnSync("git", ["-C", ROOT, "rev-parse", "--short", "HEAD"], { encoding: "utf8" }).stdout.trim(),
      platform: process.platform,
      node: process.version,
      options,
      scenarios,
      secondWriter,
      targetVerdicts,
    };
    if (options.jsonPath !== undefined) {
      writeFileSync(options.jsonPath, `${JSON.stringify(output, null, 2)}\n`);
    }
    if (options.assert) {
      const ok =
        targetVerdicts.T1_met &&
        targetVerdicts.T2_met &&
        targetVerdicts.T3_met &&
        targetVerdicts.T4_met &&
        targetVerdicts.second_writer_met;
      if (!ok) process.exitCode = 1;
    }
  } finally {
    if (!options.keep) rmSync(corpusRoot, { recursive: true, force: true });
  }
}

await main();
