/**
 * The react pack over code without React. On a 1,600-file TypeScript checkout whose React was all in one folder, the
 * pack spent most of its time on the files without React: react-hooks-set-state-in-effect related every call of every
 * function to every `if` before it (`branch_after`), the React Compiler's library climbed from every node of every
 * file to its function, and the class-component library climbed from every node to its function component
 * (`parent_component`), quadratic in the file's depth. The Rules of Hooks paired every two nodes of every file to
 * order a Hook call after an earlier `return` (`hook_before`): 17 s and 1.8 GB for a 1,000-line file. A file without
 * React now costs about what reading it costs, and a planted case beside it is still reported.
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

/** A call of a Hook after a `return` that skips it, and one inside a `try` after a call that may throw into the catch. */
const HOOK_AFTER_EXIT = [
  'import { useState } from "react";',
  "export function Counter({ hidden }: { hidden: boolean }) {",
  "  if (hidden) return null;",
  "  const [count] = useState(0);",
  "  return <b>{count}</b>;",
  "}",
  "export function useLoaded(load: () => void) {",
  "  try { load(); useState(1); } catch {}",
  "}",
  "",
].join("\n");

const PLANTED = [
  'import { useEffect, useState } from "react";',
  "export function Counter() {",
  "  const [count, setCount] = useState(0);",
  "  useEffect(() => { setCount(1); }, []);",
  "  return <b>{count}</b>;",
  "}",
  "",
].join("\n");

/** A function returning a call nested `depth` deep: `f(f(f(…1)))`, in a file without React. */
function deepCall(depth: number): string {
  return `export function deep(f: (x: number) => number): number {\n  return ${"f(".repeat(depth)}1${")".repeat(depth)};\n}\n`;
}

const MUTATED = [
  'import { Component } from "react";',
  "export class Counter extends Component {",
  "  bump() { this.state.count = 1; }",
  "  render() { return null; }",
  "}",
  "export function Hello(this: { state: { n: number } }) {",
  "  this.state.n = 1;",
  "  return <div />;",
  "}",
  "",
].join("\n");

describe("the react pack over code without React", () => {
  it("react-hooks-rules-of-hooks finishes on a function of thousands of branches and reports the planted Hooks", async () => {
    const root = await mkdtemp(join(tmpdir(), "rerail-react-scale-"));
    directories.push(root);
    await mkdir(join(root, "src"));
    await writeFile(join(root, "src", "check.ts"), manyBranches(4_000));
    await writeFile(join(root, "src", "Counter.tsx"), HOOK_AFTER_EXIT);
    // Before, the pairs of the branches' nodes alone ran past the deadline; the run now ends in seconds.
    const outcome = await runRerailPolicies({
      root,
      policies: packRulePolicies("react", "react-hooks-rules-of-hooks"),
      deadlineMs: 40_000,
    });
    if (outcome.status !== "completed") throw new Error(`the run did not complete: ${JSON.stringify(outcome)}`);
    expect(outcome.failures).toEqual([]);
    expect(outcome.findings.map(finding => `${finding.path}:${finding.line}`)).toEqual(["src/Counter.tsx:4", "src/Counter.tsx:8"]);
  }, 120_000);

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

  it("react-no-direct-mutation-state finishes on a call nested thousands deep and reports the planted cases", async () => {
    const root = await mkdtemp(join(tmpdir(), "rerail-react-scale-"));
    directories.push(root);
    await mkdir(join(root, "src"));
    await writeFile(join(root, "src", "deep.ts"), deepCall(6_000));
    await writeFile(join(root, "src", "Counter.tsx"), MUTATED);
    // Before, the climb from every node of the deep file took a minute and 7 GB on one thread; it now starts only
    // inside a function component.
    const outcome = await runRerailPolicies({
      root,
      policies: packRulePolicies("react", "react-no-direct-mutation-state"),
      deadlineMs: 40_000,
    });
    if (outcome.status !== "completed") throw new Error(`the run did not complete: ${JSON.stringify(outcome)}`);
    expect(outcome.failures).toEqual([]);
    expect(outcome.findings.map(finding => `${finding.path}:${finding.line}`)).toEqual(["src/Counter.tsx:3", "src/Counter.tsx:7"]);
  }, 120_000);
});
