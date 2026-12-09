import { execFile } from "node:child_process";
import { closeSync, constants, open as openCallback } from "node:fs";
import { mkdir, mkdtemp, open, writeFile, type FileHandle } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath } from "node:url";
import { promisify } from "node:util";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { removeFolder } from "../../support/platform/remove-folder.js";
import { START_TIMEOUT_MS } from "../../../src/runtime/daemon/daemon-waits.js";
import { readTlsPem, TLS_SETTLED_NOTICE, tlsReadingNotice, watchTlsStartup, type TlsInput, type TlsReadBounds } from "../../../src/runtime/daemon/tls-startup.js";

const faults = vi.hoisted(() => ({ close: -1, socket: -1 }));

vi.mock("node:fs", async importOriginal => {
  const actual = await importOriginal<typeof import("node:fs")>();
  return { ...actual, close(fd: number, callback: (error: NodeJS.ErrnoException | null) => void) {
    actual.close(fd, error => callback(error ?? (fd === faults.close ? new Error("close failed") : null)));
  } };
});

vi.mock("node:net", async importOriginal => {
  const actual = await importOriginal<typeof import("node:net")>();
  class Socket extends actual.Socket {
    constructor(options?: ConstructorParameters<typeof actual.Socket>[0]) {
      if (options?.fd === faults.socket) throw new Error("Socket failed");
      super(options);
    }
  }
  return { ...actual, Socket };
});

type PromiseTimers = typeof import("node:timers/promises");
const leaseClock = vi.hoisted(() => ({ active: false }));

/** Put the retry delay on the same clock as the reader's deadline. */
function leaseDelay(ms?: number, value?: unknown, options?: Parameters<PromiseTimers["setTimeout"]>[2]): Promise<unknown> {
  const signal = options?.signal;
  return new Promise((resolve, reject) => {
    if (signal?.aborted) { reject(signal.reason); return; }
    const abort = () => { clearTimeout(timer); reject(signal?.reason); };
    const timer = setTimeout(() => {
      signal?.removeEventListener("abort", abort);
      resolve(value);
    }, ms);
    signal?.addEventListener("abort", abort, { once: true });
  });
}

vi.mock("node:timers/promises", async importOriginal => {
  const actual = await importOriginal<PromiseTimers>();
  return { ...actual, setTimeout: (...args: Parameters<PromiseTimers["setTimeout"]>) =>
    (leaseClock.active ? leaseDelay : actual.setTimeout)(...args) };
});

const openFile = promisify(openCallback);
const LEASE_READER = fileURLToPath(new URL("./support/tls-startup-process.ts", import.meta.url));
/** The lease reader's deadline, which what it prints states ("1s", "1 second"). */
const LEASE_WAIT_MS = 1_000;
const LEASE_BUDGET = /\b1\s*s(?:ec(?:ond)?s?)?\b/iu;
/** Why the certificate never opened, as its refusal says it. */
const LEASED = /\b(?:lease|another program)\b/iu;
/** A test guard far past that deadline and the process's own start; a reader that never ends is killed here and fails. */
const LEASE_GUARD_MS = 20_000;
const CERTIFICATE = { name: "TLS certificate", holds: "a PEM X.509 certificate" };
const PRIVATE_KEY = { name: "TLS private key", holds: "a PEM private key" };

/** The daemon's own open, with a deadline of `waitMs` and an end that only records its line. */
function bounds(waitMs: number, open: TlsReadBounds["open"] = file => openFile(file, constants.O_RDONLY | constants.O_NONBLOCK)) {
  return { waitMs, open, end: vi.fn<(line: string) => void>() };
}

/**
 * The start that launched the daemon, as it reads the daemon's notices: `deadline()` is what it waits for, a time while
 * the reads are under way and undefined once they settled, however many notices said so.
 */
function launchingStart() {
  const listeners: ((notice: unknown) => void)[] = [];
  const deadline = watchTlsStartup({ on: (_event, listener) => listeners.push(listener) });
  const report = (notice: unknown): void => {
    for (const listener of listeners) listener(notice);
  };
  return { report, deadline };
}

it("keeps the advertised TLS deadline through unrelated or invalid child messages", () => {
  const start = launchingStart();
  start.report(tlsReadingNotice(15_000));
  for (const notice of [{ status: "starting" }, { status: "starting", until: 2 }, tlsReadingNotice(Infinity)]) {
    start.report(notice);
    expect(start.deadline()).toBe(15_000);
  }
  start.report(TLS_SETTLED_NOTICE);
  expect(start.deadline()).toBeUndefined();
});

/** That `failure` is an error whose message holds each of `facts`. */
function expectFacts(failure: unknown, facts: readonly string[]): void {
  expect(failure).toBeInstanceOf(Error);
  for (const fact of facts) expect(failure).toMatchObject({ message: expect.stringContaining(fact) });
}

/** What a read gave within `ms`: its text, its error, or "still reading". */
async function within(ms: number, read: Promise<[string, string]>): Promise<unknown> {
  return await Promise.race([read.catch((error: unknown) => error), delay(ms, "still reading")]);
}

describe.skipIf(process.platform === "win32")("the daemon's TLS reads on macOS and Linux", () => {
  let root: string;
  let cert: TlsInput;
  let key: TlsInput;
  let pipe: string;
  // A writer the test holds on `pipe`: opened for reading and writing, which never waits for the other end.
  let writer: FileHandle | undefined;

  beforeEach(async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-tls-reads-"));
    cert = { file: join(root, "cert.pem"), kind: CERTIFICATE };
    key = { file: join(root, "key.pem"), kind: PRIVATE_KEY };
    pipe = join(root, "input.fifo");
    await writeFile(cert.file, "certificate text");
    await writeFile(key.file, "key text", { mode: 0o600 });
    await promisify(execFile)("mkfifo", ["-m", "0600", pipe]);
  });

  afterEach(async () => {
    leaseClock.active = false;
    faults.close = -1;
    faults.socket = -1;
    vi.useRealTimers();
    await writer?.close();
    writer = undefined;
    await removeFolder(root);
  });

  // A refusal says no more to the start: the daemon's exit, which follows it, is what the start waits for.
  it("refuses a pipe with no writer at once, by name, and never says its reads settled", async () => {
    const limits = bounds(60_000);
    const start = launchingStart();
    const began = Date.now();
    const failure = await within(2_000, readTlsPem([{ file: pipe, kind: CERTIFICATE }, key], start.report, limits));
    expectFacts(failure, [`TLS certificate ${pipe}`, "pipe with no writer"]);
    // The start keeps waiting, up to the deadline the reads gave, for the exit that follows the refusal.
    const deadline = start.deadline();
    expect(deadline).toEqual(expect.any(Number));
    expect(deadline).toBeGreaterThanOrEqual(began + limits.waitMs);
    expect(deadline).toBeLessThanOrEqual(Date.now() + limits.waitMs);
    expect(limits.end).not.toHaveBeenCalled();
  });

  it("names the writerless input even if closing it reports an error", async () => {
    const limits = bounds(60_000, async file => {
      const fd = await openFile(file, constants.O_RDONLY | constants.O_NONBLOCK);
      if (file === pipe) faults.close = fd;
      return fd;
    });
    const failure = await within(2_000, readTlsPem([{ file: pipe, kind: CERTIFICATE }, key], undefined, limits));
    expectFacts(failure, [`TLS certificate ${pipe}`, "pipe with no writer"]);
  });

  it("closes the FIFO reader if constructing its socket throws", async () => {
    await using anchor = await open(pipe, constants.O_RDONLY | constants.O_NONBLOCK);
    await using feed = await open(pipe, constants.O_WRONLY);
    const limits = bounds(60_000, async file => {
      const fd = await openFile(file, constants.O_RDONLY | constants.O_NONBLOCK);
      if (file === pipe) {
        faults.socket = fd;
        await anchor.close();
      }
      return fd;
    });
    const failure = await within(2_000, readTlsPem([{ file: pipe, kind: CERTIFICATE }, key], undefined, limits));
    expectFacts(failure, ["Socket failed"]);
    const nextWriter = await anotherWriter();
    if (nextWriter === "reader still open") closeSync(faults.socket);
    expect(nextWriter).toMatchObject({ code: "ENXIO" });
  });

  // A successful blocking write of this size needs the reader to drain more than the initial read and the FIFO buffer.
  const pipeBody = "x".repeat(2 * 1024 * 1024);
  const certBody = `${pipeBody} certificate`;

  function readingPipe(anchor: FileHandle, waitMs: number) {
    const opened = Promise.withResolvers<void>();
    const limits = bounds(waitMs, async file => {
      const fd = await openFile(file, constants.O_RDONLY | constants.O_NONBLOCK);
      if (file === pipe) {
        await anchor.close();
        opened.resolve();
      }
      return fd;
    });
    return { limits, opened: opened.promise };
  }

  async function timedKeyRead(anchor: FileHandle, feed: FileHandle) {
    // Feed the certificate through a second FIFO so its reader can prove progress without closing its descriptor.
    const certPipe = join(root, "certificate.fifo");
    await promisify(execFile)("mkfifo", ["-m", "0600", certPipe]);
    await using certAnchor = await open(certPipe, constants.O_RDONLY | constants.O_NONBLOCK);
    await using certFeed = await open(certPipe, constants.O_WRONLY);
    const { limits: keyLimits, opened } = readingPipe(anchor, START_TIMEOUT_MS);
    const certOpened = Promise.withResolvers<void>();
    const limits = { ...keyLimits, async open(file: string) {
      const fd = await keyLimits.open(file);
      if (file === certPipe) {
        await certAnchor.close();
        certOpened.resolve();
      }
      return fd;
    } };
    vi.useFakeTimers({ toFake: ["Date", "setTimeout", "clearTimeout"] });
    const expectedUntil = Date.now() + START_TIMEOUT_MS;
    const start = launchingStart();
    const read = readTlsPem([{ ...cert, file: certPipe }, { file: pipe, kind: PRIVATE_KEY }], start.report, limits);
    const certSent = certOpened.promise.then(() => certFeed.writeFile(certBody)).then(() => certFeed.close());
    const keySent = opened.then(() => feed.writeFile(pipeBody));
    await Promise.race([Promise.all([certSent, keySent]), read]);
    expect(start.deadline()).toBe(expectedUntil);
    return { limits, read, until: expectedUntil };
  }

  async function anotherWriter(): Promise<unknown> {
    return await open(pipe, constants.O_WRONLY | constants.O_NONBLOCK).then(async fd => {
      await fd.close();
      return "reader still open";
    }, (error: unknown) => error);
  }

  it("reads a writer that finishes one tick before the advertised deadline", async () => {
    await using anchor = await open(pipe, constants.O_RDONLY | constants.O_NONBLOCK);
    await using feed = await open(pipe, constants.O_WRONLY);
    const { read, until } = await timedKeyRead(anchor, feed);
    await vi.advanceTimersByTimeAsync(until - Date.now() - 1);
    expect(await anotherWriter()).toBe("reader still open");
    const suffix = "last key bytes";
    await feed.writeFile(suffix);
    await feed.close();
    const received = await within(2_000, read);
    expect(Array.isArray(received) && received[0] === certBody && received[1] === pipeBody + suffix).toBe(true);
  });

  it("refuses a stalled writer at the advertised deadline, names the input, and closes its FIFO reader", async () => {
    await using anchor = await open(pipe, constants.O_RDONLY | constants.O_NONBLOCK);
    await using feed = await open(pipe, constants.O_WRONLY);
    const { limits, read, until } = await timedKeyRead(anchor, feed);
    await vi.advanceTimersByTimeAsync(until - Date.now() - 1);
    expect(await anotherWriter()).toBe("reader still open");
    await vi.advanceTimersByTimeAsync(1);
    vi.useRealTimers();
    expectFacts(await within(2_000, read), [`TLS private key ${pipe}`, "writer has not finished"]);
    expect(limits.end).not.toHaveBeenCalled();
    await vi.waitFor(async () => expect(await anotherWriter()).toMatchObject({ code: "ENXIO" }));
  });

  it("returns the FIFO suffix beyond the first read and says its reads settled", async () => {
    await using anchor = await open(pipe, constants.O_RDONLY | constants.O_NONBLOCK);
    await using feed = await open(pipe, constants.O_WRONLY);
    const { limits, opened } = readingPipe(anchor, 60_000);
    const contents = `${pipeBody}\nlast certificate bytes`;
    const start = launchingStart();
    const read = readTlsPem([{ file: pipe, kind: CERTIFICATE }, key], start.report, limits);
    let waitedFor: number | undefined;
    try {
      await Promise.race([opened, read]);
      waitedFor = start.deadline();
      await feed.writeFile(contents);
    } finally {
      await feed.close();
    }
    const [certificate, privateKey] = await read;
    expect(certificate.endsWith("\nlast certificate bytes")).toBe(true);
    expect(certificate === contents).toBe(true);
    expect(privateKey).toBe("key text");
    // The start waited on a deadline while the pipe was read, and waits on none once the reads settled.
    expect(waitedFor).toEqual(expect.any(Number));
    expect(start.deadline()).toBeUndefined();
  });

  it("refuses at once, with the other input's error, while a pipe's writer stays silent", async () => {
    writer = await open(pipe, constants.O_RDWR);
    const missing = join(root, "missing.pem");
    const limits = bounds(60_000);
    const failure = await within(2_000, readTlsPem([{ file: missing, kind: CERTIFICATE }, { file: pipe, kind: PRIVATE_KEY }], undefined, limits));
    expect(failure).toMatchObject({ code: "ENOENT", message: expect.stringContaining(missing) });
    expect(limits.end).not.toHaveBeenCalled();
  });

  it("refuses an input that is no regular file or pipe, by name", async () => {
    const folder = join(root, "folder.pem");
    await mkdir(folder);
    const failure = await within(2_000, readTlsPem([cert, { file: folder, kind: PRIVATE_KEY }], undefined, bounds(60_000)));
    expectFacts(failure, [`TLS private key ${folder}`, "not a regular file"]);
  });

  it("opens again a file another program's lease held, and reads it once the lease is gone", async () => {
    leaseClock.active = true;
    vi.useFakeTimers({ toFake: ["Date", "setTimeout", "clearTimeout"] });
    vi.setTimerTickMode("nextTimerAsync");
    let refusals = 2;
    const limits = bounds(15_000, async file => {
      if (file === cert.file) {
        if (refusals-- > 0) throw Object.assign(new Error("EAGAIN: resource temporarily unavailable"), { code: "EAGAIN" });
        // The lease is gone. Let the real filesystem finish without racing the fake clock.
        vi.setTimerTickMode("manual");
      }
      return await openFile(file, constants.O_RDONLY | constants.O_NONBLOCK);
    });
    const result = await readTlsPem([cert, key], undefined, limits).catch((error: unknown) => error);
    expect(result).toEqual(["certificate text", "key text"]);
  });

  /** The lease reader of support/tls-startup-process.ts in its own process, ended only by the daemon's own end or the guard. */
  async function leasedRead(keyFile: string, keyOpen: "file" | "held"): Promise<unknown> {
    const args = ["--import", "tsx", LEASE_READER, cert.file, keyFile, String(LEASE_WAIT_MS), keyOpen];
    return await promisify(execFile)(process.execPath, args, { timeout: LEASE_GUARD_MS, killSignal: "SIGKILL" })
      .then(() => "read", (error: unknown) => error);
  }

  /** That the lease reader's process printed each of `facts` on its stderr. */
  function expectPrinted(failure: unknown, facts: readonly (string | RegExp)[]): void {
    for (const fact of facts) {
      expect(failure).toMatchObject({ stderr: typeof fact === "string" ? expect.stringContaining(fact) : expect.stringMatching(fact) });
    }
  }

  it("refuses a file another program's lease holds past the deadline, by name", async () => {
    const failure = await leasedRead(key.file, "file");
    // The reader's own refusal, printed as the process exits by itself: the guard's kill would set `killed`.
    expect(failure).toMatchObject({ killed: false, code: 65, stdout: "" });
    expectPrinted(failure, [`TLS certificate ${cert.file}`, LEASE_BUDGET, LEASED]);
  }, LEASE_GUARD_MS + 5_000);

  it("ends its process by itself while a lease holds one input past the deadline and the other's open has not returned", async () => {
    const failure = await leasedRead(pipe, "held");
    // The key's open never returns, so only the reader's own end can end this process, and its last line names that open.
    // When the end comes is the next case's: this one proves that it ends the process.
    expect(failure).toMatchObject({ killed: false, stdout: "" });
    expectPrinted(failure, [pipe, LEASE_BUDGET]);
  }, LEASE_GUARD_MS + 5_000);

  it("calls its end at the advertised deadline, and not before, while an open has not returned", async () => {
    vi.useFakeTimers({ toFake: ["Date", "setTimeout", "clearTimeout"] });
    const held = Promise.withResolvers<number>();
    const keyOpening = Promise.withResolvers<void>();
    const limits = bounds(LEASE_WAIT_MS, async file => {
      if (file !== key.file) return await openFile(file, constants.O_RDONLY | constants.O_NONBLOCK);
      keyOpening.resolve();
      return await held.promise;
    });
    const start = launchingStart();
    const read = readTlsPem([cert, key], start.report, limits).catch((error: unknown) => error);
    await keyOpening.promise;
    const until = start.deadline();
    expect(until).toEqual(expect.any(Number));
    await vi.advanceTimersByTimeAsync((until ?? 0) - Date.now() - 1);
    expect(limits.end).not.toHaveBeenCalled();
    await vi.advanceTimersByTimeAsync(1);
    expect(limits.end).toHaveBeenCalledOnce();
    expect(limits.end).toHaveBeenCalledWith(expect.stringContaining(key.file));
    expect(limits.end).toHaveBeenCalledWith(expect.stringMatching(LEASE_BUDGET));
    // The spy ends nothing: let the held open fail so the read settles.
    held.reject(Object.assign(new Error("EIO: i/o error"), { code: "EIO" }));
    vi.useRealTimers();
    expect(await read).toBeInstanceOf(Error);
  });
});
