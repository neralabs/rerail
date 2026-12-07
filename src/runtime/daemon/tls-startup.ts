import { constants } from "node:fs";
import { open, readFile, stat } from "node:fs/promises";

export const TLS_START_CHANNEL = "RERAIL_TLS_START_CHANNEL";
const RECORDED = "rerail-tls-recorded";
const OPENED = "rerail-tls-opened";
const DEADLINE = "rerail-tls-deadline";

type Done = (error: Error | null) => void;

/** The private channel to the child this start launched, never a PID read from disk. */
export interface TlsStartupChild {
  readonly channel?: { unref(): void } | null;
  on?(event: "message", listener: (notice: unknown) => void): unknown;
  send?(notice: unknown, done: Done): unknown;
  kill?(signal: "SIGKILL"): unknown;
}

/** The FIFOs a launched daemon said it opens, as its start sees them up to and at its deadline. */
export interface TlsStartupWait {
  /**
   * Called at the start's deadline. From then on a daemon that reaches its FIFOs is told the deadline has passed, and
   * one still waiting in a FIFO open is ended through its own handle: these are that open's paths, or none.
   */
  endAtDeadline(): readonly string[];
}

/**
 * Answers the child's notice that it is about to open FIFOs before it opens them, so this start always knows of an
 * open that may wait. A notice after the deadline is answered with the deadline, and the child opens nothing.
 */
export function watchTlsStartup(child: TlsStartupChild): TlsStartupWait {
  let waiting: readonly string[] = [];
  let late = false;
  child.on?.("message", notice => {
    const pipes = waitingPipes(notice);
    if (pipes !== undefined) {
      waiting = late ? [] : pipes;
      child.send?.(late ? DEADLINE : RECORDED, () => undefined);
    }
    if (notice === OPENED) waiting = [];
  });
  child.channel?.unref();
  return {
    endAtDeadline() {
      late = true;
      // SIGKILL, since Node joins its worker threads as it exits, and one still in a FIFO open never returns.
      if (waiting.length > 0) child.kill?.("SIGKILL");
      return waiting;
    },
  };
}

function waitingPipes(notice: unknown): readonly string[] | undefined {
  if (typeof notice !== "object" || notice === null || !("waiting" in notice)) return undefined;
  const { waiting } = notice;
  return Array.isArray(waiting) && waiting.every((pipe): pipe is string => typeof pipe === "string") ? waiting : undefined;
}

/** The daemon's side of the channel to the start that launched it: this process, or a test's stand-in. */
export interface TlsStartLauncher {
  readonly connected: boolean;
  send?: ((notice: unknown, done: Done) => unknown) | undefined;
  on(event: "message", listener: (notice: unknown) => void): unknown;
  on(event: "disconnect", listener: () => void): unknown;
  off(event: "message", listener: (notice: unknown) => void): unknown;
  off(event: "disconnect", listener: () => void): unknown;
}

/**
 * Reads both inputs in parallel, a FIFO opened only once its launcher has recorded that it waits, and tells the launcher
 * once every FIFO open has returned. A launcher whose deadline has passed, or that has gone, is no longer waiting: the
 * read then fails, naming the FIFOs, and opens none of them. Any other input is opened without waiting
 * ({@link readUnannounced}).
 */
export async function readTlsPem(certFile: string, keyFile: string, launcher = tlsStartLauncher()): Promise<[string, string]> {
  const paths: PemPaths = [certFile, keyFile];
  if (launcher === undefined) return await readPair(paths, path => readFile(path, "utf8"));
  const fifos = await fifoPaths(paths);
  if (fifos.length === 0) return await readPair(paths, readUnannounced);
  await launcherRecords(launcher, fifos.map(index => paths[index]));
  return await readOpening(paths, new Set(fifos), launcher);
}

function tlsStartLauncher(): TlsStartLauncher | undefined {
  // A process the start gave no channel has no send: it reads as before. One whose channel has closed has one.
  if (process.platform === "win32" || process.env[TLS_START_CHANNEL] !== "1" || process.send === undefined) return undefined;
  return process;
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

/** Resolves once the launcher records `pipes`; fails on its deadline, its channel closing, or a notice it cannot get. */
async function launcherRecords(launcher: TlsStartLauncher, pipes: readonly string[]): Promise<void> {
  const { promise, resolve, reject } = Promise.withResolvers<void>();
  const gone = (): void => reject(startGaveUp(pipes));
  const onNotice = (notice: unknown): void => {
    if (notice === RECORDED) resolve();
    if (notice === DEADLINE) gone();
  };
  launcher.on("message", onNotice);
  launcher.on("disconnect", gone);
  try {
    // Node calls back with an error, never sending, once the channel has closed.
    if (launcher.send === undefined) gone();
    else launcher.send({ waiting: pipes }, error => { if (error !== null) gone(); });
    await promise;
  } finally {
    launcher.off("message", onNotice);
    launcher.off("disconnect", gone);
  }
}

async function readOpening(paths: PemPaths, fifos: ReadonlySet<PemIndex>, launcher: TlsStartLauncher): Promise<[string, string]> {
  const opening = new Set(fifos);
  const opened = (index: PemIndex): void => {
    opening.delete(index);
    if (opening.size === 0 && launcher.connected) launcher.send?.(OPENED, () => undefined);
  };
  return await readPair(paths, (path, index) => fifos.has(index) ? readFifo(path, () => opened(index)) : readUnannounced(path));
}

/**
 * Reads an input the launcher was not told of. Its path may have become a FIFO since `fifoPaths` looked, and only the
 * opened file says what the read meets: the open never waits for a writer, and a FIFO found there is refused, since
 * no start would end a daemon waiting in it.
 */
async function readUnannounced(path: string): Promise<string> {
  // O_NONBLOCK returns a FIFO's open at once and leaves a regular file's read as it is.
  const handle = await open(path, constants.O_RDONLY | constants.O_NONBLOCK);
  try {
    if ((await handle.stat()).isFIFO()) throw new Error(`${path} became a named pipe while this daemon read it. Run rerail daemon start again.`);
    return await handle.readFile("utf8");
  } finally {
    await handle.close();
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

/** The daemon entry logs this startup error and exits, releasing the home lock. */
function startGaveUp(pipes: readonly string[]): Error {
  return new Error(`The start that launched this daemon stopped waiting before it opened ${pipes.join(" and ")}. Start the writer, then run rerail daemon start again.`);
}
