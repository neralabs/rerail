import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { expect, it } from "vitest";
import { UPGRADE_STEPS } from "../../src/cli/index.js";
import { planMigration } from "../../src/engine/index.js";
import { temporaryDirectory } from "../support/rule-configuration-builders.js";

it("U-F6: a refused automatic port reports the same input file on every plan", async () => {
  const root = await temporaryDirectory();
  const home = await temporaryDirectory();
  const folder = join(root, ".rerail", "rules");
  mkdirSync(folder, { recursive: true });
  const path = join(folder, "broken.rerail");
  // The first test deliberately lacks .end: both the original and the proposed engine-stamped text are refused.
  const text = [
    '.policy "local:deterministic-refusal" revision 1', ".language typescript", ".mode steer",
    '.violation V(at: node) "No debugger."', 'V(n) :- kind(n, "debugger_statement").',
    ".test caught", '    .fixture "src/a.ts" from "../cases/caught.ts"', '    .expect V at "src/a.ts":1',
    ".test passes", '    .fixture "src/a.ts" from "../cases/passes.ts"', ".end", "",
  ].join("\n");
  writeFileSync(path, text);
  const options = { home, repository: root, steps: UPGRADE_STEPS, only: ["rule-syntax"] } satisfies Parameters<typeof planMigration>[0];
  const first = await planMigration(options);
  const second = await planMigration(options);
  expect(first.refused.map(item => item.id)).toEqual(["local:deterministic-refusal"]);
  expect(first.refused[0]?.reason).toMatch(/\S/u);
  expect(first.refused[0]?.reason).toContain("broken.rerail");
  expect(second).toEqual(first);
  expect(readFileSync(path, "utf8")).toBe(text);
});
