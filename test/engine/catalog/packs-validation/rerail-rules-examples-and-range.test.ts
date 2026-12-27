/**
 * `validatePack` tests for rules written in `.rerail`: example/test-block failures and check 5 core-version range gating.
 */
import { readFileSync, unlinkSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it, vi } from "vitest";
import { z } from "zod";
import { PACK_CHECKS, validatePack, type PackCheckName } from "../../../../conformance/pack-validation.js";
import { RERAIL_DOCUMENTS_SINCE } from "../../../../scripts/release/core.mjs";
import { checksWork, listedRules, PACKS, packs, RERAIL_PACK_FILES, rerailPackParts, rerailRuleCost, ruleWork, TIMEOUT, validatePart } from "../../support/pack-suite.js";
import { ASSERT, editEntry, editJson, editRule, examples, failing, FIXTURES, fixturePackCopies, PASSES, UNPARSED } from "./support/rerail-pack-helpers.js";

vi.mock("../../../../src/engine/code-rule/code-rule-language-registry.generated.js", async () =>
  (await import("../../support/exemplar-registry.js")).exemplarRegistryModule());
vi.mock("../../../../src/engine/native/native.js", async importOriginal =>
  (await import("../../support/exemplar-engine.js")).nativeRefusingExemplar(await importOriginal()));

it("gives no pack file more estimated work than the lightest one, but for the last rule it took, and no free rule but with the checks", () => {
  // Priced from what each file runs, not from the table the deal reads.
  const shares = Array.from({ length: RERAIL_PACK_FILES }, (_, at) => rerailPackParts(at + 1).flatMap(({ id, rules, checks }) => {
    const costs = listedRules(id).filter(rule => rule.document.endsWith(".rerail") && rules.includes(rule.id)).map(rule => ruleWork(id, rule));
    expect(checks || !costs.includes(0), id).toBe(true);
    return costs.map((cost, first) => (checks && first === 0 ? cost + checksWork(id) : cost)).filter(cost => cost > 0);
  }));
  const work = (costs: readonly number[]): number => costs.reduce((sum, cost) => sum + cost, 0);
  // Heaviest first, each file was the lightest when it took its last and lightest rule. The same costs added in another
  // order differ in their last digits.
  const lightest = Math.min(...shares.map(work)) + 1e-6;
  for (const share of shares) expect(work(share) - Math.min(...share)).toBeLessThanOrEqual(lightest);
});

it("estimates a rule by the tests in all its documents and its example pair, more for a Python rule", () => {
  const rule = ".policy a\n.language rr\n.test cases exactly\n";
  const python = ".policy a\n.language python\n.test cases exactly\n";
  const cost = rerailRuleCost([rule], false);
  expect(cost).toBeGreaterThan(0);
  expect(rerailRuleCost([rule, "  .test more\n.test again\n# no .test here\n"], false)).toBe(3 * cost);
  expect(rerailRuleCost([`${rule}  .language python\n.end\n`], false)).toBe(cost);
  const pair = rerailRuleCost([rule], true) - cost;
  expect(pair).toBeGreaterThan(0);
  expect(rerailRuleCost([python], false)).toBeGreaterThan(cost);
  expect(rerailRuleCost([python], true) - rerailRuleCost([python], false)).toBeGreaterThan(pair);
  expect(rerailRuleCost([rule, python], false)).toBe(2 * cost);
});

it("reads a listed rule's work from its documents and example pair, and a pack's checks from its rules", () => {
  for (const id of packs) {
    for (const rule of listedRules(id).filter(listed => listed.document.endsWith(".rerail"))) {
      const documents = [rule.document, ...(rule.parts ?? [])].map(document => readFileSync(join(PACKS, id, document), "utf8"));
      expect(ruleWork(id, rule), rule.id).toBe(rerailRuleCost(documents, rule.examples !== undefined));
    }
  }
  expect(ruleWork("python", { id: "gone", document: "rules/gone.rerail" })).toBe(0);
  expect(checksWork("python")).toBeGreaterThan(checksWork("rerail"));
});

describe("validatePack", () => {
  const changed = fixturePackCopies();

  describe("rules written in .rerail", () => {
    const print = "rr-sample-print-call";
    const reason = "rr-sample-assert: the caught example (src/a.py) produces no A001 finding";
    const twoRules = (): string => changed("rr-sample", directory => {
      editJson(join(directory, "pack.json"), pack => ({ ...pack, rules: z.array(z.unknown()).parse(pack.rules).slice(0, 2) }));
      unlinkSync(join(directory, "rules", "rr-sample-deprecated-call.rerail"));
      editEntry(ASSERT, examples(PASSES, PASSES))(directory);
    });

    it("reports each pack check once and the other part's failure on its rule", { timeout: TIMEOUT }, async () => {
      const directory = twoRules();
      const owner = await validatePart(directory, { checks: true, rules: [print] });
      const other = await validatePart(directory, { checks: false, rules: [ASSERT] });
      expect([owner, other].flatMap(part => Object.keys(part.checks ?? {}))).toEqual(PACK_CHECKS.map(check => check.name));
      expect(other.rules).toEqual([{ id: ASSERT, document: `rules/${ASSERT}.rerail`, status: "failed", reason }]);
    });

    it.each([
      { selected: "only assert", options: { rerailRules: new Set([ASSERT]) }, fails: true },
      { selected: "only print", options: { rerailRules: new Set([print]) }, fails: false },
      { selected: "none", options: { rerailRules: new Set<string>() }, fails: false },
      { selected: "all by default", options: {}, fails: true },
    ])("checks the caught example for the selected rules: $selected", { timeout: TIMEOUT }, async ({ options, fails }) => {
      const result = await validatePack(twoRules(), options);
      expect(failing(result)).toEqual(fails ? { examples: [reason] } : {});
      expect(result.rules.map(rule => [rule.id, rule.status, rule.reason])).toEqual([
        [ASSERT, fails ? "failed" : "ok", fails ? reason : undefined], [print, "ok", undefined],
      ]);
      expect(result.pass).toBe(!fails);
    });

    const rerailCases: [string, (directory: string) => void, Partial<Record<PackCheckName, unknown[]>>][] = [
      [
        "a caught example whose only finding is in a file it is read with",
        editEntry(ASSERT, examples({ ...PASSES, with: [{ path: "src/b.py", text: "assert x\n" }] }, PASSES)),
        { examples: ["rr-sample-assert: the caught example (src/a.py) produces no A001 finding"] },
      ],
      [
        "a passes example the rule catches",
        editEntry(ASSERT, examples({ path: "src/a.py", text: "assert x\n" }, { path: "src/a.py", text: "assert y\n" })),
        { examples: ["rr-sample-assert: the passes example (src/a.py) produces A001"] },
      ],
      [
        "an example outside the rule's scope",
        editEntry(ASSERT, examples({ path: "src/a.js", text: "assert x\n" }, PASSES)),
        { examples: ["rr-sample-assert: the caught example's path src/a.js is outside the rule's scope"] },
      ],
      [
        "a .test block that fails",
        editRule(ASSERT, text => text.replace('.expect A001 at "app/views.py":2', '.expect A001 at "app/views.py":3')),
        { examples: [expect.stringMatching(/^rr-sample-assert: its \.test asserts_are_reported \(line \d+\) fails: \S/u)] },
      ],
      [
        "an example read with its own file",
        editEntry(ASSERT, examples({ path: "src/a.py", text: "assert x\n", with: [{ path: "./src/a.py", text: "x = 1\n" }] }, PASSES)),
        { rules: [expect.stringContaining("is the example's own path")], proof: [UNPARSED], examples: [UNPARSED] },
      ],
      [
        "an example read with a file outside its repository",
        editEntry(ASSERT, examples({ path: "src/a.py", text: "assert x\n", with: [{ path: "../b.py", text: "x = 1\n" }] }, PASSES)),
        { rules: [expect.stringContaining("must stay inside the example's repository")], proof: [UNPARSED], examples: [UNPARSED] },
      ],
      [
        "an example whose own file is outside its repository",
        editEntry(ASSERT, examples({ path: "../../a.py", text: "assert x\n" }, PASSES)),
        { rules: [expect.stringContaining("must stay inside the example's repository")], proof: [UNPARSED], examples: [UNPARSED] },
      ],
    ];

    it.each(rerailCases)("fails %s", { timeout: TIMEOUT }, async (_name, change, expected) => {
      const validation = await validatePack(changed("rr-sample", change));
      expect(failing(validation)).toEqual(expected);
      expect(validation.pass).toBe(false);
    });

    // Check 5 judges the core range at core's version: the repository's own unless a case passes one, which the Release
    // pull request moves when it bumps core. The fixture's range starts at RERAIL_DOCUMENTS_SINCE, so check 5 passes it
    // at any version; these cases pass the version on each side of that release, so a bump changes none of them.
    const refusal = `package.json: the core range >=0.1.0-0 admits Rerail older than ${RERAIL_DOCUMENTS_SINCE}, which reads no rule written in .rerail (rr-sample-assert, rr-sample-print-call, rr-sample-deprecated-call); raise it to >=${RERAIL_DOCUMENTS_SINCE}-0`;
    /** A copy of the fixture whose core range admits every core, as a pack's did before it shipped a .rerail rule. */
    const admittingOlderCores = (): string =>
      changed("rr-sample", directory => editJson(join(directory, "package.json"), manifest => ({ ...manifest, peerDependencies: { "@neralabs/rerail": ">=0.1.0-0" } })));
    const fixture = (): string => join(FIXTURES, "rr-sample");
    const coreRangeCases: [string, () => string, string, Partial<Record<PackCheckName, string[]>>][] = [
      ["passes a range admitting older cores while core is before the release that first reads .rerail rules", admittingOlderCores, "0.2.0", {}],
      ["fails that range once core is at that release", admittingOlderCores, RERAIL_DOCUMENTS_SINCE, { package: [refusal] }],
      ["fails it at a later release too", admittingOlderCores, "1.0.0", { package: [refusal] }],
      ["passes the fixture's own range at that release", fixture, RERAIL_DOCUMENTS_SINCE, {}],
      ["passes the fixture's own range at a later release", fixture, "1.0.0", {}],
    ];

    it.each(coreRangeCases)("check 5 %s", { timeout: TIMEOUT }, async (_name, directory, coreVersion, expected) => {
      expect(failing(await validatePack(directory(), { coreVersion }))).toEqual(expected);
    });
  });
});
