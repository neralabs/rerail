/** F632 must suggest value comparison without reversing `is not`, including inside string annotations. */
import { describe, expect, it } from "vitest";
import { PACK_RULE_TIMEOUT, packRuleFindings } from "../../../support/engine/pack-rerail-rule.js";

async function messages(source: string): Promise<string[]> {
  const findings = await packRuleFindings("python", "ruff-f632-is-literal", [{ path: "src/status.py", source: `${source}\n` }]);
  return findings.map(finding => finding.message);
}

describe("F632 steer preserves comparison polarity", { timeout: PACK_RULE_TIMEOUT }, () => {
  it.each([
    ['value is "ready"', "=="],
    ['"ready" is value', "=="],
    ['value is not "ready"', "!="],
    ['"ready" is not value', "!="],
    ["value is not (1, 2)", "!="],
    ['def f(value: "x is not 1"): ...', "!="],
    ['def f(value: "x is 1"): ...', "=="],
  ])("gives the correct replacement for %s", async (source, replacement) => {
    const findings = await messages(source);
    expect(findings).toHaveLength(1);
    expect(findings[0]).toContain(`\`${replacement}\``);
  });

  it("keeps operators distinct when a chain has both polarities", async () => {
    const findings = await messages("x is 1 is not y");
    expect(findings).toHaveLength(2);
    expect(findings.filter(message => message.includes("`==`"))).toHaveLength(1);
    expect(findings.filter(message => message.includes("`!=`"))).toHaveLength(1);
  });

  it.each(['value == "ready"', 'value != "ready"', "value is None", 'value is not "ready"  # noqa: F632'])(
    "keeps existing non-findings for %s", async source => {
      expect(await messages(source)).toEqual([]);
    },
  );
});
