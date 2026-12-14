import { execFileSync, spawnSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { delimiter, dirname, join } from "node:path";
import { expect, it } from "vitest";
import { parse } from "yaml";
import { removeFolderSync } from "../../support/platform/remove-folder.ts";

const selectorPath = "scripts/check/ci/release-pack-tests.mjs";
const selector = new URL(`../../../${selectorPath}`, import.meta.url);
const workflow = new URL("../../../.github/workflows/ci.yml", import.meta.url);
const recordedArgs = "test-arguments";

function checkout(files, cleanup) {
  const cwd = mkdtempSync(join(tmpdir(), "release-pack-tests-"));
  cleanup(() => removeFolderSync(cwd));
  execFileSync("git", ["init", "--quiet"], { cwd });
  for (const [file, text] of Object.entries(files)) {
    const path = join(cwd, file);
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, text);
  }
  execFileSync("git", ["add", "--", "."], { cwd });
  return cwd;
}

function releaseShell(cwd) {
  if (process.platform !== "win32") return "bash";
  // Git for Windows keeps Bash in bin/ and Git's helper programs in <build>/libexec/git-core/.
  const execPath = execFileSync("git", ["--exec-path"], { cwd, encoding: "utf8" }).trim();
  return join(execPath, "..", "..", "..", "bin", "bash.exe");
}

function runsSelector({ run = "", env = {} }) {
  if (run.includes(selectorPath)) return true;
  // A selector path in env identifies the step only if its command references that variable.
  for (const [, braced, bare] of run.matchAll(/\$(?:\{([A-Za-z_]\w*)\}|([A-Za-z_]\w*))/gu)) {
    if (String(env[braced ?? bare]).includes(selectorPath)) return true;
  }
  return false;
}

function runReleaseTests(cwd) {
  const { jobs } = parse(readFileSync(workflow, "utf8"));
  const steps = jobs["release-pack-validation"].steps;
  const step = steps.find(({ id }) => id === "pack-core-range-tests") ?? steps.find(runsSelector);
  expect(step, "Release must run the pack test selector").toBeDefined();

  // Load the checkout's real selector, including its dependencies, with the fixture repository as its cwd.
  const script = join(cwd, selectorPath);
  mkdirSync(dirname(script), { recursive: true });
  writeFileSync(script, `import ${JSON.stringify(selector.href)};\n`);
  // Let npm parse the command and record only the arguments it forwards to the test script.
  writeFileSync(join(cwd, "package.json"), JSON.stringify({ private: true, scripts: { test: "node record-args.cjs" } }));
  writeFileSync(join(cwd, "record-args.cjs"), `
    const { appendFileSync } = require("node:fs");
    appendFileSync(${JSON.stringify(recordedArgs)}, process.argv.slice(2).map(file => file + "\\0").join(""));
  `);

  return spawnSync(releaseShell(cwd), ["--noprofile", "--norc", "-e", "-o", "pipefail", "-s"], {
    cwd, encoding: "utf8", input: step.run,
    env: {
      ...process.env,
      PATH: [dirname(process.execPath), process.env.PATH].join(delimiter),
      npm_config_cache: join(cwd, ".npm"),
      npm_config_offline: "true",
      ...step.env,
    },
  });
}

it("passes every standalone core-range test selected by import to npm", ({ onTestFinished }) => {
  const cwd = checkout({
    "conformance/pack-validation.ts": `
      export function validatePackCoreRange() {}
      export function validatePack() {}
    `,
    "test/new/pack-validation.ts": "export function validatePackCoreRange() {}",
    "test/new/place/pack manifest.test.ts": 'import { validatePackCoreRange as validate } from "../../../conformance/pack-validation.js";',
    "test/new/shipped.spec.ts": 'import { validatePackCoreRange } from "../../conformance/pack-validation.ts";',
    "test/engine/catalog/packs-rerail/licences.test.ts": 'import { validatePack } from "../../../../conformance/pack-validation.js";',
    "test/new/same-name.test.ts": 'import { validatePackCoreRange } from "./pack-validation.js";',
    "test/new/comment.test.ts": '// import { validatePackCoreRange } from "../../conformance/pack-validation.js";',
    "test/new/types.test.ts": 'import type { validatePackCoreRange } from "../../conformance/pack-validation.js";',
    "test/new/support.ts": 'import { validatePackCoreRange } from "../../conformance/pack-validation.js";',
  }, onTestFinished);
  const result = runReleaseTests(cwd);
  expect(result.status, result.error?.message ?? result.stderr).toBe(0);
  const files = readFileSync(join(cwd, recordedArgs), "utf8").split("\0").slice(0, -1);
  expect(files.sort()).toEqual(["test/new/place/pack manifest.test.ts", "test/new/shipped.spec.ts"]);
});

it("fails rather than supplying an empty filter that would run every unit test", ({ onTestFinished }) => {
  const cwd = checkout({
    "scripts/release/core.mjs": "export function nextCoreVersion() {}",
    "test/version.test.mjs": 'import { nextCoreVersion } from "../scripts/release/core.mjs";',
  }, onTestFinished);
  const result = runReleaseTests(cwd);
  expect(existsSync(join(cwd, recordedArgs))).toBe(false);
  expect(result.status, result.error?.message ?? result.stderr).not.toBeNull();
  expect(result.status, result.stderr).not.toBe(0);
  expect(result.stderr).toMatch(/\bERR_NO_RELEASE_PACK_TESTS\b/u);
});
