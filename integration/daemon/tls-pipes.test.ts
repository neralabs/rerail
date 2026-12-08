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
/**
 * How much of its read deadline a daemon that refuses on open has left when it exits: one that waits out the deadline
 * has none left. Both times are the daemon's, so only a daemon held for half its budget before it exits could fail a
 * prompt refusal; a slow test worker or launcher cannot.
 */
const PROMPT_REFUSAL_MARGIN_MS = START_TIMEOUT_MS / 2;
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
function expectRefusal(failure: unknown, facts: readonly (string | RegExp)[]): void {
  expect(failure).toMatchObject({ code: 1 });
  if (typeof failure !== "object" || failure === null || !("stderr" in failure)) throw new Error("start has no stderr");
  expectLoggedRefusal(String(failure.stderr), facts);
}

const NO_WRITER = /\b(?:no\s+|without\s+(?:a\s+)?)writer\b/iu;
/** The read budget a deadline refusal states, in seconds ("15s", "15 seconds"). */
const READ_BUDGET = new RegExp(`\\b${START_TIMEOUT_MS / 1_000}\\s*s(?:ec(?:ond)?s?)?\\b`, "iu");
const STALLED = [
  /\bwriter\b/iu,
  /\b(?:silent|stall\w*|unfinished|(?:not|never) (?:finish\w*|clos\w*|complet\w*))\b/iu,
  READ_BUDGET,
];

/** A start of the home's daemon with the PEM files serves https: no earlier daemon holds the home. */
async function expectHomeFree(fixture: TlsHome): Promise<void> {
  expect((await tlsStart(fixture, fixture.cert, fixture.key)).stdout).toContain("https://");
}

/** Use the restart's launcher and wait for its real child to exit, without taking over startup or polling a PID. */
async function relaunch(fixture: TlsHome, cert: string, key: string): Promise<string> {
  const daemonEntry = join(process.cwd(), "dist", "cli", "daemon-entry.js");
  const daemonControl = join(process.cwd(), "dist", "runtime", "daemon-control.js");
  const log = join(fixture.home, "daemon.log");
  const script = join(fixture.home, "relaunch.mjs");
  await writeFile(script, `
import { once } from "node:events";
import { spawn } from "node:child_process";
import { machineWithoutEngine, relaunchDaemon } from ${JSON.stringify(pathToFileURL(daemonControl).href)};
let child;
relaunchDaemon(process.argv.slice(3), process.argv[2], {
  ...machineWithoutEngine(),
  spawn(...args) { child = spawn(...args); return child; },
});
child.ref();
const [code] = await once(child, "exit");
console.log(code);
`);
  const { stdout } = await run(process.execPath, [script, log, daemonEntry, "--dev", "--port", "0", "--state-file",
    join(fixture.home, "daemon.json"), "--tls-cert", cert, "--tls-key", key], { env: fixture.env, timeout: CHILD_TIMEOUT_MS });
  expect(Number(stdout.trim())).toBe(1);
  return await readFile(log, "utf8");
}

function expectLoggedRefusal(log: string, facts: readonly (string | RegExp)[]): void {
  for (const fact of facts) {
    if (typeof fact === "string") expect(log).toContain(fact);
    else expect(log).toMatch(fact);
  }
}

// Once the daemon publishes its state, start a child with the daemon's environment.
const CHECK_CHILD_ENV = `
import { spawn } from "node:child_process";
import { existsSync } from "node:fs";
import { basename, join } from "node:path";
if (basename(process.argv[1] ?? "") === "daemon-entry.js") {
  const home = process.env.RERAIL_HOME;
  const script = \`require("node:fs").writeFileSync(process.argv[1], JSON.stringify({
    parent: process.ppid,
    childHasMarker: "RERAIL_TLS_START_CHANNEL" in process.env,
  }));\`;
  const timer = setInterval(() => {
    if (!existsSync(join(home, "daemon.json"))) return;
    clearInterval(timer);
    spawn(process.execPath, ["-e", script, join(home, "child-env.json")], { stdio: "ignore" });
  }, 50);
  timer.unref();
}
`;

// Record, as this daemon exits, the read deadline it announced to a start, if any, its own start and its exit, by its clock.
const RECORD_REFUSAL_TIME = `
import { writeFileSync } from "node:fs";
import { basename, join } from "node:path";
if (basename(process.argv[1] ?? "") === "daemon-entry.js") {
  let until = null;
  const send = process.send;
  if (send) process.send = function (notice, ...args) {
    if (until === null && typeof notice?.until === "number") until = notice.until;
    return send.call(this, notice, ...args);
  };
  process.once("exit", () => {
    const times = { until, startedAt: performance.timeOrigin, exitedAt: Date.now() };
    writeFileSync(join(process.env.RERAIL_HOME, "refusal-time.json"), JSON.stringify(times));
  });
}
`;

/** `fixture`, with its daemons recording when they exit against the read deadline they announced. */
async function timeRefusal(fixture: TlsHome): Promise<TlsHome> {
  return await withPreload(fixture, "record-refusal-time.mjs", RECORD_REFUSAL_TIME);
}

/**
 * The daemon exited with at least the stated margin of its read deadline still to run: the deadline it announced to its
 * start, or, where no start listens (a relaunch), the read budget counted from the daemon's own process start.
 */
async function expectPromptRefusal(place: TlsHome): Promise<void> {
  const times: { until: number | null; startedAt: number; exitedAt: number } = JSON.parse(await readFile(join(place.home, "refusal-time.json"), "utf8"));
  const deadline = times.until ?? times.startedAt + START_TIMEOUT_MS;
  expect(deadline - times.exitedAt).toBeGreaterThanOrEqual(PROMPT_REFUSAL_MARGIN_MS);
}

// Hold the daemon's open of one TLS input, named in any form fs accepts (a string, a Buffer, a file URL, relative or not).
function fifoOpenPreload(target: string, hook: string): string {
  return `
import fs from "node:fs";
import promises from "node:fs/promises";
import { syncBuiltinESMExports } from "node:module";
import { basename, resolve } from "node:path";
import { fileURLToPath } from "node:url";
if (basename(process.argv[1] ?? "") === "daemon-entry.js") {
  ${hook}
  const named = file => {
    const path = file instanceof URL ? fileURLToPath(file) : Buffer.isBuffer(file) ? file.toString() : file;
    return typeof path === "string" && resolve(path) === ${JSON.stringify(target)};
  };
  for (const [api, name] of [[fs, "open"], [promises, "open"], [fs, "openSync"]]) {
    const open = api[name];
    api[name] = function (file, flags, ...args) {
      const input = named(file) ? onOpen(file, flags) : [file, flags];
      return open.call(this, ...input, ...args);
    };
  }
  syncBuiltinESMExports();
}
`;
}

// Route the certificate request into a real FIFO with no writer, so the open cannot return.
function blockingCertificateOpen(place: TlsHome): string {
  const pipe = JSON.stringify(place.pipe);
  // An open called with its callback in place of flags keeps that callback.
  return fifoOpenPreload(place.cert, `const onOpen = (file, flags) => typeof flags === "function" ? [${pipe}, "r", flags] : [${pipe}, "r"];`);
}

// Advance the launcher's clock across its ordinary deadline only after the child announces its TLS read window.
const CROSS_START_DEADLINE = `
import childProcess from "node:child_process";
import { writeFileSync } from "node:fs";
import { syncBuiltinESMExports } from "node:module";
import { basename, join } from "node:path";
if (basename(process.argv[1] ?? "") === "cli.js") {
  const spawn = childProcess.spawn;
  childProcess.spawn = function (program, args, options) {
    if (!Array.isArray(args) || !args.some(arg => basename(arg) === "daemon-entry.js")) return spawn.apply(this, arguments);
    const now = Date.now;
    const begun = now() - ${START_TIMEOUT_MS} - 1;
    Date.now = () => begun;
    const child = spawn.call(this, program, args, options);
    let announced = false;
    child.on("message", notice => {
      if (notice?.tls !== "reading") return;
      announced = true;
      queueMicrotask(() => { Date.now = now; });
    });
    child.once("exit", () => { Date.now = now; });
    process.once("exit", () => {
      writeFileSync(join(process.env.RERAIL_HOME, "launch-result"), JSON.stringify({ announced, code: child.exitCode }));
    });
    return child;
  };
  syncBuiltinESMExports();
}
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
      const timed = await timeRefusal(place);
      const failure = await failedStart(tlsStart(timed, input === "certificate" ? place.pipe : place.cert, input === "private key" ? place.pipe : place.key));
      expectRefusal(failure, [place.pipe, NO_WRITER]);
      await expectPromptRefusal(timed);
      await expectHomeFree(place);
    } finally {
      await cleanup(place);
    }
  }, 30_000);

  test("ends the daemon itself and frees the home when a certificate open never returns", async () => {
    const place = await tlsHome();
    try {
      const blocked = await withPreload(place, "blocked-open.mjs", blockingCertificateOpen(place));
      const entry = join(process.cwd(), "dist", "cli", "daemon-entry.js");
      const args = [entry, "--dev", "--port", "0", "--state-file", join(place.home, "daemon.json"), "--tls-cert", place.cert, "--tls-key", place.key];
      const child = run(process.execPath, args, { env: blocked.env, timeout: CHILD_TIMEOUT_MS, killSignal: "SIGKILL" });
      const failure = await failedStart(child);
      // The request stays held, so only the daemon's own deadline can end it: it names the file and exits unkilled.
      expect(failure).toMatchObject({ killed: false, stderr: expect.stringContaining(place.cert) });
      expect(failure).toMatchObject({ stderr: expect.stringMatching(READ_BUDGET) });
      await expectHomeFree(place);
    } finally {
      await cleanup(place);
    }
  }, 55_000);

  test("refuses a pipe whose writer stays silent at the daemon's deadline, by name, and frees the home", async () => {
    const place = await tlsHome();
    const writer = await silentWriter(place);
    try {
      expectRefusal(await failedStart(tlsStart(place, place.cert, place.pipe)), [place.pipe, ...STALLED]);
      await expectHomeFree(place);
    } finally {
      await writer.close();
      await cleanup(place);
    }
  }, 60_000);

  test("reports the child's refusal after the start's ordinary deadline", async () => {
    const place = await tlsHome();
    const writer = await silentWriter(place);
    try {
      const observed = await withPreload(place, "cross-start-deadline.mjs", CROSS_START_DEADLINE);
      expectRefusal(await failedStart(tlsStart(observed, place.pipe, place.key)), [place.pipe, ...STALLED]);
      expect(JSON.parse(await readFile(join(place.home, "launch-result"), "utf8"))).toEqual({ announced: true, code: 1 });
    } finally {
      await writer.close();
      await cleanup(place);
    }
  }, 60_000);

  test("a relaunched daemon refuses a pipe with no writer at once, by name, and frees the home", async () => {
    const place = await tlsHome();
    try {
      const timed = await timeRefusal(place);
      const log = await relaunch(timed, place.pipe, place.key);
      expectLoggedRefusal(log, [place.pipe, NO_WRITER]);
      await expectPromptRefusal(timed);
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
      expectLoggedRefusal(log, [place.pipe, ...STALLED]);
      await expectHomeFree(place);
    } finally {
      await writer.close();
      await cleanup(place);
    }
  }, 60_000);

  test("reports a missing certificate before the TLS read deadline while the key pipe's writer stays silent", async () => {
    const place = await timeRefusal(await tlsHome());
    const writer = await silentWriter(place);
    const missing = join(place.home, "missing-cert.pem");
    try {
      expectRefusal(await failedStart(tlsStart(place, missing, place.pipe)), ["ENOENT", missing]);
      await expectPromptRefusal(place);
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
        expect(report).toMatchObject({ parent: pid, childHasMarker: false });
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

  test.skipIf(process.platform !== "linux")("serves HTTPS on Linux when Bash supplies both PEMs through process substitution", async () => {
    const place = await tlsHome();
    try {
      const started = await run("bash", ["-c", '"$1" "$2" daemon start --dev --port 0 --tls-cert <(cat "$3") --tls-key <(cat "$4")', "bash", process.execPath, cli, place.cert, place.key], { env: place.env, timeout: 30_000 });
      expect(started.stdout).toContain("https://");
    } finally {
      await cleanup(place);
    }
  }, 35_000);
});
