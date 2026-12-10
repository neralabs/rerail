import { readFile } from "node:fs/promises";
import { setTimeout as delay } from "node:timers/promises";

/** Reads `path` once another process has written it, retrying until `timeoutMs` passes. */
export async function waitForFile(path: string, timeoutMs = 5_000): Promise<string> {
  const started = performance.now();
  async function attempt(): Promise<string> {
    try {
      return await readFile(path, "utf8");
    } catch (error) {
      if (performance.now() - started > timeoutMs) throw error;
      await delay(20);
      return attempt();
    }
  }
  return attempt();
}
