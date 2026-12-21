import * as fs from "node:fs";
import { mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
vi.mock("node:fs", { spy: true });
import { physicalPath } from "../../../../src/engine/catalog/checkout-control.js";
import { migrateLibraryRulesToCheckout } from "../../../../src/engine/catalog/migration/rule-migration.js";
import { recordCheckout } from "../../../../src/engine/catalog/repository-registry.js";
import { addAttachment } from "../../../../src/engine/catalog/rule-configuration.js";
import { upsertLibraryRule } from "../../../../src/engine/catalog/rule-library.js";
import { worktreeRuleCatalog } from "../../../../src/engine/catalog/worktree-pack.js";
import { DEAD_PID } from "../../../support/processes/daemon-home.js";
import { codeRule, temporaryDatabase, temporaryDirectory, testBundle } from "../../../support/rule-configuration-builders.js";

afterEach(() => vi.restoreAllMocks());

/** One attached JSON rule and an empty checkout: no other rule or setting is needed for either counterexample. */
async function oneRule() {
  const db = await temporaryDatabase();
  const installed = testBundle();
  const root = physicalPath(await temporaryDirectory());
  const checkout = recordCheckout(db, root, "person");
  const rule = codeRule("local:replay", { mode: "steer" });
  upsertLibraryRule(db, installed, rule, "code");
  addAttachment(db, { repositoryKey: checkout.repositoryKey, folder: "", sourceKind: "library_rule", sourceId: rule.id });
  const folder = join(root, ".rerail", "rules");
  mkdirSync(folder, { recursive: true });
  return { db, installed, root, rule, folder, options: { repositoryKey: checkout.repositoryKey, checkoutPath: root } };
}

describe("custom rule migration replay", () => {
  it("U-F2b: removes a dead writer's replacement before retrying the rule", async () => {
    const { db, installed, root, rule, folder, options } = await oneRule();
    writeFileSync(join(folder, `replay.json.${DEAD_PID}.00000000-0000-4000-8000-000000000000.tmp`), '{"format":');
    const result = await migrateLibraryRulesToCheckout(db, installed, options);
    expect(result.failed).toEqual([]);
    expect(result.written.map(item => item.ruleId)).toEqual([rule.id]);
    expect(readdirSync(folder)).toEqual(["replay.json"]);
    expect(JSON.parse(readFileSync(join(folder, "replay.json"), "utf8")).id).toBe(rule.id);
    expect(worktreeRuleCatalog(installed, root).packOf.get(rule.id)).toBe("worktree");
  });

  it("U-F3: re-reads an incomplete prior catalog instead of writing the same rule as -2", async () => {
    const { db, installed, root, rule, folder, options } = await oneRule();
    writeFileSync(join(folder, "replay.json"), JSON.stringify(rule));
    const actual = await vi.importActual<typeof fs>("node:fs");
    const read = vi.spyOn(fs, "openSync").mockImplementation((...args) => {
      if (args[0] === join(folder, "replay.json")) throw new Error("interrupted rule read");
      return actual.openSync(...args);
    });
    const incomplete = worktreeRuleCatalog(installed, root);
    expect(incomplete.packOf.has(rule.id)).toBe(false);
    expect(incomplete.skipped.some(item => item.reason.includes("interrupted rule read"))).toBe(true);
    read.mockRestore();
    const result = await migrateLibraryRulesToCheckout(db, installed, options);
    expect(result.failed).toEqual([]);
    expect(result.written).toEqual([]);
    expect(result.alreadyInRepo.map(item => item.ruleId)).toEqual([rule.id]);
    expect(readdirSync(folder)).toEqual(["replay.json"]);
  });
});
