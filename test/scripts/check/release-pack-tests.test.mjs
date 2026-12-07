import { execFileSync, spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { expect, it } from "vitest";
import { removeFolderSync } from "../../support/platform/remove-folder.ts";

const selector = fileURLToPath(new URL("../../../scripts/check/ci/release-pack-tests.mjs", import.meta.url));

function select(files, cleanup) {
  const cwd = mkdtempSync(join(tmpdir(), "release-pack-tests-"));
  cleanup(() => removeFolderSync(cwd));
  execFileSync("git", ["init", "--quiet"], { cwd });
  for (const [file, text] of Object.entries(files)) {
    const path = join(cwd, file);
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, text);
  }
  execFileSync("git", ["add", "--", "."], { cwd });
  return spawnSync(process.execPath, [selector], { cwd, encoding: "utf8" });
}

it("finds new tests by the pack checks they import, not their directories", ({ onTestFinished }) => {
  const result = select({
    "conformance/pack-validation.ts": `
      export function validatePack() {}
      export function statedCoreRangeFailure() {}
      export function rerailSuppressionGaps() {}
    `,
    "scripts/release/core.mjs": "export function admitsRefusingCore() {}",
    "test/engine/support/pack-suite.ts": "export function describePacks() {}",
    "test/new/pack-validation.ts": "export function validatePack() {}",
    "test/new/place/manifest.test.ts": 'import { validatePack as validate } from "../../../conformance/pack-validation.js";',
    "test/new/shipped.spec.ts": 'import { describePacks } from "../engine/support/pack-suite.js";',
    "test/new/predicate.test.mjs": 'import { admitsRefusingCore } from "../../scripts/release/core.mjs";',
    "test/new/floor.test.ts": 'import { statedCoreRangeFailure } from "../../conformance/pack-validation.js";',
    "test/new/unrelated.test.ts": 'import { rerailSuppressionGaps } from "../../conformance/pack-validation.js";',
    "test/new/same-name.test.ts": 'import { validatePack } from "./pack-validation.js";',
    "test/new/comment.test.ts": '// import { validatePack } from "../../conformance/pack-validation.js";',
    "test/new/types.test.ts": 'import type { validatePack } from "../../conformance/pack-validation.js";',
    "test/new/support.ts": 'import { validatePack } from "../../conformance/pack-validation.js";',
  }, onTestFinished);
  expect(result.status, result.stderr).toBe(0);
  expect(result.stdout.trimEnd().split(/\r?\n/u).sort()).toEqual([
    "test/new/floor.test.ts",
    "test/new/place/manifest.test.ts",
    "test/new/predicate.test.mjs",
    "test/new/shipped.spec.ts",
  ]);
});

it("fails rather than supplying an empty filter that would run every unit test", ({ onTestFinished }) => {
  const result = select({
    "scripts/release/core.mjs": "export function nextCoreVersion() {}",
    "test/version.test.mjs": 'import { nextCoreVersion } from "../scripts/release/core.mjs";',
  }, onTestFinished);
  expect(result.status).toBe(1);
  expect(result.stdout).toBe("");
  expect(result.stderr).toMatch(/(?=.*\bpack range tests?\b)(?=.*\b(?:no|none|zero|0|empty)\b)/iu);
});
