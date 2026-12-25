/**
 * `rerail migrate`'s properties over drawn 0.2.x repositories and homes (`test/support/upgrade/migrate-properties.ts`
 * says what each proves), the third of three files that share the no-loss property's seeds. A failure names its seed;
 * `RERAIL_UPGRADE_SEEDS=<seed>-<seed>` runs that case alone, and the fuzz workflow runs many more
 * (`scripts/dev/upgrade-fuzz/run.sh`).
 */
import { describe, expect, it } from "vitest";
import { UPGRADE_STEPS } from "../../src/cli/index.js";
import { applyMigration, planMigration } from "../../src/engine/index.js";
import { expectNoLoss } from "../support/upgrade/migrate-properties.js";
import { expectConfigurationUnchanged, planted, RUN_TIMEOUT, useMigrationFolders } from "../support/upgrade/migration-state.js";
import { fileSeeds, NO_LOSS } from "../support/upgrade/seed-shares.js";
import { readTree } from "../support/upgrade/trees.js";

useMigrationFolders();

describe("rerail migrate over drawn 0.2.x repositories and homes", () => {
  it("waits for unanswered team/personal choices without cutting over repository configuration", { timeout: RUN_TIMEOUT }, async () => {
    const state = await planted(3);
    const questionnaire = await planMigration({ home: state.home, repository: state.root, steps: UPGRADE_STEPS, env: {}, repositoryFiles: true });
    const questions = questionnaire.steps.find(step => step.step === "custom-rules")!.questions;
    expect(questions.length).toBeGreaterThan(0);
    const answers = new Map(state.answers);
    for (const question of questions) {
      expect(question.choices).toEqual(["team", "personal"]);
      answers.delete(question.id);
    }
    const before = readTree(state.root);
    expect(before[".rerail/packs.json"]).toBeDefined();
    const document = await applyMigration({ home: state.home, repository: state.root, steps: UPGRADE_STEPS, env: {}, repositoryFiles: true, answers }, { backup: true });
    const custom = document.steps.find(step => step.step === "custom-rules")!;
    const configuration = document.steps.find(step => step.step === "configuration")!;
    expect(custom.pending).toBe(true);
    expect(custom.applied).toBe(false);
    expect(custom.waiting?.trim()).toBeTruthy();
    expect(custom.questions.map(question => question.id)).toEqual(questions.map(question => question.id));
    expect(configuration.pending).toBe(true);
    expect(configuration.applied).toBe(false);
    expect(configuration.waiting?.trim()).toBeTruthy();
    expect(document.pending).toBe(true);
    expectConfigurationUnchanged(before, readTree(state.root));
  });

  it.each(fileSeeds(NO_LOSS, import.meta.url))("loses nothing, keeps ids, is idempotent and deterministic, and update writes no repository file (seed %i)", { timeout: RUN_TIMEOUT }, expectNoLoss);
});
