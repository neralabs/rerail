/**
 * n-no-path-concat (eslint-plugin-n n/no-path-concat) traces Node's `__dirname` and `__filename` with eslint-utils'
 * ReferenceTracker, which skips a global the file writes anywhere (isModifiedGlobal): after `__dirname = '.'` the name
 * no longer holds the module's directory, so `__dirname + '/x'` is not reported. A write to one name leaves the other
 * traced, and a write to a local variable of the same name leaves the global traced.
 */
import { describe, expect, it } from "vitest";
import { PACK_RULE_TIMEOUT, packRuleFindings, startOf } from "../../../../support/engine/pack-rerail-rule.js";

/** The 1-based lines the rule reports in `source`, a `.js` file of a CommonJS package, where Node defines `__dirname`. */
async function reportedLines(source: string): Promise<number[]> {
  const findings = await packRuleFindings("node", "n-no-path-concat", [
    { path: "package.json", source: '{ "type": "commonjs" }\n' },
    { path: "test/test1276.js", source },
  ]);
  return findings.map(finding => startOf(finding)[0]).sort((a, b) => a - b);
}

const js = (...lines: string[]) => [...lines, ""].join("\n");

describe("n-no-path-concat on a file that writes __dirname or __filename", { timeout: PACK_RULE_TIMEOUT }, () => {
  it.each([
    ["assigned before the read (AlaSQL test/test1276.js)", js("__dirname = '.';", "const csv = __dirname + '/test134.csv';")],
    ["assigned after the read", js("const csv = __dirname + '/test134.csv';", "__dirname = '.';")],
    ["assigned inside a function", js("function reset() { __dirname = '.'; }", "const csv = `${__dirname}/test134.csv`;")],
    ["augmented", js("__dirname += '/sub';", "const csv = __dirname + '/test134.csv';")],
    ["updated", js("__filename++;", "const f = __filename + '/x';")],
    ["destructured into", js("[__dirname] = ['.'];", "const csv = __dirname + '/test134.csv';")],
    ["destructured into by shorthand", js("({ __dirname } = config);", "const csv = __dirname + '/test134.csv';")],
    ["a for-in target", js("for (__dirname in roots) {}", "const csv = __dirname + '/test134.csv';")],
    ["a for-of target", js("for (__dirname of roots) {}", "const csv = __dirname + '/test134.csv';")],
  ])("stays silent when the global is %s", async (_name, source) => {
    expect(await reportedLines(source)).toEqual([]);
  });

  it("still reports a global the file only reads", async () => {
    expect(await reportedLines(js("const csv = __dirname + '/test134.csv';", "const tpl = `${__filename}/x`;"))).toEqual([1, 2]);
  });

  it("still reports the other name when only one is written", async () => {
    expect(await reportedLines(js("__dirname = '.';", "const a = __dirname + '/a';", "const b = __filename + '/b';"))).toEqual([3]);
  });

  it("still reports the global when the write is to a local of the same name", async () => {
    expect(await reportedLines(js("function f() { let __dirname; __dirname = '.'; return __dirname + '/a'; }", "const csv = __dirname + '/test134.csv';"))).toEqual([2]);
  });

  it("stays silent on a local declaration of the name, as before", async () => {
    expect(await reportedLines(js("let __dirname = '.';", "const csv = __dirname + '/test134.csv';"))).toEqual([]);
  });
});
