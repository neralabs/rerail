/**
 * The `.rerail` runner's child process, started and bounded: the same Node that runs this process, on `rr-child.js`,
 * in a temporary directory of its own that holds the request, the answer and the run's outputs, removed when the
 * child ends however it ends. The child runs with a thread cap (`RERAIL_THREADS`); past its deadline, past its memory
 * budget, or when the caller aborts, it is killed. A child never outlives this process: they are killed as it exits,
 * and a child whose parent is gone ends itself (`rr-child.ts`). A checkout's resident session child
 * (`startSessionChild`, `rr-session.ts`) is started here too, and lives on from run to run.
 */
import type { ChildProcess } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { spawn, spawnSync } from "../child-process.js";
import { removeScratch } from "../file-replace.js";
import { ENTRY_POINTS, PACKAGE_ROOT } from "../package-root.js";
import { type RrBudgets, RUNNER_SETTINGS } from "./rr-budgets.js";
import type { RrChildRequest, RrChildResult, RrMemoryReport } from "./rr-messages.js";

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

/** A temporary directory for one child: its request written, an empty `out` for the run, its result's path. */
function prepare(requestOf: RrChildRequestOf): { directory: string; args: string[]; resultFile: string } {
  const directory = mkdtempSync(join(tmpdir(), "rerail-rr-"));
  try {
    mkdirSync(join(directory, "out"));
    const requestFile = join(directory, "request.json");
    const resultFile = join(directory, "result.json");
    writeFileSync(requestFile, JSON.stringify(requestOf(join(directory, "out"))));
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
  const deadline = setTimeout(() => watched.kill("deadline"), options.budgets.deadlineMs);
  const abort = (): void => watched.kill("aborted");
  options.signal?.addEventListener("abort", abort, { once: true });
  child.on("message", message => watched.report(message));
  child.stderr?.on("data", (chunk: Buffer) => watched.stderr(chunk));
  const { promise, resolve } = Promise.withResolvers<RrChildOutcome>();
  child.once("error", error => resolve({ status: "failed", message: `the .rerail child process did not start: ${error.message}` }));
  child.once("close", (code, signal) => resolve(watched.outcome(resultFile, code, signal)));
  return promise.finally(() => {
    clearTimeout(deadline);
    options.signal?.removeEventListener("abort", abort);
    live.delete(child);
  });
}

/** The child started on the request `requestOf` makes, and its outcome once it ends; its temporary directory is gone by then. */
export async function runChild(requestOf: RrChildRequestOf, options: RrChildOptions): Promise<RrChildOutcome> {
  if (options.signal?.aborted === true) return { status: "killed", reason: "aborted", wallMs: 0, peakRssBytes: 0 };
  const { directory, args, resultFile } = prepare(requestOf);
  try {
    killLiveOnExit();
    const child = spawn(process.execPath, args, {
      cwd: options.cwd,
      env: childEnvironment(options.budgets),
      stdio: ["ignore", "ignore", "pipe", "ipc"],
    });
    live.set(child, directory);
    return await watch(child, resultFile, options);
  } finally {
    removeDirectory(directory);
  }
}

/**
 * `runChild` for a caller that cannot wait for a promise: the child runs to its end while this process waits, so it
 * has its deadline and thread cap but no memory watch, and nothing can abort it.
 */
export function runChildSync(requestOf: RrChildRequestOf, options: Omit<RrChildOptions, "signal">): RrChildOutcome {
  const { directory, args, resultFile } = prepare(requestOf);
  try {
    const started = performance.now();
    const ran = spawnSync(process.execPath, args, {
      cwd: options.cwd,
      env: childEnvironment(options.budgets),
      stdio: ["ignore", "ignore", "pipe"],
      timeout: options.budgets.deadlineMs,
      killSignal: "SIGKILL",
    });
    const wallMs = Math.round(performance.now() - started);
    if (ran.error !== undefined && "code" in ran.error && ran.error.code === "ETIMEDOUT") return { status: "killed", reason: "deadline", wallMs, peakRssBytes: 0 };
    if (ran.error !== undefined) return { status: "failed", message: `the .rerail child process did not start: ${ran.error.message}` };
    const stderr = ran.stderr.toString("utf8").slice(-STDERR_TAIL).trim();
    return finished(resultFile, `exited (${ran.signal ?? `code ${ran.status}`})${stderr === "" ? "" : `: ${stderr}`}`, wallMs, 0);
  } finally {
    removeDirectory(directory);
  }
}

/**
 * A checkout's resident session child as started (`startSessionChild`): the process, the directory its session keeps
 * its store in, and the end of that directory's removal once the child has ended (it never fails).
 */
export interface StartedSessionChild {
  readonly child: ChildProcess;
  readonly directory: string;
  readonly removed: Promise<void>;
}

/**
 * A checkout's resident session child (`rr-child.ts --session`, decision 0727), started with the thread cap and store
 * setting of `budgets`, its session's store in a temporary directory of its own (each run's outputs too, below `out`,
 * a directory a rule set: `rr-session.ts`), which is also its working directory. Never the checkout's: each run names
 * the checkout it reads, and a process whose working directory is in a checkout keeps Windows from removing that
 * folder, so a checkout could not be deleted or replaced while a session works in it. Unlike a run's child it lives
 * on, answering runs over its IPC channel until it is killed; it is killed as this process exits, and its directory
 * removed once it has ended.
 */
export function startSessionChild(budgets: RrBudgets): StartedSessionChild {
  const directory = mkdtempSync(join(tmpdir(), "rerail-rr-session-"));
  try {
    killLiveOnExit();
    const child = spawn(process.execPath, [...childArguments(), "--session", directory], {
      cwd: directory,
      env: childEnvironment(budgets),
      stdio: ["ignore", "ignore", "pipe", "ipc"],
    });
    live.set(child, directory);
    // A child that ends, or one that never started (its error may come with no close), leaves no directory behind.
    // Removed as every temporary folder Rerail made is (`removeScratch`): a removal that fails, in a listener no caller
    // waits on, leaves the folder to the system's temp cleanup rather than throw in this process.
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
