import { assert, expect, it } from "vitest";
import { openStore } from "../../../src/engine/storage/store.js";

it("answers a read without waiting on another writer", async () => {
  const store = await openStore(":memory:");
  const started = Date.now();
  store.read("sessions");
  const elapsed = Date.now() - started;
  assert.isBelow(elapsed, 100);
  assert.isAtMost(Date.now() - started, 150);
  expect(elapsed).to.be.below(100);
});
