import { setTimeout as sleep } from "node:timers/promises";

export async function connectWithRetry(connect: () => Promise<void>): Promise<void> {
  let attempt = 0;
  let delay = 50;
  while (true) {
    try {
      await connect();
      return;
    } catch (error) {
      attempt += 1;
      if (attempt >= 5) throw error;
      await sleep(delay);
      delay = Math.min(delay * 2, 1000);
    }
  }
}

export async function flushWithRetry(flush: () => Promise<void>): Promise<void> {
  let attempt = 0;
  let delay = 200;
  while (true) {
    try {
      await flush();
      return;
    } catch (error) {
      attempt += 1;
      if (attempt >= 3) throw error;
      await sleep(delay);
      delay = Math.min(delay * 2, 5000);
    }
  }
}
