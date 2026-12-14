/** Safety conditions in native findings are part of the agent-facing guidance contract. */
import { describe, expect, it } from "vitest";
import { PACK_RULE_TIMEOUT, packRuleFindings } from "../../../support/engine/pack-rerail-rule.js";

async function findings(id: string, source: string): Promise<string[]> {
  return (await packRuleFindings("python", id, [{ path: "src/example.py", source }])).map(finding => finding.message);
}

describe("python steers", { timeout: PACK_RULE_TIMEOUT }, () => {
  it("F541 preserves runtime text when removing f-prefix brace escapes", async () => {
    const messages = await findings("ruff-f541-f-string-missing-placeholders", "label = f'{{ready}}'\n");
    expect(messages).toHaveLength(1);
    expect(messages[0]).toMatch(/unescape.*braces/i);
    expect(messages[0]).toMatch(/runtime.*unchanged/i);
    expect(await findings("ruff-f541-f-string-missing-placeholders", "label = '{ready}'\n")).toEqual([]);
  });

  it("B905 offers intentional truncation as well as equal-length checking", async () => {
    const id = "ruff-b905-zip-without-explicit-strict";
    const messages = await findings(id, "pairs = zip(left, right)\n");
    expect(messages).toHaveLength(1);
    expect(messages[0]).toMatch(/strict=` explicitly/);
    expect(messages[0]).toContain("strict=True");
    expect(messages[0]).toContain("strict=False");
    expect(messages[0]).toMatch(/truncat/i);
    for (const strict of ["True", "False"]) expect(await findings(id, `pairs = zip(left, right, strict=${strict})\n`)).toEqual([]);
  });

  it("ASYNC210 retains a thread option for an existing injected HTTP API", async () => {
    const id = "ruff-async210-blocking-http-call-in-async-function";
    const messages = await findings(id, "import requests\nasync def fetch(url):\n    return requests.get(url, timeout=5).text\n");
    expect(messages).toHaveLength(1);
    expect(messages[0]).toContain("asyncio.to_thread");
    expect(messages[0]).toMatch(/response handling/i);
    expect(messages[0]).toMatch(/preserve.*API.*options/i);
  });

  describe("ASYNC222 retains wait arguments and returned status", () => {
    it.each(["os.wait()", "os.waitpid(pid, options)"])("does not assume an async process object for %s", async call => {
      const messages = await findings("ruff-async222-wait-for-process-in-async-function", `import os\nasync def collect(pid, options):\n    return ${call}\n`);
      expect(messages).toHaveLength(1);
      expect(messages[0]).toContain("asyncio.to_thread");
      expect(messages[0]).toMatch(/arguments.*status/i);
      expect(messages[0]).toMatch(/only.*async process/i);
    });
  });

  it("B009 asks for a plain read only where the type declares the attribute, and keeps getattr otherwise", async () => {
    const messages = await findings("ruff-b009-get-attr-with-constant", "def patched():\n    pass\nmarker = getattr(patched, \"_marker\")\n");
    expect(messages).toHaveLength(1);
    expect(messages[0]).toMatch(/type declares this attribute.*`obj\.name`/);
    expect(messages[0]).toMatch(/if not .*keep `getattr`/);
  });

  it("B010 asks for an assignment only where the type declares the attribute, and keeps setattr otherwise", async () => {
    const messages = await findings("ruff-b010-set-attr-with-constant", "def patched():\n    pass\nsetattr(patched, \"_marker\", True)\n");
    expect(messages).toHaveLength(1);
    expect(messages[0]).toMatch(/type declares this attribute.*`obj\.name = value`/);
    expect(messages[0]).toMatch(/if not .*keep `setattr`/);
  });

  it("SIM112 preserves intentional externally defined lowercase environment keys", async () => {
    const messages = await findings("ruff-sim112-uncapitalized-environment-variables", "import os\ntoken = os.environ.get('service_token')\n");
    expect(messages).toHaveLength(1);
    expect(messages[0]).toMatch(/preserve intentional lowercase/i);
    expect(messages[0]).toContain("POSIX");
  });

  describe("SIM300 operand swaps keep comparison meaning", () => {
    const id = "ruff-sim300-yoda-conditions";
    it("explains how to preserve ordered and equality comparisons", async () => {
      const messages = await findings(id, "result = 5 < value\n");
      expect(messages).toHaveLength(1);
      expect(messages[0]).toMatch(/reverse/);
      expect(messages[0]).toMatch(/equality operators unchanged/);
    });
    it.each([
      ["5 < value", "value > 5"], ["5 > value", "value < 5"],
      ["5 <= value", "value >= 5"], ["5 >= value", "value <= 5"],
      ["5 == value", "value == 5"], ["5 != value", "value != 5"],
    ])("flags %s but not its swapped form", async (before, after) => {
      const messages = await findings(id, `result = ${before}\n`);
      expect(messages).toHaveLength(1);
      expect(await findings(id, `result = ${after}\n`)).toEqual([]);
    });
  });
});
