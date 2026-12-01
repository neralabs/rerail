/**
 * The node pack's n/prefer-promises ports on a large test file. Their aliasing branches read every occurrence of a
 * callee's variable, once per call: on a file that calls imported and const functions thousands of times that was
 * quadratic, and both rules ran out of their utility budget on OpenMausBot's 14,000-line `server/index.test.ts`
 * (reporting nothing for the file). They now skip those branches where no program that runs could reach them.
 */
import { mkdir, mkdtemp, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { runRerailPolicies } from "../../../src/engine/rr/rr-runner.js";
import { packRulePolicies } from "../../support/engine/pack-rerail-rule.js";
import { removeFolder } from "../../support/platform/remove-folder.js";

const RULES = ["n-prefer-promises-fs", "n-prefer-promises-dns"];
const directories: string[] = [];
afterEach(async () => {
  await Promise.all(directories.splice(0).map((path) => removeFolder(path)));
});

/** A test file in the shape of a large suite, with the callback calls each port reports planted at its end. */
function largeTestFile(calls: number): { source: string; planted: string[] } {
  const lines = [
    'import { expect, it, vi } from "vitest";',
    'import { readFileSync } from "node:fs";',
    "const read = (path) => readFileSync(path, \"utf8\");",
    'it("reads", () => {',
    ...Array.from({ length: calls }, (_, index) => `  expect(read(vi.fn(${index}))).toBe(read("${index}"));`),
    "});",
  ];
  const planted = [
    'const fs = require("fs"); fs.readFile("a", () => {});',
    'const { writeFile } = require("node:fs"); writeFile("b", "", () => {});',
    'let alias; alias = require("fs"); alias.mkdir("c", () => {});',
    'const dns = require("dns"); dns.lookup("d", () => {});',
  ];
  const first = lines.length;
  return {
    source: [...lines, ...planted].join("\n") + "\n",
    planted: [
      `n-prefer-promises-fs:${first}`,
      `n-prefer-promises-fs:${first + 1}`,
      `n-prefer-promises-fs:${first + 2}`,
      `n-prefer-promises-dns:${first + 3}`,
    ],
  };
}

describe("the node pack's n/prefer-promises ports at scale", () => {
  it("finish on a large test file and report the callback calls planted in it", async () => {
    const root = await mkdtemp(join(tmpdir(), "rerail-node-scale-"));
    directories.push(root);
    // The planted calls read `require`, which the ports reach only in a CommonJS file (packs/node/README.md).
    await writeFile(join(root, "package.json"), '{ "type": "commonjs" }\n');
    await mkdir(join(root, "server"));
    const { source, planted } = largeTestFile(3_000);
    await writeFile(join(root, "server", "index.test.ts"), source);
    const outcome = await runRerailPolicies({ root, policies: RULES.flatMap(id => packRulePolicies("node", id)) });
    if (outcome.status !== "completed") throw new Error(`the run did not complete: ${JSON.stringify(outcome)}`);
    expect(outcome.failures).toEqual([]);
    expect(outcome.findings.map((finding) => `${finding.policy}:${finding.span?.startLine}`).toSorted()).toEqual(planted.toSorted());
  }, 120_000);
});
