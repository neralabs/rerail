/**
 * typescript-eslint-no-invalid-void-type must not report `void` as a call's type argument while
 * allowInGenericTypeArguments is true (#246).
 *
 * typescript-eslint 8.70.1 lists CallExpression among the grandparents where `void` under a TSTypeParameterInstantiation
 * stays invalid, so `Promise.withResolvers<void>()` and `expectTypeOf(x).toEqualTypeOf<void>()` are reported while
 * `new Promise<void>()` is not. A call's type argument is a generic type argument like any other, and `void` there is
 * how TypeScript spells a void-resolving promise or a type test's void return, so the port allows it. Every other place
 * the rule reports keeps its answer: a call's type argument nested in a union or array, the array form of the option
 * (only the listed generic types), allowInGenericTypeArguments false, and `void` outside type arguments.
 */
import { describe, expect, it } from "vitest";
import { PACK_RULE_TIMEOUT, packRuleFindings, reportedPositions } from "../../../../support/engine/pack-rerail-rule.js";

const RULE_ID = "typescript-eslint-no-invalid-void-type";

/** The sorted 1-based line:column positions the rule reports in `source` with `config` as its options' values (none: its defaults), as ESLint prints them. */
async function reported(source: string, config?: Record<string, unknown>): Promise<string[]> {
  return reportedPositions(await packRuleFindings("typescript", RULE_ID, [{ path: "src/defer.ts", source }], config));
}

const lines = (...source: string[]) => [...source, ""].join("\n");

const CALLS = lines(
  "const submission = Promise.withResolvers<void>();",
  "expectTypeOf(fn()).toEqualTypeOf<void>();",
  "functionGeneric<void>(undefined);",
  "emitter?.emit<string, void>('done');",
  "const p = new Promise<void>(r => r());",
);

describe(RULE_ID, { timeout: PACK_RULE_TIMEOUT }, () => {
  it("does not report void as a call's type argument at the default options (issue repro)", async () => {
    expect(await reported(CALLS)).toEqual([]);
  });

  it("does not report void as a call's type argument with allowAsThisParameter on", async () => {
    expect(await reported(CALLS, { allowAsThisParameter: true })).toEqual([]);
  });

  it("does not report void as a tagged template's type argument, which upstream does not report either", async () => {
    expect(await reported(lines("tag<void>`x`;"))).toEqual([]);
  });

  it("still reports void nested in a union or an array inside a call's type arguments", async () => {
    const source = lines("f<string | void>();", "g<void[]>();");
    expect(await reported(source)).toEqual(["1:12", "2:3"]);
  });

  it("still reports void outside return types and type arguments", async () => {
    const source = lines("let a: void;", "function f(x: void): void {}", "type U = string | void;", "let m: Map<string, void>;");
    expect(await reported(source)).toEqual(["1:8", "2:15", "3:19"]);
  });

  it("still reports a call's void type argument when allowInGenericTypeArguments is false", async () => {
    expect(await reported(CALLS, { allowInGenericTypeArguments: false })).toEqual(["1:42", "2:34", "3:17", "4:23", "5:23"]);
  });

  it("still reports a call's void type argument under the array form, which allows only the listed generic types", async () => {
    expect(await reported(CALLS, { allowInGenericTypeArguments: ["Promise"] })).toEqual([
      "1:42",
      "2:34",
      "3:17",
      "4:23",
      "5:23",
    ]);
  });
});
