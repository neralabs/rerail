import { writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { delimiter, join } from "node:path";
import { afterEach, expect, it, vi } from "vitest";
import { stopStrandedDaemons } from "./stranded-daemons.js";

afterEach(() => {
  vi.unstubAllEnvs();
  vi.restoreAllMocks();
});

it.skipIf(process.platform === "win32").each([false, true])("checks a process list over 1 MiB for a daemon at the end: %s", async daemon => {
  // A string returned by a mock would bypass Node's pipe limit. Cross it by one byte, then put a daemon past 3 MiB.
  const ps = join(homedir(), "ps");
  const workers = Array.from({ length: daemon ? 3072 : 1024 }, (_, i) => `${1000 + i} 1 worker `.padEnd(1023, "x")).join("\n");
  writeFileSync(`${ps}.list`, `${workers}x\n` + (daemon ? `4242 ${process.pid} node /dist/daemon.js --state-file /home/state\n` : ""));
  writeFileSync(ps, '#!/bin/sh\nexec cat "$0.list"\n', { mode: 0o755 });
  vi.stubEnv("PATH", `${homedir()}${delimiter}${process.env.PATH}`);
  const kill = vi.spyOn(process, "kill").mockImplementation(() => { throw Object.assign(new Error(), { code: "ESRCH" }); });

  if (daemon) {
    await expect(stopStrandedDaemons()).rejects.toThrow(new Error("Test file left 1 Rerail daemon(s) running (stopped now): pid 4242 in /home"));
    expect(kill).toHaveBeenCalledWith(4242, "SIGTERM");
  } else {
    await expect(stopStrandedDaemons()).resolves.toBeUndefined();
    expect(kill).not.toHaveBeenCalled();
  }
});
