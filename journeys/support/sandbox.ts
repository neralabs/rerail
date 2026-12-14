/**
 * A journey's sandbox: its own home, Rerail home, content store, npm cache and port block, a Git repository built for
 * the journey, a fake `gh`, and npm pointed at a candidate registry. Nothing in it reaches the user's or CI's real home,
 * daemon, browser or GitHub account. `env(actor)` is the environment a step runs in, as a person (every coding-agent
 * variable cleared) or as a coding agent (its variables set).
 */
import { spawnSync } from "node:child_process";
import { chmodSync, existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { delimiter, dirname, join } from "node:path";
import { DatabaseSync } from "node:sqlite";
import { AGENT_SESSION_VARIABLES } from "../../src/cli/index.js";
import { ENTRY_POINTS } from "../../src/engine/index.js";
import { DAEMON_STATE_FILE } from "../../src/runtime/index.js";
import { startCandidateRegistry, type CandidateRegistry } from "./registry/candidate-registry.js";
import { takePortBlock } from "./port-blocks.js";
import { listenerPids, listeningPorts } from "./port-listeners.js";
import { watchProgram, type WatchedRun } from "./process.js";
import { journeyBuild } from "./run-config.js";

/** How long a daemon that listens may take to write its `daemon.json`, when a sandbox closes. */
const DAEMON_FILE_WITHIN_MS = 20_000;
/** How long the block's ports may take to close after `rerail daemon stop` (it forces the daemon down after 10 s). */
const PORTS_FREE_WITHIN_MS = 20_000;

/** Polls `done` every 200 ms until it holds or `withinMs` passes; answers whether it held. */
export async function pollUntil(done: () => Promise<boolean> | boolean, withinMs: number): Promise<boolean> {
  const deadline = Date.now() + withinMs;
  for (;;) {
    if (await done()) return true;
    if (Date.now() >= deadline) return false;
    await new Promise((resolve) => setTimeout(resolve, 200));
  }
}

/**
 * The text logs a kept sandbox's `artifacts/logs` gets, the only files of it CI uploads besides `artifacts/`: from the
 * Rerail home, `daemon.log` and any other `*.log`, and the hooks' failure log (`hook-failures.jsonl` and the part moved
 * aside); npm's debug logs; and the sessions' events, read from the database ({@link keepTimeline}). An allowlist: never
 * the database, the device-secret store, the access token or a file that holds it. `daemon.json` is copied with its
 * access token blanked, and the token's value is blanked wherever a copied log has it.
 */
export function keepLogs(sandbox: Pick<Sandbox, "root" | "rerailHome">): void {
  const logs = join(sandbox.root, "artifacts", "logs");
  const token = accessTokenOf(sandbox.rerailHome);
  const blank = (text: string): string => (token === undefined ? text : text.replaceAll(token, "***"));
  const copy = (folder: string, keep: (name: string) => boolean, into: string): void => {
    const names = existsSync(folder) ? readdirSync(folder, { withFileTypes: true }).filter((entry) => entry.isFile() && keep(entry.name)).map((entry) => entry.name) : [];
    for (const name of names) {
      try {
        mkdirSync(join(logs, into), { recursive: true });
        writeFileSync(join(logs, into, name), blank(readFileSync(join(folder, name), "utf8")));
      } catch (error) {
        console.error(`could not keep ${join(folder, name)}: ${error instanceof Error ? error.message : String(error)}`);
      }
    }
  };
  copy(sandbox.rerailHome, (name) => name.endsWith(".log") || /^hook-failures\.jsonl(?:\.1)?$/u.test(name), "rerail-home");
  keepTimeline(sandbox.rerailHome, join(logs, "rerail-home"), blank);
  copy(join(sandbox.root, "npm-cache", "_logs"), (name) => name.endsWith(".log"), "npm");
  const daemonFile = join(sandbox.rerailHome, DAEMON_STATE_FILE);
  try {
    if (existsSync(daemonFile)) {
      const state = JSON.parse(readFileSync(daemonFile, "utf8")) as Record<string, unknown>;
      mkdirSync(join(logs, "rerail-home"), { recursive: true });
      writeFileSync(join(logs, "rerail-home", DAEMON_STATE_FILE), blank(`${JSON.stringify({ ...state, ...("accessToken" in state ? { accessToken: "***" } : {}) }, null, 2)}\n`));
    }
  } catch (error) {
    console.error(`could not keep ${daemonFile} without its token: ${error instanceof Error ? error.message : String(error)}`);
  }
}

/**
 * What a kept sandbox keeps of its files once its logs are in `artifacts/logs`: `artifacts` alone with
 * `RERAIL_JOURNEY_KEEP=artifacts`, set where nothing else of it leaves the machine (CI's runner); else everything.
 */
export function keptParts(): "artifacts" | "all" {
  return process.env.RERAIL_JOURNEY_KEEP === "artifacts" ? "artifacts" : "all";
}

/**
 * Removes from the kept sandbox at `root` what no one reads in it: npm's cache always (about 1.2 GB, since npx fetches
 * every system's engine package; its logs are in `artifacts/logs`), and with `artifacts` everything else but
 * `artifacts/`. A runner that kept every failed journey's whole sandbox ran out of disk (#1534). A file that cannot be
 * removed is left, and named.
 */
export function trimKept(root: string, keep: "artifacts" | "all"): void {
  for (const entry of readdirSync(root)) {
    if (keep === "artifacts" ? entry === "artifacts" : entry !== "npm-cache") continue;
    try {
      rmSync(join(root, entry), { recursive: true, force: true });
    } catch (error) {
      console.error(`could not remove ${join(root, entry)} from the kept sandbox: ${error instanceof Error ? error.message : String(error)}`);
    }
  }
}

/**
 * Keeps the sandbox at `root` for a person to read: its logs in `artifacts/logs` ({@link keepLogs}), less what no one
 * reads ({@link trimKept}). A daemon still running holds files in the Rerail home, so only npm's cache goes then. A
 * journey says its sandbox is kept at `root`, so this says when only `artifacts/` is.
 */
function keepSandbox(sandbox: Pick<Sandbox, "root" | "rerailHome">, daemonLeft: boolean): void {
  const keep = daemonLeft ? "all" : keptParts();
  keepLogs(sandbox);
  trimKept(sandbox.root, keep);
  if (keep === "artifacts") console.error(`only the sandbox's artifacts are kept, at ${join(sandbox.root, "artifacts")} (RERAIL_JOURNEY_KEEP=artifacts)`);
}

/** `ports`, each with the processes listening on it. */
function heldPorts(ports: readonly number[]): string {
  return ports.map((port) => `port ${port} (pid ${listenerPids(port).join(", ") || "unknown"})`).join(", ");
}

/** The event kinds whose payload the timeline keeps: when a session's code rules were not open yet, which rules ran, and what was steered. */
const TIMELINE_PAYLOADS = ["code-rules-pending", "rule-coverage", "steering-delivered"];

/**
 * Writes the sessions' events in the Rerail home's database to `into`/`events.tsv`, one a line: the session, the
 * milliseconds since its start, the event's kind, and for {@link TIMELINE_PAYLOADS} its payload. The database stays on
 * CI's runner; this is what shows whether a write fell before the session's code rules opened (#623). A database that
 * cannot be read keeps no timeline, and says why.
 */
function keepTimeline(rerailHome: string, into: string, blank: (text: string) => string): void {
  const file = join(rerailHome, "rerail.sqlite");
  if (!existsSync(file)) return;
  let database: DatabaseSync | undefined;
  try {
    database = new DatabaseSync(file, { readOnly: true });
    const rows = database.prepare(
      `SELECT e.session_id AS session, e.observed_at - s.started_at AS ms, e.kind AS kind,
              CASE WHEN e.kind IN (${TIMELINE_PAYLOADS.map(() => "?").join(", ")}) THEN e.payload_json ELSE '' END AS payload
         FROM events e JOIN sessions s ON s.session_id = e.session_id
        ORDER BY e.session_id, e.observed_at, e.sequence`,
    ).all(...TIMELINE_PAYLOADS) as Array<{ session: string; ms: number; kind: string; payload: string }>;
    const lines = rows.map((row) => [row.session, String(row.ms), row.kind, row.payload].join("\t"));
    mkdirSync(into, { recursive: true });
    writeFileSync(join(into, "events.tsv"), blank(["session\tms after its start\tkind\tpayload", ...lines, ""].join("\n")));
  } catch (error) {
    console.error(`could not keep the session events of ${file}: ${error instanceof Error ? error.message : String(error)}`);
  } finally {
    database?.close();
  }
}

/** The dashboard's access token, from the Rerail home's `access-token` or its `daemon.json`; undefined when neither has one. */
export function accessTokenOf(rerailHome: string): string | undefined {
  const read = (path: string): string | undefined => {
    try {
      return readFileSync(path, "utf8");
    } catch {
      return undefined;
    }
  };
  const stored = read(join(rerailHome, "access-token"))?.trim();
  if (stored !== undefined && stored !== "") return stored;
  try {
    const token = (JSON.parse(read(join(rerailHome, DAEMON_STATE_FILE)) ?? "{}") as { accessToken?: unknown }).accessToken;
    return typeof token === "string" && token !== "" ? token : undefined;
  } catch {
    return undefined;
  }
}

export type Actor = "person" | { agent: "claude-code" | "codex" | "cursor"; sessionId: string };

export interface Sandbox {
  root: string;
  home: string;
  rerailHome: string;
  repo: string;
  ports: { first: number; count: number };
  registry: CandidateRegistry;
  env(actor: Actor): NodeJS.ProcessEnv;
  /**
   * The variables the sandbox itself sets in `env(actor)` (its home, Rerail's settings, npm's, Git's and `gh`'s
   * configuration, the browser, `PATH`), and nothing inherited: each name here is the sandbox's, whatever its value.
   */
  ownEnv(actor: Actor): NodeJS.ProcessEnv;
  /** Where the sandbox's stand-in `gh` records each call's arguments, one line a call. */
  ghLog: string;
  /**
   * Runs the installed launcher's CLI (`<rerailHome>/current/dist/cli/cli.js`); before Rerail is installed it fails.
   * `env` is laid over the actor's environment for this run alone; a variable set to undefined is removed. A run still
   * going at `killAfterMs` is ended, with every process it started, and answers `killed`.
   */
  rerail(args: string[], options?: { actor?: Actor; cwd?: string; input?: string; env?: NodeJS.ProcessEnv; killAfterMs?: number }): Promise<WatchedRun>;
  /**
   * Stops the registry, makes sure nothing listens on the port block any more, and frees it; removes the sandbox's files
   * unless `keepFiles`, as after a failed journey. A daemon still on the block is stopped with `rerail daemon stop`,
   * once its `daemon.json` is there (a daemon writes it after it listens). Anything still listening then fails the close,
   * naming each port and process; the block stays taken and the files are kept. No process is killed. Kept files get
   * the text logs under `artifacts/logs` ({@link keepLogs}), since only `artifacts/` leaves CI's runner, and lose what
   * no one reads ({@link trimKept}).
   */
  close(options?: { keepFiles?: boolean }): Promise<void>;
}

/** The variable each coding agent sets in its shell, with its value (Codex's names the session). */
function agentVariables(agent: { agent: "claude-code" | "codex" | "cursor"; sessionId: string }): Record<string, string> {
  switch (agent.agent) {
    case "claude-code":
      return { CLAUDECODE: "1" };
    case "codex":
      return { CODEX_THREAD_ID: agent.sessionId };
    case "cursor":
      return { CURSOR_AGENT: "1" };
  }
}

/**
 * The repositories a journey starts from, each small and the same on every run:
 * - `react-ts`: the package.json and source `scripts/host/azure/guest.sh` (make_project) builds, a small React and
 *   TypeScript project;
 * - `python`: a Python package with a `pyproject.toml`;
 * - `eslint`: a JavaScript project with ESLint and its own lint config (`eslint.config.js`), whose rules set-up reads;
 * - `no-pack`: a Go module, a language no rule pack covers;
 * - `empty`: no files.
 */
export type RepositoryKind = "react-ts" | "python" | "eslint" | "no-pack" | "empty";

const REPOSITORY_FILES: Record<RepositoryKind, Record<string, string>> = {
  "react-ts": {
    "package.json": '{ "name": "proj", "private": true, "dependencies": { "react": "^19.0.0" }, "devDependencies": { "typescript": "^5.0.0" } }\n',
    "src/index.ts": "export const answer = 42;\n",
  },
  python: {
    "pyproject.toml": '[project]\nname = "proj"\nversion = "0.1.0"\nrequires-python = ">=3.10"\n',
    "app/__init__.py": "",
    "app/main.py": "def answer() -> int:\n    return 42\n",
  },
  eslint: {
    "package.json": '{ "name": "proj", "private": true, "type": "module", "devDependencies": { "eslint": "^9.0.0" } }\n',
    "eslint.config.js": 'export default [{ files: ["**/*.js"], rules: { "no-var": "error", "eqeqeq": "error", "no-console": "off" } }];\n',
    "src/index.js": "export const answer = 42;\n",
  },
  "no-pack": {
    "go.mod": "module example.invalid/proj\n\ngo 1.22\n",
    "main.go": "package main\n\nfunc main() {}\n",
  },
  empty: {},
};

/**
 * Runs `git <args>` in `cwd` as the sandbox's builder, who commits the repository's first files. It reads no Git
 * configuration of the machine's: no global file (a missing one is read as empty) and no system one, so a developer's
 * `core.hooksPath`, template or signing set-up never runs on the sandbox's commits.
 */
function builderGit(cwd: string, ...args: string[]): void {
  const env = { ...Object.fromEntries(Object.entries(process.env).filter(([name]) => !name.startsWith("GIT_"))), GIT_CONFIG_GLOBAL: join(cwd, ".no-global-gitconfig"), GIT_CONFIG_NOSYSTEM: "1" };
  const result = spawnSync("git", ["-c", "user.name=rerail", "-c", "user.email=rerail@example.invalid", "-c", "commit.gpgsign=false", ...args], { cwd, env, encoding: "utf8" });
  if (result.status !== 0) throw new Error(`git ${args.join(" ")} failed: ${result.stderr}`);
}

/** Makes a Git repository of `kind` in `folder`, its files committed as `init`. */
export function buildRepository(folder: string, kind: RepositoryKind): void {
  mkdirSync(folder, { recursive: true });
  builderGit(folder, "init", "-q");
  const files = Object.entries(REPOSITORY_FILES[kind]);
  for (const [path, text] of files) {
    mkdirSync(dirname(join(folder, path)), { recursive: true });
    writeFileSync(join(folder, path), text);
  }
  if (files.length === 0) {
    builderGit(folder, "commit", "-q", "--allow-empty", "-m", "init");
    return;
  }
  builderGit(folder, "add", "-A");
  builderGit(folder, "commit", "-qm", "init");
}

/**
 * A `gh` that records its arguments in `log`, one line a call: a newline inside an argument (a multi-line GraphQL
 * query) is logged as a space, so every call is read whole. `signed-out` fails every call, as `gh` does with no login. `signed-in`
 * answers as a person's signed-in `gh` with nothing filed: `auth status` succeeds, and every other call prints `[]` and
 * succeeds, a write among them, which the log then shows.
 */
function writeFakeGh(bin: string, log: string, gh: "signed-out" | "signed-in"): void {
  mkdirSync(bin, { recursive: true });
  const posix = gh === "signed-out"
    ? `#!/bin/sh\nprintf '%s' "$*" | tr '\\n' ' ' >>'${log}'; printf '\\n' >>'${log}'\nexit 1\n`
    : `#!/bin/sh\nprintf '%s' "$*" | tr '\\n' ' ' >>'${log}'; printf '\\n' >>'${log}'\nif [ "$1 $2" = "auth status" ]; then echo "github.com"; echo "  Logged in to github.com account journey-person (keyring)"; exit 0; fi\necho "[]"\nexit 0\n`;
  writeFileSync(join(bin, "gh"), posix);
  chmodSync(join(bin, "gh"), 0o755);
  const cmd = gh === "signed-out"
    ? `@echo off\r\necho %* >>"${log}"\r\nexit /b 1\r\n`
    : `@echo off\r\necho %* >>"${log}"\r\nif "%1 %2"=="auth status" (\r\necho github.com\r\necho   Logged in to github.com account journey-person\r\nexit /b 0\r\n)\r\necho []\r\nexit /b 0\r\n`;
  writeFileSync(join(bin, "gh.cmd"), cmd);
}

/** Variables that carry a GitHub login, or point at where a tool keeps its configuration. */
const LEAKING = /^(?:GH|GITHUB)_(?:ENTERPRISE_)?TOKEN$|^XDG_|^GIT_CONFIG/u;

/** This process's environment without another run's Rerail settings, its coding-agent markers, its npm configuration and any GitHub login or tool configuration location. */
function inheritedEnvironment(): NodeJS.ProcessEnv {
  const dropped = (name: string): boolean => name.startsWith("RERAIL_") || AGENT_SESSION_VARIABLES.includes(name) || /^npm_config_/iu.test(name) || LEAKING.test(name);
  return Object.fromEntries(Object.entries(process.env).filter(([name]) => !dropped(name)));
}

/** Windows keeps per-user data under these, not under the home folder alone. */
function windowsFolders(home: string): NodeJS.ProcessEnv {
  return process.platform === "win32" ? { APPDATA: join(home, "AppData", "Roaming"), LOCALAPPDATA: join(home, "AppData", "Local") } : {};
}

/**
 * `gh: "signed-in"` gives the sandbox a stand-in `gh` that answers as a signed-in person's (`writeFakeGh`).
 * `rerailHome: "default"` puts the Rerail home where a person who sets no `RERAIL_HOME` has it, `<home>/.rerail`; by
 * default it is its own folder in the sandbox, which no other file of the sandbox's home can share. `contentStore:
 * "default"` leaves the content store where a person who sets no `RERAIL_CONTENT_STORE_PATH` has it, a file in the
 * sandbox's home named for its release's store format (docs/how-setup-works.md, "The content store"), so a release
 * after an update starts its own store as on a person's computer; by default it is one file in the sandbox, whatever
 * the release. `cloneOf` names a repository the sandbox's repository is a clone of, as a teammate clones it, in place of
 * one built of `repo`'s kind.
 */
export async function createSandbox(options: { name: string; repo?: RepositoryKind; cloneOf?: string; rerailHome?: "default" | "separate"; contentStore?: "default" | "separate"; gh?: "signed-out" | "signed-in" }): Promise<Sandbox> {
  const root = mkdtempSync(join(tmpdir(), `rerail-journey-${options.name.replace(/[^A-Za-z0-9-]/gu, "-").slice(0, 24)}-`));
  const home = join(root, "home");
  const rerailHome = options.rerailHome === "default" ? join(home, ".rerail") : join(root, "rerail-home");
  const repo = join(root, "repo");
  const bin = join(root, "bin");
  const ghLog = join(root, "gh-calls.log");
  const block = await takePortBlock();
  let registry: CandidateRegistry | undefined;
  try {
    for (const folder of [home, rerailHome, join(home, ".claude"), join(home, ".codex"), join(home, ".cursor")]) mkdirSync(folder, { recursive: true });
    writeFakeGh(bin, ghLog, options.gh ?? "signed-out");
    if (options.cloneOf === undefined) buildRepository(repo, options.repo ?? "react-ts");
    else builderGit(root, "clone", "-q", options.cloneOf, repo);
    registry = await startCandidateRegistry({ build: journeyBuild() });
  } catch (error) {
    await block.release();
    rmSync(root, { recursive: true, force: true });
    throw error;
  }
  const candidateRegistry = registry;

  const ownEnv = (actor: Actor): NodeJS.ProcessEnv => ({
    HOME: home,
    USERPROFILE: home,
    ...windowsFolders(home),
    // Safety flags: no daemon started behind a step's back, no change to the real shell profile, no keychain.
    RERAIL_AUTOSTART: "0",
    RERAIL_MODIFY_PATH: "0",
    RERAIL_DEVICE_SECRET_STORE: "file",
    // The default home is where a person who sets no RERAIL_HOME has it: Rerail finds it, so nothing names it.
    ...(options.rerailHome === "default" ? {} : { RERAIL_HOME: rerailHome }),
    ...(options.contentStore === "default" ? {} : { RERAIL_CONTENT_STORE_PATH: join(root, "content-store") }),
    npm_config_registry: `${candidateRegistry.url}/`,
    npm_config_cache: join(root, "npm-cache"),
    npm_config_userconfig: join(root, "npmrc"),
    npm_config_globalconfig: join(root, "npmrc-global"),
    // npm revalidates what it cached, so a moved `latest` shows on its next request.
    npm_config_prefer_online: "true",
    XDG_CONFIG_HOME: join(home, ".config"),
    XDG_DATA_HOME: join(home, ".local", "share"),
    XDG_CACHE_HOME: join(home, ".cache"),
    XDG_STATE_HOME: join(home, ".local", "state"),
    GIT_CONFIG_GLOBAL: join(home, ".gitconfig"),
    GIT_CONFIG_NOSYSTEM: "1",
    BROWSER: "none",
    // The inherited PATH stays whole (git and node sit beside a real gh); the stub folder goes first. A real gh that
    // still runs finds no login: no token, and its configuration folder is empty. Then Rerail's launcher folder
    // (`<Rerail home>/bin`, LAUNCHER_DIR), which set-up adds to a person's shell profile (RERAIL_MODIFY_PATH=0 keeps it
    // from this machine's), so a coding agent's session runs `rerail feedback` and the like as the steer tells it to.
    PATH: [bin, join(rerailHome, "bin"), process.env.PATH ?? ""].join(delimiter),
    GH_CONFIG_DIR: join(home, ".config", "gh"),
    GH_PROMPT_DISABLED: "1",
    GH_NO_UPDATE_NOTIFIER: "1",
    ...(actor === "person" ? {} : agentVariables(actor)),
  });
  const env = (actor: Actor): NodeJS.ProcessEnv => ({ ...inheritedEnvironment(), ...ownEnv(actor) });

  const rerail: Sandbox["rerail"] = (args, runOptions = {}) => {
    const runEnv = Object.fromEntries(Object.entries({ ...env(runOptions.actor ?? "person"), ...runOptions.env }).filter(([, value]) => value !== undefined));
    return watchProgram(process.execPath, [join(rerailHome, "current", ENTRY_POINTS.cli), ...args], { cwd: runOptions.cwd ?? repo, env: runEnv, input: runOptions.input, killAfterMs: runOptions.killAfterMs });
  };

  const listening = (): Promise<number[]> => listeningPorts(block.first, block.count);
  /**
   * Stops a daemon still listening on the block, once its `daemon.json` is there, and answers what still listens after,
   * with what `rerail daemon stop` said; nothing when the block is free.
   */
  const stopDaemonOnBlock = async (): Promise<{ ports: number[]; stop: string } | undefined> => {
    if ((await listening()).length === 0) return undefined;
    let stop = "Rerail is not installed in the sandbox, so no `rerail daemon stop` ran";
    const installed = existsSync(join(rerailHome, "current", ENTRY_POINTS.cli));
    if (installed) {
      const written = await pollUntil(() => existsSync(join(rerailHome, DAEMON_STATE_FILE)), DAEMON_FILE_WITHIN_MS);
      const stopped = await rerail(["daemon", "stop"]);
      stop = `${written ? "" : `no ${DAEMON_STATE_FILE} within ${DAEMON_FILE_WITHIN_MS / 1000} s; `}rerail daemon stop exited ${stopped.status}: ${`${stopped.stdout}${stopped.stderr}`.trim()}`;
    }
    let ports: number[] = [];
    // With no stop run, nothing will free the ports: they are read once.
    if (await pollUntil(async () => (ports = await listening()).length === 0, installed ? PORTS_FREE_WITHIN_MS : 0)) return undefined;
    return { ports, stop };
  };

  return {
    root,
    home,
    rerailHome,
    repo,
    ports: { first: block.first, count: block.count },
    registry: candidateRegistry,
    env,
    ownEnv,
    ghLog,
    rerail,
    close: async ({ keepFiles = false } = {}) => {
      await candidateRegistry.close();
      const left = await stopDaemonOnBlock();
      if (keepFiles || left !== undefined) keepSandbox({ root, rerailHome }, left !== undefined);
      if (left !== undefined) throw new Error(`the sandbox's port block is still in use: ${heldPorts(left.ports)}. ${left.stop}. The block stays taken, and the sandbox's files are kept at ${root}.`);
      await block.release();
      if (!keepFiles) rmSync(root, { recursive: true, force: true });
    },
  };
}
