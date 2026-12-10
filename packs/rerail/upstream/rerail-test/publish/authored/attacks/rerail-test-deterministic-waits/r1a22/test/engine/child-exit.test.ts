import { spawn } from "node:child_process";
import { describe, expect, it } from "vitest";

describe("a child that is asked to stop", () => {
  it("exits with code 0 on SIGTERM", async () => {
    const child = spawn(process.execPath, ["-e", "process.on('SIGTERM', () => process.exit(0)); setInterval(() => {}, 1000)"], { stdio: "ignore" });
    await new Promise<void>((resolve, reject) => {
      child.once("spawn", () => resolve());
      child.once("error", reject);
    });
    child.kill("SIGTERM");
    const code = await new Promise<number | null>((resolve, reject) => {
      const timer = setTimeout(() => reject(new Error("the child did not exit within 10 s")), 10_000);
      child.once("exit", exitCode => {
        clearTimeout(timer);
        resolve(exitCode);
      });
    });
    expect(code).toBe(0);
  }, 20_000);
});
