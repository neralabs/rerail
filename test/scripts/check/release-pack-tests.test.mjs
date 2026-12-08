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

function bashArguments(stdout) {
  // Command substitution drops trailing LF bytes. mapfile -t splits only at LF.
  const args = stdout.split("\n");
  while (args.length > 1 && args.at(-1) === "") args.pop();
  return args;
}

it("finds the standalone core-range tests by import, not directory", ({ onTestFinished }) => {
  const result = select({
    "conformance/pack-validation.ts": `
      export function validatePackCoreRange() {}
      export function validatePack() {}
    `,
    "test/new/pack-validation.ts": "export function validatePackCoreRange() {}",
    "test/new/place/manifest.test.ts": 'import { validatePackCoreRange as validate } from "../../../conformance/pack-validation.js";',
    "test/new/shipped.spec.ts": 'import { validatePackCoreRange } from "../../conformance/pack-validation.ts";',
    "test/engine/catalog/packs-rerail/licences.test.ts": 'import { validatePack } from "../../../../conformance/pack-validation.js";',
    "test/new/same-name.test.ts": 'import { validatePackCoreRange } from "./pack-validation.js";',
    "test/new/comment.test.ts": '// import { validatePackCoreRange } from "../../conformance/pack-validation.js";',
    "test/new/types.test.ts": 'import type { validatePackCoreRange } from "../../conformance/pack-validation.js";',
    "test/new/support.ts": 'import { validatePackCoreRange } from "../../conformance/pack-validation.js";',
  }, onTestFinished);
  expect(result.status, result.stderr).toBe(0);
  expect(bashArguments(result.stdout).sort()).toEqual([
    "test/new/place/manifest.test.ts",
    "test/new/shipped.spec.ts",
  ]);
});

it("fails rather than supplying an empty filter that would run every unit test", ({ onTestFinished }) => {
  const result = select({
    "scripts/release/core.mjs": "export function nextCoreVersion() {}",
    "test/version.test.mjs": 'import { nextCoreVersion } from "../scripts/release/core.mjs";',
  }, onTestFinished);
  expect(result.status, result.stderr).not.toBeNull();
  expect(result.status, result.stderr).not.toBe(0);
  expect(result.stdout).toBe("");
  expect(result.stderr).toMatch(/\bERR_NO_RELEASE_PACK_TESTS\b/u);
});
