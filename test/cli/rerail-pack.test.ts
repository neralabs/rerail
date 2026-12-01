/**
 * Every rule of the rerail pack (packs/rerail/) on the cases it was drafted and reviewed with: each caught case must
 * fire the rule and each passed case must not. Each case runs alone through the shipped `.rerail` rule, as the product
 * runs it: a file case is one file at its path in a checkout of its own; a tool-call case is one call. The cases are
 * in fixtures/rerail/<rule id>.cases.json, as a draft's `cases` holds them.
 */
import { readFileSync } from "node:fs";
import { z } from "zod";
import { describe, expect, it } from "vitest";
import { fixturesPath, repositoryPath } from "../support/oracles.js";
import { packRuleCaseResults } from "../support/engine/pack-rerail-rule.js";

/** A rule's cases each start the runner's child, a few at a time: a rule with a hundred cases takes minutes on a loaded machine. */
const TIMEOUT = 600_000;

const readJson = (path: string): unknown => JSON.parse(readFileSync(path, "utf8"));

const packSchema = z.looseObject({ rules: z.array(z.looseObject({ id: z.string() })) });
const { rules } = packSchema.parse(readJson(repositoryPath("packs", "rerail", "pack.json")));

describe("rerail pack rules on their cases", () => {
  it("lists rules", () => {
    expect(rules.length).toBeGreaterThan(0);
  });

  it.each(rules)("$id", { timeout: TIMEOUT }, async ({ id }) => {
    const results = await packRuleCaseResults("rerail", id, readJson(fixturesPath("rerail", `${id}.cases.json`)));

    expect(results.some(result => result.expected === "caught")).toBe(true);
    expect(results.some(result => result.expected === "passed")).toBe(true);
    expect(results.filter(result => !result.ok)).toEqual([]);
  });
});
