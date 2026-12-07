import { execFile } from "node:child_process";
import { constants, existsSync, readFileSync } from "node:fs";
import { mkdtemp, open, readFile, rm, writeFile, type FileHandle } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { pathToFileURL } from "node:url";
import { promisify } from "node:util";
import { describe, expect, test, vi } from "vitest";
import { selfSignedCertificate } from "../../test/support/self-signed-certificate.js";

const run = promisify(execFile);
const cli = join(process.cwd(), "dist", "cli", "cli.js");
/** How long the daemon gives its TLS reads, and a start its daemon, as their messages say it ("within 15s"). */
const START_TIMEOUT_MS = 15_000;
/** A test guard, not part of the startup contract: allow for loading the CLI and the daemon. */
const CHILD_TIMEOUT_MS = 40_000;

async function tlsHome(pipeMode = "0600"): Promise<{ home: string; cert: string; key: string; pipe: string; env: NodeJS.ProcessEnv }> {
  const home = await mkdtemp(join(tmpdir(), "rerail-tls-"));
  const cert = join(home, "cert.pem");
  const key = join(home, "key.pem");
  const pipe = join(home, "input.fifo");
  const pem = selfSignedCertificate();
  await writeFile(cert, pem.cert);
  await writeFile(key, pem.key, { mode: 0o600 });
  await run("mkfifo", ["-m", pipeMode, pipe]);
  return { home, cert, key, pipe, env: { ...process.env, RERAIL_HOME: home } };
}

type TlsHome = Awaited<ReturnType<typeof tlsHome>>;

function tlsStart(fixture: TlsHome, cert: string, key: string) {
  return run(process.execPath, [cli, "daemon", "start", "--dev", "--port", "0", "--tls-cert", cert, "--tls-key", key], { env: fixture.env, timeout: CHILD_TIMEOUT_MS });
}

/** A writer that has the pipe open and sends nothing: opened for reading and writing, which never waits for the other end. */
async function silentWriter(fixture: TlsHome): Promise<FileHandle> {
  return await open(fixture.pipe, constants.O_RDWR);
}

/** Open the writer before launch, with a temporary reader to let the writer open. */
async function readyWriter(pipe: string): Promise<FileHandle> {
  const reader = await open(pipe, constants.O_RDONLY | constants.O_NONBLOCK);
  try {
    return await open(pipe, constants.O_WRONLY | constants.O_NONBLOCK);
  } finally {
    await reader.close();
  }
}

/** With no temporary reader left, a second writer can open only once the daemon has opened its reader. */
async function waitForReader(pipe: string, signal: AbortSignal): Promise<void> {
  for (;;) {
    try {
      const witness = await open(pipe, constants.O_WRONLY | constants.O_NONBLOCK);
      await witness.close();
      return;
    } catch (error) {
      if (!(error instanceof Error && "code" in error && error.code === "ENXIO")) throw error;
    }
    await delay(20, undefined, { signal });
  }
}

function holderFile(home: string): string {
  return join(home, "locks", "daemon.json");
}

async function cleanup(fixture: TlsHome): Promise<void> {
  try {
    if (existsSync(join(fixture.home, "daemon.json"))) {
      await run(process.execPath, [cli, "daemon", "stop"], { env: fixture.env, timeout: 15_000 });
    } else if (existsSync(holderFile(fixture.home))) {
      // Only this test's daemon can take its fresh home. Before readiness, stop cannot find it in daemon.json.
      const holder: unknown = JSON.parse(readFileSync(holderFile(fixture.home), "utf8"));
      const pid = holderPid(holder);
      if (pid !== undefined) killIfRunning(pid);
    }
  } finally {
    await rm(fixture.home, { recursive: true, force: true });
  }
}

function holderPid(holder: unknown): number | undefined {
  if (typeof holder !== "object" || holder === null || !("pid" in holder)) return undefined;
  return typeof holder.pid === "number" && holder.pid > 0 ? holder.pid : undefined;
}

function killIfRunning(pid: number): void {
  try {
    process.kill(pid, "SIGKILL");
  } catch (error) {
    if (!(error instanceof Error && "code" in error && error.code === "ESRCH")) throw error;
  }
}

/** Wait for the real start command to exit. A successful start is not a refusal. */
function failedStart(started: Promise<unknown>): Promise<unknown> {
  return started.then(() => "started", (error: unknown) => error);
}

/** The stderr of a start that failed with its daemon's own refusal, which holds each of `facts`. */
function expectRefusal(failure: unknown, facts: readonly string[]): string {
  expect(failure).toMatchObject({ code: 1 });
  if (typeof failure !== "object" || failure === null || !("stderr" in failure)) throw new Error("start has no stderr");
  const stderr = String(failure.stderr);
  for (const fact of [...facts, "exited with code 1"]) expect(stderr).toContain(fact);
  return stderr;
}

const NO_WRITER = "is a pipe with no writer";
const STALLED = `did not arrive within ${START_TIMEOUT_MS / 1_000}s: its writer has not finished`;

/** A start of the home's daemon with the PEM files serves https: no earlier daemon holds the home. */
async function expectHomeFree(fixture: TlsHome): Promise<void> {
  expect((await tlsStart(fixture, fixture.cert, fixture.key)).stdout).toContain("https://");
}

/**
 * Relaunches a daemon with `cert` and `key` as a restart does (`relaunchDaemon`, which the tray's restart and the heap
 * ceiling's call with the daemon's own arguments), and gives its pid and when it began.
 */
async function relaunch(fixture: TlsHome, cert: string, key: string): Promise<string> {
  const daemonEntry = join(process.cwd(), "dist", "cli", "daemon-entry.js");
  const daemonControl = join(process.cwd(), "dist", "runtime", "daemon-control.js");
  const log = join(fixture.home, "daemon.log");
  const script = join(fixture.home, "relaunch.mjs");
  await writeFile(script, [
    `import { relaunchDaemon } from ${JSON.stringify(pathToFileURL(daemonControl).href)};`,
    "console.log(relaunchDaemon(process.argv.slice(3), process.argv[2]));",
  ].join("\n"));
  const { stdout } = await run(process.execPath, [script, log, daemonEntry, "--dev", "--port", "0", "--state-file",
    join(fixture.home, "daemon.json"), "--tls-cert", cert, "--tls-key", key], { env: fixture.env, timeout: CHILD_TIMEOUT_MS });
  expect(Number(stdout.trim())).toBeGreaterThan(0);
  return log;
}

/** The detached daemon reports the refusal in its own log. The relaunch command returns before that. */
async function expectLoggedRefusal(log: string, facts: readonly string[]): Promise<void> {
  await vi.waitFor(async () => {
    const output = await readFile(log, "utf8");
    for (const fact of facts) expect(output).toContain(fact);
  }, { timeout: CHILD_TIMEOUT_MS, interval: 50 });
}

// Once the daemon publishes its state, start a child with the daemon's environment.
const CHECK_CHILD_ENV = `
import { spawn } from "node:child_process";
import { existsSync } from "node:fs";
import { basename, join } from "node:path";
if (basename(process.argv[1] ?? "") === "daemon-entry.js") {
  const home = process.env.RERAIL_HOME;
  const launchedWithMarker = process.env.RERAIL_TLS_START_CHANNEL === "1";
  const script = \`require("node:fs").writeFileSync(process.argv[1], JSON.stringify({
    parent: process.ppid,
    launchedWithMarker: process.argv[2] === "true",
    childHasMarker: "RERAIL_TLS_START_CHANNEL" in process.env,
  }));\`;
  const timer = setInterval(() => {
    if (!existsSync(join(home, "daemon.json"))) return;
    clearInterval(timer);
    spawn(process.execPath, ["-e", script, join(home, "child-env.json"), String(launchedWithMarker)], { stdio: "ignore" });
  }, 50);
  timer.unref();
}
`;

// Record whether this daemon ran out its own TLS read timer before reporting the missing file.
const CHECK_REFUSAL_ORDER = `
import { writeFileSync } from "node:fs";
import { basename, join } from "node:path";
if (basename(process.argv[1] ?? "") === "daemon-entry.js") {
  let until;
  const send = process.send;
  if (send) process.send = function (notice, ...args) {
    if (notice?.tls === "reading") until = notice.until;
    return send.call(this, notice, ...args);
  };
  process.once("exit", () => {
    writeFileSync(join(process.env.RERAIL_HOME, "refusal-order"), until !== undefined && Date.now() >= until ? "late" : "prompt");
  });
}
`;

/** Holds the daemon's main thread for 6 s before its modules load, as a busy machine can: its start command waits as before. */
const SLOW_DAEMON_START = `
import { basename } from "node:path";
if (basename(process.argv[1] ?? "") === "daemon-entry.js") Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 6_000);
`;

/** `fixture`'s environment with `preload` imported first by every Node process it starts. */
async function withPreload(fixture: TlsHome, name: string, preload: string): Promise<TlsHome> {
  const file = join(fixture.home, name);
  await writeFile(file, preload);
  const NODE_OPTIONS = `${fixture.env.NODE_OPTIONS ?? ""} --import=${pathToFileURL(file).href}`.trim();
  return { ...fixture, env: { ...fixture.env, NODE_OPTIONS } };
}

describe.skipIf(process.platform === "win32")("TLS material delivered through a FIFO", () => {
  test.each([
    { input: "certificate", mode: "0600" },
    { input: "private key", mode: "0600" },
    // The daemon has no write permission on this pipe, so nothing it opens itself could stand in for the writer.
    { input: "certificate", mode: "0400" },
  ])("refuses the $input pipe (mode $mode) with no writer at once, by name, and frees the home", async ({ input, mode }) => {
    const place = await tlsHome(mode);
    try {
      const failure = await failedStart(tlsStart(place, input === "certificate" ? place.pipe : place.cert, input === "private key" ? place.pipe : place.key));
      expectRefusal(failure, [place.pipe, NO_WRITER]);
      await expectHomeFree(place);
    } finally {
      await cleanup(place);
    }
  }, 30_000);

  test("refuses a pipe whose writer stays silent at the daemon's deadline, by name, and frees the home", async () => {
    const place = await tlsHome();
    const writer = await silentWriter(place);
    try {
      expectRefusal(await failedStart(tlsStart(place, place.cert, place.pipe)), [place.pipe, STALLED]);
      await expectHomeFree(place);
    } finally {
      await writer.close();
      await cleanup(place);
    }
  }, 60_000);

  // The daemon's deadline starts at its first open, after the start's own: the start waits for the deadline it was told.
  test("reports the refusal of a daemon slow to reach its first open, past the start's own wait", async () => {
    const place = await withPreload(await tlsHome(), "slow-daemon.mjs", SLOW_DAEMON_START);
    const writer = await silentWriter(place);
    try {
      const stderr = expectRefusal(await failedStart(tlsStart(place, place.pipe, place.key)), [place.pipe, STALLED]);
      expect(stderr).not.toContain("leaves it running");
    } finally {
      await writer.close();
      await cleanup(place);
    }
  }, 60_000);

  test("a relaunched daemon refuses a pipe with no writer at once, by name, and frees the home", async () => {
    const place = await tlsHome();
    try {
      const log = await relaunch(place, place.pipe, place.key);
      await expectLoggedRefusal(log, [place.pipe, NO_WRITER]);
      await expectHomeFree(place);
    } finally {
      await cleanup(place);
    }
  }, 30_000);

  test("a relaunched daemon refuses a pipe whose writer stays silent at its deadline, by name, and frees the home", async () => {
    const place = await tlsHome();
    const writer = await silentWriter(place);
    try {
      const log = await relaunch(place, place.cert, place.pipe);
      await expectLoggedRefusal(log, [place.pipe, STALLED]);
      await expectHomeFree(place);
    } finally {
      await writer.close();
      await cleanup(place);
    }
  }, 60_000);

  test("reports a missing certificate before the TLS read deadline while the key pipe's writer stays silent", async () => {
    const place = await withPreload(await tlsHome(), "check-refusal-order.mjs", CHECK_REFUSAL_ORDER);
    const writer = await silentWriter(place);
    const missing = join(place.home, "missing-cert.pem");
    try {
      expectRefusal(await failedStart(tlsStart(place, missing, place.pipe)), ["ENOENT", missing]);
      expect(await readFile(join(place.home, "refusal-order"), "utf8")).toBe("prompt");
      await expectHomeFree(place);
    } finally {
      await writer.close();
      await cleanup(place);
    }
  }, 30_000);

  test("does not pass the TLS launch marker to a child of the daemon", async () => {
    const place = await withPreload(await tlsHome(), "check-child-env.mjs", CHECK_CHILD_ENV);
    try {
      await expectHomeFree(place);
      const { pid } = JSON.parse(await readFile(join(place.home, "daemon.json"), "utf8"));
      await vi.waitFor(async () => {
        const report: unknown = JSON.parse(await readFile(join(place.home, "child-env.json"), "utf8"));
        expect(report).toEqual({ parent: pid, launchedWithMarker: true, childHasMarker: false });
      }, { timeout: 5_000 });
    } finally {
      await cleanup(place);
    }
  }, 35_000);

  test("serves HTTPS when the FIFO writer starts first", async () => {
    const place = await tlsHome();
    try {
      await using writer = await readyWriter(place.pipe);
      const started = tlsStart(place, place.pipe, place.key);
      // Handle early startup failure while waiting for the kernel to report the reader.
      const waiting = new AbortController();
      try {
        await Promise.race([waitForReader(place.pipe, waiting.signal), started]);
        await writer.writeFile(await readFile(place.cert));
      } finally {
        waiting.abort();
        await writer.close();
        await started.catch(() => undefined);
      }
      expect((await started).stdout).toContain("https://");
    } finally {
      await cleanup(place);
    }
  }, 60_000);

  test("serves HTTPS when Bash supplies both PEMs through process substitution", async () => {
    const place = await tlsHome();
    try {
      const started = await run("bash", ["-c", '"$1" "$2" daemon start --dev --port 0 --tls-cert <(cat "$3") --tls-key <(cat "$4")', "bash", process.execPath, cli, place.cert, place.key], { env: place.env, timeout: 30_000 });
      expect(started.stdout).toContain("https://");
    } finally {
      await cleanup(place);
    }
  }, 35_000);
});
