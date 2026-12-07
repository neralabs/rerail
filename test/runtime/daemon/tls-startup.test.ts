import { execFile } from "node:child_process";
import { constants, open as openCallback } from "node:fs";
import { mkdir, mkdtemp, open, writeFile, type FileHandle } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { promisify } from "node:util";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { removeFolder } from "../../support/platform/remove-folder.js";
import { readTlsPem, TLS_SETTLED_NOTICE, type TlsInput, type TlsReadBounds, type TlsStartupNotice } from "../../../src/runtime/daemon/tls-startup.js";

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

  it("refuses a pipe whose writer stays silent at the deadline, by name, and closes it", async () => {
    writer = await open(pipe, constants.O_RDWR);
    const limits = bounds(300);
    const failure = await within(2_000, readTlsPem([cert, { file: pipe, kind: PRIVATE_KEY }], undefined, limits));
    expectFacts(failure, [`TLS private key ${pipe}`, "within 0.3s", "writer has not finished"]);
    expect(limits.end).not.toHaveBeenCalled();
  });

  it("reads a pipe to its end once its writer closes it, and says its reads settled", async () => {
    writer = await open(pipe, constants.O_RDWR);
    await writer.write("piped certificate");
    const held = writer;
    // The writer closes its end only once the daemon has opened the pipe, so what it wrote stays there for the daemon.
    const limits = bounds(60_000, async file => {
      const fd = await openFile(file, constants.O_RDONLY | constants.O_NONBLOCK);
      if (file === pipe) await held.close();
      return fd;
    });
    writer = undefined;
    const notices: TlsStartupNotice[] = [];
    const read = readTlsPem([{ file: pipe, kind: CERTIFICATE }, key], notice => notices.push(notice), limits);
    await expect(within(2_000, read)).resolves.toEqual(["piped certificate", "key text"]);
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
    let refusals = 2;
    const limits = bounds(60_000, async file => {
      if (file === cert.file && refusals-- > 0) throw Object.assign(new Error("EAGAIN: resource temporarily unavailable"), { code: "EAGAIN" });
      return await openFile(file, constants.O_RDONLY | constants.O_NONBLOCK);
    });
    await expect(within(2_000, readTlsPem([cert, key], undefined, limits))).resolves.toEqual(["certificate text", "key text"]);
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

  it("ends the process, naming the call, only when a system call outlives the deadline", async () => {
    let release: (error: Error) => void = () => undefined;
    const stuck = new Promise<number>((_resolve, reject) => {
      release = reject;
    });
    const limits = bounds(300, async file => (file === cert.file ? await stuck : await openFile(file, constants.O_RDONLY | constants.O_NONBLOCK)));
    const read = readTlsPem([cert, key], undefined, limits).catch((error: unknown) => error);
    await vi.waitFor(() => expect(limits.end).toHaveBeenCalledOnce(), { timeout: 2_000 });
    expect(limits.end).toHaveBeenCalledWith(expect.stringContaining(`opening ${cert.file} has not returned within 0.3s`));
    // The daemon is gone by now; here the call returns, and the read settles on the deadline's refusal.
    release(new Error(`EIO: i/o error, open '${cert.file}'`));
    await expect(read).resolves.toMatchObject({ message: expect.stringContaining(cert.file) });
  });
});
