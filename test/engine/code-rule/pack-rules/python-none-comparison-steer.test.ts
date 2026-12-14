/** E711 guidance must preserve the condition's polarity, including reversed and parenthesized operands. */
import { describe, expect, it } from "vitest";
import { PACK_RULE_TIMEOUT, packRuleFindings } from "../../../support/engine/pack-rerail-rule.js";

async function messages(expression: string): Promise<string[]> {
  const findings = await packRuleFindings("python", "ruff-e711-none-comparison", [{ path: "src/presence.py", source: `result = ${expression}\n` }]);
  return findings.map(finding => finding.message);
}

describe("E711 steer preserves comparison polarity", { timeout: PACK_RULE_TIMEOUT }, () => {
  it.each([
    ["value == None", "is None"],
    ["None == value", "is None"],
    ["(None) == (value)", "is None"],
    ["value != None", "is not None"],
    ["None != value", "is not None"],
    ["((None)) != (value)", "is not None"],
  ])("gives the correct replacement for %s", async (expression, replacement) => {
    const findings = await messages(expression);
    expect(findings).toHaveLength(1);
    expect(findings[0]).toContain(replacement);
  });

  it("keeps the operators distinct in a chained comparison", async () => {
    const findings = await messages("None == value != None");
    expect(findings).toHaveLength(2);
    expect(findings.filter(message => message.includes("is not None"))).toHaveLength(1);
    expect(findings.filter(message => message.includes("is None"))).toHaveLength(1);
  });

  it.each(["value is None", "value is not None", "value != None  # noqa: E711", "1 == None"])(
    "keeps existing non-findings for %s", async expression => {
      expect(await messages(expression)).toEqual([]);
    },
  );
});
