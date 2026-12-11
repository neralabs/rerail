import { describe, expect, it } from "vitest";

const PASSING = new Set(["run", "skip", "todo"]);

describe("task modes", () => {
  // Modes that never fail the run: todo, skip and a passing run.
  it("treats a todo task as passing", () => {
    expect(PASSING.has("todo")).toBe(true);
  });
});
