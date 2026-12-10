import { existsSync } from "node:fs";
import { join } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { expect, it } from "vitest";

import { startDaemon } from "../../../src/runtime/daemon-control.js";
import { temporaryHome } from "../../support/home.js";

it("writes its state file once it listens", async () => {
  const home = await temporaryHome();
  const daemon = await startDaemon(home);
  try {
    const stateFile = join(home, "daemon.json");
    const started = Date.now();
    for (;;) {
      if (existsSync(stateFile)) break;
      expect(Date.now() - started, "the daemon never wrote its state file").toBeLessThan(15_000);
      await sleep(25);
    }
    expect(existsSync(stateFile)).toBe(true);
  } finally {
    await daemon.stop();
  }
}, 60_000);
