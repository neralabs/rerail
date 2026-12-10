import { close, constants, fstat, open, readFile as readOpenFile, readSync } from "node:fs";
import { readFile } from "node:fs/promises";
import { setImmediate as yieldTurn, setTimeout as delay } from "node:timers/promises";
import { promisify } from "node:util";
import { TLS_READ_TIMEOUT_MS } from "./daemon-waits.js";

/** A TLS input: the path the person named, what it is called, and what it must hold. */
export interface TlsInput {
  readonly file: string;
  readonly kind: { readonly name: string; readonly holds: string };
}

export interface TlsReadBounds {
  /** How long both inputs may take, from the first open through the reads. */
  readonly waitMs: number;
  /** Opens `file` without waiting for a writer or a lease holder. */
  readonly open: (file: string) => Promise<number>;
  /** Logs `line` and ends this process when a system call outlives the deadline. */
  readonly end?: (line: string) => void;
}

const openFile = promisify(open);
const closeFd = promisify(close);
const fstatFd = promisify(fstat);
const readWholeFd = promisify(readOpenFile);
const openNonblocking = (file: string): Promise<number> => openFile(file, constants.O_RDONLY | constants.O_NONBLOCK);

/** Read both TLS inputs together. Unix paths may name FIFOs; Windows keeps its ordinary file reader. */
export async function readTlsPem(
  inputs: readonly [TlsInput, TlsInput],
  bounds: TlsReadBounds = { waitMs: TLS_READ_TIMEOUT_MS, open: openNonblocking },
): Promise<[string, string]> {
  if (process.platform === "win32") return await Promise.all([readFile(inputs[0].file, "utf8"), readFile(inputs[1].file, "utf8")]);
  const reads = new TlsReads(bounds);
  const both = [readInput(inputs[0], reads), readInput(inputs[1], reads)] as const;
  try {
    return await Promise.all(both);
  } catch (error) {
    reads.cancel(error);
    await Promise.allSettled(both);
    throw error;
  } finally {
    reads.stop();
  }
}

const WRITER_RUNS = "its writer has not finished";
const LEASE_HELD = "another program holds it (a lease or an oplock)";
const SYSTEM_READS = "the system has not finished reading it";
const LEASE_RETRY_MS = 100;
const PIPE_RETRY_MS = 25;

/** Tracks what each input is waiting for and which filesystem calls have not returned. */
class TlsReads {
  readonly open: (file: string) => Promise<number>;
  readonly #stop = new AbortController();
  readonly #waiting = new Map<TlsInput, string>();
  readonly #calls = new Map<symbol, string>();
  readonly #end: (line: string) => void;
  readonly #timer: NodeJS.Timeout;
  #failure = "";

  constructor({ waitMs, open: openInput, end = endDaemon }: TlsReadBounds) {
    this.open = openInput;
    this.#end = end;
    this.#timer = setTimeout(() => this.#expire(waitMs), waitMs);
  }

  get signal(): AbortSignal {
    return this.#stop.signal;
  }

  waits(input: TlsInput, why: string): void {
    this.#waiting.set(input, why);
  }

  done(input: TlsInput): void {
    this.#waiting.delete(input);
  }

  async call<T>(what: string, run: () => Promise<T>): Promise<T> {
    const id = Symbol(what);
    this.#calls.set(id, what);
    try {
      return await run();
    } finally {
      this.#calls.delete(id);
    }
  }

  cancel(error: unknown): void {
    this.#failure = `\n${error instanceof Error ? error.message : String(error)}`;
    this.#stop.abort(error);
  }

  stop(): void {
    clearTimeout(this.#timer);
  }

  #expire(waitMs: number): void {
    const seconds = waitMs / 1_000;
    const late = [...this.#waiting].map(([input, why]) => `The ${input.kind.name} ${input.file} did not arrive within ${seconds}s: ${why}`);
    this.#stop.abort(new Error(late.join("\n")));
    // An abort stops a pipe poll. A call still in a worker thread can keep Node from exiting.
    if (this.#calls.size === 0) return;
    this.#end(`rerail daemon (pid ${process.pid}): ${[...this.#calls.values()].join(" and ")} has not returned within ${seconds}s;`
      + ` this daemon ends itself to free the Rerail home.${this.#failure}`);
  }
}

async function readInput(input: TlsInput, reads: TlsReads): Promise<string> {
  reads.waits(input, SYSTEM_READS);
  try {
    const fd = await openUnleased(input, reads);
    return await readOpened(fd, input, reads);
  } finally {
    reads.done(input);
  }
}

/** An unsuccessful nonblocking open tells a Linux lease holder to let go; retry until it does or time runs out. */
async function openUnleased(input: TlsInput, reads: TlsReads): Promise<number> {
  for (;;) {
    reads.signal.throwIfAborted();
    try {
      return await reads.call(`opening ${input.file}`, () => reads.open(input.file));
    } catch (error) {
      if (!wouldWait(error)) throw error;
    }
    reads.waits(input, LEASE_HELD);
    await pause(LEASE_RETRY_MS, reads.signal);
  }
}

async function readOpened(fd: number, input: TlsInput, reads: TlsReads): Promise<string> {
  reads.waits(input, SYSTEM_READS);
  let text: string;
  try {
    const info = await reads.call(`inspecting ${input.file}`, () => fstatFd(fd));
    reads.signal.throwIfAborted();
    text = info.isFIFO() ? await pipeText(fd, input, reads) : await regularText(fd, input, reads, info.isFile());
  } catch (error) {
    // Keep the read's error if closing the descriptor fails as well.
    await closeInput(fd, input, reads).catch(() => undefined);
    throw error;
  }
  try {
    await closeInput(fd, input, reads);
  } catch (error) {
    throw new Error(`Could not close the ${input.kind.name} ${input.file}: ${error instanceof Error ? error.message : String(error)}`, { cause: error });
  }
  return text;
}

async function regularText(fd: number, input: TlsInput, reads: TlsReads, isFile: boolean): Promise<string> {
  // A folder's read fails without its path in the error. A device read can wait or never end.
  if (!isFile) throw new Error(`The ${input.kind.name} ${input.file} is not a regular file: it must be a file that holds ${input.kind.holds}`);
  return await reads.call(`reading ${input.file}`, () => readWholeFd(fd, "utf8"));
}

function closeInput(fd: number, input: TlsInput, reads: TlsReads): Promise<void> {
  return reads.call(`closing ${input.file}`, () => closeFd(fd));
}

async function pipeText(fd: number, input: TlsInput, reads: TlsReads): Promise<string> {
  const buffer = Buffer.allocUnsafe(64 * 1024);
  const first = pipeChunk(fd, buffer);
  if (first?.length === 0) {
    throw new Error(`The ${input.kind.name} ${input.file} is a pipe with no writer: it must be a file that holds ${input.kind.holds}, or a pipe whose writer is already running`);
  }
  reads.waits(input, WRITER_RUNS);
  return (await restOfPipe(fd, buffer, first, reads.signal)).toString("utf8");
}

/**
 * Read what the nonblocking FIFO holds now: undefined while the writer has sent nothing more, an empty buffer at the
 * end. No pipe read waits in a worker thread, so the deadline can stop the reads between two of them. It reads the
 * descriptor directly: a Socket can deliver bytes but miss EOF on macOS.
 */
function pipeChunk(fd: number, buffer: Buffer): Buffer | undefined {
  try {
    const bytesRead = readSync(fd, buffer, 0, buffer.length, null);
    return Buffer.from(buffer.subarray(0, bytesRead));
  } catch (error) {
    if (wouldWait(error)) return undefined;
    throw error;
  }
}

async function restOfPipe(fd: number, buffer: Buffer, chunk: Buffer | undefined, signal: AbortSignal): Promise<Buffer> {
  const chunks: Buffer[] = [];
  for (;;) {
    if (chunk === undefined) {
      await pause(PIPE_RETRY_MS, signal);
    } else {
      if (chunk.length === 0) return Buffer.concat(chunks);
      chunks.push(chunk);
      // Let the deadline run even when the writer keeps the pipe full.
      await yieldTurn();
    }
    signal.throwIfAborted();
    chunk = pipeChunk(fd, buffer);
  }
}

function wouldWait(error: unknown): boolean {
  return error instanceof Error && "code" in error && error.code === "EAGAIN";
}

async function pause(ms: number, signal: AbortSignal): Promise<void> {
  try {
    await delay(ms, undefined, { signal });
  } catch (error) {
    signal.throwIfAborted();
    throw error;
  }
}

function endDaemon(line: string): void {
  try {
    // The daemon log is a file, so stderr writes to it synchronously on Unix, through the usual scrubber.
    process.stderr.write(`${line}\n`);
  } finally {
    process.kill(process.pid, "SIGKILL");
  }
}
