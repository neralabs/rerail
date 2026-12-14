/** F707 must tell the agent how to fix a misplaced bare handler, rather than only reporting it. */
import { expect, it } from "vitest";
import { PACK_RULE_TIMEOUT, packRuleFindings } from "../../../support/engine/pack-rerail-rule.js";

it("explains the required order of bare and typed handlers", { timeout: PACK_RULE_TIMEOUT }, async () => {
  const source = "try:\n    run()\nexcept:\n    recover()\nexcept ValueError:\n    fallback()\n";
  const findings = await packRuleFindings("python", "ruff-f707-default-except-not-last", [{ path: "src/handlers.py", source }]);
  expect(findings).toHaveLength(1);
  expect(findings[0]?.message).toMatch(/move.*bare.*except.*after/i);
  expect(findings[0]?.message).not.toContain("as not the last");
});
