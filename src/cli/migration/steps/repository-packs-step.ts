/**
 * `rerail migrate`'s repository-packs step: the packs a repository keeps in its own folders, each kept, its
 * `package.json` core range widened, or refused with the fix (`repositoryPackPlans`, Decision 0809 §1).
 */
import { repositoryPackPlans, type RepositoryPackPlan } from "../../../engine/migration/repository-packs.js";
import type { StepPlan, UpgradeStep } from "../../../engine/migration/upgrade-migration.js";

const NOTHING: StepPlan = { pending: false, lines: [], files: [], database: false, items: [], questions: [] };

/** What `plans` say, a line each for a rewrite and a refusal. */
function planLines(plans: readonly RepositoryPackPlan[]): string[] {
  return plans.flatMap(({ item }) => item.outcome === "rewrite" ? [`${item.id}/package.json: core range ${item.from} → ${item.to}`]
    : item.outcome === "refuse" ? [`${item.id}: ${item.reason}. ${item.fix ?? ""}`.trim()] : []);
}

export const repositoryPacksStep: UpgradeStep = {
  id: "repository-packs",
  title: "Rule packs kept in the repository",
  scope: "repository",
  async plan(context) {
    if (context.repository === undefined) return NOTHING;
    const plans = repositoryPackPlans(context.repository, context.coreVersion);
    const files = plans.flatMap(plan => plan.write === undefined ? [] : [plan.write.file]);
    return { ...NOTHING, pending: files.length > 0, lines: planLines(plans), files, items: plans.map(plan => plan.item) };
  },
  async apply(context) {
    const plans = repositoryPackPlans(context.repository!, context.coreVersion);
    for (const plan of plans) if (plan.write !== undefined) context.writer.write(plan.write.path, plan.write.text);
    return { lines: planLines(plans), items: plans.map(plan => plan.item) };
  },
};
