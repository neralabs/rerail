/**
 * The scene every case of the attribution suite plays in (docs/attribution-registry.md): one started repository whose
 * main checkout and three linked worktrees sit side by side, as Orca lays them out, a rule on Steer that flags
 * `print(…)` in Python, and sessions of a hook host (Claude Code: each call names its folder) opened in any of them.
 *
 * The cases speak only of what a person or an agent sees: which session was steered, what the store recorded and how
 * the rule's figures count it, which checkouts the engine watched and listed. Everything that names the engine's
 * insides is here, so the architecture can change under the cases. Today each checkout's sessions share one runtime,
 * as the engine service routes them, and every runtime shares one `RepositoryWorktreeWalks` over one `TreeWatch`. The
 * registry that replaces `RepositoryWorktreeWalks` changes `start` and `settle`, and nothing a case calls.
 */
import { execFileSync } from "node:child_process";
import { mkdir, realpath, stat, writeFile } from "node:fs/promises";
import { setTimeout as delay } from "node:timers/promises";
import { dirname, join, relative, sep } from "node:path";
import Database from "better-sqlite3";
import { expect, vi } from "vitest";
import { DatabaseApiStores, invokeOperation, operations } from "../../../../src/api/index.js";
import { ADAPTER_CAPABILITIES, type AdapterDelivery, type AdapterEvent, type AdapterSession, type CallEffect, type RerailHost } from "../../../../src/engine/adapter-contract.js";
import { SqliteAuditStore, type RuleActivityTotals, type ViolationHistoryEntry } from "../../../../src/engine/audit/audit-store.js";
import { CodeRuleBridge } from "../../../../src/engine/code-rule/code-rule-bridge.js";
import { codeRuleSchema } from "../../../../src/engine/code-rule/code-rule-schema.js";
import { RepositoryWorktreeWalks } from "../../../../src/engine/code-rule/worktree-walks.js";
import { RerailRuntime } from "../../../../src/runtime/index.js";
import { temporaryDirectories, testEmbedder } from "../../../support/hook-events.js";
import { setUpTestRepository } from "../../../support/repository-rules.js";
import { StampTreeWatch } from "../../code-rule/worktree-walks/support/stamp-tree-watch.js";

/** What a runtime keeps of the sessions it suspended, as the engine service keeps it for its runtimes. */
type SuspendedSessions = NonNullable<ConstructorParameters<typeof RerailRuntime>[0]["suspendedSessions"]>;
type SessionSuspension = Parameters<SuspendedSessions["keep"]>[0];

export const RULE = "test:print";
/** The text the rule's steer carries: a delivery that steers for the rule holds it. */
const MESSAGE = "No print";

const printRule = codeRuleSchema.parse({
  format: "rerail.policy/v1", id: RULE, revision: 1, mode: "steer", scope: { include: ["**/*.py"], exclude: [] },
  clauses: [{ id: "print", violation: { code: "P", anchor: "witness.span", message: MESSAGE }, forbid: { ast: { language: "python", rule: { pattern: "print($ARG)" } } } }],
});

/** Text that breaks the rule once, on its first line. */
export const BREAKS = "print(1)\n";
/** Text that breaks nothing. */
export const CLEAN = "x = 1\n";

const temporaryDirectory = temporaryDirectories("rerail-attribution-");

export function git(cwd: string, ...args: string[]): void {
  execFileSync("git", ["-c", "user.name=Rerail", "-c", "user.email=rerail@local", ...args], { cwd, stdio: "ignore" });
}

/**
 * Waits until the filesystem's clock has moved past every stamp written so far, so a write that follows cannot share a
 * stamp with one before it: what tells a person's write from the end of a call that ran just before it.
 */
async function tick(root: string): Promise<void> {
  const probe = join(root, ".tick");
  await writeFile(probe, "");
  const before = (await stat(probe)).mtimeMs;
  for (let attempt = 0; attempt < 400; attempt++) {
    await delay(5);
    await writeFile(probe, "");
    if ((await stat(probe)).mtimeMs > before) return;
  }
  throw new Error("the filesystem clock did not move");
}

/** One recorded audit, as the store holds it, with the column the registry adds (`undefined` in a store without it). */
export interface RecordedAudit {
  readonly auditId: string;
  readonly sessionId: string | null;
  readonly repositoryId: string | null;
  readonly mode: "steer" | "log";
  readonly workspaceRoot: string;
  /** `writer`, `tie` or `unattributed`. */
  readonly attribution: string | undefined;
  /** Where the change came from: `agent`, `git`, `rerail`, `unknown`, `scan` or `none` (#1617). */
  readonly origin: string;
  /** Of Git's change, the operation its reflog names. */
  readonly gitOperation: string | undefined;
  /** The paths it checked, relative to `workspaceRoot`. */
  readonly paths: readonly string[];
  /** One entry per violation it found. */
  readonly ruleIds: readonly string[];
}

/** What a session's answer brought it. */
export interface Answer {
  readonly deliveries: readonly AdapterDelivery[];
  /** Each line of a delivery that steers for the rule. */
  readonly steers: readonly string[];
}

function answer(deliveries: readonly AdapterDelivery[]): Answer {
  return { deliveries, steers: deliveries.flatMap(delivery => delivery.content.split("\n").filter(line => line.includes(MESSAGE))) };
}

function joined(...answers: Answer[]): Answer {
  return { deliveries: answers.flatMap(each => each.deliveries), steers: answers.flatMap(each => each.steers) };
}

/** A call begun and not ended: `end` is its result. */
export interface RunningCall {
  /** The call's tool call id, as the host named it. */
  readonly id: string;
  /** What the call's start answered (`PreToolUse`): where Rerail could stop or steer the call itself. */
  readonly started: Answer;
  end(options?: { failed?: boolean }): Promise<Answer>;
}

/** What one agent does: a session's own agent, or one of its subagents. */
export interface SceneAgent {
  /** A Write tool call naming `path`; `cwd`, the folder the hook names (the agent's folder by default). */
  write(path: string, text: string, options?: { cwd?: string; failed?: boolean }): Promise<Answer>;
  /** A Write tool call that writes and is not ended: `end` is its result; a turn's end before it interrupts it. */
  beginWrite(path: string, text: string, options?: { cwd?: string }): Promise<RunningCall>;
  /**
   * A shell call begun at `cwd` (the agent's folder by default), running `command` until `end`. `background`: Claude
   * Code's `run_in_background`, whose result comes at once while the command goes on.
   */
  shell(command: string, options?: { cwd?: string; background?: boolean }): Promise<RunningCall>;
  /**
   * A shell call that runs `run` between its start and its result. `touches`: a path `run` writes, whose notice the
   * result waits for, as a real command's write has been told of by the time its result comes.
   */
  run(command: string, run: () => Promise<unknown>, options?: { cwd?: string; touches?: string }): Promise<Answer>;
  /** A read-only call, after the walks settle: the agent's next answer, with what a walk behind found. */
  next(): Promise<Answer>;
}

/** A subagent running under its session, as Claude Code sends it: its calls carry its `agent_id`. */
export interface SceneSubagent extends SceneAgent {
  readonly agentId: string;
  /** `SubagentStop`: what it answers reaches the subagent, and keeps it working. */
  stop(): Promise<Answer>;
}

export interface SceneSession extends SceneAgent {
  readonly id: string;
  /** The folder the session started in (physical). */
  readonly folder: string;
  /**
   * The session's agent hands work to subagent `agentId` with its Agent tool, whose call runs until `done` ends it.
   * `cwd`: where the subagent's calls run (the session's folder by default; a worktree for `isolation: "worktree"`).
   */
  dispatch(agentId: string, options?: { cwd?: string }): Promise<{ subagent: SceneSubagent; done(): Promise<Answer> }>;
  /**
   * The session's agent starts subagent session `childId` with its dispatch tool (OMP's `task`), whose call runs until
   * `done` ends it: where a subagent is a session of its own (`provenance.agents: "sessions"`), as in OMP and Pi. `cwd`:
   * where the child starts (the session's folder by default; a worktree for an isolated subagent).
   */
  spawn(childId: string, options?: { cwd?: string }): Promise<{ child: SceneSession; done(): Promise<Answer> }>;
  /** The turn's end (`Stop`). */
  turnEnd(): Promise<Answer>;
  /** The engine service's idle suspension (30 minutes quiet, here at once); the session's next event resumes it. */
  suspend(): Promise<void>;
  /** Settles once the session's code rules have opened, or failed to: what a session opened with `rulesOpen: false` did not wait for. */
  rulesOpened(): Promise<void>;
  end(): Promise<void>;
}

/** How a scene session opens. */
export interface SessionOptions {
  /** Unless false, its first turn ends and its walks are waited for. */
  readonly firstTurn?: boolean;
  /** The session whose agent started this one, as its adapter tells it (`AdapterSession.dispatchedBy`). */
  readonly dispatchedBy?: string;
  /** Its coding agent: Claude Code by default. Its profile says whether its calls name their folder. */
  readonly host?: RerailHost;
  /** Unless false, the session is handed back once its code rules have opened; false hands it back at once. */
  readonly rulesOpen?: boolean;
}

export interface Scene {
  /** The scene's folder (physical): the checkouts, the store and the sessions' files are in it. */
  readonly root: string;
  readonly main: string;
  /** `w1`, `w2`, `w3`: linked worktrees beside `main`, none started of its own. */
  readonly worktrees: readonly [string, string, string];
  readonly databasePath: string;
  /**
   * Opens session `id` in `folder` and, unless `firstTurn` is false, ends its first turn and waits for its walks.
   * `dispatchedBy`: the session whose agent started this one, as its hook reads it from `RERAIL_SESSION_ID` in the
   * environment the new agent inherited from the dispatching agent's shell.
   */
  session(id: string, folder: string, options?: SessionOptions): Promise<SceneSession>;
  /** A write no session's call makes: a person's editor, a formatter on save. */
  personWrites(path: string, text: string): Promise<void>;
  /** A program no session's call runs (`git` in a person's terminal); `touches`, a path it writes. */
  personRuns(run: () => Promise<unknown>, touches: string): Promise<void>;
  /** Writes `path` now, as whatever program runs: within a call left running, the call's command writing it. */
  writes(path: string, text: string): Promise<void>;
  /**
   * A program declares that `session` (its subagent `agentId`, if given) wrote `paths` (absolute), through Rerail's API
   * as `rerail provenance claim` calls it: a code generator, a formatter daemon, a dev server writing for an agent.
   */
  declare(claim: { sessionId: string; agentId?: string; paths: readonly string[] }): Promise<void>;
  /** Waits for every walk the sessions asked for, and its taking. */
  settle(): Promise<void>;
  /** The daemon stops and starts again: the store and the sessions' ledgers stay, nothing held in memory does. */
  restart(): Promise<void>;
  /** Every recorded audit that checked `path` (absolute), oldest first. */
  auditsOf(path: string): RecordedAudit[];
  /** The sessions an audit steered (`audit_claimants`). */
  claimants(auditId: string): string[];
  /** The evidence each of an audit's claimants had (`audit_claimants`), by session. */
  evidence(auditId: string): Array<{ session: string; basis: string | null; toolCallId: string | null }>;
  /** The rule's figures in History by rule. */
  activity(): (RuleActivityTotals & Record<string, unknown>) | undefined;
  /** The rule's violations in the history, newest first, as the dashboard lists them. */
  history(): Array<ViolationHistoryEntry & Record<string, unknown>>;
  /** The checkouts sessions hold, even when the operating system has ended their watches. */
  registered(): ReadonlySet<string>;
  /** Which of the scene's checkouts the engine's watch holds now. */
  watched(): string[];
  /** The session that started `sessionId`, as the store records it (`sessions.dispatched_by_*`); undefined for none. */
  lineage(sessionId: string): { sessionId: string; agentId?: string } | undefined;
  /**
   * Ends the scene, once every audit it recorded names its change's source: none left null, none `unknown` for an
   * agent's change, and every claimant with its evidence (#1617).
   */
  close(): Promise<void>;
}

/** How the scene is laid out. */
export interface SceneOptions {
  /** Where the sessions' records are kept, relative to `main` (`RERAIL_STORAGE_ROOT` inside the checkout); beside the checkouts by default. */
  readonly recordsIn?: string;
  /**
   * Each folder's runtime in an engine service of its own, each keeping its own suspended sessions, as the daemon's hook
   * server and native session server do; one engine service for every runtime by default.
   */
  readonly servicePerFolder?: boolean;
}

/**
 * The scene: `main` with `w1`, `w2` and `w3` beside it, each holding `src/app.py` (clean), committed. Only `main` is
 * recorded and started; a worktree is adopted the first time the engine meets it (#461).
 */
export async function scene({ recordsIn, servicePerFolder = false }: SceneOptions = {}): Promise<Scene> {
  const root = await realpath(await temporaryDirectory({ started: false }));
  const databasePath = join(root, "rerail.sqlite");
  const main = join(root, "main");
  const storageRoot = recordsIn === undefined ? join(root, "sessions") : join(main, recordsIn);
  await mkdir(join(main, "src"), { recursive: true });
  await writeFile(join(main, "src", "app.py"), CLEAN);
  await writeFile(join(main, ".gitignore"), ".tick\n");
  git(main, "init", "--quiet", "--initial-branch=main");
  git(main, "add", ".");
  git(main, "commit", "--quiet", "-m", "seed");
  setUpTestRepository(main, { library: [{ kind: "code", rule: printRule }] }, databasePath);
  const worktrees = ["w1", "w2", "w3"].map(name => join(root, name)) as [string, string, string];
  for (const worktree of worktrees) git(main, "worktree", "add", "--quiet", "--detach", worktree);
  await tick(root);

  // Each session's evaluator, so `settle` can wait for the walks it asked for.
  const opening = vi.spyOn(CodeRuleBridge.prototype, "openWorkspace");
  let watch = new StampTreeWatch();
  let walks = new RepositoryWorktreeWalks({ treeWatch: watch, gapMs: 0 });
  // The suspended sessions, kept across the runtimes as an engine service keeps them, until the daemon restarts: by
  // engine service, one for every runtime unless each folder has one of its own.
  let suspended = new Map<string, Map<string, SessionSuspension>>();
  const suspendedSessions = (folder: string): SuspendedSessions => {
    const service = servicePerFolder ? folder : "";
    const kept = (): Map<string, SessionSuspension> => {
      let map = suspended.get(service);
      if (map === undefined) suspended.set(service, (map = new Map()));
      return map;
    };
    return {
      keep: suspension => void kept().set(suspension.descriptor.sessionId, suspension),
      get: sessionId => kept().get(sessionId),
      take: sessionId => {
        const suspension = kept().get(sessionId);
        kept().delete(sessionId);
        return suspension;
      },
    };
  };
  const runtimes = new Map<string, RerailRuntime>();
  let event = 0;
  const nextId = (what: string) => `${what}-${++event}`;

  const runtimeFor = (folder: string): RerailRuntime => {
    let runtime = runtimes.get(folder);
    if (runtime === undefined) {
      runtime = new RerailRuntime({
        storageRoot, databasePath, workspaceRoot: folder, embedder: testEmbedder, autostart: false,
        startGate: true, worktreeWalks: walks, suspendedSessions: suspendedSessions(folder),
      });
      runtimes.set(folder, runtime);
    }
    return runtime;
  };

  const settle = async (): Promise<void> => {
    for (const bridge of new Set(opening.mock.contexts as CodeRuleBridge[])) {
      await bridge.settleWalk();
      await bridge.settleWorktreeWalk();
      await bridge.settle().catch(() => undefined);
    }
  };

  /**
   * Writes with `write`, then waits until the watch has handed on a notice for the checkout holding `path`, when it
   * watches that checkout: a walk trusts a watched checkout no notice named, and the engine takes notices on its own
   * timer.
   */
  const written = async (path: string, write: () => Promise<unknown>): Promise<void> => {
    const told = watch.told.length;
    await write();
    const watchedRoot = [...watch.folders.keys()].find(candidate => path.startsWith(`${candidate}${sep}`));
    for (let waited = 0; watchedRoot !== undefined && waited < 3_000; waited += 10) {
      if (watch.told.slice(told).some(notice => notice.root === watchedRoot)) return;
      await delay(10);
    }
  };

  const writeFileIn = (path: string, text: string) => written(path, async () => {
    await mkdir(dirname(path), { recursive: true });
    await writeFile(path, text);
  });

  const open = async (id: string, start: string, { firstTurn = true, dispatchedBy, host = "claude-code", rulesOpen = true }: SessionOptions = {}): Promise<SceneSession> => {
    const folder = await realpath(start);
    const descriptor: AdapterSession = { host, sessionId: id, cwd: folder, ...(dispatchedBy === undefined ? {} : { dispatchedBy: { sessionId: dispatchedBy } }) };
    // A coding agent whose calls name no folder (OMP, Pi) sends none: the core cannot tell where its calls run.
    const perCallFolder = ADAPTER_CAPABILITIES[host].provenance.callFolder === "per-call";
    // Every event names its session, as a hook's does, so one that comes after a restart reopens it.
    const ingest = async (event: AdapterEvent) => answer(await runtimeFor(folder).ingest(event));
    const turnEnd = () => ingest({ kind: "turn-end", eventId: nextId("turn"), sessionId: id, session: descriptor, text: "" });

    /** The calls of one agent of the session: its own (`agentId` undefined), or a subagent's, whose hooks name it. */
    const agent = (agentId: string | undefined, home: string): SceneAgent => {
      const by = agentId === undefined ? {} : { agentId };
      // Each call carries what its adapter makes of it (`effect`); the tool names are Claude Code's, which no core reads.
      const call = (toolCallId: string, toolName: string, input: unknown, effect: CallEffect, cwd: string | undefined) => ingest({
        kind: "call", eventId: nextId("call"), sessionId: id, session: descriptor, toolCallId, toolName, input, effect,
        ...(perCallFolder ? { cwd: cwd ?? home } : {}), ...by,
      });
      // A result names no agent: the call it ends does.
      const result = (toolCallId: string, toolName: string, failed = false) => ingest({
        kind: "result", eventId: nextId("result"), sessionId: id, session: descriptor, toolCallId, toolName, output: failed ? "failed" : "ok",
        ...(failed ? { failed: true } : {}),
      });
      const calls: SceneAgent = {
        async write(path, text, { cwd, failed = false } = {}) {
          const toolCallId = nextId("write");
          const before = await call(toolCallId, "Write", { file_path: path, content: text }, { kind: "edit", files: [path] }, cwd);
          if (!failed) await writeFileIn(path, text);
          return joined(before, await result(toolCallId, "Write", failed));
        },
        async beginWrite(path, text, { cwd } = {}) {
          const toolCallId = nextId("write");
          const started = await call(toolCallId, "Write", { file_path: path, content: text }, { kind: "edit", files: [path] }, cwd);
          await writeFileIn(path, text);
          return { id: toolCallId, started, end: async ({ failed = false } = {}) => await result(toolCallId, "Write", failed) };
        },
        async shell(command, { cwd, background = false } = {}) {
          const toolCallId = nextId("shell");
          const input = { command, ...(background ? { run_in_background: true } : {}) };
          const started = await call(toolCallId, "Bash", input, { kind: "command", command, shell: "posix", background }, cwd);
          return { id: toolCallId, started, end: async ({ failed = false } = {}) => await result(toolCallId, "Bash", failed) };
        },
        async run(command, run, { cwd, touches } = {}) {
          const running = await calls.shell(command, cwd === undefined ? {} : { cwd });
          await (touches === undefined ? run() : written(touches, run));
          return await running.end();
        },
        async next() {
          await settle();
          const toolCallId = nextId("read");
          const before = await call(toolCallId, "Read", { file_path: join(home, "src", "app.py") }, { kind: "read" }, undefined);
          return joined(before, await result(toolCallId, "Read"));
        },
      };
      return calls;
    };

    await ingest({ kind: "session-start", eventId: nextId("start"), session: descriptor });
    if (rulesOpen) await runtimeFor(folder).codeRulesOpened(id);
    if (firstTurn) {
      await turnEnd();
      await settle();
    }
    const own = agent(undefined, folder);
    return {
      ...own,
      id,
      folder,
      async dispatch(agentId, { cwd } = {}) {
        const toolCallId = nextId("agent");
        await ingest({
          kind: "call", eventId: nextId("call"), sessionId: id, session: descriptor, toolCallId, toolName: "Agent",
          input: { subagent_type: "general-purpose", description: agentId, prompt: "Do the task." }, effect: { kind: "dispatch", agentId },
          ...(perCallFolder ? { cwd: folder } : {}),
        });
        const home = cwd === undefined ? folder : await realpath(cwd);
        const subagent: SceneSubagent = {
          ...agent(agentId, home),
          agentId,
          stop: () => ingest({ kind: "agent-stop", eventId: nextId("agent-stop"), sessionId: id, session: descriptor, agentId }),
        };
        await ingest({ kind: "agent-start", eventId: nextId("agent-start"), sessionId: id, session: descriptor, agentId, cwd: home });
        return { subagent, done: () => ingest({ kind: "result", eventId: nextId("result"), sessionId: id, session: descriptor, toolCallId, toolName: "Agent", output: "done" }) };
      },
      async spawn(childId, { cwd } = {}) {
        const toolCallId = nextId("task");
        await ingest({
          kind: "call", eventId: nextId("call"), sessionId: id, session: descriptor, toolCallId, toolName: "task",
          input: { assignment: "Do the task." }, effect: { kind: "dispatch" }, ...(perCallFolder ? { cwd: folder } : {}),
        });
        const child = await open(childId, cwd ?? folder, { host, dispatchedBy: id });
        return { child, done: () => ingest({ kind: "result", eventId: nextId("result"), sessionId: id, session: descriptor, toolCallId, toolName: "task", output: "done" }) };
      },
      turnEnd,
      async suspend() {
        await runtimeFor(folder).closeIdleSession(id, { evenIfOwing: true });
      },
      async rulesOpened() {
        await runtimeFor(folder).codeRulesOpened(id);
      },
      async end() {
        await ingest({ kind: "session-end", eventId: nextId("end"), sessionId: id, session: descriptor });
      },
    };
  };

  const readAudits = (): RecordedAudit[] => {
    const database = new Database(databasePath, { readonly: true });
    try {
      const rows = database.prepare("SELECT * FROM audits ORDER BY started_at, audit_id").all() as Array<Record<string, unknown>>;
      return rows.map(row => {
        const violations = JSON.parse(String(row.violations_json ?? "[]")) as Array<{ ruleId?: string }>;
        return {
          auditId: String(row.audit_id),
          sessionId: (row.session_id as string | null) ?? null,
          repositoryId: (row.repository_id as string | null) ?? null,
          mode: row.mode as "steer" | "log",
          workspaceRoot: String(row.workspace_root),
          attribution: row.attribution === undefined || row.attribution === null ? undefined : String(row.attribution),
          origin: String(row.origin),
          gitOperation: row.git_operation === undefined || row.git_operation === null ? undefined : String(row.git_operation),
          paths: JSON.parse(String(row.paths_json ?? "[]")) as string[],
          ruleIds: violations.flatMap(violation => (violation.ruleId === undefined ? [] : [violation.ruleId])),
        };
      });
    } finally {
      database.close();
    }
  };

  const store = new SqliteAuditStore(databasePath);
  const checkouts = [main, ...worktrees];
  return {
    root, main, worktrees, databasePath,
    session: open,
    writes: writeFileIn,
    async declare(claim) {
      // The operation `rerail provenance claim` calls; the provenance slice adds it to the API.
      const operation = operations.find(candidate => candidate.id === "provenance_claims_add");
      if (operation === undefined) throw new Error("Rerail's API has no provenance_claims_add operation");
      const stores = new DatabaseApiStores(databasePath, {
        health: () => ({ pid: process.pid, database: { path: databasePath, exists: true }, native: { ok: true } }),
        origin: () => "http://127.0.0.1:4737",
      });
      try {
        await invokeOperation(operation, stores, { ...claim, paths: [...claim.paths] }, { kind: "agent", checkout: main, folder: "" });
      } finally {
        stores.close();
      }
    },
    async personRuns(run, touches) {
      await tick(root);
      await written(touches, run);
      await tick(root);
    },
    async personWrites(path, text) {
      await tick(root);
      await writeFileIn(path, text);
      await tick(root);
    },
    settle,
    async restart() {
      for (const runtime of runtimes.values()) await runtime.dispose();
      runtimes.clear();
      walks.close();
      watch = new StampTreeWatch();
      walks = new RepositoryWorktreeWalks({ treeWatch: watch, gapMs: 0 });
      suspended = new Map();
    },
    auditsOf(path) {
      return readAudits().filter(audit => {
        const inside = relative(audit.workspaceRoot, path);
        return !inside.startsWith("..") && audit.paths.includes(inside.split(sep).join("/"));
      });
    },
    claimants(auditId) {
      const database = new Database(databasePath, { readonly: true });
      try {
        return (database.prepare("SELECT session_id FROM audit_claimants WHERE audit_id = ? ORDER BY session_id").all(auditId) as Array<{ session_id: string }>)
          .map(row => row.session_id);
      } finally {
        database.close();
      }
    },
    evidence(auditId) {
      const database = new Database(databasePath, { readonly: true });
      try {
        return database.prepare(`SELECT session_id AS session, basis, tool_call_id AS toolCallId FROM audit_claimants
          WHERE audit_id = ? ORDER BY session_id`).all(auditId) as Array<{ session: string; basis: string | null; toolCallId: string | null }>;
      } finally {
        database.close();
      }
    },
    activity: () => store.ruleActivity(0).get(RULE) as (RuleActivityTotals & Record<string, unknown>) | undefined,
    history: () => store.listViolationHistory({ since: 0, ruleId: RULE, limit: 100 }).violations as Array<ViolationHistoryEntry & Record<string, unknown>>,
    registered: () => walks.registrations.registered(),
    watched: () => checkouts.filter(checkout => watch.folders.has(checkout)),
    lineage(sessionId) {
      const database = new Database(databasePath, { readonly: true });
      try {
        const row = database.prepare("SELECT * FROM sessions WHERE session_id = ?").get(sessionId) as Record<string, unknown> | undefined;
        const by = row?.dispatched_by_session_id;
        if (typeof by !== "string") return undefined;
        const agent = row?.dispatched_by_agent_id;
        return { sessionId: by, ...(typeof agent === "string" ? { agentId: agent } : {}) };
      } finally {
        database.close();
      }
    },
    async close() {
      for (const runtime of runtimes.values()) await runtime.dispose();
      walks.close();
      store.close();
      opening.mockRestore();
      const database = new Database(databasePath, { readonly: true });
      try {
        const count = (query: string) => (database.prepare(query).get() as { n: number }).n;
        expect({
          withoutOrigin: count("SELECT count(*) AS n FROM audits WHERE origin = 'ongoing'"),
          agentsUnknown: count("SELECT count(*) AS n FROM audits WHERE origin = 'unknown' AND attribution IS NOT 'unattributed'"),
          claimantsWithoutEvidence: count("SELECT count(*) AS n FROM audit_claimants WHERE basis IS NULL"),
        }, "every audit names where its change came from (#1617)").toEqual({ withoutOrigin: 0, agentsUnknown: 0, claimantsWithoutEvidence: 0 });
      } finally {
        database.close();
      }
    },
  };
}
