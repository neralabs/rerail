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
      // Only this test's daemon can take its fresh home. On red, stop cannot find it because it never wrote daemon.json.
      const record: unknown = JSON.parse(readFileSync(holderFile(fixture.home), "utf8"));
      if (typeof record === "object" && record !== null && "pid" in record && typeof record.pid === "number" && record.pid > 0) {
        process.kill(record.pid, "SIGKILL");
      }
    }
  } finally {
    await rm(fixture.home, { recursive: true, force: true });
  }
}

/** A start expected to fail: what it printed, and how long it took. */
async function failedStart(started: Promise<unknown>): Promise<{ failure: unknown; ms: number }> {
  const begun = performance.now();
  const failure = await started.then(() => "started", (error: unknown) => error);
  return { failure, ms: performance.now() - begun };
}

/** Whether `pid` names a process, which the start that ended its daemon has already reaped. */
function running(pid: number): boolean {
  try {
    process.kill(pid, 0);
    return true;
  } catch (error) {
    return (error as NodeJS.ErrnoException).code === "EPERM";
  }
}

/** The daemon a failed start names as the one it ended, which must be gone. */
function endedDaemon(failure: unknown): number {
  const pid = Number(/\(pid (\d+)\) was still waiting for a writer/u.exec(String((failure as { stderr?: unknown }).stderr))?.[1]);
  expect(pid).toBeGreaterThan(0);
  expect(running(pid)).toBe(false);
  return pid;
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

// In the daemon only: the first stat of the path RERAIL_TEST_MOVED finds a file, then the FIFO RERAIL_TEST_FIFO is moved
// over that path, as a link repointed while the daemon starts would leave it.
const MOVE_AFTER_CHECK = `
import { renameSync } from "node:fs";
import fs from "node:fs/promises";
import { syncBuiltinESMExports } from "node:module";
import { basename } from "node:path";
if (basename(process.argv[1] ?? "") === "daemon-entry.js") {
  const stat = fs.stat;
  let moved = false;
  fs.stat = async (path, ...rest) => {
    const info = await stat(path, ...rest);
    if (!moved && path === process.env.RERAIL_TEST_MOVED) {
      moved = true;
      renameSync(process.env.RERAIL_TEST_FIFO, path);
    }
    return info;
  };
  syncBuiltinESMExports();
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

  // No writer ever opens the FIFO: a daemon that opened it as the file it checked would wait beyond its start.
  test("names a certificate that became a FIFO after the daemon checked it and lets the next start proceed", async () => {
    const place = await tlsHome();
    try {
      const moved = join(place.home, "moved-cert.pem");
      await writeFile(moved, await readFile(place.cert));
      const preload = join(place.home, "move-after-check.mjs");
      await writeFile(preload, MOVE_AFTER_CHECK);
      const NODE_OPTIONS = `${place.env.NODE_OPTIONS ?? ""} --import=${pathToFileURL(preload).href}`.trim();
      const env = { ...place.env, NODE_OPTIONS, RERAIL_TEST_MOVED: moved, RERAIL_TEST_FIFO: place.pipe };
      const { failure } = await failedStart(tlsStart({ ...place, env }, moved, place.key));
      expect(failure).toMatchObject({ code: 1, stderr: expect.stringContaining(moved) });
      expect(failure).toMatchObject({ stderr: expect.stringContaining("named pipe") });
      expect((await tlsStart(place, place.cert, place.key)).stdout).toContain("https://");
    } finally {
      await cleanup(place);
    }
  }, 45_000);

  test.each([
    { input: "certificate", mode: "0600" },
    { input: "private key", mode: "0600" },
    // The daemon has no write permission on this pipe, so nothing it opens itself could stand in for the writer.
    { input: "certificate", mode: "0400" },
  ])("names the $input pipe (mode $mode), ends its daemon at the start's deadline, and lets the next start proceed", async ({ input, mode }) => {
    const place = await tlsHome(mode);
    try {
      const { failure, ms } = await failedStart(tlsStart(place, input === "certificate" ? place.pipe : place.cert, input === "private key" ? place.pipe : place.key));
      expect(failure).toMatchObject({ code: 1, stderr: expect.stringContaining(`was still waiting for a writer to open ${place.pipe} after 15s, so this start ended it`) });
      // Never before the start's own deadline, which began after the command did. When the start ends its daemon is
      // checked against a clock the case moves, in test/runtime/daemon-control.test.ts: a whole command's time is not.
      expect(ms).toBeGreaterThanOrEqual(START_TIMEOUT_MS);
      endedDaemon(failure);
      expect((await tlsStart(place, place.cert, place.key)).stdout).toContain("https://");
    } finally {
      await cleanup(place);
    }
  }, 45_000);

  // The certificate's read fails at once while the key's FIFO open still waits: the daemon cannot end itself then.
  test("ends the daemon whose certificate cannot be read while its key pipe waits for a writer, with both reasons", async () => {
    const place = await tlsHome();
    const missing = join(place.home, "missing-cert.pem");
    try {
      const { failure } = await failedStart(tlsStart(place, missing, place.pipe));
      expect(failure).toMatchObject({ code: 1, stderr: expect.stringContaining(`was still waiting for a writer to open ${place.pipe} after 15s`) });
      expect(failure).toMatchObject({ stderr: expect.stringContaining(`ENOENT: no such file or directory, open '${missing}'`) });
      endedDaemon(failure);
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
