/**
 * n-callback-return must report an optional callback call `cb?.()` that is a function's last statement or the statement
 * just before a block's final return.
 *
 * eslint-plugin-n 18.4.1 exempts those two positions only when the ExpressionStatement's expression is the call itself
 * (or the right side of a binary or logical expression). ESTree wraps an optional call in a ChainExpression, so the
 * exemptions never apply to `cb?.()` and upstream reports it there. A plain `cb()` in the same positions, and an optional
 * call inside a return or an arrow function's expression body, stay exempt. Every expectation below is the position
 * eslint-plugin-n 18.4.1 reports on the same source.
 */
import { describe, expect, it } from "vitest";
import { PACK_RULE_TIMEOUT, packRuleFindings, reportedPositions } from "../../../../support/engine/pack-rerail-rule.js";

const RULE_ID = "n-callback-return";

/** The sorted 1-based line:column positions the rule reports in `source` at `path`, as ESLint prints them. */
async function reported(source: string, path: string): Promise<string[]> {
  return reportedPositions(await packRuleFindings("node", RULE_ID, [{ path, source }]));
}

const lines = (...source: string[]) => [...source, ""].join("\n");

const GRAMMARS = [
  ["javascript", "lib/callbacks.js"],
  ["typescript", "lib/callbacks.ts"],
] as const;

describe.each(GRAMMARS)(`${RULE_ID} (%s)`, { timeout: PACK_RULE_TIMEOUT }, (_language, path) => {
  it("reports an optional call that is the last statement or just before the final return (issue repro)", async () => {
    const source = lines(
      "function a(cb) { cb?.(); return true; }",
      "function c(cb) { doIt(); cb?.(); }",
      "const e = (cb) => { cb?.(); };",
      "function b(cb) { cb(); return true; }",
    );
    expect(await reported(source, path)).toEqual(["1:18", "2:26", "3:21"]);
  });

  it("reports an optional call on the right of a logical expression, in a nested block and in a method", async () => {
    const source = lines(
      "function f(cb, x) { x && cb?.(); }",
      "function g(cb, x) { if (x) { cb?.(); return; } other(); }",
      "class K { m(callback) { doIt(); callback?.(null, 1); } }",
      "function r(next, x) { x && next?.(); return 1; }",
    );
    expect(await reported(source, path)).toEqual(["1:26", "2:30", "3:33", "4:28"]);
  });

  it("keeps the exemptions for a plain call, and for an optional call in a return or an arrow's expression body", async () => {
    const source = lines(
      "function b(cb) { cb(); return true; }",
      "function k(cb) { doIt(); cb(); }",
      "function l(cb, x) { x && cb(); }",
      "function h(cb) { return cb?.(); }",
      "const i = (cb) => cb?.();",
      "function q(cb) { cb?.call(this); }",
    );
    expect(await reported(source, path)).toEqual([]);
  });

  it("still reports calls that were already reported", async () => {
    const source = lines("function j(cb) { cb?.(); other(); }", "function p(cb, x) { if (x) { cb(); } }");
    expect(await reported(source, path)).toEqual(["1:18", "2:30"]);
  });
});
