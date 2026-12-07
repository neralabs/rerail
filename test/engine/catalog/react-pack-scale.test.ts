/**
 * The react pack over code without React. On a 1,600-file TypeScript checkout whose React was all in one folder, the
 * pack spent most of its time on the files without React: react-hooks-set-state-in-effect related every call of every
 * function to every `if` before it (`branch_after`), and the React Compiler's library climbed from every node of every
 * file to its function. A file without React now costs about what reading it costs, and a planted case beside it is
 * still reported.
 */
import { mkdir, mkdtemp, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { runRerailPolicies } from "../../../src/engine/rr/rr-runner.js";
import { packRulePolicies } from "../../support/engine/pack-rerail-rule.js";
import { removeFolder } from "../../support/platform/remove-folder.js";

const directories: string[] = [];
afterEach(async () => {
  await Promise.all(directories.splice(0).map(path => removeFolder(path)));
});

/** A function of `ifs` sequential `if (a) { f(i); }`, in a file without React. */
function manyBranches(ifs: number): string {
  const lines = ["export function check(a: boolean, f: (i: number) => void): void {"];
  for (let i = 0; i < ifs; i++) lines.push(`  if (a) { f(${i}); }`);
  return `${lines.join("\n")}\n}\n`;
}

const PLANTED = [
  'import { useEffect, useState } from "react";',
  "export function Counter() {",
  "  const [count, setCount] = useState(0);",
  "  useEffect(() => { setCount(1); }, []);",
  "  return <b>{count}</b>;",
  "}",
  "",
].join("\n");

describe("the react pack over code without React", () => {
  it("react-hooks-set-state-in-effect finishes on a function of thousands of branches and reports a planted case", async () => {
    const root = await mkdtemp(join(tmpdir(), "rerail-react-scale-"));
    directories.push(root);
    await mkdir(join(root, "src"));
    await writeFile(join(root, "src", "check.ts"), manyBranches(4_000));
    await writeFile(join(root, "src", "Counter.tsx"), PLANTED);
    // Before, the branches alone took over a minute on one thread; the run now ends in seconds.
    const outcome = await runRerailPolicies({
      root,
      policies: packRulePolicies("react", "react-hooks-set-state-in-effect"),
      deadlineMs: 40_000,
    });
    if (outcome.status !== "completed") throw new Error(`the run did not complete: ${JSON.stringify(outcome)}`);
    expect(outcome.failures).toEqual([]);
    expect(outcome.findings.map(finding => `${finding.path}:${finding.line}`)).toEqual(["src/Counter.tsx:4"]);
  }, 120_000);
});
