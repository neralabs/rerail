/**
 * `rerail migrate`'s configuration step: the repository's packs move from `.rerail/packs.json` into
 * `.rerail/rerail.json`, and `core` is set to the floor the file needs, exactly as `rerail config migrate` does it
 * (Decisions 0800 §6, 0807 §8), planned by the same function (`planConfigMigration`).
 *
 * Two answers come from the person, as `rerail config migrate`'s flags do: whether every machine and CI job that scans
 * the repository runs a Rerail that reads the moved packs (`configuration.scanners-updated`, asked whenever the move
 * removes `.rerail/packs.json`: Rerail 0.2.x would scan without them, and no command can see the other machines), and
 * whether the packs this machine attaches to the repository are listed in the file for everyone
 * (`configuration.home-packs=add`; without it they stay this machine's, and the plan names them).
 */
import { existsSync } from "node:fs";
import { join, relative } from "node:path";
import { PACKS_FILE } from "../../../engine/catalog/packs-file/packs-file.js";
import { REPOSITORY_MANIFEST_FILE } from "../../../engine/catalog/repository-rules/repository-manifest.js";
import { planConfigMigration, type ConfigMigrationPlan } from "../../config/config-migrate.js";
import { plannedRemove, plannedWrite, type MigrationItem, type PlannedFile, type StepPlan, type UpgradeContext, type UpgradeStep } from "../upgrade-migration.js";

const NOTHING: StepPlan = { pending: false, lines: [], files: [], database: false, items: [], questions: [] };

/** The question whose `yes` lets the step remove `.rerail/packs.json`. */
export const SCANNERS_UPDATED = "configuration.scanners-updated";

/** The question whose `add` lists this machine's packs for the repository in `.rerail/rerail.json`. */
export const HOME_PACKS = "configuration.home-packs";

/** The plan for the checkout `context` runs in, with the person's answers. */
function planFor(context: Omit<UpgradeContext, "writer">, root: string): ConfigMigrationPlan {
  return planConfigMigration(root, context.coreVersion, {
    home: context.home,
    addHomePacks: context.answers.get(HOME_PACKS) === "add",
    addHomePacksHow: `rerail migrate --choose ${HOME_PACKS}=add`,
  });
}

/** Every pack entry `plan` saw, of either file and of this machine's attachments, as an item. */
function packItems(plan: ConfigMigrationPlan): MigrationItem[] {
  return plan.packs.map(pack => ({ kind: "pack", ...pack }));
}

export const configurationStep: UpgradeStep = {
  id: "configuration",
  title: `Repository configuration: ${PACKS_FILE} into ${REPOSITORY_MANIFEST_FILE}`,
  scope: "repository",
  detect(context) {
    if (context.repository === undefined || !existsSync(join(context.repository, PACKS_FILE))) return undefined;
    return `${PACKS_FILE} moves into ${REPOSITORY_MANIFEST_FILE}`;
  },
  async plan(context) {
    const root = context.repository;
    if (root === undefined) return NOTHING;
    const plan = planFor(context, root);
    if (plan.refused) {
      return { ...NOTHING, lines: plan.lines, items: [...packItems(plan), { kind: "file", id: PACKS_FILE, outcome: "refuse", from: PACKS_FILE, reason: plan.lines.join(" ") }] };
    }
    const files = plan.writes.flatMap((write): PlannedFile[] => {
      const label = relative(root, write.path).split("\\").join("/");
      const planned = write.text === null ? plannedRemove(write.path, label) : plannedWrite(write.path, write.text, label);
      return planned === undefined ? [] : [planned];
    });
    if (plan.scannersFloor !== undefined && context.answers.get(SCANNERS_UPDATED) === "no") {
      return { ...NOTHING, lines: [...plan.lines, `Not moved: ${PACKS_FILE} stays, and every release reads it, until every scanner runs Rerail ${plan.scannersFloor} or later.`], items: packItems(plan) };
    }
    const questions = plan.scannersFloor === undefined || context.answers.has(SCANNERS_UPDATED) ? [] : [{
      id: SCANNERS_UPDATED,
      prompt: `Does every machine and CI job that scans this repository run Rerail ${plan.scannersFloor} or later?`,
      choices: ["yes", "no"],
    }];
    return { ...NOTHING, pending: files.length > 0, lines: files.length > 0 ? [...plan.lines, ...plan.done] : plan.lines, files, items: packItems(plan), questions };
  },
  async apply(context) {
    const plan = planFor(context, context.repository!);
    if (plan.refused) throw new Error(plan.lines.join("\n"));
    if (plan.scannersFloor !== undefined && context.answers.get(SCANNERS_UPDATED) !== "yes") {
      throw new Error(`${PACKS_FILE} is removed only once every scanner runs Rerail ${plan.scannersFloor} or later (--choose ${SCANNERS_UPDATED}=yes).`);
    }
    // The manifest is written before `.rerail/packs.json` is removed: a run stopped between the two is finished by the next.
    for (const write of plan.writes) {
      if (write.text === null) context.writer.remove(write.path);
      else context.writer.write(write.path, write.text);
    }
    return { lines: plan.done, items: packItems(plan) };
  },
};
