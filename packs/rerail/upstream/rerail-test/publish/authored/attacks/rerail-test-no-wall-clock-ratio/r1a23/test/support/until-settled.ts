import { setTimeout as delay } from "node:timers/promises";

/** Polls `check` every 25 ms until it holds, failing once `timeoutMs` has passed. */
export async function until(check: () => Promise<boolean> | boolean, timeoutMs = 10_000): Promise<void> {
  const started = Date.now();
  const poll = async (): Promise<void> => {
    if (await check()) return;
    if (Date.now() - started > timeoutMs) throw new Error(`not settled within ${timeoutMs} ms`);
    await delay(25);
    return poll();
  };
  await poll();
}
