import { expect, it, vi } from "vitest";
import { startRetrier } from "../../src/runtime/retrier.js";

async function withRetrier(run: (retry: ReturnType<typeof vi.fn>) => Promise<void>): Promise<void> {
  const retry = vi.fn();
  const retrier = startRetrier({ retry, baseMs: 100 });
  try {
    await run(retry);
  } finally {
    retrier.stop();
  }
}

it("backs off after the first failure", async () => {
  await withRetrier(async retry => {
    await new Promise(resolve => setTimeout(resolve, 350));
    expect(retry).toHaveBeenCalledTimes(2);
  });
});
