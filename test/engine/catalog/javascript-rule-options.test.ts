/**
 * The JavaScript pack's ESLint ports under non-default options. The conformance check scores every port at its default
 * options only (packs/javascript/upstream/generate.mjs ignores a case's own options), so what a repository's `config`
 * changes is held here: each case is ESLint's answer on the code under the same options.
 */
import { describe, expect, it } from "vitest";
import type { CodeRuleDslValue } from "../../../src/engine/code-rule/code-rule.js";
import { PACK_RULE_TIMEOUT, packRuleFindings } from "../../support/engine/pack-rerail-rule.js";

/** How many findings the pack's rule `id`, configured with `config`, reports on `source` read as `path`. */
async function findings(id: string, config: Record<string, CodeRuleDslValue>, source: string, path = "src/main.js"): Promise<number> {
  return (await packRuleFindings("javascript", id, [{ path, source }], config)).length;
}

describe("eslint-dot-notation allowPattern", { timeout: PACK_RULE_TIMEOUT }, () => {
  it.each([
    { config: { allowPattern: "^foo" }, source: 'obj["foobar"];\n', expected: 0 },
    { config: { allowPattern: "^foo" }, source: 'obj["barfoo"];\n', expected: 1 },
    { config: { allowPattern: "^nu" }, source: "obj[null];\n", expected: 0 },
    { config: { allowKeywords: true, allowPattern: "^a" }, source: 'o["ab"];\n', expected: 0 },
    { config: { allowKeywords: true, allowPattern: "^a" }, source: 'o["b"];\n', expected: 1 },
    { config: { allowKeywords: false, allowPattern: "^a" }, source: "o[`ab`];\n", expected: 0 },
    { config: { allowKeywords: false, allowPattern: "^a" }, source: "o[`b`];\n", expected: 1 },
    { config: { allowPattern: "" }, source: 'obj["foo_bar"];\n', expected: 1 },
    { config: {}, source: 'obj["foo_bar"];\n', expected: 1 },
  ])("$config on $source: $expected finding(s), as ESLint", async ({ config, source, expected }) => {
    expect(await findings("eslint-dot-notation", config, source)).toBe(expected);
  });

  it("refuses a pattern in JavaScript-only regex syntax instead of ignoring it", async () => {
    await expect(findings("eslint-dot-notation", { allowPattern: "(?<=a)b" }, 'o["ab"];\n')).rejects.toThrow(/regex/u);
  });
});

describe("eslint-no-duplicate-imports allowSeparateTypeImports", { timeout: PACK_RULE_TIMEOUT }, () => {
  const separate = { allowSeparateTypeImports: true };
  it("counts a default import named `type` as a value import", async () => {
    expect(await findings("eslint-no-duplicate-imports", separate, "import type from 'm';\nimport { a } from 'm';\n")).toBe(1);
  });

  it("still lets a type-only import stand beside a value import", async () => {
    expect(await findings("eslint-no-duplicate-imports", separate, "import type { A } from 'm';\nimport { a } from 'm';\n", "src/main.ts")).toBe(0);
  });
});
