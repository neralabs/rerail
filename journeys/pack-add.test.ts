import { describe, expect, it } from "vitest";
import { attachesOnAdd } from "./support/pack-add.js";

describe("whether a candidate's `packs add` adds the pack to the repository", () => {
  it("does not expect it on 0.2.2 or on a prerelease of the first release that does", () => {
    expect(attachesOnAdd("0.2.2")).toBe(false);
    expect(attachesOnAdd("0.2.3-next.0")).toBe(false);
  });

  it("expects it from the first release that does and on every later one", () => {
    expect(attachesOnAdd("0.2.3")).toBe(true);
    expect(attachesOnAdd("0.3.0")).toBe(true);
  });
});
