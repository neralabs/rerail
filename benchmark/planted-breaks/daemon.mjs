// Daemon lifecycle, offline local pack setup, hook registration, V8 Inspector worker observer,
// and read-only SQLite audit queries. Portable across Linux and Windows 11 (no /proc, no ps).

import { execFile, spawn, spawnSync } from "node:child_process";
import { cpSync, existsSync, mkdirSync, readFileSync, statSync, symlinkSync, writeFileSync } from "node:fs";
import { createServer } from "node:net";
import { dirname, join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { promisify } from "node:util";
import Database from "better-sqlite3";

const execFileAsync = promisify(execFile);

export async function freePort() {
  return new Promise((resolvePort, reject) => {
    const server = createServer();
    server.once("error", reject);
    server.listen(0, "127.0.0.1", () => {
      const { port } = server.address();
      server.close(() => resolvePort(port));
    });
  });
}

export function alive(pid) {
  try {
    process.kill(pid, 0);
    return true;
  } catch (error) {
    return error?.code === "EPERM";
  }
}

export function readDaemonState(rerailHome) {
  return JSON.parse(readFileSync(join(rerailHome, "daemon.json"), "utf8"));
}

/**
 * Resolves RERAIL_MODEL_PATH when the checkout's model.safetensors is an unpulled Git LFS pointer
 * and a complete model exists at /opt/rerail/current/model. On Windows or CI with LFS pulled,
 * leaves the repo's own model untouched.
 */
export function resolveModelEnv(repoRoot, baseEnv) {
  if (baseEnv.RERAIL_MODEL_PATH) return baseEnv.RERAIL_MODEL_PATH;
  const repoWeights = join(repoRoot, "model", "model.safetensors");
  const repoReal = existsSync(repoWeights) && statSync(repoWeights).size > 1024;
  if (repoReal) return undefined;
  const fallback = "/opt/rerail/current/model";
  const fallbackWeights = join(fallback, "model.safetensors");
  if (existsSync(fallbackWeights) && statSync(fallbackWeights).size > 1024) return fallback;
  return undefined;
}

/**
 * Builds an isolated process environment for one simulator run. Handles case-insensitive Windows
 * env keys (HOME/USERPROFILE, TEMP/TMP) without leaking NODE_OPTIONS.
 */
// This process's environment without NODE_OPTIONS, in any letter case.
function inheritedEnv() {
  const env = {};
  for (const [k, v] of Object.entries(process.env)) {
    if (v === undefined) continue;
    if (k.toUpperCase() === "NODE_OPTIONS") continue;
    env[k] = v;
  }
  return env;
}

// Sets each extra variable as a string, and removes one given as undefined.
function applyExtraEnv(env, extraEnv) {
  for (const [k, v] of Object.entries(extraEnv)) {
    if (v === undefined) delete env[k];
    else env[k] = String(v);
  }
}

export function buildRunEnv({ repoRoot, profileDir, rerailHome, client, extraEnv = {} }) {
  const env = inheritedEnv();
  if (process.platform === "win32") {
    env.USERPROFILE = profileDir;
    env.HOME = profileDir;
  } else {
    env.HOME = profileDir;
  }
  env.RERAIL_HOME = rerailHome;
  if (client === "codex-cli") env.CODEX_HOME = join(profileDir, ".codex");
  const modelPath = resolveModelEnv(repoRoot, env);
  if (modelPath) env.RERAIL_MODEL_PATH = modelPath;
  applyExtraEnv(env, extraEnv);
  return env;
}

const OFFLINE_SETUP_SCRIPT = `
import { cpSync, existsSync, mkdirSync, readFileSync, symlinkSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";

const engine = await import(process.env.PB_ENGINE);
const runtime = await import(process.env.PB_RUNTIME);
const repoRoot = process.env.PB_REPO_ROOT;
const repos = JSON.parse(process.env.PB_REPOS);

const prefix = engine.installedPacksPrefix(engine.defaultRerailHome());
const dependencies = {};
const allPacks = [...new Set(repos.flatMap(r => r.packs))];

for (const pack of allPacks) {
  const packFolder = join(repoRoot, "packs", pack);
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
  for (const repo of repos) {
    const { repositoryKey } = engine.recordCheckout(database, repo.main, "person");
    engine.setUpRepository(database, repositoryKey, {
      packs: repo.packs.map(packId => ({ packId, folder: "" })),
    });
    runtime.setRepositoryStarted(database, repositoryKey, true);
  }
} finally {
  database.$client.close();
}
`;

/**
 * Installs the repository's local rule packs offline into the throwaway RERAIL_HOME and registers
 * and starts every field repository in SQLite before launching the daemon.
 */
export async function setupOfflinePacksAndRepos({ repoRoot, env, repositories }) {
  const engineModule = join(repoRoot, "dist", "engine", "index.js");
  const runtimeModule = join(repoRoot, "dist", "runtime", "index.js");
  if (!existsSync(engineModule) || !existsSync(runtimeModule)) {
    throw new Error(`Built dist/ not found at ${repoRoot}. Run 'npm run build:js' first.`);
  }
  const repoConfigs = repositories.map(repo => ({
    main: repo.main,
    packs: repo.language === "typescript" ? ["complexity", "javascript", "typescript"] : ["complexity", "python"],
  }));
  await execFileAsync(process.execPath, ["--input-type=module", "-e", OFFLINE_SETUP_SCRIPT], {
    cwd: repoRoot,
    env: {
      ...env,
      PB_ENGINE: pathToFileURL(engineModule).href,
      PB_RUNTIME: pathToFileURL(runtimeModule).href,
      PB_REPO_ROOT: repoRoot,
      PB_REPOS: JSON.stringify(repoConfigs),
    },
    maxBuffer: 16 * 1024 * 1024,
    windowsHide: true,
  });
}

function runCliAsync(node, args, env, cwd, timeoutMs = 120_000) {
  return new Promise(resolveRun => {
    const child = spawn(node, args, { cwd, env, windowsHide: true, stdio: ["ignore", "pipe", "pipe"] });
    let stdout = "";
    let stderr = "";
    const timer = setTimeout(() => child.kill("SIGKILL"), timeoutMs);
    child.stdout.on("data", chunk => { stdout += chunk; });
    child.stderr.on("data", chunk => { stderr += chunk; });
    child.once("close", code => {
      clearTimeout(timer);
      resolveRun({ code, stdout, stderr });
    });
  });
}

const CODEX_EVENTS = ["SessionStart", "UserPromptSubmit", "PreToolUse", "PostToolUse", "Stop"];
const CLAUDE_EVENTS = [
  "SessionStart",
  "SessionEnd",
  "UserPromptSubmit",
  "MessageDisplay",
  "PreToolUse",
  "PostToolUse",
  "PostToolUseFailure",
  "Stop",
  "StopFailure",
  "SubagentStart",
  "SubagentStop",
];

function claudeSettingsFile(env) {
  const home = process.platform === "win32" ? env.USERPROFILE : env.HOME;
  return join(home, ".claude", "settings.json");
}

// Writes a settings file that registers the one hook command for each event.
function writeHookFile(settingsFile, events, entry) {
  const hooks = {};
  for (const ev of events) hooks[ev] = [{ hooks: [entry] }];
  mkdirSync(dirname(settingsFile), { recursive: true });
  writeFileSync(settingsFile, `${JSON.stringify({ hooks }, null, 2)}\n`);
  return settingsFile;
}

function writeFallbackHookRegistration({ repoRoot, env, client }) {
  if (client === "codex-cli") {
    const codexHook = join(repoRoot, "dist", "hosts", "codex", "codex-hook.js");
    const psQuote = value => `'${value.replaceAll("'", "''")}'`;
    return writeHookFile(join(env.CODEX_HOME, "hooks.json"), CODEX_EVENTS, {
      type: "command",
      command: `"${process.execPath}" "${codexHook}"`,
      commandWindows: `& ${psQuote(process.execPath)} ${psQuote(codexHook)}`,
    });
  }
  const claudeHook = join(repoRoot, "dist", "hosts", "claude", "claude-hook.js");
  const launcher = join(repoRoot, "dist", "harness", "hook-launcher.js");
  const entry =
    process.platform === "win32" && existsSync(launcher)
      ? { type: "command", command: process.execPath, args: [launcher, process.execPath, claudeHook] }
      : { type: "command", command: process.execPath, args: [claudeHook] };
  return writeHookFile(claudeSettingsFile(env), CLAUDE_EVENTS, entry);
}

// The settings file the install wrote, or the fallback registration when the checkout holds Git LFS pointers.
function installedHooks(run, settingsFile, registration, agents) {
  if (run.code === 0 && existsSync(settingsFile)) return settingsFile;
  if (/holds Git LFS pointers/iu.test(run.stderr)) return writeFallbackHookRegistration(registration);
  throw new Error(`install --agents ${agents} failed (exit ${run.code}): ${run.stderr.slice(0, 400)}`);
}

export async function registerClientHooks({ repoRoot, env, client }) {
  const cli = join(repoRoot, "dist", "cli", "cli.js");
  if (client === "codex-cli") {
    const run = await runCliAsync(process.execPath, [cli, "install", "--root", repoRoot, "--agents", "codex"], env, repoRoot);
    return installedHooks(run, join(env.CODEX_HOME, "hooks.json"), { repoRoot, env, client }, "codex");
  }
  const run = await runCliAsync(
    process.execPath,
    [cli, "install", "--root", repoRoot, "--agents", "claude-code"],
    { ...env, RERAIL_CLAUDE_HOOKS: "command" },
    repoRoot,
  );
  return installedHooks(run, claudeSettingsFile(env), { repoRoot, env, client }, "claude-code");
}

// One checkout per language the field holds, with the rule whose listing shows its pack loaded.
function catalogSample(repositories) {
  const checks = [
    ["python", "bandit-b101-assert-used"],
    ["typescript", "typescript-eslint-no-unused-expressions"],
  ];
  const sample = [];
  for (const [lang, ruleId] of checks) {
    const repo = repositories.find(r => r.language === lang);
    if (repo) sample.push({ root: repo.main, ruleId });
  }
  return sample;
}

// Whether the daemon lists the rule for the checkout yet; false on a failed or partial answer.
async function catalogLists(state, root, ruleId) {
  try {
    const url = new URL("/api/repository/rules", state.url);
    url.searchParams.set("checkout", root);
    const res = await fetch(url, {
      headers: state.accessToken === undefined ? {} : { "x-rerail-access": state.accessToken },
      signal: AbortSignal.timeout(10_000),
    });
    if (!res.ok) return false;
    const data = await res.json();
    return Array.isArray(data?.rules) && data.rules.some(r => r?.rule?.id === ruleId);
  } catch {
    // Retry until pack rule descriptions finish loading.
    return false;
  }
}

export async function waitForCatalogReady({ state, repositories, timeoutMs = 120_000 }) {
  const sample = catalogSample(repositories);
  const deadline = Date.now() + timeoutMs;
  for (const { root, ruleId } of sample) {
    while (Date.now() < deadline) {
      if (await catalogLists(state, root, ruleId)) break;
      await new Promise(r => setTimeout(r, 300));
    }
  }
}

export async function startDaemon({ repoRoot, env }) {
  const cli = join(repoRoot, "dist", "cli", "cli.js");
  const port = await freePort();
  const inspectPort = await freePort();
  const result = spawnSync(process.execPath, [cli, "daemon", "start", "--port", String(port)], {
    cwd: repoRoot,
    env: { ...env, NODE_OPTIONS: `--inspect-port=127.0.0.1:${inspectPort}` },
    encoding: "utf8",
    timeout: 120_000,
    windowsHide: true,
  });
  if (result.status !== 0) {
    throw new Error(`rerail daemon start exited ${result.status}: ${result.stdout}\n${result.stderr}`);
  }
  const state = readDaemonState(env.RERAIL_HOME);
  return { state, inspectPort };
}

export function stopDaemon({ repoRoot, env, state }, timeoutMs = 60_000) {
  const cli = join(repoRoot, "dist", "cli", "cli.js");
  const res = spawnSync(process.execPath, [cli, "daemon", "stop"], {
    cwd: repoRoot,
    env,
    encoding: "utf8",
    timeout: timeoutMs,
    windowsHide: true,
  });
  if (state?.pid && alive(state.pid)) {
    try {
      process.kill(state.pid, "SIGKILL");
    } catch {
      // Already gone.
    }
  }
  return res;
}

/**
 * V8 Inspector client attached to the tested daemon (SIGUSR1 on Linux, remote thread on Windows)
 * to observe exact IPC worker start/finish timestamps without altering product code.
 */
export class DaemonInspector {
  #ws;
  #id = 0;
  #pending = new Map();

  static async open(pid, port) {
    process._debugProcess(pid);
    let targets = [];
    for (let attempt = 0; attempt < 60 && targets.length === 0; attempt += 1) {
      await new Promise(r => setTimeout(r, 200));
      try {
        targets = await (await fetch(`http://127.0.0.1:${port}/json/list`, { signal: AbortSignal.timeout(2_000) })).json();
      } catch {
        targets = [];
      }
    }
    if (targets.length === 0) return undefined;
    const inspector = new DaemonInspector();
    inspector.#ws = new WebSocket(targets[0].webSocketDebuggerUrl);
    await new Promise((resolveOpen, rejectOpen) => {
      inspector.#ws.onopen = resolveOpen;
      inspector.#ws.onerror = rejectOpen;
    });
    inspector.#ws.onmessage = event => {
      const msg = JSON.parse(event.data);
      const settle = inspector.#pending.get(msg.id);
      if (settle !== undefined) {
        inspector.#pending.delete(msg.id);
        settle(msg);
      }
    };
    return inspector;
  }

  send(method, params = {}, timeoutMs = 10_000) {
    return new Promise((resolveSend, rejectSend) => {
      this.#id += 1;
      const id = this.#id;
      const timer = setTimeout(() => {
        this.#pending.delete(id);
        rejectSend(new Error(`${method} timed out after ${timeoutMs} ms`));
      }, timeoutMs);
      this.#pending.set(id, msg => {
        clearTimeout(timer);
        if (msg.error !== undefined) rejectSend(new Error(msg.error.message));
        else resolveSend(msg.result);
      });
      try {
        this.#ws.send(JSON.stringify({ id, method, params }));
      } catch (error) {
        clearTimeout(timer);
        this.#pending.delete(id);
        rejectSend(error);
      }
    });
  }

  /**
   * Installs a non-invasive observer on ChildProcess.prototype.spawn inside the daemon so every
   * rr-child IPC run request records exact workerStartedAt and workerFinishedAt timestamps.
   */
  async installWorkerObserver() {
    const expression = `(() => {
      const key = Symbol.for("rerail-planted-breaks.worker-runs");
      if (globalThis[key]) return true;
      const completed = [];
      const active = new Map();
      const { ChildProcess } = process.getBuiltinModule("node:child_process");
      const { basename } = process.getBuiltinModule("node:path");
      const origSpawn = ChildProcess.prototype.spawn;
      ChildProcess.prototype.spawn = function (...args) {
        const res = origSpawn.apply(this, args);
        if (typeof this.send === "function") {
          const origSend = this.send.bind(this);
          const inflight = new Map();
          const finalizeAll = () => {
            const now = Date.now();
            for (const [id, rec] of inflight) {
              rec.finishedAt = now;
              rec.ok = false;
              rec.closed = true;
              active.delete(rec.seq);
              completed.push(rec);
            }
            inflight.clear();
          };
          this.on("message", msg => {
            if (msg && typeof msg === "object" && typeof msg.id === "number" && inflight.has(msg.id)) {
              const rec = inflight.get(msg.id);
              inflight.delete(msg.id);
              rec.finishedAt = Date.now();
              rec.ok = Boolean(msg.ok);
              rec.closed = false;
              active.delete(rec.seq);
              completed.push(rec);
            }
          });
          this.once("close", finalizeAll);
          this.send = (msg, ...rest) => {
            if (msg && typeof msg === "object" && msg.run && typeof msg.run.root === "string") {
              const seq = (globalThis[key].seq += 1);
              const rec = {
                seq,
                pid: this.pid ?? null,
                id: msg.id,
                root: msg.run.root,
                inputFiles: Array.isArray(msg.run.inputFiles) ? [...msg.run.inputFiles] : null,
                policyCount: Array.isArray(msg.run.policies) ? msg.run.policies.length : 0,
                ruleIds: (msg.run.policies ?? []).map(path => basename(path, ".rerail")).sort(),
                startedAt: Date.now(),
                finishedAt: null,
                ok: null,
                closed: false,
              };
              inflight.set(msg.id, rec);
              active.set(seq, rec);
            }
            return origSend(msg, ...rest);
          };
        }
        return res;
      };
      globalThis[key] = { seq: 0, completed, active };
      return true;
    })()`;
    try {
      await this.send("Runtime.evaluate", { expression, returnByValue: true });
      return true;
    } catch {
      return false;
    }
  }

  /** Drains completed worker-run observations; with includeActive, also snapshots still-running ones. */
  async drainWorkerRuns(includeActive = false) {
    const expression = `JSON.stringify((() => {
      const state = globalThis[Symbol.for("rerail-planted-breaks.worker-runs")];
      if (!state) return [];
      const out = state.completed.splice(0);
      if (${includeActive ? "true" : "false"}) {
        for (const rec of state.active.values()) out.push({ ...rec });
      }
      return out;
    })())`;
    try {
      const { result } = await this.send("Runtime.evaluate", { expression, returnByValue: true });
      return JSON.parse(result.value);
    } catch {
      return [];
    }
  }

  close() {
    try {
      this.#ws?.close();
    } catch {
      // Already closed.
    }
  }
}

function safeJsonArray(text) {
  if (typeof text !== "string" || text.length === 0) return [];
  try {
    const parsed = JSON.parse(text);
    return Array.isArray(parsed) ? parsed : [];
  } catch {
    return [];
  }
}

export function normalizePosix(filePath) {
  return String(filePath).replaceAll("\\", "/");
}

/** Reads every edit audit (ai-output and touched-files) recorded by the daemon since `sinceMs`. */
export function readDaemonAudits(rerailHome, sinceMs) {
  const dbPath = join(rerailHome, "rerail.sqlite");
  if (!existsSync(dbPath)) return [];
  const db = new Database(dbPath, { readonly: true, fileMustExist: true });
  try {
    const rows = db
      .prepare(
        `SELECT audit_id, session_id, workspace_root, scope, mode, origin, revision,
                paths_json, rule_revisions_json, started_at, finished_at, status,
                violations_json, failures_json
         FROM audits
         WHERE started_at >= ?
         ORDER BY started_at ASC`,
      )
      .all(sinceMs);
    const pages = db
      .prepare(
        `SELECT p.audit_id, p.violations_json, p.failures_json
         FROM audit_result_pages p
         JOIN audits a USING (audit_id)
         WHERE a.started_at >= ?
         ORDER BY p.page_index ASC`,
      )
      .all(sinceMs);
    const vPages = new Map();
    const fPages = new Map();
    for (const page of pages) {
      const vs = vPages.get(page.audit_id) ?? [];
      vs.push(page.violations_json);
      vPages.set(page.audit_id, vs);
      const fs = fPages.get(page.audit_id) ?? [];
      fs.push(page.failures_json);
      fPages.set(page.audit_id, fs);
    }
    return rows.map(row => {
      const ruleRevs = safeJsonArray(row.rule_revisions_json);
      return {
        auditId: row.audit_id,
        sessionId: row.session_id,
        workspaceRoot: resolve(row.workspace_root),
        scope: row.scope,
        mode: row.mode,
        origin: row.origin,
        revision: row.revision,
        paths: safeJsonArray(row.paths_json).map(normalizePosix),
        ruleIds: ruleRevs.flatMap(entry => (typeof entry?.ruleId === "string" ? [entry.ruleId] : [])),
        startedAt: row.started_at,
        finishedAt: row.finished_at,
        status: row.status,
        violations: [row.violations_json, ...(vPages.get(row.audit_id) ?? [])].flatMap(safeJsonArray),
        failures: [row.failures_json, ...(fPages.get(row.audit_id) ?? [])].flatMap(safeJsonArray),
      };
    });
  } finally {
    db.close();
  }
}

export function readDaemonLogNotes(rerailHome) {
  const logPath = join(rerailHome, "daemon.log");
  if (!existsSync(logPath)) return { lines: [], checkoutExpiries: 0, slowStops: 0 };
  const lines = readFileSync(logPath, "utf8").split(/\r?\n/u).filter(Boolean);
  let checkoutExpiries = 0;
  let slowStops = 0;
  for (const line of lines) {
    if (/waited \d+ s for its turn behind|run did not start within|timed out waiting/iu.test(line)) checkoutExpiries += 1;
    if (/turn end of session .* waited \d+ ms/iu.test(line)) slowStops += 1;
  }
  return { lines, checkoutExpiries, slowStops };
}
