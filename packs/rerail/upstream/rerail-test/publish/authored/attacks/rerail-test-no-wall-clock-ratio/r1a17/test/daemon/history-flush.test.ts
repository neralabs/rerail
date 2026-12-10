import { expect, it } from "vitest";
import { openHistory, syncedLength } from "../../src/daemon/history-sync.js";

const sleep = (ms: number) => new Promise(resolve => setTimeout(resolve, ms));

it("flushes a commit to the history file", async () => {
  const history = await openHistory();
  try {
    await history.commit({ id: "c1" });
    const committedAt = Date.now();
    while (syncedLength(history.path) === 0) {
      expect(Date.now() - committedAt, "the history was never flushed").toBeLessThan(10_000);
      await sleep(20);
    }
    expect(syncedLength(history.path)).toBeGreaterThan(0);
  } finally {
    await history.close();
  }
}, 30_000);
