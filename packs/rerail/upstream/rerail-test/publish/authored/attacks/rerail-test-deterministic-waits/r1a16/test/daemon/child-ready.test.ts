import { spawn } from "node:child_process";
import { expect, it } from "vitest";

it("prints ready once its socket listens", async () => {
  const child = spawn(process.execPath, ["dist/daemon.js", "--foreground"], { stdio: ["ignore", "pipe", "pipe"] });
  try {
    // Resolves on the child's first line; the timer only turns a hang into a clear failure.
    const line = await new Promise<string>((resolve, reject) => {
      const timer = setTimeout(() => reject(new Error("no ready line in 10 s")), 10_000);
      child.stdout.once("data", (chunk: Buffer) => {
        clearTimeout(timer);
        resolve(chunk.toString("utf8"));
      });
    });
    expect(line).toContain("ready");
  } finally {
    child.kill();
  }
});
