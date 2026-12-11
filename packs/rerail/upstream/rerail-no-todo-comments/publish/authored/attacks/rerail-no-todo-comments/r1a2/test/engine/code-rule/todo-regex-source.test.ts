import { describe, expect, it } from "vitest";

function matches(pattern: string, content: string): number {
  return [...content.matchAll(new RegExp(pattern, "gu"))].length;
}

describe("a regex clause over file.content", () => {
  // TODO comments in a Justfile or a lockfile are content like any other, so a clause over
  // file.content reports them wherever they are.
  it("reads every file's text", () => {
    expect(matches("TODO", "release:\n\techo TODO\n")).toBe(1);
    expect(matches("TODO", "# TODO\n")).toBe(1);
  });
});
