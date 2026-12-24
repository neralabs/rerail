/**
 * `rerail migrate`'s properties over drawn 0.2.x repositories and homes (`test/support/upgrade/migrate-properties.ts`
 * says what each proves), the second of three files that share the no-loss property's seeds. A failure names its seed;
 * `RERAIL_UPGRADE_SEEDS=<seed>-<seed>` runs that case alone, and the fuzz workflow runs many more
 * (`scripts/dev/upgrade-fuzz/run.sh`).
 */
import { describe, expect, it } from "vitest";
import { UPGRADE_STEPS } from "../../src/cli/index.js";
import { applyMigration } from "../../src/engine/index.js";
import { expectNoLoss } from "../support/upgrade/migrate-properties.js";
import { planted, RUN_TIMEOUT, useMigrationFolders } from "../support/upgrade/migration-state.js";
import { fileSeeds, NO_LOSS } from "../support/upgrade/seed-shares.js";
import { readTree, treeChanges } from "../support/upgrade/trees.js";

useMigrationFolders();

describe("rerail migrate over drawn 0.2.x repositories and homes", () => {
  it("keeps repository files untouched when team answers lack repository-file consent", { timeout: RUN_TIMEOUT }, async () => {
    const state = await planted(2);
    const answers = new Map(state.answers);
    for (const id of state.homeWorld.libraryRuleIds) answers.set(`team:${id}`, "team");
    const before = readTree(state.root);
    await applyMigration({ home: state.home, repository: state.root, steps: UPGRADE_STEPS, env: {}, repositoryFiles: false, answers }, { backup: true });
    expect(treeChanges(before, readTree(state.root))).toEqual([]);
  });

  it.each(fileSeeds(NO_LOSS, import.meta.url))("loses nothing, keeps ids, is idempotent and deterministic, and update writes no repository file (seed %i)", { timeout: RUN_TIMEOUT }, expectNoLoss);
});
