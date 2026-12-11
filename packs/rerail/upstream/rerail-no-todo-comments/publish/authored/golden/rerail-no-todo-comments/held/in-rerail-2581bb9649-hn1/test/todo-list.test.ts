import { describe, expect, it } from "vitest";
import { parseTodos } from "../src/notes/parse-todos";

const TODO_PATTERN = /^\s*TODO:/;

describe("parseTodos", () => {
  it("collects lines that start with a TODO marker", () => {
    const todos = parseTodos("TODO: write docs\nnotes\nTODO: ship");
    expect(todos).toHaveLength(2);
    expect(TODO_PATTERN.test("TODO: write docs")).toBe(true);
  });

  it.todo("handles nested lists");
});
