/**
 * A black-box A/B benchmark of change attribution (docs/attribution-registry.md): the same Claude Code hook payloads,
 * in the same order, with the same file writes between them, fed to two builds of Rerail.
 *
 *   node --import tsx benchmark/attribution-ab/run.ts [--old <tree>] [--old-engine <engine.node>] [--new <tree>]
 *     [--new-engine <engine.node>] [--runs N] [--scenarios S1,S2a,...] [--out <dir>] [--results <file>]
 *
 * Each build is a checkout with `dist/` built (`npm run build:js`). Its hook runs as `hooks/claude.json` runs it:
 * `node <tree>/dist/hosts/claude/claude-hook.js`, one process per event, JSON on stdin, `CLAUDE_PLUGIN_ROOT` and
 * `CLAUDE_PROJECT_DIR` set. The hook starts the build's own daemon in a Rerail home of the scenario's own, as it does for
 * a person. No coding agent and no model run: the payloads are the agent, and the harness's writes are its tools' effects
 * and a person's edits.
 *
 * Each scenario run gets a fresh folder: a Git repository whose main checkout and three linked worktrees sit side by
 * side (as Orca lays them out), a code rule on Steer that flags the line `AB_MARKER(...)` in Python files, and a user
 * home, Rerail home and content store of its own. What a person sees is collected after the run: every hook's answer
 * (which agent was steered, at which hook), the audits the store recorded (owner, attribution, claimants, mode, paths),
 * and which checkouts the daemon listed or read. Listing is read from access times: each checkout's `pkg/` folder and
 * `pkg/existing.py` are set to an access time in 2020 before the first hook, and APFS moves an access time older than
 * the file's change time on the next read, so a moved time means some process (the daemon, or a Git it ran) listed the
 * folder or read the file. Nothing else touches those paths during a run; a control folder outside the repository shows
 * the clock is not moved by anything else. File watches (FSEvents on macOS) hold no descriptor and are not observable
 * from outside the daemon.
 *
 * Raw outputs (every payload, answer, audit row and observation) go to `<out>/raw/<scenario>/<build>-run<N>.json`, and
 * the report, generated from them, to `--results` (benchmark/attribution-ab/RESULTS.md by default).
 */
import { execFile, spawn } from "node:child_process";
import { once } from "node:events";
import { existsSync } from "node:fs";
import { mkdir, mkdtemp, readFile, realpath, rm, stat, utimes, writeFile } from "node:fs/promises";
import { dirname, join, relative, resolve } from "node:path";
import { text } from "node:stream/consumers";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath, pathToFileURL } from "node:url";
import { promisify } from "node:util";
import Database from "better-sqlite3";

const HERE = dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = resolve(HERE, "..", "..");

// ---------------------------------------------------------------------------------------------------------------------
// Options

interface Build {
  readonly name: "old" | "new";
  readonly tree: string;
  /** RERAIL_ENGINE_PATH for the build's processes; unset uses the tree's own engine. */
  readonly engine?: string;
}

function option(name: string): string | undefined {
  const index = process.argv.indexOf(`--${name}`);
  return index === -1 ? undefined : process.argv[index + 1];
}

const NEW_ENGINE = option("new-engine");
const BUILDS: readonly Build[] = [
  { name: "old", tree: resolve(option("old") ?? "/tmp/rerail-head"), engine: option("old-engine") ?? "/tmp/rerail-engine-head.node" },
  { name: "new", tree: resolve(option("new") ?? REPO_ROOT), ...(NEW_ENGINE === undefined ? {} : { engine: NEW_ENGINE }) },
];
const RUNS = Number(option("runs") ?? "3");
const OUT = resolve(option("out") ?? join(REPO_ROOT, "tmp", "attribution-ab"));
const RESULTS = resolve(option("results") ?? join(HERE, "RESULTS.md"));
const ONLY = option("scenarios")?.split(",");
/** A line the report carries about the run, such as which tree it measured. */
const NOTE = option("note");

/** How long a write is given to reach the daemon's watch before the next hook, as a command that ran a moment longer. */
const WRITE_SETTLE_MS = 1_500;
/** Quiet time that ends a run: no new audit, event or hook answer for this long. */
const QUIET_MS = 3_000;

// ---------------------------------------------------------------------------------------------------------------------
// The rule and the repository

const RULE_ID = "ab:marker";
/** The steer's text: a hook answer that holds it steers for the rule. */
const MESSAGE = "AB benchmark marker line";
const RULE = {
  format: "rerail.policy/v1",
  id: RULE_ID,
  revision: 1,
  mode: "steer",
  scope: { include: ["**/*.py"], exclude: [] },
  clauses: [{
    id: "marker",
    forbid: { regex: { pattern: "AB_MARKER\\(", source: "file.content" } },
    violation: { anchor: "witness.span", code: "AB_MARKER", message: MESSAGE },
  }],
};
const BREAKS = "AB_MARKER(1)\n";
const CHECKOUTS = ["main", "w1", "w2", "w3"] as const;
type CheckoutName = typeof CHECKOUTS[number];

/**
 * Sets the repository up with the build's own code, as test/support/repository-rules.ts and scripts/host/host-smoke.ts
 * do: the rule stored in the library and approved, added to the repository, which is set up and started. The tree is
 * chosen at run time (old or new build), so its modules are imported by URL.
 */
const SETUP = `
const tree = process.env.AB_TREE;
const engine = await import(new URL("dist/engine/index.js", tree).href);
const runtime = await import(new URL("dist/runtime/index.js", tree).href);
const database = engine.openRerailDatabase(engine.defaultRerailDatabasePath());
try {
  const rule = JSON.parse(process.env.AB_RULE);
  const stored = engine.upsertLibraryRule(database, engine.loadRuleCatalog(), rule, "code");
  engine.approve(database, engine.ruleSubject(rule.id, stored.payloadHash));
  const { repositoryKey } = engine.recordCheckout(database, process.env.AB_MAIN);
  engine.setUpRepository(database, repositoryKey, { packs: [], rules: [{ sourceKind: "library_rule", sourceId: rule.id, folder: "" }] });
  runtime.setRepositoryStarted(database, repositoryKey, true);
} finally {
  database.$client.close();
}
`;

const run = promisify(execFile);

async function git(cwd: string, ...args: string[]): Promise<void> {
  await run("git", ["-c", "user.name=Rerail AB", "-c", "user.email=ab@rerail.invalid", ...args], { cwd });
}

// ---------------------------------------------------------------------------------------------------------------------
// One scenario run

interface HookRecord {
  readonly step: number;
  readonly at: number;
  /** The agent the hook ran for: a session label, or `session/agent` for a subagent. */
  readonly agent: string;
  readonly event: string;
  readonly tool?: string;
  readonly input: Record<string, unknown>;
  readonly env: Record<string, string>;
  readonly exitCode: number | null;
  readonly stdout: string;
  readonly stderr: string;
  readonly ms: number;
  /** The answer carried a steer for the rule. */
  readonly steered: boolean;
  /** `additionalContext` (or a Stop's `reason`) with no steer in it, past the session start: a note. */
  readonly note?: string;
}

interface StepRecord {
  readonly step: number;
  readonly at: number;
  readonly what: string;
  readonly detail?: unknown;
}

interface SessionHandle {
  readonly label: string;
  readonly id: string;
  /** The folder Claude Code was opened in: the hook's `CLAUDE_PROJECT_DIR`. */
  readonly dir: string;
  readonly env: Record<string, string>;
}

interface AgentHandle {
  readonly session: SessionHandle;
  /** A subagent's `agent_id`; absent for the session's own agent. */
  readonly agentId?: string;
  readonly label: string;
}

class ScenarioRun {
  readonly hooks: HookRecord[] = [];
  readonly steps: StepRecord[] = [];
  readonly sessions = new Map<string, SessionHandle>();
  readonly started = Date.now();
  #step = 0;
  #calls = 0;

  constructor(
    readonly build: Build,
    readonly root: string,
    readonly checkouts: Record<CheckoutName, string>,
    readonly baseEnv: Record<string, string>,
  ) {}

  get databasePath(): string {
    return join(this.baseEnv.RERAIL_HOME!, "rerail.sqlite");
  }

  checkout(name: CheckoutName, ...path: string[]): string {
    return join(this.checkouts[name], ...path);
  }

  note(what: string, detail?: unknown): void {
    this.steps.push({ step: ++this.#step, at: Date.now() - this.started, what, ...(detail === undefined ? {} : { detail }) });
  }

  async hook(agent: AgentHandle, input: Record<string, unknown>, extraEnv: Record<string, string> = {}): Promise<HookRecord> {
    const { session } = agent;
    const payload: Record<string, unknown> = {
      session_id: session.id,
      transcript_path: join(this.root, "transcripts", `${session.id}.jsonl`),
      cwd: session.dir,
      permission_mode: "default",
      ...(agent.agentId === undefined ? {} : { agent_id: agent.agentId, agent_type: "general-purpose" }),
      ...input,
    };
    const env = { ...this.baseEnv, ...session.env, ...extraEnv, CLAUDE_PLUGIN_ROOT: this.build.tree, CLAUDE_PROJECT_DIR: session.dir };
    const began = Date.now();
    const child = spawn(process.execPath, [join(this.build.tree, "dist", "hosts", "claude", "claude-hook.js")], {
      cwd: session.dir, env, stdio: ["pipe", "pipe", "pipe"],
    });
    child.stdin.end(JSON.stringify(payload));
    const [stdout, stderr, [exitCode]] = await Promise.all([text(child.stdout), text(child.stderr), once(child, "close")]);
    const event = String(payload.hook_event_name);
    const steered = stdout.includes(MESSAGE);
    const context = contextOf(stdout);
    const note = !steered && event !== "SessionStart" && context !== "" ? context : undefined;
    const record: HookRecord = {
      step: ++this.#step, at: began - this.started, agent: agent.label, event,
      ...(typeof payload.tool_name === "string" ? { tool: payload.tool_name } : {}),
      input: payload, env: { ...session.env, ...extraEnv }, exitCode: typeof exitCode === "number" ? exitCode : null, stdout, stderr,
      ms: Date.now() - began, steered, ...(note === undefined ? {} : { note }),
    };
    this.hooks.push(record);
    return record;
  }

  /** A session Claude Code opens in `dir`: SessionStart, a prompt, and read-only calls until its code rules are open. */
  async open(label: string, dir: string, env: Record<string, string> = {}): Promise<AgentHandle> {
    const session: SessionHandle = { label, id: sessionId(label), dir, env };
    this.sessions.set(label, session);
    const agent: AgentHandle = { session, label };
    await this.hook(agent, { hook_event_name: "SessionStart", source: "startup", model: "claude-sonnet-4-5" });
    await this.hook(agent, { hook_event_name: "UserPromptSubmit", prompt_id: "prompt-1", prompt: "Do the task." });
    await this.awaitOpen(agent);
    return agent;
  }

  subagent(parent: AgentHandle, agentId: string): AgentHandle {
    return { session: parent.session, agentId, label: `${parent.session.label}/${agentId}` };
  }

  /** The main agent's dispatch: Claude Code's Agent tool run in the background, whose result comes at once. */
  async dispatch(agent: AgentHandle): Promise<{ end: () => Promise<HookRecord> }> {
    const id = this.callId(agent, "agent");
    const tool = {
      tool_name: "Agent", tool_use_id: id,
      tool_input: { description: "Write the generator", prompt: "Write pkg files.", subagent_type: "general-purpose", run_in_background: true },
    };
    await this.hook(agent, { hook_event_name: "PreToolUse", ...tool });
    return { end: () => this.hook(agent, { hook_event_name: "PostToolUse", ...tool, tool_response: { status: "completed", content: [{ type: "text", text: "Done." }] } }) };
  }

  /**
   * Read calls until one records no `code-rules-pending` event: the session's evaluator is open, as
   * integration/support/code-rules-open.ts waits for it. An edit made earlier is checked by the pass after, not at its
   * own result, which would make the runs differ by how long the engine took to open.
   */
  async awaitOpen(agent: AgentHandle): Promise<void> {
    const deadline = Date.now() + 20_000;
    while (Date.now() < deadline) {
      const before = pendingEvents(this.databasePath, agent.session.id);
      await this.read(agent);
      if (pendingEvents(this.databasePath, agent.session.id) === before) return;
      await delay(100);
    }
    throw new Error(`${agent.label}: code rules never opened`);
  }

  callId(agent: AgentHandle, tool: string): string {
    return `toolu_${agent.label.replace(/\W/gu, "_")}_${tool}_${++this.#calls}`;
  }

  async read(agent: AgentHandle): Promise<void> {
    const id = this.callId(agent, "read");
    const tool = { tool_name: "Read", tool_use_id: id, tool_input: { file_path: join(agent.session.dir, "pyproject.toml") } };
    await this.hook(agent, { hook_event_name: "PreToolUse", ...tool });
    await this.hook(agent, { hook_event_name: "PostToolUse", ...tool, tool_response: { type: "text", file: { filePath: tool.tool_input.file_path } } });
  }

  /** A Bash call begun: its PreToolUse. `cwd`: the folder the hook names (the session's by default). */
  async bashBegin(agent: AgentHandle, command: string, cwd?: string, extra: Record<string, unknown> = {}): Promise<{ end: () => Promise<HookRecord> }> {
    const id = this.callId(agent, "bash");
    const tool = { tool_name: "Bash", tool_use_id: id, tool_input: { command, description: "Run it", ...extra }, ...(cwd === undefined ? {} : { cwd }) };
    await this.hook(agent, { hook_event_name: "PreToolUse", ...tool });
    return {
      end: () => this.hook(agent, { hook_event_name: "PostToolUse", ...tool, tool_response: { stdout: "", stderr: "", interrupted: false, isImage: false } }),
    };
  }

  /** A Write call: PreToolUse, the write, PostToolUse with Claude Code's result. */
  async writeTool(agent: AgentHandle, path: string, content: string): Promise<void> {
    const id = this.callId(agent, "write");
    const tool = { tool_name: "Write", tool_use_id: id, tool_input: { file_path: path, content } };
    await this.hook(agent, { hook_event_name: "PreToolUse", ...tool });
    await this.write(path, content, `${agent.label}'s Write tool writes`);
    await this.hook(agent, { hook_event_name: "PostToolUse", ...tool, tool_response: { type: "create", filePath: path, content, structuredPatch: [], originalFile: null } });
  }

  /** A file write by whatever the scene says (a command's process, a person), then time for the watch to see it. */
  async write(path: string, content: string, by: string): Promise<void> {
    await mkdir(dirname(path), { recursive: true });
    await writeFile(path, content);
    this.note(`${by} ${this.relative(path)}`);
    await delay(WRITE_SETTLE_MS);
  }

  async stop(agent: AgentHandle): Promise<void> {
    await this.hook(agent, { hook_event_name: "Stop", prompt_id: "prompt-1", stop_hook_active: false, last_assistant_message: "Done." });
  }

  relative(path: string): string {
    for (const name of CHECKOUTS) {
      const root = this.checkouts[name];
      if (path === root || path.startsWith(`${root}/`)) return `${name}/${relative(root, path)}`;
    }
    return path;
  }

  /** Waits until nothing new reaches the store for `QUIET_MS`. */
  async settle(): Promise<void> {
    const deadline = Date.now() + 60_000;
    let last = storeMark(this.databasePath);
    let quietSince = Date.now();
    while (Date.now() < deadline && Date.now() - quietSince < QUIET_MS) {
      await delay(250);
      const mark = storeMark(this.databasePath);
      if (mark !== last) {
        last = mark;
        quietSince = Date.now();
      }
    }
  }

  /** The end every scenario shares: quiet, a read call by each session's agent, each turn's end, quiet. */
  async finish(): Promise<void> {
    this.note("settle");
    await this.settle();
    for (const session of this.sessions.values()) await this.read({ session, label: session.label });
    for (const session of this.sessions.values()) await this.stop({ session, label: session.label });
    await this.settle();
  }
}

function sessionId(label: string): string {
  const hex = Buffer.from(label).toString("hex").padStart(12, "0").slice(-12);
  return `ab000000-0000-4000-8000-${hex}`;
}

function contextOf(stdout: string): string {
  let output: unknown;
  try {
    output = JSON.parse(stdout);
  } catch {
    return "";
  }
  if (typeof output !== "object" || output === null) return "";
  const specific = "hookSpecificOutput" in output ? output.hookSpecificOutput : undefined;
  const context = typeof specific === "object" && specific !== null && "additionalContext" in specific ? specific.additionalContext : undefined;
  if (typeof context === "string") return context;
  return "reason" in output && typeof output.reason === "string" ? output.reason : "";
}

function openStore(path: string): Database.Database | undefined {
  if (!existsSync(path)) return undefined;
  return new Database(path, { readonly: true, fileMustExist: true });
}

function pendingEvents(path: string, session: string): number {
  const database = openStore(path);
  if (database === undefined) return 0;
  try {
    return (database.prepare("SELECT count(*) AS n FROM events WHERE session_id = ? AND kind = 'code-rules-pending'").get(session) as { n: number }).n;
  } finally {
    database.close();
  }
}

function storeMark(path: string): string {
  const database = openStore(path);
  if (database === undefined) return "";
  try {
    const audits = database.prepare("SELECT count(*) AS n, max(coalesce(finished_at, 0)) AS f FROM audits").get() as { n: number; f: number };
    const events = database.prepare("SELECT max(sequence) AS s FROM events").get() as { s: number };
    return `${audits.n}:${audits.f}:${events.s}`;
  } finally {
    database.close();
  }
}

function columns(database: Database.Database, table: string): Set<string> {
  return new Set((database.prepare(`PRAGMA table_info(${table})`).all() as Array<{ name: string }>).map(row => row.name));
}

function tableExists(database: Database.Database, table: string): boolean {
  return database.prepare("SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?").get(table) !== undefined;
}

interface AuditRow {
  readonly auditId: string;
  readonly sessionId: string | null;
  readonly workspaceRoot: string;
  readonly scope: string;
  readonly mode: string;
  readonly origin: string;
  readonly status: string;
  readonly startedAt: number;
  readonly paths: readonly string[];
  readonly violations: ReadonlyArray<{ ruleId: string | undefined; path: string | undefined }>;
  readonly recordedBy: string | null;
  /** Absent where the build's store has no such column. */
  readonly attribution?: string | null;
  readonly logReason?: string | null;
  readonly claimants?: ReadonlyArray<{ sessionId: string; agentId: string }>;
}

interface StoreSnapshot {
  readonly audits: readonly AuditRow[];
  readonly sessions: ReadonlyArray<Record<string, unknown>>;
  readonly checkouts: ReadonlyArray<Record<string, unknown>>;
  readonly provenanceClaims?: ReadonlyArray<Record<string, unknown>>;
  readonly eventKinds: Record<string, number>;
}

function snapshot(path: string): StoreSnapshot {
  const database = openStore(path);
  if (database === undefined) return { audits: [], sessions: [], checkouts: [], eventKinds: {} };
  try {
    const auditColumns = columns(database, "audits");
    const hasClaimants = tableExists(database, "audit_claimants");
    const pages = database.prepare("SELECT violations_json FROM audit_result_pages WHERE audit_id = ? ORDER BY page_index");
    const claimants = hasClaimants ? database.prepare("SELECT session_id AS sessionId, agent_id AS agentId FROM audit_claimants WHERE audit_id = ? ORDER BY session_id, agent_id") : undefined;
    const rows = database.prepare("SELECT * FROM audits ORDER BY started_at, audit_id").all() as Array<Record<string, unknown>>;
    const audits = rows.map((row): AuditRow => {
      const id = String(row.audit_id);
      const violations = [
        ...JSON.parse(String(row.violations_json)) as Array<Record<string, unknown>>,
        ...(pages.all(id) as Array<{ violations_json: string }>).flatMap(page => JSON.parse(page.violations_json) as Array<Record<string, unknown>>),
      ];
      return {
        auditId: id,
        sessionId: row.session_id as string | null,
        workspaceRoot: String(row.workspace_root),
        scope: String(row.scope),
        mode: String(row.mode),
        origin: String(row.origin),
        status: String(row.status),
        startedAt: Number(row.started_at),
        paths: JSON.parse(String(row.paths_json)) as string[],
        violations: violations.map(violation => ({ ruleId: violation.ruleId as string | undefined, path: violation.path as string | undefined })),
        recordedBy: (row.recorded_by as string | null | undefined) ?? null,
        ...(auditColumns.has("attribution") ? { attribution: row.attribution as string | null } : {}),
        ...(auditColumns.has("log_reason") ? { logReason: row.log_reason as string | null } : {}),
        ...(claimants === undefined ? {} : { claimants: claimants.all(id) as Array<{ sessionId: string; agentId: string }> }),
      };
    });
    const eventKinds = Object.fromEntries((database.prepare("SELECT kind, count(*) AS n FROM events GROUP BY kind ORDER BY kind").all() as Array<{ kind: string; n: number }>).map(row => [row.kind, row.n]));
    return {
      audits,
      sessions: database.prepare("SELECT * FROM sessions ORDER BY started_at").all() as Array<Record<string, unknown>>,
      checkouts: database.prepare("SELECT * FROM checkouts ORDER BY checkout_path").all() as Array<Record<string, unknown>>,
      ...(tableExists(database, "provenance_claims") ? { provenanceClaims: database.prepare("SELECT * FROM provenance_claims").all() as Array<Record<string, unknown>> } : {}),
      eventKinds,
    };
  } finally {
    database.close();
  }
}

// ---------------------------------------------------------------------------------------------------------------------
// Access-time probes

/** An access time no read made: a read moves it to now. */
const UNREAD = new Date("2020-01-01T00:00:00Z");

function probePaths(checkouts: Record<CheckoutName, string>, control: string): Record<string, string> {
  const paths: Record<string, string> = {};
  for (const name of CHECKOUTS) {
    paths[`${name}/pkg/`] = join(checkouts[name], "pkg");
    paths[`${name}/pkg/existing.py`] = join(checkouts[name], "pkg", "existing.py");
  }
  paths["control/pkg/"] = join(control, "pkg");
  paths["control/pkg/existing.py"] = join(control, "pkg", "existing.py");
  return paths;
}

async function markUnread(paths: Record<string, string>): Promise<void> {
  for (const path of Object.values(paths)) {
    const { mtime } = await stat(path);
    await utimes(path, UNREAD, mtime);
  }
}

/** Which probe paths something read since `markUnread`. */
async function readSince(paths: Record<string, string>): Promise<Record<string, boolean>> {
  const read: Record<string, boolean> = {};
  for (const [label, path] of Object.entries(paths)) read[label] = (await stat(path)).atimeMs > UNREAD.getTime();
  return read;
}

// ---------------------------------------------------------------------------------------------------------------------
// Fixture and daemon

async function makeFixture(build: Build): Promise<{ root: string; checkouts: Record<CheckoutName, string>; control: string; env: Record<string, string> }> {
  await mkdir("/tmp", { recursive: true });
  // A short root: the daemon's sockets live under the Rerail home, and a Unix socket path is at most 104 bytes on macOS.
  const root = await realpath(await mkdtemp("/tmp/rab-"));
  const home = join(root, "home");
  const rerailHome = join(root, "rerail");
  await mkdir(home, { recursive: true });
  await mkdir(rerailHome, { recursive: true });
  await mkdir(join(root, "transcripts"), { recursive: true });
  await writeFile(join(home, ".gitconfig"), "[user]\n\tname = Rerail AB\n\temail = ab@rerail.invalid\n");
  const env: Record<string, string> = {
    PATH: process.env.PATH ?? "/usr/bin:/bin",
    HOME: home,
    TMPDIR: join(root, "t"),
    LANG: "en_US.UTF-8",
    RERAIL_HOME: rerailHome,
    RERAIL_CONTENT_STORE_PATH: join(root, "store", "content.sqlite"),
    RERAIL_UPDATE_CHECK: "0",
    BROWSER: "none",
    GIT_CONFIG_NOSYSTEM: "1",
    GIT_CONFIG_GLOBAL: join(home, ".gitconfig"),
    ...(build.engine === undefined ? {} : { RERAIL_ENGINE_PATH: build.engine }),
  };
  await mkdir(env.TMPDIR!, { recursive: true });
  const ws = join(root, "ws");
  const main = join(ws, "main");
  await mkdir(join(main, "pkg"), { recursive: true });
  await mkdir(join(main, "tools"), { recursive: true });
  await writeFile(join(main, "pyproject.toml"), "[project]\nname = \"ab\"\nversion = \"0.0.0\"\n");
  await writeFile(join(main, "pkg", "__init__.py"), "");
  await writeFile(join(main, "pkg", "existing.py"), "x = 1\n");
  await writeFile(join(main, "tools", "gen.py"), "print('generates files')\n");
  await git(main, "init", "-q", "-b", "main");
  await git(main, "add", "-A");
  await git(main, "commit", "-q", "-m", "init");
  const checkouts = { main } as Record<CheckoutName, string>;
  for (const name of CHECKOUTS.slice(1)) {
    checkouts[name] = join(ws, name);
    await git(main, "worktree", "add", "-q", "-b", name, checkouts[name]);
  }
  const control = join(root, "control");
  await mkdir(join(control, "pkg"), { recursive: true });
  await writeFile(join(control, "pkg", "existing.py"), "x = 1\n");
  await run(process.execPath, ["--input-type=module", "-e", SETUP], {
    env: { ...env, AB_TREE: pathToFileURL(`${build.tree}/`).href, AB_RULE: JSON.stringify(RULE), AB_MAIN: main },
  });
  return { root, checkouts, control, env };
}

/** The build's CLI, run to its end; a failure is its exit code and output, not a throw. */
async function cli(build: Build, env: Record<string, string>, args: readonly string[], cwd: string, extraEnv: Record<string, string> = {}): Promise<{ code: number | null; stdout: string; stderr: string }> {
  const child = spawn(process.execPath, [join(build.tree, "dist", "cli", "cli.js"), ...args], { cwd, env: { ...env, ...extraEnv }, stdio: ["ignore", "pipe", "pipe"] });
  const [stdout, stderr, [code]] = await Promise.all([text(child.stdout), text(child.stderr), once(child, "close")]);
  return { code: typeof code === "number" ? code : null, stdout, stderr };
}

function alive(pid: number): boolean {
  try {
    process.kill(pid, 0);
    return true;
  } catch {
    return false;
  }
}

/** Stops the daemon the hooks started in the scenario's home, as `rerail daemon stop` does, and waits for it to end. */
async function stopDaemon(build: Build, env: Record<string, string>, cwd: string): Promise<{ pid?: number; stopped: boolean; log: string }> {
  const stateFile = join(env.RERAIL_HOME!, "daemon.json");
  const state: unknown = existsSync(stateFile) ? JSON.parse(await readFile(stateFile, "utf8")) : undefined;
  const pid = typeof state === "object" && state !== null && "pid" in state && typeof state.pid === "number" ? state.pid : undefined;
  await cli(build, env, ["daemon", "stop"], cwd);
  const deadline = Date.now() + 15_000;
  while (pid !== undefined && alive(pid) && Date.now() < deadline) await delay(100);
  if (pid !== undefined && alive(pid)) process.kill(pid, "SIGKILL");
  const logFile = join(env.RERAIL_HOME!, "daemon.log");
  const log = existsSync(logFile) ? await readFile(logFile, "utf8") : "";
  return { ...(pid === undefined ? {} : { pid }), stopped: pid === undefined || !alive(pid), log };
}

// ---------------------------------------------------------------------------------------------------------------------
// Scenarios

interface Verdict {
  readonly ok: boolean;
  readonly why: string;
}

interface Scenario {
  readonly id: string;
  readonly title: string;
  readonly constraints: string;
  /** What the design document asks for, written before any run. */
  readonly expected: string;
  play(scene: ScenarioRun): Promise<Record<string, unknown> | void>;
  /**
   * Whether a run is what the document asks for, apart: who was steered (what an agent sees), and what the store
   * recorded and read (what the dashboard shows). Absent where the scenario asks nothing of it.
   */
  judge(outcome: Outcome): { steers?: Verdict; record?: Verdict };
}

/** What a person sees of one run, with ids put back to the scenario's labels. */
interface Outcome {
  /** Hook answers that steered, by agent label: the hook events, in order. */
  readonly steers: Record<string, string[]>;
  /** Hook answers that carried a note (no rule), by agent label. */
  readonly notes: Record<string, string[]>;
  /** Audits that found the rule's violation. */
  readonly flagged: ReadonlyArray<{
    owner: string;
    attribution: string;
    claimants: string;
    mode: string;
    checkout: string;
    paths: string;
    violations: number;
    logReason: string;
    /** When the audit started, in ms since the run began; left out of the determinism check. */
    at: number;
  }>;
  readonly auditsTotal: number;
  /** Probe paths something listed or read. */
  readonly read: readonly string[];
  readonly extra: Record<string, unknown>;
  readonly hookErrors: readonly string[];
}

function expectAll(checks: ReadonlyArray<[boolean, string]>): Verdict {
  const failed = checks.filter(([ok]) => !ok).map(([, why]) => why);
  return { ok: failed.length === 0, why: failed.join("; ") || "as documented" };
}

/** Exactly these agents were steered, each this many times. */
function steersAre(outcome: Outcome, expected: Record<string, number>): Verdict {
  const agents = [...new Set([...Object.keys(outcome.steers), ...Object.keys(expected)])].sort();
  return expectAll(agents.map(agent => {
    const got = (outcome.steers[agent] ?? []).length;
    return [got === (expected[agent] ?? 0), `${agent} steered ${got}×, expected ${expected[agent] ?? 0}×`];
  }));
}

/** Exactly one audit found the violation in `path`, recorded as `want` says. */
function recordIs(outcome: Outcome, path: string, want: { attribution: string; claimants: string; owner?: string; mode?: string }): Verdict {
  const audits = outcome.flagged.filter(audit => audit.paths.split(", ").includes(path));
  return expectAll([
    [audits.length === 1, `${audits.length} audits flag ${path}`],
    [audits.every(audit => audit.attribution === want.attribution), `attribution ${audits.map(audit => audit.attribution).join(", ") || "-"}, expected ${want.attribution}`],
    [audits.every(audit => audit.claimants === want.claimants), `claimants ${audits.map(audit => audit.claimants).join(" | ") || "-"}, expected ${want.claimants}`],
    [want.owner === undefined || audits.every(audit => audit.owner === want.owner), `owner ${audits.map(audit => audit.owner).join(", ") || "-"}, expected ${want.owner ?? ""}`],
    [want.mode === undefined || audits.every(audit => audit.mode === want.mode), `mode ${audits.map(audit => audit.mode).join(", ") || "-"}, expected ${want.mode ?? ""}`],
  ]);
}

const SUBAGENT_STOP = { hook_event_name: "SubagentStop", stop_hook_active: false, last_assistant_message: "Done." };

const SCENARIOS: readonly Scenario[] = [
  {
    id: "S1",
    title: "A person edits worktree w1 (where session B sits idle) while session A's long command runs in main",
    constraints: "C9, C14",
    expected: "Nobody is steered. One audit of w1/person.py: unattributed, Log, owned by no session.",
    async play(scene) {
      const a = await scene.open("A", scene.checkouts.main);
      // B works in w1, idle: it registers w1 (C1), so the person's change there is read at all.
      await scene.open("B", scene.checkouts.w1);
      const test = await scene.bashBegin(a, "npm test");
      await scene.write(scene.checkout("w1", "person.py"), BREAKS, "a person writes");
      await test.end();
      await scene.finish();
    },
    judge: outcome => ({
      steers: steersAre(outcome, {}),
      record: recordIs(outcome, "w1/person.py", { attribution: "unattributed", claimants: "-", owner: "-", mode: "log" }),
    }),
  },
  {
    id: "S1b",
    title: "Session A in main runs `cd ../w1 && python3 tools/gen.py`, which writes in w1 (where session B sits idle)",
    constraints: "C9 (leading cd), #1030",
    expected: "Only A is steered. One audit of w1/pkg/reached.py: writer, claimant A.",
    async play(scene) {
      const a = await scene.open("A", scene.checkouts.main);
      await scene.open("B", scene.checkouts.w1);
      const gen = await scene.bashBegin(a, "cd ../w1 && python3 tools/gen.py");
      await scene.write(scene.checkout("w1", "pkg", "reached.py"), BREAKS, "A's command writes");
      await gen.end();
      await scene.finish();
    },
    judge: outcome => ({
      steers: steersAre(outcome, { A: 1 }),
      record: recordIs(outcome, "w1/pkg/reached.py", { attribution: "writer", claimants: "A" }),
    }),
  },
  {
    id: "S2a",
    title: "Subagent X's Write tool writes a violation; the main agent calls a tool before X stops",
    constraints: "C6, C7",
    expected: "Only X is steered, once (at its Write's result, its next call or its SubagentStop); never the main agent A. One audit: writer, claimant A/X.",
    async play(scene) {
      const a = await scene.open("A", scene.checkouts.main);
      const dispatch = await scene.dispatch(a);
      const x = scene.subagent(a, "X");
      await scene.hook(x, { hook_event_name: "SubagentStart" });
      await scene.writeTool(x, scene.checkout("main", "pkg", "sub.py"), BREAKS);
      await scene.read(a);
      await scene.hook(x, SUBAGENT_STOP);
      await dispatch.end();
      await scene.finish();
    },
    judge: outcome => ({
      steers: steersAre(outcome, { "A/X": 1 }),
      record: recordIs(outcome, "main/pkg/sub.py", { attribution: "writer", claimants: "A/X" }),
    }),
  },
  {
    id: "S2b",
    title: "Subagent X's shell command writes a violation it does not name; the main agent calls a tool before X stops",
    constraints: "C6, C9",
    expected: "Only X is steered, once (its Bash result, its next call or its SubagentStop); never A. One audit: writer, claimant A/X.",
    async play(scene) {
      const a = await scene.open("A", scene.checkouts.main);
      const dispatch = await scene.dispatch(a);
      const x = scene.subagent(a, "X");
      await scene.hook(x, { hook_event_name: "SubagentStart" });
      const gen = await scene.bashBegin(x, "python3 tools/gen.py");
      await scene.write(scene.checkout("main", "pkg", "generated.py"), BREAKS, "X's command writes");
      await gen.end();
      await scene.read(a);
      await scene.hook(x, SUBAGENT_STOP);
      await dispatch.end();
      await scene.finish();
    },
    judge: outcome => ({
      steers: steersAre(outcome, { "A/X": 1 }),
      record: recordIs(outcome, "main/pkg/generated.py", { attribution: "writer", claimants: "A/X" }),
    }),
  },
  {
    id: "S2c",
    title: "Subagent X leaves a command running in the background, which writes after its result; A calls a tool; X stops",
    constraints: "C6, C10 (background task)",
    expected: "Only X is steered, once (its next call or its SubagentStop); never A. One audit: writer, claimant A/X.",
    async play(scene) {
      const a = await scene.open("A", scene.checkouts.main);
      const dispatch = await scene.dispatch(a);
      const x = scene.subagent(a, "X");
      await scene.hook(x, { hook_event_name: "SubagentStart" });
      // run_in_background: Claude Code answers the call at once and the command goes on.
      const server = await scene.bashBegin(x, "npm run dev", undefined, { run_in_background: true });
      await server.end();
      await scene.write(scene.checkout("main", "pkg", "background.py"), BREAKS, "X's background command writes");
      await scene.read(a);
      await scene.hook(x, SUBAGENT_STOP);
      await dispatch.end();
      await scene.finish();
    },
    judge: outcome => ({
      steers: steersAre(outcome, { "A/X": 1 }),
      record: recordIs(outcome, "main/pkg/background.py", { attribution: "writer", claimants: "A/X" }),
    }),
  },
  {
    id: "S3",
    title: "Sessions A and B both run a command in main when a file there is written",
    constraints: "C12, C13",
    expected: "A steered once, B steered once. One audit of main/pkg/both.py: tie, claimants A and B.",
    async play(scene) {
      const a = await scene.open("A", scene.checkouts.main);
      const b = await scene.open("B", scene.checkouts.main);
      const build = await scene.bashBegin(a, "npm run build");
      const test = await scene.bashBegin(b, "python3 -m pytest");
      await scene.write(scene.checkout("main", "pkg", "both.py"), BREAKS, "one of the commands writes");
      await build.end();
      await test.end();
      await scene.finish();
    },
    judge: outcome => ({
      steers: steersAre(outcome, { A: 1, B: 1 }),
      record: recordIs(outcome, "main/pkg/both.py", { attribution: "tie", claimants: "A,B", owner: "-" }),
    }),
  },
  {
    id: "S4",
    title: "Orchestrator O runs `cd ../w1 && …` while its worker W's command runs in w1 and writes",
    constraints: "C9 (home outranks reach), C11",
    expected: "Only W is steered, once. One audit of w1/pkg/worker.py: writer, claimant W.",
    async play(scene) {
      const o = await scene.open("O", scene.checkouts.main);
      // Orca starts the worker from the orchestrator's shell, which passes RERAIL_SESSION_ID on.
      const w = await scene.open("W", scene.checkouts.w1, { RERAIL_SESSION_ID: sessionId("O") });
      const gen = await scene.bashBegin(w, "python3 tools/gen.py");
      const look = await scene.bashBegin(o, "cd ../w1 && git log --oneline -3");
      await scene.write(scene.checkout("w1", "pkg", "worker.py"), BREAKS, "W's command writes");
      await look.end();
      await gen.end();
      await scene.finish();
    },
    judge: outcome => ({
      steers: steersAre(outcome, { W: 1 }),
      record: recordIs(outcome, "w1/pkg/worker.py", { attribution: "writer", claimants: "W" }),
    }),
  },
  {
    id: "S5",
    title: "A person edits main while session A, open there, runs no call",
    constraints: "C14, C15",
    expected: "Nobody is steered. One audit of main/pkg/person.py: unattributed, Log, owned by no session.",
    async play(scene) {
      await scene.open("A", scene.checkouts.main);
      await scene.write(scene.checkout("main", "pkg", "person.py"), BREAKS, "a person writes");
      await scene.finish();
    },
    judge: outcome => ({
      steers: steersAre(outcome, {}),
      record: recordIs(outcome, "main/pkg/person.py", { attribution: "unattributed", claimants: "-", owner: "-", mode: "log" }),
    }),
  },
  {
    id: "S6",
    title: "Session A's Write tool names a file in main while session B's command runs in main",
    constraints: "C7 (#1196 class)",
    expected: "Only A is steered, once. One audit of main/pkg/edited.py: writer, claimant A.",
    async play(scene) {
      const a = await scene.open("A", scene.checkouts.main);
      const b = await scene.open("B", scene.checkouts.main);
      const test = await scene.bashBegin(b, "python3 -m pytest");
      await scene.writeTool(a, scene.checkout("main", "pkg", "edited.py"), BREAKS);
      await test.end();
      await scene.finish();
    },
    judge: outcome => ({
      steers: steersAre(outcome, { A: 1 }),
      record: recordIs(outcome, "main/pkg/edited.py", { attribution: "writer", claimants: "A" }),
    }),
  },
  {
    id: "S7",
    title: "A person edits worktree w2, where no session works, while session A's command runs in main",
    constraints: "C1",
    expected: "Nobody is steered. Nothing recorded for w2; w1, w2 and w3 never listed or read: only main, where A works.",
    async play(scene) {
      const a = await scene.open("A", scene.checkouts.main);
      const test = await scene.bashBegin(a, "npm test");
      await scene.write(scene.checkout("w2", "person.py"), BREAKS, "a person writes");
      await test.end();
      await scene.finish();
    },
    judge: outcome => {
      const elsewhere = outcome.read.filter(path => /^w[123]\//u.test(path));
      const w2 = outcome.flagged.filter(audit => audit.checkout === "w2");
      return {
        steers: steersAre(outcome, {}),
        record: expectAll([[w2.length === 0, `${w2.length} audits of w2`], [elsewhere.length === 0, `read ${elsewhere.join(", ")}`]]),
      };
    },
  },
  {
    id: "S8",
    title: "A code generator writes a file for idle session A and registers it with `rerail provenance claim`",
    constraints: "C10",
    expected: "The claim is recorded; A is steered once. One audit of main/pkg/codegen.py: writer, claimant A.",
    async play(scene) {
      await scene.open("A", scene.checkouts.main);
      // The generator runs from A's shell, which carries RERAIL_SESSION_ID (Rerail's SessionStart hook writes it to
      // CLAUDE_ENV_FILE), so the claim names A without --session.
      const claim = await cli(scene.build, scene.baseEnv, ["provenance", "claim", "pkg/codegen.py"], scene.checkouts.main, { RERAIL_SESSION_ID: sessionId("A") });
      scene.note("the generator runs `rerail provenance claim pkg/codegen.py`", claim);
      await scene.write(scene.checkout("main", "pkg", "codegen.py"), BREAKS, "the generator writes");
      await scene.finish();
      return { claimExit: claim.code, claimOutput: `${claim.stdout}${claim.stderr}`.trim().split("\n")[0] };
    },
    judge: outcome => {
      const audit = recordIs(outcome, "main/pkg/codegen.py", { attribution: "writer", claimants: "A" });
      return {
        steers: steersAre(outcome, { A: 1 }),
        record: expectAll([[outcome.extra.claimExit === 0, `claim exited ${String(outcome.extra.claimExit)}`], [audit.ok, audit.why]]),
      };
    },
  },
  {
    id: "S9",
    title: "Session P's shell starts a child session C (lineage through CLAUDE_ENV_FILE)",
    constraints: "Lineage (Agents and provenance)",
    expected: "P's SessionStart writes `export RERAIL_SESSION_ID=<P>` to CLAUDE_ENV_FILE; C's session row records it was dispatched by P.",
    async play(scene) {
      const envFile = join(scene.root, "claude-env-P.sh");
      await writeFile(envFile, "");
      await scene.open("P", scene.checkouts.main, { CLAUDE_ENV_FILE: envFile });
      const written = await readFile(envFile, "utf8");
      scene.note("P's CLAUDE_ENV_FILE after SessionStart", written);
      await scene.open("C", scene.checkouts.w1, { RERAIL_SESSION_ID: sessionId("P") });
      await scene.finish();
      return { envFileWritten: written.includes(`RERAIL_SESSION_ID=${sessionId("P")}`) };
    },
    judge: outcome => ({
      record: expectAll([
        [outcome.extra.envFileWritten === true, "P's env file does not carry its id"],
        [outcome.extra.dispatchedByOfC === "P", `C dispatched by ${String(outcome.extra.dispatchedByOfC)}`],
      ]),
    }),
  },
];

// ---------------------------------------------------------------------------------------------------------------------
// Running and reporting

interface RunResult {
  readonly scenario: string;
  readonly build: string;
  readonly run: number;
  readonly rawFile: string;
  readonly outcome: Outcome;
  readonly verdict: { steers?: Verdict; record?: Verdict };
}

function labelOf(sessions: Map<string, SessionHandle>, id: string | null | undefined, agent?: string): string {
  if (id === null || id === undefined) return "-";
  const session = [...sessions.values()].find(each => each.id === id);
  const name = session?.label ?? id;
  return agent === undefined || agent === "" ? name : `${name}/${agent}`;
}

function outcomeOf(scene: ScenarioRun, store: StoreSnapshot, read: Record<string, boolean>, extra: Record<string, unknown>): Outcome {
  const steers: Record<string, string[]> = {};
  const notes: Record<string, string[]> = {};
  for (const hook of scene.hooks) {
    const label = `${hook.event}${hook.tool === undefined ? "" : `(${hook.tool})`}`;
    if (hook.steered) (steers[hook.agent] ??= []).push(label);
    if (hook.note !== undefined) (notes[hook.agent] ??= []).push(label);
  }
  const checkoutOf = (root: string): string => CHECKOUTS.find(name => scene.checkouts[name] === root) ?? root;
  const flagged = store.audits
    .filter(audit => audit.violations.some(violation => violation.ruleId === RULE_ID))
    .map(audit => ({
      owner: labelOf(scene.sessions, audit.sessionId),
      attribution: audit.attribution === undefined ? "(no column)" : audit.attribution ?? "NULL",
      claimants: audit.claimants === undefined ? "(no table)" : audit.claimants.map(claimant => labelOf(scene.sessions, claimant.sessionId, claimant.agentId)).sort().join(",") || "-",
      mode: audit.mode,
      checkout: checkoutOf(audit.workspaceRoot),
      paths: [...new Set(audit.violations.filter(violation => violation.ruleId === RULE_ID).map(violation => `${checkoutOf(audit.workspaceRoot)}/${violation.path ?? "?"}`))].sort().join(", "),
      violations: audit.violations.filter(violation => violation.ruleId === RULE_ID).length,
      logReason: audit.logReason === undefined ? "(no column)" : audit.logReason ?? "NULL",
      at: audit.startedAt - scene.started,
    }));
  const hookErrors = scene.hooks.filter(hook => hook.exitCode !== 0 || hook.stderr.trim() !== "").map(hook => `${hook.agent} ${hook.event}: exit ${hook.exitCode} ${hook.stderr.trim().slice(0, 300)}`);
  return { steers, notes, flagged, auditsTotal: store.audits.length, read: Object.keys(read).filter(path => read[path]), extra, hookErrors };
}

async function runOnce(scenario: Scenario, build: Build, index: number): Promise<RunResult> {
  const fixture = await makeFixture(build);
  const scene = new ScenarioRun(build, fixture.root, fixture.checkouts, fixture.env);
  const probes = probePaths(fixture.checkouts, fixture.control);
  await markUnread(probes);
  let extra: Record<string, unknown> = {};
  let failure: string | undefined;
  try {
    extra = (await scenario.play(scene)) ?? {};
  } catch (error) {
    failure = error instanceof Error ? error.stack ?? error.message : String(error);
  }
  const read = await readSince(probes);
  const store = snapshot(scene.databasePath);
  const daemon = await stopDaemon(build, fixture.env, fixture.checkouts.main);
  if (scenario.id === "S9") {
    const child = store.sessions.find(row => row.session_id === sessionId("C"));
    const by = child?.dispatched_by_session_id;
    extra = {
      ...extra,
      dispatchedByOfC: child === undefined ? "(no session row)" : !("dispatched_by_session_id" in child) ? "(no column)" : labelOf(scene.sessions, typeof by === "string" ? by : null),
    };
  }
  if (failure !== undefined) extra = { ...extra, failure };
  const outcome = outcomeOf(scene, store, read, extra);
  const failed: Verdict = { ok: false, why: `harness failure: ${failure?.split("\n")[0] ?? ""}` };
  const verdict = failure === undefined ? scenario.judge(outcome) : { steers: failed, record: failed };
  const rawFile = join(OUT, "raw", scenario.id, `${build.name}-run${index}.json`);
  await mkdir(dirname(rawFile), { recursive: true });
  await writeFile(rawFile, JSON.stringify({
    scenario: { id: scenario.id, title: scenario.title, expected: scenario.expected },
    build: { name: build.name, engine: build.engine === undefined ? "(tree's own)" : "RERAIL_ENGINE_PATH" },
    root: fixture.root,
    startedAt: scene.started,
    checkouts: fixture.checkouts,
    sessions: Object.fromEntries([...scene.sessions.values()].map(session => [session.label, session.id])),
    steps: scene.steps,
    hooks: scene.hooks,
    store,
    accessTimes: read,
    daemon: { pid: daemon.pid, stopped: daemon.stopped, logErrors: daemon.log.split("\n").filter(line => /error|warn/iu.test(line)).slice(0, 50) },
    outcome,
    verdict,
  }, null, 2));
  await rm(fixture.root, { recursive: true, force: true }).catch(() => undefined);
  return { scenario: scenario.id, build: build.name, run: index, rawFile: relative(REPO_ROOT, rawFile), outcome, verdict };
}

/**
 * The part of an outcome the determinism check compares: who was steered and how often, the notes, the audits and the
 * reads. Which hook carried a steer is left out: an agent's steer rides its next hook, which can be one call later when
 * the audit ends after that call's answer, and the tables show the hook of every run.
 */
function signature(outcome: Outcome): string {
  const counts = (byAgent: Record<string, string[]>) => Object.entries(byAgent).map(([agent, hooks]) => [agent, hooks.length]).sort();
  return JSON.stringify({ steers: counts(outcome.steers), notes: counts(outcome.notes), flagged: outcome.flagged.map(({ at: _at, ...audit }) => audit), read: outcome.read });
}

function cell(text: string): string {
  return text.replace(/\|/gu, "\\|").replace(/\n/gu, " ");
}

function describeSteers(outcome: Outcome): string {
  const entries = Object.entries(outcome.steers);
  if (entries.length === 0) return "nobody";
  return entries.map(([agent, hooks]) => `${agent} ×${hooks.length} (${hooks.join(", ")})`).join("; ");
}

function describeAudits(outcome: Outcome): string {
  if (outcome.flagged.length === 0) return "none";
  return outcome.flagged.map(audit => `${audit.paths}: owner ${audit.owner}, ${audit.attribution}, claimants ${audit.claimants}, ${audit.mode}${audit.logReason !== "(no column)" && audit.logReason !== "NULL" ? ` (${audit.logReason})` : ""}`).join("<br>");
}

function describeVerdict(verdict: Verdict | undefined): string {
  if (verdict === undefined) return "n/a";
  return verdict.ok ? "yes" : `no: ${verdict.why}`;
}

function report(results: readonly RunResult[], versions: Record<string, string>, generated: string): string {
  const lines: string[] = [];
  lines.push("# Attribution A/B: results", "");
  lines.push("The report of the run below of `benchmark/attribution-ab/run.ts`, which writes it. Each row comes from the raw file");
  lines.push("named in it (paths relative to the repository root; `tmp/` is ignored by Git, so the raw files stay on the machine");
  lines.push("that ran it).", "");
  lines.push(`- old: ${versions.old}`, `- new: ${versions.new}`, `- runs per scenario and build: ${RUNS}`, `- generated: ${generated}`);
  lines.push(...(NOTE === undefined ? [] : [`- note: ${NOTE}`]), "");
  lines.push("Reproduce (from the repository root, `<old-tree>` a checkout of the old commit with `npm run build:js` done, `<engine>` an");
  lines.push("engine built from its `native/`):", "");
  lines.push("```sh");
  lines.push("git worktree add --detach <old-tree> <old-commit> && ln -s \"$PWD/node_modules\" <old-tree>/node_modules");
  lines.push("(cd <old-tree> && nice -n 19 npm run build:js)");
  lines.push(`nice -n 19 node --import tsx benchmark/attribution-ab/run.ts --old <old-tree> --old-engine <engine> --runs ${RUNS}`);
  lines.push("git worktree remove --force <old-tree>");
  lines.push("```", "");
  lines.push("Steers are counted from hook answers whose text carries the rule's message; `A/X` is subagent X of session A. Audits");
  lines.push("are the rows of `audits` that found the rule's violation, with `attribution`, `log_reason` and `audit_claimants` where");
  lines.push("the build's store has them (`(no column)`, `(no table)` where it does not). \"Read outside main\" lists the probe paths");
  lines.push("whose access time moved: some process listed the folder or read the file. \"Steers correct\" judges who was steered");
  lines.push("and how often; \"Record correct\" judges the audits (and, for S7, what was read) against the design's expectation.");
  lines.push("\"Same outcome\" compares, across a build's runs, the agents steered and how often, notes, audits and reads.", "");
  lines.push("## Summary", "");
  lines.push("| Scenario | Constraints | Steers correct (old / new) | Record correct (old / new) | Same outcome every run (old / new) |");
  lines.push("| --- | --- | --- | --- | --- |");
  for (const scenario of SCENARIOS) {
    const of = (build: string) => results.filter(result => result.scenario === scenario.id && result.build === build);
    const tally = (build: string, part: "steers" | "record") => of(build).some(result => result.verdict[part] !== undefined)
      ? `${of(build).filter(result => result.verdict[part]?.ok === true).length}/${of(build).length}`
      : "n/a";
    const same = (build: string) => new Set(of(build).map(result => signature(result.outcome))).size === 1 ? "yes" : "no";
    if (of("old").length + of("new").length === 0) continue;
    lines.push(`| ${scenario.id} | ${scenario.constraints} | ${tally("old", "steers")} / ${tally("new", "steers")} | ${tally("old", "record")} / ${tally("new", "record")} | ${same("old")} / ${same("new")} |`);
  }
  lines.push("");
  for (const scenario of SCENARIOS) {
    const rows = results.filter(result => result.scenario === scenario.id);
    if (rows.length === 0) continue;
    lines.push(`## ${scenario.id}: ${scenario.title}`, "");
    lines.push(`Constraints: ${scenario.constraints}. Expected (per the design): ${scenario.expected}`, "");
    lines.push("| Build | Run | Steers (agent ×n, at hooks) | Audits that found the violation | Read outside main | Steers correct | Record correct | Raw |");
    lines.push("| --- | --- | --- | --- | --- | --- | --- | --- |");
    for (const row of rows) {
      const outside = row.outcome.read.filter(path => !path.startsWith("main/")).join(", ") || "none";
      lines.push(`| ${row.build} | ${row.run} | ${cell(describeSteers(row.outcome))} | ${cell(describeAudits(row.outcome))} | ${cell(outside)} | ${cell(describeVerdict(row.verdict.steers))} | ${cell(describeVerdict(row.verdict.record))} | \`${row.rawFile}\` |`);
    }
    const extras = rows.filter(row => Object.keys(row.outcome.extra).length > 0 || row.outcome.hookErrors.length > 0 || Object.keys(row.outcome.notes).length > 0);
    if (extras.length > 0) {
      lines.push("");
      for (const row of extras) {
        const parts: string[] = [];
        if (Object.keys(row.outcome.notes).length > 0) parts.push(`notes: ${JSON.stringify(row.outcome.notes)}`);
        for (const [key, value] of Object.entries(row.outcome.extra)) parts.push(`${key}: ${JSON.stringify(value)}`);
        if (row.outcome.hookErrors.length > 0) parts.push(`hook errors: ${JSON.stringify(row.outcome.hookErrors)}`);
        lines.push(`- ${row.build} run ${row.run}: ${cell(parts.join("; "))}`);
      }
    }
    lines.push("");
  }
  return `${lines.join("\n")}\n`;
}

async function versionOf(build: Build): Promise<string> {
  const { stdout } = await run("git", ["-C", build.tree, "rev-parse", "--short=10", "HEAD"]);
  const dirty = (await run("git", ["-C", build.tree, "status", "--porcelain", "--untracked-files=no"])).stdout.trim() !== "";
  return `commit ${stdout.trim()}${dirty ? " with the working tree's uncommitted changes" : ""}, engine ${build.engine === undefined ? "the tree's own" : "from RERAIL_ENGINE_PATH"}`;
}

async function main(): Promise<void> {
  for (const build of BUILDS) {
    if (!existsSync(join(build.tree, "dist", "hosts", "claude", "claude-hook.js"))) throw new Error(`${build.name}: ${build.tree} has no dist/ (run npm run build:js there)`);
    if (build.engine !== undefined && !existsSync(build.engine)) throw new Error(`${build.name}: no engine at ${build.engine}`);
  }
  const versions = { old: await versionOf(BUILDS[0]!), new: await versionOf(BUILDS[1]!) };
  if (process.argv.includes("--report-only")) {
    await writeFile(RESULTS, report(await resultsOnDisk(), versions, (await stat(join(OUT, "raw"))).mtime.toISOString()));
    process.stdout.write(`Wrote ${relative(REPO_ROOT, RESULTS)} from ${relative(REPO_ROOT, join(OUT, "raw"))}\n`);
    return;
  }
  const results: RunResult[] = [];
  const scenarios = SCENARIOS.filter(scenario => ONLY === undefined || ONLY.includes(scenario.id));
  for (const scenario of scenarios) {
    for (let index = 1; index <= RUNS; index++) {
      for (const build of BUILDS) {
        const result = await runOnce(scenario, build, index);
        results.push(result);
        process.stdout.write(`${scenario.id} ${build.name} run ${index}: steers ${describeVerdict(result.verdict.steers)}; record ${describeVerdict(result.verdict.record)}; steered ${describeSteers(result.outcome)}\n`);
      }
    }
  }
  await mkdir(OUT, { recursive: true });
  await writeFile(join(OUT, "results.json"), JSON.stringify(results, null, 2));
  await writeFile(RESULTS, report(results, versions, new Date().toISOString()));
  process.stdout.write(`Wrote ${relative(REPO_ROOT, RESULTS)} and ${relative(REPO_ROOT, join(OUT, "results.json"))}\n`);
}

/**
 * The runs of an earlier `run.ts` read back from their raw files (`--report-only`), judged again by the scenarios'
 * judges, so the report can change without running the builds again.
 */
async function resultsOnDisk(): Promise<RunResult[]> {
  const results: RunResult[] = [];
  for (const scenario of SCENARIOS) {
    for (let index = 1; index <= RUNS; index++) {
      for (const build of BUILDS) {
        const rawFile = join(OUT, "raw", scenario.id, `${build.name}-run${index}.json`);
        if (!existsSync(rawFile)) continue;
        const raw: unknown = JSON.parse(await readFile(rawFile, "utf8"));
        if (typeof raw !== "object" || raw === null || !("outcome" in raw)) throw new Error(`${rawFile}: no outcome`);
        // The outcome is the one this script wrote, read back as it wrote it.
        const outcome = raw.outcome as Outcome;
        const failure = outcome.extra.failure;
        const failed: Verdict = { ok: false, why: `harness failure: ${String(failure).split("\n")[0]}` };
        const verdict = failure === undefined ? scenario.judge(outcome) : { steers: failed, record: failed };
        results.push({ scenario: scenario.id, build: build.name, run: index, rawFile: relative(REPO_ROOT, rawFile), outcome, verdict });
      }
    }
  }
  return results;
}

await main();
