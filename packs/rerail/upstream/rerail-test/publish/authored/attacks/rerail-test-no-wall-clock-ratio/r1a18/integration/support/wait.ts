import assert from "node:assert/strict";
import { existsSync } from "node:fs";

const sleep = (ms: number) => new Promise(resolve => setTimeout(resolve, ms));

/** Waits for `path` to appear, failing the run after a minute. */
export async function waitForFile(path: string): Promise<void> {
  const started = performance.now();
  for (;;) {
    if (existsSync(path)) return;
    assert.ok(performance.now() - started < 60_000, `${path} did not appear within a minute`);
    await sleep(50);
  }
}
