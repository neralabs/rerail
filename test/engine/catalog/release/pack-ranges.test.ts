import { existsSync, globSync, readdirSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { expect, it, vi } from "vitest";
import { validatePackCoreRange } from "../../../../conformance/pack-validation.js";
import { fixturesPath, repositoryPath } from "../../../support/oracles.js";
import { PACKS, packs, TIMEOUT } from "../../support/pack-suite.js";

// Use the ordinary catalog tests' planned-language setup for the exemplar pack.
vi.mock("../../../../src/engine/code-rule/code-rule-language-registry.generated.js", async () =>
  (await import("../../support/exemplar-registry.js")).exemplarRegistryModule());
vi.mock("../../../../src/engine/native/native.js", async importOriginal =>
  (await import("../../support/exemplar-engine.js")).nativeRefusingExemplar(await importOriginal()));

const fixtures = fixturesPath("packs");
// A loose conformance sample has neither manifest. A pack missing one still needs to be checked.
const fixturePacks = readdirSync(fixtures, { withFileTypes: true })
  .filter(entry => entry.isDirectory())
  .map(entry => entry.name)
  .filter(id => existsSync(join(fixtures, id, "pack.json")) || existsSync(join(fixtures, id, "package.json")))
  .sort();

it("checks every real pack in the checkout", () => {
  const root = repositoryPath("packs");
  expect(resolve(PACKS)).toBe(root);
  expect(packs).not.toHaveLength(0);
  expect([...packs].sort()).toEqual(globSync("*/pack.json", { cwd: root }).map(dirname).sort());
});

it.each(packs)("pack %s supports the core versions it advertises", { timeout: TIMEOUT }, id => {
  expect(validatePackCoreRange(join(PACKS, id))).toEqual([]);
});

it.each(fixturePacks)("fixture pack %s supports the core versions it advertises", { timeout: TIMEOUT }, id => {
  expect(validatePackCoreRange(join(fixtures, id))).toEqual([]);
});
