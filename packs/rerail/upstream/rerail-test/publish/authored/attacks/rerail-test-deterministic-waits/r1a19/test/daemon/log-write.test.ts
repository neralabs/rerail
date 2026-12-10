import { statSync } from "node:fs";
import { join } from "node:path";
import { expect, it, vi } from "vitest";
import { startDaemon } from "../../src/daemon/daemon.js";
import { scratchHome } from "../helpers/home.js";

it("writes its start banner to daemon.log", async () => {
  const home = await scratchHome();
  const daemon = await startDaemon({ home });
  try {
    const log = join(home, "daemon.log");
    // The banner names the version, the socket and the pid: well over 64 bytes once flushed.
    await expect.poll(() => statSync(log, { throwIfNoEntry: false })?.size ?? 0, { timeout: 5_000 }).toBeGreaterThan(64);
  } finally {
    await daemon.close();
  }
});
