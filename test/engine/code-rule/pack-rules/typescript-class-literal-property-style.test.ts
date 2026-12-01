/**
 * typescript-eslint-class-literal-property-style (packs/typescript/rules/) must not steer an agent into breaking
 * a class hierarchy without warning. Like typescript-eslint, the rule reports a getter that returns a
 * literal and advises a readonly field. When a subclass overrides that getter as an accessor
 * (`override get x() { ... }`), turning the base getter into a field fails to compile with TS2611 ("'x' is defined as
 * a property in class 'Base', but is overridden here in 'Derived' as an accessor"). Subclasses usually live in other
 * files, so the rule cannot tell; it keeps reporting, as upstream does, and its message tells the agent to check for
 * overriding accessors first.
 */
import { describe, expect, it } from "vitest";
import { PACK_RULE_TIMEOUT, packRuleFindings, startOf } from "../../../support/engine/pack-rerail-rule.js";

/** The 1-based lines the rule reports in `source`, each with its message. */
async function findings(source: string): Promise<{ line: number; message: string }[]> {
  const reported = await packRuleFindings("typescript", "typescript-eslint-class-literal-property-style", [{ path: "src/mesh.ts", source }]);
  return reported.map(finding => ({ line: startOf(finding)[0], message: finding.message })).sort((a, b) => a.line - b.line);
}

const ts = (...lines: string[]) => [...lines, ""].join("\n");

describe("typescript-eslint-class-literal-property-style", { timeout: PACK_RULE_TIMEOUT }, () => {
  it("warns that a subclass accessor override keeps the base getter from becoming a field", async () => {
    const source = ts(
      "class AbstractMesh {",
      "  public get _isGaussianSplatting(): boolean { return false; }",
      "}",
      "class GaussianSplattingMeshBase extends AbstractMesh {",
      "  public override get _isGaussianSplatting(): boolean { return true; }",
      "}",
    );
    const reported = await findings(source);
    expect(reported.map(finding => finding.line)).toEqual([2]);
    expect(reported[0]?.message).toMatch(/readonly field/);
    expect(reported[0]?.message).toMatch(/unless a subclass overrides it with `override get`/);
  });

  it("still reports literal getters with no override, and still skips override and setter-paired getters", async () => {
    const source = ts(
      "class A {",
      "  get kind() { return 'a'; }",
      "  static get size() { return 3; }",
      "  get flag() { return true; }",
      "  set flag(value) {}",
      "  get computed() { return this.kind + 'x'; }",
      "}",
      "class B extends A {",
      "  override get kind() { return 'b'; }",
      "}",
    );
    expect((await findings(source)).map(finding => finding.line)).toEqual([2, 3]);
  });
});
