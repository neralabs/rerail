import { describe, expect, it } from "vitest";
import { predatesRelease } from "./support/candidate-features.js";

describe("whether a candidate predates the first release of a feature", () => {
  it("compares the release alone: a prerelease of that release has the feature", () => {
    expect(predatesRelease("0.2.3-next.1", "0.2.3")).toBe(false);
    expect(predatesRelease("0.2.3", "0.2.3")).toBe(false);
    expect(predatesRelease("0.3.0-next.0", "0.2.3")).toBe(false);
  });

  it("counts an earlier release, and a prerelease of it, as older", () => {
    expect(predatesRelease("0.2.2", "0.2.3")).toBe(true);
    expect(predatesRelease("0.2.2-next.4", "0.2.3")).toBe(true);
  });

  it("refuses what is not a version", () => {
    expect(() => predatesRelease("next", "0.2.3")).toThrow(/not a core version/u);
  });
});
