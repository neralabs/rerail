import * as fs from "node:fs/promises";
import * as os from "node:os";
import * as path from "node:path";
import { afterEach, expect, test } from "vitest";
import { readEslintConfig } from "../../../../src/engine/catalog/lint-config/eslint.js";

const made: string[] = [];
afterEach(async () => {
  for (const folder of made.splice(0)) await fs.rm(folder, { recursive: true, force: true });
});

const materialize = async (tree: Record<string, string>): Promise<string> => {
  const folder = await fs.realpath(await fs.mkdtemp(path.join(os.tmpdir(), "rerail-eslint-oracle-")));
  made.push(folder);
  await Promise.all(Object.keys(tree).map(async name => {
    const file = path.join(folder, name);
    await fs.mkdir(path.dirname(file), { recursive: true });
    await fs.writeFile(file, tree[name]!);
  }));
  return folder;
};

test("reads a flat config", async () => {
  const root = await materialize({ "eslint.config.js": "export default [{ rules: { 'no-var': 'error' } }];\n" });
  const config = await readEslintConfig(root);
  expect(config.rules["no-var"]).toBe("error");
});

test("treats a missing config as empty", async () => {
  const root = await materialize({ "package.json": "{}\n" });
  const config = await readEslintConfig(root);
  expect(config.rules).toEqual({});
});
