import { spawn } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { expect, it, vi } from "vitest";

it("writes its pid file once it starts", async () => {
  const home = mkdtempSync(join(tmpdir(), "rerail-pid-"));
  const child = spawn(process.execPath, ["dist/daemon.js"], { env: { ...process.env, RERAIL_HOME: home }, stdio: "ignore" });
  try {
    const pidFile = join(home, "pid");
    await vi.waitFor(() => {
      expect(existsSync(pidFile)).toBe(true);
      expect(Number(readFileSync(pidFile, "utf8"))).toBeGreaterThan(1);
    }, { timeout: 10_000 });
    expect(Number(readFileSync(pidFile, "utf8"))).toBe(child.pid);
  } finally {
    child.kill();
  }
});
