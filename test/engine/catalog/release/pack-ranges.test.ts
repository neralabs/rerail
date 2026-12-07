import { join } from "node:path";
import { expect, it } from "vitest";
import { validatePackCoreRange } from "../../../../conformance/pack-validation.js";
import { fixturesPath } from "../../../support/oracles.js";
import { PACKS, packs, TIMEOUT } from "../../support/pack-suite.js";

const fixtures = fixturesPath("packs");
// These fixture packs validate with the real language registry. Exemplar uses a test-only language.
const fixturePacks = ["empty", "eslint-port", "rr-parts", "rr-sample", "rr-tool-calls", "valid"];

it.each(packs)("pack %s supports the core versions it advertises", { timeout: TIMEOUT }, id => {
  expect(validatePackCoreRange(join(PACKS, id))).toEqual([]);
});

it.each(fixturePacks)("fixture pack %s supports the core versions it advertises", { timeout: TIMEOUT }, id => {
  expect(validatePackCoreRange(join(fixtures, id))).toEqual([]);
});
