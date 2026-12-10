import { existsSync } from "node:fs";
import { join } from "node:path";
import { expect, it } from "vitest";
import { startDaemonForTest } from "../support/daemon.js";

const sleep = (ms: number) => new Promise(resolve => setTimeout(resolve, ms));

it("writes its pid file once it listens", async () => {
  const daemon = await startDaemonForTest();
  try {
    const marker = join(daemon.home, "daemon.pid");
    async function waitForMarker(): Promise<void> {
      const asked = Date.now();
      async function again(): Promise<void> {
        if (existsSync(marker)) return;
        if (Date.now() - asked >= 15_000) throw new Error(`no pid file at ${marker}`);
        await sleep(25);
        await again();
      }
      await again();
    }
    await waitForMarker();
    expect(existsSync(marker)).toBe(true);
  } finally {
    await daemon.stop();
  }
}, 60_000);
