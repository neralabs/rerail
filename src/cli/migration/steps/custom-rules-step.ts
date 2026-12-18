/**
 * `rerail migrate`'s custom-rules step: rules an earlier Rerail kept in this computer's database (`library_rules`),
 * attached to the repository it runs in, move into that checkout's `.rerail/rules/` (Decision 0797 §3), through the
 * code `rerail rules move` moves them with. A rule that cannot move is reported with why.
 */
import { existsSync } from "node:fs";
import { join } from "node:path";
import { and, eq, isNull } from "drizzle-orm";
import {
  findMovableLibraryRules,
  migrateLibraryRulesToCheckout,
  ruleFilenameSlug,
  type SkippedMigrationRule,
} from "../../../engine/catalog/migration/rule-migration.js";
import { lookupCheckout } from "../../../engine/catalog/repository-registry.js";
import { loadRuleCatalog } from "../../../engine/catalog/rule-catalog.js";
import { WORKTREE_PACK_ID, WORKTREE_RULES_FOLDER, worktreeRuleCatalog } from "../../../engine/catalog/worktree-pack.js";
import { openRerailDatabase, RERAIL_DATABASE_FILE } from "../../../engine/storage/database.js";
import { libraryRules, ruleAttachments } from "../../../engine/storage/schema.js";
import type { MigrationItem, StepPlan, UpgradeStep } from "../upgrade-migration.js";

const NOTHING: StepPlan = { pending: false, lines: [], files: [], database: false, items: [], questions: [] };

/** A rule `rerail rules move` leaves where it is, as an item saying why and what to do. */
function refused(rule: SkippedMigrationRule): MigrationItem {
  const fix = rule.reason === "turned-off"
    ? "Turn it on in this repository to move it, or leave it in this computer's database."
    : rule.reason === "quarantined" ? `Inspect it with rerail rules show ${rule.ruleId}, fix it, then run rerail migrate again.` : undefined;
  return { kind: "rule", id: rule.ruleId, outcome: "refuse", from: "database", reason: rule.detail, ...fix === undefined ? {} : { fix } };
}

export const customRulesStep: UpgradeStep = {
  id: "custom-rules",
  title: `Custom rules kept in this computer's database, into ${WORKTREE_RULES_FOLDER}/`,
  scope: "repository",
  detect(context) {
    const path = join(context.home, RERAIL_DATABASE_FILE);
    if (context.repository === undefined || !existsSync(path)) return undefined;
    const db = openRerailDatabase(path, { readonly: true });
    try {
      const checkout = lookupCheckout(db, context.repository);
      if (checkout === undefined) return undefined;
      const ids = db.selectDistinct({ ruleId: libraryRules.ruleId }).from(ruleAttachments)
        .innerJoin(libraryRules, eq(libraryRules.ruleId, ruleAttachments.sourceId))
        .where(and(eq(ruleAttachments.sourceKind, "library_rule"), eq(ruleAttachments.repositoryKey, checkout.repositoryKey), isNull(libraryRules.copiedFromRuleId)))
        .all();
      const rules = join(context.repository, WORKTREE_RULES_FOLDER);
      const unmoved = ids.filter(({ ruleId }) => {
        const slug = ruleFilenameSlug(ruleId);
        return !existsSync(join(rules, `${slug}.rerail`)) && !existsSync(join(rules, `${slug}.json`));
      }).length;
      return unmoved === 0 ? undefined : `${unmoved === 1 ? "1 custom rule is" : `${unmoved} custom rules are`} kept in this computer's database, not in ${WORKTREE_RULES_FOLDER}/`;
    } finally {
      db.$client.close();
    }
  },
  async plan(context) {
    const path = join(context.home, RERAIL_DATABASE_FILE);
    const root = context.repository;
    if (root === undefined || !existsSync(path)) return NOTHING;
    const db = openRerailDatabase(path, { readonly: true });
    try {
      const checkout = lookupCheckout(db, root);
      if (checkout === undefined) return NOTHING;
      const installed = loadRuleCatalog(context.home);
      const [plan] = await findMovableLibraryRules(db, installed, { repositoryKey: checkout.repositoryKey });
      if (plan === undefined) return NOTHING;
      const worktree = worktreeRuleCatalog(installed, root);
      const items: MigrationItem[] = [
        ...plan.movable.map((rule): MigrationItem => {
          const to = `${WORKTREE_RULES_FOLDER}/${ruleFilenameSlug(rule.ruleId)}.${rule.format}`;
          return worktree.packOf.get(rule.ruleId) === WORKTREE_PACK_ID
            ? { kind: "rule", id: rule.ruleId, outcome: "keep", from: "database", to, reason: `${WORKTREE_RULES_FOLDER}/ already holds it` }
            : { kind: "rule", id: rule.ruleId, outcome: "move", from: "database", to };
        }),
        ...plan.skipped.map(refused),
      ];
      const moving = items.filter(item => item.outcome === "move");
      return {
        ...NOTHING,
        pending: moving.length > 0,
        lines: moving.length === 0 ? [] : [`Moves ${moving.length === 1 ? "1 custom rule" : `${moving.length} custom rules`} of ${plan.displayName} from this computer's database into ${WORKTREE_RULES_FOLDER}/. The database keeps its copy until the move is merged (rerail rules move --remove-local).`],
        files: moving.map(item => ({ path: join(root, item.to!), action: "write", diff: "" })),
        items,
      };
    } finally {
      db.$client.close();
    }
  },
  async apply(context, plan) {
    const db = openRerailDatabase(join(context.home, RERAIL_DATABASE_FILE));
    try {
      const checkout = lookupCheckout(db, context.repository!)!;
      const ruleIds = plan.items.filter(item => item.outcome === "move").map(item => item.id);
      const result = await migrateLibraryRulesToCheckout(db, loadRuleCatalog(context.home), { repositoryKey: checkout.repositoryKey, checkoutPath: context.repository!, ruleIds });
      const items: MigrationItem[] = [
        ...result.written.map((rule): MigrationItem => ({ kind: "rule", id: rule.ruleId, outcome: "move", from: "database", to: rule.relativePath, ...rule.warnings.length === 0 ? {} : { reason: rule.warnings.join(" ") } })),
        ...result.alreadyInRepo.map((rule): MigrationItem => ({ kind: "rule", id: rule.ruleId, outcome: "keep", from: "database", ...rule.relativePath === undefined ? {} : { to: rule.relativePath } })),
        ...result.skipped.map(refused),
        ...result.failed.map((rule): MigrationItem => ({ kind: "rule", id: rule.ruleId, outcome: "refuse", from: "database", reason: rule.reason })),
      ];
      return { lines: [`Wrote ${result.written.length === 1 ? "1 rule" : `${result.written.length} rules`} into ${WORKTREE_RULES_FOLDER}/. Commit them.`], items };
    } finally {
      db.$client.close();
    }
  },
};
