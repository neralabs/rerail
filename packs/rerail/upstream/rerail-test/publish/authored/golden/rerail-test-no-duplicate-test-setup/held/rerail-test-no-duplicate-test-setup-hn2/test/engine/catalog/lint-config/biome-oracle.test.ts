import { describe, expect, it } from "vitest";
import { readBiomeConfig } from "../../../../src/engine/catalog/lint-config/biome.js";
import { temporaryRepository } from "../../../support/repository.js";

describe("biome config reader", () => {
  it("reads the recommended set", async () => {
    const root = await temporaryRepository({ "biome.json": JSON.stringify({ linter: { rules: { recommended: true } } }) });
    const config = await readBiomeConfig(root);
    expect(config.recommended).toBe(true);
  });

  it("reads a nested override", async () => {
    const root = await temporaryRepository({
      "biome.json": JSON.stringify({ overrides: [{ include: ["src/**"], linter: { rules: { style: { noVar: "off" } } } }] }),
      "src/index.ts": "export {};\n",
    });
    const config = await readBiomeConfig(root);
    expect(config.overrides).toHaveLength(1);
  });
});
