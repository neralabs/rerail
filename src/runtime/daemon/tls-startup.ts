import { close, constants, fstat, open, read, readFile as readOpenFile } from "node:fs";
import { readFile } from "node:fs/promises";
import { Socket } from "node:net";
import { addAbortSignal } from "node:stream";
import { setTimeout as delay } from "node:timers/promises";
import { promisify } from "node:util";
import { START_TIMEOUT_MS } from "./daemon-waits.js";

export const TLS_START_CHANNEL = "RERAIL_TLS_START_CHANNEL";

/** What a daemon tells the start that launched it of its TLS reads: under way until `until` (epoch ms), or settled. */
export type TlsStartupNotice = { readonly tls: "reading"; readonly until: number } | { readonly tls: "settled" };

/** The notice a daemon sends as its TLS reads begin: they settle, or the daemon refuses them and exits, by `until`. */
export function tlsReadingNotice(until: number): TlsStartupNotice {
  return { tls: "reading", until };
}

export const TLS_SETTLED_NOTICE: TlsStartupNotice = { tls: "settled" };

/** An optional channel to the child this start launched, never a PID read from disk. */
export interface TlsStartupChild {
  readonly channel?: { unref(): void } | null;
  on?(event: "message", listener: (notice: unknown) => void): unknown;
}

/**
 * The deadline (epoch ms) by which the child said its TLS reads settle or it exits: undefined before it said so and once
 * it said they settled. Only the daemon enforces it; a start waits for it.
 */
export function watchTlsStartup(child: TlsStartupChild): () => number | undefined {
  let until: number | undefined;
  child.on?.("message", notice => {
    if (typeof notice !== "object" || notice === null || !("tls" in notice)) return;
    if (notice.tls === "settled") until = undefined;
    if (notice.tls === "reading" && "until" in notice && typeof notice.until === "number" && Number.isFinite(notice.until)) {
      until = notice.until;
    }
  });
  child.channel?.unref();
  return () => until;
}

export type TlsStartupReporter = (notice: TlsStartupNotice) => void;

/** Take the launch marker before reading the inputs or spawning children. The channel never gates a read. */
export function takeTlsStartupReporter(): TlsStartupReporter | undefined {
  const requested = process.env[TLS_START_CHANNEL];
  delete process.env[TLS_START_CHANNEL];
  if (requested !== "1" || process.send === undefined) return undefined;
  return notice => {
    if (process.connected) process.send?.(notice, () => undefined);
  };
}

/** A TLS input: the path a person named, and what it is called and must hold, as its refusal says. */
export interface TlsInput {
  readonly file: string;
  readonly kind: { readonly name: string; readonly holds: string };
}

/** How the daemon's TLS reads are bounded. The daemon's own (`DAEMON_READS`) unless a test passes others. */
export interface TlsReadBounds {
  /** How long both inputs may take, from the first open to the last byte. */
  readonly waitMs: number;
  /** Opens `file` to read it without waiting: a FIFO with no writer opens at once, a leased file fails with EAGAIN. */
  readonly open: (file: string) => Promise<number>;
  /** Logs `line` and ends this process, for a system call that outlived the deadline: Node's exit would wait for it. */
  readonly end?: (line: string) => void;
}

const openFile = promisify(open);
const closeFd = promisify(close);
const fstatFd = promisify(fstat);
const readFd = promisify(read);
const readWholeFd = promisify(readOpenFile);
const DAEMON_READS: TlsReadBounds = {
  waitMs: START_TIMEOUT_MS,
  open: file => openFile(file, constants.O_RDONLY | constants.O_NONBLOCK),
};

/**
 * Both PEM files, read together. On Unix each is opened without waiting and read under one deadline that covers both
 * opens and both reads: a regular file is read whole, a pipe with no writer is refused at once, and a pipe whose writer
 * is running is read to its end or refused by name at the deadline. Windows reads as before: it has no FIFO a path names.
 */
export async function readTlsPem(inputs: readonly [TlsInput, TlsInput], report?: TlsStartupReporter, bounds = DAEMON_READS): Promise<[string, string]> {
  if (process.platform === "win32") return await Promise.all([readFile(inputs[0].file, "utf8"), readFile(inputs[1].file, "utf8")]);
  const reads = new TlsReads(bounds);
  report?.(tlsReadingNotice(reads.until));
  const both = [readInput(inputs[0], reads), readInput(inputs[1], reads)] as const;
  try {
    const pems = await Promise.all(both);
    // Only reads that succeeded settle: on a refusal the start waits for this process's exit, which comes after.
    report?.(TLS_SETTLED_NOTICE);
    return pems;
  } catch (error) {
    // No start is left to finish: stop the other pipe now, and let process.exit come only once no read is in a worker.
    reads.cancel(error);
    await Promise.allSettled(both);
    throw error;
  } finally {
    reads.stop();
  }
}

/** Why an input is still being read at the deadline, as its refusal says. */
const WRITER_RUNS = "its writer has not finished";
const LEASE_HELD = "another program holds it (a lease or an oplock)";
const SYSTEM_READS = "the system has not finished reading it";
/** How often an open that a lease holder refused (EAGAIN) is tried again: the failed open told the holder to let go. */
const LEASE_RETRY_MS = 100;

/** The deadline of one start's TLS reads: what each input still waits on, and each system call not yet returned. */
class TlsReads {
  readonly until: number;
  readonly open: (file: string) => Promise<number>;
  readonly #stop = new AbortController();
  readonly #waiting = new Map<TlsInput, string>();
  readonly #calls = new Map<symbol, string>();
  readonly #end: (line: string) => void;
  readonly #timer: NodeJS.Timeout;
  #failure = "";

  constructor({ waitMs, open: openInput, end = endDaemon }: TlsReadBounds) {
    this.until = Date.now() + waitMs;
    this.open = openInput;
    this.#end = end;
    this.#timer = setTimeout(() => this.#expire(waitMs), waitMs);
  }

  get signal(): AbortSignal {
    return this.#stop.signal;
  }

  /** Records what `input` waits on now, for the deadline's refusal. */
  waits(input: TlsInput, why: string): void {
    this.#waiting.set(input, why);
  }

  done(input: TlsInput): void {
    this.#waiting.delete(input);
  }

  /** Runs one system call, remembered as `what` until it returns, so the deadline can name one that has not. */
  async call<T>(what: string, run: () => Promise<T>): Promise<T> {
    const id = Symbol(what);
    this.#calls.set(id, what);
    try {
      return await run();
    } finally {
      this.#calls.delete(id);
    }
  }

  /** Waits before `input`'s next open; rejects with the deadline's refusal once it has passed. */
  async pause(input: TlsInput): Promise<void> {
    this.waits(input, LEASE_HELD);
    await delay(LEASE_RETRY_MS, undefined, { signal: this.signal }).catch(() => this.signal.throwIfAborted());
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
    // Only a call in a worker thread can still be pending: a pipe read stops with the abort, and Node's exit would wait.
    if (this.#calls.size === 0) return;
    this.#end(`rerail daemon (pid ${process.pid}): ${[...this.#calls.values()].join(" and ")} has not returned within ${seconds}s;`
      + ` this daemon ends itself to free the Rerail home.${this.#failure}`);
  }
}

/** What `input` holds, opened without waiting and read as its type allows (`readTlsPem`). */
async function readInput(input: TlsInput, reads: TlsReads): Promise<string> {
  reads.waits(input, SYSTEM_READS);
  try {
    const fd = await openUnleased(input, reads);
    return await readOpened(fd, input, reads);
  } finally {
    reads.done(input);
  }
}

/** Opens `input` without waiting, again while another program's lease refuses it, until the deadline. */
async function openUnleased(input: TlsInput, reads: TlsReads): Promise<number> {
  for (;;) {
    try {
      return await reads.call(`opening ${input.file}`, () => reads.open(input.file));
    } catch (error) {
      if (!wouldWait(error)) throw error;
    }
    await reads.pause(input);
  }
}

/** What `fd`, opened for `input`, holds: a regular file read whole, a pipe as `readPipe` reads it, nothing else. */
async function readOpened(fd: number, input: TlsInput, reads: TlsReads): Promise<string> {
  reads.waits(input, SYSTEM_READS);
  const info = await reads.call(`inspecting ${input.file}`, () => fstatFd(fd))
    .catch((error: unknown) => closeAfterFailure(fd, input, reads, error));
  if (info.isFIFO()) return await readPipe(fd, input, reads);
  let text: string;
  try {
    // A folder or a device: a folder's read fails with no path in its error, and a device can wait or never end.
    if (!info.isFile()) throw new Error(`The ${input.kind.name} ${input.file} is not a regular file: it must be a file that holds ${input.kind.holds}`);
    text = await reads.call(`reading ${input.file}`, () => readWholeFd(fd, "utf8"));
  } catch (error) {
    return await closeAfterFailure(fd, input, reads, error);
  }
  try {
    await closeInput(fd, input, reads);
  } catch (error) {
    throw new Error(`Could not close the ${input.kind.name} ${input.file}: ${error instanceof Error ? error.message : String(error)}`, { cause: error });
  }
  return text;
}

function closeInput(fd: number, input: TlsInput, reads: TlsReads): Promise<void> {
  return reads.call(`closing ${input.file}`, () => closeFd(fd));
}

/** Lets the input's failure, not a failed close, explain why the read failed. */
async function closeAfterFailure(fd: number, input: TlsInput, reads: TlsReads, error: unknown): Promise<never> {
  await closeInput(fd, input, reads).catch(() => undefined);
  throw error;
}

/**
 * A pipe's whole text, which `fd` (opened without waiting) reads. A read on such a pipe returns at once: nothing when no
 * program has it open to write, which is refused, else what is there or EAGAIN. The rest arrives through a socket, which
 * waits on the system's poll rather than in a worker thread, so the deadline stops it and closes the pipe.
 */
async function readPipe(fd: number, input: TlsInput, reads: TlsReads): Promise<string> {
  const first = await firstChunk(fd, input, reads).catch((error: unknown) => closeAfterFailure(fd, input, reads, error));
  if (first?.length === 0) {
    const error = new Error(`The ${input.kind.name} ${input.file} is a pipe with no writer: it must be a file that holds ${input.kind.holds}, or a pipe whose writer is already running`);
    return await closeAfterFailure(fd, input, reads, error);
  }
  reads.waits(input, WRITER_RUNS);
  return (await restOfPipe(fd, first ?? Buffer.alloc(0), input, reads)).toString("utf8");
}

/** What a pipe holds now: empty once no program has it open to write, undefined while its writer has sent nothing yet. */
async function firstChunk(fd: number, input: TlsInput, reads: TlsReads): Promise<Buffer | undefined> {
  const buffer = Buffer.alloc(64 * 1024);
  try {
    const { bytesRead } = await reads.call(`reading ${input.file}`, () => readFd(fd, buffer, 0, buffer.length, null));
    return buffer.subarray(0, bytesRead);
  } catch (error) {
    if (wouldWait(error)) return undefined;
    throw error;
  }
}

/** Whether `error` is the system's EAGAIN: the call would have had to wait, and returned instead. */
function wouldWait(error: unknown): boolean {
  return error instanceof Error && "code" in error && error.code === "EAGAIN";
}

/** Takes ownership of `fd`; if the socket cannot take it, closes the fd before reporting the error. */
async function pipeSocket(fd: number, input: TlsInput, reads: TlsReads): Promise<Socket> {
  try {
    return new Socket({ fd, readable: true, writable: false });
  } catch (error) {
    return await closeAfterFailure(fd, input, reads, error);
  }
}

/** `first`, then the rest of the pipe `fd` until its writer closes it; the socket owns and closes `fd`. */
async function restOfPipe(fd: number, first: Buffer, input: TlsInput, reads: TlsReads): Promise<Buffer> {
  const { signal } = reads;
  const socket = addAbortSignal(signal, await pipeSocket(fd, input, reads));
  const chunks = [first];
  try {
    for await (const chunk of socket) {
      if (Buffer.isBuffer(chunk)) chunks.push(chunk);
    }
  } catch (error) {
    // The deadline's refusal, or the other input's failure, in place of the stream's own AbortError.
    signal.throwIfAborted();
    throw error;
  }
  return Buffer.concat(chunks);
}

function endDaemon(line: string): void {
  try {
    // The daemon log is a file, so stderr writes to it synchronously on Unix, through the usual scrubber.
    process.stderr.write(`${line}\n`);
  } finally {
    process.kill(process.pid, "SIGKILL");
  }
}
