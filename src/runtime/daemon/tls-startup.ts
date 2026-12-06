import { open, readFile, stat } from "node:fs/promises";

export const TLS_START_CHANNEL = "RERAIL_TLS_START_CHANNEL";
const WAITING = "rerail-tls-waiting";
const RECORDED = "rerail-tls-recorded";
const OPENED = "rerail-tls-opened";
const DEADLINE = "rerail-tls-deadline";

type Send = (message: string, done: (error: Error | null) => void) => unknown;

/** The private channel to the child this start launched, never a PID read from disk. */
export interface TlsStartupChild {
  readonly connected?: boolean;
  readonly channel?: { unref(): void } | null;
  on?(event: "message", listener: (message: unknown) => void): unknown;
  send?: Send;
}

export interface TlsStartupWait {
  notifyDeadline(): boolean;
  waiting(): boolean;
}

/** Acknowledge the wait before the child starts its FIFO opens, so an open can't start without us knowing about it. */
export function watchTlsStartup(child: TlsStartupChild): TlsStartupWait {
  let pending = false;
  const sent = (error: Error | null): void => { if (error !== null) pending = false; };
  child.on?.("message", message => {
    if (message === WAITING) {
      pending = true;
      child.send?.(RECORDED, sent);
    }
    if (message === OPENED) pending = false;
  });
  child.channel?.unref();
  return {
    notifyDeadline() {
      if (!pending || child.connected !== true || child.send === undefined) return false;
      child.send(DEADLINE, sent);
      return true;
    },
    waiting: () => pending,
  };
}

/** Read both inputs in parallel, opening a FIFO only once and marking its writer as present as soon as open returns. */
export async function readTlsPem(certFile: string, keyFile: string): Promise<[string, string]> {
  const send = tlsStartChannel();
  const paths: PemPaths = [certFile, keyFile];
  const pending = send === undefined ? [] : await fifoPaths(paths);
  if (send === undefined || pending.length === 0) return await readPair(paths, path => readFile(path, "utf8"));
  return await readWaitingPair(paths, new Set(pending), send);
}

function tlsStartChannel(): Send | undefined {
  if (process.platform === "win32" || process.env[TLS_START_CHANNEL] !== "1" || !process.connected) return undefined;
  return process.send?.bind(process);
}

type PemPaths = readonly [cert: string, key: string];
type PemIndex = 0 | 1;

async function fifoPaths(paths: PemPaths): Promise<PemIndex[]> {
  // On a failed stat, keep the normal read and its error message. Don't stat Windows named pipes.
  const fifo = (path: string): Promise<boolean> => stat(path).then(info => info.isFIFO(), () => false);
  const [cert, key] = await Promise.all(paths.map(fifo));
  const pending: PemIndex[] = [];
  if (cert) pending.push(0);
  if (key) pending.push(1);
  return pending;
}

function readPair(paths: PemPaths, read: (path: string, index: PemIndex) => Promise<string>): Promise<[string, string]> {
  return Promise.all([read(paths[0], 0), read(paths[1], 1)]);
}

async function readWaitingPair(paths: PemPaths, pending: Set<PemIndex>, send: Send): Promise<[string, string]> {
  const { promise: recorded, resolve } = Promise.withResolvers<void>();
  const { promise: deadline, reject } = Promise.withResolvers<never>();
  const message = (value: unknown): void => {
    if (value === RECORDED) resolve();
    if (value === DEADLINE && pending.size > 0) reject(writerTimeout([...pending].map(index => paths[index])));
  };
  const finishedOpen = (index: PemIndex): void => {
    pending.delete(index);
    if (pending.size === 0 && process.connected) send(OPENED, () => undefined);
  };
  process.on("message", message);
  process.once("disconnect", resolve);
  try {
    // If the CLI was interrupted, the channel closes and this daemon reads as before without a startup deadline.
    send(WAITING, error => { if (error !== null) resolve(); });
    const pem = recorded.then(() => readPair(paths, (path, index) => pending.has(index)
      ? readFifo(path, () => finishedOpen(index))
      : readFile(path, "utf8")));
    return await Promise.race([pem, deadline]);
  } finally {
    process.off("message", message);
    process.off("disconnect", resolve);
  }
}

async function readFifo(path: string, connected: () => void): Promise<string> {
  const handle = await open(path, "r").finally(connected);
  try {
    return await handle.readFile("utf8");
  } finally {
    await handle.close();
  }
}

/** The daemon entry logs startup errors and exits, releasing the home lock even while a FIFO open is blocked. */
function writerTimeout(paths: readonly string[]): Error {
  return new Error(`Timed out waiting for a writer to open ${paths.join(" and ")}. Start the writer, then run rerail daemon start again.`);
}
