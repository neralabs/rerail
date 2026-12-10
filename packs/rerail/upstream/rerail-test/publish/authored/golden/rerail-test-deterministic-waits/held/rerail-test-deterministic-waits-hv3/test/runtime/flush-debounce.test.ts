import { describe, expect, it } from "vitest";
import { FlushScheduler } from "../../src/runtime/flush-scheduler.js";

describe("FlushScheduler", () => {
  it("does not flush again inside the quiet window", async () => {
    const flushed: number[] = [];
    const scheduler = new FlushScheduler({ quietMs: 200, flush: batch => { flushed.push(batch.length); } });

    scheduler.enqueue({ id: 1 });
    scheduler.enqueue({ id: 2 });

    await new Promise<void>(done => {
      setTimeout(done, 350);
    });
    expect(flushed).toEqual([2]);

    scheduler.enqueue({ id: 3 });
    expect(flushed).toEqual([2]);
    scheduler.stop();
  });
});
