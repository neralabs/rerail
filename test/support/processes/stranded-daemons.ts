/**
 * A detached daemon keeps its test worker as parent until that worker exits. Check only this worker's children
 * before then. Windows launches through the native binding and has no `ps`; it is not checked.
 */
import { execFileSync } from "node:child_process";
import { dirname } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";

function strandedDaemons(): Array<{ pid: number; home: string }> {
  if (process.platform === "win32") return [];
  const stranded: Array<{ pid: number; home: string }> = [];
  for (const line of execFileSync("ps", ["-A", "-o", "pid=,ppid=,command="], { encoding: "utf8", maxBuffer: Infinity }).split("\n")) {
    const match = /^\s*(\d+)\s+(\d+)\s+.*[\\/]dist[\\/]daemon\.js --state-file (.+?)(?: --|$)/u.exec(line);
    if (match !== null && Number(match[2]) === process.pid) stranded.push({ pid: Number(match[1]), home: dirname(match[3]!) });
  }
  return stranded;
}

/** Sends `signal` to `pid`; false when the process is already gone. */
function signalProcess(pid: number, signal: NodeJS.Signals | 0): boolean {
  try {
    process.kill(pid, signal);
    return true;
  } catch (error) {
    if (typeof error === "object" && error !== null && "code" in error && error.code === "ESRCH") return false;
    throw error;
  }
}

/**
 * Stops the process `ps` found rather than going through `stopDaemon(home)`: that signals whatever pid the home's
 * state file records, which a test may have pointed at another process, and a test file's `vi.mock` can replace it.
 */
async function stopProcess(pid: number): Promise<void> {
  if (!signalProcess(pid, "SIGTERM")) return;
  const deadline = Date.now() + 2_000;
  while (signalProcess(pid, 0) && Date.now() < deadline) await sleep(25);
  signalProcess(pid, "SIGKILL");
}

/** Stop and report any daemons this test file left running. */
export async function stopStrandedDaemons(): Promise<void> {
  const stranded = strandedDaemons();
  if (stranded.length === 0) return;
  for (const daemon of stranded) await stopProcess(daemon.pid);
  throw new Error(`Test file left ${stranded.length} Rerail daemon(s) running (stopped now): ${stranded.map(daemon => `pid ${daemon.pid} in ${daemon.home}`).join(", ")}`);
}
