// Cross-platform hook-latency harness for Rerail (Linux, macOS, Windows 11 under Node and Git Bash).
// Uses no /proc, no ps, and no SIGUSR2.

import { type ChildProcess, execFile, spawn, spawnSync } from "node:child_process";
import { once } from "node:events";
import { closeSync, existsSync, mkdirSync, mkdtempSync, openSync, readdirSync, readFileSync, realpathSync, rmSync, statSync, writeFileSync } from "node:fs";
import { availableParallelism, tmpdir } from "node:os";
import { dirname, join, relative, resolve } from "node:path";
import { DatabaseSync } from "node:sqlite";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath, pathToFileURL } from "node:url";
import { promisify } from "node:util";

import { DEV_CLOSE_UNUSED_RUNTIMES_PATH } from "../../src/daemon/index.js";
import { type AuditFailure, isCoverageGap } from "../../src/engine/index.js";
import { DAEMON_ACCESS_HEADER } from "../../src/runtime/index.js";

export const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..");
export const CLAUDE_HOOK = join(ROOT, "dist", "hosts", "claude", "claude-hook.js");

const DAEMON_START_TIMEOUT_MS = 120_000;
const DAEMON_STOP_TIMEOUT_MS = 10_000;
const HOOK_TIMEOUT_MS = 120_000;
const HEALTH_POLL_MS = 100;

const execFileAsync = promisify(execFile);

export interface Launch {
  via: "dist" | "tsx";
  node: string[];
  daemonEntry: string;
  engineModule: string;
  runtimeModule: string;
}

export interface DaemonHandle {
  child: ChildProcess;
  pid: number;
  origin: string;
  accessToken: string;
  kernelSocketPath: string;
  stateFile: string;
  logPath: string;
  exited: string | null;
}

export interface HookInvocation {
  event: string;
  turn: number;
  toolName?: string | undefined;
  filePath?: string | undefined;
  start: number;
  end: number;
  ms: number;
  status: number | null;
  stdout: string;
  stderr: string;
  additionalContext: string;
  systemMessage: string;
}

export interface LatencyStats {
  count: number;
  p50: number;
  p95: number;
  max: number;
}

export interface AuditRow {
  auditId: string;
  sessionId: string | null;
  workspaceRoot: string;
  scope: string;
  mode: string;
  revision: number;
  paths: string[];
  ruleIds: string[];
  startedAt: number;
  finishedAt: number | null;
  status: string;
  violations: { ruleId?: string; path?: string; code?: string; span?: { startLine?: number } }[];
  failures: AuditFailure[];
}

export function toPosix(path: string): string {
  return path.replaceAll("\\", "/");
}

/** Normalizes a checkout root across Windows extended prefixes, slashes, and drive-letter casing. */
export function normalizeRoot(path: string, platform: NodeJS.Platform = process.platform): string {
  const stripped = path.replace(/^\\\\\?\\/u, "");
  const posix = toPosix(stripped).replace(/\/+$/u, "");
  return platform === "win32" ? posix.toLowerCase() : posix;
}

export function round(value: number, places = 1): number {
  const factor = 10 ** places;
  return Math.round(value * factor) / factor;
}

export function percentile(values: readonly number[], p: number): number {
  if (values.length === 0) return 0;
  const sorted = [...values].sort((a, b) => a - b);
  const index = Math.min(sorted.length - 1, Math.max(0, Math.ceil((p / 100) * sorted.length) - 1));
  return sorted[index]!;
}

export function summarizeLatencies(values: readonly number[]): LatencyStats {
  if (values.length === 0) return { count: 0, p50: 0, p95: 0, max: 0 };
  return {
    count: values.length,
    p50: round(percentile(values, 50)),
    p95: round(percentile(values, 95)),
    max: round(Math.max(...values)),
  };
}

/** Caller environment without Rerail/Claude session variables, keeping explicit engine/model overrides if set. */
export function cleanEnv(extra: Record<string, string> = {}): Record<string, string> {
  const extraUpper = new Set(Object.keys(extra).map((k) => k.toUpperCase()));
  const env: Record<string, string> = {};
  for (const [key, value] of Object.entries(process.env)) {
    if (value === undefined) continue;
    const upper = key.toUpperCase();
    if (extraUpper.has(upper)) continue;
    if (upper === "RERAIL_ENGINE_PATH" || upper === "RERAIL_MODEL_PATH") {
      env[key] = value;
      continue;
    }
    if (!upper.startsWith("RERAIL_") && !upper.startsWith("SHIPBAR_") && !upper.startsWith("CLAUDE_")) {
      env[key] = value;
    }
  }
  return { ...env, ...extra };
}

function newestMtime(dir: string): number {
  let newest = 0;
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const full = join(dir, entry.name);
    newest = Math.max(newest, entry.isDirectory() ? newestMtime(full) : statSync(full).mtimeMs);
  }
  return newest;
}

export function resolveLaunch(): { launch: Launch; notes: string[] } {
  const sources = newestMtime(join(ROOT, "src"));
  const builtDaemon = join(ROOT, "dist", "cli", "daemon-entry.js");
  const fresh = existsSync(builtDaemon) && statSync(builtDaemon).mtimeMs >= sources;
  if (!existsSync(CLAUDE_HOOK)) {
    throw new Error(`${relative(ROOT, CLAUDE_HOOK)} is missing: run npm run build:ts && npm run build:claude`);
  }
  const notes: string[] = [
    fresh
      ? "daemon: dist/cli/daemon-entry.js"
      : `daemon: src/cli/daemon-entry.ts via tsx (${existsSync(builtDaemon) ? "dist is older than src" : "dist missing"})`,
  ];
  if (statSync(CLAUDE_HOOK).mtimeMs < sources) {
    notes.push(`hook: ${relative(ROOT, CLAUDE_HOOK)} is older than src/; run npm run build:claude`);
  }
  const launch: Launch = fresh
    ? {
        via: "dist",
        node: [],
        daemonEntry: builtDaemon,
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

export function gitSync(cwd: string, env: Record<string, string>, ...args: string[]): void {
  const result = spawnSync("git", ["-c", "commit.gpgsign=false", ...args], { cwd, env, encoding: "utf8" });
  if (result.status !== 0) {
    throw new Error(`git ${args.join(" ")}: ${(result.stderr || result.stdout || "").trim()}`);
  }
}

export function makeTempRoot(prefix: string): string {
  return realpathSync(mkdtempSync(join(tmpdir(), prefix)));
}

export async function removeDirWithRetry(dir: string): Promise<void> {
  for (let attempt = 0; attempt < 8; attempt += 1) {
    try {
      rmSync(dir, { recursive: true, force: true });
      return;
    } catch {
      await delay(200 * (attempt + 1));
    }
  }
  rmSync(dir, { recursive: true, force: true });
}

const SETUP_SCRIPT = `
import { existsSync, mkdirSync, readFileSync, symlinkSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
const engine = await import(process.env.HL_ENGINE);
const runtime = await import(process.env.HL_RUNTIME);
const repos = JSON.parse(process.env.HL_REPOS);
const root = process.env.HL_ROOT;
const prefix = engine.installedPacksPrefix(engine.defaultRerailHome());
const dependencies = {};
const allPacks = [...new Set(repos.flatMap((r) => r.packs))];
for (const pack of allPacks) {
  const packFolder = join(root, "packs", pack);
  const packageName = engine.rulePackPackageName(pack);
  const installed = join(prefix, "node_modules", packageName);
  mkdirSync(dirname(installed), { recursive: true });
  if (!existsSync(installed)) {
    symlinkSync(packFolder, installed, process.platform === "win32" ? "junction" : "dir");
  }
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

export async function setUpPackRepos(
  launch: Launch,
  env: Record<string, string>,
  repos: readonly { main: string; packs: readonly string[] }[],
): Promise<void> {
  await execFileAsync(process.execPath, [...launch.node, "--input-type=module", "-e", SETUP_SCRIPT], {
    cwd: repos[0]!.main,
    env: {
      ...env,
      HL_ENGINE: pathToFileURL(launch.engineModule).href,
      HL_RUNTIME: pathToFileURL(launch.runtimeModule).href,
      HL_ROOT: ROOT,
      HL_REPOS: JSON.stringify(repos),
    },
  });
}

/** Builds a Python git repository with baseline modules and `worktreeCount` linked worktrees. */
export function createPythonWorktrees(
  root: string,
  worktreeCount: number,
  env: Record<string, string>,
  baselineFiles = 60,
): { main: string; worktrees: string[] } {
  const main = join(root, "repo-python");
  mkdirSync(join(main, "app"), { recursive: true });
  writeFileSync(join(main, "pyproject.toml"), "[project]\nname = \"sample-app\"\nversion = \"0.1.0\"\n");
  writeFileSync(join(main, "app", "__init__.py"), "\"\"\"Sample package.\"\"\"\n");
  for (let i = 0; i < baselineFiles; i += 1) {
    const mod = `mod_${String(i).padStart(3, "0")}.py`;
    writeFileSync(
      join(main, "app", mod),
      [
        `def compute_${i}(value: int) -> int:`,
        `    if value < 0:`,
        `        raise ValueError("negative value")`,
        `    total = value + ${i}`,
        `    return total * 2`,
        "",
      ].join("\n"),
    );
  }
  gitSync(main, env, "init", "-q", "-b", "main");
  gitSync(main, env, "add", "-A");
  gitSync(main, env, "commit", "-qm", "initial baseline");

  const worktrees: string[] = [];
  for (let w = 0; w < worktreeCount; w += 1) {
    const wt = join(root, "worktrees", `w${w}`);
    mkdirSync(dirname(wt), { recursive: true });
    gitSync(main, env, "worktree", "add", "-q", "-b", `session-${w}`, wt);
    worktrees.push(realpathSync(wt));
  }
  return { main: realpathSync(main), worktrees };
}

function terminatePidTree(pid: number, force: boolean): void {
  if (process.platform === "win32") {
    spawnSync("taskkill", ["/pid", String(pid), "/t", ...(force ? ["/f"] : [])], { stdio: "ignore" });
    return;
  }
  try {
    process.kill(-pid, force ? "SIGKILL" : "SIGTERM");
  } catch {
    try {
      process.kill(pid, force ? "SIGKILL" : "SIGTERM");
    } catch {
      // Already exited.
    }
  }
}

export async function startDaemon(
  launch: Launch,
  env: Record<string, string>,
  root: string,
  rerailHome: string,
  cwd: string,
): Promise<DaemonHandle> {
  const stateFile = join(rerailHome, "daemon.json");
  const logPath = join(root, "daemon.log");
  const logFd = openSync(logPath, "a");
  const child = spawn(
    process.execPath,
    [...launch.node, launch.daemonEntry, "--dev", "--port", "0", "--state-file", stateFile],
    {
      cwd,
      env,
      detached: process.platform !== "win32",
      stdio: ["ignore", logFd, logFd],
      windowsHide: true,
    },
  );
  closeSync(logFd);

  const handle: DaemonHandle = {
    child,
    pid: child.pid!,
    origin: "",
    accessToken: "",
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
      if (handle.exited !== null) {
        throw new Error(`daemon exited early (${handle.exited}); log: ${logPath}`);
      }
      if (handle.origin === "" && existsSync(stateFile)) {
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
            handle.origin = new URL(state.url).origin;
            handle.accessToken = state.accessToken;
            handle.kernelSocketPath = state.kernelSocketPath;
          }
        } catch {
          // State file still being written.
        }
      }
      if (handle.origin !== "") {
        const logText = readFileSync(logPath, "utf8");
        if (logText.includes("could not read the installed rule packs")) {
          throw new Error(`daemon could not read rule packs; log: ${logPath}`);
        }
        if (/ rule packs: /.test(logText)) return handle;
      }
      await delay(HEALTH_POLL_MS);
    }
    throw new Error(`daemon did not become ready within ${DAEMON_START_TIMEOUT_MS} ms; log: ${logPath}`);
  } catch (error) {
    await stopDaemon(handle);
    throw error;
  }
}

export async function stopDaemon(daemon: DaemonHandle): Promise<void> {
  if (daemon.child.exitCode === null && daemon.child.signalCode === null) {
    const exited = once(daemon.child, "exit").catch(() => undefined);
    terminatePidTree(daemon.pid, false);
    const timer = setTimeout(() => terminatePidTree(daemon.pid, true), DAEMON_STOP_TIMEOUT_MS);
    await Promise.race([exited, delay(DAEMON_STOP_TIMEOUT_MS + 1_000)]);
    clearTimeout(timer);
  }
  terminatePidTree(daemon.pid, true);
}

export async function closeUnusedRuntimes(daemon: DaemonHandle): Promise<number> {
  const response = await fetch(`${daemon.origin}${DEV_CLOSE_UNUSED_RUNTIMES_PATH}`, {
    method: "POST",
    headers: { [DAEMON_ACCESS_HEADER]: daemon.accessToken },
  });
  if (!response.ok) return -1;
  const payload = (await response.json()) as { openRuntimes: number };
  return payload.openRuntimes;
}

async function readStream(stream: NodeJS.ReadableStream): Promise<string> {
  let out = "";
  for await (const chunk of stream) out += String(chunk);
  return out;
}

function parseHookDeliveries(stdout: string): { additionalContext: string; systemMessage: string } {
  const trimmed = stdout.trim();
  if (trimmed === "") return { additionalContext: "", systemMessage: "" };
  try {
    const parsed = JSON.parse(trimmed) as {
      hookSpecificOutput?: { additionalContext?: unknown };
      systemMessage?: unknown;
    };
    return {
      additionalContext: typeof parsed.hookSpecificOutput?.additionalContext === "string" ? parsed.hookSpecificOutput.additionalContext : "",
      systemMessage: typeof parsed.systemMessage === "string" ? parsed.systemMessage : "",
    };
  } catch {
    return { additionalContext: "", systemMessage: "" };
  }
}

export async function runClaudeHook(params: {
  sessionId: string;
  worktree: string;
  transcriptDir: string;
  env: Record<string, string>;
  turn: number;
  toolName?: string;
  filePath?: string;
  input: Record<string, unknown>;
}): Promise<HookInvocation> {
  const payload = {
    session_id: params.sessionId,
    transcript_path: join(params.transcriptDir, `${params.sessionId}.jsonl`),
    cwd: params.worktree,
    permission_mode: "default",
    ...params.input,
  };
  const start = Date.now();
  const t0 = performance.now();
  const child = spawn(process.execPath, [CLAUDE_HOOK], {
    cwd: params.worktree,
    env: { ...params.env, CLAUDE_PROJECT_DIR: params.worktree, CLAUDE_PLUGIN_ROOT: ROOT },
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
  const ms = performance.now() - t0;
  const end = Date.now();
  const { additionalContext, systemMessage } = parseHookDeliveries(stdout);
  return {
    event: String(params.input.hook_event_name),
    turn: params.turn,
    toolName: params.toolName,
    filePath: params.filePath,
    start,
    end,
    ms,
    status: code,
    stdout,
    stderr,
    additionalContext,
    systemMessage,
  };
}

export function querySql<T>(databasePath: string, sql: string, ...params: (string | number)[]): T[] {
  if (!existsSync(databasePath)) return [];
  const db = new DatabaseSync(databasePath, { readOnly: true });
  try {
    return db.prepare(sql).all(...params) as T[];
  } finally {
    db.close();
  }
}

function safeJsonArray<T>(raw: unknown): T[] {
  if (typeof raw !== "string" || raw.trim() === "") return [];
  try {
    const parsed = JSON.parse(raw) as unknown;
    return Array.isArray(parsed) ? (parsed as T[]) : [];
  } catch {
    return [];
  }
}

export function readEditAudits(databasePath: string, since: number): AuditRow[] {
  const rows = querySql<{
    audit_id: string;
    session_id: string | null;
    workspace_root: string;
    scope: string;
    mode: string;
    revision: number;
    paths_json: string;
    rule_revisions_json: string;
    started_at: number;
    finished_at: number | null;
    status: string;
    violations_json: string;
    failures_json: string;
  }>(
    databasePath,
    "SELECT audit_id, session_id, workspace_root, scope, mode, revision, paths_json, rule_revisions_json, started_at, finished_at, status, violations_json, failures_json FROM audits WHERE scope = 'ai-output' AND started_at >= ? ORDER BY started_at ASC",
    since,
  );
  const pages = querySql<{ audit_id: string; violations_json: string; failures_json: string }>(
    databasePath,
    "SELECT p.audit_id, p.violations_json, p.failures_json FROM audit_result_pages p JOIN audits a USING (audit_id) WHERE a.scope = 'ai-output' AND a.started_at >= ? ORDER BY p.page_index ASC",
    since,
  );
  const vPages = new Map<string, string[]>();
  const fPages = new Map<string, string[]>();
  for (const page of pages) {
    vPages.set(page.audit_id, [...(vPages.get(page.audit_id) ?? []), page.violations_json]);
    fPages.set(page.audit_id, [...(fPages.get(page.audit_id) ?? []), page.failures_json]);
  }
  return rows.map((row) => {
    const ruleRevs = safeJsonArray<{ ruleId?: string }>(row.rule_revisions_json);
    return {
      auditId: row.audit_id,
      sessionId: row.session_id,
      workspaceRoot: row.workspace_root,
      scope: row.scope,
      mode: row.mode,
      revision: row.revision,
      paths: safeJsonArray<string>(row.paths_json).map(toPosix),
      ruleIds: ruleRevs.flatMap((entry) => (typeof entry.ruleId === "string" ? [entry.ruleId] : [])),
      startedAt: row.started_at,
      finishedAt: row.finished_at,
      status: row.status,
      violations: [row.violations_json, ...(vPages.get(row.audit_id) ?? [])].flatMap((json) =>
        safeJsonArray<AuditRow["violations"][number]>(json),
      ),
      failures: [row.failures_json, ...(fPages.get(row.audit_id) ?? [])].flatMap((json) => safeJsonArray<AuditFailure>(json)),
    };
  });
}

export function isQueueExpiryFailure(failure: AuditFailure): boolean {
  return failure.code === "budget-exceeded" && /waited \d+ s for its turn behind/u.test(failure.message);
}

export function isCleanCompletedAudit(audit: AuditRow): boolean {
  return audit.status === "completed" && !audit.failures.some(isCoverageGap);
}

/**
 * Reconstructs file-local check queue wait latencies (ms) from audit start/finish intervals and pool worker count,
 * using no product test hooks. Expired audits count their full wait duration.
 */
export function computeFileLocalQueueStats(
  audits: readonly AuditRow[],
  targetRuleId: string,
  workerCount: number,
  runEndAt: number,
): {
  localAudits: number;
  expiries: number;
  failedAudits: number;
  supersededAudits: number;
  queueWait: LatencyStats;
  auditDuration: LatencyStats;
} {
  const local = audits
    .filter((audit) => audit.ruleIds.includes(targetRuleId))
    .sort((a, b) => a.startedAt - b.startedAt || (a.finishedAt ?? runEndAt) - (b.finishedAt ?? runEndAt));

  let expiries = 0;
  let failedAudits = 0;
  let supersededAudits = 0;
  const durations: number[] = [];
  const queueWaits: number[] = [];

  const cleanDurations = local
    .filter((a) => isCleanCompletedAudit(a) && a.finishedAt !== null)
    .map((a) => Math.max(0, a.finishedAt! - a.startedAt));
  const baselineExecMs = cleanDurations.length > 0 ? Math.min(...cleanDurations) : 0;

  const workers = Array.from({ length: Math.max(1, workerCount) }, () => 0);

  for (const audit of local) {
    const expired = audit.failures.some(isQueueExpiryFailure);
    if (expired) {
      expiries += 1;
      const waitedMs = Math.max(0, (audit.finishedAt ?? runEndAt) - audit.startedAt);
      durations.push(waitedMs);
      queueWaits.push(waitedMs);
      continue;
    }
    if (audit.status === "superseded") {
      supersededAudits += 1;
      continue;
    }
    if (audit.status === "failed") failedAudits += 1;
    if (audit.finishedAt === null) {
      const elapsed = Math.max(0, runEndAt - audit.startedAt);
      durations.push(elapsed);
      queueWaits.push(elapsed);
      continue;
    }
    const durationMs = Math.max(0, audit.finishedAt - audit.startedAt);
    durations.push(durationMs);

    let minIndex = 0;
    for (let i = 1; i < workers.length; i += 1) {
      if (workers[i]! < workers[minIndex]!) minIndex = i;
    }
    const earliestFree = workers[minIndex]!;
    if (earliestFree > audit.finishedAt) {
      // Completed concurrently with an existing batch on a busy worker.
      queueWaits.push(Math.max(0, durationMs - baselineExecMs));
    } else {
      const actualStart = Math.max(audit.startedAt, earliestFree);
      queueWaits.push(Math.max(0, actualStart - audit.startedAt));
      workers[minIndex] = audit.finishedAt;
    }
  }

  return {
    localAudits: local.length,
    expiries,
    failedAudits,
    supersededAudits,
    queueWait: summarizeLatencies(queueWaits),
    auditDuration: summarizeLatencies(durations),
  };
}

export function defaultLocalWorkerCount(): number {
  return Math.max(1, Math.min(8, availableParallelism()));
}

export async function resolveDefaultLocalWorkerCount(launch?: Launch): Promise<number> {
  const distCandidate = join(ROOT, "dist", "engine", "rr", "rr-budgets.js");
  const srcCandidate = join(ROOT, "src", "engine", "rr", "rr-budgets.ts");
  const candidates = launch?.via === "tsx" ? [srcCandidate, distCandidate] : [distCandidate, srcCandidate];
  for (const candidate of candidates) {
    if (!existsSync(candidate)) continue;
    try {
      const mod = (await import(pathToFileURL(candidate).href)) as { localWorkerCount?: () => number };
      if (typeof mod.localWorkerCount === "function") return mod.localWorkerCount();
    } catch {
      // fall through to fallback formula
    }
  }
  return defaultLocalWorkerCount();
}

export function summarizeHooksByEvent(hooks: readonly HookInvocation[]): Record<string, LatencyStats & { failed: number }> {
  const byEvent = new Map<string, HookInvocation[]>();
  for (const item of hooks) {
    const list = byEvent.get(item.event) ?? [];
    list.push(item);
    byEvent.set(item.event, list);
  }
  const summary: Record<string, LatencyStats & { failed: number }> = {};
  for (const [event, list] of [...byEvent.entries()].sort(([a], [b]) => a.localeCompare(b))) {
    summary[event] = {
      ...summarizeLatencies(list.map((h) => h.ms)),
      failed: list.filter((h) => h.status !== 0).length,
    };
  }
  return summary;
}

export function parseTimelinePhases(logPath: string): Record<string, { count: number; totalCpuS: number }> {
  if (!existsSync(logPath)) return {};
  const text = readFileSync(logPath, "utf8");
  const phases: Record<string, { count: number; totalCpuS: number }> = {};
  for (const line of text.split(/\r?\n/u)) {
    const match = /RERAIL_TIMELINE\s+\S+\s+(\w+):\s+([\d.]+)\s+s\s+CPU/u.exec(line);
    if (match === null) continue;
    const name = match[1]!;
    const cpu = Number(match[2]);
    const current = phases[name] ?? { count: 0, totalCpuS: 0 };
    current.count += 1;
    current.totalCpuS = round(current.totalCpuS + cpu, 3);
    phases[name] = current;
  }
  return phases;
}
