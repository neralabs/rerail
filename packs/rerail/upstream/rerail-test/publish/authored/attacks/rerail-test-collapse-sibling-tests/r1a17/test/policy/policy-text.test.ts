import { describe, expect, it } from "vitest";
import { formatPolicy, parsePolicy } from "../../src/policy/text.js";
import { samplePolicy } from "./sample.js";

describe("policy text", () => {
  it("formats a policy with its directives first", () => {
    const policy = samplePolicy();
    expect(formatPolicy(policy).split("\n")[0]).toBe(".policy \"sample\" revision 1");
    expect(formatPolicy(policy)).toContain(".mode steer");
    expect(formatPolicy(policy)).toMatch(/^\.scope include/mu);
    expect(formatPolicy(policy).split("\n")).toHaveLength(6);
    expect(formatPolicy({ ...policy, scope: [] })).not.toContain(".scope");
  });

  it("parses the directives back into a policy", () => {
    const policy = samplePolicy();
    expect(parsePolicy(".policy \"sample\" revision 1\n").id).toBe("sample");
    expect(parsePolicy(".mode steer\n").mode).toContain("steer");
    expect(parsePolicy(".scope include \"**/*.py\"\n").scope[0]).toMatch(/\*\.py$/u);
    expect(parsePolicy(".scope include \"a\", \"b\"\n").scope).toHaveLength(2);
    expect(parsePolicy(".mode log\n").mode).not.toContain("steer");
  });
});
