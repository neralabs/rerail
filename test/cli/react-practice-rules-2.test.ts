/**
 * The second share of the React pack's own practice rules on their cases (test/cli/support/react-practice-rules.ts);
 * react-practice-rules.test.ts says what each case proves and runs the first.
 */
import { describe, it } from "vitest";
import { expectCasesHold, reactPracticeShare, TIMEOUT } from "./support/react-practice-rules.js";

describe("react pack practice rules on their cases", () => {
  it.each(reactPracticeShare(import.meta.url))("%s", { timeout: TIMEOUT }, expectCasesHold);
});
