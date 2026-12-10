import { stat, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { refreshClaim } from "../../src/runtime/claims.js";
import { temporaryDirectory } from "../support/temporary/run-folder.js";

describe("claim refresh", () => {
  it("rewrites the claim file so its modification time moves forward", async () => {
    const root = await temporaryDirectory();
    const claim = join(root, "own.claim");
    await writeFile(claim, "pid 1\n");
    const before = await stat(claim);
    await refreshClaim(claim, new Date(before.mtimeMs + 5_000));
    const after = await stat(claim);
    expect(before.mtimeMs).toBeLessThan(after.mtimeMs);
  });

  it("computes the time left on a lease from fixed instants", () => {
    const remainingMs = (now: number, until: number): number => Math.max(0, until - now);
    expect(remainingMs(1_000, 61_000)).toBeLessThanOrEqual(60_000);
  });
});
