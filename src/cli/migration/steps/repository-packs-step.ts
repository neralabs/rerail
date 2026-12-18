/**
 * `rerail migrate`'s repository-packs step: the packs a repository keeps in its own folders (`path` packs of its
 * configuration), whose `package.json` names the Rerail core they need. Each is reported, and one this Rerail refuses
 * says why (`repositoryPackRanges`).
 */
import { repositoryPackRanges } from "../../../engine/migration/pending-migrations.js";
import type { StepPlan, UpgradeStep } from "../../../engine/migration/upgrade-migration.js";

const NOTHING: StepPlan = { pending: false, lines: [], files: [], database: false, items: [], questions: [] };

export const repositoryPacksStep: UpgradeStep = {
  id: "repository-packs",
  title: "Rule packs kept in the repository",
  scope: "repository",
  async plan(context) {
    return context.repository === undefined ? NOTHING : { ...NOTHING, items: repositoryPackRanges(context.repository, context.coreVersion) };
  },
  async apply(context) {
    return { lines: [], items: repositoryPackRanges(context.repository!, context.coreVersion) };
  },
};
