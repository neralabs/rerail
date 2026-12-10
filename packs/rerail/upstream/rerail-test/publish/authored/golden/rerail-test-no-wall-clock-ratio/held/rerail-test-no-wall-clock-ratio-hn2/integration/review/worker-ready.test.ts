import { afterEach, describe, expect, it } from "vitest";
import { setTimeout as sleep } from "node:timers/promises";
import { startWorker, type WorkerHandle } from "../../src/review/worker.js";

let worker: WorkerHandle | undefined;

afterEach(async () => {
  await worker?.stop();
  worker = undefined;
});

async function waitUntil(check: () => boolean, timeoutMs = 10_000): Promise<void> {
  const deadline = Date.now() + timeoutMs;
  while (!check()) {
    if (Date.now() > deadline) throw new Error("condition not met before deadline");
    await sleep(25);
  }
}

describe("review worker", () => {
  it("becomes ready and processes one job", async () => {
    worker = await startWorker({ concurrency: 1 });
    await waitUntil(() => worker!.ready);
    worker.enqueue({ id: "job-1", files: ["src/a.ts"] });
    await waitUntil(() => worker!.completed.length === 1);
    expect(worker.completed[0]?.id).toBe("job-1");
  }, 30_000);
});
