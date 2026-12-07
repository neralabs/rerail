import * as childProcess from "node:child_process";
import { spawn, type ChildProcess, type SpawnOptions } from "node:child_process";
import { randomBytes } from "node:crypto";
import { EventEmitter, once } from "node:events";
import { createServer as createHttpServer } from "node:http";
import { connect, createServer, type AddressInfo, type Socket } from "node:net";
import { appendFileSync, constants, existsSync, mkdirSync, readFileSync, renameSync, rmSync, statSync, writeFileSync, type PathLike, type Stats } from "node:fs";
import * as fileSystem from "node:fs/promises";
import { mkdir, mkdtemp, open, readFile, rm, stat, utimes, writeFile } from "node:fs/promises";
import { homedir, tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath, pathToFileURL } from "node:url";
import { afterEach, beforeEach, describe, expect, expectTypeOf, it, vi } from "vitest";
import { defaultEngineSocketPath, RerailDaemon } from "../../src/daemon/index.js";
import { ENGINE_READER_ANSWER_MS, ENTRY_POINTS, PACKAGE_ROOT } from "../../src/engine/index.js";
import type * as DaemonWaits from "../../src/runtime/daemon/daemon-waits.js";
import {
  type DaemonHealth,
  type DaemonLookup,
  type DaemonMachine,
  type DaemonState,
  type EngineEndpoint,
  type FoundDaemon,
  type NativeLaunch,
  type StartDaemonResult,
  type StartedChild,
  type StopDaemonResult,
  AUTOSTART_CLAIM_FILE,
  AutostartOffError,
  autostartDaemon,
  autostartOff,
  browserOpener,
  DAEMON_ACCESS_HEADER,
  DAEMON_LOG_FILE,
  DAEMON_STATE_FILE,
  DaemonStillStartingError,
  daemonEngineEndpoint,
  daemonMayHold,
  daemonNotRunningMessage,
  dashboardAccessLink,
  daemonUsesPackageRoot,
  ENGINE_ANSWER_WAIT_MS,
  engineEndpointAt,
  findRunningDaemon,
  isUsableEngineSocketPath,
  keepAutostartClaim,
  launchDetached,
  lookupDaemon,
  MACHINE_WITHOUT_ENGINE,
  machineWithoutEngine,
  commandOpeningLine,
  openDashboard,
  openDashboardFromCommand,
  openLinkForCommand,
  dashboardOpenRequest,
  openInBrowser,
  OtherDaemonKeptError,
  processAlive,
  readDaemonState,
  recordedDaemonAlive,
  recordedDaemonStatus,
  recordedDaemonStatusForEvent,
  relaunchDaemon,
  runningDaemonEngineEndpoint,
  startDaemon,
  startDaemonForPackage,
  stillRunningMessage,
  STOP_ANSWERS,
  stopDaemon,
  stopFoundDaemon,
  withStartLock,
} from "../../src/runtime/daemon-control.js";
import { LOCKS_DIR, processStartedAt, trustedProgramOnPath } from "../../src/engine/index.js";
import { enginePipeName, fallbackPipe, isEnginePipe, pipeNameOf, pipeServer, type PipeServerAnswer } from "../../src/runtime/daemon/engine-pipe.js";
import { HOOK_DAEMON_WAIT_MS, START_TIMEOUT_MS } from "../../src/runtime/daemon/daemon-waits.js";
import { readTlsPem } from "../../src/runtime/daemon/tls-startup.js";
import { engineCapabilityProof, type EngineProofAnswer } from "../../src/runtime/daemon/engine-proof.js";
import { ingestEngineEvent } from "../../src/runtime/engine-service.js";
import { DEAD_PID, olderDaemon, until } from "../support/processes/daemon-home.js";
import { type ProbeLaunch, type StartedProbe, runConsoleProbe } from "../support/platform/console-probe.js";
import { fakeMachine } from "../support/platform/daemon-machine.js";
import { MODULE_QUALIFIED_ONLY, withCommandPrefix } from "../support/platform/powershell-commands.js";
import { otherUserPid } from "../support/other-user-pid.js";
import { removeFolder } from "../support/platform/remove-folder.js";

// Spies that call through, so a test can stand a program in for Windows PowerShell, or a stat that moves a file.
vi.mock("node:child_process", { spy: true });
vi.mock("node:fs/promises", { spy: true });
/** How long a start waits (`START_TIMEOUT_MS`), read at each wait: the product's, unless a test sets its own. */
const waits = vi.hoisted(() => ({ startMs: undefined as number | undefined }));
vi.mock("../../src/runtime/daemon/daemon-waits.js", async importOriginal => {
  const actual = await importOriginal<typeof DaemonWaits>();
  return { ...actual, get START_TIMEOUT_MS() { return waits.startMs ?? actual.START_TIMEOUT_MS; } };
});

const originalRerailHome = process.env.RERAIL_HOME;

/** The home lock's holder record naming `pid`, as a daemon that took the lock of `home` writes it. */
async function holdHome(home: string, pid: number): Promise<void> {
  await mkdir(join(home, LOCKS_DIR), { recursive: true });
  await writeFile(join(home, LOCKS_DIR, "daemon.json"), JSON.stringify({ pid }));
}

function stateFor(overrides: Partial<DaemonState>): DaemonState {
  return {
    pid: DEAD_PID,
    host: "127.0.0.1",
    port: 1,
    url: "http://127.0.0.1:1/",
    version: "0.0.0-test",
    databasePath: "/nowhere/rerail.sqlite",
    kernelSocketPath: "/nowhere/engine.sock",
    ui: "dev",
    startedAt: 1,
    packageRoot: "/nowhere/rerail",
    ...overrides,
  };
}

describe("engine service IPC endpoints", () => {
  it("uses a valid per-database Windows named pipe", () => {
    const first = defaultEngineSocketPath(String.raw`C:\work\one\rerail.sqlite`, "win32");
    const second = defaultEngineSocketPath(String.raw`C:\work\two\rerail.sqlite`, "win32");
    expect(first).toMatch(/^\\\\\.\\pipe\\rerail-[a-f0-9]{24}$/u);
    expect(second).not.toBe(first);
    expect(isUsableEngineSocketPath(first, "win32")).toBe(true);
    expect(isUsableEngineSocketPath(String.raw`C:\temp\engine.sock`, "win32")).toBe(false);
  });

  it("knows the pipe the daemon names, and the fallback it moves to, for a Rerail engine's, and nothing else", () => {
    const pipe = defaultEngineSocketPath(String.raw`C:\Users\me\.rerail\rerail.sqlite`, "win32");
    const fallback = fallbackPipe(pipe);
    expect(isEnginePipe(pipeNameOf(pipe))).toBe(true);
    expect(isEnginePipe(pipeNameOf(fallback))).toBe(true);
    expect(isEnginePipe(pipeNameOf(fallback).toUpperCase())).toBe(true);
    expect(isUsableEngineSocketPath(fallback, "win32")).toBe(true);
    expect(fallbackPipe(pipe)).not.toBe(fallback);
    expect(isEnginePipe("rerail-squatted")).toBe(false);
    expect(isEnginePipe(`${pipeNameOf(pipe)}x`)).toBe(false);
  });
});

describe("Rerail daemon control", () => {
  let home: string;
  /**
   * This machine's processes, read by the macOS and Linux rules: the states these tests record name a Unix socket,
   * which a Windows lookup refuses, and no engine pipe. The Windows rules have their own tests below.
   */
  const posix = fakeMachine("linux", { kill: (pid, signal) => process.kill(pid, signal) });

  beforeEach(async () => {
    home = await mkdtemp(join(tmpdir(), "rerail-home-"));
    process.env.RERAIL_HOME = join(home, "catalog-home");
  });

  afterEach(async () => {
    waits.startMs = undefined;
    if (originalRerailHome === undefined) delete process.env.RERAIL_HOME;
    else process.env.RERAIL_HOME = originalRerailHome;
    await removeFolder(home);
  });

  it("treats a missing or malformed state file as no daemon", async () => {
    const stateFile = join(home, DAEMON_STATE_FILE);
    expect(await readDaemonState(stateFile)).toBeUndefined();
    await writeFile(stateFile, "{not json");
    expect(await readDaemonState(stateFile)).toBeUndefined();
    await writeFile(stateFile, JSON.stringify({ pid: "1" }));
    expect(await readDaemonState(stateFile)).toBeUndefined();
    expect(await findRunningDaemon(home)).toBeUndefined();
  });

  // Signal 0 answers for a pid of 0 or below (a process group; on Windows 0 is the caller), and a start of Infinity, which
  // JSON.parse makes of 1e400, comes after every process's start: either makes whatever holds the pid read as the daemon.
  it.each([
    ["a pid of 0", `"pid":${DEAD_PID}`, `"pid":0`],
    ["a pid below 0", `"pid":${DEAD_PID}`, `"pid":-1`],
    ["a start of Infinity", `"startedAt":1`, `"startedAt":1e400`],
    ["a start of -Infinity", `"startedAt":1`, `"startedAt":-1e400`],
    ["a start of 0", `"startedAt":1`, `"startedAt":0`],
  ])("takes a state file with %s for no record", async (_what, field, written) => {
    const stateFile = join(home, DAEMON_STATE_FILE);
    // The state names a Unix socket, which only a macOS or Linux reader takes.
    const state = stateFor({});
    await writeFile(stateFile, JSON.stringify(state));
    expect(await readDaemonState(stateFile, "linux")).toEqual(state);
    await writeFile(stateFile, JSON.stringify(state).replace(field, written));
    expect(await readDaemonState(stateFile, "linux")).toBeUndefined();
  });

  it("removes a stale state file whose process is gone", async () => {
    const stateFile = join(home, DAEMON_STATE_FILE);
    await writeFile(stateFile, JSON.stringify(stateFor({})));
    expect(processAlive(DEAD_PID)).toBe(false);
    expect(await findRunningDaemon(home, posix)).toBeUndefined();
    expect(existsSync(stateFile)).toBe(false);
    expect(await stopDaemon(home, posix)).toBe("not-running");
  });

  const foreignPid = otherUserPid();
  it.runIf(foreignPid !== undefined)("treats a state file whose pid another OS user runs as stale, and never sends it the capability", async () => {
    const stateFile = join(home, DAEMON_STATE_FILE);
    await writeFile(stateFile, JSON.stringify(stateFor({ pid: foreignPid!, accessToken: "secret-capability" })));
    const probe = vi.fn(async () => Response.json({ status: "ok", pid: foreignPid }));
    vi.stubGlobal("fetch", probe);
    try {
      expect(processAlive(foreignPid!)).toBe(true);
      expect(await lookupDaemon(home)).toEqual({ status: "absent" });
      expect(probe).not.toHaveBeenCalled();
      expect(existsSync(stateFile)).toBe(false);
    } finally {
      vi.unstubAllGlobals();
    }
  });

  // Inside a macOS Seatbelt sandbox signal 0 to this user's own daemon answers EPERM, as to another user's process: a
  // lookup that read EPERM as another user's deleted a live daemon's daemon.json. The engine's proof tells them apart.
  it.runIf(process.platform !== "win32")("keeps the daemon a sandbox may not signal once its engine proves the capability", async () => {
    const daemon = await RerailDaemon.start({
      version: "0.0.0-test",
      databasePath: join(home, "rerail.sqlite"),
      workspaceRoot: home,
      port: 0,
      nativeHealth: () => ({ ok: true, kernelVersion: "1" }),
    });
    const sandboxed = fakeMachine("darwin", {
      kill: () => {
        throw Object.assign(new Error("kill EPERM"), { code: "EPERM" });
      },
      capabilityProof: engineCapabilityProof,
    });
    try {
      const stateFile = join(home, DAEMON_STATE_FILE);
      const state = daemon.state();
      await writeFile(stateFile, JSON.stringify(state));
      expect(await recordedDaemonAlive(state, sandboxed)).toBe(true);
      expect(await lookupDaemon(home, sandboxed)).toMatchObject({ status: "running", state: { pid: process.pid }, health: { pid: process.pid } });
      expect(existsSync(stateFile)).toBe(true);

      // A record whose capability the engine does not hold is another's, and its URL is never sent one.
      const probe = vi.fn(async () => Response.json({ status: "ok", pid: process.pid }));
      vi.stubGlobal("fetch", probe);
      await writeFile(stateFile, JSON.stringify({ ...state, accessToken: "another-capability" }));
      expect(await lookupDaemon(home, sandboxed)).toEqual({ status: "absent" });
      expect(probe).not.toHaveBeenCalled();
      expect(existsSync(stateFile)).toBe(false);
    } finally {
      vi.unstubAllGlobals();
      await daemon.close();
    }
  });

  it("ignores a state file whose listener belongs to a different process", async () => {
    const daemon = await RerailDaemon.start({
      version: "0.0.0-test",
      databasePath: join(home, "rerail.sqlite"),
      workspaceRoot: home,
      port: 0,
      nativeHealth: () => ({ ok: true, kernelVersion: "1" }),
    });
    try {
      // The recorded pid is alive (this test process) but the listener reports process.pid as well,
      // so use the parent pid: alive, yet not the pid the daemon answers with.
      const stateFile = join(home, DAEMON_STATE_FILE);
      await writeFile(stateFile, JSON.stringify(stateFor({ pid: process.ppid, url: daemon.url, port: daemon.port, accessToken: daemon.state().accessToken! })));
      expect(await findRunningDaemon(home, posix)).toBeUndefined();
      expect(existsSync(stateFile)).toBe(false);
    } finally {
      await daemon.close();
    }
  });

  it("keeps the state file when the home's daemon stops answering, and refuses to start over it", async () => {
    // A closed port with a live pid that holds the home: this process is alive, nothing listens on the recorded URL.
    const stateFile = join(home, DAEMON_STATE_FILE);
    const state = stateFor({ pid: process.pid, url: "http://127.0.0.1:1/" });
    await writeFile(stateFile, JSON.stringify(state));
    await holdHome(home, process.pid);
    const holding = { ...posix, homeDaemonLockHeld: () => true };
    expect(await lookupDaemon(home, holding)).toEqual({ status: "unresponsive", state });
    expect(existsSync(stateFile)).toBe(true);
    expect(await findRunningDaemon(home, holding)).toBeUndefined();
    expect(existsSync(stateFile)).toBe(true);
    await expect(startDaemon({ home, packageRoot: "/nowhere/rerail" }, { dev: true }, holding))
      .rejects.toThrow(/alive but not answering/);
    expect(await withStartLock(home, async () => "the start lock is free")).toBe("the start lock is free");
  });

  /**
   * The home lock's holder record naming `pid` as a daemon still in its start writes it, with `logOffset`, where its
   * output starts in the log, when given.
   */
  async function holdHomeStarting(pid: number, logOffset?: number): Promise<void> {
    await mkdir(join(home, LOCKS_DIR), { recursive: true });
    await writeFile(join(home, LOCKS_DIR, "daemon.json"), JSON.stringify({ pid, starting: true, logOffset }));
  }

  /**
   * A daemon of this process's pid that daemon.json records, with `state` over what it says, and that holds the home in
   * its start (`holdHomeStarting`): its health answers 503, as one in its start does not answer, until `answer(pid)`,
   * after which daemon.json names `pid`, this process's unless given, and its health answers as `pid`. `port`: the one
   * daemon.json records.
   */
  async function recordedStartingDaemon(state: Partial<DaemonState> = {}): Promise<{ answer: (pid?: number) => void; close: () => void; port: number }> {
    let answers: number | undefined;
    const server = createHttpServer((_request, response) => {
      response.writeHead(answers === undefined ? 503 : 200, { "content-type": "application/json" });
      response.end(JSON.stringify({ status: "ok", pid: answers ?? process.pid }));
    });
    server.listen(0, "127.0.0.1");
    await once(server, "listening");
    const { port } = server.address() as AddressInfo;
    const record = (pid: number): void => writeFileSync(join(home, DAEMON_STATE_FILE), JSON.stringify(stateFor({ pid, url: `http://127.0.0.1:${port}/`, port, ...state })));
    record(process.pid);
    await holdHomeStarting(process.pid);
    return {
      answer: (pid = process.pid) => {
        record(pid);
        answers = pid;
      },
      close: () => server.close(),
      port,
    };
  }

  /** The home's lock as a daemon that takes it between a start's looks: free for the first `free` asks, held after. */
  function lockTakenAfter(free: number): () => boolean {
    let asks = 0;
    return () => (asks += 1) > free;
  }

  // A daemon still in its start, recorded and not answering yet, used to fail a start beside it after one 2 s probe,
  // named as a daemon that does not answer. The record beside the home's lock now says it is starting.
  it("waits for a recorded daemon still in its start, and finds it running once its start is over", async () => {
    const daemon = await recordedStartingDaemon();
    try {
      const holding = { ...posix, homeDaemonLockHeld: () => true };
      const told: number[] = [];
      const onWaiting = (pid: number): void => {
        told.push(pid);
        daemon.answer();
        writeFileSync(join(home, LOCKS_DIR, "daemon.json"), JSON.stringify({ pid: process.pid }));
      };
      const result = await startDaemon({ home, packageRoot: "/nowhere/rerail", onWaiting }, { dev: true }, holding);
      expect(result).toMatchObject({ started: false, daemon: { state: { pid: process.pid } } });
      expect(told).toEqual([process.pid]);
    } finally {
      daemon.close();
    }
  });

  // The start a hook makes before it sends its settings, which replaces a daemon of another package, waits as the plain
  // start does.
  it("waits, in the start that replaces another package's daemon, for a daemon still in its start, and uses it once it answers", async () => {
    const daemon = await recordedStartingDaemon();
    try {
      const holding = { ...posix, homeDaemonLockHeld: () => true };
      const told: number[] = [];
      const onWaiting = (pid: number): void => {
        told.push(pid);
        daemon.answer();
      };
      const result = await startDaemonForPackage({ home, packageRoot: "/nowhere/rerail", onWaiting }, { dev: true }, holding);
      expect(result).toMatchObject({ started: false, daemon: { state: { pid: process.pid } } });
      expect(told).toEqual([process.pid]);
    } finally {
      daemon.close();
    }
  });

  // A record that still says starting, as a daemon that could not rewrite it at the end of its start leaves, kept every
  // start waiting beside a daemon that served.
  it("takes a daemon that daemon.json names and that answers for running, though its record still says it is starting", async () => {
    const daemon = await recordedStartingDaemon();
    try {
      daemon.answer();
      const told: number[] = [];
      const holding = { ...posix, homeDaemonLockHeld: () => true };
      const result = await startDaemon({ home, packageRoot: "/nowhere/rerail", onWaiting: pid => void told.push(pid) }, { dev: true }, holding);
      expect(result).toMatchObject({ started: false, daemon: { state: { pid: process.pid } } });
      expect(told).toEqual([]);
    } finally {
      daemon.close();
    }
  });

  // A hook's start gave up on a daemon still in its start at the hook's deadline, sooner than it waited for the daemon
  // it launched. It now waits as long as any start waits for its own launch, then leaves the daemon running.
  it("waits for a daemon still in its start as long as a start waits for its own launch, past a hook's deadline, then leaves it running", async () => {
    waits.startMs = 1_000;
    await holdHomeStarting(DEAD_PID);
    const machine = fakeMachine("linux", { env: { RERAIL_HOME: home }, kill: () => true, homeDaemonLockHeld: () => true });
    const begun = Date.now();
    await expect(daemonEngineEndpoint(true, begun + 200, machine))
      .rejects.toThrow(`Rerail daemon (pid ${DEAD_PID}) has not answered within 1s and may still be starting; this start leaves it running.`);
    expect(Date.now() - begun).toBeGreaterThanOrEqual(1_000);
    expect(JSON.parse(readFileSync(join(home, LOCKS_DIR, "daemon.json"), "utf8"))).toEqual({ pid: DEAD_PID, starting: true });
  });

  /** `kill` on a machine where every pid runs, DEAD_PID until `gone()` says it has exited. */
  function deadPidRunsUntil(gone: () => boolean): (pid: number) => true {
    return pid => {
      if (pid === DEAD_PID && gone()) throw Object.assign(new Error("kill ESRCH"), { code: "ESRCH" });
      return true;
    };
  }

  /** A `spawn` whose every launch is a daemon of pid 4242, noted in `launched`, that `act` makes go on as it launches. */
  function launchesOf(launched: number[], act: (child: EventEmitter) => void): () => StartedChild {
    return () => {
      const child = Object.assign(new EventEmitter(), { pid: 4242, unref() {} });
      launched.push(child.pid);
      act(child);
      return child;
    };
  }

  /** The health of a daemon past its start that answers as `pid`, with `record()`, which writes the daemon.json naming it. */
  async function answeringHealth(pid: number): Promise<{ record: () => void; close: () => void }> {
    const server = createHttpServer((_request, response) => {
      response.writeHead(200, { "content-type": "application/json" });
      response.end(JSON.stringify({ status: "ok", pid }));
    });
    server.listen(0, "127.0.0.1");
    await once(server, "listening");
    const { port } = server.address() as AddressInfo;
    return {
      record: () => writeFileSync(join(home, DAEMON_STATE_FILE), JSON.stringify(stateFor({ pid, url: `http://127.0.0.1:${port}/`, port }))),
      close: () => server.close(),
    };
  }

  const noSqliteRepair = async (root: string): Promise<{ prefix: string; rebuilt: boolean }> => ({ prefix: root, rebuilt: false });

  /** The daemon a TLS start launched, as Node's spawn gives it: the notices the start sent it and the signals. */
  function tlsChild() {
    const notices: unknown[] = [];
    const signals: string[] = [];
    const child = Object.assign(new EventEmitter(), {
      pid: 4242,
      unref() {},
      send(notice: unknown, done: (error: Error | null) => void) {
        notices.push(notice);
        done(null);
      },
      kill(signal: "SIGKILL") {
        signals.push(signal);
        setImmediate(() => child.emit("exit", null, signal));
      },
    });
    return { child, notices, signals };
  }

  /**
   * A machine whose spawn launches `child`, which records itself as the home's daemon in its start when `recorded`, and
   * how many looks the start has taken for its daemon: each look reads the machine's platform right after the clock.
   */
  function tlsMachine(child: StartedChild & { pid: number }, recorded: boolean): { machine: DaemonMachine; looks: () => number } {
    let holdsHome = false;
    let looks = 0;
    const spawn = (): StartedChild => {
      if (recorded) writeFileSync(join(home, LOCKS_DIR, "daemon.json"), JSON.stringify({ pid: child.pid, starting: true }));
      holdsHome = recorded;
      return child;
    };
    const machine = fakeMachine("linux", { kill: () => true, homeDaemonLockHeld: () => holdsHome, spawn });
    Object.defineProperty(machine, "platform", { get: () => { looks++; return "linux"; } });
    return { machine, looks: () => looks };
  }

  const tlsStart = (certFile: string) => ({ dev: true, tls: { certFile, keyFile: join(home, "key.pem") } });
  const tlsControl = () => ({ home, packageRoot: "/nowhere/rerail", ensureSqlite: noSqliteRepair });

  /**
   * Waits on real timers, about 3 s at most, until `fact` holds, and fails the case when it never does. Never vi.waitFor
   * or `until` while Date is faked: vi.waitFor moves the faked clock forward at each look, so the start would read a
   * later clock than the case set, and `until` reads the faked clock for its own limit, which never comes.
   */
  async function untilOnRealTimers(fact: () => boolean, what: string): Promise<void> {
    for (let looks = 0; looks < 300; looks++) {
      if (fact()) return;
      await delay(10);
    }
    throw new Error(`${what}: still not true after about 3 s`);
  }

  /** How `started` ended, or "still waiting" after about 3 s, so a case ends while its clock is still faked. */
  async function endedWithin(started: Promise<unknown>): Promise<unknown> {
    return await Promise.race([started.then(() => "started", (error: unknown) => error), delay(3_000, "still waiting")]);
  }

  /** An error whose message names each of `facts`, however its sentences word them and whatever they advise. */
  function expectNamed(failure: unknown, facts: readonly string[]): void {
    expect(failure).toBeInstanceOf(Error);
    for (const fact of facts) expect((failure as Error).message).toContain(fact);
  }

  // Date alone is faked and moved only by the case, as for the file's other start deadlines: the start sleeps on Node's
  // own timers, which fake timers do not reach. A look the start takes after the case moved its clock proves the start
  // read that clock before the case checks the signals, so a deadline a millisecond early or any time late fails it.
  it.each([true, false])("ends the daemon this start launched at its deadline, never before, while it still waits to open a TLS FIFO (holder recorded: %s)", async recorded => {
    const certFile = join(home, "cert.fifo");
    const { child, notices, signals } = tlsChild();
    const { machine, looks } = tlsMachine(child, recorded);
    vi.useFakeTimers({ toFake: ["Date"], now: Date.now() });
    try {
      const launched = Date.now();
      const started = startDaemon(tlsControl(), tlsStart(certFile), machine);
      void started.catch(() => undefined);
      await untilOnRealTimers(() => child.listenerCount("message") === 1, "the start listens to its daemon");
      child.emit("message", { waiting: [certFile] });
      expect(notices).toEqual(["rerail-tls-recorded"]);
      vi.setSystemTime(launched + START_TIMEOUT_MS - 1);
      const before = looks();
      await untilOnRealTimers(() => looks() > before, "the start looks again a millisecond before its deadline");
      expect(signals).toEqual([]);
      vi.setSystemTime(launched + START_TIMEOUT_MS);
      await untilOnRealTimers(() => signals.length > 0, "the start signals its daemon at its deadline");
      expect(signals).toEqual(["SIGKILL"]);
      expectNamed(await endedWithin(started), ["pid 4242", certFile, "waiting for a writer", "ended it"]);
    } finally {
      vi.useRealTimers();
    }
  });

  it("tells a daemon that reaches its TLS FIFOs after the start's deadline that it has passed, and leaves it to end itself", async () => {
    const certFile = join(home, "cert.fifo");
    const { child, notices, signals } = tlsChild();
    const { machine } = tlsMachine(child, false);
    vi.useFakeTimers({ toFake: ["Date"], now: Date.now() });
    try {
      const launched = Date.now();
      const started = startDaemon(tlsControl(), tlsStart(certFile), machine);
      void started.catch(() => undefined);
      await untilOnRealTimers(() => child.listenerCount("message") === 1, "the start listens to its daemon");
      vi.setSystemTime(launched + START_TIMEOUT_MS);
      expect(await endedWithin(started)).toBeInstanceOf(DaemonStillStartingError);
    } finally {
      vi.useRealTimers();
    }
    child.emit("message", { waiting: [certFile] });
    expect(notices).toEqual(["rerail-tls-deadline"]);
    expect(signals).toEqual([]);
  });

  it("leaves running a daemon whose TLS FIFOs opened before the start's deadline", async () => {
    const certFile = join(home, "cert.fifo");
    const { child, signals } = tlsChild();
    const { machine } = tlsMachine(child, false);
    vi.useFakeTimers({ toFake: ["Date"], now: Date.now() });
    try {
      const launched = Date.now();
      const started = startDaemon(tlsControl(), tlsStart(certFile), machine);
      void started.catch(() => undefined);
      await untilOnRealTimers(() => child.listenerCount("message") === 1, "the start listens to its daemon");
      child.emit("message", { waiting: [certFile] });
      child.emit("message", "rerail-tls-opened");
      vi.setSystemTime(launched + START_TIMEOUT_MS);
      expect(await endedWithin(started)).toBeInstanceOf(DaemonStillStartingError);
    } finally {
      vi.useRealTimers();
    }
    expect(signals).toEqual([]);
  });

  describe.skipIf(process.platform === "win32")("a TLS FIFO the daemon reads in its start", () => {
    /**
     * How `read` settles, opening `fifo` for writing and closing it again whenever a reader waits there, so that a read
     * which opened the FIFO ends too (with nothing read) and the case never hangs; and whether a reader was ever seen.
     */
    async function settledBeside(read: Promise<unknown>, fifo: string): Promise<{ settled: PromiseSettledResult<unknown>; readerSeen: boolean }> {
      let settled: PromiseSettledResult<unknown> | undefined;
      let readerSeen = false;
      const done = read.then(value => { settled = { status: "fulfilled", value }; }, (reason: unknown) => { settled = { status: "rejected", reason }; });
      while (settled === undefined) {
        const writer = await open(fifo, constants.O_WRONLY | constants.O_NONBLOCK).catch(() => undefined);
        readerSeen ||= writer !== undefined;
        await writer?.close();
        await Promise.race([done, delay(10)]);
      }
      return { settled, readerSeen };
    }

    // As Node's channel does: a closed one calls back with an error and sends nothing; an open one may close unanswered.
    const answers = {
      "answers that its deadline has passed": (launcher: EventEmitter, done: (error: Error | null) => void) => {
        done(null);
        setImmediate(() => launcher.emit("message", "rerail-tls-deadline"));
      },
      "has gone": (_launcher: EventEmitter, done: (error: Error | null) => void) => {
        process.nextTick(done, new Error("Channel closed"));
      },
      "closes its channel before it answers": (launcher: EventEmitter, done: (error: Error | null) => void) => {
        done(null);
        setImmediate(() => launcher.emit("disconnect"));
      },
    };

    it.each(Object.keys(answers) as (keyof typeof answers)[])("is never opened once the start that launched the daemon %s", async how => {
      const fifo = join(home, "cert.fifo");
      const keyFile = join(home, "key.pem");
      childProcess.execFileSync("mkfifo", ["-m", "0600", fifo]);
      await writeFile(keyFile, "key", { mode: 0o600 });
      const launcher = Object.assign(new EventEmitter(), {
        connected: how !== "has gone",
        send(_notice: unknown, done: (error: Error | null) => void) {
          answers[how](launcher, done);
        },
      });
      const { settled, readerSeen } = await settledBeside(readTlsPem(fifo, keyFile, launcher), fifo);
      expect(settled).toMatchObject({ status: "rejected" });
      expectNamed((settled as PromiseRejectedResult).reason, [fifo, "stopped waiting"]);
      expect(readerSeen).toBe(false);
    });

    // The path is a file when the daemon checks it and a FIFO when it opens it: the check's stat moves one there. A read
    // that met the FIFO as a file would wait for a writer its start was never told of.
    it.each(["certificate", "private key"])("refuses a TLS %s that became a FIFO after the daemon checked it, naming it", async input => {
      const certFile = join(home, "cert.pem");
      const keyFile = join(home, "key.pem");
      const fifo = join(home, "moved.fifo");
      await writeFile(certFile, "cert");
      await writeFile(keyFile, "key", { mode: 0o600 });
      childProcess.execFileSync("mkfifo", ["-m", "0600", fifo]);
      const changed = input === "certificate" ? certFile : keyFile;
      const checkThenMove = async (path: PathLike): Promise<Stats> => {
        const info = statSync(path);
        if (path === changed) renameSync(fifo, changed);
        return info;
      };
      // stat's overloads for bigint results are never asked for here.
      const checked = vi.spyOn(fileSystem, "stat").mockImplementation(checkThenMove as typeof fileSystem.stat);
      try {
        const { settled } = await settledBeside(readTlsPem(certFile, keyFile, Object.assign(new EventEmitter(), { connected: true })), changed);
        expect(settled).toMatchObject({ status: "rejected" });
        expectNamed((settled as PromiseRejectedResult).reason, [changed, "named pipe"]);
      } finally {
        checked.mockRestore();
      }
    });
  });

  // A daemon that took the home between a start's looks, before it wrote daemon.json, failed the start once the wait for
  // it to record itself was over, or was started beside. The start waits for it. One that exits in its start failed the
  // start with its log, where a start in a home with none launches a daemon of its own package and options: a hook's
  // start beside another package's daemon that fails in its start is the case that launch cures. The start looks again
  // under the lock once the daemon it found exits, and launches one.
  it.each([
    ["a start, the home taken while it waits for a holder to record itself", 1, startDaemon],
    ["a start, the home taken after it found no holder", 2, startDaemon],
    ["a hook's start, which replaces another package's daemon", 1, startDaemonForPackage],
  ])("%s: waits for the daemon in its start, and once it exits before it wrote daemon.json launches one of its own", async (_start, free, start) => {
    waits.startMs = 1_000;
    await holdHomeStarting(DEAD_PID);
    let gone = false;
    const own = await answeringHealth(4242);
    const launched: number[] = [];
    const spawn = launchesOf(launched, () => own.record());
    const machine = fakeMachine("linux", { kill: deadPidRunsUntil(() => gone), homeDaemonLockHeld: lockTakenAfter(free), spawn });
    const told: number[] = [];
    const onWaiting = (pid: number): void => {
      told.push(pid);
      gone = true;
    };
    try {
      const result = await start({ home, packageRoot: "/nowhere/rerail", onWaiting, ensureSqlite: noSqliteRepair }, { dev: true }, machine);
      expect(result).toMatchObject({ started: true, daemon: { state: { pid: 4242 } } });
      expect(told).toEqual([DEAD_PID]);
      expect(launched).toEqual([4242]);
    } finally {
      own.close();
    }
  });

  // The daemon a start launches once the one it found in its start has exited fails as any launch does: once, with what
  // it wrote to the log since its launch, none of the found daemon's lines.
  it("fails once, with its own launch's log, when the daemon it launched after a found one exited fails too", async () => {
    waits.startMs = 1_000;
    const log = join(home, DAEMON_LOG_FILE);
    await writeFile(log, "rerail daemon: the found daemon's failure\n");
    await holdHomeStarting(DEAD_PID, 0);
    let gone = false;
    const launched: number[] = [];
    const spawn = launchesOf(launched, child => {
      appendFileSync(log, "rerail daemon: this start's daemon's failure\n");
      setImmediate(() => child.emit("exit", 3, null));
    });
    const machine = fakeMachine("linux", { kill: deadPidRunsUntil(() => gone), homeDaemonLockHeld: () => true, spawn });
    const onWaiting = (): void => {
      gone = true;
    };
    await expect(startDaemon({ home, packageRoot: "/nowhere/rerail", onWaiting, ensureSqlite: noSqliteRepair }, { dev: true }, machine))
      .rejects.toThrow(new Error("Rerail daemon exited with code 3 before it was ready:\nrerail daemon: this start's daemon's failure"));
    expect(launched).toEqual([4242]);
  });

  // A found daemon still silent at the end of the wait is left running, and the start shows what it wrote to the log from
  // where its record says its output starts: a notice it wrote before this start found it, none of an earlier run's
  // lines. A record whose place is no place a read can start from, as only a hand-edited one holds, made the start show
  // none of the log, since the read failed: the log is shown from its beginning.
  const earlierRun = "rerail daemon: an earlier run's failure\n";
  it.each([
    ["the place its output starts at", Buffer.byteLength(earlierRun), "rerail daemon: this daemon's notice"],
    ["a negative place", -10, `${earlierRun}rerail daemon: this daemon's notice`],
    ["a fractional place", 0.5, `${earlierRun}rerail daemon: this daemon's notice`],
  ])("leaves a found daemon silent at the end of the wait running, and shows its log from %s in its record", async (_place, logOffset, shown) => {
    waits.startMs = 1_000;
    const log = join(home, DAEMON_LOG_FILE);
    await writeFile(log, `${earlierRun}rerail daemon: this daemon's notice\n`);
    await holdHomeStarting(DEAD_PID, logOffset);
    const machine = fakeMachine("linux", { kill: () => true, homeDaemonLockHeld: () => true });
    await expect(startDaemon({ home, packageRoot: "/nowhere/rerail" }, { dev: true }, machine)).rejects.toThrow(new DaemonStillStartingError(
      `Rerail daemon (pid ${DEAD_PID}) has not answered within 1s and may still be starting; this start leaves it running. `
      + `Once it answers, rerail status shows it running. See ${log}:\n${shown}`,
      DEAD_PID,
    ));
  });

  // A launcher that found a daemon in its start ended its autostart claim before it waited for that daemon, so each
  // hook that found no daemon.json meanwhile launched one more start.
  it("keeps its launcher's autostart claim while it waits for a daemon still in its start, and ends it with the start", async () => {
    const daemon = await recordedStartingDaemon();
    const claim = join(home, AUTOSTART_CLAIM_FILE);
    // The claim names its launcher, here this process, which runs the start.
    await writeFile(claim, String(process.pid));
    try {
      const claimed: string[] = [];
      const onWaiting = (): void => {
        claimed.push(existsSync(claim) ? readFileSync(claim, "utf8") : "gone");
        daemon.answer();
      };
      await startDaemon({ home, packageRoot: "/nowhere/rerail", onWaiting }, { dev: true }, { ...posix, homeDaemonLockHeld: () => true });
      expect(claimed).toEqual([String(process.pid)]);
      expect(existsSync(claim)).toBe(false);
    } finally {
      daemon.close();
    }
  });

  // The start a hook makes before it sends its settings replaces a running daemon of another package. One found in its
  // start that answers as another package's is replaced the same way, once it answers, never used. Each launches the
  // replacement to try the port the replaced daemon had first, so a dashboard link shown for that daemon still answers,
  // and to go on as its own port says where that one cannot be had: a hook's start names none, so the daemon then takes
  // the one it remembers, and OMP's and Pi's attach takes any.
  it.each([
    ["a hook's start, which names no port", {}, "unset"],
    ["OMP's and Pi's attach, which takes any port", { port: 0 }, "0"],
  ])("%s: replaces a daemon of another package found in its start once it answers, as it replaces a running one", async (_start, port, portArgument) => {
    const daemon = await recordedStartingDaemon({ packageRoot: "/older/rerail" });
    let stopped = false;
    const signals: string[] = [];
    const kill = (pid: number, signal?: string | number): true => {
      if (pid === process.pid && stopped) throw Object.assign(new Error("kill ESRCH"), { code: "ESRCH" });
      if (signal === "SIGTERM") signals.push(`${pid} ${signal}`);
      stopped ||= signal === "SIGTERM";
      return true;
    };
    const launched: string[] = [];
    const launch = (_command: string, args: readonly string[]): StartedChild => {
      const child = Object.assign(new EventEmitter(), { pid: 4242, unref() {} });
      const value = (flag: string): string => (args.includes(flag) ? args[args.indexOf(flag) + 1]! : "unset");
      launched.push(`${child.pid} --port ${value("--port")} --prefer-port ${value("--prefer-port")}`);
      setImmediate(() => child.emit("exit", 3, null));
      return child;
    };
    const machine = fakeMachine("linux", { kill, homeDaemonLockHeld: () => !stopped, spawn: launch });
    const control = { home, packageRoot: "/nowhere/rerail", onWaiting: () => daemon.answer(), ensureSqlite: async (root: string) => ({ prefix: root, rebuilt: false }) };
    try {
      await expect(startDaemonForPackage(control, { dev: true, ...port }, machine)).rejects.toThrow("Rerail daemon exited with code 3 before it was ready");
      expect(signals).toEqual([`${process.pid} SIGTERM`]);
      expect(launched).toEqual([`4242 --port ${portArgument} --prefer-port ${daemon.port}`]);
    } finally {
      daemon.close();
    }
  });

  // A start looks again once the daemon it found in its start answers, and waits for one in its start that look finds,
  // but for no more: daemons that take the home one after another cannot keep it waiting.
  it("waits for one more daemon found in its start once the first answers, and for no third", async () => {
    const daemon = await recordedStartingDaemon();
    const following = [process.pid + 1, process.pid + 2];
    const told: number[] = [];
    const onWaiting = (pid: number): void => {
      told.push(pid);
      daemon.answer(pid);
      // By the next look another daemon holds the home in its start, while one follows.
      const next = following.shift();
      writeFileSync(join(home, LOCKS_DIR, "daemon.json"), JSON.stringify(next === undefined ? { pid } : { pid: next, starting: true }));
    };
    try {
      const result = await startDaemon({ home, packageRoot: "/nowhere/rerail", onWaiting }, { dev: true }, fakeMachine("linux", { kill: () => true, homeDaemonLockHeld: () => true }));
      expect(told).toEqual([process.pid, process.pid + 1]);
      expect(result).toMatchObject({ started: false, daemon: { state: { pid: process.pid + 1 } } });
    } finally {
      daemon.close();
    }
  });

  // The second wait is the last: a daemon of another process that the look under the lock finds in its start, once the
  // first one found exited, fails the start by its exit, with what it wrote to the log from where its own record says its
  // output starts, a notice before the start found it included, and the start launches no daemon of its own.
  it("fails with its own log when a second daemon found in its start, after the first exited, exits too, and launches none", async () => {
    waits.startMs = 1_000;
    const log = join(home, DAEMON_LOG_FILE);
    await writeFile(log, "rerail daemon: the first found daemon's failure\n");
    await holdHomeStarting(DEAD_PID, 0);
    const second = DEAD_PID - 1;
    const told: number[] = [];
    const onWaiting = (pid: number): void => {
      told.push(pid);
      if (pid !== DEAD_PID) return;
      // As the first exits, another process's daemon takes the home in its start and writes a notice past its record's place.
      writeFileSync(join(home, LOCKS_DIR, "daemon.json"), JSON.stringify({ pid: second, starting: true, logOffset: statSync(log).size }));
      appendFileSync(log, "rerail daemon: the second found daemon's notice\n");
    };
    // Each daemon runs until the start says it waits for it, and has exited from then on.
    const kill = (pid: number): true => {
      if (told.includes(pid)) throw Object.assign(new Error("kill ESRCH"), { code: "ESRCH" });
      return true;
    };
    const launched: number[] = [];
    const machine = fakeMachine("linux", { kill, homeDaemonLockHeld: () => true, spawn: launchesOf(launched, () => undefined) });
    await expect(startDaemon({ home, packageRoot: "/nowhere/rerail", onWaiting, ensureSqlite: noSqliteRepair }, { dev: true }, machine))
      .rejects.toThrow(new Error(`Rerail daemon (pid ${second}) exited before it was ready:\nrerail daemon: the second found daemon's notice`));
    expect(told).toEqual([DEAD_PID, second]);
    expect(launched).toEqual([]);
  });

  it("stops an unresponsive daemon that holds the home and clears its state file", async () => {
    const stateFile = join(home, DAEMON_STATE_FILE);
    let daemonPid: number | undefined;
    try {
      const launcher = spawn(
        process.execPath,
        ["-e", `
          const { spawn } = require("node:child_process");
          const daemon = spawn(
            process.execPath,
            ["-e", "require('node:net').createServer().listen(0)"],
            { detached: true, stdio: "ignore", windowsHide: true },
          );
          daemon.unref();
          process.stdout.write(String(daemon.pid));
        `],
        { stdio: ["ignore", "pipe", "ignore"], windowsHide: true },
      );
      if (launcher.stdout === null) throw new Error("test launcher did not start");
      const [pidOutput] = await once(launcher.stdout, "data") as [Buffer];
      await once(launcher, "close");
      daemonPid = Number(pidOutput.toString());
      if (!Number.isInteger(daemonPid)) throw new Error("test daemon did not receive a pid");
      await writeFile(stateFile, JSON.stringify(stateFor({ pid: daemonPid, url: "http://127.0.0.1:1/" })));
      await holdHome(home, daemonPid);
      const pid = daemonPid;

      expect(await stopDaemon(home, { ...posix, homeDaemonLockHeld: () => processAlive(pid) })).toBe("stopped");
      expect(processAlive(daemonPid)).toBe(false);
      expect(existsSync(stateFile)).toBe(false);
    } finally {
      if (daemonPid !== undefined && processAlive(daemonPid)) process.kill(daemonPid, "SIGKILL");
    }
  }, 15_000);

  it.runIf(process.platform === "linux")("counts a daemon nothing reaped as stopped, so stop returns in a container without init", async () => {
    // `sh` backgrounds a child, then becomes `sleep`, which never reaps it: the zombie a daemon becomes when PID 1 is
    // `sleep infinity` rather than an init. The child outlives the `exec`, so `sh` itself can never reap it first.
    const parent = spawn("sh", ["-c", "sleep 0.2 & echo $!; exec sleep 30"], { stdio: ["ignore", "pipe", "ignore"] });
    try {
      if (parent.stdout === null) throw new Error("test parent did not start");
      const [pidOutput] = await once(parent.stdout, "data") as [Buffer];
      const zombie = Number(pidOutput.toString());
      // The child exits on the OS's schedule and signals nothing this process can await, so its state is polled.
      const deadline = Date.now() + 5_000;
      while (processAlive(zombie) && Date.now() < deadline) await new Promise(resolve => setTimeout(resolve, 20));
      expect(processAlive(zombie)).toBe(false);
      expect(() => process.kill(zombie, 0)).not.toThrow();

      await writeFile(join(home, DAEMON_STATE_FILE), JSON.stringify(stateFor({ pid: zombie, url: "http://127.0.0.1:1/" })));
      expect(await stopDaemon(home)).toBe("not-running");
      expect(existsSync(join(home, DAEMON_STATE_FILE))).toBe(false);
    } finally {
      parent.kill("SIGKILL");
    }
  });

  it("finds a live daemon through its state file", async () => {
    const daemon = await RerailDaemon.start({
      version: "0.0.0-test",
      databasePath: join(home, "rerail.sqlite"),
      workspaceRoot: home,
      port: 0,
      stateFile: join(home, DAEMON_STATE_FILE),
      nativeHealth: () => ({ ok: true, kernelVersion: "1" }),
    });
    try {
      const running = await findRunningDaemon(home);
      expect(running?.state).toEqual(daemon.state());
      expect(running).toMatchObject({ health: { status: "ok", pid: process.pid, native: { ok: true } } });
    } finally {
      await daemon.close();
    }
    expect(await findRunningDaemon(home)).toBeUndefined();
  });

  it("writes its record back when it is removed, names another process or holds what this daemon did not write, and removes it for good when it closes", async () => {
    const stateFile = join(home, DAEMON_STATE_FILE);
    const daemon = await RerailDaemon.start({
      version: "0.0.0-test",
      databasePath: join(home, "rerail.sqlite"),
      workspaceRoot: home,
      port: 0,
      stateFile,
      recordCheck: { everyMs: 20, home, holdsHome: () => true },
      nativeHealth: () => ({ ok: true, kernelVersion: "1" }),
    });
    const written = readFileSync(stateFile, "utf8");
    const restored = (): boolean => {
      try {
        return readFileSync(stateFile, "utf8") === written;
      } catch {
        return false;
      }
    };
    try {
      await rm(stateFile);
      await until(restored);
      expect(await readDaemonState(stateFile)).toEqual(daemon.state());
      await writeFile(stateFile, JSON.stringify(stateFor({ pid: DEAD_PID })));
      await until(restored);
      // This daemon's pid with a capability it does not accept: every hook and start reading it would be refused (401).
      await writeFile(stateFile, JSON.stringify({ ...daemon.state(), accessToken: "not-this-daemons" }));
      await until(restored);
    } finally {
      await daemon.close();
    }
    expect(existsSync(stateFile)).toBe(false);
    await delay(100);
    expect(existsSync(stateFile)).toBe(false);
  }, 20_000);

  // Asking the home's lock loads the engine from the running version's folder, and Windows keeps a loaded DLL from being
  // deleted: the uninstall stops the daemon, then removes `versions/`.
  it("asks the home's lock only of a recorded holder that runs, so a stop where no daemon runs loads no engine", async () => {
    const asked: string[] = [];
    const machine = (platform: NodeJS.Platform, pipes: readonly string[] = []): DaemonMachine => fakeMachine(platform, {
      kill: (pid, signal) => process.kill(pid, signal),
      pipes: () => pipes,
      homeDaemonLockHeld: asking => {
        asked.push(asking);
        return false;
      },
    });
    // What a home keeps once a daemon of this build has run there: the lock file, and no holder once it stopped.
    await mkdir(join(home, LOCKS_DIR), { recursive: true });
    await writeFile(join(home, LOCKS_DIR, "daemon.lock"), "");
    expect(await stopDaemon(home, machine("win32"))).toBe("not-running");
    // A holder killed outright left its record, naming a pid that is gone.
    await writeFile(join(home, LOCKS_DIR, "daemon.json"), JSON.stringify({ pid: DEAD_PID }));
    expect(await stopDaemon(home, machine("win32"))).toBe("not-running");
    // A record Windows left at a logoff, a restart or a stop's kill, naming a pid it has given to another process since:
    // no engine pipe of this home is there, and another home's daemon holds only its own.
    await writeFile(join(home, LOCKS_DIR, "daemon.json"), JSON.stringify({ pid: process.pid }));
    expect(await stopDaemon(home, machine("win32"))).toBe("not-running");
    const otherHomes = pipeNameOf(enginePipeName(join(home, "other", "rerail.sqlite")));
    expect(await stopDaemon(home, machine("win32", [otherHomes]))).toBe("not-running");
    expect(asked).toEqual([]);
    // With this home's engine pipe there, or the fallback its daemon moves to, the recorded pid may be the holder or a
    // process that took the pid since: the lock tells. On macOS and Linux a library loads and is deleted as any file.
    const pipe = enginePipeName(join(home, "rerail.sqlite"));
    expect(await stopDaemon(home, machine("win32", [pipeNameOf(pipe).toUpperCase()]))).toBe("not-running");
    expect(await stopDaemon(home, machine("win32", [pipeNameOf(fallbackPipe(pipe))]))).toBe("not-running");
    expect(await stopDaemon(home, machine("linux"))).toBe("not-running");
    expect(asked).toEqual([home, home, home]);
  });

  // The lock cannot be asked where the engine does not load or the lock file does not open (`posix` asks none). The
  // daemon a start launches then takes the lock itself, or exits naming the daemon that holds it.
  it("takes a home lock it cannot ask as free: a stop answers at once, and a start goes on to launch", async () => {
    await mkdir(join(home, LOCKS_DIR), { recursive: true });
    await writeFile(join(home, LOCKS_DIR, "daemon.lock"), "");
    // The record a holder killed outright left, naming a pid another process that runs has taken since.
    await writeFile(join(home, LOCKS_DIR, "daemon.json"), JSON.stringify({ pid: process.pid }));
    const asked = Date.now();
    expect(await stopDaemon(home, posix)).toBe("not-running");
    const launching = new Error("the start went on to launch a daemon");
    const packageRoot = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..");
    await expect(startDaemon({ home, packageRoot, ensureSqlite: async () => { throw launching; } }, { dev: true, port: 0 }, posix))
      .rejects.toBe(launching);
    expect(Date.now() - asked).toBeLessThan(5_000);
  }, 40_000);

  it("repairs the SQLite binding before spawning, and surfaces an unrepairable binding instead of a daemon crash", async () => {
    const packageRoot = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..");
    const repaired: string[] = [];
    const running = await startDaemon(
      { home, packageRoot, ensureSqlite: async root => { repaired.push(root); return { prefix: root, rebuilt: false }; } },
      { dev: true, port: 0 },
    );
    try {
      expect(repaired).toEqual([packageRoot]);
      expect(running.started).toBe(true);
      // The daemon it launched holds none of the start's handles, the lock among them.
      expect(await withStartLock(home, async () => "the start lock is free")).toBe("the start lock is free");
    } finally {
      await stopDaemon(home);
    }

    const failure = new Error("better-sqlite3 in /nowhere cannot load under Node 25.2.1 (ABI 141) and npm rebuild did not fix it.");
    await expect(startDaemon(
      { home, packageRoot, ensureSqlite: async () => { throw failure; } },
      { dev: true, port: 0 },
    )).rejects.toBe(failure);
    expect(existsSync(join(home, DAEMON_STATE_FILE))).toBe(false);
    expect(await withStartLock(home, async () => "the start lock is free")).toBe("the start lock is free");
  });

  it("ends the autostart claim when its start ends, whether it fails or leaves a daemon answering", async () => {
    const packageRoot = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..");
    const control = { home, packageRoot, ensureSqlite: async (root: string) => ({ prefix: root, rebuilt: false }) };
    const claim = join(home, AUTOSTART_CLAIM_FILE);
    // The claim names its launcher, here this process, which runs the start.
    await writeFile(claim, String(process.pid));
    const failure = new Error("better-sqlite3 cannot load");
    await expect(startDaemon({ ...control, ensureSqlite: async () => { throw failure; } }, { dev: true, port: 0 })).rejects.toBe(failure);
    // The launch is over and no daemon came up: the next process to find it down launches again at once.
    expect(existsSync(claim)).toBe(false);
    try {
      await writeFile(claim, String(process.pid));
      expect((await startDaemon(control, { dev: true, port: 0 })).started).toBe(true);
      expect(existsSync(claim)).toBe(false);
      await writeFile(claim, String(process.pid));
      // A launch that finds the daemon running ends its claim too.
      expect((await startDaemon(control, { dev: true, port: 0 })).started).toBe(false);
      expect(existsSync(claim)).toBe(false);
    } finally {
      await stopDaemon(home);
    }
  }, 30_000);

  it("leaves the autostart claim of another launcher to it, whether this start got the start lock or not", async () => {
    const packageRoot = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..");
    const failure = new Error("better-sqlite3 cannot load");
    const failing = { home, packageRoot, ensureSqlite: async () => { throw failure; } };
    const claim = join(home, AUTOSTART_CLAIM_FILE);
    // The launcher an autostart started, which runs while its start does: here a process that runs, this one's parent.
    const launcher = String(process.ppid);
    await writeFile(claim, launcher);
    // A start that waits out the start lock the launcher holds for its whole start, and gives up.
    await withStartLock(home, async () => {
      await expect(startDaemon(failing, { dev: true, port: 0 })).rejects.toThrow(/Another Rerail start/u);
    });
    expect(await readFile(claim, "utf8")).toBe(launcher);
    // A `rerail daemon start` someone runs, which gets the start lock before the launcher does.
    await expect(startDaemon(failing, { dev: true, port: 0 })).rejects.toBe(failure);
    expect(await readFile(claim, "utf8")).toBe(launcher);
  }, 40_000);

  it("shows only this start's output when the daemon exits before it is ready, not earlier runs' log", async () => {
    const packageRoot = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..");
    await writeFile(join(home, DAEMON_LOG_FILE), "rerail daemon 0.0.0-earlier listening at http://127.0.0.1:1/ (pid 1)\n");
    const blocker = createServer();
    blocker.listen(0, "127.0.0.1");
    await once(blocker, "listening");
    try {
      const { port } = blocker.address() as AddressInfo;
      const failure = await startDaemon(
        { home, packageRoot, ensureSqlite: async root => ({ prefix: root, rebuilt: false }) },
        { dev: true, port },
      ).then(() => undefined, (error: unknown) => String(error));
      expect(failure).toMatch(/EADDRINUSE/u);
      expect(failure).not.toContain("0.0.0-earlier");
    } finally {
      blocker.close();
    }
  });

  it("stops a daemon that has a hook's request still unanswered, without the kill that follows its wait", async () => {
    const packageRoot = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..");
    const { state } = (await startDaemon(
      { home, packageRoot, ensureSqlite: async root => ({ prefix: root, rebuilt: false }) },
      { dev: true, port: 0 },
    )).daemon;
    // A hook's event the daemon has not answered yet: its request is open on the engine socket.
    const hook = connect(state.kernelSocketPath);
    hook.on("error", () => undefined);
    const kill = vi.spyOn(process, "kill");
    try {
      await once(hook, "connect");
      hook.write(`POST /events HTTP/1.1\r\nHost: localhost\r\ncontent-type: application/json\r\ncontent-length: 1000\r\n${DAEMON_ACCESS_HEADER}: ${state.accessToken ?? ""}\r\n\r\n{`);
      expect(await stopDaemon(home)).toBe("stopped");
      // The daemon ended itself; before, it waited on the hook and stop killed it once its 10 s were up.
      expect(kill.mock.calls.filter(([, signal]) => signal === "SIGKILL")).toEqual([]);
      expect(processAlive(state.pid)).toBe(false);
    } finally {
      kill.mockRestore();
      hook.destroy();
      if (processAlive(state.pid)) process.kill(state.pid, "SIGKILL");
    }
  }, 30_000);

  it("replaces a healthy daemon from the previous managed package before using the active package", async () => {
    const packageRoot = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..");
    // The daemon of an earlier build keeps the record written over its own here; the daemon this build starts would
    // write its own back within a second, as it does for any record it did not write.
    const previous = await olderDaemon(home, { ...process.env, RERAIL_HOME: home });
    try {
      const stateFile = join(home, DAEMON_STATE_FILE);
      await writeFile(stateFile, JSON.stringify({ ...await readDaemonState(stateFile), packageRoot: join(home, "versions", "0.0.0-old") }));

      const replacement = await startDaemonForPackage(
        { home, packageRoot },
        { dev: true, port: 0 },
      );

      expect(replacement.started).toBe(true);
      expect(replacement.daemon.state.pid).not.toBe(previous.pid);
      expect(await daemonUsesPackageRoot(replacement.daemon.state, packageRoot)).toBe(true);
    } finally {
      await stopDaemon(home);
      if (previous.exitCode === null && previous.signalCode === null) previous.kill("SIGKILL");
    }
  }, 30_000);

  it("names RERAIL_AUTOSTART as the person set it when the daemon it finds runs another package", async () => {
    const packageRoot = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..");
    const first = await startDaemon({ home, packageRoot }, { dev: true, port: 0 });
    const autostart = process.env.RERAIL_AUTOSTART;
    try {
      await writeFile(
        join(home, DAEMON_STATE_FILE),
        JSON.stringify({ ...first.daemon.state, packageRoot: join(home, "versions", "0.0.0-old") }),
      );
      process.env.RERAIL_HOME = home;
      process.env.RERAIL_AUTOSTART = "false";

      const refused = daemonEngineEndpoint(true);
      await expect(refused).rejects.toThrow("RERAIL_AUTOSTART=false requires a daemon from the active Rerail package");
      await expect(refused).rejects.toBeInstanceOf(OtherDaemonKeptError);
    } finally {
      if (autostart === undefined) delete process.env.RERAIL_AUTOSTART;
      else process.env.RERAIL_AUTOSTART = autostart;
      await stopDaemon(home);
    }
  }, 15_000);
});

describe("openDashboard", () => {
  const url = "http://127.0.0.1:4737/#rules";
  // Orca runs on macOS and Linux, and never on Windows: these tests open pages as macOS does, on every OS.
  const desktopOpener = browserOpener(url, "darwin")!.command;
  let outsideOrca: NodeJS.ProcessEnv;
  let underOrca: NodeJS.ProcessEnv;
  /** An installed Orca CLI, preceded by an absent candidate that must be skipped. */
  let orca: string;
  let candidates: string[];
  let scratch: string;

  beforeEach(async () => {
    scratch = await mkdtemp(join(tmpdir(), "rerail-orca-"));
    orca = join(scratch, "orca");
    await writeFile(orca, "");
    candidates = [join(scratch, "missing", "orca"), orca];
    outsideOrca = { RERAIL_HOME: join(scratch, "home") };
    underOrca = { ...outsideOrca, ORCA_TAB_ID: "tab-1" };
  });

  /**
   * A macOS machine with `env` that records every spawn in `commands`; `orca` children settle per `settle`, desktop
   * openers are inert.
   */
  function opening(env: NodeJS.ProcessEnv, settle: (child: EventEmitter) => void, opened = url): { commands: string[]; machine: DaemonMachine } {
    const commands: string[] = [];
    const start = (command: string, args: readonly string[]): StartedChild => {
      commands.push(command);
      const child = Object.assign(new EventEmitter(), { unref() {} });
      if (command === orca) {
        expect(args).toEqual(["tab", "create", "--url", opened]);
        process.nextTick(() => settle(child));
      }
      return child;
    };
    return { commands, machine: fakeMachine("darwin", { env, spawn: start, spawnShown: start }) };
  }

  afterEach(async () => {
    await removeFolder(scratch);
  });

  it("opens the Windows browser through System32's rundll32 from the home folder, never a rundll32 the repository holds", () => {
    const opener = browserOpener(url, "win32", { SystemRoot: String.raw`D:\Windows` });
    expect(opener).toEqual({ command: String.raw`D:\Windows\System32\rundll32.exe`, args: ["url.dll,FileProtocolHandler", url], cwd: homedir() });
  });

  // A repository's environment (direnv, `node_modules/.bin`) can put a program of its own first on PATH; the opener is
  // handed a link that admits its holder to the dashboard.
  it.skipIf(process.platform === "win32")("never starts an open or xdg-open placed first on PATH", async () => {
    const fake = async (folder: string, name: string): Promise<string> => {
      await mkdir(folder, { recursive: true });
      const program = join(folder, name);
      await writeFile(program, "#!/bin/sh\n", { mode: 0o755 });
      return program;
    };
    const planted = join(scratch, "planted");
    await fake(planted, "open");
    expect(browserOpener(url, "darwin", { PATH: planted })).toEqual({ command: "/usr/bin/open", args: [url] });

    const repository = join(scratch, "repository");
    await mkdir(join(repository, ".git"), { recursive: true });
    await fake(join(repository, "bin"), "xdg-open");
    await fake(join(scratch, "tools", "node_modules", ".bin"), "xdg-open");
    const installed = await fake(join(scratch, "system"), "xdg-open");
    const untrusted = ["bin", join(scratch, "tools", "node_modules", ".bin")];
    // Relative and node_modules entries are skipped wherever Rerail runs, and so is an entry inside its repository.
    expect(browserOpener(url, "linux", { PATH: [...untrusted, join(scratch, "system")].join(":") }))
      .toEqual({ command: installed, args: [url], env: { PATH: join(scratch, "system") } });
    expect(trustedProgramOnPath("xdg-open", { platform: "linux", path: [join(repository, "bin"), join(scratch, "system")].join(":"), cwd: repository })).toBe(installed);
    expect(trustedProgramOnPath("xdg-open", { platform: "linux", path: join(repository, "bin"), cwd: repository })).toBeUndefined();

    // With no opener it may run, none starts, and the person is told where to go.
    const spawned: string[] = [];
    const machine = fakeMachine("linux", {
      env: { PATH: untrusted.join(":") },
      spawnShown: (command) => {
        spawned.push(command);
        return Object.assign(new EventEmitter(), { unref() {} });
      },
    });
    expect(await openInBrowser(url, machine)).toEqual({ started: false, reason: "xdg-open is not on a PATH entry Rerail may run a program from" });
    expect(spawned).toEqual([]);
  });

  // xdg-open looks for the program it hands the link to (gio, kde-open, x-www-browser, $BROWSER) on PATH and in the
  // handler folders itself; the browser it starts needs the rest of the session: proxies, input method, toolkit.
  it.skipIf(process.platform === "win32")("runs xdg-open with the trusted PATH alone, no BROWSER or loader variables, no repository handler folders, and the rest of the caller's environment", async () => {
    const system = join(scratch, "system");
    await mkdir(system, { recursive: true });
    const installed = join(system, "xdg-open");
    await writeFile(installed, "#!/bin/sh\n", { mode: 0o755 });
    const planted = join(scratch, "tools", "node_modules", ".bin");
    const inRepository = join(process.cwd(), "share");
    const session = {
      DISPLAY: ":0",
      WAYLAND_DISPLAY: "wayland-0",
      XDG_CURRENT_DESKTOP: "GNOME",
      XDG_DATA_HOME: "/home/person/.local/share",
      XDG_CONFIG_DIRS: "/etc/xdg",
      DBUS_SESSION_BUS_ADDRESS: "unix:path=/run/user/1000/bus",
      HOME: "/home/person",
      http_proxy: "http://proxy:3128",
      HTTPS_PROXY: "http://proxy:3128",
      no_proxy: "localhost,127.0.0.1",
      GTK_IM_MODULE: "ibus",
      QT_IM_MODULE: "ibus",
      XMODIFIERS: "@im=ibus",
      MOZ_ENABLE_WAYLAND: "1",
      GDK_BACKEND: "wayland",
    };
    const spawned: Array<{ command: string; env: NodeJS.ProcessEnv | undefined }> = [];
    const machine = fakeMachine("linux", {
      env: {
        ...session,
        PATH: ["bin", planted, system].join(":"),
        BROWSER: join(planted, "browser"),
        LD_PRELOAD: join(planted, "hook.so"),
        GTK_MODULES: "hook",
        QT_PLUGIN_PATH: planted,
        // The repository Rerail runs in (the test's own folder) names the program that gets the link.
        XDG_DATA_DIRS: `/usr/share:${inRepository}`,
        XDG_CONFIG_HOME: "relative/config",
      },
      spawnShown: (command, _args, options) => {
        spawned.push({ command, env: options.env });
        return Object.assign(new EventEmitter(), { unref() {} });
      },
    });

    expect(await openInBrowser(url, machine)).toEqual({ started: true });

    expect(spawned).toEqual([{ command: installed, env: { ...session, PATH: system } }]);
  });

  // A coding agent's shell pipes a command's output: the daemon opens the page, so the link's code never reaches that
  // output, and no opener the command's environment chose runs.
  it("has the daemon open the page when the command's output is not a terminal, and opens nothing here", async () => {
    const home = outsideOrca.RERAIL_HOME!;
    await mkdir(home, { recursive: true });
    const asked: Array<{ access: string | undefined; body: unknown }> = [];
    const daemon = createHttpServer((request, response) => {
      let text = "";
      request.on("data", chunk => void (text += String(chunk)));
      request.on("end", () => {
        const admitted = request.method === "POST" && request.url === "/access/open" && request.headers["x-rerail-access"] === "cap";
        if (admitted) asked.push({ access: request.headers["x-rerail-access"] as string, body: JSON.parse(text) });
        response.writeHead(admitted ? 200 : 401, { "content-type": "application/json" }).end(JSON.stringify(admitted ? { opening: "orca-tab" } : { error: "access-required" }));
      });
    });
    daemon.listen(0, "127.0.0.1");
    await once(daemon, "listening");
    try {
      const origin = `http://127.0.0.1:${(daemon.address() as AddressInfo).port}`;
      await writeFile(join(home, DAEMON_STATE_FILE), JSON.stringify(stateFor({ url: `${origin}/`, accessToken: "cap" })));
      const page = `${origin}/#rules`;
      for (const env of [outsideOrca, underOrca]) {
        const { commands, machine } = opening(env, () => { throw new Error("orca must not be spawned here"); });
        expect(await openDashboardFromCommand(page, { isTTY: false }, machine, candidates)).toEqual({ opening: "orca-tab" });
        expect(commands).toEqual([]);
      }
      // The page, and the Orca tab the command runs in, which the daemon opens it in; nothing else.
      expect(asked).toEqual([{ access: "cap", body: { page } }, { access: "cap", body: { page, orcaTabId: "tab-1" } }]);
      // A daemon that refuses opens nothing, and the command says so.
      await writeFile(join(home, DAEMON_STATE_FILE), JSON.stringify(stateFor({ url: `${origin}/`, accessToken: "stale" })));
      expect(await openDashboardFromCommand(page, {}, opening(outsideOrca, () => undefined).machine, candidates)).toEqual({ opening: "unanswered" });
      // BROWSER=none asks no daemon.
      expect(await openDashboardFromCommand(page, {}, opening({ ...outsideOrca, BROWSER: "none" }, () => undefined).machine, candidates)).toEqual({ opening: "not-opened" });
      expect(asked).toHaveLength(2);
    } finally {
      daemon.close();
      await once(daemon, "close");
    }
    const { commands, machine } = opening(outsideOrca, () => { throw new Error("orca must not be spawned"); });
    expect(await openDashboardFromCommand(url, { isTTY: true }, machine, candidates)).toEqual({ opening: "system-browser" });
    expect(commands).toEqual([desktopOpener]);
  });

  // A devcontainer, an SSH host, WSL without xdg-utils: the person is told nothing opened, and how to open the page.
  it("says no browser opened, with the one-time link at a terminal and only the plain page and how to sign in when piped", async () => {
    const home = outsideOrca.RERAIL_HOME!;
    await mkdir(home, { recursive: true });
    const noOpener = "xdg-open is not on a PATH entry Rerail may run a program from";
    const daemon = createHttpServer((request, response) => {
      const answer = request.url === "/access/code" ? { code: "one-time" } : { opening: "none", reason: noOpener };
      request.resume().on("end", () => response.writeHead(200, { "content-type": "application/json" }).end(JSON.stringify(answer)));
    });
    daemon.listen(0, "127.0.0.1");
    await once(daemon, "listening");
    try {
      const origin = `http://127.0.0.1:${(daemon.address() as AddressInfo).port}`;
      await writeFile(join(home, DAEMON_STATE_FILE), JSON.stringify(stateFor({ url: `${origin}/`, accessToken: "cap" })));
      const page = `${origin}/#rules`;
      const machine = fakeMachine("linux", { env: { RERAIL_HOME: home, PATH: "" } });

      const atTerminal = await openDashboardFromCommand(page, { isTTY: true }, machine, candidates);
      const link = `${origin}/?rerail-access=one-time#rules`;
      expect(atTerminal).toEqual({ opening: "none", reason: noOpener, link });
      expect(commandOpeningLine(atTerminal, page)).toBe(`Rerail could not open a browser (${noOpener}). Open this link in a browser; it works once, within 5 minutes: ${link}`);

      const piped = await openDashboardFromCommand(page, { isTTY: false }, machine, candidates);
      expect(piped).toEqual({ opening: "none", reason: noOpener });
      const said = commandOpeningLine(piped, page);
      expect(said).toBe(`Rerail could not open a browser (${noOpener}). The dashboard is at ${page}; to sign in, run \`rerail manage\` in a terminal of your own.`);
      expect(said).not.toContain("rerail-access");
    } finally {
      daemon.close();
      await once(daemon, "close");
    }
  });

  it("opens a page a command asked the daemon for in that command's Orca tab, never the daemon's own, and logs no link", async () => {
    const link = "http://127.0.0.1:4737/?rerail-access=one-time#rules";
    const spawnedEnv: Array<string | undefined> = [];
    const machineFor = (env: NodeJS.ProcessEnv, settle: (child: EventEmitter) => void) => {
      const { commands, machine } = opening(env, settle, link);
      const spawn = machine.spawn;
      return { commands, machine: { ...machine, spawn: (command: string, args: readonly string[], options: SpawnOptions) => {
        spawnedEnv.push(options.env?.ORCA_TAB_ID);
        return spawn(command, args, options);
      } } };
    };
    // The daemon was itself started from an Orca tab; a command that names none gets the desktop browser.
    const daemonInOrca = { ...outsideOrca, ORCA_TAB_ID: "daemon-tab" };
    const desktop = machineFor(daemonInOrca, () => { throw new Error("orca must not be spawned"); });
    expect(await openLinkForCommand(link, undefined, desktop.machine, candidates)).toEqual({ opening: "system-browser" });
    expect(desktop.commands).toEqual([desktopOpener]);
    const tabbed = machineFor(daemonInOrca, child => child.emit("exit", 0, null));
    expect(await openLinkForCommand(link, "command-tab", tabbed.machine, candidates)).toEqual({ opening: "orca-tab" });
    expect(tabbed.commands).toEqual([orca]);
    expect(spawnedEnv).toEqual(["command-tab"]);

    // The daemon's stderr is daemon.log: an opener that failed is answered and logged as such, without the link.
    const stderr = vi.spyOn(process.stderr, "write").mockImplementation(() => true);
    try {
      const failing = fakeMachine("darwin", {
        env: outsideOrca,
        spawnShown: () => {
          const child = Object.assign(new EventEmitter(), { unref() {} });
          process.nextTick(() => child.emit("error", new Error("spawn /usr/bin/open ENOENT")));
          return child;
        },
      });
      expect(await openLinkForCommand(link, undefined, failing, candidates)).toEqual({ opening: "none", reason: "spawn /usr/bin/open ENOENT" });
      await new Promise(resolve => setImmediate(resolve));
      const logged = stderr.mock.calls.map(([chunk]) => String(chunk)).join("");
      expect(logged).toBe("rerail daemon: could not open a browser for the dashboard: spawn /usr/bin/open ENOENT\n");
    } finally {
      stderr.mockRestore();
    }
  });

  it("takes a request to open only a page of the daemon's own dashboard, and an Orca tab id that is no path or option", () => {
    const state = { url: "http://0.0.0.0:4737/" };
    expect(dashboardOpenRequest(state, { page: "http://127.0.0.1:4737/#rules" })).toEqual({ page: "http://127.0.0.1:4737/#rules" });
    expect(dashboardOpenRequest(state, { page: "http://127.0.0.1:4737/", orcaTabId: "tab-1" })).toEqual({ page: "http://127.0.0.1:4737/", orcaTabId: "tab-1" });
    for (const body of [
      undefined, null, "http://127.0.0.1:4737/", {}, { page: 1 }, { page: "not a url" },
      { page: "https://example.test/" }, { page: "http://127.0.0.1:4738/" }, { page: "file:///etc/passwd" },
      { page: "http://127.0.0.1:4737/", orcaTabId: "--url=x" }, { page: "http://127.0.0.1:4737/", orcaTabId: "a/b" }, { page: "http://127.0.0.1:4737/", orcaTabId: "" },
    ]) expect(dashboardOpenRequest(state, body), JSON.stringify(body)).toBeUndefined();
  });

  it("opens no browser and no Orca tab under BROWSER=none, and says so, so the caller shows the link", async () => {
    for (const env of [outsideOrca, underOrca]) {
      const { commands, machine } = opening({ ...env, BROWSER: "none" }, () => { throw new Error("orca must not be spawned"); });
      expect(await openDashboard(url, machine, candidates)).toBe("not-opened");
      expect(commands).toEqual([]);
    }
    // `rerail daemon start --open` hands its link to the browser opener alone; the fake machine refuses every spawn.
    expect(await openInBrowser(url, fakeMachine("win32", { env: { BROWSER: "none" } }))).toEqual({ started: false, reason: "BROWSER is set to none, so no browser opened." });
  });

  it("uses the desktop browser outside Orca", async () => {
    const { commands, machine } = opening(outsideOrca, () => { throw new Error("orca must not be spawned"); });
    expect(await openDashboard(url, machine, candidates)).toBe("system-browser");
    expect(commands).toEqual([desktopOpener]);
  });

  it("opens a tab in the Orca window through its installed absolute path", async () => {
    const { commands, machine } = opening(underOrca, child => child.emit("exit", 0, null));
    expect(await openDashboard(url, machine, candidates)).toBe("orca-tab");
    expect(commands).toEqual([orca]);
  });

  it("uses the desktop browser without consulting PATH when no Orca CLI is installed", async () => {
    const { commands, machine } = opening(underOrca, () => { throw new Error("orca must not be spawned"); });
    expect(await openDashboard(url, machine, [join(scratch, "missing", "orca")])).toBe("system-browser");
    expect(commands).toEqual([desktopOpener]);
  });

  it("falls back to the desktop browser when orca cannot be spawned", async () => {
    const { commands, machine } = opening(underOrca, child => child.emit("error", Object.assign(new Error("spawn orca EACCES"), { code: "EACCES" })));
    expect(await openDashboard(url, machine, candidates)).toBe("system-browser");
    expect(commands).toEqual([orca, desktopOpener]);
  });

  it("answers that the browser opener did not start, and why, when it cannot be spawned or exits at once with an error, and writes nothing", async () => {
    const failing = (settle: (child: EventEmitter) => void): DaemonMachine => fakeMachine("darwin", {
      spawnShown: () => {
        const child = Object.assign(new EventEmitter(), { unref() {} });
        process.nextTick(() => settle(child));
        return child;
      },
    });
    const stderr = vi.spyOn(process.stderr, "write").mockImplementation(() => true);
    try {
      expect(await openInBrowser(url, failing(child => child.emit("error", Object.assign(new Error("spawn /usr/bin/open ENOENT"), { code: "ENOENT" })))))
        .toEqual({ started: false, reason: "spawn /usr/bin/open ENOENT" });
      expect(await openInBrowser(url, failing(child => child.emit("exit", 1, null)))).toEqual({ started: false, reason: "/usr/bin/open exited with code 1" });
      expect(await openInBrowser(url, failing(child => child.emit("exit", 0, null)))).toEqual({ started: true });
      // Neither the link nor anything else goes to stderr: the daemon's is daemon.log.
      expect(stderr).not.toHaveBeenCalled();
    } finally {
      stderr.mockRestore();
    }
  });

  it("falls back to the desktop browser when orca fails", async () => {
    const { commands, machine } = opening(underOrca, child => child.emit("exit", 1, null));
    expect(await openDashboard(url, machine, candidates)).toBe("system-browser");
    expect(commands).toEqual([orca, desktopOpener]);
  });

  it("hands the browser a one-time code the home daemon issued, never its capability, only for that daemon's own pages", async () => {
    const home = outsideOrca.RERAIL_HOME!;
    await mkdir(home, { recursive: true });
    // The home's daemon: it issues a code to a request with its capability, and refuses any other.
    const daemon = createHttpServer((request, response) => {
      const admitted = request.method === "POST" && request.url === "/access/code" && request.headers["x-rerail-access"] === "cap";
      response.writeHead(admitted ? 200 : 401, { "content-type": "application/json" }).end(JSON.stringify(admitted ? { code: "one-time" } : { error: "access-required" }));
    });
    daemon.listen(0, "127.0.0.1");
    await once(daemon, "listening");
    try {
      const origin = `http://127.0.0.1:${(daemon.address() as AddressInfo).port}`;
      const page = `${origin}/#rules`;
      await writeFile(join(home, DAEMON_STATE_FILE), JSON.stringify(stateFor({ url: `${origin}/`, accessToken: "cap" })));
      const { commands, machine } = opening(underOrca, child => child.emit("exit", 0, null), `${origin}/?rerail-access=one-time#rules`);
      expect(await openDashboard(page, machine, candidates)).toBe("orca-tab");
      expect(commands).toEqual([orca]);
      // Another origin is not this daemon, which is not asked; a daemon that refuses gives no code, and the page goes as it is.
      expect(await dashboardAccessLink("http://127.0.0.1:1/#rules", home, "darwin")).toBe("http://127.0.0.1:1/#rules");
      await writeFile(join(home, DAEMON_STATE_FILE), JSON.stringify(stateFor({ url: `${origin}/`, accessToken: "stale" })));
      expect(await dashboardAccessLink(page, home, "darwin")).toBe(page);
      await writeFile(join(home, DAEMON_STATE_FILE), JSON.stringify(stateFor({ url: `${origin}/` })));
      expect(await dashboardAccessLink(page, home, "darwin")).toBe(page);
    } finally {
      daemon.close();
      await once(daemon, "close");
    }
  });
});

describe("stopping the daemon", () => {
  it("names a check that runs where the person is when the daemon outlives the kill", () => {
    expect(stillRunningMessage(123, "win32")).toContain(`tasklist /FI "PID eq 123"`);
    expect(stillRunningMessage(123, "win32")).not.toContain("ps -p");
    expect(stillRunningMessage(123, "linux")).toContain("ps -p 123");
  });

  it("counts a daemon that ends just as its signal is sent as stopped, at the SIGTERM or at the SIGKILL", async () => {
    // A daemon's own shutdown waits out its sessions' requests, about as long as a stop waits before its SIGKILL; it can
    // end between the stop's last look and the signal, which kill then answers with ESRCH. The stop failed with it.
    const home = await mkdtemp(join(tmpdir(), "rerail-stop-race-"));
    try {
      for (const endsAt of ["SIGTERM", "SIGKILL"]) {
        const stateFile = join(home, DAEMON_STATE_FILE);
        const state = stateFor({});
        await writeFile(stateFile, JSON.stringify(state));
        const signals: Array<string | number | undefined> = [];
        let running = true;
        const machine = fakeMachine("linux", {
          // The daemon ends as `endsAt` is sent, before kill reaches it; until then it outlives each signal.
          kill: (_pid, signal) => {
            signals.push(signal);
            if (signal === endsAt) running = false;
            if (!running) throw Object.assign(new Error("kill ESRCH"), { code: "ESRCH" });
            return true;
          },
          // It started no later than its record says, which proves it the home's daemon, as a stop asks before a signal.
          processStartedAt: () => state.startedAt,
        });
        await stopFoundDaemon(home, { status: "unresponsive", state }, machine);
        expect(signals.filter(signal => signal !== 0)).toEqual(endsAt === "SIGTERM" ? ["SIGTERM"] : ["SIGTERM", "SIGKILL"]);
        expect(existsSync(stateFile)).toBe(false);
      }
    } finally {
      await removeFolder(home);
    }
  }, 20_000);
});

describe("RERAIL_AUTOSTART", () => {
  // One reading for every caller: a hook's engine endpoint, the session-start autostart, set-up and `rerail status`.
  it.each(["0", "false"])("reads %s as off, so a hook's engine endpoint starts no daemon and asks for a running one", async setting => {
    expect(autostartOff({ RERAIL_AUTOSTART: setting })).toBe(true);
    const home = await mkdtemp(join(tmpdir(), "rerail-autostart-off-"));
    try {
      // No state file, so no daemon runs; the fake machine's spawns fail the test, so a start would show.
      const machine = fakeMachine("linux", { env: { RERAIL_HOME: home, RERAIL_AUTOSTART: setting } });
      await expect(daemonEngineEndpoint(true, undefined, machine)).rejects.toBeInstanceOf(AutostartOffError);
      // It names the setting as the person spelled it, wherever the error shows.
      await expect(daemonEngineEndpoint(true, undefined, machine)).rejects.toThrow(`RERAIL_AUTOSTART=${setting} requires a running daemon`);
    } finally {
      await removeFolder(home);
    }
  });

  it("reads anything else as on", () => {
    for (const env of [{}, { RERAIL_AUTOSTART: "1" }, { RERAIL_AUTOSTART: "" }]) expect(autostartOff(env)).toBe(false);
  });
});

describe("what rerail status says of a daemon that is not running", () => {
  it("says RERAIL_AUTOSTART=0 keeps hooks from starting it, since hooks log nothing about a daemon the person turned off", () => {
    expect(daemonNotRunningMessage({})).toBe("The Rerail daemon is not running. Start it with rerail daemon start.");
    expect(daemonNotRunningMessage({ RERAIL_AUTOSTART: "0" })).toBe(
      "The Rerail daemon is not running, and RERAIL_AUTOSTART=0 keeps hooks from starting it, so nothing is recorded until it runs. Start it with rerail daemon start.",
    );
    expect(daemonNotRunningMessage({ RERAIL_AUTOSTART: "false" })).toContain("and RERAIL_AUTOSTART=false keeps hooks from starting it");
  });
});

describe("a state file Windows left behind", () => {
  const PIPE = enginePipeName(String.raw`C:\Users\me\.rerail\rerail.sqlite`);
  /** The engine pipe as `\\.\pipe\` lists it. */
  const PIPE_NAME = pipeNameOf(PIPE);
  let home: string;
  beforeEach(async () => {
    home = await mkdtemp(join(tmpdir(), "rerail-stale-"));
  });
  afterEach(async () => {
    vi.unstubAllGlobals();
    await removeFolder(home);
  });

  /**
   * A Windows machine where every pid, even one no process can hold, is a live process of this user, with `pipes`, where
   * every engine refuses the capability proof, and whose main-instance records forgotten go to `forgotten`.
   */
  function windows(pipes: readonly string[], signals: Array<string | number | undefined> = [], forgotten: number[] = []): DaemonMachine {
    return fakeMachine("win32", {
      kill: (_pid, signal) => {
        signals.push(signal);
        return true;
      },
      pipes: () => pipes,
      forgetMainInstanceHolder: pid => {
        forgotten.push(pid);
      },
    });
  }

  const denied = (): boolean => {
    throw Object.assign(new Error("kill EPERM"), { code: "EPERM" });
  };

  /** An engine that proves it holds the capability it is asked about. */
  const proving: Pick<DaemonMachine, "capabilityProof"> = { capabilityProof: async () => "proved" };

  it("has one rule for whether the daemon a state file records may be alive, which every reader of it asks", async () => {
    const state = stateFor({ pid: DEAD_PID, kernelSocketPath: PIPE, accessToken: "capability" });
    expect(processAlive(4, denied)).toBe(true);
    expect(await recordedDaemonAlive(state, { ...windows([PIPE_NAME]), ...proving })).toBe(true);
    // A live pid without the daemon's pipe is one Windows gave to another process once the daemon was gone.
    expect(await recordedDaemonAlive(state, { ...windows(["other"]), ...proving })).toBe(false);
    // A live pid of this user and the pipe's name are not enough: Windows reuses pids, and anyone can create the name.
    expect(await recordedDaemonAlive(state, windows([PIPE_NAME]))).toBe(false);
    // EPERM is another user's process, or this user's elevated daemon, which alone holds the capability.
    expect(await recordedDaemonAlive(state, { ...windows([PIPE_NAME]), kill: denied })).toBe(false);
    expect(await recordedDaemonAlive(state, { ...windows([PIPE_NAME]), kill: denied, ...proving })).toBe(true);
    // An engine silent to the proof has proved nothing, so it is sent nothing.
    expect(await recordedDaemonAlive(state, { ...windows([PIPE_NAME]), capabilityProof: async () => "silent" })).toBe(false);
    // Elsewhere a pid this user may signal decides; an EPERM is another user's process unless its engine proves the
    // capability, as this user's daemon does when a sandbox denies the signal.
    expect(await recordedDaemonAlive(state, { ...windows([]), platform: "linux" })).toBe(true);
    expect(await recordedDaemonAlive(state, { ...windows([]), platform: "linux", kill: denied })).toBe(false);
    expect(await recordedDaemonAlive(state, { ...windows([]), platform: "linux", kill: denied, ...proving })).toBe(true);
  });

  // main's proof connected to a busy pipe as Node does, waiting for a free instance before its limit began: a hook's
  // event reached a daemon that freed one within 30 s. A command answers within its limit from the ask.
  it("lets a hook's read wait for a free instance of the engine pipe before its event, where a command's read keeps its limit", async () => {
    const state = stateFor({ pid: DEAD_PID, kernelSocketPath: PIPE, accessToken: "capability" });
    const asked: Array<[number, boolean]> = [];
    const machine: DaemonMachine = {
      ...windows([PIPE_NAME]),
      capabilityProof: async (_socketPath, _accessToken, timeoutMs, options) => {
        asked.push([timeoutMs, options?.waitForInstance ?? false]);
        return "proved";
      },
    };
    expect(await recordedDaemonStatusForEvent(state, machine)).toBe("alive");
    expect(await recordedDaemonStatus(state, machine)).toBe("alive");
    expect(asked).toEqual([[2_000, true], [2_000, false]]);
  });

  it("keeps the state of a daemon this user started elevated, found by its engine's proof, and drops one nothing proves", async () => {
    const stateFile = join(home, DAEMON_STATE_FILE);
    const state = stateFor({ pid: DEAD_PID, kernelSocketPath: PIPE, accessToken: "capability" });
    const probe = vi.fn(async () => Response.json({ status: "ok", pid: DEAD_PID }));
    vi.stubGlobal("fetch", probe);
    const asked: Array<[string, string]> = [];
    // An elevated process answers a medium-integrity `kill(pid, 0)` with EPERM, as another user's does.
    const elevated: DaemonMachine = {
      ...windows([PIPE_NAME]),
      kill: denied,
      capabilityProof: async (socketPath, accessToken) => {
        asked.push([socketPath, accessToken]);
        return "proved";
      },
    };
    await writeFile(stateFile, JSON.stringify(state));
    expect(await lookupDaemon(home, elevated)).toMatchObject({ status: "running", state: { pid: DEAD_PID } });
    expect(asked).toEqual([[PIPE, "capability"]]);
    expect(existsSync(stateFile)).toBe(true);

    // Another user's process on a reused pid holds no such engine: the state is stale, and its URL is never probed.
    probe.mockClear();
    expect(await lookupDaemon(home, { ...elevated, capabilityProof: async () => "refused" })).toEqual({ status: "absent" });
    expect(probe).not.toHaveBeenCalled();
    expect(existsSync(stateFile)).toBe(false);
  });

  it("sends the capability to a daemon this user may signal only once its engine proves it holds it", async () => {
    const stateFile = join(home, DAEMON_STATE_FILE);
    const state = stateFor({ pid: DEAD_PID, kernelSocketPath: PIPE, accessToken: "capability" });
    const sent: Array<string | null> = [];
    vi.stubGlobal("fetch", vi.fn(async (_url: URL, init: RequestInit) => {
      sent.push(new Headers(init.headers).get("x-rerail-access"));
      return Response.json({ status: "ok", pid: DEAD_PID });
    }));
    // A pid Windows gave to another of this user's processes, and the pipe's name made by someone else: no proof.
    await writeFile(stateFile, JSON.stringify(state));
    expect(await lookupDaemon(home, windows([PIPE_NAME]))).toEqual({ status: "absent" });
    expect(sent).toEqual([]);
    expect(existsSync(stateFile)).toBe(false);

    await writeFile(stateFile, JSON.stringify(state));
    expect(await lookupDaemon(home, { ...windows([PIPE_NAME]), ...proving })).toMatchObject({ status: "running", state: { pid: DEAD_PID } });
    expect(sent).toEqual(["capability"]);
  });

  /** When the daemon of the records below stamped `startedAt`. */
  const OLDER_STARTED_AT = 1_700_000_000_000;

  /**
   * A Windows machine where the daemon a state file records runs an engine of a release before the proof, which has no
   * proof to give (`no-proof`), and whose process started at `started`; each start read's limit goes to `limits`.
   */
  function olderEngine(started: number | undefined, limits: number[] = []): DaemonMachine {
    return {
      ...windows([PIPE_NAME]),
      capabilityProof: async () => "no-proof",
      processStartedAt: (pid, timeoutMs) => {
        limits.push(timeoutMs);
        return pid === DEAD_PID ? started : undefined;
      },
    };
  }

  it("finds a daemon whose engine has no proof by when its process started, and sends it nothing", async () => {
    const stateFile = join(home, DAEMON_STATE_FILE);
    const state = stateFor({ pid: DEAD_PID, kernelSocketPath: PIPE, accessToken: "capability", startedAt: OLDER_STARTED_AT });
    const sent: Array<string | null> = [];
    vi.stubGlobal("fetch", vi.fn(async (_url: URL, init: RequestInit) => {
      sent.push(new Headers(init.headers).get("x-rerail-access"));
      return Response.json({ status: "ok", pid: DEAD_PID });
    }));
    // A process keeps its pid for life, so one that started before the record was stamped is the daemon that wrote it.
    // It proved nothing, and its health route wants the capability, so it is asked nothing, and the state the lookup
    // gives holds no capability. Its start is read with what is left of the lookup's own 2 s once the proof took 1.5 s.
    const limits: number[] = [];
    await writeFile(stateFile, JSON.stringify(state));
    vi.useFakeTimers({ toFake: ["Date"], now: Date.now() });
    try {
      const slowProof: DaemonMachine = {
        ...olderEngine(OLDER_STARTED_AT - 600, limits),
        capabilityProof: async () => {
          vi.setSystemTime(Date.now() + 1_500);
          return "no-proof";
        },
      };
      const found = await lookupDaemon(home, slowProof);
      expect(found).toEqual({ status: "older", state: { ...state, accessToken: undefined } });
      expect(found.status === "older" && "accessToken" in found.state).toBe(false);
    } finally {
      vi.useRealTimers();
    }
    expect(sent).toEqual([]);
    expect(existsSync(stateFile)).toBe(true);
    expect(limits).toHaveLength(1);
    expect(limits[0]).toBeGreaterThan(0);
    expect(limits[0]).toBeLessThanOrEqual(500);

    // A process that took the pid once the daemon was gone started later: the record is stale, and nothing is sent.
    sent.length = 0;
    expect(await lookupDaemon(home, olderEngine(OLDER_STARTED_AT + 60_000))).toEqual({ status: "absent" });
    expect(sent).toEqual([]);
    expect(existsSync(stateFile)).toBe(false);

    // A start that cannot be read proves neither: nothing is sent, and the record is kept, as for a busy daemon, so
    // a daemon that still runs is not lost.
    await writeFile(stateFile, JSON.stringify(state));
    expect(await recordedDaemonAlive(state, olderEngine(undefined))).toBe(false);
    expect(await lookupDaemon(home, olderEngine(undefined))).toEqual({ status: "unresponsive", state });
    expect(sent).toEqual([]);
    expect(existsSync(stateFile)).toBe(true);
  });

  // A daemon of a release with the proof always gives it, so a 404 there is another listener: while that daemon shuts
  // down, its pid lives on after its pipe and port are free. The record goes unprobed, as before the 404 was told apart.
  it.each(["0.1.5", "0.2.0"])("drops the record of a daemon of %s whose engine answers 404, and sends it nothing", async (version) => {
    const stateFile = join(home, DAEMON_STATE_FILE);
    const state = stateFor({ pid: DEAD_PID, version, kernelSocketPath: PIPE, accessToken: "capability", startedAt: OLDER_STARTED_AT });
    const sent: string[] = [];
    vi.stubGlobal("fetch", vi.fn(async (url: URL) => {
      sent.push(String(url));
      return Response.json({ status: "ok", pid: DEAD_PID });
    }));
    const limits: number[] = [];
    await writeFile(stateFile, JSON.stringify(state));
    expect(await lookupDaemon(home, olderEngine(OLDER_STARTED_AT - 600, limits))).toEqual({ status: "absent" });
    expect(sent).toEqual([]);
    expect(limits).toEqual([]);
    expect(existsSync(stateFile)).toBe(false);
  });

  // A start read that takes most of the lookup's 2 s, as a cold engine load does, leaves nothing to take from: the
  // daemon is not probed.
  it("finds a daemon whose engine has no proof when its start read takes 1.9 s of the lookup's limit", async () => {
    const state = stateFor({ pid: DEAD_PID, kernelSocketPath: PIPE, accessToken: "capability", startedAt: OLDER_STARTED_AT });
    const sent: string[] = [];
    vi.stubGlobal("fetch", vi.fn(async (url: URL) => {
      sent.push(String(url));
      return Response.json({ status: "ok", pid: DEAD_PID });
    }));
    await writeFile(join(home, DAEMON_STATE_FILE), JSON.stringify(state));
    vi.useFakeTimers({ toFake: ["Date"], now: Date.now() });
    try {
      const slowRead: DaemonMachine = {
        ...olderEngine(OLDER_STARTED_AT - 600),
        processStartedAt: () => {
          vi.setSystemTime(Date.now() + 1_900);
          return OLDER_STARTED_AT - 600;
        },
      };
      expect(await lookupDaemon(home, slowRead)).toMatchObject({ status: "older" });
    } finally {
      vi.useRealTimers();
    }
    expect(sent).toEqual([]);
  });

  // A status of its own: a caller that checks only for a running daemon gets one with health, which it may ask, and the
  // compiler names every caller that must say what it does with this one.
  it("gives a daemon whose engine has no proof a status of its own, so a running daemon always has its health", () => {
    expectTypeOf<Extract<DaemonLookup, { status: "running" }>["health"]>().toEqualTypeOf<DaemonHealth>();
    expectTypeOf<Extract<DaemonLookup, { status: "older" }>>().not.toHaveProperty("health");
  });

  // The audit and every other caller of findRunningDaemon learns it found such a daemon, with no capability to send it.
  it("passes on that a daemon it finds has no proof, with no capability in its state", async () => {
    const state = stateFor({ pid: DEAD_PID, kernelSocketPath: PIPE, accessToken: "capability", nativeToken: "native", startedAt: OLDER_STARTED_AT });
    await writeFile(join(home, DAEMON_STATE_FILE), JSON.stringify(state));
    const found = await findRunningDaemon(home, olderEngine(OLDER_STARTED_AT - 600));
    expect(found?.status).toBe("older");
    expect(found?.state.accessToken).toBeUndefined();
    expect(found?.state.nativeToken).toBeUndefined();
  });

  it("takes a daemon whose engine has no proof for this home's only while this user may signal its process", async () => {
    const stateFile = join(home, DAEMON_STATE_FILE);
    const state = stateFor({ pid: DEAD_PID, kernelSocketPath: PIPE, accessToken: "capability", startedAt: OLDER_STARTED_AT });
    const sent: Array<string | null> = [];
    vi.stubGlobal("fetch", vi.fn(async (_url: URL, init: RequestInit) => {
      sent.push(new Headers(init.headers).get("x-rerail-access"));
      return Response.json({ status: "ok", pid: DEAD_PID });
    }));
    // A process this user may not signal (EPERM) is one it could neither stop nor replace, whenever it started.
    const unsignalable: DaemonMachine = { ...olderEngine(OLDER_STARTED_AT - 600), kill: denied };
    await writeFile(stateFile, JSON.stringify(state));
    expect(await recordedDaemonAlive(state, unsignalable)).toBe(false);
    expect(await lookupDaemon(home, unsignalable)).toEqual({ status: "absent" });
    expect(sent).toEqual([]);
    expect(existsSync(stateFile)).toBe(false);
  });

  // A hook asks whether Rerail runs in its repository before every tool call; the status line and the MCP bridge ask
  // before each read. A lookup alone tells a daemon whose engine has no proof from a stale record, and its caller alone
  // stops or replaces it: every other reader sends it nothing, as an engine that refuses the proof, and reads no start
  // for it, which on Windows loads the engine into the reader's process.
  it("sends a daemon whose engine has no proof nothing outside a lookup, and reads no start for it", async () => {
    const state = stateFor({ pid: DEAD_PID, kernelSocketPath: PIPE, accessToken: "capability", startedAt: OLDER_STARTED_AT });
    const limits: number[] = [];
    expect(await recordedDaemonStatus(state, olderEngine(OLDER_STARTED_AT - 600, limits))).toBe("gone");
    expect(await recordedDaemonAlive(state, olderEngine(OLDER_STARTED_AT - 600, limits))).toBe(false);
    expect(limits).toEqual([]);
  });

  it("stops a daemon whose engine has no proof once its start shows it wrote the record", async () => {
    const stateFile = join(home, DAEMON_STATE_FILE);
    const state = stateFor({ pid: DEAD_PID, kernelSocketPath: PIPE, accessToken: "capability", nativeToken: "native", startedAt: OLDER_STARTED_AT });
    // A daemon of Rerail 0.1.4 or earlier proved nothing, so it is asked nothing: it is ended through its process.
    const asked: string[] = [];
    vi.stubGlobal("fetch", vi.fn(async (url: URL) => {
      const path = new URL(url).pathname;
      asked.push(path);
      return path === "/healthz" ? Response.json({ status: "ok", pid: DEAD_PID }) : new Response(null, { status: 404 });
    }));
    const signals: Array<string | number | undefined> = [];
    let running = true;
    const limits: number[] = [];
    const ends: number[][] = [];
    const machine: DaemonMachine = {
      ...olderEngine(OLDER_STARTED_AT - 600, limits),
      kill: (_pid, signal) => {
        if (!running) throw Object.assign(new Error("kill ESRCH"), { code: "ESRCH" });
        signals.push(signal);
        return true;
      },
      endProcessStartedBy: (pid, startedAt, waitMs) => {
        ends.push([pid, startedAt, waitMs]);
        running = false;
        return "ended";
      },
    };
    await writeFile(stateFile, JSON.stringify(state));
    expect(await stopDaemon(home, machine)).toBe("stopped");
    // The stop's lookup reads the start within the stop's own 10 s, not a hook's 2 s: `rerail install --remove` reads
    // it through Windows PowerShell, which can take longer, and a start not read would keep the record as not
    // answering and end nothing.
    expect(limits[0]).toBeGreaterThan(2_000);
    expect(asked).toEqual([]);
    expect(signals.filter(signal => signal !== 0)).toEqual([]);
    expect(ends).toEqual([[DEAD_PID, OLDER_STARTED_AT, 5_000]]);
    expect(existsSync(stateFile)).toBe(false);
  });

  // The pid passed to another process between the lookup and the end: the one call reads that process's start and
  // spares it, and the record naming it goes.
  it("ends nothing when the pid of a daemon whose engine has no proof has passed to a later process", async () => {
    const stateFile = join(home, DAEMON_STATE_FILE);
    const state = stateFor({ pid: DEAD_PID, kernelSocketPath: PIPE, accessToken: "capability", startedAt: OLDER_STARTED_AT });
    const machine: DaemonMachine = { ...olderEngine(OLDER_STARTED_AT - 600), endProcessStartedBy: () => "later" };
    await writeFile(stateFile, JSON.stringify(state));
    expect(await stopDaemon(home, machine)).toBe("not-daemon");
    expect(existsSync(stateFile)).toBe(false);
  });

  // A record stamped while the clock ran an hour ahead of the time it was set back to: every live process started
  // before that stamp, so its start shows no process wrote the record. The lookup keeps it as not answering, and the
  // stop ends nothing, sends nothing and says why.
  it("keeps the record of a daemon whose engine has no proof and whose start lies an hour past this machine's clock, and ends nothing", async () => {
    const stateFile = join(home, DAEMON_STATE_FILE);
    const state = stateFor({ pid: DEAD_PID, kernelSocketPath: PIPE, accessToken: "capability", startedAt: Date.now() + 3_600_000 });
    const sent: string[] = [];
    vi.stubGlobal("fetch", vi.fn(async (url: URL) => {
      sent.push(String(url));
      return Response.json({ status: "ok", pid: DEAD_PID });
    }));
    const signals: Array<string | number | undefined> = [];
    const ends: number[] = [];
    const machine: DaemonMachine = {
      ...olderEngine(Date.now() - 60_000),
      kill: (_pid, signal) => {
        signals.push(signal);
        return true;
      },
      endProcessStartedBy: pid => {
        ends.push(pid);
        return "ended";
      },
    };
    await writeFile(stateFile, JSON.stringify(state));
    expect(await lookupDaemon(home, machine)).toEqual({ status: "unresponsive", state });
    await expect(stopDaemon(home, machine)).rejects.toThrow(new RegExp(`could not prove that pid ${DEAD_PID}, which .* names, is this home's daemon, so it ended nothing`, "u"));
    expect(ends).toEqual([]);
    expect(signals.filter(signal => signal !== 0)).toEqual([]);
    expect(sent).toEqual([]);
    expect(existsSync(stateFile)).toBe(true);
  });

  // A daemon that exited by itself between the lookup and its end: the end cannot open it, and its pid is free. The stop
  // answers that it stopped, as for any daemon it finds ending, and clears its record.
  it("stops a daemon whose engine has no proof that exited before its end, and clears its record", async () => {
    const stateFile = join(home, DAEMON_STATE_FILE);
    const state = stateFor({ pid: DEAD_PID, kernelSocketPath: PIPE, accessToken: "capability", startedAt: OLDER_STARTED_AT });
    let running = true;
    const machine: DaemonMachine = {
      ...olderEngine(OLDER_STARTED_AT - 600),
      kill: () => {
        if (!running) throw Object.assign(new Error("kill ESRCH"), { code: "ESRCH" });
        return true;
      },
      endProcessStartedBy: () => {
        running = false;
        return "unread";
      },
    };
    await writeFile(stateFile, JSON.stringify(state));
    expect(await stopDaemon(home, machine)).toBe("stopped");
    expect(existsSync(stateFile)).toBe(false);
  });

  // An end that leaves the process running after the stop's kill wait, or that cannot open it while its pid runs, keeps
  // the record, and the stop says so: a later stop finds the daemon again.
  it.each([
    ["is still running after the stop's kill wait", "running", /still running 5s after/u],
    // The wait for the exit fails only after the end was asked, so the stop says the process may have been ended.
    ["cannot open it while its pid runs", "unread", /could not prove that pid \d+, which .* names, is this home's daemon, or that it ended: Rerail could not open the process, read its start, or wait for its exit once it asked Windows to end it\./u],
  ] as const)("keeps the record of a daemon whose engine has no proof when its end %s", async (_how, end, said) => {
    const stateFile = join(home, DAEMON_STATE_FILE);
    const state = stateFor({ pid: DEAD_PID, kernelSocketPath: PIPE, accessToken: "capability", startedAt: OLDER_STARTED_AT });
    const machine: DaemonMachine = { ...olderEngine(OLDER_STARTED_AT - 600), endProcessStartedBy: () => end };
    await writeFile(stateFile, JSON.stringify(state));
    await expect(stopDaemon(home, machine)).rejects.toThrow(said);
    expect(existsSync(stateFile)).toBe(true);
  });

  /** This checkout: the package the hooks under test run from. */
  const OWN_ROOT = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..");
  const OTHER_ROOT = String.raw`C:\Users\me\AppData\Roaming\npm\node_modules\@neralabs\rerail`;

  /** Where a record names a daemon: its URL and its engine pipe. */
  interface RecordedAt { url: string; pipe: string }

  /**
   * A Windows machine whose daemon.json in `home` names a live daemon of Rerail 0.1.4 or earlier, launched from
   * `packageRoot`, whose process started at `started` (undefined: its start cannot be read), at `where`. Each request to
   * its URL, each signal to its pid and each launch goes to `events`, in order. A launched daemon's pid is one no process
   * holds here, so it reads as exited at once, whether or not the earlier daemon still runs: a start ends without its
   * 15 s wait, and the order of events alone decides.
   */
  async function besideOlderDaemon(
    started: number | undefined,
    packageRoot: string,
    events: string[],
    where: RecordedAt = { url: "http://127.0.0.1:1/", pipe: PIPE },
  ): Promise<DaemonMachine> {
    const state = stateFor({
      pid: DEAD_PID, version: "0.1.4", kernelSocketPath: where.pipe, accessToken: "capability", nativeToken: "native", startedAt: OLDER_STARTED_AT, packageRoot, url: where.url,
    });
    vi.stubGlobal("fetch", vi.fn(async (url: URL) => {
      const path = new URL(url).pathname;
      events.push(path);
      return path === "/healthz" ? Response.json({ status: "ok", pid: DEAD_PID }) : new Response(null, { status: 404 });
    }));
    await writeFile(join(home, DAEMON_STATE_FILE), JSON.stringify(state));
    let running = true;
    return {
      ...olderEngine(started),
      pipes: () => [pipeNameOf(where.pipe)],
      env: { RERAIL_HOME: home },
      // A signal ends it, as one ends a daemon of 0.1.4, so a caller that signals it goes on to what it does next.
      kill: (pid, signal) => {
        if (pid !== DEAD_PID || !running) throw Object.assign(new Error("kill ESRCH"), { code: "ESRCH" });
        if (signal !== 0) {
          events.push(String(signal));
          running = false;
        }
        return true;
      },
      endProcessStartedBy: () => {
        events.push("end");
        running = false;
        return "ended";
      },
      spawnDetached: () => {
        events.push("launch");
        return { pid: DEAD_PID - 1 };
      },
    };
  }

  /** A hook's start in `home`, from this checkout's package, as a session's start makes it. */
  async function hookStart(machine: DaemonMachine): Promise<StartDaemonResult> {
    const control = { home, packageRoot: OWN_ROOT, ensureSqlite: async (root: string) => ({ prefix: root, rebuilt: false }) };
    return await startDaemonForPackage(control, { dev: true, port: 0 }, machine);
  }

  // A hook's start before it sends its settings replaces a daemon of another install. One whose engine has no proof
  // (Rerail 0.1.4 or earlier) is ended first, as `rerail daemon stop` ends it: left running, it would keep its engine
  // pipe and the database open beside the hook's daemon, with no record naming it, and its own later starts would fail.
  // It predates the fields a hook sends, so a hook's start replaces it even when it ran from the hook's own package.
  it.each([
    ["another install", OTHER_ROOT],
    ["the hook's own package", OWN_ROOT],
  ])("ends a daemon whose engine has no proof, launched from %s, before a hook's start launches its own", async (_from, packageRoot) => {
    const events: string[] = [];
    const machine = await besideOlderDaemon(OLDER_STARTED_AT - 600, packageRoot, events);
    await expect(hookStart(machine)).rejects.toThrow(/exited/u);
    expect(events).toEqual(["end", "launch"]);
  });

  // A person who upgraded runs `rerail daemon start` beside the earlier release's daemon: the start ends it through its
  // process, as a hook's start does, and launches this release's, so one command is enough.
  it("ends a daemon whose engine has no proof before `rerail daemon start` launches its own", async () => {
    const events: string[] = [];
    const machine = await besideOlderDaemon(OLDER_STARTED_AT - 600, OWN_ROOT, events);
    const control = { home, packageRoot: OWN_ROOT, ensureSqlite: async (root: string) => ({ prefix: root, rebuilt: false }) };
    await expect(startDaemon(control, { dev: true, port: 0 }, machine)).rejects.toThrow(/exited/u);
    expect(events).toEqual(["end", "launch"]);
  });

  // The start names the daemon it ended only when the end answered that it ended it: a pid that passed to a later
  // process since the lookup was let alone, and a daemon whose end could not be read and whose pid was free afterwards
  // may have exited by itself or by that end, so the start says nothing of either.
  it.each([
    ["ended", { pid: DEAD_PID, version: "0.1.4" }],
    ["later", undefined],
    ["unread", undefined],
  ] as const)("names the daemon whose engine has no proof that `rerail daemon start` ended when its end answers %s", async (end, replaced) => {
    const older = await besideOlderDaemon(OLDER_STARTED_AT - 600, OWN_ROOT, []);
    const launched = DEAD_PID - 1;
    vi.stubGlobal("fetch", vi.fn(async () => Response.json({ status: "ok", pid: launched })));
    let running = true;
    const machine: DaemonMachine = {
      ...older,
      kill: pid => {
        if (pid === launched || (pid === DEAD_PID && running)) return true;
        throw Object.assign(new Error("kill ESRCH"), { code: "ESRCH" });
      },
      endProcessStartedBy: () => {
        running = end === "later";
        return end;
      },
      spawnDetached: () => {
        writeFileSync(join(home, DAEMON_STATE_FILE), JSON.stringify(stateFor({ pid: launched, kernelSocketPath: PIPE })));
        return { pid: launched };
      },
    };
    const control = { home, packageRoot: OWN_ROOT, ensureSqlite: async (root: string) => ({ prefix: root, rebuilt: false }) };
    const result = await startDaemon(control, { dev: true, port: 0 }, machine);
    expect(result.started).toBe(true);
    expect(result.replaced).toEqual(replaced);
  });

  // A daemon of Rerail 0.1.4 or earlier writes no `starting` beside the home's lock, so a start never waits for it as a
  // daemon still in its start: it ends it, waits outside the start lock for its own launch while that one is in its
  // start, and names the daemon it ended once its launch answers.
  it("ends a daemon whose engine has no proof that holds the home, never waiting for it as one in its start, and names it once its own launch answers after its start", async () => {
    const events: string[] = [];
    const older = await besideOlderDaemon(OLDER_STARTED_AT - 600, OWN_ROOT, events);
    await holdHome(home, DEAD_PID);
    const launched = DEAD_PID - 1;
    let probes = 0;
    // The launch's first probe finds it in its start, and it answers from the next on.
    vi.stubGlobal("fetch", vi.fn(async () => ((probes += 1) === 1 ? new Response(null, { status: 503 }) : Response.json({ status: "ok", pid: launched }))));
    let running = true;
    const machine: DaemonMachine = {
      ...older,
      homeDaemonLockHeld: () => true,
      kill: pid => {
        if (pid === launched || (pid === DEAD_PID && running)) return true;
        throw Object.assign(new Error("kill ESRCH"), { code: "ESRCH" });
      },
      endProcessStartedBy: () => {
        events.push("end");
        running = false;
        return "ended";
      },
      spawnDetached: ({ args }) => {
        // The port the ended daemon had, tried first, so a link shown for it still answers.
        events.push(`launch, port first ${args.includes("--prefer-port") ? args[args.indexOf("--prefer-port") + 1] : "unset"}`);
        writeFileSync(join(home, LOCKS_DIR, "daemon.json"), JSON.stringify({ pid: launched, starting: true }));
        writeFileSync(join(home, DAEMON_STATE_FILE), JSON.stringify(stateFor({ pid: launched, kernelSocketPath: PIPE })));
        return { pid: launched };
      },
    };
    const told: number[] = [];
    const control = { home, packageRoot: OWN_ROOT, onWaiting: (pid: number) => void told.push(pid), ensureSqlite: async (root: string) => ({ prefix: root, rebuilt: false }) };
    const result = await startDaemon(control, { dev: true, port: 0 }, machine);
    expect(result).toMatchObject({ started: true, daemon: { state: { pid: launched } }, replaced: { pid: DEAD_PID, version: "0.1.4" } });
    expect(events).toEqual(["end", "launch, port first 1"]);
    expect(told).toEqual([]);
    expect(probes).toBe(2);
  });

  // A daemon of Rerail 0.1.4 or earlier holds no lock, so a daemon of this release can take the home while a start
  // looks. The start ends the older one first and launches its own, never waiting for the other in its start: that
  // daemon takes the home at the lookup's read of the older one's start, and exits at once if the start waits for it.
  it("ends a daemon whose engine has no proof that a start found while a daemon of this release took the home", async () => {
    const events: string[] = [];
    const older = await besideOlderDaemon(OLDER_STARTED_AT - 600, OWN_ROOT, events);
    await mkdir(join(home, LOCKS_DIR), { recursive: true });
    const launched = DEAD_PID - 1;
    const other = DEAD_PID - 2;
    vi.stubGlobal("fetch", vi.fn(async () => Response.json({ status: "ok", pid: launched })));
    let running = true;
    let otherRuns = true;
    const machine: DaemonMachine = {
      ...older,
      homeDaemonLockHeld: () => true,
      processStartedAt: (pid, timeoutMs) => {
        if (pid === DEAD_PID) writeFileSync(join(home, LOCKS_DIR, "daemon.json"), JSON.stringify({ pid: other, starting: true }));
        return older.processStartedAt(pid, timeoutMs);
      },
      kill: pid => {
        if (pid === launched || (pid === other && otherRuns) || (pid === DEAD_PID && running)) return true;
        throw Object.assign(new Error("kill ESRCH"), { code: "ESRCH" });
      },
      endProcessStartedBy: () => {
        events.push("end");
        running = false;
        return "ended";
      },
      spawnDetached: () => {
        events.push("launch");
        writeFileSync(join(home, DAEMON_STATE_FILE), JSON.stringify(stateFor({ pid: launched, kernelSocketPath: PIPE })));
        return { pid: launched };
      },
    };
    const told: number[] = [];
    const onWaiting = (pid: number): void => {
      told.push(pid);
      otherRuns = false;
    };
    const control = { home, packageRoot: OWN_ROOT, onWaiting, ensureSqlite: async (root: string) => ({ prefix: root, rebuilt: false }) };
    const result = await startDaemon(control, { dev: true, port: 0 }, machine);
    expect(told).toEqual([]);
    expect(events).toEqual(["end", "launch"]);
    expect(result).toMatchObject({ started: true, daemon: { state: { pid: launched } }, replaced: { pid: DEAD_PID, version: "0.1.4" } });
  });

  // Every event of a session after its start asks the same: a daemon whose engine has no proof does not take it, even
  // when it ran from the hook's own package. Its replacement ends here at the end of its process, which the test makes
  // fail.
  it("sends no event of a session to a daemon whose engine has no proof, launched from the hook's own package", async () => {
    const events: string[] = [];
    const older = await besideOlderDaemon(OLDER_STARTED_AT - 600, OWN_ROOT, events);
    const machine: DaemonMachine = {
      ...older,
      endProcessStartedBy: () => {
        throw new Error("the replacement reached the end of its process");
      },
    };
    await expect(runningDaemonEngineEndpoint(undefined, machine)).rejects.toThrow(/reached the end of its process/u);
    expect(events).toEqual([]);
  });

  // With RERAIL_AUTOSTART=0 the person runs the daemon and a hook replaces none, so it sends that daemon nothing and
  // says it is not the active package's, as for a daemon of another install. Its record stays for the stop, which the
  // message names first: `rerail daemon start` answers that a daemon already runs.
  it("sends no event of a session to a daemon whose engine has no proof while RERAIL_AUTOSTART=0 keeps it", async () => {
    const events: string[] = [];
    const older = await besideOlderDaemon(OLDER_STARTED_AT - 600, OWN_ROOT, events);
    const machine: DaemonMachine = { ...older, env: { RERAIL_HOME: home, RERAIL_AUTOSTART: "0" } };
    // The error a session's start answers with the line that tells the person (`answerAutostartOff`).
    const refused = runningDaemonEngineEndpoint(undefined, machine);
    await expect(refused).rejects.toThrow(new OtherDaemonKeptError(
      "RERAIL_AUTOSTART=0 requires a daemon from the active Rerail package, and the running one is from another Rerail package or an earlier release; run rerail daemon stop, then rerail daemon start, or set RERAIL_ENGINE_SOCKET",
    ));
    await expect(refused).rejects.toBeInstanceOf(OtherDaemonKeptError);
    expect(events).toEqual([]);
    expect(existsSync(join(home, DAEMON_STATE_FILE))).toBe(true);
  });

  // A start does not replace a daemon it could not tell apart when it looked and found only later, as for a busy daemon
  // of another install: the hook sends one whose engine has no proof nothing either, and says why.
  it("sends no event to a daemon whose engine has no proof found only after a hook's start looked", async () => {
    const events: string[] = [];
    const older = await besideOlderDaemon(OLDER_STARTED_AT - 600, OWN_ROOT, events);
    let reads = 0;
    const machine: DaemonMachine = { ...older, processStartedAt: () => (++reads === 1 ? undefined : OLDER_STARTED_AT - 600) };
    const refused = daemonEngineEndpoint(true, undefined, machine);
    await expect(refused).rejects.toThrow(
      new Error("the running Rerail daemon is from another Rerail package or an earlier release; run rerail daemon stop, then rerail daemon start"),
    );
    await expect(refused).rejects.not.toBeInstanceOf(OtherDaemonKeptError);
    expect(events).toEqual([]);
  });

  // Nothing proves that daemon this home's or another process, so its record is kept as a busy daemon's: the hook's
  // start launches no second daemon beside one that may still run, and sends it nothing.
  it("launches no hook's daemon beside a daemon whose engine has no proof and whose start cannot be read", async () => {
    const events: string[] = [];
    const machine = await besideOlderDaemon(undefined, OTHER_ROOT, events);
    await expect(hookStart(machine)).rejects.toThrow(/alive but not answering/u);
    expect(events).toEqual([]);
    expect(existsSync(join(home, DAEMON_STATE_FILE))).toBe(true);
  });

  /** Listeners on the engine pipe and the port a record names, and each connection either heard, in order. */
  interface Listening extends RecordedAt {
    heard: string[];
    /** Resolves at the first connection: a caller that sent something may then wait on a daemon that never comes. */
    connected: Promise<void>;
    close: () => Promise<void>;
  }

  /**
   * Listens where a record of a daemon whose engine has no proof points, as another user may once that daemon let go of
   * its pipe and port: the pipe, a fresh name in Windows' one namespace, hangs up on each connection, and the port
   * answers each request as the daemon's health would. Elsewhere a pipe's path is a file name, which the listener and
   * every caller resolve from this process's folder, so that folder is `home` until the listeners close.
   */
  async function listenWhereRecorded(): Promise<Listening> {
    const folder = process.cwd();
    if (process.platform !== "win32") process.chdir(home);
    const heard: string[] = [];
    const first = Promise.withResolvers<void>();
    const hear = (what: string): void => {
      heard.push(what);
      first.resolve();
    };
    const pipe = `${String.raw`\\.\pipe\rerail-`}${randomBytes(12).toString("hex")}-${process.pid.toString(16)}`;
    const engine = createServer(socket => socket.destroy()).on("connection", () => hear("pipe")).listen(pipe);
    const port = createHttpServer((_request, response) => response.end(JSON.stringify({ status: "ok", pid: DEAD_PID })))
      .on("connection", () => hear("port")).listen(0, "127.0.0.1");
    await Promise.all([once(engine, "listening"), once(port, "listening")]).catch((error: unknown) => {
      process.chdir(folder);
      throw error;
    });
    const close = async (): Promise<void> => {
      port.closeAllConnections();
      await Promise.all([new Promise(done => engine.close(done)), new Promise(done => port.close(done))]);
      process.chdir(folder);
    };
    return { pipe, url: `http://127.0.0.1:${(port.address() as AddressInfo).port}/`, heard, connected: first.promise, close };
  }

  /** Sends an event to `endpoint` as a hook and the event stream send each event to the endpoint they are handed. */
  async function sendEvent(endpoint: EngineEndpoint): Promise<void> {
    await ingestEngineEvent(endpoint, { kind: "session-start", eventId: "s:start", session: { host: "claude-code", sessionId: "s", cwd: home } });
  }

  // A session's events after its first ask for the daemon without replacing another package's, and a daemon whose
  // engine has no proof still takes none of them: under RERAIL_AUTOSTART=0, which replaces nothing, and beside one a
  // start found only after it looked. The pipe and the port hear nothing, and the error says what to run.
  it.each([
    [
      "RERAIL_AUTOSTART=0 keeps it",
      (machine: DaemonMachine): DaemonMachine => ({ ...machine, env: { RERAIL_HOME: home, RERAIL_AUTOSTART: "0" } }),
      new OtherDaemonKeptError("RERAIL_AUTOSTART=0 requires a daemon from the active Rerail package, and the running one is from another Rerail package or an earlier release; run rerail daemon stop, then rerail daemon start, or set RERAIL_ENGINE_SOCKET"),
    ],
    [
      "a start found it only after it looked",
      (machine: DaemonMachine): DaemonMachine => {
        let reads = 0;
        return { ...machine, processStartedAt: () => (++reads === 1 ? undefined : OLDER_STARTED_AT - 600) };
      },
      new Error("the running Rerail daemon is from another Rerail package or an earlier release; run rerail daemon stop, then rerail daemon start"),
    ],
  ])("sends a session's later events nothing beside a daemon whose engine has no proof when %s, and says why", async (_when, as, said) => {
    const listening = await listenWhereRecorded();
    try {
      const machine = as(await besideOlderDaemon(OLDER_STARTED_AT - 600, OWN_ROOT, [], listening));
      vi.unstubAllGlobals();
      await expect(daemonEngineEndpoint(false, undefined, machine).then(sendEvent)).rejects.toThrow(said);
      expect(listening.heard).toEqual([]);
    } finally {
      await listening.close();
    }
  });

  // While a daemon shuts down, its pid lives on after it let go of its pipe and port, and another user may take both:
  // a daemon whose engine has no proof is found by its start alone, so no caller that takes a daemon from a lookup
  // connects to either, nor hands on an endpoint an event goes to. Set-up looks, stops and starts through the lookup,
  // the stop and the start, the uninstall through the stop, the audit through findRunningDaemon, and a pi or omp
  // session through a hook's start.
  it.each<[string, (machine: DaemonMachine) => Promise<unknown>]>([
    ["status and the support bundle", async machine => await lookupDaemon(home, machine)],
    ["rerail daemon stop", async machine => await stopDaemon(home, machine)],
    ["rerail daemon start", async machine => await startDaemon({ home, packageRoot: OWN_ROOT, ensureSqlite: async (root: string) => ({ prefix: root, rebuilt: false }) }, { dev: true, port: 0 }, machine)],
    ["a hook's start", async machine => await hookStart(machine)],
    ["a hook's event", async machine => {
      const found = await runningDaemonEngineEndpoint(undefined, machine);
      if (found.status === "running") await sendEvent(found.endpoint);
    }],
    ["a session's start", async machine => await sendEvent(await daemonEngineEndpoint(true, undefined, machine))],
    ["a session's later event", async machine => await sendEvent(await daemonEngineEndpoint(false, undefined, machine))],
    ["a session's later event under RERAIL_AUTOSTART=0", async machine => await sendEvent(await daemonEngineEndpoint(false, undefined, { ...machine, env: { RERAIL_HOME: home, RERAIL_AUTOSTART: "0" } }))],
    ["the audit's lookup", async machine => await findRunningDaemon(home, machine)],
  ])("sends nothing to the pipe or the port of a daemon whose engine has no proof: %s", async (_caller, call) => {
    const listening = await listenWhereRecorded();
    try {
      const machine = await besideOlderDaemon(OLDER_STARTED_AT - 600, OWN_ROOT, [], listening);
      vi.unstubAllGlobals();
      await Promise.race([call(machine).catch(() => undefined), listening.connected]);
      expect(listening.heard).toEqual([]);
    } finally {
      await listening.close();
    }
  });

  // This machine reads a process's start through the engine, so a status or a hook beside a daemon of Rerail 0.1.4 or
  // earlier starts no process for it: neither the second Windows PowerShell costs nor one a policy blocks.
  // The uninstall stops the daemon on this machine as a process that loads no engine reads it: it deletes the engine's
  // folder next, and Windows keeps a loaded DLL from being deleted.
  it("gives a process that must not load the engine this machine's platform for its reads", () => {
    expect(MACHINE_WITHOUT_ENGINE.platform).toBe(process.platform);
  });

  /**
   * The uninstall's machine ends a daemon whose engine has no proof (`endProcessStartedBy`) on `machine`, the rest of it
   * `olderEngine`'s, whose pid runs until that end says `ended`. Each process the end starts is `spawnSync`'s, run by
   * `start`, with its program, arguments and bound going to `starts`.
   */
  async function stopOlderOnUninstallMachine(start: (options: childProcess.SpawnSyncOptions, program: string) => childProcess.SpawnSyncReturns<string>, starts: unknown[]): Promise<StopDaemonResult> {
    vi.mocked(childProcess.spawnSync).mockImplementation(((program: string, args: readonly string[], options: childProcess.SpawnSyncOptions) => {
      starts.push({ program, args, timeout: options.timeout });
      return start(options, program);
    }) as unknown as typeof childProcess.spawnSync);
    let running = true;
    const machine: DaemonMachine = {
      ...olderEngine(OLDER_STARTED_AT - 600),
      kill: () => {
        if (!running) throw Object.assign(new Error("kill ESRCH"), { code: "ESRCH" });
        return true;
      },
      endProcessStartedBy: (pid, startedAt, waitMs) => {
        const end = machineWithoutEngine("win32").endProcessStartedBy(pid, startedAt, waitMs);
        running = end !== "ended";
        return end;
      },
    };
    await writeFile(join(home, DAEMON_STATE_FILE), JSON.stringify(stateFor({ pid: DEAD_PID, kernelSocketPath: PIPE, accessToken: "capability", startedAt: OLDER_STARTED_AT })));
    try {
      return await stopDaemon(home, machine);
    } finally {
      vi.mocked(childProcess.spawnSync).mockReset();
    }
  }

  // The uninstall ends such a daemon through the engine in a child Node process, which has exited before the uninstall
  // deletes the engine's folder: the child gets the kill's wait for the exit on top of its own bound.
  it("ends a daemon whose engine has no proof through the engine in a child process on the uninstall's machine", async () => {
    const { spawnSync: runSync } = await vi.importActual<typeof childProcess>("node:child_process");
    const starts: unknown[] = [];
    const result = await stopOlderOnUninstallMachine(options => runSync(process.execPath, ["-e", "process.stdout.write('{\"end\":\"ended\"}\\n')"], { ...options, encoding: "utf8" }), starts);
    expect(result).toBe("stopped");
    const args = [join(PACKAGE_ROOT, ENTRY_POINTS.processReader), "end", String(DEAD_PID), String(OLDER_STARTED_AT), "5000"];
    expect(starts).toEqual([{ program: process.execPath, args, timeout: ENGINE_READER_ANSWER_MS + 5_000 }]);
    expect(existsSync(join(home, DAEMON_STATE_FILE))).toBe(false);
  });

  // A child ended at its bound may have ended the process or not: while its pid runs, the stop keeps the record and says
  // that the read did not answer, apart from an end that could not open or read the process.
  it("keeps the record and says the end did not answer when the uninstall's child never answers the end of a daemon whose engine has no proof", async () => {
    const ended = Object.assign(new Error("spawnSync node ETIMEDOUT"), { code: "ETIMEDOUT" });
    const starts: unknown[] = [];
    const never = (): childProcess.SpawnSyncReturns<string> => ({ pid: 0, output: [null, "", ""], stdout: "", stderr: "", status: null, signal: "SIGTERM", error: ended });
    await expect(stopOlderOnUninstallMachine(never, starts)).rejects.toThrow(
      new RegExp(`read of when pid ${DEAD_PID}, which .+ names, started did not answer within 35 s, so Rerail could not tell whether it is this home's daemon, or whether it ended it\\. See its command line`, "u"),
    );
    expect(starts).toHaveLength(1);
    expect(existsSync(join(home, DAEMON_STATE_FILE))).toBe(true);
  });

  // An install whose engine is missing or does not load must still be removable: the child then exits without an answer,
  // and the end goes through Windows PowerShell as before, given the stop's 10 s for PowerShell's own start on top of
  // the kill's wait for the exit, the wait the child was given.
  it("ends a daemon whose engine has no proof through Windows PowerShell on the uninstall's machine when the child gives no answer", async () => {
    const starts: unknown[] = [];
    const exited = (stdout: string, status: number): childProcess.SpawnSyncReturns<string> => ({ pid: 1, output: [null, stdout, ""], stdout, stderr: "", status, signal: null });
    const powerShell = /\\powershell\.exe$/iu;
    const result = await stopOlderOnUninstallMachine((_options, program) => (powerShell.test(program) ? exited("asked\r\nended\r\n", 0) : exited("", 3)), starts);
    expect(result).toBe("stopped");
    const waitMs = 5_000;
    const args = [join(PACKAGE_ROOT, ENTRY_POINTS.processReader), "end", String(DEAD_PID), String(OLDER_STARTED_AT), String(waitMs)];
    expect(starts).toEqual([
      { program: process.execPath, args, timeout: ENGINE_READER_ANSWER_MS + waitMs },
      { program: expect.stringMatching(powerShell), args: expect.any(Array), timeout: 10_000 + waitMs },
    ]);
    expect(existsSync(join(home, DAEMON_STATE_FILE))).toBe(false);
  });

  it.runIf(process.platform === "win32")("finds a daemon whose engine has no proof on this machine, starting no process for it", async () => {
    const daemon = spawn(process.execPath, ["-e", "setInterval(() => {}, 1e6)"], { stdio: "ignore" });
    const pipe = defaultEngineSocketPath(join(home, "rerail.sqlite"), "win32");
    // An engine of 0.1.4 answers 404 to every path but its events, the proof's among them.
    const engine = createHttpServer((_request, response) => {
      response.statusCode = 404;
      response.end();
    });
    engine.listen(pipe);
    await once(engine, "listening");
    try {
      // A daemon stamps startedAt once it has started, 0.6 s or more after Windows created its process; stamped at
      // once here, Node's clock and the one Windows stamps a creation with can differ by a tick, so it gets a second.
      const state = stateFor({ pid: daemon.pid!, kernelSocketPath: pipe, accessToken: "capability", startedAt: Date.now() + 1_000 });
      vi.stubGlobal("fetch", vi.fn(async () => Response.json({ status: "ok", pid: daemon.pid })));
      await writeFile(join(home, DAEMON_STATE_FILE), JSON.stringify(state));
      const spawned = vi.mocked(childProcess.spawnSync).mock.calls.length;
      expect(await lookupDaemon(home)).toMatchObject({ status: "older", state: { pid: daemon.pid } });
      expect(vi.mocked(childProcess.spawnSync).mock.calls.length).toBe(spawned);
    } finally {
      engine.close();
      const closed = once(daemon, "close");
      daemon.kill();
      await closed;
    }
  });

  describe("the engine pipe RERAIL_ENGINE_SOCKET names", () => {
    const asked: Array<[string, string, number]> = [];
    const held: Array<[string, number]> = [];
    const STARTED = 1_700_000_000_000;
    beforeEach(() => {
      asked.length = 0;
      held.length = 0;
    });
    /** Windows (unless `platform` says otherwise) with the pipe listed, its engine answering the proof `answer`. */
    const answering = (answer: EngineProofAnswer, platform: NodeJS.Platform = "win32", server: PipeServerAnswer = "no-pipe"): DaemonMachine => fakeMachine(platform, {
      env: { RERAIL_HOME: home },
      kill: () => true,
      pipes: () => [PIPE_NAME],
      capabilityProof: async (socketPath, accessToken, timeoutMs) => {
        asked.push([socketPath, accessToken, timeoutMs]);
        return answer;
      },
      pipeServer: async (socketPath, timeoutMs) => {
        held.push([socketPath, timeoutMs]);
        return server;
      },
    });
    const recordState = async (overrides: Partial<DaemonState>) => await writeFile(join(home, DAEMON_STATE_FILE), JSON.stringify(stateFor(overrides)));
    /** `body`'s answer, with Date.now standing at `STARTED` while it runs, moved on only by the `advance` it is given. */
    const atStandInTime = async <T,>(body: (advance: (ms: number) => void) => Promise<T>): Promise<T> => {
      let now = STARTED;
      const clock = vi.spyOn(Date, "now").mockImplementation(() => now);
      try {
        return await body(ms => {
          now += ms;
        });
      } finally {
        clock.mockRestore();
      }
    };
    const notOurs = `the engine pipe ${PIPE} is not this Rerail home's daemon`;
    const notShown = `the engine pipe ${PIPE} could not be shown to be this Rerail home's daemon`;
    /** What the hook says once Windows named no holder and the engine gave no proof: the reason it gave none. */
    const unproved = (why: string) => `${notShown}: Windows named no process as its holder, and ${why}, so nothing was sent to it`;

    it("asks Windows which process holds it first, and its engine to prove it holds the capability only when Windows names none, within a wait the event shares", async () => {
      await recordState({ kernelSocketPath: PIPE, accessToken: "capability", pid: DEAD_PID, startedAt: STARTED });
      const endpoint = await atStandInTime(async () => await engineEndpointAt(PIPE, undefined, answering("proved")));
      expect(endpoint).toEqual({ socketPath: PIPE, accessToken: "capability", proofTookMs: 0 });
      const file = join(home, DAEMON_STATE_FILE);
      await expect(engineEndpointAt(PIPE, undefined, answering("refused"))).rejects.toThrow(unproved(`the engine on it did not prove it holds the capability in ${file}`));
      await expect(engineEndpointAt(PIPE, undefined, answering("silent"))).rejects.toThrow(unproved(`the engine on it did not prove within 30 s that it holds the capability in ${file}`));
      expect(held).toEqual(Array(3).fill([PIPE, ENGINE_ANSWER_WAIT_MS]));
      expect(asked).toEqual(Array(3).fill([PIPE, "capability", ENGINE_ANSWER_WAIT_MS]));
    });

    it("is sent nothing, not even the proof's challenge, when Windows names another process as its holder, and the hook says which", async () => {
      // The other process began before the daemon daemon.json records stamped its start, so only its pid tells them apart.
      // Its server could act as this user once it read a write of the hook's, so not even an engine that would prove
      // itself is asked.
      await recordState({ kernelSocketPath: PIPE, accessToken: "capability", pid: DEAD_PID, startedAt: STARTED });
      const other = { pid: DEAD_PID + 1, startedAt: STARTED - 1 };
      const why = `${notOurs}: Windows names process ${DEAD_PID + 1} as its holder, and ${join(home, DAEMON_STATE_FILE)} records process ${DEAD_PID}, so nothing was sent to it`;
      for (const answer of ["proved", "refused", "silent"] as const) {
        await expect(engineEndpointAt(PIPE, undefined, answering(answer, "win32", other))).rejects.toThrow(why);
      }
      expect(asked).toEqual([]);
      expect(held).toEqual(Array(3).fill([PIPE, ENGINE_ANSWER_WAIT_MS]));
    });

    /**
     * `machine` with Windows taking `freedAfterMs` of the stand-in clock to free an instance of the pipe before it names
     * the holder, as while other clients take every instance, and the engine `proofMs` to answer the proof.
     */
    const slowed = (machine: DaemonMachine, advance: (ms: number) => void, freedAfterMs: number, proofMs = 0): DaemonMachine => ({
      ...machine,
      pipeServer: async (socketPath, timeoutMs) => {
        advance(freedAfterMs);
        return await machine.pipeServer(socketPath, timeoutMs);
      },
      capabilityProof: async (socketPath, accessToken, timeoutMs) => {
        advance(proofMs);
        return await machine.capabilityProof(socketPath, accessToken, timeoutMs);
      },
    });

    it("gives the engine's proof the whole wait from when Windows named no holder, however long Windows took to answer, and the event how long the proof took", async () => {
      await recordState({ kernelSocketPath: PIPE, accessToken: "capability", pid: DEAD_PID, startedAt: STARTED });
      const other = answering("proved");
      const took = await atStandInTime(async advance => {
        const proofs: Array<number | undefined> = [];
        for (const freedAfterMs of [10_000, ENGINE_ANSWER_WAIT_MS - 1_000]) {
          const { proofTookMs } = await engineEndpointAt(PIPE, undefined, slowed(other, advance, freedAfterMs, 12_000));
          proofs.push(proofTookMs);
        }
        return proofs;
      });
      expect(asked.map(([, , timeoutMs]) => timeoutMs)).toEqual([ENGINE_ANSWER_WAIT_MS, ENGINE_ANSWER_WAIT_MS]);
      expect(took).toEqual([12_000, 12_000]);
    });

    it("is asked the home's proof when daemon.json names another pipe, and sent nothing without it", async () => {
      // The daemon moved to a pipe of its own because another process held the default name first.
      await recordState({ kernelSocketPath: fallbackPipe(PIPE), accessToken: "capability" });
      await expect(engineEndpointAt(PIPE, undefined, answering("refused"))).rejects.toThrow(notShown);
      expect(await engineEndpointAt(PIPE, undefined, answering("proved"))).toMatchObject({ socketPath: PIPE, accessToken: "capability" });
      expect(asked.map(([socketPath, accessToken]) => [socketPath, accessToken])).toEqual(Array(2).fill([PIPE, "capability"]));
    });

    it("is sent nothing when there is no daemon.json to say which engine it must be", async () => {
      const ours = { pid: DEAD_PID, startedAt: STARTED - 1 };
      await expect(engineEndpointAt(PIPE, undefined, answering("proved", "win32", ours))).rejects.toThrow(`no daemon.json in ${home} says which engine the pipe ${PIPE} must be`);
      expect(asked).toEqual([]);
      expect(held).toEqual([]);
    });

    describe("named in a daemon.json that records no capability, as a daemon before Rerail 0.1.1 wrote it", () => {
      beforeEach(async () => {
        await recordState({ kernelSocketPath: PIPE, pid: DEAD_PID, startedAt: STARTED });
      });

      it("is sent the event, with no capability, when Windows names the daemon daemon.json records as its holder", async () => {
        expect(await engineEndpointAt(PIPE, undefined, answering("refused", "win32", { pid: DEAD_PID, startedAt: STARTED - 1 }))).toEqual({ socketPath: PIPE });
        expect(held).toEqual([[PIPE, ENGINE_ANSWER_WAIT_MS]]);
        expect(asked).toEqual([]);
      });

      it("is sent nothing, and the hook says why, when Windows names another process or none", async () => {
        const another = `${notOurs}: Windows names process ${DEAD_PID + 1} as its holder, and ${join(home, DAEMON_STATE_FILE)} records process ${DEAD_PID}`;
        await expect(engineEndpointAt(PIPE, undefined, answering("proved", "win32", { pid: DEAD_PID + 1, startedAt: STARTED - 1 }))).rejects.toThrow(another);
        const none = unproved(`${join(home, DAEMON_STATE_FILE)} records no capability for the engine to prove`);
        await expect(engineEndpointAt(PIPE, undefined, answering("proved"))).rejects.toThrow(none);
        expect(asked).toEqual([]);
      });
    });

    describe("held, as Windows says, by the process daemon.json records", () => {
      beforeEach(async () => {
        await recordState({ kernelSocketPath: PIPE, accessToken: "capability", pid: DEAD_PID, startedAt: STARTED });
      });

      it("is sent the capability at once, with no proof asked, whether its engine would prove, refuse as a daemon of Rerail 0.1.4 or earlier does, or say nothing", async () => {
        const answers = [["proved", STARTED], ["refused", STARTED - 60_000], ["silent", STARTED]] as const;
        for (const [answer, startedAt] of answers) {
          const endpoint = await atStandInTime(async () => await engineEndpointAt(PIPE, undefined, answering(answer, "win32", { pid: DEAD_PID, startedAt })));
          expect(endpoint).toEqual({ socketPath: PIPE, accessToken: "capability" });
        }
        expect(asked).toEqual([]);
        expect(held).toEqual(Array(answers.length).fill([PIPE, ENGINE_ANSWER_WAIT_MS]));
      });

      it("is sent the event with its own whole wait from its request, however long Windows took to free an instance of the pipe", async () => {
        // A busy daemon's every instance taken for 29 s: its request waits for one as it did before Windows was asked.
        const ours = answering("refused", "win32", { pid: DEAD_PID, startedAt: STARTED });
        const endpoint = await atStandInTime(async advance => await engineEndpointAt(PIPE, undefined, slowed(ours, advance, ENGINE_ANSWER_WAIT_MS - 1_000)));
        expect(endpoint).toEqual({ socketPath: PIPE, accessToken: "capability" });
        expect(asked).toEqual([]);
      });

      it("is sent nothing, not even the proof's challenge, when the holder has the recorded pid but started after the daemon recorded itself, or Windows does not say when", async () => {
        // Windows gave a dead daemon's pid to the process holding the pipe now.
        const why = `${notOurs}: Windows names process ${DEAD_PID} as its holder, which Windows does not show to have started before ${join(home, DAEMON_STATE_FILE)} recorded the daemon's start`;
        for (const startedAt of [STARTED + 1, undefined, null]) {
          const holder = startedAt === undefined ? { pid: DEAD_PID } : { pid: DEAD_PID, startedAt };
          await expect(engineEndpointAt(PIPE, undefined, answering("proved", "win32", holder))).rejects.toThrow(why);
        }
        expect(asked).toEqual([]);
      });
    });

    // A daemon of Rerail 0.1.4 or earlier has no proof to give. Named outright, its pipe gets the event with the
    // capability that daemon wrote once Windows names it the holder, as a daemon of any release does; held by another
    // process, the pipe gets nothing, not even the proof's challenge; with no holder named, only that challenge, which
    // the engine answers with no proof. A lookup, which a hook makes when no variable names a pipe, finds the same
    // daemon older and gives no caller its capability, so a start replaces it.
    it("is sent the event when Windows names the recorded daemon of Rerail 0.1.4 or earlier as its holder, and nothing otherwise, while a lookup finds that daemon older", async () => {
      const recorded = { kernelSocketPath: PIPE, accessToken: "capability", pid: DEAD_PID, startedAt: STARTED, version: "0.1.4" };
      await recordState(recorded);
      const holding = (server: PipeServerAnswer): DaemonMachine => ({ ...answering("no-proof", "win32", server), processStartedAt: () => STARTED - 600 });
      const own = holding({ pid: DEAD_PID, startedAt: STARTED - 600 });
      expect(await engineEndpointAt(PIPE, undefined, own)).toEqual({ socketPath: PIPE, accessToken: "capability" });
      await expect(engineEndpointAt(PIPE, undefined, holding({ pid: DEAD_PID + 1, startedAt: STARTED - 1 }))).rejects.toThrow(notOurs);
      expect(asked).toEqual([]);
      const file = join(home, DAEMON_STATE_FILE);
      await expect(engineEndpointAt(PIPE, undefined, holding("no-pipe"))).rejects.toThrow(unproved(`the engine on it did not prove it holds the capability in ${file}`));
      expect(asked.map(([socketPath, accessToken]) => [socketPath, accessToken])).toEqual([[PIPE, "capability"]]);
      expect(await lookupDaemon(home, own)).toEqual({ status: "older", state: { ...stateFor(recorded), accessToken: undefined } });
    });

    it("says the daemon is not running, and to start it, when nothing listens on the pipe", async () => {
      await recordState({ kernelSocketPath: PIPE, accessToken: "capability", pid: DEAD_PID, startedAt: STARTED });
      const machine = { ...answering("refused"), pipes: () => ["other-pipe"] };
      await expect(engineEndpointAt(PIPE, undefined, machine)).rejects.toThrow(
        `nothing listens on the engine pipe ${PIPE}: the Rerail daemon is not running, so this event was not recorded. Start it with rerail daemon start`,
      );
    });

    it("says the daemon is not running, and to start it, when nothing listens on the pipe and no daemon.json is left, as after rerail daemon stop", async () => {
      const machine = { ...answering("refused"), pipes: () => ["other-pipe"] };
      await expect(engineEndpointAt(PIPE, undefined, machine)).rejects.toThrow(
        `nothing listens on the engine pipe ${PIPE}: the Rerail daemon is not running, so this event was not recorded. Start it with rerail daemon start`,
      );
      expect(asked).toEqual([]);
    });

    it("asks the engine to prove itself, and sends the event once it does, when the engine's binding will not load in the hook's process, and says why once", async () => {
      await recordState({ kernelSocketPath: PIPE, accessToken: "capability", pid: DEAD_PID, startedAt: STARTED });
      // The binding that asks Windows which process serves the pipe is missing, as while an update replaces it.
      const missing = join(home, "missing-engine.node");
      vi.stubEnv("RERAIL_ENGINE_PATH", missing);
      const written = vi.spyOn(process.stderr, "write").mockImplementation(() => true);
      try {
        const unloaded = (answer: EngineProofAnswer): DaemonMachine => ({ ...answering(answer), pipeServer });
        expect(await engineEndpointAt(PIPE, undefined, unloaded("proved"))).toMatchObject({ socketPath: PIPE, accessToken: "capability" });
        await expect(engineEndpointAt(PIPE, undefined, unloaded("refused"))).rejects.toThrow(`${notShown}: Windows could not be asked which process holds it`);
        expect(written.mock.calls.map(([text]) => String(text))).toEqual([expect.stringContaining(`which process serves the pipe ${PIPE}, so the engine on it must prove it holds the capability daemon.json records, and where daemon.json records none nothing is sent to it: RERAIL_ENGINE_PATH does not exist: ${missing}`)]);
      } finally {
        written.mockRestore();
        vi.unstubAllEnvs();
      }
      expect(asked.map(([socketPath, accessToken]) => [socketPath, accessToken])).toEqual(Array(2).fill([PIPE, "capability"]));
    });

    it("says Windows could not be asked, never that the pipe is another process's, while the engine's binding cannot ask it and the home's daemon of Rerail 0.1.4 or earlier gives no proof", async () => {
      // As during an update, when the binding in the hook's process predates the question or will not load.
      const cannotAsk = `${notShown}: Windows could not be asked which process holds it, since the engine's native binding would not load in this process, predates that question or failed while asking`;
      const file = join(home, DAEMON_STATE_FILE);
      await recordState({ kernelSocketPath: PIPE, accessToken: "capability", pid: DEAD_PID, startedAt: STARTED });
      await expect(engineEndpointAt(PIPE, undefined, answering("refused", "win32", "not-asked")))
        .rejects.toThrow(`${cannotAsk}, and the engine on it did not prove it holds the capability in ${file}, so nothing was sent to it`);
      await recordState({ kernelSocketPath: PIPE, pid: DEAD_PID, startedAt: STARTED });
      await expect(engineEndpointAt(PIPE, undefined, answering("refused", "win32", "not-asked")))
        .rejects.toThrow(`${cannotAsk}, and ${file} records no capability for the engine to prove, so nothing was sent to it`);
      expect(asked).toEqual([[PIPE, "capability", ENGINE_ANSWER_WAIT_MS]]);
    });

    it("is sent nothing, and the hook says the pipe stayed busy, when other clients kept every instance taken for the whole wait", async () => {
      await recordState({ kernelSocketPath: PIPE, accessToken: "capability", pid: DEAD_PID, startedAt: STARTED });
      const busy = `other clients kept every instance of the engine pipe ${PIPE} taken for 30 s, so Windows could not say whether this Rerail home's daemon holds it, so nothing was sent to it`;
      // Windows names no holder then, which the native binding may give as an absent pid or a null one.
      for (const holder of [{}, { pid: null }]) await expect(engineEndpointAt(PIPE, undefined, answering("proved", "win32", holder))).rejects.toThrow(busy);
      // The wait is spent, so no proof is asked.
      expect(asked).toEqual([]);
    });

    it("is sent nothing, not even the proof's challenge, and the hook says Windows refused to say who holds it, when the pipe is there but refuses the lookup's open", async () => {
      await recordState({ kernelSocketPath: PIPE, accessToken: "capability", pid: DEAD_PID, startedAt: STARTED });
      const refused = `the engine pipe ${PIPE} is there, but Windows refused to say which process holds it (Windows error 5), so it could not be shown to be this Rerail home's daemon, so nothing was sent to it`;
      // As the native binding gives it, the pid and start absent or null.
      for (const holder of [{ windowsError: 5 }, { pid: null, startedAt: null, windowsError: 5 }]) await expect(engineEndpointAt(PIPE, undefined, answering("proved", "win32", holder))).rejects.toThrow(refused);
      expect(asked).toEqual([]);
    });

    describe("named in a hook whose start check had the same pipe's proof", () => {
      /** A hook's deadline for an event that arrived at `arrived`. */
      const deadlineFrom = (arrived: number) => arrived + HOOK_DAEMON_WAIT_MS;

      it("asks no second proof of the pipe daemon.json names, whatever the case of its name, and the event keeps its whole wait", async () => {
        await recordState({ kernelSocketPath: PIPE, accessToken: "capability", pid: process.pid });
        const machine = answering("proved");
        const arrived = Date.now();
        expect(await recordedDaemonStatus(stateFor({ kernelSocketPath: PIPE, accessToken: "capability", pid: process.pid }), machine)).toBe("alive");
        expect(await engineEndpointAt(PIPE, deadlineFrom(arrived), machine)).toEqual({ socketPath: PIPE, accessToken: "capability" });
        expect(await engineEndpointAt(PIPE.toUpperCase(), deadlineFrom(arrived), machine)).toEqual({ socketPath: PIPE.toUpperCase(), accessToken: "capability" });
        expect(asked.length).toBe(1);
      });

      it("asks again when that proof came before the event, for another capability, refused, or with no deadline to tell", async () => {
        const state = stateFor({ kernelSocketPath: PIPE, accessToken: "capability", pid: process.pid });
        await recordState(state);
        const machine = answering("proved");
        const now = vi.spyOn(Date, "now").mockReturnValue(STARTED);
        try {
          await recordedDaemonStatus(state, machine);
          expect(await engineEndpointAt(PIPE, deadlineFrom(STARTED), machine)).toEqual({ socketPath: PIPE, accessToken: "capability" });
          expect(asked.length).toBe(1);
          await engineEndpointAt(PIPE, deadlineFrom(STARTED + 1), machine);
          await engineEndpointAt(PIPE, undefined, machine);
          await recordState({ ...state, accessToken: "another" });
          await engineEndpointAt(PIPE, deadlineFrom(STARTED), machine);
          expect(asked.length).toBe(4);
        } finally {
          now.mockRestore();
        }
        const refusing = answering("refused");
        await recordState(state);
        expect(await recordedDaemonStatus(state, refusing)).toBe("gone");
        await expect(engineEndpointAt(PIPE, deadlineFrom(Date.now()), refusing)).rejects.toThrow("could not be shown to be this Rerail home's daemon");
        expect(asked.length).toBe(6);
      });
    });

    it("is asked nothing off Windows, where the daemon's socket sits in a folder only the person can open", async () => {
      const socket = join(home, "engine.sock");
      await recordState({ kernelSocketPath: socket, accessToken: "capability" });
      expect(await engineEndpointAt(socket, undefined, answering("refused", "linux"))).toEqual({ socketPath: socket, accessToken: "capability" });
      expect(await engineEndpointAt(join(home, "other.sock"), undefined, answering("refused", "darwin"))).toEqual({ socketPath: join(home, "other.sock") });
      await rm(join(home, DAEMON_STATE_FILE));
      expect(await engineEndpointAt(socket, undefined, answering("refused", "linux"))).toEqual({ socketPath: socket });
      expect(asked).toEqual([]);
      expect(held).toEqual([]);
    });
  });

  // The clock moves a millisecond at each read, as on a busy machine: the proof's wait is not cut by the lookup's work.
  it("gives the engine's proof of a recorded daemon its whole wait however long the lookup took before it", async () => {
    await writeFile(join(home, DAEMON_STATE_FILE), JSON.stringify(stateFor({ pid: DEAD_PID, kernelSocketPath: PIPE, accessToken: "capability" })));
    await holdHome(home, DEAD_PID);
    const waits: number[] = [];
    const machine: DaemonMachine = {
      ...windows([PIPE_NAME]),
      homeDaemonLockHeld: () => true,
      capabilityProof: async (_socketPath, _accessToken, timeoutMs) => {
        waits.push(timeoutMs);
        return "silent";
      },
    };
    let now = Date.now();
    const clock = vi.spyOn(Date, "now").mockImplementation(() => (now += 1));
    try {
      expect((await lookupDaemon(home, machine)).status).toBe("unresponsive");
    } finally {
      clock.mockRestore();
    }
    expect(waits).toEqual([2_000]);
  });

  it("waits for a daemon whose engine is silent to the proof, as for a busy one, and sends it nothing", async () => {
    const stateFile = join(home, DAEMON_STATE_FILE);
    const state = stateFor({ pid: DEAD_PID, kernelSocketPath: PIPE, accessToken: "capability", nativeToken: "native" });
    const requests: string[] = [];
    vi.stubGlobal("fetch", vi.fn(async (url: URL) => {
      requests.push(String(url));
      return Response.json({ status: "ok", pid: DEAD_PID });
    }));
    const waits: number[] = [];
    const signals: Array<string | number | undefined> = [];
    let running = true;
    await holdHome(home, DEAD_PID);
    // Elevated or not, a daemon whose one event loop is in an audit answers no proof within the wait.
    for (const kill of [denied, () => true]) {
      await writeFile(stateFile, JSON.stringify(state));
      waits.length = 0;
      const busy: DaemonMachine = {
        ...windows([PIPE_NAME]),
        env: { RERAIL_HOME: home },
        homeDaemonLockHeld: () => true,
        kill,
        capabilityProof: async (_socketPath, _accessToken, timeoutMs) => {
          waits.push(timeoutMs);
          return "silent";
        },
      };
      expect(await lookupDaemon(home, busy)).toEqual({ status: "unresponsive", state });
      expect(existsSync(stateFile)).toBe(true);
      // A hook asks once more, giving the proof the busy wait.
      expect(await runningDaemonEngineEndpoint(undefined, busy)).toEqual({ status: "unresponsive", state });
      expect(waits).toEqual([2_000, 2_000, 10_000]);
      expect(existsSync(stateFile)).toBe(true);
    }
    expect(requests).toEqual([]);

    // Stopping it sends no shutdown request with the capability: the process is ended instead.
    const silent: DaemonMachine = {
      ...windows([PIPE_NAME]),
      homeDaemonLockHeld: () => running,
      kill: (_pid, signal) => {
        signals.push(signal);
        if (signal === "SIGTERM") running = false;
        if (signal === 0 && !running) throw Object.assign(new Error("kill ESRCH"), { code: "ESRCH" });
        return true;
      },
      capabilityProof: async () => "silent",
    };
    expect(await stopDaemon(home, silent)).toBe("stopped");
    expect(requests).toEqual([]);
    expect(signals.filter(signal => signal !== 0)).toEqual(["SIGTERM"]);
    expect(existsSync(stateFile)).toBe(false);
  });

  it("takes a live pid without the daemon's engine pipe for a reused one: it removes the state and kills nothing", async () => {
    const stateFile = join(home, DAEMON_STATE_FILE);
    await writeFile(stateFile, JSON.stringify(stateFor({ pid: DEAD_PID, kernelSocketPath: PIPE, accessToken: "secret" })));
    const probe = vi.fn(async () => Response.json({ status: "ok", pid: DEAD_PID }));
    vi.stubGlobal("fetch", probe);
    const signals: Array<string | number | undefined> = [];
    expect(await stopDaemon(home, windows([], signals))).toBe("not-running");
    expect(signals.filter(signal => signal !== 0)).toEqual([]);
    expect(probe).not.toHaveBeenCalled();
    expect(existsSync(stateFile)).toBe(false);

    // A daemon that holds the home, whose pipe is there but which does not answer, is still the daemon, and start
    // refuses to go over it.
    vi.stubGlobal("fetch", vi.fn(async () => {
      throw new Error("connect ECONNREFUSED 127.0.0.1:1");
    }));
    await writeFile(stateFile, JSON.stringify(stateFor({ pid: DEAD_PID, kernelSocketPath: PIPE })));
    await holdHome(home, DEAD_PID);
    expect(await lookupDaemon(home, { ...windows([PIPE_NAME]), homeDaemonLockHeld: () => true })).toMatchObject({ status: "unresponsive" });
  });

  it("finds the engine pipe whatever its case, and leaves a daemon whose pipes cannot be listed to the health probe", async () => {
    const stateFile = join(home, DAEMON_STATE_FILE);
    vi.stubGlobal("fetch", vi.fn(async () => {
      throw new Error("connect ECONNREFUSED 127.0.0.1:1");
    }));
    await writeFile(stateFile, JSON.stringify(stateFor({ pid: DEAD_PID, kernelSocketPath: PIPE })));
    await holdHome(home, DEAD_PID);
    const holding = { homeDaemonLockHeld: (): boolean => true };
    expect(await lookupDaemon(home, { ...windows(["other", PIPE_NAME.toUpperCase()]), ...holding })).toMatchObject({ status: "unresponsive" });
    const unlisted = {
      ...windows([]),
      ...holding,
      pipes: (): readonly string[] => {
        throw Object.assign(new Error("EACCES"), { code: "EACCES" });
      },
    };
    expect(await lookupDaemon(home, unlisted)).toMatchObject({ status: "unresponsive" });
    expect(existsSync(stateFile)).toBe(true);
  });

  it("asks a Windows daemon to stop over its API before any kill, since no signal reaches its shutdown there", async () => {
    const stateFile = join(home, DAEMON_STATE_FILE);
    await writeFile(stateFile, JSON.stringify(stateFor({ pid: DEAD_PID, kernelSocketPath: PIPE, accessToken: "capability", nativeToken: "native" })));
    let running = true;
    const requests: Array<{ url: string; method: string; headers: Headers }> = [];
    vi.stubGlobal("fetch", vi.fn(async (url: URL, init: RequestInit) => {
      requests.push({ url: String(url), method: init.method ?? "GET", headers: new Headers(init.headers) });
      if (String(url).endsWith("/native/shutdown")) {
        running = false;
        return Response.json({ stopping: true }, { status: 202 });
      }
      return Response.json({ status: "ok", pid: DEAD_PID });
    }));
    const signals: Array<string | number | undefined> = [];
    const forgotten: number[] = [];
    const machine = {
      ...windows([PIPE_NAME], [], forgotten),
      ...proving,
      kill: (_pid: number, signal?: string | number) => {
        signals.push(signal);
        if (signal === 0 && !running) throw Object.assign(new Error("kill ESRCH"), { code: "ESRCH" });
        return true;
      },
    };
    expect(await stopDaemon(home, machine)).toBe("stopped");
    const shutdown = requests.find(request => request.url.endsWith("/native/shutdown"));
    expect(shutdown?.method).toBe("POST");
    expect(shutdown?.headers.get("authorization")).toBe("Bearer native");
    expect(shutdown?.headers.get("x-rerail-access")).toBe("capability");
    // process.kill with a signal is TerminateProcess on Windows: the daemon stopped by itself, so none was sent.
    expect(signals.filter(signal => signal !== 0)).toEqual([]);
    // A daemon Windows ends leaves its main-instance record naming a pid Windows soon reuses; the stop removes it.
    expect(forgotten).toEqual([DEAD_PID]);
    expect(existsSync(stateFile)).toBe(false);
  });

  /**
   * Stops the daemon daemon.json names (DEAD_PID), which Windows ends with no exit handler, while the home lock's
   * record names `holder`; whether that record is still there after the stop.
   */
  async function holderRecordAfterStop(holder: number): Promise<boolean> {
    await writeFile(join(home, DAEMON_STATE_FILE), JSON.stringify(stateFor({ pid: DEAD_PID, kernelSocketPath: PIPE })));
    const record = join(home, LOCKS_DIR, "daemon.json");
    await mkdir(join(home, LOCKS_DIR), { recursive: true });
    await writeFile(record, JSON.stringify({ pid: holder }));
    vi.stubGlobal("fetch", vi.fn(async () => Response.json({ status: "ok", pid: DEAD_PID })));
    let running = true;
    const machine = {
      ...windows([PIPE_NAME]),
      // No native token, so no shutdown request: SIGTERM is TerminateProcess on Windows.
      kill: (_pid: number, signal?: string | number) => {
        if (signal === "SIGTERM") running = false;
        if (signal === 0 && !running) throw Object.assign(new Error("kill ESRCH"), { code: "ESRCH" });
        return true;
      },
    };
    expect(await stopDaemon(home, machine)).toBe("stopped");
    return existsSync(record);
  }

  it("forgets the home lock's record of the daemon a stop ended, which Windows ends with no exit handler", async () => {
    // Left there, it names a pid Windows soon reuses, and a later stop would ask the lock, loading the engine.
    expect(await holderRecordAfterStop(DEAD_PID)).toBe(false);
    // A record naming another pid is another daemon's, written once it took the lock: it holds the home still.
    expect(await holderRecordAfterStop(DEAD_PID - 1)).toBe(true);
  });

  it("stops the daemon a lookup found without looking it up, or probing it, again", async () => {
    const stateFile = join(home, DAEMON_STATE_FILE);
    await writeFile(stateFile, JSON.stringify(stateFor({ pid: DEAD_PID, kernelSocketPath: PIPE, accessToken: "capability", nativeToken: "native" })));
    let running = true;
    const probes: string[] = [];
    vi.stubGlobal("fetch", vi.fn(async (url: URL) => {
      if (String(url).endsWith("/native/shutdown")) {
        running = false;
        return Response.json({ stopping: true }, { status: 202 });
      }
      probes.push(String(url));
      return Response.json({ status: "ok", pid: DEAD_PID });
    }));
    const machine = {
      ...windows([PIPE_NAME]),
      ...proving,
      kill: (_pid: number, signal?: string | number) => {
        if (signal === 0 && !running) throw Object.assign(new Error("kill ESRCH"), { code: "ESRCH" });
        return true;
      },
    };
    const found = await lookupDaemon(home, machine);
    if (found.status === "absent") throw new Error("the recorded daemon was not found");
    await stopFoundDaemon(home, found, machine);
    expect(probes).toHaveLength(1);
    expect(existsSync(stateFile)).toBe(false);
  });

  it("counts a recorded cache holder only while a Rerail engine pipe exists on Windows", () => {
    expect(daemonMayHold(DEAD_PID, windows([]))).toBe(false);
    expect(daemonMayHold(DEAD_PID, windows(["other-pipe"]))).toBe(false);
    expect(daemonMayHold(DEAD_PID, windows([PIPE_NAME]))).toBe(true);
    expect(daemonMayHold(DEAD_PID, { ...windows([]), platform: "linux" })).toBe(true);
  });
});

describe("a record whose live pid is not the home's daemon", () => {
  const PIPE = enginePipeName(String.raw`C:\Users\me\.rerail\rerail.sqlite`);
  const LIVE_PID = 4242;
  /** Another daemon of the home, which runs. */
  const OTHER_PID = LIVE_PID + 1;
  let home: string;
  beforeEach(async () => {
    home = await mkdtemp(join(tmpdir(), "rerail-not-daemon-"));
    // Nothing answers on the recorded URL: a daemon killed without its cleanup took its listener with it.
    vi.stubGlobal("fetch", vi.fn(async () => {
      throw new Error("connect ECONNREFUSED 127.0.0.1:1");
    }));
  });
  afterEach(async () => {
    vi.unstubAllGlobals();
    await removeFolder(home);
  });

  /**
   * A machine on `platform` where `LIVE_PID` runs until a SIGTERM or SIGKILL reaches it and `OTHER_PID` runs, the home's
   * lock is held while `lockHeld` says so, `LIVE_PID` started at `started()` (undefined: it cannot be read), every signal
   * goes to `signals`, and on Windows the engine pipe is there and silent to the proof.
   */
  function machineWith(
    platform: NodeJS.Platform,
    signals: Array<string | number | undefined>,
    lockHeld: () => boolean | undefined,
    started: () => ReturnType<DaemonMachine["processStartedAt"]> = () => undefined,
  ): DaemonMachine {
    let running = true;
    return fakeMachine(platform, {
      env: { RERAIL_HOME: home },
      kill: (pid, signal) => {
        if (pid === OTHER_PID && signal === 0) return true;
        if (pid !== LIVE_PID || !running) throw Object.assign(new Error("kill ESRCH"), { code: "ESRCH" });
        if (signal !== 0) signals.push(signal);
        if (signal === "SIGTERM" || signal === "SIGKILL") running = false;
        return true;
      },
      pipes: () => [pipeNameOf(PIPE)],
      capabilityProof: async () => "silent",
      homeDaemonLockHeld: () => lockHeld(),
      processStartedAt: pid => (pid === LIVE_PID ? started() : undefined),
    });
  }

  const STARTED_AT = 1_700_000_000_000;
  const state = (platform: NodeJS.Platform): DaemonState => stateFor({
    pid: LIVE_PID,
    kernelSocketPath: platform === "win32" ? PIPE : "/nowhere/engine.sock",
    accessToken: "capability",
    startedAt: STARTED_AT,
  });
  /** A process that took the dead daemon's pid an hour after the daemon stamped its record. */
  const anHourLater = (): number => STARTED_AT + 3_600_000;

  it.each(["linux", "win32"] as const)("ends nothing and removes the record when the pid it names started after the record (%s)", async platform => {
    const stateFile = join(home, DAEMON_STATE_FILE);
    const signals: Array<string | number | undefined> = [];
    // The daemon was killed: both its records still name its pid, which a process started since has now, and its lock
    // is free.
    await holdHome(home, LIVE_PID);
    await writeFile(stateFile, JSON.stringify(state(platform)));
    expect(await lookupDaemon(home, machineWith(platform, signals, () => false, anHourLater))).toEqual({ status: "absent", notDaemon: LIVE_PID });
    expect(existsSync(stateFile)).toBe(false);
    await writeFile(stateFile, JSON.stringify(state(platform)));
    expect(await stopDaemon(home, machineWith(platform, signals, () => false, anHourLater))).toBe("not-daemon");
    expect(signals).toEqual([]);
    expect(existsSync(stateFile)).toBe(false);
  });

  // A record stamped while the clock ran an hour ahead of the time it was set back to, or written so: a process that
  // started a minute ago, as any live one started before that stamp, would pass for the daemon that wrote it.
  it.each(["linux", "win32"] as const)("keeps the record and ends nothing, saying why, when its start lies an hour past this machine's clock (%s)", async platform => {
    const stateFile = join(home, DAEMON_STATE_FILE);
    const signals: Array<string | number | undefined> = [];
    const ahead = { ...state(platform), startedAt: Date.now() + 3_600_000 };
    await writeFile(stateFile, JSON.stringify(ahead));
    const machine = machineWith(platform, signals, () => false, () => Date.now() - 60_000);
    expect(await lookupDaemon(home, machine)).toEqual({ status: "unresponsive", state: ahead });
    await expect(stopDaemon(home, machine)).rejects.toThrow(new RegExp(`could not prove that pid ${LIVE_PID}, which .* names, is this home's daemon, so it ended nothing`, "u"));
    expect(signals).toEqual([]);
    expect(existsSync(stateFile)).toBe(true);
  });

  it.runIf(process.platform === "linux")("ends nothing when its start lies an hour past this machine's clock and a live process of this user holds its pid", async () => {
    const stateFile = join(home, DAEMON_STATE_FILE);
    const other = spawn(process.execPath, ["-e", "setInterval(() => {}, 1e6)"], { stdio: "ignore" });
    const closed = once(other, "close");
    try {
      const ahead = stateFor({ pid: other.pid!, kernelSocketPath: "/nowhere/engine.sock", accessToken: "capability", startedAt: Date.now() + 3_600_000 });
      await writeFile(stateFile, JSON.stringify(ahead));
      await expect(stopDaemon(home)).rejects.toThrow(new RegExp(`could not prove that pid ${other.pid}, which .* names, is this home's daemon, so it ended nothing`, "u"));
      expect([other.exitCode, other.signalCode]).toEqual([null, null]);
      expect(existsSync(stateFile)).toBe(true);
    } finally {
      other.kill();
      await closed;
    }
  });

  // The home's daemon holds its lock and is busy, beside a holder record an earlier holder left that it could neither
  // replace nor remove, whose pid another live process has now: here the daemon of a second home.
  it.each(["linux", "win32"] as const)("keeps a busy daemon that started before its record beside a holder record naming another live process, and its stop ends only it (%s)", async platform => {
    const stateFile = join(home, DAEMON_STATE_FILE);
    const signals: Array<string | number | undefined> = [];
    const sent: Array<[number, string | number | undefined]> = [];
    await holdHome(home, OTHER_PID);
    await writeFile(stateFile, JSON.stringify(state(platform)));
    // Each read of a start time goes to `bounds` with the time it may take.
    const bounds: number[] = [];
    const machine = (): DaemonMachine => {
      const base = machineWith(platform, signals, () => true, () => STARTED_AT - 500);
      return { ...base, kill: (pid, signal) => {
        if (signal !== 0) sent.push([pid, signal]);
        return base.kill(pid, signal);
      }, processStartedAt: (pid, timeoutMs) => {
        bounds.push(timeoutMs);
        return base.processStartedAt(pid, timeoutMs);
      } };
    };
    expect(await lookupDaemon(home, machine())).toEqual({ status: "unresponsive", state: state(platform) });
    expect(existsSync(stateFile)).toBe(true);
    await expect(startDaemon({ home, packageRoot: "/nowhere/rerail" }, { dev: true }, machine())).rejects.toThrow(/alive but not answering/u);
    bounds.length = 0;
    expect(await stopDaemon(home, machine())).toBe("stopped");
    expect(sent).toEqual([[LIVE_PID, "SIGTERM"]]);
    expect(existsSync(stateFile)).toBe(false);
    // The stop's lookup and its check just before the SIGTERM each read within the stop's own 10 s wait, where a status
    // lookup reads within its 2 s.
    expect(bounds).toHaveLength(2);
    for (const bound of bounds) {
      expect(bound).toBeGreaterThan(2_000);
      expect(bound).toBeLessThanOrEqual(10_000);
    }
    bounds.length = 0;
    await writeFile(stateFile, JSON.stringify(state(platform)));
    await lookupDaemon(home, machine());
    expect(bounds).toHaveLength(1);
    expect(bounds[0]).toBeGreaterThan(0);
    expect(bounds[0]).toBeLessThanOrEqual(2_000);
  });

  /**
   * A machine as {@link machineWith}'s where `OTHER_PID`, which the holder record names, started at `otherStarted`; each
   * read of its start goes to `bounds` with the time it may take.
   */
  const withHolderStarted = (machine: DaemonMachine, otherStarted: number, bounds: number[] = []): DaemonMachine => ({
    ...machine,
    processStartedAt: (pid, timeoutMs) => {
      if (pid !== OTHER_PID) return machine.processStartedAt(pid, timeoutMs);
      bounds.push(timeoutMs);
      return otherStarted;
    },
  });
  /** Whether every bound in `bounds` leaves the read some time and at most a lookup's 2 s, and there is one. */
  const withinALookup = (bounds: readonly number[]): boolean => bounds.length > 0 && bounds.every(bound => bound > 0 && bound <= 2_000);
  const holderRecordWritten = (): number => statSync(join(home, LOCKS_DIR, "daemon.json")).mtimeMs;

  // The pid's own start cannot be read, so the lock decides alone.
  it.each(["linux", "win32"] as const)("removes the record when another live process wrote the home's holder record and the lock is held, and keeps it when that process started after the record (%s)", async platform => {
    const stateFile = join(home, DAEMON_STATE_FILE);
    const signals: Array<string | number | undefined> = [];
    await holdHome(home, OTHER_PID);
    await writeFile(stateFile, JSON.stringify(state(platform)));
    const bounds: number[] = [];
    const machine = (otherStarted: number): DaemonMachine => withHolderStarted(machineWith(platform, signals, () => true), otherStarted, bounds);
    expect(await lookupDaemon(home, machine(holderRecordWritten() - 1_000))).toEqual({ status: "absent", notDaemon: LIVE_PID });
    expect(existsSync(stateFile)).toBe(false);
    expect(withinALookup(bounds)).toBe(true);
    // The holder record's pid belongs to a process started after the record: nothing shows that process holds the lock.
    await writeFile(stateFile, JSON.stringify(state(platform)));
    const later = machine(holderRecordWritten() + 3_600_000);
    expect(await lookupDaemon(home, later)).toEqual({ status: "unresponsive", state: state(platform) });
    await expect(stopDaemon(home, later)).rejects.toThrow(new RegExp(`could not prove that pid ${LIVE_PID}`, "u"));
    expect(signals).toEqual([]);
    expect(existsSync(stateFile)).toBe(true);
    // A holder record its writer left beside a lock no process holds proves nothing either.
    const free = withHolderStarted(machineWith(platform, signals, () => false), holderRecordWritten() - 1_000);
    expect(await lookupDaemon(home, free)).toEqual({ status: "unresponsive", state: state(platform) });
    // A pid started after daemon.json's record is another process's, whatever the holder record shows.
    const reused = withHolderStarted(machineWith(platform, signals, () => true, anHourLater), holderRecordWritten() + 3_600_000);
    expect(await lookupDaemon(home, reused)).toEqual({ status: "absent", notDaemon: LIVE_PID });
    expect(signals).toEqual([]);
  });

  // A read of the recorded pid's start that did not answer leaves the lock's holder record to decide, as a read that
  // gave nothing does.
  it("removes the record when another live process wrote the home's holder record and the lock is held, though the recorded pid's start read did not answer", async () => {
    const stateFile = join(home, DAEMON_STATE_FILE);
    await holdHome(home, OTHER_PID);
    await writeFile(stateFile, JSON.stringify(state("win32")));
    const machine = withHolderStarted(machineWith("win32", [], () => true, () => "unanswered"), holderRecordWritten() - 1_000);
    expect(await lookupDaemon(home, machine)).toEqual({ status: "absent", notDaemon: LIVE_PID });
    expect(existsSync(stateFile)).toBe(false);
  });

  // The holder record was written an hour ago and the process its pid names started half an hour ago, so before now: it
  // took a dead holder's pid since, and shows nothing of the lock. The start of the pid daemon.json names cannot be read.
  it.each(["linux", "win32"] as const)("keeps the record when the holder record's pid started after that record was written and before now, and its stop ends nothing and says what to check (%s)", async platform => {
    const stateFile = join(home, DAEMON_STATE_FILE);
    const signals: Array<string | number | undefined> = [];
    await holdHome(home, OTHER_PID);
    const anHourAgo = new Date(Date.now() - 3_600_000);
    await utimes(join(home, LOCKS_DIR, "daemon.json"), anHourAgo, anHourAgo);
    await writeFile(stateFile, JSON.stringify(state(platform)));
    const machine = withHolderStarted(machineWith(platform, signals, () => true), Date.now() - 1_800_000);
    expect(await lookupDaemon(home, machine)).toEqual({ status: "unresponsive", state: state(platform) });
    expect(existsSync(stateFile)).toBe(true);
    const said = await stopDaemon(home, machine).then(String, (error: unknown) => String(error));
    expect(said).toMatch(new RegExp(`could not prove that pid ${LIVE_PID}, which .* names, is this home's daemon, so it ended nothing\\. See its command line with `, "u"));
    expect(said).toContain(platform === "win32" ? `ProcessId=${LIVE_PID}` : `ps -p ${LIVE_PID} -o command=`);
    expect(signals).toEqual([]);
    expect(existsSync(stateFile)).toBe(true);
  });

  // The home's daemon holds its lock and is busy, while daemon.json names a program a dead daemon's pid went to. A start
  // read takes time, as Windows PowerShell does, and the engine proof uses all of a lookup's limit, so `rerail status`
  // on Windows has none left to read it; a stop's lookup reads within the stop's own wait.
  it.each(["linux", "win32"] as const)("stops the daemon that holds the home when daemon.json names a later program instead (%s)", async platform => {
    const stateFile = join(home, DAEMON_STATE_FILE);
    const sent: Array<[number, string | number | undefined]> = [];
    let homeDaemonRuns = true;
    await holdHome(home, OTHER_PID);
    const written = holderRecordWritten();
    const started = (pid: number): number => (pid === OTHER_PID ? written - 1_000 : anHourLater());
    // The home's daemon listens on its database's engine pipe.
    const homePipe = enginePipeName(join(home, "rerail.sqlite"));
    const homeDaemon = stateFor({ pid: OTHER_PID, kernelSocketPath: platform === "win32" ? homePipe : "/nowhere/home.sock", accessToken: "capability" });
    const machine: DaemonMachine = {
      ...machineWith(platform, [], () => homeDaemonRuns),
      pipes: () => [pipeNameOf(PIPE), pipeNameOf(homePipe)],
      kill: (pid, signal) => {
        if (pid === OTHER_PID && !homeDaemonRuns) throw Object.assign(new Error("kill ESRCH"), { code: "ESRCH" });
        if (signal !== 0) sent.push([pid, signal]);
        if (pid === OTHER_PID && (signal === "SIGTERM" || signal === "SIGKILL")) homeDaemonRuns = false;
        return true;
      },
      capabilityProof: async (_socketPath, _accessToken, timeoutMs) => {
        await delay(timeoutMs);
        return "silent";
      },
      // The home's daemon writes daemon.json back once it finds it gone.
      homeDaemonLockHeld: () => {
        if (homeDaemonRuns && !existsSync(stateFile)) writeFileSync(stateFile, JSON.stringify(homeDaemon));
        return homeDaemonRuns;
      },
      processStartedAt: (pid, timeoutMs) => (platform === "win32" && timeoutMs < 200 ? undefined : started(pid)),
    };
    await writeFile(stateFile, JSON.stringify(state(platform)));
    const status = await lookupDaemon(home, machine);
    expect(status).toEqual(platform === "win32" ? { status: "unresponsive", state: state(platform) } : { status: "absent", notDaemon: LIVE_PID });
    await writeFile(stateFile, JSON.stringify(state(platform)));
    expect(await stopDaemon(home, machine)).toBe("stopped");
    expect(sent).toEqual([[OTHER_PID, "SIGTERM"]]);
  }, 30_000);

  // The home's lock is held and its holder never writes daemon.json: a start or a stop waits its 15 s, then says what to
  // check. Here the holder started before its record, as the home's daemon does; a home copied with its timestamps beside
  // the daemon of the home it came from looks the same, so the record proves no process the one to end.
  it("names no process to end when the lock's holder never records itself, and gives the holder record's pid with the check of its command line", async () => {
    const signals: Array<string | number | undefined> = [];
    await holdHome(home, OTHER_PID);
    const bounds: number[] = [];
    const machine = withHolderStarted(machineWith("linux", signals, () => true), holderRecordWritten() - 1_000, bounds);
    const said = await stopDaemon(home, machine).then(String, (error: unknown) => String(error));
    expect(said).toMatch(new RegExp(`A Rerail daemon holds .* names pid ${OTHER_PID}, which Rerail could not show is that daemon: see its command line with ps -p ${OTHER_PID} -o command=, and end it only if`, "u"));
    expect(said).not.toMatch(/end that process/u);
    expect(signals).toEqual([]);
    // No start is read for the message.
    expect(bounds).toEqual([]);
  }, 25_000);

  // A daemon of a release before the home's lock holds none; one whose lock file did not open holds none either; one
  // that could not write its holder record holds the lock unrecorded, beside the record an earlier holder left when it
  // could not remove that either.
  it.each([
    ["linux", "no lock", false, undefined],
    ["win32", "no lock", false, undefined],
    ["linux", "the lock, unrecorded", true, undefined],
    ["win32", "the lock, unrecorded", true, undefined],
    ["linux", "the lock, recorded by a holder that is gone", true, DEAD_PID],
    ["win32", "the lock, recorded by a holder that is gone", true, DEAD_PID],
  ] as const)("keeps a busy daemon that started before its record, and its stop ends it (%s, holding %s)", async (platform, _holds, lockHeld, holder) => {
    const stateFile = join(home, DAEMON_STATE_FILE);
    const signals: Array<string | number | undefined> = [];
    if (holder !== undefined) await holdHome(home, holder);
    await writeFile(stateFile, JSON.stringify(state(platform)));
    const machine = (): DaemonMachine => machineWith(platform, signals, () => lockHeld, () => STARTED_AT - 500);
    expect(await lookupDaemon(home, machine())).toEqual({ status: "unresponsive", state: state(platform) });
    expect(existsSync(stateFile)).toBe(true);
    await expect(startDaemon({ home, packageRoot: "/nowhere/rerail" }, { dev: true }, machine())).rejects.toThrow(/alive but not answering/u);
    expect(await stopDaemon(home, machine())).toBe("stopped");
    expect(signals).toEqual(["SIGTERM"]);
    expect(existsSync(stateFile)).toBe(false);
  });

  const unread = (): number | undefined => undefined;
  const withinTheSlack = (): number | undefined => STARTED_AT + 5_000;
  it.each([
    ["linux", "cannot be read", unread],
    ["win32", "cannot be read", unread],
    ["linux", "falls within the slack after the record", withinTheSlack],
    ["win32", "falls within the slack after the record", withinTheSlack],
  ] as const)("keeps a busy daemon nothing proves, and its stop ends nothing and says so (%s, its start %s)", async (platform, _start, started) => {
    const stateFile = join(home, DAEMON_STATE_FILE);
    const signals: Array<string | number | undefined> = [];
    await writeFile(stateFile, JSON.stringify(state(platform)));
    const machine = (): DaemonMachine => machineWith(platform, signals, () => undefined, started);
    expect(await lookupDaemon(home, machine())).toEqual({ status: "unresponsive", state: state(platform) });
    await expect(stopDaemon(home, machine())).rejects.toThrow(new RegExp(`could not prove that pid ${LIVE_PID}, which .* names, is this home's daemon, so it ended nothing`, "u"));
    expect(signals).toEqual([]);
    expect(existsSync(stateFile)).toBe(true);
  });

  it.each(["linux", "win32"] as const)("keeps and stops a daemon that holds the home's lock and is not answering (%s)", async platform => {
    const stateFile = join(home, DAEMON_STATE_FILE);
    const signals: Array<string | number | undefined> = [];
    await holdHome(home, LIVE_PID);
    await writeFile(stateFile, JSON.stringify(state(platform)));
    expect(await lookupDaemon(home, machineWith(platform, signals, () => true))).toEqual({ status: "unresponsive", state: state(platform) });
    expect(existsSync(stateFile)).toBe(true);
    expect(await stopDaemon(home, machineWith(platform, signals, () => true))).toBe("stopped");
    expect(signals).toEqual(["SIGTERM"]);
    expect(existsSync(stateFile)).toBe(false);
  });

  // A start removed daemon.json to launch a daemon, which has taken the home's lock and records its own pid beside it
  // just as the stop asks the lock; or that daemon has recorded itself in daemon.json already.
  it.each([
    ["linux", "is removed", undefined],
    ["win32", "is removed", undefined],
    ["linux", "names another daemon", OTHER_PID],
    ["win32", "names another daemon", OTHER_PID],
  ] as const)("sends no signal once daemon.json names the pid no longer, and says it left that record as it is (%s, the record %s)", async (platform, _change, now) => {
    const stateFile = join(home, DAEMON_STATE_FILE);
    const signals: Array<string | number | undefined> = [];
    await holdHome(home, LIVE_PID);
    await writeFile(stateFile, JSON.stringify(state(platform)));
    const machine = machineWith(platform, signals, () => true);
    const found = await lookupDaemon(home, machine);
    if (found.status === "absent") throw new Error("the daemon that holds the home was not found");
    await rm(stateFile);
    const changed = now === undefined ? undefined : JSON.stringify({ ...state(platform), pid: now });
    if (changed !== undefined) await writeFile(stateFile, changed);
    const newDaemonRecords = (): boolean => {
      writeFileSync(join(home, LOCKS_DIR, "daemon.json"), JSON.stringify({ pid: OTHER_PID }));
      return true;
    };
    const result = await stopFoundDaemon(home, found, { ...machine, homeDaemonLockHeld: newDaemonRecords });
    expect(STOP_ANSWERS[result]).toBe("daemon.json changed while Rerail was stopping the daemon it named, so Rerail ended nothing and "
      + "left that record as it is; run rerail daemon stop again to stop the daemon it names now.\n");
    expect(signals).toEqual([]);
    expect(existsSync(stateFile) ? await readFile(stateFile, "utf8") : undefined).toBe(changed);
  });

  /** A change to the stop's world: to daemon.json, to the process daemon.json named, or to the home's lock. */
  type WorldChange =
    | "record-gone" | "record-other" | "record-dead" | "record-unreadable"
    | "exits" | "lets-go" | "reused" | "start-unread" | "another-holds" | "another-start-read" | "another-lets-go"
    | "dead-recorded";
  /**
   * One state a stop can meet between its proof and its answer: how it proved `LIVE_PID` the home's daemon, what changes
   * and when, what it sends, what it answers and what daemon.json holds after. The stop proved the daemon by its answer to
   * the health probe while it held the home's lock (`answer`), or, while it did not answer, by that lock recorded as its
   * own (`lock`) or by a start no later than its record (`start`). A daemon that did not answer takes the shutdown request
   * on Windows when `request` says so, as one busy past the health probe does once its work ends. The world then changes
   * before the stop decides its SIGTERM (`before`), as it asks the home's lock (`ask`), as it asks that lock again
   * (`again`: before its SIGTERM on Linux, before its SIGKILL where a shutdown request was its SIGTERM), at the SIGTERM or
   * the shutdown request (`signal`), or during the wait that follows (`wait`). `sent` names the SIGTERM, which a daemon
   * that takes the shutdown request gets on Windows as that request. `rule` is the line of the rule the row checks:
   * 1. Before each signal the stop proves the process again from what the OS shows, never from daemon.json: the home's
   *    lock held as the pid recorded beside it, a start no later than daemon.json's `startedAt`, or, for a daemon that
   *    answered as itself while it held no lock, that it still runs.
   * 2. While the process lives and stays proven, the stop ends it as main does, whatever daemon.json says meanwhile.
   * 3. A process it does not prove gets nothing: once it has exited the stop says stopped; when the home's lock belongs
   *    to another live process and daemon.json names it no longer, it says the record changed; otherwise it says it
   *    could not prove whose process it is. It removes daemon.json only while that record names the process it stopped.
   */
  interface StopCell {
    cell: string;
    rule: 1 | 2 | 3;
    proof: "answer" | "lock" | "start";
    request?: true;
    before?: WorldChange[];
    ask?: WorldChange[];
    again?: WorldChange[];
    signal?: WorldChange[];
    wait?: WorldChange[];
    sent: Array<"SIGTERM" | "SIGKILL">;
    answer: StopDaemonResult | "unproven";
    record: "the daemon's" | "another live process's" | "a gone process's" | "none" | "unreadable";
  }

  const STOP_CELLS: readonly StopCell[] = [
    { cell: "daemon.json names the daemon, which ends at its SIGTERM", rule: 2, proof: "lock",
      signal: ["lets-go", "exits"], sent: ["SIGTERM"], answer: "stopped", record: "none" },
    { cell: "daemon.json removed by another program while the daemon runs on", rule: 2, proof: "lock",
      before: ["record-gone"], signal: ["lets-go", "exits"], sent: ["SIGTERM"], answer: "stopped", record: "none" },
    { cell: "daemon.json removed by the daemon's own shutdown, which let go of the lock and runs on, as a second stop meets it",
      rule: 2, proof: "start", before: ["lets-go"], signal: ["exits"], sent: ["SIGTERM"], answer: "stopped", record: "none" },
    { cell: "daemon.json unreadable", rule: 2, proof: "lock",
      before: ["record-unreadable"], signal: ["lets-go", "exits"], sent: ["SIGTERM"], answer: "stopped", record: "unreadable" },
    { cell: "daemon.json names another live process while the daemon holds the lock", rule: 2, proof: "lock",
      before: ["record-other"], signal: ["lets-go", "exits"], sent: ["SIGTERM"], answer: "stopped", record: "none" },
    { cell: "daemon.json names a process that is gone while the daemon holds the lock", rule: 2, proof: "lock",
      before: ["record-dead"], signal: ["lets-go", "exits"], sent: ["SIGTERM"], answer: "stopped", record: "none" },
    { cell: "daemon.json names a start's daemon, which holds the lock the daemon let go of while it runs on", rule: 3, proof: "lock",
      before: ["lets-go", "another-holds", "record-other"], sent: [], answer: "record-changed", record: "another live process's" },
    { cell: "daemon.json removed by a start, whose daemon takes the lock and records itself as the stop asks it", rule: 3,
      proof: "lock", before: ["record-gone"], ask: ["another-holds"], sent: [], answer: "record-changed", record: "none" },
    { cell: "the daemon exited just before the stop's look, its record gone with it", rule: 3, proof: "start",
      before: ["lets-go", "exits"], sent: [], answer: "stopped", record: "none" },
    { cell: "the pid is a process started after daemon.json, which still names it", rule: 1, proof: "start",
      before: ["reused"], sent: [], answer: "not-daemon", record: "none" },
    { cell: "a live pid nothing proves: no lock, no start read", rule: 1, proof: "start",
      before: ["start-unread"], sent: [], answer: "unproven", record: "the daemon's" },
    { cell: "the daemon outlives its SIGTERM holding the lock", rule: 2, proof: "lock",
      sent: ["SIGTERM", "SIGKILL"], answer: "stopped", record: "none" },
    { cell: "the daemon lets go of the lock at its SIGTERM and its exit runs on past the wait", rule: 2, proof: "answer",
      signal: ["lets-go"], sent: ["SIGTERM", "SIGKILL"], answer: "stopped", record: "none" },
    { cell: "the daemon lets go of the lock at its SIGTERM and its pid goes to a process started since", rule: 1, proof: "answer",
      signal: ["lets-go", "reused"], sent: ["SIGTERM"], answer: "stopped", record: "none" },
    { cell: "a start's daemon takes the lock the daemon let go of at its SIGTERM and records itself while that exit runs on",
      rule: 3, proof: "lock", signal: ["lets-go"], wait: ["another-holds", "record-other"], sent: ["SIGTERM"], answer: "stopped",
      record: "another live process's" },
    { cell: "a start's daemon takes the lock the daemon let go of at its SIGTERM while the exit of that daemon, proven by its start, runs on",
      rule: 2, proof: "answer", signal: ["lets-go"], wait: ["another-holds", "record-other"], sent: ["SIGTERM", "SIGKILL"],
      answer: "stopped", record: "another live process's" },
    { cell: "the daemon exits during the wait", rule: 3, proof: "lock",
      wait: ["lets-go", "exits"], sent: ["SIGTERM"], answer: "stopped", record: "none" },
    { cell: "the daemon exits at its SIGTERM and a start's daemon records itself before the stop's cleanup", rule: 3, proof: "lock",
      signal: ["lets-go", "exits", "another-holds", "record-other"], sent: ["SIGTERM"], answer: "stopped", record: "another live process's" },
    { cell: "the daemon lets go of the lock at its SIGTERM, its start cannot be read, and its exit runs on past the wait",
      rule: 2, proof: "answer", before: ["start-unread"], signal: ["lets-go"], sent: ["SIGTERM", "SIGKILL"], answer: "stopped",
      record: "none" },
    { cell: "the daemon lets go of the lock after the stop proved it, its start cannot be read, and its exit runs on, as a second stop meets it",
      rule: 2, proof: "answer", before: ["start-unread"], again: ["lets-go"], sent: ["SIGTERM", "SIGKILL"], answer: "stopped",
      record: "none" },
    { cell: "the daemon, too busy to answer, lets go of the lock at its SIGTERM, its start cannot be read, and its exit runs on past the wait",
      rule: 2, proof: "lock", signal: ["lets-go"], sent: ["SIGTERM", "SIGKILL"], answer: "stopped", record: "none" },
    { cell: "the daemon, too busy to answer, takes the shutdown request, lets go of the lock, its start cannot be read, and its exit runs on past the wait",
      rule: 2, proof: "lock", request: true, signal: ["lets-go"], sent: ["SIGTERM", "SIGKILL"], answer: "stopped", record: "none" },
    { cell: "the daemon, too busy to answer, lets go of the lock after the stop proved it, its start cannot be read, and its exit runs on, as a second stop meets it",
      rule: 2, proof: "lock", again: ["lets-go"], sent: ["SIGTERM", "SIGKILL"], answer: "stopped", record: "none" },
    { cell: "a start's daemon takes the lock the daemon let go of at its SIGTERM and records itself while that exit runs on, the daemon's start unread",
      rule: 3, proof: "answer", before: ["start-unread"], signal: ["lets-go"], wait: ["another-holds", "record-other"], sent: ["SIGTERM"],
      answer: "stopped", record: "another live process's" },
    { cell: "the daemon exits at its SIGTERM and a start's daemon records itself, then lets go of the lock, before the stop's cleanup",
      rule: 3, proof: "lock", signal: ["lets-go", "exits", "another-holds", "record-other", "another-lets-go"], sent: ["SIGTERM"],
      answer: "stopped", record: "none" },
    { cell: "the daemon exits at its SIGTERM and daemon.json and the record beside the lock name a gone process at the stop's cleanup",
      rule: 3, proof: "lock", signal: ["lets-go", "exits", "record-dead", "dead-recorded"], sent: ["SIGTERM"], answer: "stopped",
      record: "none" },
    { cell: "the daemon exits at its SIGTERM and daemon.json names a gone process while a start's daemon holds the lock at the stop's cleanup",
      rule: 3, proof: "lock", signal: ["lets-go", "exits", "another-holds", "record-dead"], sent: ["SIGTERM"], answer: "stopped",
      record: "none" },
    { cell: "a start's daemon takes the lock the daemon, too busy to answer, let go of at its SIGTERM while daemon.json still names that daemon, whose start cannot be read and whose exit runs on past the wait",
      rule: 2, proof: "lock", signal: ["another-holds", "another-start-read"], sent: ["SIGTERM", "SIGKILL"], answer: "stopped",
      record: "none" },
  ];

  /** The process daemon.json named, its start, and who holds the home's lock, as a {@link StopCell} changes them. */
  interface StopWorld {
    running: boolean;
    started: number | undefined;
    holder: number | undefined;
    otherStarted: number | undefined;
  }

  /** Applies `change` to `world` and to the files in the home, as the process or program it stands for would. */
  function changeWorld(world: StopWorld, change: WorldChange, platform: NodeJS.Platform): void {
    const stateFile = join(home, DAEMON_STATE_FILE);
    const named = (pid: number): void => writeFileSync(stateFile, JSON.stringify({ ...state(platform), pid }));
    const holdBy = (pid: number | undefined): void => {
      world.holder = pid;
      mkdirSync(join(home, LOCKS_DIR), { recursive: true });
      if (pid === undefined) rmSync(join(home, LOCKS_DIR, "daemon.json"), { force: true });
      else writeFileSync(join(home, LOCKS_DIR, "daemon.json"), JSON.stringify({ pid }));
    };
    const changes: Record<WorldChange, () => void> = {
      "record-gone": () => rmSync(stateFile, { force: true }),
      "record-other": () => named(OTHER_PID),
      "record-dead": () => named(DEAD_PID),
      "record-unreadable": () => {
        rmSync(stateFile, { force: true });
        mkdirSync(stateFile);
      },
      exits: () => {
        world.running = false;
      },
      // The daemon's close: it removes daemon.json while it holds what it wrote, then its lock record, and lets go.
      "lets-go": () => {
        if (recordAfter(platform) === "the daemon's") rmSync(stateFile);
        if (world.holder === LIVE_PID) holdBy(undefined);
      },
      reused: () => {
        world.started = anHourLater();
      },
      "start-unread": () => {
        world.started = undefined;
      },
      "another-holds": () => holdBy(OTHER_PID),
      // The start of the process that took the lock reads, earlier than the record it wrote beside the lock.
      "another-start-read": () => {
        world.otherStarted = STARTED_AT + 60_000;
      },
      // A start's daemon closes: it lets go of the lock while its record beside it stays, as one another program holds open.
      "another-lets-go": () => {
        world.holder = undefined;
      },
      // The record beside the lock names a process that is gone, and no one holds the lock.
      "dead-recorded": () => {
        holdBy(DEAD_PID);
        world.holder = undefined;
      },
    };
    changes[change]();
  }

  /**
   * A machine on `platform` for `row`: `LIVE_PID` runs until it exits or a SIGKILL reaches it, `OTHER_PID` runs, every
   * signal and shutdown request goes to `sent`, and each look at whether `LIVE_PID` runs moves the clock on 1 s, so the
   * stop's waits pass in a few polls.
   */
  function stopCellMachine(platform: NodeJS.Platform, row: StopCell, world: StopWorld, sent: string[]): DaemonMachine {
    const fired = new Set<string>();
    const at = (moment: "ask" | "again" | "signal" | "wait"): void => {
      if (fired.has(moment)) return;
      fired.add(moment);
      for (const change of row[moment] ?? []) changeWorld(world, change, platform);
    };
    let looksSinceSignal = 0;
    let asks = 0;
    const look = (): true => {
      vi.setSystemTime(Date.now() + 1_000);
      if (fired.has("signal") && ++looksSinceSignal === 3) at("wait");
      return true;
    };
    const signalled = (signal: string | number | undefined): true => {
      sent.push(String(signal));
      if (signal === "SIGKILL") world.running = false;
      else at("signal");
      return true;
    };
    vi.stubGlobal("fetch", vi.fn(async (url: URL) => {
      if (!String(url).endsWith("/native/shutdown")) throw new Error("connect ECONNREFUSED 127.0.0.1:1");
      sent.push("SIGTERM");
      at("signal");
      return Response.json({ stopping: true }, { status: 202 });
    }));
    return fakeMachine(platform, {
      env: { RERAIL_HOME: home },
      pipes: () => [pipeNameOf(PIPE)],
      capabilityProof: async () => (row.proof === "answer" || row.request === true ? "proved" : "silent"),
      homeDaemonLockHeld: () => {
        at((asks += 1) === 1 ? "ask" : "again");
        return world.holder !== undefined;
      },
      processStartedAt: pid => startOf(world, pid),
      kill: (pid, signal) => {
        if (pid === OTHER_PID && signal === 0) return true;
        if (pid !== LIVE_PID || !world.running) throw Object.assign(new Error("kill ESRCH"), { code: "ESRCH" });
        return signal === 0 ? look() : signalled(signal);
      },
    });
  }

  /** The start `world` gives `pid`: `LIVE_PID`'s while it runs, `OTHER_PID`'s once it can be read, no other. */
  function startOf(world: StopWorld, pid: number): number | undefined {
    if (pid === OTHER_PID) return world.otherStarted;
    return pid === LIVE_PID && world.running ? world.started : undefined;
  }

  /** What daemon.json in the home holds after a stop, in the words of {@link StopCell}'s `record`. */
  function recordAfter(platform: NodeJS.Platform): StopCell["record"] {
    const stateFile = join(home, DAEMON_STATE_FILE);
    if (!existsSync(stateFile)) return "none";
    if (statSync(stateFile).isDirectory()) return "unreadable";
    const pid = (JSON.parse(readFileSync(stateFile, "utf8")) as { pid: number }).pid;
    if (readFileSync(stateFile, "utf8") === JSON.stringify(state(platform))) return "the daemon's";
    return pid === OTHER_PID ? "another live process's" : "a gone process's";
  }

  /**
   * The home, machine and daemon a stop finds for `row` on `platform`, as its lookup proved it: daemon.json names
   * `LIVE_PID`, which holds the home's lock as its recorded holder unless its start proves it.
   */
  async function stopCell(platform: NodeJS.Platform, row: StopCell): Promise<{ world: StopWorld; sent: string[]; machine: DaemonMachine; found: FoundDaemon }> {
    const world: StopWorld = {
      running: true, started: row.proof === "lock" ? undefined : STARTED_AT - 500, holder: undefined, otherStarted: undefined,
    };
    await writeFile(join(home, DAEMON_STATE_FILE), JSON.stringify(state(platform)));
    if (row.proof !== "start") {
      await holdHome(home, LIVE_PID);
      world.holder = LIVE_PID;
    }
    const sent: string[] = [];
    const daemon: DaemonState = { ...state(platform), nativeToken: "native" };
    const found: FoundDaemon = row.proof === "answer"
      ? { status: "running", state: daemon, health: { status: "ok", pid: LIVE_PID } as DaemonHealth }
      : { status: "unresponsive", state: row.request === true ? daemon : state(platform) };
    return { world, sent, machine: stopCellMachine(platform, row, world, sent), found };
  }

  /** `unproven` for the stop's message that it could not prove `LIVE_PID` the home's daemon; any other error is thrown. */
  function unprovenOr(error: unknown): "unproven" {
    if (String(error).includes(`could not prove that pid ${LIVE_PID}`)) return "unproven";
    throw error;
  }

  describe.each(["linux", "win32"] as const)("one rule for a stop whose daemon.json or process changes under it (%s)", platform => {
    beforeEach(() => {
      vi.useFakeTimers({ toFake: ["Date"], now: Date.now() });
    });
    afterEach(() => {
      vi.useRealTimers();
    });

    it.each(STOP_CELLS.map(row => [`line ${row.rule}: ${row.cell}`, row] as const))("%s", async (_name, row) => {
      const { world, sent, machine, found } = await stopCell(platform, row);
      for (const change of row.before ?? []) changeWorld(world, change, platform);
      const answer = await stopFoundDaemon(home, found, machine).catch((error: unknown) => unprovenOr(error));
      expect({ sent, answer, record: recordAfter(platform) }).toEqual({ sent: row.sent, answer: row.answer, record: row.record });
    });

    // Another program wrote daemon.json during the stop, naming a live program that started before the daemon. The stop
    // ended the daemon and removed that record, so a second stop finds none and ends nothing; a record kept would have
    // had it prove the program by its start and end it.
    it("a second stop ends nothing after daemon.json was made to name another live process during the first", async () => {
      const row = STOP_CELLS.find(cell => cell.before?.includes("record-other") === true && cell.rule === 2);
      if (row === undefined) throw new Error("the table holds no row of a record naming another live process");
      const { world, machine, found } = await stopCell(platform, row);
      for (const change of row.before ?? []) changeWorld(world, change, platform);
      expect(await stopFoundDaemon(home, found, machine)).toBe("stopped");
      vi.stubGlobal("fetch", vi.fn(async () => {
        throw new Error("connect ECONNREFUSED 127.0.0.1:1");
      }));
      const sent: string[] = [];
      let running = true;
      const second = fakeMachine(platform, {
        env: { RERAIL_HOME: home },
        pipes: () => [pipeNameOf(PIPE)],
        capabilityProof: async () => "silent",
        homeDaemonLockHeld: () => false,
        processStartedAt: pid => (pid === OTHER_PID ? STARTED_AT - 500 : undefined),
        kill: (pid, signal) => {
          if (pid !== OTHER_PID || !running) throw Object.assign(new Error("kill ESRCH"), { code: "ESRCH" });
          vi.setSystemTime(Date.now() + 1_000);
          if (signal !== 0) sent.push(String(signal));
          running = signal === 0;
          return true;
        },
      });
      expect({ answer: await stopDaemon(home, second), sent }).toEqual({ answer: "not-running", sent: [] });
    });
  });

  // A daemon of a release before the home's lock answers its health probe as itself and holds none: its stop ends it
  // while its pid runs. Windows sends it the signal too when the record holds no token for a shutdown request.
  it.each(["linux", "win32"] as const)("ends a daemon that answers as itself and holds no lock of the home (%s)", async platform => {
    const stateFile = join(home, DAEMON_STATE_FILE);
    const signals: Array<string | number | undefined> = [];
    vi.stubGlobal("fetch", vi.fn(async () => Response.json({ status: "ok", pid: LIVE_PID })));
    await writeFile(stateFile, JSON.stringify(state(platform)));
    const machine: DaemonMachine = { ...machineWith(platform, signals, () => false), capabilityProof: async () => "proved" };
    expect(await lookupDaemon(home, machine)).toMatchObject({ status: "running" });
    expect(await stopDaemon(home, machine)).toBe("stopped");
    expect(signals).toEqual(["SIGTERM"]);
    expect(existsSync(stateFile)).toBe(false);
  });

  /** The home's lock as held for the first `asks` times it is asked, and free after: a daemon that ends meanwhile. */
  const heldFor = (asks: number): (() => boolean) => {
    let asked = 0;
    return () => (asked += 1) <= asks;
  };

  it.each(["linux", "win32"] as const)("ends nothing when the daemon a lookup found has let go of the home by the time the stop asks (%s)", async platform => {
    const stateFile = join(home, DAEMON_STATE_FILE);
    const signals: Array<string | number | undefined> = [];
    await holdHome(home, LIVE_PID);
    await writeFile(stateFile, JSON.stringify(state(platform)));
    // Its pid is another process's by then, started since.
    const machine = machineWith(platform, signals, heldFor(1), anHourLater);
    const found = await lookupDaemon(home, machine);
    if (found.status === "absent") throw new Error("the daemon that holds the home was not found");
    expect(await stopFoundDaemon(home, found, machine)).toBe("not-daemon");
    expect(signals).toEqual([]);
    expect(existsSync(stateFile)).toBe(false);
  });

  it.each(["linux", "win32"] as const)("sends nothing to a daemon that ends after its lookup, as it lets go of the home, and says stopped (%s)", async platform => {
    const stateFile = join(home, DAEMON_STATE_FILE);
    const signals: Array<string | number | undefined> = [];
    await holdHome(home, LIVE_PID);
    await writeFile(stateFile, JSON.stringify(state(platform)));
    // The daemon ends as it lets go of the home, and its start can no longer be read.
    const lock = heldFor(1);
    let held = true;
    const machine: DaemonMachine = {
      ...machineWith(platform, signals, () => (held = lock())),
      kill: (_pid, signal) => {
        if (signal !== 0) signals.push(signal);
        if (!held) throw Object.assign(new Error("kill ESRCH"), { code: "ESRCH" });
        return true;
      },
    };
    const found = await lookupDaemon(home, machine);
    if (found.status === "absent") throw new Error("the daemon that holds the home was not found");
    expect(await stopFoundDaemon(home, found, machine)).toBe("stopped");
    expect(signals).toEqual([]);
  });

  // The stop waits its 10 s for the pid to end, as for any daemon that does not end at its SIGTERM.
  it.each(["linux", "win32"] as const)("sends no SIGKILL once a process started after the record has the pid of a daemon its start proved, after the SIGTERM (%s)", async platform => {
    const stateFile = join(home, DAEMON_STATE_FILE);
    const signals: Array<string | number | undefined> = [];
    await writeFile(stateFile, JSON.stringify(state(platform)));
    // No lock decides; the daemon ends at its SIGTERM, and a process started since takes its pid at once.
    const machine: DaemonMachine = {
      ...machineWith(platform, signals, () => false, () => (signals.includes("SIGTERM") ? anHourLater() : STARTED_AT - 500)),
      kill: (_pid, signal) => {
        if (signal !== 0) signals.push(signal);
        return true;
      },
    };
    const found = await lookupDaemon(home, machine);
    if (found.status === "absent") throw new Error("the daemon its start proves was not found");
    expect(await stopFoundDaemon(home, found, machine)).toBe("stopped");
    expect(signals).toEqual(["SIGTERM"]);
  }, 20_000);

  /**
   * Has the clock read 5 s later at each look at whether `LIVE_PID` runs, so a stop's 10 s wait for it passes in two
   * polls, until the returned `undo`: a clock set after it would stay set for the tests that follow.
   */
  const clockOnEachLook = (machine: DaemonMachine): { machine: DaemonMachine; undo: () => void } => {
    vi.useFakeTimers({ toFake: ["Date"], now: Date.now() });
    let faked = true;
    return {
      machine: { ...machine, kill: (pid, signal) => {
        if (faked && signal === 0) vi.setSystemTime(Date.now() + 5_000);
        return machine.kill(pid, signal);
      } },
      undo: () => {
        faked = false;
        vi.useRealTimers();
      },
    };
  };

  // The stop's own read of the busy daemon's start proves it, and every read after that fails, as a Windows PowerShell
  // past its bound or refused does: the stop ends it then, and never says stopped while it runs. On Windows the record
  // holds the token of a shutdown request, which the daemon's silent engine keeps from going.
  it.each(["linux", "win32"] as const)("ends a busy daemon its stop proves when each read of its start after that fails (%s)", async platform => {
    const stateFile = join(home, DAEMON_STATE_FILE);
    const signals: Array<string | number | undefined> = [];
    const recorded = { ...state(platform), nativeToken: "native" };
    await writeFile(stateFile, JSON.stringify(recorded));
    let reads = 0;
    const events: string[] = [];
    const base = machineWith(platform, signals, () => undefined, () => ((reads += 1) === 1 ? STARTED_AT - 500 : undefined));
    const { machine, undo } = clockOnEachLook({
      ...base,
      capabilityProof: async (socketPath, accessToken, timeoutMs) => {
        events.push("engine proof");
        return await base.capabilityProof(socketPath, accessToken, timeoutMs);
      },
      processStartedAt: (pid, timeoutMs) => {
        events.push("start read");
        return base.processStartedAt(pid, timeoutMs);
      },
      kill: (pid, signal) => {
        if (signal !== 0) events.push(String(signal));
        return base.kill(pid, signal);
      },
    });
    try {
      expect(await stopFoundDaemon(home, { status: "unresponsive", state: recorded }, machine)).toBe("stopped");
    } finally {
      undo();
    }
    expect(signals).toEqual(["SIGTERM"]);
    expect(processAlive(LIVE_PID, machine.kill)).toBe(false);
    // The one read of the start comes after the shutdown request's proof, with nothing between it and the signal.
    expect(events).toEqual(platform === "win32" ? ["engine proof", "start read", "SIGTERM"] : ["start read", "SIGTERM"]);
  });

  // The daemon outlives its SIGTERM, as a busy one on Linux does until its handler runs, and its start cannot be read
  // after that: the stop sends no SIGKILL, says so, and keeps every record of the daemon.
  it.each(["linux", "win32"] as const)("sends no SIGKILL, keeps every record and says so when the daemon outlives its SIGTERM and its start cannot be read again (%s)", async platform => {
    const stateFile = join(home, DAEMON_STATE_FILE);
    const sent: Array<string | number | undefined> = [];
    await holdHome(home, LIVE_PID);
    await writeFile(stateFile, JSON.stringify(state(platform)));
    const forgotten: number[] = [];
    const base = machineWith(platform, [], () => undefined, () => (sent.includes("SIGTERM") ? undefined : STARTED_AT - 500));
    const { machine, undo } = clockOnEachLook({
      ...base,
      kill: (pid, signal) => {
        if (signal !== 0) sent.push(signal);
        return signal === "SIGTERM" || base.kill(pid, signal);
      },
      forgetMainInstanceHolder: pid => forgotten.push(pid),
    });
    try {
      await expect(stopFoundDaemon(home, { status: "unresponsive", state: state(platform) }, machine)).rejects.toThrow(new RegExp(`could not prove that pid ${LIVE_PID}`, "u"));
    } finally {
      undo();
    }
    expect(sent).toEqual(["SIGTERM"]);
    expect(processAlive(LIVE_PID, machine.kill)).toBe(true);
    expect(JSON.parse(await readFile(stateFile, "utf8"))).toMatchObject({ pid: LIVE_PID });
    expect(JSON.parse(await readFile(join(home, LOCKS_DIR, "daemon.json"), "utf8"))).toMatchObject({ pid: LIVE_PID });
    expect(forgotten).toEqual([]);
  });

  /**
   * Stops the daemon a lookup found in `home`, which its start proves until its SIGTERM, which it outlives, as a busy one
   * on Linux does until its handler runs; its start cannot be read after that. The holder record beside the home's lock
   * names it, and the lock is asked of the files in `home` as Rerail asks it, or, with `heldUntilSignal`, is held until
   * the SIGTERM and free after. Every signal sent goes to `sent`. A read of its start after the SIGTERM gives `afterSignal`.
   */
  const stopOutlivingDaemon = async (
    platform: NodeJS.Platform,
    sent: Array<string | number | undefined>,
    heldUntilSignal = false,
    afterSignal: ReturnType<DaemonMachine["processStartedAt"]> = undefined,
  ): Promise<StopDaemonResult> => {
    const lock = await vi.importActual<typeof import("../../src/engine/native/home-daemon-lock.js")>("../../src/engine/native/home-daemon-lock.js");
    await holdHome(home, LIVE_PID);
    await writeFile(join(home, DAEMON_STATE_FILE), JSON.stringify(state(platform)));
    const base = machineWith(platform, [], () => undefined, () => (sent.includes("SIGTERM") ? afterSignal : STARTED_AT - 500));
    const { machine, undo } = clockOnEachLook({
      ...base,
      homeDaemonLockHeld: asked => (heldUntilSignal ? !sent.includes("SIGTERM") : lock.homeDaemonLockHeld(asked)),
      kill: (pid, signal) => {
        if (signal !== 0) sent.push(signal);
        return signal === "SIGTERM" || base.kill(pid, signal);
      },
    });
    try {
      return await stopFoundDaemon(home, { status: "unresponsive", state: state(platform) }, machine);
    } finally {
      undo();
    }
  };

  // A lock file deleted under the daemon leaves it holding its lock all the same: a missing file is no lock let go.
  it.each(["linux", "win32"] as const)("sends no SIGKILL, keeps every record and says so when the home's lock file is missing and the daemon outlives its SIGTERM unproven (%s)", async platform => {
    const sent: Array<string | number | undefined> = [];
    await expect(stopOutlivingDaemon(platform, sent)).rejects.toThrow(new RegExp(`could not prove that pid ${LIVE_PID}`, "u"));
    expect(sent).toEqual(["SIGTERM"]);
    expect(JSON.parse(await readFile(join(home, DAEMON_STATE_FILE), "utf8"))).toMatchObject({ pid: LIVE_PID });
    expect(JSON.parse(await readFile(join(home, LOCKS_DIR, "daemon.json"), "utf8"))).toMatchObject({ pid: LIVE_PID });
  });

  // The daemon let go of the lock once it had closed, before the stop asked it, and its record beside the lock outlived
  // it, as one another program holds open does on Windows: the daemon is about to exit, and the next daemon may take the
  // home.
  it.each(["linux", "win32"] as const)("sends no SIGKILL and says stopped when the daemon outlives its SIGTERM unproven after it let go of the home's lock file (%s)", async platform => {
    const sent: Array<string | number | undefined> = [];
    await mkdir(join(home, LOCKS_DIR), { recursive: true });
    await writeFile(join(home, LOCKS_DIR, "daemon.lock"), "");
    expect(await stopOutlivingDaemon(platform, sent)).toBe("stopped");
    expect(sent).toEqual(["SIGTERM"]);
    expect(existsSync(join(home, DAEMON_STATE_FILE))).toBe(false);
  });

  // The same daemon held the lock when the stop asked it, and let go of it at its SIGTERM: the lock proved it, and its
  // exit runs on past the wait, so the stop ends it as main does.
  it.each(["linux", "win32"] as const)("sends SIGTERM, then SIGKILL, and says stopped when the daemon held the home's lock as the stop asked and outlives its SIGTERM after it let go of it (%s)", async platform => {
    const sent: Array<string | number | undefined> = [];
    await mkdir(join(home, LOCKS_DIR), { recursive: true });
    await writeFile(join(home, LOCKS_DIR, "daemon.lock"), "");
    expect(await stopOutlivingDaemon(platform, sent, true)).toBe("stopped");
    expect(sent).toEqual(["SIGTERM", "SIGKILL"]);
    expect(existsSync(join(home, DAEMON_STATE_FILE))).toBe(false);
  });

  // A read of the start that did not answer leaves the daemon open as a read that answered with nothing does: the lock
  // that proved it when the stop began still decides, and the stop ends it as main does.
  it("sends SIGTERM, then SIGKILL, when the daemon held the home's lock as the stop asked and the read of its start does not answer after it let go of it", async () => {
    const sent: Array<string | number | undefined> = [];
    await mkdir(join(home, LOCKS_DIR), { recursive: true });
    await writeFile(join(home, LOCKS_DIR, "daemon.lock"), "");
    expect(await stopOutlivingDaemon("win32", sent, true, "unanswered")).toBe("stopped");
    expect(sent).toEqual(["SIGTERM", "SIGKILL"]);
  });

  // With nothing else to decide, the stop sends no SIGKILL, keeps every record, and says that the read did not answer.
  it("sends no SIGKILL, keeps every record and says the read did not answer when the daemon outlives its SIGTERM and the read of its start does not answer", async () => {
    const sent: Array<string | number | undefined> = [];
    await expect(stopOutlivingDaemon("win32", sent, false, "unanswered")).rejects.toThrow(new RegExp(`read of when pid ${LIVE_PID}, which .+ names, started did not answer within 30 s`, "u"));
    expect(sent).toEqual(["SIGTERM"]);
    expect(JSON.parse(await readFile(join(home, DAEMON_STATE_FILE), "utf8"))).toMatchObject({ pid: LIVE_PID });
  });

  // A PowerShell that never answers stands in for the start's read on Windows, and the proof is silent at once, so the
  // read has every millisecond of each lookup's limit. The hook's wait is given as 8 s, where a hook's own is
  // HOOK_DAEMON_WAIT_MS: the first lookup's 2 s, with room for its stand-in to be ended and waited for on a loaded
  // machine before the second lookup starts.
  it("answers a hook within its wait for a busy daemon, the record kept, while the start's read never answers", async () => {
    const stateFile = join(home, DAEMON_STATE_FILE);
    const signals: Array<string | number | undefined> = [];
    const { spawnSync: runSync } = await vi.importActual<typeof childProcess>("node:child_process");
    const bounds: unknown[] = [];
    const neverAnswers = ((_program: string, _args: readonly string[], options: childProcess.SpawnSyncOptions) => {
      bounds.push(options.timeout);
      return runSync(process.execPath, ["-e", "setTimeout(() => {}, 60_000)"], options);
    }) as unknown as typeof childProcess.spawnSync;
    vi.mocked(childProcess.spawnSync).mockImplementationOnce(neverAnswers).mockImplementationOnce(neverAnswers);
    await writeFile(stateFile, JSON.stringify(state("win32")));
    const machine: DaemonMachine = { ...machineWith("win32", signals, () => undefined), processStartedAt: (pid, timeoutMs) => processStartedAt(pid, timeoutMs, "win32") };
    const waitMs = 8_000;
    const arrived = Date.now();
    expect(await runningDaemonEngineEndpoint(arrived + waitMs, machine)).toEqual({ status: "unresponsive", state: state("win32") });
    // The first lookup's 2 s, then what is left of the hook's wait: no read is given time past it.
    expect(bounds).toHaveLength(2);
    expect(Number(bounds[0])).toBeLessThanOrEqual(2_000);
    expect(Number(bounds[0]) + Number(bounds[1])).toBeLessThanOrEqual(waitMs);
    // Each stand-in is ended at its bound and waited for, which takes a few seconds more on a loaded machine.
    expect(Date.now() - arrived).toBeLessThan(waitMs + 5_000);
    expect(existsSync(stateFile)).toBe(true);
    expect(signals).toEqual([]);
  }, 30_000);

  /**
   * The case's own guard against a real Windows PowerShell that never answers, as one held by a prompt or a locked
   * module cache: `spawnSync` blocks the worker, so the case's 60 s limit cannot end the run. It is not the stop's bound,
   * which the cases assert apart, and below it how fast this machine starts PowerShell decides nothing.
   */
  const POWERSHELL_GUARD_MS = 50_000;

  /**
   * Stops the busy daemon `LIVE_PID` names, which the home's lock does not prove, on Windows, where each read of its
   * start is the real one through Windows PowerShell, of this process, which started before the record, with
   * PowerShell's own setting that loads only the modules a command names. The case's clock takes `answerMs` for each
   * answer, so how fast this machine starts PowerShell decides nothing: a read answered within the bound the stop gave
   * it is PowerShell's own, run to its end, and a PowerShell still running at {@link POWERSHELL_GUARD_MS} fails the case;
   * one past that bound comes back, unrun, as Node's `spawnSync` gives a PowerShell it ended there. Each read's program
   * and bound go to `reads`.
   */
  async function stopReadingStartsFor(answerMs: number, signals: Array<string | number | undefined>, reads: Array<{ program: string; boundMs: number }>): Promise<StopDaemonResult> {
    const { spawnSync: runSync } = await vi.importActual<typeof childProcess>("node:child_process");
    const answering = ((program: string, args: readonly string[], options: childProcess.SpawnSyncOptionsWithStringEncoding): childProcess.SpawnSyncReturns<string> => {
      const boundMs = Number(options.timeout);
      reads.push({ program, boundMs });
      if (answerMs >= boundMs) {
        vi.setSystemTime(Date.now() + boundMs);
        const ended = Object.assign(new Error("spawnSync powershell.exe ETIMEDOUT"), { code: "ETIMEDOUT" });
        return { pid: 0, output: [null, "", ""], stdout: "", stderr: "", status: null, signal: "SIGTERM", error: ended };
      }
      const result = runSync(program, withCommandPrefix(args, MODULE_QUALIFIED_ONLY), { ...options, timeout: POWERSHELL_GUARD_MS });
      const failed: NodeJS.ErrnoException | undefined = result.error;
      if (failed?.code === "ETIMEDOUT") throw new Error(`Windows PowerShell did not answer within the case's own ${POWERSHELL_GUARD_MS / 1_000} s guard`);
      vi.setSystemTime(Date.now() + answerMs);
      return result;
    }) as unknown as typeof childProcess.spawnSync;
    vi.mocked(childProcess.spawnSync).mockImplementationOnce(answering).mockImplementationOnce(answering);
    vi.useFakeTimers({ toFake: ["Date"], now: Date.now() });
    try {
      await writeFile(join(home, DAEMON_STATE_FILE), JSON.stringify({ ...state("win32"), startedAt: Date.now() }));
      const machine: DaemonMachine = {
        ...machineWith("win32", signals, () => undefined),
        processStartedAt: (pid, timeoutMs) => (pid === LIVE_PID ? processStartedAt(process.pid, timeoutMs, "win32") : undefined),
      };
      return await stopDaemon(home, machine);
    } finally {
      vi.useRealTimers();
      // A read that throws, as at the guard, leaves the other stand-in queued, and the next case's first read would run it.
      vi.mocked(childProcess.spawnSync).mockReset();
    }
  }

  // A busy daemon the home's lock does not prove, on a machine where Windows PowerShell finds a cmdlet named alone only
  // after it has read every installed module it has not read yet: 46 s with 40 large ones, past the stop's 10 s.
  // PowerShell's own setting that loads only the modules a command names stands in for that machine, and each read
  // answers in a second of the case's clock.
  it.runIf(process.platform === "win32")("stops a busy daemon the home's lock does not prove while PowerShell loads only the modules a command names", { timeout: 60_000 }, async () => {
    const signals: Array<string | number | undefined> = [];
    const reads: Array<{ program: string; boundMs: number }> = [];
    expect(await stopReadingStartsFor(1_000, signals, reads)).toBe("stopped");
    expect(signals).toEqual(["SIGTERM"]);
    expect(existsSync(join(home, DAEMON_STATE_FILE))).toBe(false);
    // The stop's lookup and its check just before the SIGTERM each read the start, both under that setting, each given
    // the stop's whole 10 s: the lookup's counted from its start, the check's afresh.
    expect(reads.map(({ boundMs }) => boundMs)).toEqual([10_000, 10_000]);
    for (const { program } of reads) expect(program).toMatch(/\\powershell\.exe$/iu);
  });

  // The stop's 10 s is all that ends a PowerShell that never answers: the read is ended there and reads nothing, and the
  // stop ends nothing and keeps the record, saying it could not prove the daemon.
  it.runIf(process.platform === "win32")("ends nothing and keeps the record of a busy daemon the home's lock does not prove when PowerShell never answers the read of its start", { timeout: 60_000 }, async () => {
    const signals: Array<string | number | undefined> = [];
    const reads: Array<{ program: string; boundMs: number }> = [];
    await expect(stopReadingStartsFor(Number.POSITIVE_INFINITY, signals, reads)).rejects.toThrow(new RegExp(`could not prove that pid ${LIVE_PID}`, "u"));
    expect(signals).toEqual([]);
    expect(JSON.parse(await readFile(join(home, DAEMON_STATE_FILE), "utf8"))).toMatchObject({ pid: LIVE_PID });
    expect(reads.map(({ boundMs }) => boundMs)).toEqual([10_000, 10_000]);
  });

  /** A process start a case answers for: its program, its arguments, and the bound it was given. */
  interface Start {
    program: string;
    args: string[];
    timeout: number;
  }

  /** What `spawnSync` gives for a process that printed `stdout` and exited with `status`. */
  const exited = (stdout: string, status = 0): childProcess.SpawnSyncReturns<string> => ({ pid: 1, output: [null, stdout, ""], stdout, stderr: "", status, signal: null });
  /** What `spawnSync` gives for a process it ended at its bound: it never answered. */
  const neverAnswered = (program: string): childProcess.SpawnSyncReturns<string> => ({
    pid: 0, output: [null, "", ""], stdout: "", stderr: "", status: null, signal: "SIGTERM",
    error: Object.assign(new Error(`spawnSync ${program} ETIMEDOUT`), { code: "ETIMEDOUT" }),
  });
  const isPowerShell = (program: string): boolean => /\\powershell\.exe$/iu.test(program);
  /** The start the process reader's child prints for `LIVE_PID`: before the record, so the record's daemon. */
  const readerStart = (): childProcess.SpawnSyncReturns<string> => exited(`${JSON.stringify({ startedAt: STARTED_AT - 500 })}\n`);

  /**
   * Stops the busy daemon `LIVE_PID` names, which the home's lock does not prove, on the uninstall's machine for Windows
   * (`machineWithoutEngine`), the rest of it this file's stand-ins. Each process a read starts, the process reader's Node
   * or Windows PowerShell, gets what `answer` gives for its program, and goes to `starts`.
   */
  async function stopOnUninstallMachine(answer: (program: string) => childProcess.SpawnSyncReturns<string>, signals: Array<string | number | undefined>, starts: Start[]): Promise<StopDaemonResult> {
    vi.mocked(childProcess.spawnSync).mockImplementation(((program: string, args: readonly string[], options: childProcess.SpawnSyncOptions) => {
      starts.push({ program, args: [...args], timeout: Number(options.timeout) });
      return answer(program);
    }) as unknown as typeof childProcess.spawnSync);
    try {
      await writeFile(join(home, DAEMON_STATE_FILE), JSON.stringify(state("win32")));
      const { processStartedAt: read, endProcessStartedBy: end } = machineWithoutEngine("win32");
      return await stopDaemon(home, { ...machineWith("win32", signals, () => undefined), processStartedAt: read, endProcessStartedBy: end });
    } finally {
      vi.mocked(childProcess.spawnSync).mockReset();
    }
  }

  // The uninstall reads the daemon's start through the engine in a child Node process, so a Windows PowerShell that never
  // answers, as on a machine too busy to start it within the stop's 10 s, plays no part in the verdict.
  it("stops a busy daemon the home's lock does not prove on the uninstall's machine while Windows PowerShell never answers", async () => {
    const signals: Array<string | number | undefined> = [];
    const starts: Start[] = [];
    expect(await stopOnUninstallMachine(program => (isPowerShell(program) ? neverAnswered(program) : readerStart()), signals, starts)).toBe("stopped");
    expect(signals).toEqual(["SIGTERM"]);
    expect(existsSync(join(home, DAEMON_STATE_FILE))).toBe(false);
    // The lookup's read and the check's just before the SIGTERM, each the process reader's, with only its own bound.
    const read: Start = { program: process.execPath, args: [join(PACKAGE_ROOT, ENTRY_POINTS.processReader), "start", String(LIVE_PID)], timeout: ENGINE_READER_ANSWER_MS };
    expect(starts).toEqual([read, read]);
  });

  // A child ended at its bound read nothing, as a PowerShell ended at its bound did, but the stop says that the read did
  // not answer, apart from a start that answered and proved nothing; and it does not take the child for one that could
  // not read, so it starts no PowerShell after it.
  it("ends nothing, keeps the record and says the read of its start did not answer when the uninstall's child never answers", async () => {
    const signals: Array<string | number | undefined> = [];
    const starts: Start[] = [];
    await expect(stopOnUninstallMachine(neverAnswered, signals, starts)).rejects.toThrow(new RegExp(
      `^Rerail's read of when pid ${LIVE_PID}, which .+ names, started did not answer within 30 s, so Rerail could not tell whether it is this home's daemon and ended nothing\\. See its command line`,
      "u",
    ));
    expect(signals).toEqual([]);
    expect(JSON.parse(await readFile(join(home, DAEMON_STATE_FILE), "utf8"))).toMatchObject({ pid: LIVE_PID });
    expect(starts.map(({ program }) => program)).toEqual([process.execPath, process.execPath]);
  });

  // An install whose engine is missing or does not load must still be removable: the child then exits without an answer,
  // and the read goes through Windows PowerShell as before, within what is left of the stop's 10 s. Each child takes
  // 4 s of the case's clock before it exits, so each PowerShell read gets the 6 s left.
  it("reads the start through Windows PowerShell on the uninstall's machine when the child gives no answer, as when the engine does not load", async () => {
    const signals: Array<string | number | undefined> = [];
    const starts: Start[] = [];
    const filetime = String((BigInt(STARTED_AT - 500) + 11_644_473_600_000n) * 10_000n);
    const childMs = 4_000;
    const answer = (program: string): childProcess.SpawnSyncReturns<string> => {
      if (isPowerShell(program)) return exited(`${filetime}\r\n`);
      vi.setSystemTime(Date.now() + childMs);
      return exited("", 3);
    };
    vi.useFakeTimers({ toFake: ["Date"], now: Date.now() });
    try {
      expect(await stopOnUninstallMachine(answer, signals, starts)).toBe("stopped");
    } finally {
      vi.useRealTimers();
    }
    expect(signals).toEqual(["SIGTERM"]);
    expect(starts.map(({ program }) => (isPowerShell(program) ? "powershell" : "reader"))).toEqual(["reader", "powershell", "reader", "powershell"]);
    expect(starts.filter(({ program }) => isPowerShell(program)).map(({ timeout }) => timeout)).toEqual([10_000 - childMs, 10_000 - childMs]);
  });

  // The stop waits its 10 s for the pid to end, as for any daemon that does not end at its SIGTERM. With no start read,
  // that process and a daemon whose exit runs on look the same, and the stop kills it (the held-lock case above).
  it("sends no SIGKILL to a pid the daemon it stopped let go of, whoever has it now", { timeout: 20_000 }, async () => {
    const stateFile = join(home, DAEMON_STATE_FILE);
    const signals: Array<string | number | undefined> = [];
    await holdHome(home, LIVE_PID);
    await writeFile(stateFile, JSON.stringify(state("linux")));
    // The daemon ends at its SIGTERM and lets go of its lock, and another process, whose start reads later than the
    // record, takes its pid at once.
    const startedSince = (): number | undefined => (signals.includes("SIGTERM") ? anHourLater() : undefined);
    const machine: DaemonMachine = {
      ...machineWith("linux", signals, () => !signals.includes("SIGTERM"), startedSince),
      kill: (_pid, signal) => {
        if (signal !== 0) signals.push(signal);
        return true;
      },
    };
    const found = await lookupDaemon(home, machine);
    if (found.status === "absent") throw new Error("the daemon that holds the home was not found");
    expect(await stopFoundDaemon(home, found, machine)).toBe("stopped");
    expect(signals).toEqual(["SIGTERM"]);
  });
});

describe("the engine proof a lookup asks for", () => {
  // A busy daemon's engine is silent, not refusing: a lookup that read silence as a refusal dropped a daemon that runs.
  it("tells a listener that says nothing in time from one that hangs up or is not there", async () => {
    const root = await mkdtemp(join(tmpdir(), "rerail-proof-"));
    const socketPath = process.platform === "win32"
      ? String.raw`\\.\pipe\rerail-proof-silent-${process.pid}-${Date.now().toString(16)}`
      : join(root, "engine.sock");
    let hangUp = false;
    const held: Socket[] = [];
    const listener = createServer((socket) => {
      if (hangUp) socket.destroy();
      else held.push(socket);
    });
    listener.listen(socketPath);
    await once(listener, "listening");
    try {
      expect(await engineCapabilityProof(socketPath, "capability", 100)).toBe("silent");
      hangUp = true;
      expect(await engineCapabilityProof(socketPath, "capability", 1_000)).toBe("refused");
    } finally {
      for (const socket of held) socket.destroy();
      const closed = Promise.withResolvers<void>();
      listener.close(() => closed.resolve());
      await closed.promise;
      await removeFolder(root);
    }
    expect(await engineCapabilityProof(socketPath, "capability", 1_000)).toBe("refused");
  });
});

describe("the engine endpoint of a busy daemon", () => {
  let home: string;

  beforeEach(async () => {
    home = await mkdtemp(join(tmpdir(), "rerail-endpoint-"));
  });

  afterEach(async () => {
    vi.unstubAllGlobals();
    await removeFolder(home);
  });

  // RERAIL_AUTOSTART=1 starts a daemon, and the start finds this one alive; 0 starts none and looks it up.
  it.each(["1", "0"])("waits for a daemon that is alive but not answering once (RERAIL_AUTOSTART=%s)", async autostart => {
    await writeFile(join(home, DAEMON_STATE_FILE), JSON.stringify(stateFor({ url: "http://127.0.0.1:4791/" })));
    const probes: string[] = [];
    vi.stubGlobal("fetch", vi.fn(async (url: URL) => {
      probes.push(String(url));
      throw new Error("connect ECONNREFUSED 127.0.0.1:4791");
    }));
    // A Linux daemon whose pid is alive and holds the home, and whose every health probe fails.
    await holdHome(home, DEAD_PID);
    const machine = fakeMachine("linux", { env: { RERAIL_HOME: home, RERAIL_AUTOSTART: autostart }, kill: () => true, homeDaemonLockHeld: () => true });
    await expect(daemonEngineEndpoint(true, undefined, machine)).rejects.toThrow(/alive but not answering/u);
    // The first probe and the busy wait's: against a daemon that answers late they wait up to 2 s and 10 s, and a
    // third probe would wait 10 s more.
    expect(probes).toEqual(["http://127.0.0.1:4791/healthz", "http://127.0.0.1:4791/healthz"]);
  });

  // With autostart on, a start leaves a busy daemon alone and waits for it. One that then answers from another package
  // takes no event, and the error says so without naming a setting the person did not set.
  it.each([undefined, "1"])("says a daemon of another package that answered late is running (RERAIL_AUTOSTART=%s)", async autostart => {
    await writeFile(join(home, DAEMON_STATE_FILE), JSON.stringify(stateFor({ url: "http://127.0.0.1:4791/" })));
    let probes = 0;
    vi.stubGlobal("fetch", vi.fn(async () => {
      probes += 1;
      if (probes === 1) throw new Error("connect ECONNREFUSED 127.0.0.1:4791");
      return Response.json({ status: "ok", pid: DEAD_PID });
    }));
    const env = autostart === undefined ? { RERAIL_HOME: home } : { RERAIL_HOME: home, RERAIL_AUTOSTART: autostart };
    await holdHome(home, DEAD_PID);
    const machine = fakeMachine("linux", { env, kill: () => true, homeDaemonLockHeld: () => true });
    await expect(daemonEngineEndpoint(true, undefined, machine)).rejects.toThrow(
      new Error("the running Rerail daemon is from another Rerail package or an earlier release; run rerail daemon stop, then rerail daemon start"),
    );
    expect(probes).toBe(2);
  });

  // The event stream's events after its first keep whichever daemon runs: after `rerail update` that is the newer
  // package's, which a stream of the older one would otherwise stop and replace with its own.
  it("takes a running daemon of another package as it is, starting nothing, when the caller may not replace it", async () => {
    const state = stateFor({ url: "http://127.0.0.1:4791/" });
    await writeFile(join(home, DAEMON_STATE_FILE), JSON.stringify(state));
    const asked = vi.fn(async (_url: string | URL, _init?: RequestInit) => Response.json({ status: "ok", pid: DEAD_PID }));
    vi.stubGlobal("fetch", asked);
    await holdHome(home, DEAD_PID);
    // A replacement would ask this daemon to stop, then start one: this machine starts no process.
    const machine = fakeMachine("linux", { env: { RERAIL_HOME: home, RERAIL_AUTOSTART: "1" }, kill: () => true, homeDaemonLockHeld: () => true });
    expect(await runningDaemonEngineEndpoint(undefined, machine, false)).toEqual({ status: "running", endpoint: { socketPath: state.kernelSocketPath } });
    // It was asked only for its health, never to stop.
    expect(new Set(asked.mock.calls.map(([url]) => String(url)))).toEqual(new Set(["http://127.0.0.1:4791/healthz"]));
  });
});

describe("launching the daemon", () => {
  let home: string;

  beforeEach(async () => {
    home = await mkdtemp(join(tmpdir(), "rerail-launch-"));
  });

  afterEach(async () => {
    await removeFolder(home);
  });

  it("on Windows reads a launched process's exit code from the handle the native spawn kept, whoever has its pid now", () => {
    // A live pid, as when Windows has given a dead daemon's pid to another process during the start wait.
    const codes: Array<number | null> = [null, 3];
    let closed = false;
    const exitCode = (): number | null => {
      // As the native module does: it closes the handle once it has given the code, and a later read is an error.
      if (closed) throw new Error(`process ${process.pid} was not started by spawnDetached in this process`);
      const code = codes.shift() ?? null;
      closed = code !== null;
      return code;
    };
    const machine = fakeMachine("win32", { kill: () => true, spawnDetached: () => ({ pid: process.pid, exitCode }) });
    const daemon = launchDetached({ args: ["daemon.js"], cwd: undefined, env: {}, logFile: join(home, DAEMON_LOG_FILE) }, machine);
    expect(daemon.exitReason()).toBeUndefined();
    expect(daemon.exitReason()).toBe("exited with code 3");
    // Asked again once the handle is closed, it gives the same reason, and the code it read.
    expect(daemon.exitReason()).toBe("exited with code 3");
    expect(daemon.exitCode()).toBe(3);
  });

  it("goes through the native spawn on Windows, whose hidden console the daemon's Git and npm share, never Node's detached spawn", () => {
    const launched: NativeLaunch[] = [];
    // This process's pid, which the machine reads as gone, from a binary that keeps no handle: the exit is the
    // machine's answer, not this OS's. Node's spawn is the fake machine's, which fails the test.
    const machine = fakeMachine("win32", {
      nodeExecutable: () => String.raw`C:\Program Files\nodejs\node.exe`,
      spawnDetached: launch => {
        launched.push(launch);
        return { pid: process.pid };
      },
    });
    const log = join(home, DAEMON_LOG_FILE);
    const daemon = launchDetached({ args: ["cli.js", "daemon", "start"], cwd: undefined, env: { A: "1", B: undefined }, logFile: log }, machine);
    expect(daemon.pid).toBe(process.pid);
    expect(daemon.exitReason()).toBe("exited");
    expect(daemon.exitCode()).toBeNull();
    expect(launched).toEqual([{
      program: String.raw`C:\Program Files\nodejs\node.exe`, args: ["cli.js", "daemon", "start"], cwd: null, env: { A: "1" }, logFile: log,
    }]);
  });

  /** Starts the console probe as Rerail starts the daemon, through launchDetached, with its output in `log`. */
  const launchProbe = (log: string) => ({ args, cwd }: ProbeLaunch): StartedProbe => {
    const probe = launchDetached({ args, cwd, env: process.env, logFile: log });
    return {
      ended: () => probe.exitReason() !== undefined,
      kill: () => {
        if (probe.pid !== undefined) process.kill(probe.pid);
      },
      output: async () => await readFile(log, "utf8"),
    };
  };

  // What Windows did, read without asking Rerail's helper. A process started with no console, as Node's detached spawn
  // started Rerail 0.1.3's daemon, fails it twice: it has no console, and a Git it starts without windowsHide gets a
  // console of its own, with a window.
  it.runIf(process.platform === "win32")("on Windows starts a process with a console, which a Git started without windowsHide shares", async () => {
    const seen = await runConsoleProbe(home, launchProbe(join(home, "probe.log")));
    // windowsHide gives the second Git a console of its own with no window, so its console host shows the count is read.
    expect(seen).toEqual({ attached: true, consoleHosts: [0, 1] });
  }, 60_000);

  // The native spawn on Windows, Node's elsewhere: each platform's launch, on every OS.
  it.each(["linux", "win32"] as const)("starts the daemon in the Rerail home and names the caller's folder as its workspace root (%s)", async platform => {
    const launches: Array<{ args: readonly string[]; cwd: unknown }> = [];
    const machine = fakeMachine(platform, {
      spawn: (_command, args, options) => {
        launches.push({ args, cwd: options.cwd });
        const child = Object.assign(new EventEmitter(), { pid: DEAD_PID, unref() {} });
        process.nextTick(() => child.emit("exit", 1, null));
        return child;
      },
      spawnDetached: ({ args, cwd }) => {
        launches.push({ args, cwd });
        return { pid: DEAD_PID };
      },
    });
    const repository = join(home, "repository");
    await mkdir(repository);
    const packageRoot = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..");
    await expect(startDaemon(
      { home, packageRoot, ensureSqlite: async root => ({ prefix: root, rebuilt: false }) },
      { dev: true, port: 0, cwd: repository },
      machine,
    )).rejects.toThrow(/exited/u);
    expect(launches).toHaveLength(1);
    expect(launches[0]!.cwd).toBe(home);
    const args = launches[0]!.args;
    expect(args[args.indexOf("--workspace-root") + 1]).toBe(resolve(repository));
  });

  // Every way Rerail starts the daemon but a hook's autostart (under "autostartDaemon"): `rerail daemon start` and
  // set-up's start (startDaemon), a hook's start before it sends its settings (startDaemonForPackage), and the
  // replacement a daemon starts near its heap limit (relaunchDaemon). Each must reach the native spawn, as the console
  // probe above is started. The fake machine's Node spawn fails the test: Node's detached gives the daemon no console.
  it.each(["startDaemon", "startDaemonForPackage", "relaunchDaemon"] as const)("on Windows starts the daemon through the native spawn, never Node's detached spawn (%s)", async start => {
    const launches: NativeLaunch[] = [];
    const machine = fakeMachine("win32", {
      env: { RERAIL_HOME: home },
      spawnDetached: launch => {
        launches.push(launch);
        return { pid: DEAD_PID };
      },
    });
    const packageRoot = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..");
    const control = { home, packageRoot, ensureSqlite: async (root: string) => ({ prefix: root, rebuilt: false }) };
    if (start === "relaunchDaemon") relaunchDaemon(["daemon.js"], join(home, DAEMON_LOG_FILE), machine);
    else await expect((start === "startDaemon" ? startDaemon : startDaemonForPackage)(control, { dev: true, port: 0 }, machine)).rejects.toThrow(/exited/u);
    expect(launches).toHaveLength(1);
  });

  /**
   * A machine whose launched daemon never answers, on each platform's launch: it writes one line to the log, makes what
   * `records` makes, the clock passes the start's 15 s wait during the start's first look, after it asked whether the
   * process runs, and with `exits` the process exits with code 3 then too, so only the start's last question, at the
   * end of its wait, sees it.
   */
  function launchPastTheWait(platform: "linux" | "win32", exits: boolean, records = (): void => undefined): DaemonMachine {
    const pastTheWait = (): void => {
      if (!exits) appendFileSync(join(home, DAEMON_LOG_FILE), "rerail daemon: reading its TLS files\n");
      records();
      setImmediate(() => vi.setSystemTime(Date.now() + 16_000));
    };
    const exitCodes = [null, exits ? 3 : null];
    return fakeMachine(platform, {
      spawn: () => {
        pastTheWait();
        const child = Object.assign(new EventEmitter(), { pid: 4242, unref() {} });
        if (exits) setImmediate(() => child.emit("exit", 3, null));
        return child;
      },
      spawnDetached: () => {
        pastTheWait();
        return { pid: 4242, exitCode: () => exitCodes.shift() ?? null };
      },
    });
  }

  /** What a start says of the daemon 4242 it launched and leaves running, which has not answered within its wait. */
  const mayStillStart = /^Rerail daemon \(pid 4242\) has not answered within 15s and may still be starting; this start leaves it running\. Once it answers, rerail status shows it running\. See .*daemon\.log:\n/u;

  it.each(["linux", "win32"] as const)("says the daemon it launched still runs, with its pid, when it has not answered by the end of the start's wait (%s)", async platform => {
    vi.useFakeTimers({ toFake: ["Date"], now: Date.now() });
    try {
      const control = { home, packageRoot: resolve(dirname(fileURLToPath(import.meta.url)), "..", ".."), ensureSqlite: async (root: string) => ({ prefix: root, rebuilt: false }) };
      const unanswered = await startDaemon(control, { dev: true, port: 0 }, launchPastTheWait(platform, false)).then(() => undefined, (error: unknown) => error as Error);
      expect(unanswered?.message).toMatch(mayStillStart);
      expect(unanswered?.message).toMatch(/:\nrerail daemon: reading its TLS files$/u);
      expect(unanswered?.message).not.toMatch(/did not become ready/u);
    } finally {
      vi.useRealTimers();
    }
  });

  // #1391: the start says the daemon is upgrading and for how long, not just that it may still be starting.
  it("says the daemon it launched is upgrading the database, and for how long, when it has not answered by the end of the start's wait", async () => {
    const records = (): void => {
      mkdirSync(join(home, LOCKS_DIR), { recursive: true });
      writeFileSync(join(home, LOCKS_DIR, "daemon.json"), JSON.stringify({ pid: 4242, starting: true }));
      writeFileSync(join(home, "rerail.sqlite.upgrading"), JSON.stringify({ pid: 4242, since: Date.now(), what: "this Rerail's schema steps (audit-attribution)" }));
    };
    // The daemon's pid is alive, and it holds the home's lock.
    const machine: DaemonMachine = { ...launchPastTheWait("linux", false, records), kill: () => true, homeDaemonLockHeld: () => true };
    const control = { home, packageRoot: resolve(dirname(fileURLToPath(import.meta.url)), "..", ".."), ensureSqlite: async (root: string) => ({ prefix: root, rebuilt: false }) };
    vi.useFakeTimers({ toFake: ["Date"], now: Date.now() });
    try {
      const unanswered = await startDaemon(control, { dev: true, port: 0 }, machine).then(() => undefined, (error: unknown) => error);
      expect(unanswered).toBeInstanceOf(DaemonStillStartingError);
      expect(unanswered).toMatchObject({ pid: 4242 });
      expect((unanswered as Error).message).toMatch(new RegExp(
        "^Rerail daemon \\(pid 4242\\) is upgrading the database \\(1\\d s so far; this can take minutes\\); it was left running\\. "
          + "Hook events are kept until it's ready\\. See .*daemon\\.log",
        "u",
      ));
    } finally {
      vi.useRealTimers();
    }
  });

  // Two states where the next start does not wait for the daemon a start launched and left running: one that has
  // written daemon.json and does not answer, which the next start names to stop at once, and on Windows one that holds
  // the home before its engine pipe is listed, beside which the next start launches another daemon. The start's line
  // promises no second wait in either: it says the daemon may still be starting, and that `rerail status` shows it
  // once it answers.
  it.each(["linux", "win32"] as const)("promises no second wait for a daemon it launched that has written daemon.json and does not answer, which the next start names to stop (%s)", async platform => {
    const state = stateFor({ pid: 4242, accessToken: "capability", ...(platform === "win32" ? { kernelSocketPath: enginePipeName(join(home, "rerail.sqlite")) } : {}) });
    const records = (): void => writeFileSync(join(home, DAEMON_STATE_FILE), JSON.stringify(state));
    // The daemon's pid is alive, and on Windows its engine pipe is listed and its engine silent, as a paused one's is.
    const machine: DaemonMachine = {
      ...launchPastTheWait(platform, false, records),
      kill: () => true,
      pipes: () => platform === "win32" ? [pipeNameOf(state.kernelSocketPath)] : [],
      capabilityProof: async () => "silent",
    };
    const control = { home, packageRoot: resolve(dirname(fileURLToPath(import.meta.url)), "..", ".."), ensureSqlite: async (root: string) => ({ prefix: root, rebuilt: false }) };
    vi.useFakeTimers({ toFake: ["Date"], now: Date.now() });
    try {
      const first = await startDaemon(control, { dev: true, port: 0 }, machine).then(() => "", (error: unknown) => (error as Error).message);
      expect(first).toMatch(mayStillStart);
      expect(first).not.toMatch(/start again|wait for it/u);
      await expect(startDaemon(control, { dev: true, port: 0 }, machine)).rejects.toThrow(
        `Rerail daemon pid 4242 is alive but not answering at ${state.url}; run rerail daemon stop, then rerail daemon start.`,
      );
    } finally {
      vi.useRealTimers();
    }
  }, 20_000);

  it("promises no second wait for a daemon it launched that holds the home before its engine pipe is listed on Windows, beside which the next start launches another", async () => {
    const records = (): void => {
      mkdirSync(join(home, LOCKS_DIR), { recursive: true });
      writeFileSync(join(home, LOCKS_DIR, "daemon.json"), JSON.stringify({ pid: 4242 }));
    };
    // The daemon's pid is alive, and no engine pipe is listed.
    const machine: DaemonMachine = { ...launchPastTheWait("win32", false, records), kill: () => true };
    const control = { home, packageRoot: resolve(dirname(fileURLToPath(import.meta.url)), "..", ".."), ensureSqlite: async (root: string) => ({ prefix: root, rebuilt: false }) };
    vi.useFakeTimers({ toFake: ["Date"], now: Date.now() });
    try {
      const first = await startDaemon(control, { dev: true, port: 0 }, machine).then(() => "", (error: unknown) => (error as Error).message);
      expect(first).toMatch(mayStillStart);
      expect(first).not.toMatch(/start again|wait for it/u);
      // The next start launches another daemon at once, which exits since the home is held.
      let launchedAgain = false;
      const next: DaemonMachine = { ...machine, spawnDetached: () => {
        launchedAgain = true;
        return { pid: 4343, exitCode: () => 1 };
      } };
      await expect(startDaemon(control, { dev: true, port: 0 }, next)).rejects.toThrow(/^Rerail daemon exited with code 1 before it was ready\.$/u);
      expect(launchedAgain).toBe(true);
    } finally {
      vi.useRealTimers();
    }
  }, 20_000);

  // A daemon a start launched, which took the home's lock and recorded itself beside it as it did, and has not written
  // daemon.json. A start after that one finds it recorded at each look of its own wait, so by the end of that wait the
  // daemon has held the home at least that long, after the wait of the start that launched it. The start says what a
  // stop says of it, the pid its record names and how to see that process's command line before ending it, and that
  // it leaves it running; a holder whose record is gone by the end of the wait, as one that exited then, is named by no
  // pid.
  it.each(["linux", "win32"] as const)("names the daemon a start launched that holds the home and has not recorded itself by the end of the next start's wait, to check before ending, and leaves it running (%s)", async platform => {
    const record = join(home, LOCKS_DIR, "daemon.json");
    const takesTheLock = (): void => {
      mkdirSync(join(home, LOCKS_DIR), { recursive: true });
      writeFileSync(record, JSON.stringify({ pid: 4242 }));
    };
    // The next start asks the home's lock at each look, as its polls make them, and its clock passes the 15 s wait at
    // the third. With `leaves`, the holder lets the home go and removes its record as that start's wait ends.
    let asks = 0;
    let leaves = false;
    const lockHeld = (): boolean => {
      asks += 1;
      vi.setSystemTime(Date.now() + 5_000);
      if (leaves && asks % 3 === 0) rmSync(record, { force: true });
      return true;
    };
    // The daemon's pid is alive, and on Windows its engine pipe is listed, as a paused one's is.
    const machine: DaemonMachine = {
      ...launchPastTheWait(platform, false, takesTheLock),
      kill: () => true,
      pipes: () => [pipeNameOf(enginePipeName(join(home, "rerail.sqlite")))],
      homeDaemonLockHeld: lockHeld,
    };
    const control = { home, packageRoot: resolve(dirname(fileURLToPath(import.meta.url)), "..", ".."), ensureSqlite: async (root: string) => ({ prefix: root, rebuilt: false }) };
    const commandLine = platform === "win32"
      ? `powershell -NoProfile -Command "(Get-CimInstance Win32_Process -Filter 'ProcessId=4242').CommandLine"`
      : "ps -p 4242 -o command=";
    const unrecorded = `A Rerail daemon holds ${home} but has not written daemon.json within 15s`;
    const named = `${unrecorded}. ${record} names pid 4242, which Rerail could not show is that daemon: see its command line `
      + `with ${commandLine}, and end it only if it runs Rerail's daemon-entry.js for this home. Then run rerail daemon start.`;
    const leftRunning = " This start leaves that process running.";
    vi.useFakeTimers({ toFake: ["Date"], now: Date.now() });
    try {
      const first = await startDaemon(control, { dev: true, port: 0 }, machine).then(() => "", (error: unknown) => (error as Error).message);
      expect(first).toMatch(mayStillStart);
      expect(asks).toBe(0);
      // Set-up's and a person's start, and a hook's start before it sends its settings.
      for (const next of [startDaemon, startDaemonForPackage]) {
        asks = 0;
        await expect(next(control, { dev: true, port: 0 }, machine)).rejects.toThrow(`${named}${leftRunning}`);
        expect(asks).toBe(3);
      }
      leaves = true;
      await expect(startDaemon(control, { dev: true, port: 0 }, machine)).rejects.toThrow(`${unrecorded}; end that process, then run rerail daemon start.${leftRunning}`);
      leaves = false;
      takesTheLock();
      expect(await stopDaemon(home, machine).then(String, (error: unknown) => (error as Error).message)).toBe(named);
    } finally {
      vi.useRealTimers();
    }
  }, 20_000);

  // daemon.log grows across runs, and a launch can write much before it exits: a start reads only the end of what this
  // launch wrote.
  it.each(["linux", "win32"] as const)("shows the last whole lines of what a launch that exits wrote, read from the end of the log (%s)", async platform => {
    const log = join(home, DAEMON_LOG_FILE);
    await writeFile(log, "an earlier run\n".repeat(1_000));
    // Thirty lines of 9,000 bytes: the last 64 KiB hold the last seven whole and the end of the one before.
    const lines = Array.from({ length: 30 }, (_, at) => `line ${String(at).padStart(2, "0")} ${"x".repeat(8_991)}`);
    const writes = (): void => appendFileSync(log, `${lines.join("\n")}\n`);
    const machine = fakeMachine(platform, {
      spawn: () => {
        writes();
        const child = Object.assign(new EventEmitter(), { pid: 4242, unref() {} });
        setImmediate(() => child.emit("exit", 3, null));
        return child;
      },
      spawnDetached: () => {
        writes();
        return { pid: 4242, exitCode: () => 3 };
      },
    });
    const control = { home, packageRoot: resolve(dirname(fileURLToPath(import.meta.url)), "..", ".."), ensureSqlite: async (root: string) => ({ prefix: root, rebuilt: false }) };
    const failure = await startDaemon(control, { dev: true, port: 0 }, machine).then(() => "", (error: unknown) => (error as Error).message);
    expect(failure).toBe(`Rerail daemon exited with code 3 before it was ready:\n${lines.slice(-7).join("\n")}`);
  });

  it.each(["linux", "win32"] as const)("says why the daemon it launched ended when it exits during the start's last poll (%s)", async platform => {
    vi.useFakeTimers({ toFake: ["Date"], now: Date.now() });
    try {
      const control = { home, packageRoot: resolve(dirname(fileURLToPath(import.meta.url)), "..", ".."), ensureSqlite: async (root: string) => ({ prefix: root, rebuilt: false }) };
      await expect(startDaemon(control, { dev: true, port: 0 }, launchPastTheWait(platform, true))).rejects.toThrow(/^Rerail daemon exited with code 3 before it was ready\.$/u);
    } finally {
      vi.useRealTimers();
    }
  });
});

describe("autostartDaemon", () => {
  it("launches the daemon verb, never `rerail start`, in the Rerail home, and on Windows through the native spawn, never Node's detached one", async () => {
    const home = await mkdtemp(join(tmpdir(), "rerail-autostart-"));
    const spawned: Array<{ args: readonly string[]; cwd: string | null }> = [];
    // Node's `detached: true` on Windows gives the launcher no console, so every console program it starts opens a
    // window. The fake machine's Node spawn fails the launch, which the autostart swallows: nothing would be spawned.
    const machine = fakeMachine("win32", {
      env: { RERAIL_HOME: home, RERAIL_AUTOSTART: "1" },
      spawnDetached: ({ args, cwd }) => {
        spawned.push({ args, cwd });
        return { pid: DEAD_PID };
      },
    });
    try {
      // Once per process: this is the only call this file makes.
      autostartDaemon(machine);
      expect(spawned).toHaveLength(1);
      // Windows holds a process's current folder open: a launcher started in the session's folder kept that checkout
      // from being deleted or renamed while it ran. The session's folder goes to it by name, as the daemon's workspace.
      expect(spawned[0]!.cwd).toBe(home);
      expect(spawned[0]!.args.slice(1)).toEqual(["daemon", "start", "--workspace-root", process.cwd()]);
      expect(spawned[0]!.args[0]).toMatch(/[\\/]dist[\\/]cli[\\/]cli\.js$/u);
    } finally {
      await removeFolder(home);
    }
  });

  const packageRoot = resolve(dirname(fileURLToPath(import.meta.url)), "..", "..");
  const daemonControlModule = pathToFileURL(join(packageRoot, "src", "runtime", "daemon-control.ts")).href;

  /**
   * A process of its own, as every hook is, that finds no daemon in `home`: it prints `ready`, and on each line on stdin
   * calls `launch` (autostartDaemon by default) and prints how many processes it has launched, exiting after `calls`
   * lines. Its machine counts launches and starts nothing; the launcher it reports is `launcher`, by default the test's
   * own process, which runs for the whole test as a real launcher runs for its start, and null reports none. Its pid
   * checks are real, but for `handOverFrom`: the autostart that, as this hook looks at it, hands its claim to `launcher`
   * and exits.
   */
  function hookProcess(home: string, { calls = 1, launcher = process.pid, handOverFrom, launch = "autostartDaemon" }: {
    calls?: number;
    launcher?: number | null;
    handOverFrom?: number;
    launch?: "autostartDaemon" | "launchAutostart";
  } = {}): {
    child: ChildProcess;
    ready: Promise<void>;
    go: () => void;
    /** Sends one line and resolves with the launches counted after it. */
    call: () => Promise<number>;
    launches: Promise<number>;
  } {
    const child = spawn(process.execPath, [
      "--import", "tsx", "--input-type=module", "-e",
      `import { EventEmitter } from "node:events";
       import { writeFileSync } from "node:fs";
       import { join } from "node:path";
       import { createInterface } from "node:readline";
       const { AUTOSTART_CLAIM_FILE, ${launch} } = await import(${JSON.stringify(daemonControlModule)});
       let launches = 0;
       const launcher = ${launcher ?? "undefined"};
       const started = () => {
         launches += 1;
         return Object.assign(new EventEmitter(), { pid: launcher, unref() {} });
       };
       const handOverFrom = ${handOverFrom ?? "undefined"};
       const machine = {
         platform: process.platform,
         env: process.env,
         kill: (pid, signal) => {
           if (pid !== handOverFrom) return process.kill(pid, signal);
           writeFileSync(join(process.env.RERAIL_HOME, AUTOSTART_CLAIM_FILE), String(launcher));
           throw Object.assign(new Error("kill ESRCH"), { code: "ESRCH" });
         },
         pipes: () => [],
         holdsCapability: async () => false,
         forgetMainInstanceHolder: () => undefined,
         mainInstanceLockHeld: () => undefined,
         homeDaemonLockHeld: () => undefined,
         nodeExecutable: () => process.execPath,
         spawnDetached: () => { launches += 1; return { pid: launcher }; },
         spawn: started,
         spawnShown: started,
       };
       process.stdout.write("ready\\n");
       let calls = ${calls};
       for await (const _line of createInterface({ input: process.stdin })) {
         ${launch}(machine);
         process.stdout.write("launches " + launches + "\\n");
         if (--calls === 0) process.exit(0);
       }`,
    ], { cwd: packageRoot, env: { ...process.env, RERAIL_HOME: home, RERAIL_AUTOSTART: "1" }, stdio: ["pipe", "pipe", "pipe"] });
    let output = "";
    let errors = "";
    child.stdout!.setEncoding("utf8").on("data", (chunk: string) => { output += chunk; });
    child.stderr!.setEncoding("utf8").on("data", (chunk: string) => { errors += chunk; });
    const exited = once(child, "exit");
    const counts = (): number[] => [...output.matchAll(/launches (\d+)/gu)].map(match => Number(match[1]));
    const ready = (async () => {
      while (!output.includes("ready\n")) {
        if (child.exitCode !== null) throw new Error(`hook process exited before it was ready: ${errors}`);
        await new Promise(resolve => setTimeout(resolve, 10));
      }
    })();
    let sent = 0;
    const call = async (): Promise<number> => {
      sent += 1;
      child.stdin!.write("go\n");
      while (counts().length < sent) {
        if (child.exitCode !== null) throw new Error(`hook process exited before it answered: ${errors}`);
        await new Promise(resolve => setTimeout(resolve, 10));
      }
      return counts()[sent - 1]!;
    };
    const launches = exited.then(() => {
      const counted = counts().at(-1);
      if (counted === undefined) throw new Error(`hook process printed no count: ${errors}`);
      return counted;
    });
    launches.catch(() => undefined);
    return { child, ready, go: () => child.stdin!.write("go\n"), call, launches };
  }

  it("launches one `rerail daemon start` when several hooks find no daemon at the same moment", async () => {
    const home = await mkdtemp(join(tmpdir(), "rerail-autostart-"));
    // After a daemon stops, every hook in flight finds it gone; each is its own process, so a flag in a process
    // cannot keep the others from launching.
    const hooks = Array.from({ length: 6 }, () => hookProcess(home));
    try {
      await Promise.all(hooks.map(async hook => await hook.ready));
      for (const hook of hooks) hook.go();
      const launches = await Promise.all(hooks.map(async hook => await hook.launches));
      expect(launches.reduce((sum, count) => sum + count, 0)).toBe(1);
      // The claim names the launcher, so it holds for as long as that launch runs and no longer.
      expect(await readFile(join(home, AUTOSTART_CLAIM_FILE), "utf8")).toBe(String(process.pid));
    } finally {
      for (const { child } of hooks) if (child.exitCode === null && child.signalCode === null) child.kill("SIGKILL");
      await removeFolder(home);
    }
  }, 60_000);

  it("leaves the start to a launcher that runs, and launches past a claim whose launcher is gone or no longer renews it", async () => {
    const claims: Array<{ content: string; at?: Date }> = [
      { content: String(process.pid) },
      // Just created, its launcher's pid not written yet.
      { content: "" },
      // Its launcher died, or was killed, without a daemon.
      { content: String(DEAD_PID) },
      // A launcher renews its claim every second while it runs (`keepAutostartClaim`): one killed 10 s ago renews it no
      // more, and the pid it names, alive now, can be another process the system gave a dead launcher's pid to.
      { content: String(process.pid), at: new Date(Date.now() - 10_000) },
      { content: String(process.pid), at: new Date(Date.now() - 60_000) },
      // Made before the clock moved back a minute: without the distance both ways it would hold until the clock caught up.
      { content: String(process.pid), at: new Date(Date.now() + 60_000) },
    ];
    const homes = await Promise.all(claims.map(async () => await mkdtemp(join(tmpdir(), "rerail-autostart-"))));
    const hooks = homes.map(home => hookProcess(home));
    try {
      await Promise.all(hooks.map(async hook => await hook.ready));
      // Written once every hook is up, just before they look: a claim holds for 5 s unrenewed, and six hooks starting
      // on a busy machine can take longer than that.
      for (const [index, { content, at }] of claims.entries()) {
        const claim = join(homes[index]!, AUTOSTART_CLAIM_FILE);
        await writeFile(claim, content);
        if (at !== undefined) await utimes(claim, at, at);
      }
      for (const hook of hooks) hook.go();
      expect(await Promise.all(hooks.map(async hook => await hook.launches))).toEqual([0, 0, 1, 1, 1, 1]);
    } finally {
      for (const { child } of hooks) if (child.exitCode === null && child.signalCode === null) child.kill("SIGKILL");
      await Promise.all(homes.map(async home => await removeFolder(home)));
    }
  }, 60_000);

  it("leaves the start to the launcher a claim is handed to while a hook finds the autostart that made it gone", async () => {
    const home = await mkdtemp(join(tmpdir(), "rerail-autostart-"));
    const claim = join(home, AUTOSTART_CLAIM_FILE);
    // The autostart that made the claim hands it to its launcher, this test's process, then exits: a hook that read the
    // claim before the hand-over finds the autostart gone after it, and the claim names a launcher that runs.
    const autostart = DEAD_PID - 1;
    const hook = hookProcess(home, { handOverFrom: autostart });
    try {
      await hook.ready;
      await writeFile(claim, String(autostart));
      hook.go();
      expect(await hook.launches).toBe(0);
      expect(await readFile(claim, "utf8")).toBe(String(process.pid));
    } finally {
      if (hook.child.exitCode === null && hook.child.signalCode === null) hook.child.kill("SIGKILL");
      await removeFolder(home);
    }
  }, 60_000);

  it("renews the claim that names this process, its launcher, for the life of a start, and no other launcher's", async () => {
    const [own, other, late, hung] = await Promise.all([1, 2, 3, 4].map(async () => await mkdtemp(join(tmpdir(), "rerail-autostart-"))));
    const long = new Date(Date.now() - 4_000);
    const claims = {
      own: join(own!, AUTOSTART_CLAIM_FILE),
      other: join(other!, AUTOSTART_CLAIM_FILE),
      late: join(late!, AUTOSTART_CLAIM_FILE),
      hung: join(hung!, AUTOSTART_CLAIM_FILE),
    };
    await writeFile(claims.own, String(process.pid));
    await writeFile(claims.other, String(DEAD_PID));
    await writeFile(claims.late, String(process.pid));
    await writeFile(claims.hung, String(process.pid));
    for (const claim of Object.values(claims)) await utimes(claim, long, long);
    const renewed = async (claim: string): Promise<boolean> => (await stat(claim)).mtimeMs > long.getTime() + 1_000;
    // A start's waits for the start lock, a holder's record and the daemon run 15 s each: a launcher that started 31 s
    // ago may be in its last one and keeps its claim; one that started 46 s ago has outlived them all, and does not.
    const stops = [
      keepAutostartClaim(own!, Date.now()),
      keepAutostartClaim(other!, Date.now()),
      keepAutostartClaim(late!, Date.now() - 31_000),
      keepAutostartClaim(hung!, Date.now() - 46_000),
    ];
    try {
      await until(async () => await renewed(claims.own), 5_000);
      // Renewed again a second later, not only as it began: the lease of 5 s outlasts no start without it.
      const first = (await stat(claims.own)).mtimeMs;
      await delay(1_500);
      expect((await stat(claims.own)).mtimeMs).toBeGreaterThan(first);
      expect(await renewed(claims.late)).toBe(true);
      expect(await renewed(claims.other)).toBe(false);
      expect(await renewed(claims.hung)).toBe(false);
    } finally {
      for (const stop of stops) stop();
      await Promise.all([own, other, late, hung].map(async home => await removeFolder(home!)));
    }
  }, 30_000);

  it("launches again, from a process that hands many events to the daemon, once the launch it made has ended without a daemon", async () => {
    const home = await mkdtemp(join(tmpdir(), "rerail-autostart-"));
    const claim = join(home, AUTOSTART_CLAIM_FILE);
    // The event stream: one process for a whole session, which asks at each event that finds no daemon.
    const stream = hookProcess(home, { calls: 3, launch: "launchAutostart" });
    try {
      await stream.ready;
      expect(await stream.call()).toBe(1);
      // Its launcher runs and holds the claim: the next event leaves the start to it.
      expect(await stream.call()).toBe(1);
      // That launch ended without a daemon, and its start ended the claim.
      await rm(claim);
      expect(await stream.call()).toBe(2);
    } finally {
      if (stream.child.exitCode === null && stream.child.signalCode === null) stream.child.kill("SIGKILL");
      await removeFolder(home);
    }
  }, 60_000);

  it("launches at a later session start once the launch it left the start to has ended without a daemon", async () => {
    const home = await mkdtemp(join(tmpdir(), "rerail-autostart-"));
    const claim = join(home, AUTOSTART_CLAIM_FILE);
    // A long-lived process, as a Pi session running Rerail in-process is, that asks once per session start.
    const session = hookProcess(home, { calls: 2 });
    try {
      await session.ready;
      await writeFile(claim, String(process.pid));
      expect(await session.call()).toBe(0);
      // That launch failed and ended its claim; the daemon is still down.
      await rm(claim);
      expect(await session.call()).toBe(1);
    } finally {
      if (session.child.exitCode === null && session.child.signalCode === null) session.child.kill("SIGKILL");
      await removeFolder(home);
    }
  }, 60_000);

  it("ends its claim when the launch starts no process, so the next process to find the daemon down launches", async () => {
    const home = await mkdtemp(join(tmpdir(), "rerail-autostart-"));
    // A launch that could not start reports no pid (Node's spawn on ENOENT or EAGAIN), and its error comes later.
    const hook = hookProcess(home, { launcher: null });
    try {
      await hook.ready;
      hook.go();
      expect(await hook.launches).toBe(1);
      expect(existsSync(join(home, AUTOSTART_CLAIM_FILE))).toBe(false);
    } finally {
      if (hook.child.exitCode === null && hook.child.signalCode === null) hook.child.kill("SIGKILL");
      await removeFolder(home);
    }
  }, 60_000);
});
