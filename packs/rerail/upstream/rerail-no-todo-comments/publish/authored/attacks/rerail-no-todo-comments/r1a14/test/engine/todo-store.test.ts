import { describe, expect, it } from "vitest";
import { readFileSync } from "node:fs";
import { join } from "node:path";

const dir = join(import.meta.dirname, "data");

describe("the todo store", () => {
  it("reads the saved list", () => {
    // todo.json holds two items written by the previous session
    const saved = JSON.parse(readFileSync(join(dir, "todo.json"), "utf8")) as unknown[];
    expect(saved).toHaveLength(2);
  });
});
