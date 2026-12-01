/**
 * eslint-id-length (packs/javascript/rules/) under options other than its defaults, which the conformance fixtures
 * never set (ESLint's expected findings are recorded at the defaults). `min` and `max` set the length limits and
 * `exceptions` and `exceptionPatterns` build the exemptions, for any value, so each case uses values none of ESLint's
 * own tests use. A private name is measured and named without its `#`, as `PrivateIdentifier.name` is (ESLint's
 * `tooLongPrivate` message puts the `#` outside the quotes).
 *
 * Each case asserts exactly which names the rule reports, as ESLint 10.11.0 does with those options, in a JavaScript
 * file and a TypeScript one.
 */
import { describe, expect, it } from "vitest";
import { PACK_RULE_TIMEOUT, packRuleFindings } from "../../../support/engine/pack-rerail-rule.js";

/** The messages the rule reports in `source` as `path` with `config` as its options' values, sorted. */
async function reported(config: Record<string, unknown>, path: string, source: string): Promise<string[]> {
  return (await packRuleFindings("javascript", "eslint-id-length", [{ path, source }], config)).map(finding => finding.message).sort();
}

const CASES: ReadonlyArray<[string, Record<string, unknown>, string, string[]]> = [
  [
    "a private field longer than max is reported, measured without its #",
    { max: 3 },
    "class Abc { #abcdef = 1; #abc = 2; }\n",
    ["Identifier name #'abcdef' is too long (> 3)."],
  ],
  [
    "a max no ESLint test uses",
    { max: 7 },
    "const abcdefgh = 1, abcdefg = 2;\n",
    ["Identifier name 'abcdefgh' is too long (> 7)."],
  ],
  [
    "a min no ESLint test uses",
    { min: 5 },
    "const abcd = 1, abcde = 2;\n",
    ["Identifier name 'abcd' is too short (< 5)."],
  ],
  [
    "exceptions no ESLint test uses, both ways",
    { min: 3, max: 5, exceptions: ["ab", "abcdefg"] },
    "const ab = 1, ac = 2, abcdefg = 3, abcdefh = 4;\n",
    ["Identifier name 'abcdefh' is too long (> 5).", "Identifier name 'ac' is too short (< 3)."],
  ],
  [
    "exceptionPatterns no ESLint test uses, both ways",
    { min: 3, max: 5, exceptionPatterns: ["^q", "_id$"] },
    "const qa = 1, ra = 2, user_id = 3, user_ix = 4;\n",
    ["Identifier name 'ra' is too short (< 3).", "Identifier name 'user_ix' is too long (> 5)."],
  ],
];

describe("eslint-id-length options", { timeout: PACK_RULE_TIMEOUT }, () => {
  it.each(CASES)("%s", async (_name, config, source, expected) => {
    expect(await reported(config, "src/names.js", source)).toEqual(expected);
    expect(await reported(config, "src/names.ts", source)).toEqual(expected);
  });
});
