import { createConnection, type Socket } from "node:net";

/** Whether a failure to reach the daemon's socket was written in this process. */
let socketFailureWarned = false;

/** Writes the first failure to reach the daemon's socket to stderr, once per process. */
function warnSocketFailure(cause: unknown): void {
  if (socketFailureWarned) return;
  socketFailureWarned = true;
  const detail = cause instanceof Error ? cause.message : String(cause);
  process.stderr.write(`rerail: the daemon socket could not be reached, so Rerail could not tell whether the daemon is still running: ${detail}\n`);
}

/** Opens a connection to the daemon at `path`, or nothing when it cannot be opened. */
export function openDaemonSocket(path: string, open: (path: string) => Socket = (p) => createConnection(p)): Socket | undefined {
  try {
    return open(path);
  } catch (error) {
    warnSocketFailure(error);
    return undefined;
  }
}

/** Whether the daemon at `path` answers a connection at all. */
export function daemonAnswers(path: string, open: (path: string) => Socket = (p) => createConnection(p)): boolean {
  const socket = openDaemonSocket(path, open);
  if (socket === undefined) return false;
  socket.destroy();
  return true;
}
