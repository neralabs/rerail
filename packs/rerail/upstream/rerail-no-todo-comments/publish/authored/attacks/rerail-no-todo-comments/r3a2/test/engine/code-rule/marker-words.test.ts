import { describe, expect, it } from "vitest";

const MARKERS = ["TODO", "FIXME", "XXX"];

describe("marker words", () => {
  // The words the pack treats as markers (TODO, FIXME, XXX) are matched in capitals only.
  it("lists three words", () => {
    expect(MARKERS).toHaveLength(3);
  });
});
