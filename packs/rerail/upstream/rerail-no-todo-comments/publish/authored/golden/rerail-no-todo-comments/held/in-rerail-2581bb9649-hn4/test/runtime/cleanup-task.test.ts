import { describe, it, expect } from "vitest";
import { syncWork } from "../../src/runtime/cleanup-task";

describe("syncWork", () => {
  // Empty strings are skipped, so there is nothing to do for them.
  it("skips empty items", async () => {
    expect(await syncWork(["a", "", "b"])).toBe(2);
  });

  it.todo("retries transient failures");

  it("counts every item when all are valid", async () => {
    const input = ["x", "y", "z"];
    // The function has less to do than it looks: it just counts.
    expect(await syncWork(input)).toBe(input.length);
  });
});
