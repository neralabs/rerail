import { execFile } from "node:child_process";
import { constants, open as openCallback } from "node:fs";
import { mkdir, mkdtemp, open, writeFile, type FileHandle } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath } from "node:url";
import { promisify } from "node:util";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { readTlsPem, type TlsInput, type TlsReadBounds } from "../../../src/runtime/daemon/tls-startup.js";
import { removeFolder } from "../../support/platform/remove-folder.js";

const faults = vi.hoisted(() => ({ close: -1 }));

vi.mock("node:fs", async importOriginal => {
  const actual = await importOriginal<typeof import("node:fs")>();
  return { ...actual, close(fd: number, callback: (error: NodeJS.ErrnoException | null) => void) {
    actual.close(fd, error => callback(error ?? (fd === faults.close ? new Error("close failed") : null)));
  } };
});

const openFile = promisify(openCallback);
const HELD_OPEN_READER = fileURLToPath(new URL("./support/tls-startup-process.ts", import.meta.url));
const LEASE_WAIT_MS = 1_000;
const LEASE_GUARD_MS = 20_000;
const CERTIFICATE = { name: "TLS certificate", holds: "a PEM X.509 certificate" };
const PRIVATE_KEY = { name: "TLS private key", holds: "a PEM private key" };

function openReader(file: string): Promise<number> {
  return openFile(file, constants.O_RDONLY | constants.O_NONBLOCK);
}

function bounds(waitMs: number, open: TlsReadBounds["open"] = openReader) {
  return { waitMs, open, end: vi.fn<(line: string) => void>() };
}

/** Open a writer without blocking, then remove the reader that let it open. */
async function readyWriter(pipe: string): Promise<FileHandle> {
  await using anchor = await open(pipe, constants.O_RDONLY | constants.O_NONBLOCK);
  return await open(pipe, constants.O_WRONLY | constants.O_NONBLOCK);
}

/** An open succeeds only while the daemon still has its read descriptor. */
async function seeReader(pipe: string): Promise<void> {
  await using writer = await open(pipe, constants.O_WRONLY | constants.O_NONBLOCK);
}

/** What a read gave within `ms`: its value, its error, or "still reading". */
async function within(ms: number, read: Promise<[string, string]>): Promise<unknown> {
  return await Promise.race([read.catch((error: unknown) => error), delay(ms, "still reading")]);
}

/** Writes can fill the kernel's pipe buffer. Never wait inside a write for the reader to drain it. */
async function writePipe(writer: FileHandle, contents: Buffer, signal: AbortSignal): Promise<void> {
  let offset = 0;
  while (offset < contents.length) {
    signal.throwIfAborted();
    try {
      const { bytesWritten } = await writer.write(contents, offset, contents.length - offset);
      offset += bytesWritten;
    } catch (error) {
      if (!(error instanceof Error && "code" in error && error.code === "EAGAIN")) throw error;
      await delay(1, undefined, { signal });
    }
  }
}

describe.skipIf(process.platform === "win32")("the daemon's Unix TLS reads", () => {
  let root: string;
  let cert: TlsInput;
  let key: TlsInput;
  let pipe: string;

  beforeEach(async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-tls-reads-"));
    cert = { file: join(root, "cert.pem"), kind: CERTIFICATE };
    key = { file: join(root, "key.pem"), kind: PRIVATE_KEY };
    pipe = join(root, "input.fifo");
    await writeFile(cert.file, "certificate text");
    await writeFile(key.file, "key text", { mode: 0o600 });
    await promisify(execFile)("mkfifo", ["-m", "0600", pipe], { timeout: 2_000 });
  });

  afterEach(async () => {
    faults.close = -1;
    vi.useRealTimers();
    await removeFolder(root);
  });

  it("names the writerless pipe even if closing it reports an error", async () => {
    const limits = bounds(2_000, async file => {
      const fd = await openReader(file);
      if (file === pipe) faults.close = fd;
      return fd;
    });
    await expect(readTlsPem([{ ...cert, file: pipe }, key], limits)).rejects.toThrow(`The TLS certificate ${pipe} is a pipe with no writer`);
    expect(limits.end).not.toHaveBeenCalled();
  });

  it("returns all 2 MiB from a pipe whose writer feeds the reader after it opens", async () => {
    await using writer = await readyWriter(pipe);
    const contents = Buffer.from("x".repeat(2 * 1024 * 1024 - 3) + "end");
    const result = readTlsPem([{ ...cert, file: pipe }, key], bounds(10_000));
    const feed = async () => {
      try {
        await vi.waitFor(() => seeReader(pipe));
        await writePipe(writer, contents, AbortSignal.timeout(8_000));
      } finally {
        await writer.close();
      }
    };
    const [read, sent] = await Promise.allSettled([result, feed()]);
    if (sent.status === "rejected") throw sent.reason;
    if (read.status === "rejected") throw read.reason;
    const [certificate, privateKey] = read.value;
    expect(certificate === contents.toString("utf8")).toBe(true);
    expect(privateKey).toBe("key text");
  }, 12_000);

  it("names a stalled writer at the read deadline and closes its FIFO reader", async () => {
    await using writer = await readyWriter(pipe);
    const limits = bounds(1_000);
    await expect(readTlsPem([cert, { ...key, file: pipe }], limits)).rejects.toThrow(
      `The TLS private key ${pipe} did not arrive within 1s: its writer has not finished`,
    );
    expect(limits.end).not.toHaveBeenCalled();
    await expect(seeReader(pipe)).rejects.toMatchObject({ code: "ENXIO" });
  });

  it("reports the missing certificate rather than waiting for the key pipe's silent writer", async () => {
    await using writer = await readyWriter(pipe);
    const missing = join(root, "missing.pem");
    const limits = bounds(60_000);
    await expect(within(2_000, readTlsPem([{ ...cert, file: missing }, { ...key, file: pipe }], limits))).resolves.toMatchObject({
      code: "ENOENT", message: expect.stringContaining(missing),
    });
    expect(limits.end).not.toHaveBeenCalled();
  });

  it("names an input that is neither a regular file nor a pipe", async () => {
    const folder = join(root, "folder.pem");
    await mkdir(folder);
    await expect(readTlsPem([cert, { ...key, file: folder }], bounds(2_000))).rejects.toThrow(
      `The TLS private key ${folder} is not a regular file`,
    );
  });

  it("reads a file once another program's lease stops refusing the open", async () => {
    let refusals = 2;
    const limits = bounds(2_000, async file => {
      if (file === cert.file && refusals-- > 0) throw Object.assign(new Error("resource temporarily unavailable"), { code: "EAGAIN" });
      return await openReader(file);
    });
    await expect(readTlsPem([cert, key], limits)).resolves.toEqual(["certificate text", "key text"]);
  });

  it("refuses a file another program's lease holds past the deadline, by name", async () => {
    const limits = bounds(LEASE_WAIT_MS, async file => {
      if (file === cert.file) throw Object.assign(new Error("resource temporarily unavailable"), { code: "EAGAIN" });
      return await openReader(file);
    });
    await expect(readTlsPem([cert, key], limits)).rejects.toMatchObject({
      message: `The TLS certificate ${cert.file} did not arrive within 1s: another program holds it (a lease or an oplock)`,
    });
    expect(limits.end).not.toHaveBeenCalled();
  });

  it("ends its own process when a filesystem call outlasts the TLS deadline", async () => {
    const args = ["--import", "tsx", HELD_OPEN_READER, cert.file, pipe, String(LEASE_WAIT_MS)];
    const ended = promisify(execFile)(process.execPath, args, { timeout: LEASE_GUARD_MS, killSignal: "SIGKILL" })
      .then(() => "read", (error: unknown) => error);
    await expect(ended).resolves.toMatchObject({
      killed: false, signal: "SIGKILL", stdout: "",
      stderr: expect.stringContaining(`opening ${pipe} has not returned within 1s`),
    });
  }, LEASE_GUARD_MS + 5_000);

  it("ends a pending filesystem call at the read deadline, not before", async () => {
    const held = Promise.withResolvers<number>();
    const opening = Promise.withResolvers<void>();
    const limits = bounds(LEASE_WAIT_MS, async file => {
      if (file !== key.file) return await openReader(file);
      opening.resolve();
      return await held.promise;
    });
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
    const result = readTlsPem([cert, key], limits).catch((error: unknown) => error);
    try {
      await opening.promise;
      await vi.advanceTimersByTimeAsync(LEASE_WAIT_MS - 1);
      expect(limits.end).not.toHaveBeenCalled();
      await vi.advanceTimersByTimeAsync(1);
      expect(limits.end).toHaveBeenCalledExactlyOnceWith(expect.stringContaining(`opening ${key.file}`));
    } finally {
      held.reject(new Error("open failed"));
      await result;
    }
  });
});
