/**
 * typescript-eslint-no-namespace (packs/typescript/) must not report a global augmentation. Inside
 * `declare module 'x' { … }`, TypeScript accepts `global { … }` without `declare`, and the patched grammar reads it as
 * an `internal_module` named `global` (Patch 26 in `native/grammars/tree-sitter-typescript/PATCHES.md`).
 * typescript-eslint's selector, `TSModuleDeclaration[global!=true][id.type!='Literal']`, never reports one, so only an
 * `internal_module` with a `namespace` keyword is a namespace to the port.
 */
import { describe, expect, it } from "vitest";
import { PACK_RULE_TIMEOUT, packRuleFindings, startOf } from "../../../support/engine/pack-rerail-rule.js";

async function reportedLines(source: string): Promise<number[]> {
  const findings = await packRuleFindings("typescript", "typescript-eslint-no-namespace", [{ path: "src/augment.ts", source }]);
  return findings.map(finding => startOf(finding)[0]).sort((a, b) => a - b);
}

describe("typescript-eslint-no-namespace and global augmentations", { timeout: PACK_RULE_TIMEOUT }, () => {
  it.each([
    ["inside declare module", "declare module 'x' {\n  global {\n    interface String {}\n  }\n}\n"],
    ["with declare", "declare global {\n  interface String {}\n}\n"],
  ])("does not report a global augmentation %s", async (_name, source) => {
    expect(await reportedLines(source)).toEqual([]);
  });

  it("still reports a namespace, one named global included, inside declare module or not", async () => {
    const source = "namespace global {}\ndeclare module 'x' {\n  namespace inner {}\n  global {}\n}\nmodule foo {}\n";
    expect(await reportedLines(source)).toEqual([1, 3, 6]);
  });
});
