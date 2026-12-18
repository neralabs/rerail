/**
 * The daemon's scan of a checkout's working tree when a session there ends (decision 0801, item 3): what changed since
 * the merge base with the default branch, whoever changed it, recorded as the working tree's state (origin `state`).
 * Changes no agent made reach the history this way, and only this way: an edit's checks judge agents' changes alone.
 *
 * A scan reads every rule over the changed files and can hold gigabytes, so one runs at a time, for the whole daemon,
 * in a child process at the lowest priority with a deadline. A checkout asked for again while its scan runs is scanned
 * once more after it; while it waits, asking again adds nothing. The daemon's stop kills the scan running.
 */
import { spawn } from "../../engine/child-process.js";
import { setPriority } from "node:os";
import { basename, dirname, join } from "node:path";
import { defaultBaseRef } from "../../engine/audit/merge-base.js";
import { ENTRY_POINTS, PACKAGE_ROOT } from "../../engine/package-root.js";
import { RERAIL_DATABASE_FILE } from "../../engine/storage/rerail-home.js";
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

/** The longest a scan may run before it is killed: a whole working tree took 3 to 4 minutes on this repository. */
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

  /** Asks for nothing more and kills the scan running, once it has ended. */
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

/**
 * The daemon's scans (`scanWithCli`), each reading the configuration of, and recording in, the Rerail home whose
 * database is `databasePath`, as the daemon's sessions do; none where the database is not a home's by its name.
 */
export function homeScans(databasePath: string): CheckoutScan {
  if (basename(databasePath) !== RERAIL_DATABASE_FILE) return async () => undefined;
  const home = dirname(databasePath);
  return (checkout, signal) => scanWithCli(home, checkout, signal);
}

/**
 * `rerail scan` in the Rerail home `home` of what changed in `checkout` since the merge base with its default branch,
 * recorded with origin `state`; nothing where it has no default branch, where nothing can be introduced.
 */
async function scanWithCli(home: string, checkout: string, signal: AbortSignal): Promise<void> {
  const base = defaultBaseRef(checkout);
  if (base === undefined) return;
  const args = [join(PACKAGE_ROOT, ENTRY_POINTS.cli), "--rerail-managed-child", "scan", "--repo", checkout, "--scope", "git-diff",
    "--base", base, "--history-origin", "state", "--no-send"];
  const child = spawn(nodeExecutable(), args, {
    stdio: ["ignore", "pipe", "pipe"], signal, timeout: SESSION_END_SCAN_DEADLINE_MS, env: { ...process.env, RERAIL_HOME: home },
  });
  // The text report's last lines say why a scan failed: its failures, then its summary.
  let said = "";
  const keep = (chunk: string): void => { said = (said + chunk).slice(-4_000); };
  child.stdout.setEncoding("utf8").on("data", keep);
  child.stderr.setEncoding("utf8").on("data", keep);
  // The lowest priority: the scan waits for the agents' own work.
  if (child.pid !== undefined) try { setPriority(child.pid, 19); } catch { /* It still runs, at the daemon's priority. */ }
  const { promise, resolve, reject } = Promise.withResolvers<void>();
  child.once("error", reject);
  child.once("close", (code, killed) => {
    if (code === 0) resolve();
    else reject(new Error(`rerail scan ended with ${killed ?? `exit ${String(code)}`}${said === "" ? "" : `: ${said.trim()}`}`));
  });
  await promise;
}
