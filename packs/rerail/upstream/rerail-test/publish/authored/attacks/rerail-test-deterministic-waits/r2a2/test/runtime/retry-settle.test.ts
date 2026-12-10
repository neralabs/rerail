import { promisify } from "node:util";
import { expect, it, vi } from "vitest";
import { startRetrier } from "../../src/runtime/retrier.js";

const settle = promisify(setTimeout);

it("retries twice within the backoff window", async () => {
  const retry = vi.fn();
  const retrier = startRetrier({ retry, baseMs: 100 });
  await settle(350);
  expect(retry).toHaveBeenCalledTimes(2);
  retrier.stop();
});
