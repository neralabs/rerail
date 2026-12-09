import { describe, expect, it } from "vitest";
import { attachesOnAdd } from "./support/pack-add.js";

describe("whether a candidate's `packs add` adds the pack to the repository", () => {
  it("does not expect it on 0.2.2 or on a prerelease of it", () => {
    expect(attachesOnAdd("0.2.2")).toBe(false);
    expect(attachesOnAdd("0.2.2-next.4")).toBe(false);
  });

  it("expects it from the first release that does, its prereleases, and every later one", () => {
    expect(attachesOnAdd("0.2.3-next.0")).toBe(true);
    expect(attachesOnAdd("0.2.3")).toBe(true);
    expect(attachesOnAdd("0.3.0")).toBe(true);
  });
});
