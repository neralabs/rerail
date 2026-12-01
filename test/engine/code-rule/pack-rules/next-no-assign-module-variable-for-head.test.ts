/**
 * next-no-assign-module-variable must report `module` declared in the head of a for…of or for…in loop (#263).
 *
 * @next/eslint-plugin-next 16.3.8 visits every VariableDeclaration with a declarator named `module`. In ESTree a
 * for…of/for…in head such as `const module` is a VariableDeclaration, so upstream reports it at the declaration keyword.
 * tree-sitter has no declaration node there: the keyword is the `kind` field of the for_in_statement and the name its
 * `left` field. The port reports that keyword. A destructured `module` and a bare `for (module of …)` assign no
 * VariableDeclaration named `module`, and upstream does not report them.
 */
import { describe, expect, it } from "vitest";
import { PACK_RULE_TIMEOUT, packRuleFindings, reportedPositions } from "../../../support/engine/pack-rerail-rule.js";

const RULE_ID = "next-no-assign-module-variable";

/** The sorted 1-based line:column positions the rule reports in `source`, as ESLint prints them. */
async function reported(source: string, path = "lib/load.js"): Promise<string[]> {
  return reportedPositions(await packRuleFindings("next", RULE_ID, [{ path, source }]));
}

const lines = (...source: string[]) => [...source, ""].join("\n");

describe(RULE_ID, { timeout: PACK_RULE_TIMEOUT }, () => {
  it("reports module declared in a for…of or for…in head at its keyword, as upstream does (issue repro)", async () => {
    const source = lines(
      "for (const module of mods) {}",
      "for (let module of mods) {}",
      "for (var module in obj) {}",
      "let module = 1;",
    );
    expect(await reported(source)).toEqual(["1:6", "2:6", "3:6", "4:1"]);
  });

  it("reports a for…of head in TypeScript and an async for await…of head", async () => {
    const source = lines("async function f(mods: string[]) {", "  for await (const module of mods) {}", "}");
    expect(await reported(source, "lib/load.ts")).toEqual(["2:14"]);
  });

  it("reports a classic for loop's declaration, which was already reported", async () => {
    expect(await reported(lines("for (let module = 0; module < 1; module++) {}"))).toEqual(["1:6"]);
  });

  it("does not report a destructured module, a bare assignment target or another name in a loop head", async () => {
    const source = lines(
      "for (const { module } of mods) {}",
      "for (const [module] of mods) {}",
      "for (module of mods) {}",
      "for (const mod of mods) { module.exports = mod; }",
    );
    expect(await reported(source)).toEqual([]);
  });
});
