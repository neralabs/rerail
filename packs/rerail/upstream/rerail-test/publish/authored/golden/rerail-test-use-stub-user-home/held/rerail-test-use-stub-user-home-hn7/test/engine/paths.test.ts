import { homedir } from "node:os";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { expandHome } from "../../src/engine/paths.js";

describe("expandHome", () => {
  it("reads a leading ~ as the current home", () => {
    expect(expandHome("~/ignores")).toBe(join(homedir(), "ignores"));
  });

  it("leaves a path without ~ alone", () => {
    const home = process.env.HOME ?? homedir();
    expect(expandHome(join(home, "x"))).toBe(join(home, "x"));
  });
});
