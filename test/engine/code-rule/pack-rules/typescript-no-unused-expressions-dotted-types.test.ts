/**
 * typescript-eslint-no-unused-expressions (packs/typescript/) must not flag a type test written as an `as` or
 * `satisfies` expression statement whose type is a dotted name with two or more dots. tree-sitter reads
 * `e satisfies A.B.C` as a member access `.C` on `e satisfies A.B`, and a member access is an unused expression, so the
 * rule reported 39 `z.x() satisfies z.core.$ZodX;` type tests in one zod file and steered agents to delete them.
 * Upstream typescript-eslint 8.70.1 never reports a `satisfies` statement and judges an `as` statement by the
 * expression it wraps.
 *
 * Each case is one statement on line 1; the test asserts exactly which lines the shipped rule reports.
 */
import { describe, expect, it } from "vitest";
import { PACK_RULE_TIMEOUT, packRuleFindings, startOf } from "../../../support/engine/pack-rerail-rule.js";

const RULE_ID = "typescript-eslint-no-unused-expressions";

/** The 1-based lines the rule reports in `source`. */
async function reportedLines(source: string): Promise<number[]> {
  const findings = await packRuleFindings("typescript", RULE_ID, [{ path: "src/types.test.ts", source }]);
  return findings.map(finding => startOf(finding)[0]).sort((a, b) => a - b);
}

/** Type tests upstream does not report: a `satisfies` statement, or an `as` around a call. */
const NOT_REPORTED: ReadonlyArray<[string, string]> = [
  ["zod's satisfies type test (ticket repro)", "z.currencyCode() satisfies z.core.$ZodStringFormatTypes;"],
  ["a call `as` a two-dot type", "x() as A.B.C;"],
  ["an identifier satisfying a two-dot type", "x satisfies A.B.C;"],
  ["a call satisfying a one-dot type", "x() satisfies A.B;"],
  ["a call satisfying a three-dot type", "x() satisfies A.B.C.D;"],
  ["a call `as` a three-dot type", "x() as A.B.C.D;"],
  ["an assignment `as` a two-dot type", "(a = b) as A.B.C;"],
  ["a call on a parenthesized `as`", "(x as A.B.C).run();"],
];

/** Statements upstream still reports: an `as` around a non-call, and plain member accesses. */
const REPORTED: ReadonlyArray<[string, string]> = [
  ["an identifier `as` a two-dot type", "x as A.B.C;"],
  ["an identifier `as` a one-dot type", "x as A.B;"],
  ["an identifier `as` a three-dot type", "x as A.B.C.D;"],
  ["a member access `as` a two-dot type", "a.b as A.B.C;"],
  ["a plain member access", "a.b.c;"],
  ["a member access on a parenthesized `as`", "(x as A.B).c;"],
  ["a member access on a parenthesized `satisfies`", "(x satisfies A.B).c;"],
];

describe(`${RULE_ID} with dotted type names`, { timeout: PACK_RULE_TIMEOUT }, () => {
  it.each(NOT_REPORTED)("does not report %s", async (_name, source) => {
    expect(await reportedLines(`${source}\n`)).toEqual([]);
  });

  it.each(REPORTED)("reports %s", async (_name, source) => {
    expect(await reportedLines(`${source}\n`)).toEqual([1]);
  });

  it("reports only the unused expressions in a mixed zod-style file", async () => {
    const source = [
      "z.string() satisfies z.core.$ZodType;",
      "value as z.core.$ZodType;",
      "z.number() as z.core.$ZodNumber;",
      "schema.shape;",
      "z.email() satisfies z.core.$ZodStringFormatTypes;",
      "",
    ].join("\n");
    expect(await reportedLines(source)).toEqual([2, 4]);
  });
});
