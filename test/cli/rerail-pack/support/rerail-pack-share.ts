/**
 * Splits `packs/rerail/`'s rule-case suite across `RERAIL_PACK_CASE_SHARES` test files (`share-<n>.test.ts`), balanced
 * by each rule's number of drafted cases (LPT, deterministic tie-break by id), so CI's shards place them apart.
 */
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { z } from "zod";
import { compareDeterministicStrings } from "../../../../src/engine/index.js";
import { packRuleCaseResults } from "../../../support/engine/pack-rerail-rule.js";
import { fixturesPath, repositoryPath } from "../../../support/oracles.js";

/** A rule's cases each start the runner's child, a few at a time: a rule with a hundred cases takes minutes on a loaded machine. */
const TIMEOUT = 600_000;

/** How many test files (`test/cli/rerail-pack/share-<n>.test.ts`) run the rerail pack's rule cases. */
export const RERAIL_PACK_CASE_SHARES = 4;

const readJson = (path: string): unknown => JSON.parse(readFileSync(path, "utf8"));

const packSchema = z.looseObject({ rules: z.array(z.looseObject({ id: z.string() })) });
const caseCountSchema = z.looseObject({ caught: z.array(z.unknown()).default([]), passed: z.array(z.unknown()).default([]) });

/** Every rule `packs/rerail/pack.json` lists, in manifest order. */
export const rerailPackRules: readonly { readonly id: string }[] = packSchema.parse(readJson(repositoryPath("packs", "rerail", "pack.json"))).rules;

function ruleCaseCount(id: string): number {
  const { caught, passed } = caseCountSchema.parse(readJson(fixturesPath("rerail", `${id}.cases.json`)));
  return Math.max(1, caught.length + passed.length);
}

/**
 * The share of `packs/rerail/`'s rules that file `file` (1 to `RERAIL_PACK_CASE_SHARES`) tests: heaviest case count
 * first and then by id, each to the share holding the fewest cases so far, the lowest on a tie.
 */
export function rerailPackCaseShare(file: number): { readonly id: string }[] {
  const weighted = rerailPackRules.map(({ id }) => ({ id, cases: ruleCaseCount(id) }));
  weighted.sort((a, b) => b.cases - a.cases || compareDeterministicStrings(a.id, b.id));
  const loads = Array.from({ length: RERAIL_PACK_CASE_SHARES }, () => 0);
  const shares: { readonly id: string }[][] = loads.map(() => []);
  for (const rule of weighted) {
    const lightest = loads.indexOf(Math.min(...loads));
    loads[lightest]! += rule.cases;
    shares[lightest]!.push({ id: rule.id });
  }
  return (shares[file - 1] ?? []).sort((a, b) => compareDeterministicStrings(a.id, b.id));
}

/** Runs every rule in `share` (1 to `RERAIL_PACK_CASE_SHARES`) on its drafted `caught` and `passed` cases. */
export function describeRerailPackShare(share: number): void {
  const rules = rerailPackCaseShare(share);
  describe(`rerail pack rules on their cases (share ${share}/${RERAIL_PACK_CASE_SHARES})`, () => {
    it.each(rules)("$id", { timeout: TIMEOUT }, async ({ id }) => {
      const results = await packRuleCaseResults("rerail", id, readJson(fixturesPath("rerail", `${id}.cases.json`)));

      expect(results.some(result => result.expected === "caught")).toBe(true);
      expect(results.some(result => result.expected === "passed")).toBe(true);
      expect(results.filter(result => !result.ok)).toEqual([]);
    });
  });
}
