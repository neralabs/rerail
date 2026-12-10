import { describe, expect, it } from "vitest";
import { isNewer } from "../../src/daemon/version.js";

const cases: Array<[offered: string, installed: string, newer: boolean]> = [
  ["0.2.4", "0.2.3", true],
  ["0.3.0", "0.2.9", true],
  ["0.2.3", "0.2.3", false],
  ["0.2.3-beta.1", "0.2.3", false],
];

describe("isNewer", () => {
  for (const [offered, installed, newer] of cases) {
    it(`${offered} vs ${installed} is ${newer ? "newer" : "not newer"}`, () => {
      expect(isNewer(offered, installed)).toBe(newer);
    });
  }
});
