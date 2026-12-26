/**
 * The React pack's own practice rules (packs/react/conformance.json `own`) on the cases they were drafted and
 * reviewed with: each caught case must fire the rule and each passed case must not. Each case, one file at its path,
 * runs alone through the shipped `.rerail` rule, as the product runs it. They are pack test data, not in git:
 * packs/react/upstream/react-practice/<rule id>.cases.json, from that tool-pack's archive (`npm run fixtures:pull`),
 * as a draft's `cases` holds them. This file runs the first share of the rules, react-practice-rules-<n>.test.ts the
 * others (test/cli/support/react-practice-rules.ts).
 */
import { readdirSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { compareDeterministicStrings } from "../../src/engine/index.js";
import { expectCasesHold, own, REACT_PRACTICE_FILES, reactPracticeFileName, reactPracticeShare, TIMEOUT } from "./support/react-practice-rules.js";

describe("react pack practice rules on their cases", () => {
  it("lists rules", () => {
    expect(own.length).toBeGreaterThan(0);
  });

  it("fall, each once, to the files that share them, one for each share", () => {
    const files = readdirSync(new URL(".", import.meta.url)).filter(file => /^react-practice-rules(-\d+)?\.test\.ts$/u.test(file));
    const named = Array.from({ length: REACT_PRACTICE_FILES }, (_, at) => reactPracticeFileName(at + 1));
    expect(new Set(files)).toEqual(new Set(named));
    expect(named.flatMap(file => reactPracticeShare(new URL(file, import.meta.url).href)).sort(compareDeterministicStrings)).toEqual([...own].sort(compareDeterministicStrings));
  });

  it.each(reactPracticeShare(import.meta.url))("%s", { timeout: TIMEOUT }, expectCasesHold);
});
