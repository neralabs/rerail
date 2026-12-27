/**
 * The React pack's own practice rules (packs/react/conformance.json `own`) on the cases they were drafted and
 * reviewed with, split over `REACT_PRACTICE_FILES` test files (test/cli/react-practice-rules.test.ts, then
 * react-practice-rules-<n>.test.ts) by their order in `own`, so that CI's shards run them side by side: one file's cases
 * run one after another, and each rule takes tens of seconds.
 */
import { readFileSync } from "node:fs";
import { expect } from "vitest";
import { z } from "zod";
import { requirePackFixture } from "../../../scripts/s3/pack-fixtures.mjs";
import { packRuleCaseResults } from "../../support/engine/pack-rerail-rule.js";
import { repositoryPath } from "../../support/oracles.js";
import { fileShare } from "../../support/shards/file-share.js";

/** A rule's cases each start the runner's child, a few at a time: a rule with many cases takes minutes on a loaded machine. */
export const TIMEOUT = 600_000;

/** How many test files run the practice rules' cases. */
export const REACT_PRACTICE_FILES = 2;

/** File `n`'s name: the first keeps the name the docs give the suite. */
export const reactPracticeFileName = (n: number): string => (n === 1 ? "react-practice-rules.test.ts" : `react-practice-rules-${n}.test.ts`);

const readJson = (path: string): unknown => JSON.parse(readFileSync(path, "utf8"));

export const { own } = z.looseObject({ own: z.array(z.string()) }).parse(readJson(repositoryPath("packs", "react", "conformance.json")));

/** The rules file `n`, the one at `url` (its `import.meta.url`), runs: those of `own` at an index `i` with `i % REACT_PRACTICE_FILES === n - 1`. */
export function reactPracticeShare(url: string): string[] {
  const n = fileShare(url, REACT_PRACTICE_FILES, reactPracticeFileName);
  return own.filter((_, at) => at % REACT_PRACTICE_FILES === n - 1);
}

/** Rule `id` on its cases: each caught case fires it and each passed case does not. */
export async function expectCasesHold(id: string): Promise<void> {
  const cases = readJson(requirePackFixture(repositoryPath("packs", "react", "upstream", "react-practice", `${id}.cases.json`)));
  const results = await packRuleCaseResults("react", id, cases);

  expect(results.some(result => result.expected === "caught")).toBe(true);
  expect(results.some(result => result.expected === "passed")).toBe(true);
  expect(results.filter(result => !result.ok)).toEqual([]);
}
