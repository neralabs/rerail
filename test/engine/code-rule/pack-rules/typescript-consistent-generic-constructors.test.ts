/**
 * typescript-eslint-consistent-generic-constructors (packs/typescript/ candidate) must not steer an agent into breaking
 * a project that compiles with `isolatedDeclarations`. With that compiler option an exported declaration
 * needs an explicit type annotation, so `export const s: Map<string, X> = new Map();` is required, and the rule's fix
 * (`export const s = new Map<string, X>();`) fails tsc with TS9010. typescript-eslint skips this report when the
 * `isolatedDeclarations` parser option is set; Rerail has no such fact yet, so the steer says when not to follow it.
 */
import { describe, expect, it } from "vitest";
import { PACK_RULE_TIMEOUT, packRuleFindings, startOf } from "../../../support/engine/pack-rerail-rule.js";

async function findings(source: string): Promise<{ line: number; message: string }[]> {
  const reported = await packRuleFindings("typescript", "typescript-eslint-consistent-generic-constructors", [{ path: "src/state.ts", source }]);
  return reported.map(finding => ({ line: startOf(finding)[0], message: finding.message }));
}

describe("typescript-eslint-consistent-generic-constructors and isolatedDeclarations", { timeout: PACK_RULE_TIMEOUT }, () => {
  it.each([
    ["an exported const with arguments", "export const state: Map<string, Set<Chunk>> = new Map(entries);"],
    ["an exported const without arguments", "export const state: Map<string, Set<Chunk>> = new Map;"],
    ["an exported const with empty arguments", "export const state: Map<string, Set<Chunk>> = new Map();"],
  ])("still reports %s, and tells the agent to keep the annotation under isolatedDeclarations", async (_name, source) => {
    const reported = await findings(source);
    expect(reported).toHaveLength(1);
    expect(reported[0]?.line).toBe(1);
    expect(reported[0]?.message).toMatch(/^Move the type arguments from the annotation onto the `new` call/);
    expect(reported[0]?.message).toContain("isolatedDeclarations");
  });
});
