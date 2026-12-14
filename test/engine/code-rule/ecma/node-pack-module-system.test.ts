import { execFileSync } from "node:child_process";
import { mkdir, mkdtemp, realpath, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { runRerailPolicies } from "../../../../src/engine/rr/rr-runner.js";
import { PACK_RULE_TIMEOUT, packRulePolicies } from "../../../support/engine/pack-rerail-rule.js";
import { removeFolder } from "../../../support/platform/remove-folder.js";

// The Node pack's ports of eslint-plugin-n rules that read CommonJS's wrapper bindings (require, module, exports,
// __dirname, __filename) pin no sourceType, so each file keeps its own module system (packs/node/README.md), as the
// plugin's flat/mixed-esm-and-cjs config gives a CommonJS file flat/recommended-script and an ES module
// flat/recommended-module, which turns those names off.

const roots: string[] = [];
afterEach(async () => { await Promise.all(roots.splice(0).map(root => removeFolder(root))); });

async function directory(prefix: string): Promise<string> {
  const root = await realpath(await mkdtemp(join(tmpdir(), prefix)));
  roots.push(root);
  return root;
}

/** The pack's rules that pinned sourceType commonjs before each file kept its own module system. */
const RULES = [
  "n-exports-style", "n-global-require", "n-no-exports-assign", "n-no-path-concat", "n-prefer-global-buffer", "n-prefer-global-console",
  "n-prefer-global-process", "n-prefer-global-text-decoder", "n-prefer-global-text-encoder", "n-prefer-global-url-search-params",
  "n-prefer-global-url", "n-prefer-promises-dns", "n-prefer-promises-fs", "n-no-deprecated-api",
];

/** CommonJS code: each line is one rule's finding there. */
const COMMONJS_CODE = [
  "const { Buffer } = require(\"buffer\");",
  "const fs = require(\"fs\");",
  "fs.readFile(\"a\", () => {});",
  "function load() { return require(\"x\"); }",
  "exports.a = new Buffer(1);",
  "exports = {};",
  "module.exports = __dirname + \"/a\";",
  "",
].join("\n");

/**
 * The same code three times: under a package whose `type` is module (an ES module), under one whose `type` is
 * commonjs, and as a `.cjs` file inside the module package. And an ES module's own path, `import.meta.dirname`.
 */
const FILES = {
  "esm/package.json": "{ \"type\": \"module\" }\n",
  "esm/index.js": COMMONJS_CODE,
  "esm/tool.cjs": COMMONJS_CODE,
  "esm/meta.js": "export const path = import.meta.dirname + \"/a\";\n",
  "cjs/package.json": "{ \"type\": \"commonjs\" }\n",
  "cjs/index.js": COMMONJS_CODE,
};

async function repository(git: boolean): Promise<string> {
  const root = await directory("rerail-node-module-system-");
  for (const [path, text] of Object.entries(FILES)) {
    await mkdir(dirname(join(root, path)), { recursive: true });
    await writeFile(join(root, path), text);
  }
  if (git) {
    execFileSync("git", ["init", "--quiet"], { cwd: root });
    execFileSync("git", ["add", "--force", "--", ...Object.keys(FILES)], { cwd: root });
    execFileSync("git", ["-c", "user.name=Rerail", "-c", "user.email=rerail@local", "commit", "--quiet", "-m", "seed"], { cwd: root });
  }
  return root;
}

/** The rules run over `root` as the product runs them: each file's findings as `rule/violation:line`, and the failures. */
async function run(root: string) {
  const outcome = await runRerailPolicies({ root, policies: RULES.flatMap(id => packRulePolicies("node", id)) });
  if (outcome.status !== "completed") throw new Error(`the run did not complete: ${JSON.stringify(outcome)}`);
  const reported: Record<string, string[]> = {};
  for (const finding of outcome.findings) {
    (reported[finding.path] ??= []).push(`${finding.policy}/${finding.clause}:${(finding.span?.startLine ?? -1) + 1}`);
  }
  for (const path of Object.keys(reported)) reported[path]!.sort();
  return { status: outcome.status, reported, failures: outcome.failures.map(failure => `${failure.policy ?? ""} ${failure.message}`) };
}

/** What a CommonJS file running COMMONJS_CODE gets. */
const COMMONJS_FINDINGS = [
  "n-exports-style/exports_style:5",
  "n-exports-style/exports_style:6",
  "n-global-require/global_require:4",
  "n-no-deprecated-api/deprecated:5",
  "n-no-exports-assign/exports_assign:6",
  "n-no-path-concat/path_concat:7",
  "n-prefer-global-buffer/prefer_global:1",
  "n-prefer-promises-fs/prefer_promises:3",
];

describe("the Node pack's CommonJS-binding rules", { timeout: PACK_RULE_TIMEOUT }, () => {
  it.each([
    ["a Git checkout", true],
    ["a directory that is no Git checkout", false],
  ])("read require, exports and __dirname only in CommonJS files, in %s", async (_name, git) => {
    expect(await run(await repository(git))).toEqual({
      status: "completed",
      failures: [],
      reported: {
        // An ES module has no require, exports or __dirname: only global-require, which upstream reads by name, reports.
        "esm/index.js": ["n-global-require/global_require:4"],
        "esm/meta.js": ["n-no-path-concat/path_concat:1"],
        "esm/tool.cjs": COMMONJS_FINDINGS,
        "cjs/index.js": COMMONJS_FINDINGS,
      },
    });
  });
});
