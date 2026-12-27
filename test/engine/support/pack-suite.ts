/**
 * Each pack's validation as tests (docs/pack-format.md, "The validation contract"): `describe("pack <id>")`, one test
 * per check and one per pack.json rule, a rule core cannot read yet skipped as not supported yet. Check 4 scores ported
 * rules on the tools' fixtures, unless `RERAIL_PACK_FIXTURES_IN_CONFORMANCE=1`: CI's unit tests set it, since the
 * conformance job scores the same fixtures and fails on the same failures, so the fixtures are scored once. The
 * release's publish gate sets it too, and scores them apart on a pool of worker processes
 * (scripts/release/packs-pack.ts).
 *
 * A rule written in `.rerail` takes seconds to validate, where a JSON rule takes milliseconds: the engine compiles it
 * and runs it over each example's repository and its `.test` blocks' cases. In one test file the packs holding such
 * rules took 13 minutes on CI's Windows runner, past its unit shard's 15 with the shard's set-up, and CI's shards split
 * by test file, and one file's cases run one after another. A single pack's such rules took longer than a unit job's
 * share of one worker. So those packs' `.rerail` rules are validated in `RERAIL_PACK_FILES` files of their own
 * (packs-rerail/share-<n>.test.ts), dealt to the files in turn (`rerailPackParts`), which the time-balanced shards
 * place apart; every other pack is validated in packs.test.ts. `npx vitest run test/engine/catalog/packs -t "pack <id>"`
 * runs one pack's, wherever it is.
 */
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it, test } from "vitest";
import { z } from "zod";
import { PACK_CHECKS, validatePack, validateRerailRules, type PackValidation } from "../../../conformance/pack-validation.js";
import { compareDeterministicStrings } from "../../../src/engine/stable-json.js";
import { fileShare } from "../../support/shards/file-share.js";

export const PACKS = fileURLToPath(new URL("../../../packs/", import.meta.url));
export const TIMEOUT = 4_200_000;
const FIXTURES_IN_CONFORMANCE = process.env.RERAIL_PACK_FIXTURES_IN_CONFORMANCE === "1";

/** How many test files (test/engine/catalog/packs-rerail/share-<n>.test.ts) validate the packs with `.rerail` rules. */
export const RERAIL_PACK_FILES = 16;

/** The share the file at `url` (its `import.meta.url`) validates, by its name, `share-<n>.test.ts` (`fileShare`). */
export const rerailPackFile = (url: string): number => fileShare(url, RERAIL_PACK_FILES, n => `share-${n}.test.ts`);

/** Every pack directory under packs/, by id. */
export const packs: readonly string[] = existsSync(PACKS)
  ? readdirSync(PACKS, { withFileTypes: true })
      .filter(entry => entry.isDirectory())
      .map(entry => entry.name)
      .sort(compareDeterministicStrings)
  : [];

const packJson = z.object({
  rules: z.array(z.object({ id: z.string(), document: z.string(), parts: z.array(z.string()).optional(), examples: z.unknown().optional() })),
});

/** The rules pack.json lists, read when tests are collected; an unreadable pack.json lists none and fails check 1. */
export function listedRules(id: string): { id: string; document: string; parts?: string[] | undefined; examples?: unknown }[] {
  try {
    const parsed = packJson.safeParse(JSON.parse(readFileSync(join(PACKS, id, "pack.json"), "utf8")));
    return parsed.success ? parsed.data.rules : [];
  } catch {
    return [];
  }
}

/** How many of the rules pack.json lists are written in `.rerail`. */
export function rerailRuleCount(id: string): number {
  return listedRules(id).filter(rule => rule.document.endsWith(".rerail")).length;
}

/** Budget four ordinary cases for a pack's checks together, including its initial compile and port checks. */
export const PACK_CHECK_COST = 4;

/** Leave an unreadable document to check 1 rather than failing collection of every share. */
function ruleText(id: string, document: string): string {
  try {
    return readFileSync(join(PACKS, id, document), "utf8");
  } catch {
    return "";
  }
}

/**
 * Count the engine runs: one per .test in any part and two per example pair. In a single-worker run the rules
 * whose main document names Python took about three times as long per case as the rest, across all packs.
 */
export function rerailRuleCost(id: string, rule: ReturnType<typeof listedRules>[number]): number {
  const main = ruleText(id, rule.document);
  const documents = [main, ...(rule.parts ?? []).map(part => ruleText(id, part))];
  const tests = documents.reduce((sum, text) => sum + (text.match(/^[ \t]*\.test\b/gmu)?.length ?? 0), 0);
  const examples = rule.examples === undefined ? 0 : 2;
  return (tests + examples) * (/^\.language[ \t]+python\b/mu.test(main) ? 3 : 1);
}

/**
 * What one file validates of a pack: its id, the exact rule ids to declare as tests, and whether to assert the checks.
 */
export interface PackPart {
  readonly id: string;
  readonly rules: readonly string[];
  readonly checks: boolean;
}

/**
 * The parts of the packs with rules written in `.rerail` that file `file` (1 to `RERAIL_PACK_FILES`) validates: every
 * such rule, the packs in id order and each pack's in pack.json order, dealt to the files in turn, the deal running on
 * from one pack to the next; a pack's checks and its other rules go with its first `.rerail` rule. Each file so holds
 * about one file's share of every large pack, whatever its rules cost, and a pack that grows spreads over the files.
 */
export function rerailPackParts(file: number): PackPart[] {
  const parts: PackPart[] = [];
  let dealt = 0;
  for (const id of packs) {
    const listed = listedRules(id);
    const rerail = listed.filter(rule => rule.document.endsWith(".rerail")).map(rule => rule.id);
    const own = rerail.filter((_, at) => (dealt + at) % RERAIL_PACK_FILES === file - 1);
    if (own.length > 0) {
      const checks = dealt % RERAIL_PACK_FILES === file - 1;
      if (checks) own.push(...listed.filter(rule => !rule.document.endsWith(".rerail")).map(rule => rule.id));
      parts.push({ id, rules: own, checks });
    }
    dealt += rerail.length;
  }
  return parts;
}

/** Each of `ids` validated whole: `describe("pack <id>")`, a test per check and per rule pack.json lists. */
export function describePacks(ids: readonly string[]): void {
  describePackParts(ids.map(id => ({ id, rules: listedRules(id).map(rule => rule.id), checks: true })));
}

/** The results this part's tests assert. Only the part with the pack's checks needs a result for each check. */
type PartResult = Pick<PackValidation, "rules"> & Partial<Pick<PackValidation, "checks">>;

export function validatePart(directory: string, part: Pick<PackPart, "checks" | "rules">): Promise<PartResult> {
  const rerailRules = new Set(part.rules);
  if (!part.checks) return validateRerailRules(directory, rerailRules);
  return validatePack(directory, { fixtures: !FIXTURES_IN_CONFORMANCE, rerailRules });
}

/**
 * Each part validated: `describe("pack <id>")`, a test per check where the part holds the pack's checks, and a test per
 * rule pack.json lists that the part holds, in that order: its `.rerail` rules, and the pack's others with its checks.
 */
export function describePackParts(parts: readonly PackPart[]): void {
  describe.each(parts)("pack $id", ({ id, rules, checks }) => {
    let validation: Promise<PartResult> | undefined;
    const validated = (): Promise<PartResult> => (validation ??= validatePart(join(PACKS, id), { rules, checks }));

    if (checks) {
      it.each(PACK_CHECKS)("check $number: $name", { timeout: TIMEOUT }, async ({ name }) => {
        expect((await validated()).checks?.[name]).toEqual([]);
      });
    }

    test.for([...rules])("rule %s", { timeout: TIMEOUT }, async (ruleId, { skip }) => {
      const rule = (await validated()).rules.find(entry => entry.id === ruleId);
      if (rule?.status === "not-supported-yet") skip(`not supported yet: ${rule.reason}`);
      expect(rule?.status, rule?.reason).toBe("ok");
    });
  });
}
