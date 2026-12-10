import { mkdirSync, realpathSync, writeFileSync } from "node:fs";
import { mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { readBiomeConfig } from "../../../../src/engine/catalog/lint-config/biome.js";

const scratch: string[] = [];
afterEach(async () => {
  await Promise.all(scratch.splice(0).map(path => rm(path, { recursive: true, force: true })));
});

async function workspace(layout: Readonly<Record<string, string>>): Promise<string> {
  const base = realpathSync(await mkdtemp(join(tmpdir(), "rerail-biome-oracle-")));
  scratch.push(base);
  for (const [relative, contents] of Object.entries(layout)) {
    const target = join(base, relative);
    mkdirSync(dirname(target), { recursive: true });
    writeFileSync(target, contents);
  }
  return base;
}

describe("biome config reader", () => {
  it("reads the recommended set", async () => {
    const root = await workspace({ "biome.json": JSON.stringify({ linter: { rules: { recommended: true } } }) });
    const config = await readBiomeConfig(root);
    expect(config.recommended).toBe(true);
  });

  it("reads a nested override", async () => {
    const root = await workspace({
      "biome.json": JSON.stringify({ overrides: [{ include: ["src/**"], linter: { rules: { style: { noVar: "off" } } } }] }),
      "src/index.ts": "export {};\n",
    });
    const config = await readBiomeConfig(root);
    expect(config.overrides).toHaveLength(1);
  });
});
