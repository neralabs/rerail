import { execFile } from "node:child_process";
import { constants, existsSync, readFileSync } from "node:fs";
import { mkdtemp, open, readFile, rm, writeFile, type FileHandle } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { promisify } from "node:util";
import { describe, expect, test } from "vitest";
import { START_TIMEOUT_MS, TLS_READ_TIMEOUT_MS } from "../../src/runtime/index.js";
import { selfSignedCertificate } from "../../test/support/self-signed-certificate.js";

const run = promisify(execFile);
const cli = join(process.cwd(), "dist", "cli", "cli.js");
const daemonEntry = join(process.cwd(), "dist", "cli", "daemon-entry.js");
const CHILD_TIMEOUT_MS = 30_000;

async function tlsHome() {
  const home = await mkdtemp(join(tmpdir(), "rerail-tls-"));
  const cert = join(home, "cert.pem");
  const key = join(home, "key.pem");
  const pipe = join(home, "input.fifo");
  try {
    const pem = selfSignedCertificate();
    await writeFile(cert, pem.cert);
    await writeFile(key, pem.key, { mode: 0o600 });
    await run("mkfifo", ["-m", "0600", pipe], { timeout: 2_000 });
    return { home, cert, key, pipe, env: { ...process.env, RERAIL_HOME: home } };
  } catch (error) {
    await rm(home, { recursive: true, force: true });
    throw error;
  }
}

type TlsHome = Awaited<ReturnType<typeof tlsHome>>;

function tlsStart(place: TlsHome, cert: string, key: string) {
  return run(process.execPath, [cli, "daemon", "start", "--dev", "--port", "0", "--tls-cert", cert, "--tls-key", key],
    { env: place.env, timeout: CHILD_TIMEOUT_MS });
}

/** Open the writer before launch, with a temporary reader to let the writer open. */
async function readyWriter(pipe: string): Promise<FileHandle> {
  await using reader = await open(pipe, constants.O_RDONLY | constants.O_NONBLOCK);
  return await open(pipe, constants.O_WRONLY | constants.O_NONBLOCK);
}

/** With no temporary reader left, another writer can open only once the daemon has opened its reader. */
async function waitForReader(pipe: string, signal: AbortSignal): Promise<void> {
  for (;;) {
    try {
      await using witness = await open(pipe, constants.O_WRONLY | constants.O_NONBLOCK);
      return;
    } catch (error) {
      if (!(error instanceof Error && "code" in error && error.code === "ENXIO")) throw error;
    }
    await delay(20, undefined, { signal });
  }
}

async function cleanup(place: TlsHome): Promise<void> {
  const holderFile = join(place.home, "locks", "daemon.json");
  try {
    if (existsSync(join(place.home, "daemon.json"))) {
      await run(process.execPath, [cli, "daemon", "stop"], { env: place.env, timeout: 15_000 });
    } else if (existsSync(holderFile)) {
      // Stop cannot find a daemon that never published its state. Only this test's daemon can hold this home.
      const holder: unknown = JSON.parse(readFileSync(holderFile, "utf8"));
      const pid = holderPid(holder);
      if (pid !== undefined) killIfRunning(pid);
    }
  } finally {
    await rm(place.home, { recursive: true, force: true });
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

/** The start ends with the daemon's refusal before its own wait would have said "may still be starting". */
async function expectPromptRefusal(started: () => ReturnType<typeof tlsStart>, message: string): Promise<void> {
  const began = performance.now();
  await expect(started()).rejects.toMatchObject({ code: 1, stderr: expect.stringContaining(message) });
  expect(performance.now() - began).toBeLessThan(START_TIMEOUT_MS);
}

async function expectHomeFree(place: TlsHome): Promise<void> {
  expect((await tlsStart(place, place.cert, place.key)).stdout).toContain("https://");
}

/** Run the same detached launch a daemon uses for its own restart. */
async function relaunch(place: TlsHome): Promise<string> {
  const log = join(place.home, "daemon.log");
  const { stdout } = await run(process.execPath, [join(import.meta.dirname, "..", "support", "tls-relaunch.mjs"), log, daemonEntry,
    "--dev", "--port", "0", "--state-file", join(place.home, "daemon.json"), "--tls-cert", place.pipe, "--tls-key", place.key],
    { env: place.env, timeout: CHILD_TIMEOUT_MS });
  const { code, signal } = JSON.parse(stdout);
  expect(code ?? signal).not.toBeNull();
  expect(code).not.toBe(0);
  return await readFile(log, "utf8");
}

describe.skipIf(process.platform === "win32")("TLS material delivered through a FIFO", () => {
  // The key also passes the owner-only permission check before the reads; the certificate does not.
  test.each(["certificate", "private key"])("refuses the %s pipe with no writer, by name, and frees the home", async input => {
    const place = await tlsHome();
    try {
      const cert = input === "certificate" ? place.pipe : place.cert;
      const key = input === "private key" ? place.pipe : place.key;
      await expectPromptRefusal(() => tlsStart(place, cert, key), `The TLS ${input} ${place.pipe} is a pipe with no writer`);
      await expectHomeFree(place);
    } finally {
      await cleanup(place);
    }
  }, 40_000);

  test("reports the daemon's refusal when a TLS writer stays silent and frees the home", async () => {
    const place = await tlsHome();
    try {
      await using writer = await readyWriter(place.pipe);
      await expectPromptRefusal(() => tlsStart(place, place.cert, place.pipe),
        `The TLS private key ${place.pipe} did not arrive within ${TLS_READ_TIMEOUT_MS / 1_000}s: its writer has not finished`);
      await expectHomeFree(place);
    } finally {
      await cleanup(place);
    }
  }, 40_000);

  test("a relaunched daemon refuses a pipe with no writer, by name, and frees the home", async () => {
    const place = await tlsHome();
    try {
      expect(await relaunch(place)).toContain(`The TLS certificate ${place.pipe} is a pipe with no writer`);
      await expectHomeFree(place);
    } finally {
      await cleanup(place);
    }
  }, 40_000);

  test("starts HTTPS when the FIFO writer starts first", async () => {
    const place = await tlsHome();
    try {
      await using writer = await readyWriter(place.pipe);
      const started = tlsStart(place, place.pipe, place.key);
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
  }, 40_000);

  test.skipIf(process.platform !== "linux")("starts HTTPS on Linux when Bash supplies both PEMs through process substitution", async () => {
    const place = await tlsHome();
    try {
      const started = await run("bash", ["-c", '"$1" "$2" daemon start --dev --port 0 --tls-cert <(cat "$3") --tls-key <(cat "$4")',
        "bash", process.execPath, cli, place.cert, place.key], { env: place.env, timeout: CHILD_TIMEOUT_MS });
      expect(started.stdout).toContain("https://");
    } finally {
      await cleanup(place);
    }
  }, 35_000);
});
