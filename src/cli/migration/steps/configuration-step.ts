/**
 * `rerail migrate`'s configuration step: the repository's packs move from `.rerail/packs.json` into
 * `.rerail/rerail.json`, and `core` is set to the floor the file needs, exactly as `rerail config migrate` does it
 * (Decisions 0800 §6, 0807 §8), planned by the same function.
 */
import { existsSync } from "node:fs";
import { join, relative } from "node:path";
import { PACKS_FILE } from "../../../engine/catalog/packs-file/packs-file.js";
import { REPOSITORY_MANIFEST_FILE } from "../../../engine/catalog/repository-rules/repository-manifest.js";
import { planConfigMigration, type ConfigMigrationPlan } from "../../config/config-cli.js";
import { plannedRemove, plannedWrite, type MigrationItem, type PlannedFile, type StepPlan, type UpgradeStep } from "../upgrade-migration.js";

const NOTHING: StepPlan = { pending: false, lines: [], files: [], database: false, items: [], questions: [] };

/**
 * The pack entries `plan` moves into the manifest, as items, each by its `id` or `path`: none when it removes no
 * `.rerail/packs.json` (it only sets `core`).
 */
function movedPacks(plan: ConfigMigrationPlan): MigrationItem[] {
  const manifest = plan.writes.find(write => write.text !== null)?.text;
  if (manifest == null || !plan.writes.some(write => write.text === null)) return [];
  const { packs } = JSON.parse(manifest) as { packs?: { id?: string; path?: string }[] };
  return (packs ?? []).map(entry => ({ kind: "pack", id: entry.id ?? entry.path ?? "", outcome: "move", from: PACKS_FILE, to: REPOSITORY_MANIFEST_FILE }));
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
    const plan = planConfigMigration(root, context.coreVersion);
    if (plan.refused) {
      return { ...NOTHING, lines: plan.lines, items: [{ kind: "file", id: PACKS_FILE, outcome: "refuse", from: PACKS_FILE, reason: plan.lines.join(" ") }] };
    }
    const files = plan.writes.flatMap((write): PlannedFile[] => {
      const label = relative(root, write.path).split("\\").join("/");
      const planned = write.text === null ? plannedRemove(write.path, label) : plannedWrite(write.path, write.text, label);
      return planned === undefined ? [] : [planned];
    });
    return { ...NOTHING, pending: files.length > 0, lines: files.length > 0 ? [...plan.lines, ...plan.done] : plan.lines, files, items: movedPacks(plan) };
  },
  async apply(context) {
    const plan = planConfigMigration(context.repository!, context.coreVersion);
    if (plan.refused) throw new Error(plan.lines.join("\n"));
    // The manifest is written before `.rerail/packs.json` is removed: a run stopped between the two is finished by the next.
    for (const write of plan.writes) {
      if (write.text === null) context.writer.remove(write.path);
      else context.writer.write(write.path, write.text);
    }
    return { lines: plan.done, items: movedPacks(plan) };
  },
};
