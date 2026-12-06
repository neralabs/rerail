import { execFile, spawn } from "node:child_process";
import { once } from "node:events";
import { constants, existsSync, readFileSync } from "node:fs";
import { mkdtemp, open, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { promisify } from "node:util";
import { describe, expect, test, vi } from "vitest";
import { selfSignedCertificate } from "../../test/support/self-signed-certificate.js";

const run = promisify(execFile);
const cli = join(process.cwd(), "dist", "cli", "cli.js");

async function tlsHome(): Promise<{ home: string; cert: string; key: string; pipe: string; env: NodeJS.ProcessEnv }> {
  const home = await mkdtemp(join(tmpdir(), "rerail-tls-"));
  const cert = join(home, "cert.pem");
  const key = join(home, "key.pem");
  const pipe = join(home, "input.fifo");
  const pem = selfSignedCertificate();
  await writeFile(cert, pem.cert);
  await writeFile(key, pem.key, { mode: 0o600 });
  await run("mkfifo", ["-m", "0600", pipe]);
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

describe.skipIf(process.platform === "win32")("TLS material delivered through a FIFO", () => {
  test.each(["certificate", "private key"])("names the %s pipe, ends its child at startup timeout, and lets the next start proceed", async input => {
    const place = await tlsHome();
    try {
      const result = await tlsStart(place, input === "certificate" ? place.pipe : place.cert, input === "private key" ? place.pipe : place.key)
        .catch((error: unknown) => error);
      expect(result).toMatchObject({ code: 1, stderr: expect.stringContaining(place.pipe) });
      // The start reports an exit only once the OS says its child ended; a child left in its FIFO open never does.
      expect(result).toMatchObject({ stderr: expect.stringContaining("Rerail daemon exited with code 1 before it was ready") });
      expect(existsSync(holderFile(place.home))).toBe(false);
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
      // A nonblocking writer can open this FIFO only after a reader is waiting on the other end.
      const writer = await vi.waitFor(() => open(place.pipe, constants.O_WRONLY | constants.O_NONBLOCK), { timeout: 10_000 });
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
      const writer = await vi.waitFor(() => open(place.pipe, constants.O_WRONLY | constants.O_NONBLOCK), { timeout: 10_000 });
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
