/**
 * The React pack's own practice rules (packs/react/conformance.json `own`) on the cases they were drafted and
 * reviewed with: each caught case must fire the rule and each passed case must not. Each case, one file at its path,
 * runs alone through the shipped `.rerail` rule, as the product runs it. They are pack test data, not in git:
 * packs/react/upstream/react-practice/<rule id>.cases.json, from that tool-pack's archive (`npm run fixtures:pull`),
 * as a draft's `cases` holds them.
 */
import { readFileSync } from "node:fs";
import { z } from "zod";
import { describe, expect, it } from "vitest";
import { requirePackFixture } from "../../scripts/s3/pack-fixtures.mjs";
import { repositoryPath } from "../support/oracles.js";
import { packRuleCaseResults } from "../support/engine/pack-rerail-rule.js";

/** A rule's cases each start the runner's child, a few at a time: a rule with many cases takes minutes on a loaded machine. */
const TIMEOUT = 600_000;

const readJson = (path: string): unknown => JSON.parse(readFileSync(path, "utf8"));

const { own } = z.looseObject({ own: z.array(z.string()) }).parse(readJson(repositoryPath("packs", "react", "conformance.json")));

describe("react pack practice rules on their cases", () => {
  it("lists rules", () => {
    expect(own.length).toBeGreaterThan(0);
  });

  it.each(own)("%s", { timeout: TIMEOUT }, async id => {
    const cases = readJson(requirePackFixture(repositoryPath("packs", "react", "upstream", "react-practice", `${id}.cases.json`)));
    const results = await packRuleCaseResults("react", id, cases);

    expect(results.some(result => result.expected === "caught")).toBe(true);
    expect(results.some(result => result.expected === "passed")).toBe(true);
    expect(results.filter(result => !result.ok)).toEqual([]);
  });
});
