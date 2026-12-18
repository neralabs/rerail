/**
 * `rerail migrate`'s personal-rules step: the rules an earlier Rerail kept only in this computer's database
 * (`library_rules`) become files in the Rerail home (`rules/` and `rules.json`, decision 0797 §3–4, #1608), their
 * `.rerail` text ported to this Rerail's, and from then on the home's files and the database are kept in step by the
 * one sync (`home-rule-sync.ts`): this step is that sync, run by a person, with the conflicts it reports and the answers
 * that settle them. It writes nothing into any repository; the `custom-rules` step after it moves the rules a person
 * chooses into one.
 */
import { existsSync } from "node:fs";
import { join, relative } from "node:path";
import {
  planHomeRuleSync,
  syncHomeRules,
  withHomeRulesLock,
  type HomeRulePlan,
  type HomeRuleSyncOptions,
} from "../../../engine/catalog/home-rules/home-rule-sync.js";
import { HOME_RULES_FILE, homeRulesFilePath } from "../../../engine/catalog/home-rules/home-rules-file.js";
import { migrateRerailSource } from "../../../engine/catalog/migration/rerail-source-migration.js";
import { loadRuleCatalog } from "../../../engine/catalog/rule-catalog.js";
import { openRerailDatabase, RERAIL_DATABASE_FILE, type RerailDatabase } from "../../../engine/storage/database.js";
import { plannedRemove, plannedWrite, type PlannedFile, type StepPlan, type UpgradeContext, type UpgradeStep } from "../../../engine/migration/upgrade-migration.js";

const NOTHING: StepPlan = { pending: false, lines: [], files: [], database: false, items: [], questions: [] };

function syncOptions(context: Pick<UpgradeContext, "home" | "answers" | "coreVersion">): HomeRuleSyncOptions {
  return { home: context.home, installed: loadRuleCatalog(context.home, context.coreVersion), convert: migrateRerailSource, answers: context.answers, start: true };
}

function stepPlanOf(plan: HomeRulePlan, home: string): StepPlan {
  if (plan.blocked !== undefined) {
    return {
      ...NOTHING,
      lines: [`Personal rules are not synced: ${plan.blocked}`],
      items: [{ kind: "file", id: HOME_RULES_FILE, outcome: "refuse", from: homeRulesFilePath(home), reason: plan.blocked, fix: `Resolve the reported ownership or file problem, then run rerail migrate again.` }],
    };
  }
  const files = plan.files.flatMap((file): PlannedFile[] => {
    const label = relative(home, file.path);
    const planned = file.action === "write" ? plannedWrite(file.path, file.text!, label) : plannedRemove(file.path, label);
    return planned === undefined ? [] : [planned];
  });
  const moving = plan.items.filter(item => item.kind === "rule" && item.outcome === "move").length;
  const changing = plan.items.filter(item => item.outcome === "rewrite").length;
  const refused = plan.items.filter(item => item.outcome === "refuse").length;
  const lines = [
    ...(moving === 0 ? [] : [`Writes ${moving === 1 ? "1 rule" : `${moving} rules`} kept only in this computer's database to ${join(home, "rules")}/ (personal rules; nothing is written into a repository). The database keeps every row, so an earlier Rerail still runs them.`]),
    ...(changing === 0 ? [] : [`Carries ${changing === 1 ? "1 change" : `${changing} changes`} between the personal rule files and the database.`]),
    ...(refused === 0 ? [] : [`${refused === 1 ? "1 personal rule needs" : `${refused} personal rules need`} you: see each one's reason.`]),
  ];
  return { pending: plan.pending, lines, files, database: plan.database, items: plan.items, questions: [] };
}

/** The database at `home`, opened for reading (`readonly`) or writing; undefined where there is none yet. */
function database(home: string, readonly: boolean): RerailDatabase | undefined {
  const path = join(home, RERAIL_DATABASE_FILE);
  return existsSync(path) ? openRerailDatabase(path, { readonly }) : undefined;
}

export const personalRulesStep: UpgradeStep = {
  id: "personal-rules",
  title: `Custom rules kept in this computer's database, into the Rerail home's rules/ (personal rules)`,
  scope: "machine",
  async plan(context) {
    const db = database(context.home, true);
    if (db === undefined) return NOTHING;
    try {
      return stepPlanOf(planHomeRuleSync(db, syncOptions(context)), context.home);
    } finally {
      db.$client.close();
    }
  },
  async apply(context) {
    return await withHomeRulesLock(context.home, async () => {
      const db = database(context.home, false);
      if (db === undefined) return { lines: [], items: [] };
      try {
        const { plan, items } = syncHomeRules(db, syncOptions(context), context.writer);
        const written = items.filter(item => item.outcome === "move" || item.outcome === "rewrite").length;
        return {
          lines: [
            `Synced the personal rules in ${join(context.home, "rules")}/ with the database (${written === 1 ? "1 rule" : `${written} rules`} written).`,
            ...(plan.pending ? ["Something is still left to sync; run rerail migrate again."] : []),
          ],
          items,
        };
      } finally {
        db.$client.close();
      }
    });
  },
};
