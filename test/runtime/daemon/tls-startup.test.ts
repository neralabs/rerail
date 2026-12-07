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

  it("refuses a pipe with no writer at once, by name, and says it settled", async () => {
    const limits = bounds(60_000);
    const notices: TlsStartupNotice[] = [];
    const failure = await within(2_000, readTlsPem([{ file: pipe, kind: CERTIFICATE }, key], notice => notices.push(notice), limits));
    expect(failure).toMatchObject({ message: `The TLS certificate ${pipe} is a pipe with no writer: it must be a file that holds a PEM X.509 certificate, or a pipe whose writer is already running` });
    expect(notices).toEqual([{ tls: "reading", until: expect.any(Number) }, TLS_SETTLED_NOTICE]);
    expect(limits.end).not.toHaveBeenCalled();
  });

  it("refuses a pipe whose writer stays silent at the deadline, by name, and closes it", async () => {
    writer = await open(pipe, constants.O_RDWR);
    const limits = bounds(300);
    const failure = await within(2_000, readTlsPem([cert, { file: pipe, kind: PRIVATE_KEY }], undefined, limits));
    expect(failure).toMatchObject({ message: `The TLS private key ${pipe} did not arrive within 0.3s: its writer has not finished` });
    expect(limits.end).not.toHaveBeenCalled();
  });

  it("reads a pipe to its end once its writer closes it", async () => {
    writer = await open(pipe, constants.O_RDWR);
    await writer.write("piped certificate");
    const held = writer;
    // The writer lets go only once the daemon holds the pipe open, so what it wrote stays in the pipe for it.
    const limits = bounds(60_000, async file => {
      const fd = await openFile(file, constants.O_RDONLY | constants.O_NONBLOCK);
      if (file === pipe) await held.close();
      return fd;
    });
    writer = undefined;
    await expect(within(2_000, readTlsPem([{ file: pipe, kind: CERTIFICATE }, key], undefined, limits))).resolves.toEqual(["piped certificate", "key text"]);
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
    expect(failure).toMatchObject({ message: `The TLS private key ${folder} is not a regular file: it must be a file that holds a PEM private key` });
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
    expect(failure).toMatchObject({ message: `The TLS certificate ${cert.file} did not arrive within 0.3s: another program holds it (a lease or an oplock)` });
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
