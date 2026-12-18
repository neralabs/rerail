/**
 * The daemon's scan of a checkout's working tree when a session there ends (decision 0801, item 3): what changed since
 * the merge base with the default branch, whoever changed it, recorded as the working tree's state (origin `state`).
 * Changes no agent made reach the history this way, and only this way: an edit's checks judge agents' changes alone.
 *
 * A scan reads every rule over the changed files and can hold gigabytes, so one runs at a time, for the whole daemon,
 * in a child process at the lowest priority with a deadline. A checkout asked for again while its scan runs is scanned
 * once more after it; while it waits, asking again adds nothing. The daemon's stop ends the scan running, and waits
 * for it to exit.
 */
import { endProcessTree, spawn } from "../../engine/child-process.js";
import { setPriority } from "node:os";
import { dirname, isAbsolute, join } from "node:path";
import { ENTRY_POINTS, PACKAGE_ROOT } from "../../engine/package-root.js";
import { nodeExecutable } from "../daemon-control.js";

/** Scans `checkout`, ending early when `signal` aborts. */
export type CheckoutScan = (checkout: string, signal: AbortSignal) => Promise<void>;

/**
 * Whether the daemon scans nothing at sessions' ends: `RERAIL_SESSION_END_SCANS=off`, which the tests set, whose
 * daemons would otherwise record scans of their fixtures in their homes as their sessions end.
 */
export function sessionEndScansOff(environment: NodeJS.ProcessEnv = process.env): boolean {
  return environment.RERAIL_SESSION_END_SCANS === "off";
}

/** The longest a scan may run before it is killed: several times what a whole working tree took (decision 0801). */
export const SESSION_END_SCAN_DEADLINE_MS = 20 * 60_000;

export class SessionEndScans {
  readonly #scan: CheckoutScan;
  readonly #waiting: string[] = [];
  #running: { checkout: string; controller: AbortController; again: boolean; done: Promise<void> } | undefined;
  #stopped = false;

  constructor(scan: CheckoutScan) {
    this.#scan = scan;
  }

  /** Asks for a scan of `checkout`, the folder Rerail records the checkout at. */
  request(checkout: string): void {
    if (this.#stopped) return;
    if (this.#running?.checkout === checkout) this.#running.again = true;
    else if (!this.#waiting.includes(checkout)) this.#waiting.push(checkout);
    this.#next();
  }

  /** Asks for nothing more, ends the scan running, and resolves once it has exited. */
  async stop(): Promise<void> {
    this.#stopped = true;
    this.#waiting.length = 0;
    const running = this.#running;
    running?.controller.abort();
    await running?.done;
  }

  #next(): void {
    if (this.#running !== undefined || this.#stopped) return;
    const checkout = this.#waiting.shift();
    if (checkout === undefined) return;
    const controller = new AbortController();
    const running = { checkout, controller, again: false, done: Promise.resolve() };
    this.#running = running;
    running.done = this.#scan(checkout, controller.signal)
      .catch((error: unknown) => {
        if (!controller.signal.aborted) process.stderr.write(`rerail daemon: the scan of ${checkout} at a session's end failed: ${error instanceof Error ? error.message : String(error)}\n`);
      })
      .finally(() => {
        this.#running = undefined;
        if (running.again) this.request(checkout);
        this.#next();
      });
  }
}

/** What the daemon hands the child that scans a checkout at a session's end (`ENTRY_POINTS.sessionEndScan`). */
export interface SessionEndScanPayload {
  /** The folder Rerail records the checkout at. */
  readonly checkout: string;
  /** The daemon's database: the scan reads the configuration of its Rerail home, and records its findings there. */
  readonly databasePath: string;
}

/** `text`, the child's one argument, as the payload it holds; throws for any other text. */
export function sessionEndScanPayload(text: string): SessionEndScanPayload {
  const value: unknown = JSON.parse(text);
  if (typeof value !== "object" || value === null) throw new Error("the payload is not an object");
  const { checkout, databasePath } = value as Record<string, unknown>;
  if (typeof checkout !== "string" || !isAbsolute(checkout)) throw new Error("the payload's checkout is not an absolute path");
  if (typeof databasePath !== "string" || !isAbsolute(databasePath)) throw new Error("the payload's databasePath is not an absolute path");
  return { checkout, databasePath };
}

/**
 * The daemon's scans: each in a child (`entry`, `ENTRY_POINTS.sessionEndScan` but in tests) recording in the database
 * at `databasePath`.
 */
export function homeScans(databasePath: string, entry = join(PACKAGE_ROOT, ENTRY_POINTS.sessionEndScan)): CheckoutScan {
  return async (checkout, signal) => await scanInChild(entry, { checkout, databasePath }, signal);
}

/**
 * Runs `entry`, the child that scans `payload.checkout` (`cli/session-end-scan/`), and resolves once it exits 0; rejects with
 * what it said last otherwise. The child leads a process group of its own (on Windows, a tree taskkill ends), so an
 * abort or the deadline ends it with what it started ({@link endProcessTree}), and the promise settles only when it has exited: the daemon's stop goes on
 * to close its stores once no scan holds them.
 */
async function scanInChild(entry: string, payload: SessionEndScanPayload, signal: AbortSignal): Promise<void> {
  if (signal.aborted) return;
  const child = spawn(nodeExecutable(), [entry, JSON.stringify(payload)], {
    // On Windows `detached` would leave it without a console, so each Git run it starts would open a window; there
    // `endProcessTree` ends the tree with taskkill, no group needed.
    stdio: ["ignore", "pipe", "pipe"], detached: process.platform !== "win32", env: { ...process.env, RERAIL_HOME: dirname(payload.databasePath) },
  });
  // What the child says last tells why it failed.
  let said = "";
  const keep = (chunk: string): void => { said = (said + chunk).slice(-4_000); };
  child.stdout?.setEncoding("utf8").on("data", keep);
  child.stderr?.setEncoding("utf8").on("data", keep);
  // The lowest priority: the scan waits for the agents' own work.
  if (child.pid !== undefined) try { setPriority(child.pid, 19); } catch { /* It still runs, at the daemon's priority. */ }
  let ended: string | undefined;
  const end = (why: string): void => {
    ended ??= why;
    endProcessTree(child, { group: true });
  };
  const onAbort = (): void => end("stopped");
  signal.addEventListener("abort", onAbort, { once: true });
  const deadline = setTimeout(() => end(`killed past its deadline of ${SESSION_END_SCAN_DEADLINE_MS / 60_000} minutes`), SESSION_END_SCAN_DEADLINE_MS);
  deadline.unref();
  try {
    await new Promise<void>((resolve, reject) => {
      // A child that never started emits `error` and no `close`; one that started always closes.
      child.once("error", error => { if (child.pid === undefined) reject(error); });
      child.once("close", (code, killed) => {
        if (code === 0 && ended === undefined) resolve();
        else reject(new Error(`the scan ${ended ?? `ended with ${killed ?? `exit ${String(code)}`}`}${said.trim() === "" ? "" : `: ${said.trim()}`}`));
      });
    });
  } finally {
    clearTimeout(deadline);
    signal.removeEventListener("abort", onAbort);
  }
}
