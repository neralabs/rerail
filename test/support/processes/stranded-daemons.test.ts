import { writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { delimiter, join } from "node:path";
import { afterEach, expect, it, vi } from "vitest";

// Capture a fresh setup's cleanup. Its own temporary home holds ps so Node reads a real pipe with its real buffer limit.
afterEach(() => {
  vi.doUnmock("vitest");
  vi.unstubAllEnvs();
  vi.restoreAllMocks();
});

it.skipIf(process.platform === "win32").each([false, true])("checks a process list over 1 MiB for a daemon at the end: %s", async daemon => {
  vi.resetModules();
  const afterAll = vi.fn<(cleanup: () => Promise<void>) => void>();
  vi.doMock("vitest", () => ({ vi, beforeEach: vi.fn(), afterAll }));
  await import("../setup-rerail-home.js");
  const ps = join(homedir(), "ps");
  const workers = Array.from({ length: 1024 }, (_, i) => `${1000 + i} 1 worker `.padEnd(1023, "x")).join("\n");
  writeFileSync(`${ps}.list`, `${workers}x\n` + (daemon ? `4242 ${process.pid} node /dist/daemon.js --state-file /home/state\n` : ""));
  writeFileSync(ps, '#!/bin/sh\nexec cat "$0.list"\n', { mode: 0o755 });
  vi.stubEnv("PATH", `${homedir()}${delimiter}${process.env.PATH}`);
  const kill = vi.spyOn(process, "kill").mockImplementation(() => { throw Object.assign(new Error(), { code: "ESRCH" }); });

  expect(afterAll).toHaveBeenCalledOnce();
  const cleanup = afterAll.mock.calls[0]![0];
  if (daemon) {
    await expect(cleanup()).rejects.toThrow(new Error("Test file left 1 Rerail daemon(s) running (stopped now): pid 4242 in /home"));
    expect(kill.mock.calls).toEqual([[4242, "SIGTERM"]]);
  } else {
    await expect(cleanup()).resolves.toBeUndefined();
    expect(kill).not.toHaveBeenCalled();
  }
});
