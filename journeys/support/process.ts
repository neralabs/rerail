/**
 * Runs a program a journey step needs (npx, a coding agent's hook command, the installed launcher) and collects what it
 * prints. Always asynchronous: the candidate registry answers npm from this same process, so a synchronous spawn would
 * leave npm waiting on a registry that cannot answer until the spawn returns.
 */
import { spawn, spawnSync } from "node:child_process";

export interface ProgramResult {
  stdout: string;
  stderr: string;
  status: number;
}

/** A line the program wrote on stderr, and when it arrived (`Date.now()`). */
export interface TimedLine {
  text: string;
  at: number;
}

/** A watched run: what it printed, each stderr line with when it arrived, and whether the bound ended it. */
export interface WatchedRun extends ProgramResult {
  stderrLines: TimedLine[];
  /**
   * Whether the run was still going at `killAfterMs`, so it was ended with its whole process tree. A run that had exited
   * by then, its output held open by a process it started outside its group, is not killed: it settles at the bound
   * with its exit status, and that process is left alone.
   */
  killed: boolean;
  elapsedMs: number;
  /** When the run ended (`Date.now()`). */
  endedAt: number;
}

export interface WatchOptions {
  cwd: string;
  env: NodeJS.ProcessEnv;
  input?: string | undefined;
  shell?: boolean | undefined;
  /** Ends the run, and every process it started, once it has run this long. */
  killAfterMs?: number | undefined;
}

/** Ends `pid` and every process it started: its process group off Windows (it leads one), `taskkill /T` on Windows. */
function killTree(pid: number): void {
  if (process.platform === "win32") {
    spawnSync("taskkill", ["/T", "/F", "/PID", String(pid)], { stdio: "ignore" });
    return;
  }
  try {
    process.kill(-pid, "SIGKILL");
  } catch {
    // The group ended already.
  }
}

/**
 * Runs `file` and answers when it ends, or when `killAfterMs` passes and it is ended. Off Windows it leads a process group
 * of its own, so the bound ends what it started too (npm, a daemon it spawns and waits on); it also means Ctrl-C in the
 * terminal running the journeys does not reach it.
 */
export function watchProgram(file: string, args: readonly string[], options: WatchOptions): Promise<WatchedRun> {
  return new Promise((resolve, reject) => {
    const started = Date.now();
    const child = spawn(file, [...args], { cwd: options.cwd, env: options.env, shell: options.shell ?? false, stdio: ["pipe", "pipe", "pipe"], detached: process.platform !== "win32" });
    const stdout: Buffer[] = [];
    const stderr: Buffer[] = [];
    const stderrLines: TimedLine[] = [];
    let partial = "";
    let killed = false;
    /** The run's exit status once it has exited (its output may stay open longer); undefined while it runs. */
    let exited: { status: number | null } | undefined;
    const timer = options.killAfterMs === undefined ? undefined : setTimeout(() => {
      if (exited !== undefined) {
        // The group's leader is gone: signalling the group could reach another process given its id. Stop reading instead.
        child.stdout.destroy();
        child.stderr.destroy();
        finish(exited.status);
        return;
      }
      killed = true;
      if (child.pid !== undefined) killTree(child.pid);
    }, options.killAfterMs);
    child.stdout.on("data", (chunk: Buffer) => stdout.push(chunk));
    child.stderr.on("data", (chunk: Buffer) => {
      stderr.push(chunk);
      const at = Date.now();
      const lines = (partial + chunk.toString("utf8")).split("\n");
      partial = lines.pop() ?? "";
      for (const text of lines) stderrLines.push({ text, at });
    });
    let done = false;
    const finish = (status: number | null): void => {
      if (done) return;
      done = true;
      clearTimeout(timer);
      const endedAt = Date.now();
      if (partial !== "") stderrLines.push({ text: partial, at: endedAt });
      resolve({ stdout: Buffer.concat(stdout).toString("utf8"), stderr: Buffer.concat(stderr).toString("utf8"), status: status ?? 1, stderrLines, killed, elapsedMs: endedAt - started, endedAt });
    };
    child.on("error", (error) => {
      clearTimeout(timer);
      reject(error);
    });
    // A run ended at its bound answers once it exits: a process it started outside its group (a daemon) may hold its
    // output open for as long as it runs. Any other run answers once its output closes, so nothing it printed is lost.
    child.on("exit", (status) => {
      exited = { status };
      if (!killed) return;
      child.stdout.destroy();
      child.stderr.destroy();
      finish(status);
    });
    child.on("close", finish);
    child.stdin.on("error", () => undefined);
    child.stdin.end(options.input ?? "");
  });
}

/** Runs `file` as {@link watchProgram} does; one still running at `timeoutMs` is ended, and the run rejects with what it printed. */
export async function runProgram(
  file: string,
  args: readonly string[],
  options: { cwd: string; env: NodeJS.ProcessEnv; input?: string; timeoutMs: number; shell?: boolean },
): Promise<WatchedRun> {
  const run = await watchProgram(file, args, { cwd: options.cwd, env: options.env, input: options.input, shell: options.shell, killAfterMs: options.timeoutMs });
  if (run.killed) throw new Error(`${file} ${args.join(" ")} did not finish in ${options.timeoutMs / 1000} s; it printed:\n${run.stderr}`);
  return run;
}
