/**
 * The React pack's own practice rules (packs/react/conformance.json `own`) on the cases they were drafted and
 * reviewed with: each caught case must fire the rule and each passed case must not. Each case, one file at its path,
 * runs alone through the shipped `.rerail` rule, as the product runs it. They are pack test data, not in git:
 * packs/react/upstream/react-practice/<rule id>.cases.json, from that tool-pack's archive (`npm run fixtures:pull`),
 * as a draft's `cases` holds them. Run both shares with `npx vitest run test/cli/react-practice-rules`.
 */
import { readdirSync } from "node:fs";
import { basename } from "node:path";
import { pathToFileURL } from "node:url";
import { describe, expect, it } from "vitest";
import { compareDeterministicStrings } from "../../src/engine/index.js";
import { expectCasesHold, own, REACT_PRACTICE_FILES, reactPracticeFileName, reactPracticeShare, TIMEOUT } from "./support/react-practice-rules.js";

// Both files run this suite. Vitest names the file it collected, whereas import.meta.url always names this module.
const file = expect.getState().testPath;
if (file === undefined) throw new Error("No test file for the React practice rules");

describe("react pack practice rules on their cases", () => {
  if (basename(file) === reactPracticeFileName(1)) {
    it("lists rules", () => {
      expect(own.length).toBeGreaterThan(0);
    });

    it("fall, each once, to the files that share them, one for each share", () => {
      const files = readdirSync(new URL(".", import.meta.url)).filter(name => /^react-practice-rules(-\d+)?\.test\.ts$/u.test(name));
      const named = Array.from({ length: REACT_PRACTICE_FILES }, (_, at) => reactPracticeFileName(at + 1));
      expect(new Set(files)).toEqual(new Set(named));
      expect(named.flatMap(name => reactPracticeShare(new URL(name, import.meta.url).href)).sort(compareDeterministicStrings)).toEqual([...own].sort(compareDeterministicStrings));
    });
  }

  it.each(reactPracticeShare(pathToFileURL(file).href))("%s", { timeout: TIMEOUT }, expectCasesHold);
});
