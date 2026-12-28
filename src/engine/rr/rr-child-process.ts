/**
 * The `.rerail` runner's child process, started and bounded: the same Node that runs this process (or, once an upgrade
 * of Node removed its binary, the one `nodeForChildren` finds in its place), on `rr-child.js`, in a folder of its own
 * that holds the request, the answer and the run's outputs, removed when the child ends however it ends. The child
 * runs with a thread cap (`RERAIL_THREADS`); past its deadline, past its memory budget, or when the caller aborts, it
 * is killed. A child never outlives this process: they are killed as it exits, and a child whose parent is gone ends
 * itself (`rr-child.ts`). A repository's resident session child (`startSessionChild`, `rr-session.ts`) is started here
 * too, and lives on from run to run.
 *
 * The children's folders hold copies of the source a run reads and what it found there, so they are kept where the
 * rest of Rerail's data is: below the Rerail home (`RR_CHILDREN_FOLDER`), this user's alone, removed with the home's
 * data, and each named for the process that made it: its pid and when it started. A process with no home it may write
 * (a command in a sandbox that may write only its workspace and the temporary folder, or on a machine Rerail never set
 * up) never makes one for this: its children's folders are in the system's temporary folder (`TEMP_CHILD_FOLDER_PREFIX`),
 * named for it the same way. A process killed outright removes none of its own: the next daemon to start, and
 * `rerail scrub`, remove every folder in either place whose owner is gone (`removeLeftoverChildFolders`).
 */
import type { ChildProcess } from "node:child_process";
import { accessSync, constants, existsSync, lstatSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { constants as osConstants, getPriority, setPriority, tmpdir } from "node:os";
import { createRequire } from "node:module";
import type { Socket } from "node:net";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { spawn, spawnSync } from "../child-process.js";
import { removeScratch } from "../file-replace.js";
import { nodeForChildren } from "../node/node-path.js";
import { ENTRY_POINTS, PACKAGE_ROOT } from "../package-root.js";
import { processStartedAtThroughEngine, processState, START_CLOCK_SLACK_MS } from "../process-liveness.js";
import { defaultRerailHome } from "../storage/rerail-home.js";
import { type RrBudgets, RUNNER_SETTINGS } from "./rr-budgets.js";
import type { RrChildRequest, RrChildResult, RrMemoryReport } from "./rr-messages.js";

/** In the Rerail home: the folder of every child's own folder. */
export const RR_CHILDREN_FOLDER = "rr";

/** In the system's temporary folder: what begins the name of a child's folder made there, where the home is not writable. */
export const TEMP_CHILD_FOLDER_PREFIX = "rerail-rr-";

/** A child's folder's name: its kind, then the pid of the process that made it and when that process started (`childFolder`). */
const CHILD_FOLDER_NAME = /^(?:run|session)-(\d+)-(\d+)-/u;

/** Whether `home` is a folder that is there and this process may write in. */
function writableFolder(home: string): boolean {
  try {
    if (!statSync(home).isDirectory()) return false;
    accessSync(home, constants.W_OK);
    return true;
  } catch {
    return false;
  }
}

/**
 * A new folder for one child of `kind`, named for this process: its pid and its start. In the Rerail home's
 * `RR_CHILDREN_FOLDER` where the home is there and writable, which is then made too; else in the system's temporary
 * folder (`TEMP_CHILD_FOLDER_PREFIX`), and the home is never made for it. Each is this user's alone (0700): what a child
 * writes there is source text and findings.
 */
function childFolder(kind: "run" | "session"): string {
  const name = `${kind}-${process.pid}-${Math.round(performance.timeOrigin)}-`;
  const home = defaultRerailHome();
  if (writableFolder(home)) {
    try {
      const parent = join(home, RR_CHILDREN_FOLDER);
      mkdirSync(parent, { recursive: true, mode: 0o700 });
      return mkdtempSync(join(parent, name));
    } catch {
      // A home whose `rr` cannot be made or written in (not a folder, another owner's): the temporary folder, below.
    }
  }
  return mkdtempSync(join(tmpdir(), `${TEMP_CHILD_FOLDER_PREFIX}${name}`));
}

/**
 * What `removeLeftoverChildFolders` did: the folders it removed, those it left because their owner still runs (it
 * removes them as its children end), and those it could not remove, with why.
 */
export interface LeftoverChildFolders {
  removed: string[];
  inUse: { folder: string; owner: number }[];
  failed: { folder: string; error: string }[];
}

/**
 * Whether the process that made a child's folder, `owner` started at `started` (epoch ms), still runs: a process at
 * that pid that runs and, where its start can be read (this process's own; others' through `startedAt`), started
 * then, give or take the clock's slack. A process that took the pid later is another, whose folders are named for its
 * own start. Where no start can be read (macOS), a running process at the pid is taken for the owner: a folder is kept
 * rather than one of a running child removed.
 */
function ownerRuns(owner: number, started: number, startedAt: (pid: number) => number | undefined): boolean {
  if (owner === process.pid) return Math.abs(started - performance.timeOrigin) <= START_CLOCK_SLACK_MS;
  if (processState(owner) === "gone") return false;
  const now = startedAt(owner);
  return now === undefined || Math.abs(now - started) <= START_CLOCK_SLACK_MS;
}

/**
 * The child's folders in `parent` whose names begin with `prefix` and then name a child's folder (`CHILD_FOLDER_NAME`),
 * each with its owner's pid and start. In a folder others share (`shared`: the system's temporary folder), only a real
 * folder of this user's is one: never a link, nor another user's.
 */
function childFoldersIn(parent: string, prefix: string, shared: boolean): { folder: string; owner: number; started: number }[] {
  if (!existsSync(parent)) return [];
  return readdirSync(parent).flatMap(name => {
    if (!name.startsWith(prefix)) return [];
    const named = CHILD_FOLDER_NAME.exec(name.slice(prefix.length));
    const owner = Number(named?.[1] ?? Number.NaN);
    const started = Number(named?.[2] ?? Number.NaN);
    if (!Number.isSafeInteger(owner) || owner <= 0 || !Number.isSafeInteger(started)) return [];
    const folder = join(parent, name);
    if (shared) {
      try {
        const info = lstatSync(folder);
        if (!info.isDirectory() || (process.getuid !== undefined && info.uid !== process.getuid())) return [];
      } catch {
        return [];
      }
    }
    return [{ folder, owner, started }];
  });
}

/**
 * Removes each child's folder whose owner (the process its name carries, by pid and start: `ownerRuns`) is gone, from
 * the Rerail home `home` and from the temporary folder `temp`, where a process with no writable home makes them: a
 * process killed outright ran no exit handler, and its children may have been killed with it. A folder whose owner runs
 * is its child's still, and is left; anything not named as a child's folder is not Rerail's, and is not touched.
 * `startedAt` reads when the process at a pid started.
 */
export function removeLeftoverChildFolders(
  home: string = defaultRerailHome(),
  temp: string = tmpdir(),
  startedAt: (pid: number) => number | undefined = pid => processStartedAtThroughEngine(pid),
): LeftoverChildFolders {
  const done: LeftoverChildFolders = { removed: [], inUse: [], failed: [] };
  const found = [...childFoldersIn(join(home, RR_CHILDREN_FOLDER), "", false), ...childFoldersIn(temp, TEMP_CHILD_FOLDER_PREFIX, true)];
  for (const { folder, owner, started } of found) {
    if (ownerRuns(owner, started, startedAt)) {
      done.inUse.push({ folder, owner });
      continue;
    }
    try {
      removeDirectory(folder);
      done.removed.push(folder);
    } catch (error) {
      done.failed.push({ folder, error: error instanceof Error ? error.message : String(error) });
    }
  }
  return done;
}

export type RrKillReason = "deadline" | "memory" | "aborted";

/** How a child ended: with the addon's answer, killed, or failed (the addon threw, or the child did not answer). */
export type RrChildOutcome =
  | { status: "completed"; value: unknown; wallMs: number; peakRssBytes: number }
  | { status: "killed"; reason: RrKillReason; wallMs: number; peakRssBytes: number }
  | { status: "failed"; message: string };

/** Where a child runs, what bounds it, and what may stop it early. */
export interface RrChildOptions {
  cwd: string;
  budgets: RrBudgets;
  signal?: AbortSignal | undefined;
  /** Told each of the child's memory reports within its cap: what the pool's memory budget reads (`rr-run-slots.ts`). */
  reported?: ((rssBytes: number) => void) | undefined;
}

/** The child's request, made with `out`: an empty directory in the child's temporary directory, for a run's outputs. */
export type RrChildRequestOf = (out: string) => RrChildRequest;

/** The most of a child's stderr kept for a failure's message. */
const STDERR_TAIL = 4096;

/** The outcome of a child that did not start, `why`. */
function notStarted(why: string): RrChildOutcome {
  return { status: "failed", message: `the .rerail child process did not start: ${why}` };
}

/** The children running, each with its temporary directory. */
const live = new Map<ChildProcess, string>();
let killsOnExit = false;

/**
 * The children still running are killed as this process exits, and their temporary directories removed: none outlives
 * it. (A process killed outright runs no exit handler: its children then end themselves, `rr-child.ts`.)
 */
function killLiveOnExit(): void {
  if (killsOnExit) return;
  killsOnExit = true;
  process.once("exit", () => {
    for (const [child, directory] of live) {
      child.kill("SIGKILL");
      removeDirectory(directory);
    }
  });
}

/**
 * A child's temporary directory removed. On Windows a child just killed may still hold a file in it for a moment, so
 * removal retries, as Node's `rm` does with `maxRetries`.
 */
function removeDirectory(directory: string): void {
  rmSync(directory, { recursive: true, force: true, maxRetries: 5 });
}

/**
 * The child's Node arguments: its bundled entry where this module runs as the package ships it, or its TypeScript
 * source through `tsx` where this module runs from its source, as the tests run it.
 */
function childArguments(): string[] {
  if (!import.meta.url.endsWith(".ts")) return [join(PACKAGE_ROOT, ENTRY_POINTS.rrChild)];
  const tsx = pathToFileURL(createRequire(import.meta.url).resolve("tsx")).href;
  return ["--import", tsx, join(PACKAGE_ROOT, "src", "engine", "rr", "rr-child.ts")];
}

/**
 * This process's environment, for the child: its thread cap, its store, and none of the runner's own settings
 * (`RUNNER_SETTINGS`); the engine's own `RERAIL_RR_*` variables, such as the library `RERAIL_RR_LIB` names, are kept.
 *
 * With no store (`budgets.store` false, the default; `rr-budgets.ts` says why) the child runs with
 * `RERAIL_TAPE_CACHE=off`. With one, it keeps the engine's store of the checkout it runs in: the engine picks one per
 * working directory (`$TMPDIR/rerail-stores/<build>-<directory>.sqlite`, one owner process at a time), never the
 * daemon's content store, so runs of one checkout reuse each other's work and runs of two checkouts never share a
 * store. Either way a `RERAIL_TAPE_CACHE` this process has is not passed on (every `RERAIL_*` variable is also part
 * of a run's reuse key).
 */
function childEnvironment(budgets: RrBudgets): NodeJS.ProcessEnv {
  const kept = Object.entries(process.env).filter(([name]) => !RUNNER_SETTINGS.has(name) && name !== "RERAIL_TAPE_CACHE");
  return { ...Object.fromEntries(kept), RERAIL_THREADS: String(budgets.threads), ...(budgets.store ? {} : { RERAIL_TAPE_CACHE: "off" }) };
}

/**
 * A folder for one child (`childFolder`): its request written, readable by this user alone, an empty `out` for the
 * run, its result's path. The child writes what it writes there this user's alone too (`rr-child.ts`).
 */
function prepare(requestOf: RrChildRequestOf): { directory: string; args: string[]; resultFile: string } {
  const directory = childFolder("run");
  try {
    mkdirSync(join(directory, "out"), { mode: 0o700 });
    const requestFile = join(directory, "request.json");
    const resultFile = join(directory, "result.json");
    writeFileSync(requestFile, JSON.stringify(requestOf(join(directory, "out"))), { mode: 0o600 });
    return { directory, args: [...childArguments(), requestFile, resultFile], resultFile };
  } catch (error) {
    removeDirectory(directory);
    throw error;
  }
}

/** What the child wrote, or why there is nothing to read (`ended`: how the child ended). */
function readResult(resultFile: string, ended: string): RrChildResult | { failed: string } {
  if (!existsSync(resultFile)) return { failed: `the .rerail child process ${ended} without an answer` };
  const text = readFileSync(resultFile, "utf8");
  try {
    return JSON.parse(text) as RrChildResult;
  } catch {
    // A child stopped from outside (the system's out-of-memory killer) while it wrote its answer.
    return { failed: `the .rerail child process ${ended} with its answer cut short` };
  }
}

/** The outcome of a child that was not killed, from its result file. */
function finished(resultFile: string, ended: string, wallMs: number, peakRssBytes: number): RrChildOutcome {
  const result = readResult(resultFile, ended);
  if ("failed" in result) return { status: "failed", message: result.failed };
  if (!result.ok) return { status: "failed", message: result.message };
  return { status: "completed", value: result.value, wallMs, peakRssBytes: Math.max(peakRssBytes, result.peakRssBytes) };
}

/** Whether a message from the child is a memory report (`rr-child.ts`). */
function isMemoryReport(message: unknown): message is RrMemoryReport {
  return typeof message === "object" && message !== null && "rssBytes" in message && typeof message.rssBytes === "number";
}

/** One running child, watched until it ends. */
class Watched {
  readonly #started = performance.now();
  #peakRssBytes = 0;
  #reason: RrKillReason | undefined;
  #stderr = "";

  constructor(
    readonly child: ChildProcess,
    readonly budgets: RrBudgets,
    readonly reported: ((rssBytes: number) => void) | undefined,
  ) {}

  kill(reason: RrKillReason): void {
    this.#reason ??= reason;
    this.child.kill("SIGKILL");
  }

  /** A memory report from the child: past the budget, it is killed; within it, `reported` is told. */
  report(message: unknown): void {
    if (!isMemoryReport(message)) return;
    this.#peakRssBytes = Math.max(this.#peakRssBytes, message.rssBytes);
    if (message.rssBytes > this.budgets.memoryBytes) return this.kill("memory");
    this.reported?.(message.rssBytes);
  }

  stderr(chunk: Buffer): void {
    this.#stderr = (this.#stderr + chunk.toString("utf8")).slice(-STDERR_TAIL);
  }

  outcome(resultFile: string, code: number | null, signal: NodeJS.Signals | null): RrChildOutcome {
    const wallMs = Math.round(performance.now() - this.#started);
    if (this.#reason !== undefined) return { status: "killed", reason: this.#reason, wallMs, peakRssBytes: this.#peakRssBytes };
    const ended = `exited (${signal ?? `code ${code}`})${this.#stderr === "" ? "" : `: ${this.#stderr.trim()}`}`;
    return finished(resultFile, ended, wallMs, this.#peakRssBytes);
  }
}

/** `child` watched to its end: killed at its deadline, past its memory budget or on `signal`. */
function watch(child: ChildProcess, resultFile: string, options: RrChildOptions): Promise<RrChildOutcome> {
  const watched = new Watched(child, options.budgets, options.reported);
  // The child keeps this process up while it should (`letProcessEnd`); its deadline never does by itself.
  const deadline = setTimeout(() => watched.kill("deadline"), options.budgets.deadlineMs).unref();
  const abort = (): void => watched.kill("aborted");
  options.signal?.addEventListener("abort", abort, { once: true });
  child.on("message", message => watched.report(message));
  child.stderr?.on("data", (chunk: Buffer) => watched.stderr(chunk));
  const { promise, resolve } = Promise.withResolvers<RrChildOutcome>();
  child.once("error", error => resolve(notStarted(error.message)));
  child.once("close", (code, signal) => resolve(watched.outcome(resultFile, code, signal)));
  return promise.finally(() => {
    clearTimeout(deadline);
    options.signal?.removeEventListener("abort", abort);
    live.delete(child);
  });
}

/**
 * `child` below this process's priority (`RrBudgets.givesWay`): nice 19 where nice is a share of the processor; below
 * normal on Windows, whose classes are strict, so an idle one would get no core while anything else runs. A process
 * already that low keeps its own, which the child inherits. `platform`: whose classes it follows.
 */
export function giveWay(child: ChildProcess, platform: NodeJS.Platform = process.platform): void {
  letProcessEnd(child);
  const lower = platform === "win32" ? osConstants.priority.PRIORITY_BELOW_NORMAL : osConstants.priority.PRIORITY_LOW;
  if (child.pid === undefined || getPriority() >= lower) return;
  try {
    setPriority(child.pid, lower);
  } catch {
    // A child that has already ended has none to set; one the system refused runs at this process's.
  }
}

/**
 * `child` keeps this process up no longer than the process's own work does: no session waits for a child that gives way
 * (`buildYields`), so a command ends once its work has, and the child is killed as the process exits (`killLiveOnExit`).
 */
function letProcessEnd(child: ChildProcess): void {
  child.unref();
  child.channel?.unref();
  (child.stderr as Socket | null)?.unref();
}

/** The child started on the request `requestOf` makes, and its outcome once it ends; its temporary directory is gone by then. */
export async function runChild(
  requestOf: RrChildRequestOf,
  options: RrChildOptions,
  afterExit?: (directory: string, outcome: RrChildOutcome) => Promise<void>,
): Promise<RrChildOutcome> {
  if (options.signal?.aborted === true) return { status: "killed", reason: "aborted", wallMs: 0, peakRssBytes: 0 };
  const found = nodeForChildren();
  if ("missing" in found) return notStarted(found.missing);
  const { directory, args, resultFile } = prepare(requestOf);
  try {
    killLiveOnExit();
    const child = spawn(found.node, args, {
      cwd: options.cwd,
      env: childEnvironment(options.budgets),
      stdio: ["ignore", "ignore", "pipe", "ipc"],
    });
    live.set(child, directory);
    if (options.budgets.givesWay === true) giveWay(child);
    const outcome = await watch(child, resultFile, options);
    await afterExit?.(directory, outcome);
    return outcome;
  } finally {
    removeDirectory(directory);
  }
}

/**
 * `runChild` for a caller that cannot wait for a promise: the child runs to its end while this process waits, so it
 * has its deadline and thread cap but no memory watch, and nothing can abort it. Only a command may wait so: the daemon
 * answers every repository on its thread (`rr-rule-reads.ts`).
 */
export function runChildSync(requestOf: RrChildRequestOf, options: Omit<RrChildOptions, "signal">): RrChildOutcome {
  const found = nodeForChildren();
  if ("missing" in found) return notStarted(found.missing);
  const { directory, args, resultFile } = prepare(requestOf);
  try {
    const started = performance.now();
    const ran = spawnSync(found.node, args, {
      cwd: options.cwd,
      env: childEnvironment(options.budgets),
      stdio: ["ignore", "ignore", "pipe"],
      timeout: options.budgets.deadlineMs,
      killSignal: "SIGKILL",
    });
    const wallMs = Math.round(performance.now() - started);
    if (ran.error !== undefined && "code" in ran.error && ran.error.code === "ETIMEDOUT") return { status: "killed", reason: "deadline", wallMs, peakRssBytes: 0 };
    if (ran.error !== undefined) return notStarted(ran.error.message);
    const stderr = ran.stderr.toString("utf8").slice(-STDERR_TAIL).trim();
    return finished(resultFile, `exited (${ran.signal ?? `code ${ran.status}`})${stderr === "" ? "" : `: ${stderr}`}`, wallMs, 0);
  } finally {
    removeDirectory(directory);
  }
}

/**
 * A repository's resident session child as started (`startSessionChild`): the process, the directory its session keeps
 * its store in, and the end of that directory's removal once the child has ended (it never fails).
 */
export interface StartedSessionChild {
  readonly child: ChildProcess;
  readonly directory: string;
  readonly removed: Promise<void>;
}

/**
 * A repository's resident session child (`rr-child.ts --session`, decisions 0727 and 0790), started with the thread
 * cap and store setting of `budgets`. Its working directory (`childFolder`) holds the session's store and the numbered
 * output folders (`out/<n>`) that `rr-session.ts` assigns to runs. The child never works in a checkout:
 * each run names the checkout it reads, and a process whose working directory is in a
 * checkout keeps Windows from removing that folder, so a checkout could not be deleted or replaced while a session
 * works in it. Unlike a run's child it lives on, answering runs over its IPC channel until it is killed; it is killed
 * as this process exits, and its directory removed once it has ended. Throws, starting nothing, where no Node can
 * start it (`nodeForChildren`).
 */
export function startSessionChild(budgets: RrBudgets): StartedSessionChild {
  const found = nodeForChildren();
  if ("missing" in found) throw new Error(found.missing);
  const directory = childFolder("session");
  try {
    killLiveOnExit();
    const child = spawn(found.node, [...childArguments(), "--session", directory], {
      cwd: directory,
      env: childEnvironment(budgets),
      stdio: ["ignore", "ignore", "pipe", "ipc"],
    });
    live.set(child, directory);
    // A child that ends, or one that never started (its error may come with no close), leaves no directory behind.
    // Removed as every temporary folder Rerail made is (`removeScratch`): a removal that fails, in a listener no caller
    // waits on, leaves the folder to the next daemon's start or `rerail scrub` (`removeLeftoverChildFolders`) rather
    // than throw in this process.
    const { promise: removed, resolve } = Promise.withResolvers<void>();
    const ended = (): void => {
      if (!live.delete(child)) return;
      void removeScratch(directory).then(resolve);
    };
    child.once("close", ended);
    child.once("error", ended);
    return { child, directory, removed };
  } catch (error) {
    removeDirectory(directory);
    throw error;
  }
}
