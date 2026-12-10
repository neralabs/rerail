import { readFileSync } from "node:fs";
import { join } from "node:path";
import { expect, it } from "vitest";
import { readOxlintConfig } from "../../../../src/engine/catalog/lint-config/oxlint.js";
import { temporaryRepository } from "../../../support/repository.js";

const withConfig = (rules: Record<string, string>): Promise<string> =>
  temporaryRepository({ ".oxlintrc.json": JSON.stringify({ rules }), "src/a.ts": "export const a = 1;\n" });

it("keeps the config file as written", async () => {
  const root = await withConfig({ "no-var": "error" });
  expect(JSON.parse(readFileSync(join(root, ".oxlintrc.json"), "utf8"))).toEqual({ rules: { "no-var": "error" } });
});

it("reads a rule turned off", async () => {
  const root = await withConfig({ "no-var": "off" });
  const config = await readOxlintConfig(root);
  expect(config.rules["no-var"]).toBe("off");
});

it("reads a rule turned on", async () => {
  const root = await withConfig({ "no-var": "error" });
  const config = await readOxlintConfig(root);
  expect(config.rules["no-var"]).toBe("error");
});
