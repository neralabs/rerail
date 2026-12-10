import { spawn } from "node:child_process";
import { createInterface } from "node:readline";
import { afterEach, describe, expect, it } from "vitest";

const children: Array<ReturnType<typeof spawn>> = [];
afterEach(() => {
  for (const child of children.splice(0)) child.kill();
});

const READY_TIMEOUT_MS = 20_000;

describe("daemon start", () => {
  it("prints its ready line before it answers", async () => {
    const child = spawn(process.execPath, ["dist/daemon.js", "--foreground"], { stdio: ["ignore", "pipe", "inherit"] });
    children.push(child);
    const lines = createInterface({ input: child.stdout! })[Symbol.asyncIterator]();
    const started = Date.now();
    let ready = false;
    while (!ready) {
      const { value, done } = await lines.next();
      if (done) throw new Error("the daemon ended before it was ready");
      ready = value.startsWith("ready ");
      if (Date.now() - started > READY_TIMEOUT_MS) throw new Error(`no ready line within ${READY_TIMEOUT_MS} ms`);
    }
    expect(ready).toBe(true);
  }, 30_000);
});
