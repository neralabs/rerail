import { copyFileSync, cpSync, existsSync, globSync, mkdtempSync, readdirSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { expect, it, vi } from "vitest";
import { validatePackCoreRange } from "../../../../conformance/pack-validation.js";
import { fixturesPath, repositoryPath } from "../../../support/oracles.js";
import { removeFolderSync } from "../../../support/platform/remove-folder.js";
import { PACKS, packs, TIMEOUT } from "../../support/pack-suite.js";

const fixtures = fixturesPath("packs");
const exemplar = "exemplar";
const exemplarPack = join(fixtures, exemplar);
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

it("rejects the exemplar pack with the production core", { timeout: TIMEOUT }, () => {
  expect(validatePackCoreRange(exemplarPack)).not.toEqual([]);
});

it.each(fixturePacks.filter(id => id !== exemplar))("fixture pack %s supports the core versions it advertises", { timeout: TIMEOUT }, id => {
  expect(validatePackCoreRange(join(fixtures, id))).toEqual([]);
});

it("fixture pack rr-curly rejects a stale peer range", { timeout: TIMEOUT }, ({ onTestFinished }) => {
  const root = mkdtempSync(join(tmpdir(), "release-pack-range-"));
  onTestFinished(() => removeFolderSync(root));
  const source = join(fixtures, "rr-curly");
  const pack = join(root, "rr-curly");
  cpSync(source, pack, { recursive: true });
  copyFileSync(join(source, "package.stale.json"), join(pack, "package.json"));

  expect(validatePackCoreRange(pack)).toContainEqual(expect.stringContaining("admits Rerail older than 0.2.3"));
});

it("fixture pack exemplar supports the core versions it advertises", { timeout: TIMEOUT }, async () => {
  // Reload the validator with the test-only language for this fixture alone.
  vi.resetModules();
  vi.doMock("../../../../src/engine/code-rule/code-rule-language-registry.generated.js", async () =>
    (await import("../../support/exemplar-registry.js")).exemplarRegistryModule());
  vi.doMock("../../../../src/engine/native/native.js", async importOriginal =>
    (await import("../../support/exemplar-engine.js")).nativeRefusingExemplar(await importOriginal()));
  try {
    const { validatePackCoreRange: validateExemplar } = await import("../../../../conformance/pack-validation.js");
    expect(validateExemplar(exemplarPack)).toEqual([]);
  } finally {
    vi.doUnmock("../../../../src/engine/code-rule/code-rule-language-registry.generated.js");
    vi.doUnmock("../../../../src/engine/native/native.js");
    vi.resetModules();
  }
});
