import { execFileSync } from "node:child_process";
import { mkdir, mkdtemp, realpath, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { runRerailPolicies } from "../../../../src/engine/rr/rr-runner.js";
import { PACK_RULE_TIMEOUT, packRulePolicies } from "../../../support/engine/pack-rerail-rule.js";
import { removeFolder } from "../../../support/platform/remove-folder.js";

// The JavaScript and TypeScript packs split ECMA files by type (their READMEs): a core ESLint port that
// typescript-eslint replaces runs on JavaScript files only, a typescript-eslint port on TypeScript files only.

const roots: string[] = [];
afterEach(async () => { await Promise.all(roots.splice(0).map(root => removeFolder(root))); });

async function directory(prefix: string): Promise<string> {
  const root = await realpath(await mkdtemp(join(tmpdir(), prefix)));
  roots.push(root);
  return root;
}

/**
 * The packs' own rules: ESLint's no-redeclare, default-param-last and max-params with their typescript-eslint twins,
 * and no-require-imports.
 */
const POLICIES = [
  ["javascript", "eslint-no-redeclare"],
  ["typescript", "typescript-eslint-no-redeclare"],
  ["typescript", "typescript-eslint-no-require-imports"],
  ["javascript", "eslint-default-param-last"],
  ["typescript", "typescript-eslint-default-param-last"],
  ["javascript", "eslint-max-params"],
  ["typescript", "typescript-eslint-max-params"],
].flatMap(([pack, id]) => packRulePolicies(pack!, id!));

/**
 * TS overloads redeclare nothing. A value sharing an interface's name is no redeclaration to TypeScript, but
 * typescript-eslint reports it: its declaration-merge exemption covers no type/value pair (its own fixture
 * no-redeclare/019.ts, a type alias and a const, is reported).
 * CommonJS files may `require`.
 * A JavaScript file's parameters are JavaScript's grammar (`assignment_pattern`, plain identifiers), not TypeScript's
 * (`required_parameter`): the core ports read them there, the typescript-eslint twins read TypeScript's.
 */
const FILES = {
  "src/queries.ts": "export function f(a: string): void;\nexport function f(a: number): void;\nexport function f(a: unknown) {}\n\nexport interface Shape { a: number }\nexport const Shape = { a: 1 };\n",
  "src/plain.js": "var x = 1;\nvar x = 2;\n",
  "src/a.ts": "const x = require('x');\nexport default x;\n",
  "jest.config.js": "const path = require(\"node:path\");\nmodule.exports = { rootDir: path.resolve(__dirname) };\n",
  "tool.cjs": "const path = require(\"node:path\");\nmodule.exports = path.sep;\n",
  "src/params.js": "export function f(a = 1, b) {}\nexport function g(a, b, c, d) {}\n",
  "src/params.ts": "export function f(a = 1, b: number) {}\nexport function g(a: number, b: number, c: number, d: number) {}\n",
};

async function repository(git: boolean): Promise<string> {
  const root = await directory("rerail-ecma-scope-");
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
  const outcome = await runRerailPolicies({ root, policies: POLICIES });
  if (outcome.status !== "completed") throw new Error(`the run did not complete: ${JSON.stringify(outcome)}`);
  const reported: Record<string, string[]> = {};
  for (const finding of outcome.findings) {
    (reported[finding.path] ??= []).push(`${finding.policy}/${finding.clause}:${(finding.span?.startLine ?? -1) + 1}`);
  }
  for (const path of Object.keys(reported)) reported[path]!.sort();
  return { status: outcome.status, reported, failures: outcome.failures.map(failure => `${failure.policy ?? ""} ${failure.message}`) };
}

describe("the JavaScript and TypeScript packs on one repository", { timeout: PACK_RULE_TIMEOUT }, () => {
  it.each([
    ["a Git checkout", true],
    ["a directory that is no Git checkout", false],
  ])("report each file only through the port for its type, in %s", async (_name, git) => {
    expect(await run(await repository(git))).toEqual({
      status: "completed",
      failures: [],
      reported: {
        "src/plain.js": ["eslint-no-redeclare/no_redeclare:2"],
        "src/params.js": ["eslint-default-param-last/default_param_last:1", "eslint-max-params/max_params:2"],
        "src/params.ts": ["typescript-eslint-default-param-last/default_param_last:1", "typescript-eslint-max-params/max_params:2"],
        "src/queries.ts": ["typescript-eslint-no-redeclare/no_redeclare:6"],
        "src/a.ts": ["typescript-eslint-no-require-imports/no_require_imports:1"],
      },
    });
  });
});
