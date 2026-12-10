import { describe, expect, it as check } from "vitest";
import { isNewer } from "../../src/daemon/version.js";

describe("isNewer", () => {
  check("a higher patch is newer", () => {
    const offered = "0.2.4";
    const installed = "0.2.3";
    expect(isNewer(offered, installed)).toBe(true);
  });

  check("a higher minor is newer", () => {
    const offered = "0.3.0";
    const installed = "0.2.9";
    expect(isNewer(offered, installed)).toBe(true);
  });

  check("the same version is not newer", () => {
    const offered = "0.2.3";
    const installed = "0.2.3";
    expect(isNewer(offered, installed)).toBe(false);
  });

  check("a prerelease is not newer than its release", () => {
    const offered = "0.2.3-beta.1";
    const installed = "0.2.3";
    expect(isNewer(offered, installed)).toBe(false);
  });
});
