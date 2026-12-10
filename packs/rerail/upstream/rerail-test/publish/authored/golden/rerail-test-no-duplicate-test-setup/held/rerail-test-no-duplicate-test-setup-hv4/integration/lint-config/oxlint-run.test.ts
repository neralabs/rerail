import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { expect, it } from "vitest";
import { runOxlint } from "../../src/engine/catalog/lint-config/oxlint.js";

it("reports a rule set on in the root config", async () => {
  const root = mkdtempSync(join(tmpdir(), "rerail-oxlint-run-"));
  const files: Record<string, string> = { ".oxlintrc.json": JSON.stringify({ rules: { "no-debugger": "error" } }), "a.js": "debugger;\n" };
  for (const [name, text] of Object.entries(files)) {
    mkdirSync(dirname(join(root, name)), { recursive: true });
    writeFileSync(join(root, name), text);
  }
  try {
    const result = await runOxlint(root);
    expect(result.on).toContain("eslint/no-debugger");
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

it("reports nothing when the rule is off", async () => {
  const root = mkdtempSync(join(tmpdir(), "rerail-oxlint-run-"));
  const files: Record<string, string> = { ".oxlintrc.json": JSON.stringify({ rules: { "no-debugger": "off" } }), "a.js": "debugger;\n" };
  for (const [name, text] of Object.entries(files)) {
    mkdirSync(dirname(join(root, name)), { recursive: true });
    writeFileSync(join(root, name), text);
  }
  try {
    const result = await runOxlint(root);
    expect(result.on).not.toContain("eslint/no-debugger");
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});
