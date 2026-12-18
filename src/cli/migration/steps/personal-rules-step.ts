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
import { sql } from "drizzle-orm";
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
import { plannedRemove, plannedWrite, type PlannedFile, type StepPlan, type UpgradeContext, type UpgradeStep } from "../upgrade-migration.js";

const NOTHING: StepPlan = { pending: false, lines: [], files: [], database: false, items: [], questions: [] };

function syncOptions(context: Pick<UpgradeContext, "home" | "answers">): HomeRuleSyncOptions {
  return { home: context.home, installed: loadRuleCatalog(context.home), convert: migrateRerailSource, answers: context.answers, start: true };
}

function stepPlanOf(plan: HomeRulePlan, home: string): StepPlan {
  if (plan.blocked !== undefined) {
    return {
      ...NOTHING,
      lines: [`Personal rules are not synced: ${plan.blocked}`],
      items: [{ kind: "file", id: HOME_RULES_FILE, outcome: "refuse", from: homeRulesFilePath(home), reason: plan.blocked, fix: `Mend or remove ${homeRulesFilePath(home)}, then run rerail migrate again.` }],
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
  detect(context) {
    const db = database(context.home, true);
    if (db === undefined) return undefined;
    try {
      const [counts] = db.all<{ rows: number; records: number; pending: number }>(sql`SELECT
        (SELECT count(*) FROM library_rules) AS rows,
        (SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name = 'home_rule_records') AS records,
        0 AS pending`);
      if (counts === undefined || counts.rows === 0) return undefined;
      if (counts.records === 0 || !existsSync(homeRulesFilePath(context.home))) {
        return `${counts.rows === 1 ? "1 custom rule is" : `${counts.rows} custom rules are`} kept only in this computer's database, not as files in ${join(context.home, "rules")}/`;
      }
      const [open] = db.all<{ unsynced: number }>(sql`SELECT count(*) AS unsynced FROM library_rules
        WHERE rule_id NOT IN (SELECT rule_id FROM home_rule_records WHERE pending_row_digest IS NULL)`);
      const unsynced = open?.unsynced ?? 0;
      return unsynced === 0 ? undefined : `${unsynced === 1 ? "1 custom rule is" : `${unsynced} custom rules are`} in this computer's database without a file in ${join(context.home, "rules")}/`;
    } finally {
      db.$client.close();
    }
  },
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
