/**
 * eslint-no-unsafe-optional-chaining must not report a JSX spread attribute such as `<X {...a?.b} />` (#278).
 *
 * ESLint 10.11.0 checks a SpreadElement outside an object literal; a JSX spread attribute is a JSXSpreadAttribute, which
 * it does not check, and spreading undefined into props does not throw. tree-sitter represents `{...x}` in JSX as a
 * `spread_element` inside a `jsx_expression`, so the port excludes that as well as a spread in an object literal. An
 * array spread, a call-argument spread and a spread of an optional chain nested inside a JSX attribute's value are
 * still reported, where ESLint reports them.
 */
import { describe, expect, it } from "vitest";
import { PACK_RULE_TIMEOUT, packRuleFindings, reportedPositions } from "../../../support/engine/pack-rerail-rule.js";

const RULE_ID = "eslint-no-unsafe-optional-chaining";

/** The sorted 1-based line:column positions the rule reports in `source`, as ESLint prints them. */
async function reported(source: string, path = "src/component.jsx"): Promise<string[]> {
  return reportedPositions(await packRuleFindings("javascript", RULE_ID, [{ path, source }]));
}

describe(RULE_ID, { timeout: PACK_RULE_TIMEOUT }, () => {
  it("reports the array and argument spreads but not the JSX spread attribute, as ESLint does (issue repro)", async () => {
    const source = ["const A = (a) => <X {...a?.b} />;", "const b = [...a?.b];", "f(...a?.b);", ""].join("\n");
    expect(await reported(source)).toEqual(["2:15", "3:6"]);
  });

  it("does not report a JSX spread attribute in a .tsx file", async () => {
    expect(await reported("export const A = (a: any) => <X {...a?.b} y={1} />;\n", "src/component.tsx")).toEqual([]);
  });

  it("still reports an unsafe spread inside a JSX attribute's value", async () => {
    expect(await reported("const A = (a) => <X y={[...a?.b]} />;\n")).toEqual(["1:28"]);
  });
});
