import { createConnection, type Socket } from "node:net";
import { reportOnce } from "./report-once.js";

const warnSocketFailure = (error: unknown): void =>
  reportOnce("daemon-socket", "the daemon socket could not be reached, so Rerail could not tell whether the daemon is still running", error);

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
