/**
 * The daemon's resident-memory ceiling (`memory-ceiling.ts`): memory the engine takes outside V8's heap counts, the
 * daemon is told once to restart, and a daemon still past it after the grace, or far past it before, is stopped.
 */
import { spawn } from "node:child_process";
import { once } from "node:events";
import { createRequire } from "node:module";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { describe, expect, it } from "vitest";
import { watchResidentMemory } from "../../src/daemon/memory-ceiling.js";
import { PACKAGE_ROOT } from "../../src/engine/index.js";

const MIB = 2 ** 20;

/**
 * A process watched as the daemon is, its ceiling `below` bytes under its resident memory as it starts, whose restart
 * never comes (it is told, and prints so); once told it takes `grow` bytes more, written so they are resident.
 */
async function watchedProcess(below: number, grow: number): Promise<{ code: number | null; signal: NodeJS.Signals | null; out: string; errors: string }> {
  const tsx = pathToFileURL(createRequire(import.meta.url).resolve("tsx")).href;
  const module = pathToFileURL(join(PACKAGE_ROOT, "src", "daemon", "memory-ceiling.ts")).href;
  const script = `import { watchResidentMemory } from ${JSON.stringify(module)};
const kept = [];
watchResidentMemory({ ceilingBytes: process.memoryUsage.rss() - ${below}, graceMs: 2000, intervalMs: 10, onCeiling: () => {
  process.stdout.write("told\\n");
  if (${grow} > 0) kept.push(Buffer.alloc(${grow}, 1));
} });
setInterval(() => {}, 1000);`;
  const child = spawn(process.execPath, ["--import", tsx, "--input-type=module", "-e", script], { stdio: ["ignore", "pipe", "pipe"] });
  let out = "";
  let errors = "";
  child.stdout.setEncoding("utf8").on("data", (chunk: string) => { out += chunk; });
  child.stderr.setEncoding("utf8").on("data", (chunk: string) => { errors += chunk; });
  const [code, signal] = (await once(child, "close")) as [number | null, NodeJS.Signals | null];
  return { code, signal, out, errors };
}

describe("the daemon's memory ceiling", () => {
  it("tells the daemon once that its resident memory passed the ceiling", async () => {
    const { promise: told, resolve } = Promise.withResolvers<number>();
    let calls = 0;
    // Under this process's resident memory, far under the runaway mark past it; a grace far past the test, so the watch
    // never stops this process.
    const stop = watchResidentMemory({ ceilingBytes: Math.floor(process.memoryUsage.rss() * 0.9), graceMs: 600_000, intervalMs: 10, onCeiling: rss => { calls += 1; resolve(rss); } });
    try {
      expect(await told).toBeGreaterThan(0);
      expect(calls).toBe(1);
    } finally {
      stop();
    }
  });

  // Windows reports no signal for a process that ended itself with `process.kill`.
  it.skipIf(process.platform === "win32")("stops a process whose restart does not bring it under the ceiling within the grace", { timeout: 30_000 }, async () => {
    const ended = await watchedProcess(MIB, 0);
    expect({ code: ended.code, signal: ended.signal }).toEqual({ code: null, signal: "SIGKILL" });
    expect(ended.out).toBe("told\n");
    expect(ended.errors).toMatch(/rerail daemon: resident memory at \d+ MiB stayed past its \d+ MiB ceiling before a restart could close it; stopped/u);
  });

  it.skipIf(process.platform === "win32")("stops a process that grows far past the ceiling without waiting for the restart", { timeout: 30_000 }, async () => {
    // Past the runaway mark of a ceiling just under the process as it starts: 256 MiB over it, at the least.
    const ended = await watchedProcess(MIB, 512 * MIB);
    expect({ code: ended.code, signal: ended.signal }).toEqual({ code: null, signal: "SIGKILL" });
    expect(ended.errors).toMatch(/rerail daemon: resident memory at \d+ MiB grew far past its \d+ MiB ceiling before a restart could close it; stopped/u);
  });
});
