import { execFile } from "node:child_process";
import { constants, open as openCallback } from "node:fs";
import { mkdir, mkdtemp, open, writeFile, type FileHandle } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath } from "node:url";
import { promisify } from "node:util";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { removeFolder } from "../../support/platform/remove-folder.js";
import { readTlsPem, TLS_SETTLED_NOTICE, type TlsInput, type TlsReadBounds, type TlsStartupNotice } from "../../../src/runtime/daemon/tls-startup.js";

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
const CERTIFICATE = { name: "TLS certificate", holds: "a PEM X.509 certificate" };
const PRIVATE_KEY = { name: "TLS private key", holds: "a PEM private key" };

/** The daemon's own open, with a deadline of `waitMs` and an end that only records its line. */
function bounds(waitMs: number, open: TlsReadBounds["open"] = file => openFile(file, constants.O_RDONLY | constants.O_NONBLOCK)) {
  return { waitMs, open, end: vi.fn<(line: string) => void>() };
}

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
    vi.useRealTimers();
    await writer?.close();
    writer = undefined;
    await removeFolder(root);
  });

  // A refusal says no more to the start: the daemon's exit, which follows it, is what the start waits for.
  it("refuses a pipe with no writer at once, by name, and never says its reads settled", async () => {
    const limits = bounds(60_000);
    const notices: TlsStartupNotice[] = [];
    const failure = await within(2_000, readTlsPem([{ file: pipe, kind: CERTIFICATE }, key], notice => notices.push(notice), limits));
    expectFacts(failure, [`TLS certificate ${pipe}`, "pipe with no writer"]);
    expect(notices).toEqual([{ tls: "reading", until: expect.any(Number) }]);
    expect(limits.end).not.toHaveBeenCalled();
  });

  // A successful blocking write of this size needs the reader to drain more than the initial read and the FIFO buffer.
  const pipeBody = "x".repeat(2 * 1024 * 1024);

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

  it("refuses a stalled writer at the deadline, names the input, and closes its FIFO reader", async () => {
    await using anchor = await open(pipe, constants.O_RDONLY | constants.O_NONBLOCK);
    await using feed = await open(pipe, constants.O_WRONLY);
    const { limits, opened } = readingPipe(anchor, 300);
    vi.useFakeTimers({ toFake: ["Date", "setTimeout", "clearTimeout"] });
    const failure = readTlsPem([cert, { file: pipe, kind: PRIVATE_KEY }], undefined, limits).catch((error: unknown) => error);
    await Promise.race([opened, failure]);
    await feed.writeFile(pipeBody);
    await vi.advanceTimersByTimeAsync(300);
    vi.useRealTimers();
    expectFacts(await failure, [`TLS private key ${pipe}`, "within 0.3s", "writer has not finished"]);
    expect(limits.end).not.toHaveBeenCalled();
    // Only this writer remains. A second nonblocking writer must get ENXIO once the daemon closes the reader.
    await vi.waitFor(async () => {
      const reopened = await open(pipe, constants.O_WRONLY | constants.O_NONBLOCK).then(async fd => {
        await fd.close();
        return "reader still open";
      }, (error: unknown) => error);
      expect(reopened).toMatchObject({ code: "ENXIO" });
    });
  });

  it("returns the FIFO suffix beyond the first read and says its reads settled", async () => {
    await using anchor = await open(pipe, constants.O_RDONLY | constants.O_NONBLOCK);
    await using feed = await open(pipe, constants.O_WRONLY);
    const { limits, opened } = readingPipe(anchor, 60_000);
    const contents = `${pipeBody}\nlast certificate bytes`;
    const notices: TlsStartupNotice[] = [];
    const read = readTlsPem([{ file: pipe, kind: CERTIFICATE }, key], notice => notices.push(notice), limits);
    try {
      await Promise.race([opened, read]);
      await feed.writeFile(contents);
    } finally {
      await feed.close();
    }
    const [certificate, privateKey] = await read;
    expect(certificate.endsWith("\nlast certificate bytes")).toBe(true);
    expect(certificate === contents).toBe(true);
    expect(privateKey).toBe("key text");
    expect(notices).toEqual([{ tls: "reading", until: expect.any(Number) }, TLS_SETTLED_NOTICE]);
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

  it("refuses a file another program's lease holds past the deadline, by name", async () => {
    const limits = bounds(300, async file => {
      if (file === cert.file) throw Object.assign(new Error("EAGAIN: resource temporarily unavailable"), { code: "EAGAIN" });
      return await openFile(file, constants.O_RDONLY | constants.O_NONBLOCK);
    });
    const failure = await within(2_000, readTlsPem([cert, key], undefined, limits));
    expectFacts(failure, [`TLS certificate ${cert.file}`, "within 0.3s", "another program holds it"]);
    expect(limits.end).not.toHaveBeenCalled();
  });

  it("ends the child and names its pending certificate open at the deadline", async () => {
    const child = fileURLToPath(new URL("./support/tls-startup-process.ts", import.meta.url));
    const run = promisify(execFile)(process.execPath, ["--import", "tsx", child, cert.file, key.file], { timeout: 10_000 });
    const failure = await run.then(() => undefined, (error: unknown) => error);
    expect(failure).toMatchObject({ killed: false, stderr: expect.stringContaining(cert.file) });
    // The fixture uses 64 if the reader did not end it, or 65 if the read simply rejected.
    expect(failure).not.toMatchObject({ code: 64 });
    expect(failure).not.toMatchObject({ code: 65 });
  }, 12_000);
});
