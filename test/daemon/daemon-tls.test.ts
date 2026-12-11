import { AsyncLocalStorage } from "node:async_hooks";
import { ChildProcess, execFile, spawn } from "node:child_process";
import { createPrivateKey } from "node:crypto";
import { once } from "node:events";
import { existsSync } from "node:fs";
import { chmod, mkdir, mkdtemp, open, readFile, rm, truncate, writeFile, type FileHandle } from "node:fs/promises";
import { createServer as createHttpsServer } from "node:https";
import type { AddressInfo } from "node:net";
import { tmpdir, userInfo } from "node:os";
import { join, resolve } from "node:path";
import { PassThrough, Readable } from "node:stream";
import { promisify } from "node:util";
import { afterAll, afterEach, beforeAll, describe, expect, expectTypeOf, it } from "vitest";
import { runRerailMcpBridge } from "../../src/api/index.js";
import {
  DAEMON_TRANSPORT_FLAGS,
  DAEMON_TRANSPORT_OPTIONS,
  loadDaemonTls,
  loopbackArguments,
  parseArguments,
  parseDaemonTransport,
  RerailDaemon,
  serveRerailDaemon,
  TlsKeyExposedError,
  TlsKeyUnparsedError,
} from "../../src/daemon/daemon.js";
import { DAEMON_STATE_FILE, daemonFetch, probeDaemon, readDaemonState, type DaemonState } from "../../src/runtime/index.js";
import { selfSignedCertificate } from "../support/self-signed-certificate.js";
import { removeFolder } from "../support/platform/remove-folder.js";

const transport = (argv: readonly string[]) => parseArguments(
  argv,
  { flags: DAEMON_TRANSPORT_FLAGS, options: DAEMON_TRANSPORT_OPTIONS },
  argument => `unknown ${argument}`,
);

describe("daemon transport arguments", () => {
  it("refuses plain http for a daemon reachable from other machines unless --insecure-http is passed", () => {
    expect(() => parseDaemonTransport(transport([]), "0.0.0.0", [])).toThrow(/--insecure-http/u);
    expect(() => parseDaemonTransport(transport([]), "127.0.0.1", ["rerail.example"])).toThrow(/--insecure-http/u);
    expect(parseDaemonTransport(transport(["--insecure-http"]), "0.0.0.0", ["rerail.example"])).toEqual({ insecureHttp: true });
    expect(parseDaemonTransport(transport([]), "127.0.0.1", [])).toEqual({});
    expect(parseDaemonTransport(transport(["--tls-cert", "cert.pem", "--tls-key", "key.pem"]), "0.0.0.0", [])).toEqual({
      tls: { certFile: resolve("cert.pem"), keyFile: resolve("key.pem") },
    });
  });

  it("takes a certificate only with its key, and never together with --insecure-http", () => {
    expect(() => parseDaemonTransport(transport(["--tls-cert", "cert.pem"]), "127.0.0.1", [])).toThrow(/--tls-key/u);
    expect(() => parseDaemonTransport(transport(["--tls-key", "key.pem"]), "127.0.0.1", [])).toThrow(/--tls-cert/u);
    expect(() => parseDaemonTransport(transport(["--tls-cert", "c", "--tls-key", "k", "--insecure-http"]), "0.0.0.0", [])).toThrow();
  });

  it("tells a Windows user to lock the new key down with icacls, which Windows has, and never chmod", () => {
    const refusal = (platform: NodeJS.Platform): string => {
      try {
        parseDaemonTransport(transport([]), "0.0.0.0", [], platform);
      } catch (error) {
        return (error as Error).message;
      }
      throw new Error("expected a refusal");
    };
    expect(refusal("win32")).not.toContain("chmod");
    expect(refusal("win32")).toContain("icacls key.pem /inheritance:r /grant:r");
    expect(refusal("linux")).toContain("chmod 600 key.pem");
  });

  it("leaves out only what reaches other machines when the daemon serves this computer alone", () => {
    const remote = [
      "--state-file", "daemon.json", "--host", "0.0.0.0", "--allow-remote", "--public-host", "rerail.example",
      "--tls-cert", "cert.pem", "--tls-key", "key.pem", "--port", "4737", "--dev", "--workspace-root", "repo",
    ];
    expect(loopbackArguments(remote)).toEqual(["--state-file", "daemon.json", "--port", "4737", "--dev", "--workspace-root", "repo"]);
    expect(loopbackArguments(["--insecure-http", "--host", "::"])).toEqual([]);
    // Every transport flag and option the daemon reads, so one added later cannot ride into the loopback restart.
    const transport = [...DAEMON_TRANSPORT_FLAGS, ...DAEMON_TRANSPORT_OPTIONS.flatMap(option => [option, "value"])];
    expect(loopbackArguments(["--dev", ...transport, "--port", "4737"])).toEqual(["--dev", "--port", "4737"]);
  });

  it("says why it serves this computer alone only from its own loopback restart, never from what a caller passes", () => {
    // A caller that could set it would record a daemon other machines reach as one they cannot.
    expectTypeOf<NonNullable<Parameters<typeof serveRerailDaemon>[1]>>().not.toHaveProperty("remoteRefused");
  });
});

/**
 * How long `holdOplock`'s holder holds its file, and a preload holds a Node process back from its script: past every
 * bound of a start, so only a start that waits for what a case holds back, not for its own bound, takes this long.
 */
const HOLD_MS = 60_000;

/**
 * The time limit of a case that holds a file or a Node process back for `HOLD_MS`: its own steps' 30 s past the hold,
 * so a start that waits for what the case holds fails at the line that says so, not at the time limit.
 */
const HOLDING_CASE_MS = HOLD_MS + 30_000;

/**
 * How long `rerail daemon start` waits for its daemon (`START_TIMEOUT_MS`), which the runtime keeps out of this layer's
 * reach: a refused start must end inside it, its daemon on loopback too, as daemon.ts says of its Node child's waits.
 */
const DAEMON_START_WAIT_MS = 15_000;

/** `ChildProcess#spawn`, which every start in node:child_process goes through; Node's types leave it out. */
type Spawn = (this: ChildProcess, options: object) => unknown;

/**
 * Adds each process started through node:child_process from here on to `into`, until the function returned is called.
 * A start's Node child on Windows is otherwise out of a test's reach: `loadDaemonTls` keeps it to itself.
 */
function recordStarts(into: ChildProcess[]): () => void {
  // Node's types declare no ChildProcess#spawn, the method every start calls on the process it creates.
  const prototype = ChildProcess.prototype as unknown as { spawn: Spawn };
  const spawnChild = prototype.spawn;
  prototype.spawn = function (this: ChildProcess, options) {
    const result = spawnChild.call(this, options);
    into.push(this);
    return result;
  };
  return () => {
    prototype.spawn = spawnChild;
  };
}

/** The delay of each timer set on behalf of the start `refusal` runs, in the order it set them (`recordWaits`). */
const startWaits = new AsyncLocalStorage<number[]>();

/**
 * Adds the delay of each timer a start that `refusal` runs sets to that start's list (`startWaits`), until the function
 * returned is called: those its listeners on its Node child's pipe set too, which run in the start's context.
 */
function recordWaits(): () => void {
  const setTimer = globalThis.setTimeout;
  globalThis.setTimeout = function (this: unknown, ...args: Parameters<typeof setTimer>) {
    startWaits.getStore()?.push(args[1] ?? 0);
    return setTimer.apply(this, args);
  } as typeof setTimer;
  return () => {
    globalThis.setTimeout = setTimer;
  };
}

/**
 * Whether `child` still runs: Node has not seen it exit, and neither has Windows, where signal 0 finds a process gone
 * once it has exited, before Node hears of it.
 */
function stillRuns(child: ChildProcess): boolean {
  if (child.pid === undefined || child.exitCode !== null || child.signalCode !== null) return false;
  try {
    process.kill(child.pid, 0);
    return true;
  } catch (error) {
    return (error as NodeJS.ErrnoException).code !== "ESRCH";
  }
}

describe("TLS daemon", () => {
  let root: string;
  const daemons: RerailDaemon[] = [];
  const fileHolders: ChildProcess[] = [];
  /** Every process started while a case runs (`recordStarts`), each start's Node child on Windows among them. */
  const started: ChildProcess[] = [];
  let stopRecording = (): void => undefined;
  const originalRerailHome = process.env.RERAIL_HOME;
  const originalNodeOptions = process.env.NODE_OPTIONS;
  const originalExecPath = process.execPath;

  beforeAll(() => {
    stopRecording = recordStarts(started);
  });

  afterAll(() => stopRecording());

  afterEach(async () => {
    await endHolders();
    await exitOfEnded(started.splice(0));
    await Promise.all(daemons.splice(0).map(daemon => daemon.close()));
    if (originalRerailHome === undefined) delete process.env.RERAIL_HOME;
    else process.env.RERAIL_HOME = originalRerailHome;
    if (originalNodeOptions === undefined) delete process.env.NODE_OPTIONS;
    else process.env.NODE_OPTIONS = originalNodeOptions;
    process.execPath = originalExecPath;
    await removeFolder(root);
  });

  /** An https daemon recording its state in `<root>/home`, as `rerail daemon start --tls-cert … --tls-key …` does. */
  async function startHttps(tls: { cert: string; key: string }): Promise<{ home: string; state: DaemonState }> {
    const home = join(root, "home");
    await mkdir(home, { recursive: true });
    process.env.RERAIL_HOME = home;
    daemons.push(await RerailDaemon.start({
      version: "0.0.0-test",
      databasePath: join(root, "rerail.sqlite"),
      workspaceRoot: root,
      port: 0,
      nativeHealth: () => ({ ok: true, kernelVersion: "1" }),
      stateFile: join(home, DAEMON_STATE_FILE),
      tls,
    }));
    const state = await readDaemonState(join(home, DAEMON_STATE_FILE));
    if (state === undefined) throw new Error("the daemon wrote no state file");
    return { home, state };
  }

  /**
   * A python3 process holding a write lease on `file`, as Samba's kernel oplocks and an NFS server's delegations hold
   * one: another process's open of the file waits for the holder to give it up, which this one never does (it ignores
   * the signal that asks), so the kernel ends the lease only after `/proc/sys/fs/lease-break-time`, 45 s by default.
   * Resolves with "held", or with why the lease could not be taken.
   */
  async function holdLease(file: string): Promise<string> {
    // 1024 is F_SETLEASE on Linux, which older Pythons do not name.
    const script = "import fcntl, os, signal, sys, time\nsignal.signal(signal.SIGIO, signal.SIG_IGN)\n"
      + "fcntl.fcntl(os.open(sys.argv[1], os.O_RDONLY), 1024, fcntl.F_WRLCK)\nprint('held', flush=True)\ntime.sleep(60)\n";
    return await holdWith(spawn("python3", ["-c", script, file], { stdio: ["ignore", "pipe", "pipe"] }));
  }

  /**
   * A PowerShell process holding an oplock on `file` that caches reads, writes and the handle, as Windows' SMB server
   * holds one for a client that caches the file: another process's open that reads the file waits for the holder to
   * acknowledge the break, which this one never does, until it ends. Resolves with "held", or with why it could not.
   */
  async function holdOplock(file: string): Promise<string> {
    // FSCTL_REQUEST_OPLOCK (0x90240) on a handle opened for overlapped reads; the request stays pending while it holds.
    const script = String.raw`$ErrorActionPreference = 'Stop'
Add-Type -TypeDefinition @'
using System; using System.Runtime.InteropServices; using Microsoft.Win32.SafeHandles;
public static class Oplock {
  [DllImport("kernel32.dll", SetLastError = true, CharSet = CharSet.Unicode)]
  static extern SafeFileHandle CreateFileW(string name, uint access, uint share, IntPtr security, uint disposition, uint flags, IntPtr template);
  [DllImport("kernel32.dll", SetLastError = true)]
  static extern bool DeviceIoControl(SafeFileHandle file, uint code, IntPtr input, uint inputSize, IntPtr output, uint outputSize, IntPtr returned, IntPtr overlapped);
  [DllImport("kernel32.dll", SetLastError = true)]
  static extern IntPtr CreateEventW(IntPtr security, bool manualReset, bool initialState, IntPtr name);
  public static SafeFileHandle Held;
  public static string Hold(string path) {
    Held = CreateFileW(path, 0x80000000, 7, IntPtr.Zero, 3, 0x40000000, IntPtr.Zero);
    if (Held.IsInvalid) return "open failed: " + Marshal.GetLastWin32Error();
    IntPtr input = Marshal.AllocHGlobal(12), output = Marshal.AllocHGlobal(24), overlapped = Marshal.AllocHGlobal(32);
    for (int at = 0; at < 32; at += 4) { if (at < 24) Marshal.WriteInt32(output, at, 0); Marshal.WriteInt32(overlapped, at, 0); }
    Marshal.WriteInt16(input, 0, 1); Marshal.WriteInt16(input, 2, 12); Marshal.WriteInt32(input, 4, 7); Marshal.WriteInt32(input, 8, 1);
    Marshal.WriteInt16(output, 0, 1); Marshal.WriteInt16(output, 2, 24);
    Marshal.WriteIntPtr(overlapped, 24, CreateEventW(IntPtr.Zero, true, false, IntPtr.Zero));
    bool done = DeviceIoControl(Held, 0x90240, input, 12, output, 24, IntPtr.Zero, overlapped);
    return !done && Marshal.GetLastWin32Error() == 997 ? "held" : "oplock refused: " + Marshal.GetLastWin32Error();
  }
}
'@
[Oplock]::Hold($env:RERAIL_TEST_HELD_FILE)
Start-Sleep ${HOLD_MS / 1_000}`;
    return await holdWith(spawn("powershell", ["-NoProfile", "-NonInteractive", "-Command", script], {
      env: { ...process.env, RERAIL_TEST_HELD_FILE: file }, stdio: ["ignore", "pipe", "pipe"], windowsHide: true,
    }));
  }

  /** Ends each holder of a file this test started, and waits until it has exited, so the test's folder can go. */
  async function endHolders(): Promise<void> {
    await Promise.all(fileHolders.splice(0).map(async holder => {
      if (holder.pid === undefined || holder.exitCode !== null || holder.signalCode !== null) return;
      const closed = once(holder, "close");
      holder.kill();
      await closed;
    }));
  }

  /** Whether every holder of a file this case started still runs, so still holds its file. */
  function holdersRun(): boolean {
    return fileHolders.length > 0 && fileHolders.every(stillRuns);
  }

  /**
   * Waits for each of `children` that was sent its end and still runs to exit. A start on Windows ends its Node child
   * and waits at most 1 s for it to exit, so on a busy machine the child may still run in the case's folder when the
   * case ends: its own exit says when the folder may go, under the hook's time limit alone. One never ended is not
   * waited for: `removeFolder` names it.
   */
  async function exitOfEnded(children: readonly ChildProcess[]): Promise<void> {
    await Promise.all(children.filter(child => child.killed && stillRuns(child)).map(child => once(child, "exit")));
  }

  /** Resolves with the first line `holder` prints, or with why it ended first; `endHolders` ends it. */
  async function holdWith(holder: ChildProcess): Promise<string> {
    fileHolders.push(holder);
    let said = "";
    holder.stderr?.on("data", (chunk: Buffer) => { said += chunk.toString(); });
    const held = once(holder.stdout!, "data").then(([chunk]) => String(chunk).trim());
    const ended = once(holder, "close").then(() => `it ended: ${said.trim()}`, (error: Error) => `it did not start: ${error.message}`);
    return await Promise.race([held, ended]);
  }

  /**
   * Makes each Node process started from here on run `code` before its own script, as a busy machine, or a NODE_OPTIONS
   * of the person's, delays its start; `afterEach` takes it away.
   */
  async function beforeEachNodeStart(code: string): Promise<void> {
    const preload = join(root, "preload.cjs");
    await writeFile(preload, code);
    // In quotes NODE_OPTIONS reads a backslash as an escape; Node takes a Windows path with forward slashes.
    process.env.NODE_OPTIONS = `${originalNodeOptions ?? ""} --require "${preload.replaceAll("\\", "/")}"`.trim();
  }

  /**
   * What a start of `files` threw, how long it took to throw it, the delay of each timer it set (`recordWaits`), and
   * each process it started that still ran, never ended, once it threw (its pid and command line): a start ends the
   * Node child it starts on Windows.
   */
  async function refusal(files: { certFile: string; keyFile: string }, access: Parameters<typeof loadDaemonTls>[1]): Promise<{ error: unknown; ms: number; waits: number[]; left: string[] }> {
    const before = started.length;
    const waits: number[] = [];
    const stopWaits = recordWaits();
    const begun = performance.now();
    const error = await startWaits.run(waits, () => loadDaemonTls(files, access)).then(() => undefined, (thrown: unknown) => thrown).finally(stopWaits);
    const ms = performance.now() - begun;
    // Every start here spawns its Node child: none recorded would let `left` pass whatever the start did.
    expect(started.length).toBeGreaterThan(before);
    // Its waits one after another (for the child to begin, for its open, for its exit) fit inside `rerail daemon
    // start`'s wait, whatever this machine's speed.
    expect(waits.reduce((all, wait) => all + wait, 0)).toBeLessThan(DAEMON_START_WAIT_MS);
    const left = started.slice(before).filter(child => !child.killed && stillRuns(child));
    return { error, ms, waits, left: left.map(child => `pid ${child.pid}: ${child.spawnargs.join(" ")}`) };
  }

  /**
   * Counts the bytes read through any file handle of this process until `stop`: what a start read, which a time bound
   * would mix up with how long a Node process took to start.
   */
  async function countReads(file: string): Promise<{ readonly bytes: number; stop: () => void }> {
    type Read = (this: FileHandle, ...args: unknown[]) => Promise<{ bytesRead: number }>;
    const handle = await open(file);
    // Node keeps the FileHandle class to itself; an open handle's prototype is where `read` lives.
    const prototype = Object.getPrototypeOf(handle) as { read: Read };
    await handle.close();
    const read = prototype.read;
    let bytes = 0;
    prototype.read = async function (this: FileHandle, ...args: unknown[]) {
      const result = await read.apply(this, args);
      bytes += result.bytesRead;
      return result;
    };
    return { get bytes() { return bytes; }, stop: () => { prototype.read = read; } };
  }

  it.skipIf(process.platform === "win32")("refuses a private key other users may read, and reads one only its owner can", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-tls-"));
    const { cert, key } = selfSignedCertificate();
    const files = { certFile: join(root, "cert.pem"), keyFile: join(root, "key.pem") };
    await writeFile(files.certFile, cert);
    await writeFile(files.keyFile, key);
    for (const mode of [0o644, 0o640, 0o604]) {
      await chmod(files.keyFile, mode);
      await expect(loadDaemonTls(files)).rejects.toThrow(files.keyFile);
    }
    await chmod(files.keyFile, 0o600);
    expect(await loadDaemonTls(files)).toEqual({ cert, key });
  });

  it("serves this computer alone on a key that is empty or holds no PEM, and stops the start on such a certificate, each in one line naming the file", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-tls-"));
    const { cert, key } = selfSignedCertificate();
    const files = { certFile: join(root, "cert.pem"), keyFile: join(root, "key.pem") };
    await writeFile(files.certFile, cert);
    await writeFile(files.keyFile, key);
    const empty = join(root, "empty.pem");
    await writeFile(empty, "");
    const blank = join(root, "blank.pem");
    await writeFile(blank, " \r\n\n");
    const text = join(root, "text.pem");
    await writeFile(text, "not a key\n");
    // A PEM private key that needs a passphrase, which a start does not take: the line must not say it holds no key.
    const locked = join(root, "locked.pem");
    await writeFile(locked, createPrivateKey(key).export({ type: "pkcs8", format: "pem", cipher: "aes-256-cbc", passphrase: "stand-in" }));
    // A key only its owner reads, on every system, so each start below reaches the files' text.
    const ownerOnly = { platform: "win32" as const, acl: { otherReaders: (): string[] => [] } };
    // An empty key started a daemon that said it listened on https and failed every handshake, its engine socket open.
    // Such a key is served on as one others can read is (`TlsKeyUnparsedError`); such a certificate, refused at main too,
    // still stops the start, and it is read first, so a start with both is told of the certificate now.
    const unparsed: [{ certFile: string; keyFile: string }, string, "loopback" | "refused"][] = [
      [{ ...files, keyFile: empty }, `The TLS private key ${empty} is empty: it must hold a PEM private key`, "loopback"],
      [{ ...files, keyFile: blank }, `The TLS private key ${blank} could not be read as a PEM private key: `, "loopback"],
      [{ ...files, keyFile: text }, `The TLS private key ${text} could not be read as a PEM private key: `, "loopback"],
      [{ ...files, keyFile: files.certFile }, `The TLS private key ${files.certFile} could not be read as a PEM private key: `, "loopback"],
      [{ ...files, keyFile: locked }, `The TLS private key ${locked} could not be read as a PEM private key: `, "loopback"],
      [{ ...files, certFile: empty }, `The TLS certificate ${empty} is empty: it must hold a PEM X.509 certificate`, "refused"],
      [{ ...files, certFile: text }, `The TLS certificate ${text} could not be read as a PEM X.509 certificate: `, "refused"],
      [{ certFile: empty, keyFile: empty }, `The TLS certificate ${empty} is empty: it must hold a PEM X.509 certificate`, "refused"],
    ];
    for (const [named, line, answer] of unparsed) {
      const error = await loadDaemonTls(named, ownerOnly).then(() => undefined, (thrown: unknown) => thrown);
      expect(error).toBeInstanceOf(Error);
      expect((error as Error).message).toContain(line);
      expect((error as Error).message).not.toContain("\n");
      expect(error instanceof TlsKeyUnparsedError ? "loopback" : "refused").toBe(answer);
      expect(error).not.toBeInstanceOf(TlsKeyExposedError);
    }
  });

  it("serves https with each form of key file a start served before: the key alone, after its certificate, after its curve", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-tls-"));
    const certificate = selfSignedCertificate();
    const certFile = join(root, "cert.pem");
    await writeFile(certFile, certificate.cert);
    // What `openssl ecparam -genkey -name prime256v1` writes before the key: the curve, P-256's identifier.
    const curve = "-----BEGIN EC PARAMETERS-----\nBggqhkjOPQMBBw==\n-----END EC PARAMETERS-----\n";
    const ownerOnly = { platform: "win32" as const, acl: { otherReaders: (): string[] => [] } };
    const forms: [string, string][] = [["key.pem", certificate.key], ["both.pem", `${certificate.cert}${certificate.key}`], ["curve.pem", `${curve}${certificate.key}`]];
    for (const [name, text] of forms) {
      const keyFile = join(root, name);
      await writeFile(keyFile, text);
      const tls = await loadDaemonTls({ certFile, keyFile }, ownerOnly);
      expect(tls).toEqual({ cert: certificate.cert, key: text });
      const { state } = await startHttps(tls);
      expect(await probeDaemon(state)).toMatchObject({ status: "ok", health: { pid: process.pid } });
      await Promise.all(daemons.splice(0).map(daemon => daemon.close()));
    }
  });

  it("refuses a Windows private key whose ACL lets other accounts read it, which mode bits cannot show", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-tls-"));
    const { cert, key } = selfSignedCertificate();
    const files = { certFile: join(root, "cert.pem"), keyFile: join(root, "key.pem") };
    await writeFile(files.certFile, cert);
    await writeFile(files.keyFile, key);
    // What a key under C:\certs inherits: Users may read it.
    const shared = { platform: "win32" as const, acl: { otherReaders: () => ["BU"] } };
    await expect(loadDaemonTls(files, shared)).rejects.toThrow(`${files.keyFile} can be read by other accounts (BU)`);
    await expect(loadDaemonTls(files, shared)).rejects.toThrow(`icacls "${files.keyFile}" /inheritance:r`);
    expect(await loadDaemonTls(files, { platform: "win32", acl: { otherReaders: () => [] } })).toEqual({ cert, key });
    // A key whose ACL cannot be read is refused too, never served unchecked.
    const unread = { platform: "win32" as const, acl: { otherReaders: (): string[] => {
      throw new Error("Get-Acl failed");
    } } };
    await expect(loadDaemonTls(files, unread)).rejects.toThrow(`Could not read who may read ${files.keyFile}: Get-Acl failed`);
    // Only a key others can read is answered by serving this computer alone. One whose readers could not be read, a
    // missing one too, is a mistake in the command and stops the start.
    await expect(loadDaemonTls(files, shared)).rejects.toBeInstanceOf(TlsKeyExposedError);
    await expect(loadDaemonTls(files, unread)).rejects.not.toBeInstanceOf(TlsKeyExposedError);
    const missing = { ...files, keyFile: join(root, "keyy.pem") };
    await expect(loadDaemonTls(missing, { platform: "linux" })).rejects.toThrow(`Could not read who may read ${missing.keyFile}: ENOENT`);
    await expect(loadDaemonTls(missing, { platform: "linux" })).rejects.not.toBeInstanceOf(TlsKeyExposedError);
    // So is a folder others can read: it is refused for that, but this account reads no key there.
    const folder = { ...files, keyFile: root };
    await expect(loadDaemonTls(folder, shared)).rejects.toThrow(`${root} can be read by other accounts (BU)`);
    await expect(loadDaemonTls(folder, shared)).rejects.not.toBeInstanceOf(TlsKeyExposedError);
  });

  // Main stopped the start on each, naming only who may read the key. Each is served on as such a key only its owner
  // reads is, in one line that says it holds no key and then that others can read it. No text: the key file is the
  // certificate, as when --tls-cert and --tls-key name one file.
  it.each<[string, string | undefined, string]>([
    ["empty", "", "is empty: it must hold a PEM private key"],
    ["of spaces", "    ", "could not be read as a PEM private key: "],
    ["of text", "not a key\n", "could not be read as a PEM private key: "],
    ["the certificate", undefined, "could not be read as a PEM private key: "],
  ])("serves this computer alone on a key file others can read that is %s, in one line naming the file and both faults", async (_name, text, fault) => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-tls-"));
    const certFile = join(root, "cert.pem");
    await writeFile(certFile, selfSignedCertificate().cert);
    const keyFile = text === undefined ? certFile : join(root, "key.pem");
    if (text !== undefined) await writeFile(keyFile, text);
    const shared = { platform: "win32" as const, acl: { otherReaders: () => ["BU"] } };
    const error = await loadDaemonTls({ certFile, keyFile }, shared).then(() => undefined, (thrown: unknown) => thrown);
    expect(error).toBeInstanceOf(TlsKeyUnparsedError);
    const { message } = error as TlsKeyUnparsedError;
    expect(message).toContain(`The TLS private key ${keyFile} ${fault}`);
    expect(message).toContain(`; ${keyFile} can be read by other accounts (BU); a TLS private key must be readable by its owner only: icacls "${keyFile}"`);
    expect(message).not.toContain("\n");
  });

  // A key file that holds no key pairs with no certificate, so beside one others can read only the certificate's own read
  // and check stop the start. Such a certificate stops it with the error it gets beside a private key, never serving this
  // computer alone. No text: the certificate is a path with no file, or the folder, and the error is its read's.
  it.each<[string, string, string, string, string | undefined]>([
    ["empty", "a misspelled path", "", "certt.pem", undefined],
    ["empty", "a folder", "", ".", undefined],
    ["empty", "empty", "", "cert.pem", ""],
    ["empty", "text", "", "cert.pem", "not a certificate\n"],
    ["of text", "a misspelled path", "not a key\n", "certt.pem", undefined],
    ["of text", "a folder", "not a key\n", ".", undefined],
    ["of text", "empty", "not a key\n", "cert.pem", ""],
    ["of text", "text", "not a key\n", "cert.pem", "not a certificate\n"],
  ])("stops the start beside a key file others can read that is %s, for a certificate that is %s, as beside a private key", async (_key, _certificate, keyText, certName, certText) => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-tls-"));
    const keyFile = join(root, "key.pem");
    await writeFile(keyFile, keyText);
    const certFile = join(root, certName);
    if (certText !== undefined) await writeFile(certFile, certText);
    const error = certText === undefined
      ? await readFile(certFile, "utf8").then(() => "read", (thrown: Error) => thrown.message)
      : `The TLS certificate ${certFile} ${certText === "" ? "is empty: it must hold" : "could not be read as"} a PEM X.509 certificate`;
    const shared = { platform: "win32" as const, acl: { otherReaders: () => ["BU"] } };
    const refused = loadDaemonTls({ certFile, keyFile }, shared);
    await expect(refused).rejects.toThrow(error);
    await expect(refused).rejects.not.toBeInstanceOf(TlsKeyUnparsedError);
  });

  it.skipIf(process.platform === "win32")("stops the start at once for a FIFO others can read, never waiting for a writer", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-tls-"));
    const fifo = join(root, "key.pem");
    await promisify(execFile)("mkfifo", ["-m", "0644", fifo]);
    const refused = loadDaemonTls({ certFile: join(root, "cert.pem"), keyFile: fifo });
    await expect(refused).rejects.toThrow(`${fifo} is open to other users (mode 0644)`);
    await expect(refused).rejects.not.toBeInstanceOf(TlsKeyExposedError);
  }, 5_000);

  it("stops the start, with the error a private key gets, for a certificate that would not serve with a key others can read", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-tls-"));
    const { cert, key } = selfSignedCertificate();
    const keyFile = join(root, "key.pem");
    await writeFile(keyFile, key);
    await writeFile(join(root, "cert.pem"), cert);
    await writeFile(join(root, "text.pem"), "not a certificate\n");
    await writeFile(join(root, "other.pem"), selfSignedCertificate().cert);
    const shared = { platform: "win32" as const, acl: { otherReaders: () => ["BU"] } };
    // What reading it gives, as a start with a private key reads it.
    const readError = async (path: string): Promise<string> => await readFile(path, "utf8").then(() => "read", (error: Error) => error.message);
    // A misspelled path and a folder fail to read; a file of text and the key itself hold no certificate; another key's
    // certificate is not this key's. Each is a mistake in the command, which the start names once the key is private.
    const certificates: [string, string][] = [
      [join(root, "certt.pem"), await readError(join(root, "certt.pem"))], [root, await readError(root)],
      [join(root, "text.pem"), `The TLS certificate ${join(root, "text.pem")} could not be read as a PEM X.509 certificate: `],
      [keyFile, `The TLS certificate ${keyFile} could not be read as a PEM X.509 certificate: `], [join(root, "other.pem"), "key values mismatch"],
    ];
    for (const [certFile, error] of certificates) {
      const refused = loadDaemonTls({ certFile, keyFile }, shared);
      await expect(refused).rejects.toThrow(error);
      await expect(refused).rejects.not.toBeInstanceOf(TlsKeyExposedError);
    }
    // A folder's read error names no file: the start names the folder, which main's message beside a private key leaves out.
    await expect(loadDaemonTls({ certFile: root, keyFile }, shared)).rejects.toThrow(`${await readError(root)} '${root}'`);
    // The certificate it would serve with once the key is private: meanwhile it serves this computer alone.
    await expect(loadDaemonTls({ certFile: join(root, "cert.pem"), keyFile }, shared)).rejects.toBeInstanceOf(TlsKeyExposedError);
  });

  it.skipIf(process.platform !== "linux")("stops the start at once, as main does, when another program holds a lease on the key others can read or on its certificate", async ({ skip }) => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-tls-"));
    const { cert, key } = selfSignedCertificate();
    const files = { certFile: join(root, "cert.pem"), keyFile: join(root, "key.pem") };
    await writeFile(files.certFile, cert);
    await writeFile(files.keyFile, key);
    await chmod(files.keyFile, 0o644);
    for (const leased of [files.keyFile, files.certFile]) {
      const lease = await holdLease(leased);
      if (lease !== "held") skip(`python3 could not hold a lease here: ${lease}`);
      // An open that waited for the lease would wait for the 45 s lease-break time (past this test's 5 s timeout) and
      // hold the start past `rerail daemon start`'s 15 s wait. Main refuses the key without waiting on the holder.
      const refused = loadDaemonTls(files);
      await expect(refused).rejects.toThrow(`${files.keyFile} is open to other users (mode 0644)`);
      await expect(refused).rejects.not.toBeInstanceOf(TlsKeyExposedError);
      expect(holdersRun()).toBe(true);
      await endHolders();
    }
  }, 5_000);

  it.skipIf(process.platform !== "win32")("stops the start within seconds, as main does, when another program holds an oplock on the key others can read or on its certificate", async ({ skip }) => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-tls-"));
    const { cert, key } = selfSignedCertificate();
    const files = { certFile: join(root, "cert.pem"), keyFile: join(root, "key.pem") };
    await writeFile(files.certFile, cert);
    await writeFile(files.keyFile, key);
    const shared = { platform: "win32" as const, acl: { otherReaders: () => ["BU"] } };
    for (const held of [files.keyFile, files.certFile]) {
      const oplock = await holdOplock(held);
      if (oplock !== "held") skip(`PowerShell could not hold an oplock here: ${oplock}`);
      // No open skips the wait for an oplock's holder to give up its write cache, and this one never does: the start
      // stops waiting after its bound and refuses the key as main does, which reads only the key's ACL.
      const { error, left } = await refusal(files, shared);
      // The start's own bounds ended its wait (10 s for the Node process that opens the files to start, 2 s for its
      // open), however long that start takes on this machine, never the holder: it still holds the file.
      expect(holdersRun()).toBe(true);
      expect(error).not.toBeInstanceOf(TlsKeyExposedError);
      expect((error as Error).message).toContain(`${files.keyFile} can be read by other accounts (BU); a TLS private key must be readable by its owner only`);
      // It ended the Node process still waiting in the open.
      expect(left).toEqual([]);
      await endHolders();
    }
  }, HOLDING_CASE_MS);

  it.skipIf(process.platform !== "win32")("serves this computer alone, as on a quiet machine, when the Node process that opens a key others can read first is slow to start", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-tls-"));
    const { cert, key } = selfSignedCertificate();
    const files = { certFile: join(root, "cert.pem"), keyFile: join(root, "key.pem") };
    await writeFile(files.certFile, cert);
    await writeFile(files.keyFile, key);
    const shared = { platform: "win32" as const, acl: { otherReaders: () => ["BU"] } };
    // A Node start of 3 s, as a laptop busy with coding agents measured; the files themselves open at once.
    await beforeEachNodeStart("Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 3000);");
    await expect(loadDaemonTls(files, shared)).rejects.toBeInstanceOf(TlsKeyExposedError);
  }, 30_000);

  it.skipIf(process.platform !== "win32")("gives the open of a held key its whole wait from the moment a slow Node process begins it, then refuses as main does", async ({ skip }) => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-tls-"));
    const { cert, key } = selfSignedCertificate();
    const files = { certFile: join(root, "cert.pem"), keyFile: join(root, "key.pem") };
    await writeFile(files.certFile, cert);
    await writeFile(files.keyFile, key);
    const shared = { platform: "win32" as const, acl: { otherReaders: () => ["BU"] } };
    await beforeEachNodeStart("Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 3000);");
    const oplock = await holdOplock(files.keyFile);
    if (oplock !== "held") skip(`PowerShell could not hold an oplock here: ${oplock}`);
    const { error, ms, waits, left } = await refusal(files, shared);
    // The start's own bounds ended its wait, never the holder: it still holds the key.
    expect(holdersRun()).toBe(true);
    expect(error).not.toBeInstanceOf(TlsKeyExposedError);
    // Main's refusal and nothing more: the process began, and its open, not its start, ran out of time.
    expect((error as Error).message).toBe(`${files.keyFile} can be read by other accounts (BU); a TLS private key must be readable by its owner only: icacls "${files.keyFile}" /inheritance:r /grant:r "${userInfo().username}:R"`);
    // 3 s to start, then the 2 s an open gets from the moment the process begins.
    expect(ms).toBeGreaterThanOrEqual(3_000 + 2_000);
    // Its waits for the process to begin, for its open and for its exit, all in the sum `refusal` checks.
    expect(waits).toHaveLength(3);
    expect(left).toEqual([]);
  }, HOLDING_CASE_MS);

  it.skipIf(process.platform !== "win32")("refuses as main does, saying why, and never opens a held key itself, when the Node process that would open it first cannot start or ends first", async ({ skip }) => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-tls-"));
    const { cert, key } = selfSignedCertificate();
    const files = { certFile: join(root, "cert.pem"), keyFile: join(root, "key.pem") };
    await writeFile(files.certFile, cert);
    await writeFile(files.keyFile, key);
    const shared = { platform: "win32" as const, acl: { otherReaders: () => ["BU"] } };
    const oplock = await holdOplock(files.keyFile);
    if (oplock !== "held") skip(`PowerShell could not hold an oplock here: ${oplock}`);
    // A Node path that is there but no program (a folder: its spawn fails, as a gone Node's did before one in its place
    // was looked for, decision 0779), and one that ends before its script runs. An open of the held key in the daemon
    // itself would wait as long as the holder lives, and keep the daemon's process from exiting.
    const broken = join(root, "broken", "node.exe");
    await mkdir(broken, { recursive: true });
    const cannotStart: [string, () => Promise<void>][] = [
      ["could not start", async () => { process.execPath = broken; }],
      ["ended (exit code 3) before it opened them", async () => { await beforeEachNodeStart("process.exit(3);"); }],
    ];
    for (const [why, prepare] of cannotStart) {
      await prepare();
      const { error, left } = await refusal(files, shared);
      process.execPath = originalExecPath;
      // It never opened the held key itself, which would have waited for the holder: it still holds the key.
      expect(holdersRun()).toBe(true);
      expect(error).not.toBeInstanceOf(TlsKeyExposedError);
      expect((error as Error).message).toContain(`${files.keyFile} can be read by other accounts (BU); a TLS private key must be readable by its owner only`);
      // The process's own failure or end gives why; the start's 10 s for it to begin gives another reason.
      expect((error as Error).message).toContain(why);
      expect(left).toEqual([]);
    }
  }, HOLDING_CASE_MS);

  it.skipIf(process.platform !== "win32")("refuses as main does, saying why, once the Node process that would open the key first has not begun within 10 s", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-tls-"));
    const { cert, key } = selfSignedCertificate();
    const files = { certFile: join(root, "cert.pem"), keyFile: join(root, "key.pem") };
    await writeFile(files.certFile, cert);
    await writeFile(files.keyFile, key);
    const shared = { platform: "win32" as const, acl: { otherReaders: () => ["BU"] } };
    const afterHold = join(root, "preload-finished");
    await beforeEachNodeStart(
      `Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, ${HOLD_MS}); require('node:fs').writeFileSync(${JSON.stringify(afterHold)}, '');`,
    );
    const { error, ms, waits, left } = await refusal(files, shared);
    expect(error).not.toBeInstanceOf(TlsKeyExposedError);
    expect((error as Error).message).toContain(`${files.keyFile} can be read by other accounts (BU); a TLS private key must be readable by its owner only`);
    // Only the start's 10 s timer gives this reason: the process had not begun when the timer ran out.
    expect((error as Error).message).toContain("did not start within 10 s");
    // The start gave it the whole 10 s, then ended the child (1 s exit wait) before the preload's `HOLD_MS` wait finished.
    expect(ms).toBeGreaterThanOrEqual(10_000);
    expect(waits).toEqual([10_000, 1_000]);
    expect(existsSync(afterHold)).toBe(false);
    // It ended the process, which on a busy machine may outlast the start's 1 s wait for its exit: `afterEach` waits.
    expect(left).toEqual([]);
  }, HOLDING_CASE_MS);

  it.skipIf(process.platform !== "win32")("never opens a held key or certificate itself, and refuses as main does within its bounds, when a NODE_OPTIONS preload of the person's prints a line holding a d", async ({ skip }) => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-tls-"));
    const { cert, key } = selfSignedCertificate();
    const files = { certFile: join(root, "cert.pem"), keyFile: join(root, "key.pem") };
    await writeFile(files.certFile, cert);
    await writeFile(files.keyFile, key);
    const shared = { platform: "win32" as const, acl: { otherReaders: () => ["BU"] } };
    // Printed by every Node process before its own script, the one that opens the files first included.
    await beforeEachNodeStart("require('node:fs').writeSync(1, 'preload loaded\\n');");
    for (const held of [files.keyFile, files.certFile]) {
      const oplock = await holdOplock(held);
      if (oplock !== "held") skip(`PowerShell could not hold an oplock here: ${oplock}`);
      // An open of the held file in the daemon itself would wait as long as the holder lives, `HOLD_MS`.
      const { error, waits, left } = await refusal(files, shared);
      // The start's own bounds ended its wait, never the holder: it still holds the file.
      expect(holdersRun()).toBe(true);
      expect(error).not.toBeInstanceOf(TlsKeyExposedError);
      expect((error as Error).message).toBe(`${files.keyFile} can be read by other accounts (BU); a TLS private key must be readable by its owner only: icacls "${files.keyFile}" /inheritance:r /grant:r "${userInfo().username}:R"`);
      // Its waits for the process to begin, for its open and for its exit, all in the sum `refusal` checks.
      expect(waits).toHaveLength(3);
      expect(left).toEqual([]);
      await endHolders();
    }
  }, HOLDING_CASE_MS);

  it.skipIf(process.platform !== "win32")("gives the open of a held key its 2 s from the moment the Node process begins, saying nothing more than main, when a NODE_OPTIONS preload of the person's prints a line with no d", async ({ skip }) => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-tls-"));
    const { cert, key } = selfSignedCertificate();
    const files = { certFile: join(root, "cert.pem"), keyFile: join(root, "key.pem") };
    await writeFile(files.certFile, cert);
    await writeFile(files.keyFile, key);
    const shared = { platform: "win32" as const, acl: { otherReaders: () => ["BU"] } };
    await beforeEachNodeStart("require('node:fs').writeSync(1, 'hi\\n');");
    const oplock = await holdOplock(files.keyFile);
    if (oplock !== "held") skip(`PowerShell could not hold an oplock here: ${oplock}`);
    const { error, ms, waits, left } = await refusal(files, shared);
    // The start's own bounds ended its wait, never the holder: it still holds the key.
    expect(holdersRun()).toBe(true);
    expect(error).not.toBeInstanceOf(TlsKeyExposedError);
    // Main's refusal and nothing more: the process began, and its open, not its start, ran out of time.
    expect((error as Error).message).toBe(`${files.keyFile} can be read by other accounts (BU); a TLS private key must be readable by its owner only: icacls "${files.keyFile}" /inheritance:r /grant:r "${userInfo().username}:R"`);
    // The 2 s an open gets.
    expect(ms).toBeGreaterThanOrEqual(2_000);
    // Its waits for the process to begin, for its open and for its exit, all in the sum `refusal` checks.
    expect(waits).toHaveLength(3);
    expect(left).toEqual([]);
    // With the key free, what the preload prints costs nothing: the start serves this computer alone.
    await endHolders();
    await expect(loadDaemonTls(files, shared)).rejects.toBeInstanceOf(TlsKeyExposedError);
  }, HOLDING_CASE_MS);

  it("reads at most a mebibyte of a key others can read and of its certificate, so a huge file gets main's refusal at once", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-tls-"));
    const { cert, key } = selfSignedCertificate();
    const keyFile = join(root, "key.pem");
    const certFile = join(root, "cert.pem");
    await writeFile(keyFile, key);
    await writeFile(certFile, cert);
    const shared = { platform: "win32" as const, acl: { otherReaders: () => ["BU"] } };
    // A real key, then a real certificate, each followed by a hole to 1 GiB: nothing is written, yet a read of the whole
    // file takes seconds. Neither is a file a person serves with, and main refuses the key without reading either.
    for (const [name, pem] of [["key-huge.pem", key], ["cert-huge.pem", cert]] as const) {
      const huge = join(root, name);
      await writeFile(huge, pem);
      await truncate(huge, 1024 ** 3);
      const files = name === "key-huge.pem" ? { certFile, keyFile: huge } : { certFile: huge, keyFile };
      const reads = await countReads(keyFile);
      const refused = loadDaemonTls(files, shared);
      try {
        await expect(refused).rejects.toThrow(`${files.keyFile} can be read by other accounts (BU); a TLS private key must be readable by its owner only`);
        await expect(refused).rejects.not.toBeInstanceOf(TlsKeyExposedError);
      } finally {
        reads.stop();
      }
      // One byte past a mebibyte of the huge file, and for the huge certificate the key before it: never the gigabyte.
      expect(reads.bytes).toBeGreaterThan(1024 ** 2);
      expect(reads.bytes).toBeLessThanOrEqual(1024 ** 2 + 1 + Buffer.byteLength(key));
      await rm(huge);
    }
  }, 30_000);

  it.skipIf(process.platform === "win32")("stops the start at once for a FIFO certificate beside a key others can read", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-tls-"));
    const keyFile = join(root, "key.pem");
    await writeFile(keyFile, selfSignedCertificate().key);
    await chmod(keyFile, 0o644);
    const fifo = join(root, "cert.pem");
    await promisify(execFile)("mkfifo", ["-m", "0644", fifo]);
    // Its read would wait for a writer: it is never read, and the start gets the key's refusal, as it does on main.
    const refused = loadDaemonTls({ certFile: fifo, keyFile });
    await expect(refused).rejects.toThrow(`${keyFile} is open to other users (mode 0644)`);
    await expect(refused).rejects.not.toBeInstanceOf(TlsKeyExposedError);
  }, 5_000);

  it("records in its state file why it serves this computer alone, for rerail status to say", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-tls-"));
    const home = join(root, "home");
    await mkdir(home, { recursive: true });
    process.env.RERAIL_HOME = home;
    const remoteRefused = `${join(root, "key.pem")} can be read by other accounts (BU)`;
    daemons.push(await RerailDaemon.start({
      version: "0.0.0-test", databasePath: join(root, "rerail.sqlite"), workspaceRoot: root, port: 0,
      nativeHealth: () => ({ ok: true, kernelVersion: "1" }), stateFile: join(home, DAEMON_STATE_FILE), remoteRefused,
    }));
    expect(await readDaemonState(join(home, DAEMON_STATE_FILE))).toMatchObject({ url: expect.stringMatching(/^http:\/\/127\.0\.0\.1:\d+\/$/u), remoteRefused });
  });

  it("names a refused key's path in its fix as it is, a `$&` in it too", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-tls-"));
    const { cert, key } = selfSignedCertificate();
    // In a replacement string, `$&` stands for the text replaced.
    await mkdir(join(root, "certs $& keys"));
    const files = { certFile: join(root, "certs $& keys", "cert.pem"), keyFile: join(root, "certs $& keys", "key.pem") };
    await writeFile(files.certFile, cert);
    await writeFile(files.keyFile, key);
    const shared = { platform: "win32" as const, acl: { otherReaders: () => ["BU"] } };
    await expect(loadDaemonTls(files, shared)).rejects.toThrow(`icacls "${files.keyFile}" /inheritance:r`);
  });

  it("answers Rerail's own client over https pinned to the certificate it recorded, and nothing pinned to another", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-tls-"));
    const certificate = selfSignedCertificate();
    const { state } = await startHttps(certificate);
    expect(state.url).toMatch(/^https:\/\/127\.0\.0\.1:\d+\/$/u);
    expect(state.tlsFingerprint256).toBe(certificate.fingerprint256);

    expect(await probeDaemon(state)).toMatchObject({ status: "ok", health: { pid: process.pid } });
    expect(await probeDaemon({ ...state, tlsFingerprint256: selfSignedCertificate().fingerprint256 })).toEqual({ status: "unreachable" });
    const { tlsFingerprint256: _pinned, ...unpinned } = state;
    expect(await probeDaemon(unpinned)).toEqual({ status: "unreachable" });
    // A client trusting only the system's CAs refuses the self-signed certificate: the daemon really speaks TLS.
    await expect(fetch(new URL("/healthz", state.url))).rejects.toThrow();
  });

  it("relays the MCP bridge to an https daemon", async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-daemon-tls-"));
    const { home } = await startHttps(selfSignedCertificate());
    const stdout = new PassThrough();
    const lines: string[] = [];
    stdout.on("data", (chunk: Buffer) => lines.push(...chunk.toString().split("\n").filter(line => line !== "")));
    await runRerailMcpBridge({
      home, cwd: root, stdout, stderr: new PassThrough(),
      input: Readable.from([`${JSON.stringify({ jsonrpc: "2.0", id: 1, method: "ping" })}\n`]),
    });
    expect(lines.map(line => JSON.parse(line) as unknown)).toEqual([{ jsonrpc: "2.0", id: 1, result: {} }]);
  });
});

describe("daemonFetch over https", () => {
  it("sends a request only to the certificate it pins, and nothing, capability included, to another", async () => {
    const certificate = selfSignedCertificate();
    const received: (string | undefined)[] = [];
    const server = createHttpsServer({ cert: certificate.cert, key: certificate.key }, (request, response) => {
      received.push(request.headers["x-rerail-access"] as string | undefined);
      request.resume();
      request.on("end", () => response.writeHead(200, { "content-type": "application/json" }).end(JSON.stringify({ method: request.method })));
    });
    await once(server.listen(0, "127.0.0.1"), "listening");
    try {
      const url = `https://127.0.0.1:${(server.address() as AddressInfo).port}/`;
      const init = { method: "POST", headers: { "x-rerail-access": "capability" }, body: "{}" };

      await expect(daemonFetch({ url, tlsFingerprint256: selfSignedCertificate().fingerprint256 })(new URL("/healthz", url), init)).rejects.toThrow();
      await expect(daemonFetch({ url })(new URL("/healthz", url), init)).rejects.toThrow();
      expect(received).toEqual([]);

      const response = await daemonFetch({ url, tlsFingerprint256: certificate.fingerprint256 })(new URL("/healthz", url), init);
      expect({ status: response.status, body: await response.json() as unknown }).toEqual({ status: 200, body: { method: "POST" } });
      expect(received).toEqual(["capability"]);
    } finally {
      server.closeAllConnections();
      await once(server.close(), "close");
    }
  });
});
