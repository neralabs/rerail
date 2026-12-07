import { execFile, spawn } from "node:child_process";
import { once } from "node:events";
import { constants, existsSync, readFileSync } from "node:fs";
import { mkdtemp, open, readFile, rm, writeFile, type FileHandle } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { performance } from "node:perf_hooks";
import { setTimeout as delay } from "node:timers/promises";
import { pathToFileURL } from "node:url";
import { promisify } from "node:util";
import { describe, expect, test, vi } from "vitest";
import { selfSignedCertificate } from "../../test/support/self-signed-certificate.js";

const run = promisify(execFile);
const cli = join(process.cwd(), "dist", "cli", "cli.js");
/** How long a start waits for its daemon, as its error says it ("after 15s"). */
const START_TIMEOUT_MS = 15_000;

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

function tlsStart(fixture: Awaited<ReturnType<typeof tlsHome>>, cert: string, key: string) {
  return run(process.execPath, [cli, "daemon", "start", "--dev", "--port", "0", "--tls-cert", cert, "--tls-key", key], { env: fixture.env, timeout: 30_000 });
}

function holderFile(home: string): string {
  return join(home, "locks", "daemon.json");
}

async function cleanup(fixture: Awaited<ReturnType<typeof tlsHome>>): Promise<void> {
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
  if (!running(pid)) return;
  try {
    process.kill(pid, "SIGKILL");
  } catch (error) {
    if (!(error instanceof Error && "code" in error && error.code === "ESRCH")) throw error;
  }
}

/** A start expected to fail: what it printed, and how long it took. */
async function failedStart(started: Promise<unknown>): Promise<{ failure: unknown; ms: number }> {
  const begun = performance.now();
  const failure = await started.then(() => "started", (error: unknown) => error);
  return { failure, ms: performance.now() - begun };
}

/** Whether `pid` still names a process. */
function running(pid: number): boolean {
  try {
    process.kill(pid, 0);
    return true;
  } catch (error) {
    return error instanceof Error && "code" in error && error.code === "EPERM";
  }
}

function expectPipeFailure(failure: unknown, pipe: string): string {
  expect(failure).toMatchObject({ code: 1 });
  if (typeof failure !== "object" || failure === null || !("stderr" in failure)) throw new Error("start has no stderr");
  const stderr = String(failure.stderr);
  for (const fact of [pipe, "writer", "15s", "exited"]) expect(stderr).toContain(fact);
  const pid = Number(/\bpid (\d+)\b/u.exec(stderr)?.[1]);
  expect(pid).toBeGreaterThan(0);
  expect(running(pid)).toBe(false);
  return stderr;
}

/** Opens `pipe` for writing once the daemon waits on it, trying for as long as the start runs and no longer. */
async function writerOnceWaiting(started: Promise<unknown>, pipe: string): Promise<FileHandle> {
  let ended = false;
  void started.then(() => { ended = true; }, () => { ended = true; });
  for (;;) {
    // A nonblocking writer can open this FIFO only after a reader is waiting on the other end.
    const writer = await open(pipe, constants.O_WRONLY | constants.O_NONBLOCK).catch(() => undefined);
    if (writer !== undefined) return writer;
    if (ended) throw new Error(`the start ended before its daemon waited on ${pipe}`);
    await delay(50);
  }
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

describe.skipIf(process.platform === "win32")("TLS material delivered through a FIFO", () => {
  test("a relaunched daemon with no certificate writer names the pipe and frees the home", async () => {
    const place = await tlsHome();
    const daemonEntry = join(process.cwd(), "dist", "cli", "daemon-entry.js");
    const daemonControl = join(process.cwd(), "dist", "runtime", "daemon-control.js");
    const log = join(place.home, "daemon.log");
    try {
      const script = join(place.home, "relaunch.mjs");
      await writeFile(script, [
        `import { relaunchDaemon } from ${JSON.stringify(pathToFileURL(daemonControl).href)};`,
        "console.log(relaunchDaemon(process.argv.slice(3), process.argv[2]));",
      ].join("\n"));
      const { stdout } = await run(process.execPath, [script, log, daemonEntry, "--dev", "--port", "0", "--state-file",
        join(place.home, "daemon.json"), "--tls-cert", place.pipe, "--tls-key", place.key], { env: place.env, timeout: 10_000 });
      const pid = Number(stdout.trim());
      expect(pid).toBeGreaterThan(0);
      await vi.waitFor(() => expect(existsSync(holderFile(place.home))).toBe(true), { timeout: 5_000 });
      await vi.waitFor(async () => {
        const output = await readFile(log, "utf8");
        for (const fact of [place.pipe, "15s", "writer"]) expect(output).toContain(fact);
      }, { timeout: 22_000, interval: 100 });
      // A retry proves the replacement no longer holds the home, even on a host that does not reap orphans promptly.
      expect((await tlsStart(place, place.cert, place.key)).stdout).toContain("https://");
      expect(JSON.parse(await readFile(join(place.home, "daemon.json"), "utf8"))).not.toMatchObject({ pid });
    } finally {
      await cleanup(place);
    }
  }, 65_000);

  test("does not pass the TLS launch marker to a child of the daemon", async () => {
    const place = await tlsHome();
    try {
      const preload = join(place.home, "check-child-env.mjs");
      await writeFile(preload, CHECK_CHILD_ENV);
      const NODE_OPTIONS = `${place.env.NODE_OPTIONS ?? ""} --import=${pathToFileURL(preload).href}`.trim();
      const env = { ...place.env, NODE_OPTIONS };
      expect((await tlsStart({ ...place, env }, place.cert, place.key)).stdout).toContain("https://");
      const { pid } = JSON.parse(await readFile(join(place.home, "daemon.json"), "utf8"));
      await vi.waitFor(async () => {
        const report: unknown = JSON.parse(await readFile(join(place.home, "child-env.json"), "utf8"));
        expect(report).toEqual({ parent: pid, launchedWithMarker: true, childHasMarker: false });
      }, { timeout: 5_000 });
    } finally {
      await cleanup(place);
    }
  }, 35_000);

  test.each([
    { input: "certificate", mode: "0600" },
    { input: "private key", mode: "0600" },
    // The daemon has no write permission on this pipe, so nothing it opens itself could stand in for the writer.
    { input: "certificate", mode: "0400" },
  ])("names the $input pipe (mode $mode), exits at the daemon's deadline, and lets the next start proceed", async ({ input, mode }) => {
    const place = await tlsHome(mode);
    try {
      const { failure, ms } = await failedStart(tlsStart(place, input === "certificate" ? place.pipe : place.cert, input === "private key" ? place.pipe : place.key));
      expectPipeFailure(failure, place.pipe);
      // The daemon's open deadline begins after this command starts.
      expect(ms).toBeGreaterThanOrEqual(START_TIMEOUT_MS);
      expect((await tlsStart(place, place.cert, place.key)).stdout).toContain("https://");
    } finally {
      await cleanup(place);
    }
  }, 45_000);

  test("reports a missing certificate even when the key open is waiting for a writer", async () => {
    const place = await tlsHome();
    const missing = join(place.home, "missing-cert.pem");
    try {
      const { failure } = await failedStart(tlsStart(place, missing, place.pipe));
      const stderr = expectPipeFailure(failure, place.pipe);
      expect(stderr).toContain("ENOENT");
      expect(stderr).toContain(missing);
      expect((await tlsStart(place, place.cert, place.key)).stdout).toContain("https://");
    } finally {
      await cleanup(place);
    }
  }, 45_000);

  test("serves HTTPS when the FIFO writer starts first", async () => {
    const place = await tlsHome();
    const writer = spawn("sh", ["-c", 'printf ready; exec cat "$1" > "$2"', "sh", place.cert, place.pipe], { stdio: ["ignore", "pipe", "ignore"] });
    const closed = once(writer, "close");
    try {
      await once(writer.stdout, "data");
      expect((await tlsStart(place, place.pipe, place.key)).stdout).toContain("https://");
      expect(await closed).toEqual([0, null]);
    } finally {
      writer.kill();
      await closed;
      await cleanup(place);
    }
  }, 35_000);

  test("serves HTTPS when the FIFO writer opens after the daemon is waiting for it", async () => {
    const place = await tlsHome();
    const started = tlsStart(place, place.pipe, place.key);
    // Observe rejection even if the writer never opens.
    void started.catch(() => undefined);
    try {
      const writer = await writerOnceWaiting(started, place.pipe);
      try {
        await writer.writeFile(await readFile(place.cert));
      } finally {
        await writer.close();
      }
      expect((await started).stdout).toContain("https://");
    } finally {
      await started.catch(() => undefined);
      await cleanup(place);
    }
  }, 35_000);

  test("leaves the daemon running when its FIFO is open but the writer is still delivering TLS material", async () => {
    const place = await tlsHome();
    const started = tlsStart(place, place.pipe, place.key);
    void started.catch(() => undefined);
    try {
      const writer = await writerOnceWaiting(started, place.pipe);
      try {
        await expect(started).rejects.toMatchObject({ code: 1, stderr: expect.stringContaining("this start leaves it running") });
        expect(existsSync(holderFile(place.home))).toBe(true);
        await writer.writeFile(await readFile(place.cert));
      } finally {
        await writer.close();
      }
      const retried = await tlsStart(place, place.cert, place.key);
      expect(retried.stdout).toContain("already running");
      expect(retried.stdout).toContain("https://");
    } finally {
      await started.catch(() => undefined);
      await cleanup(place);
    }
  }, 45_000);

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
