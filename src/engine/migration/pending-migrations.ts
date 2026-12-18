/**
 * Whether `rerail migrate` has something to do, told cheaply (no rule compiled, no network, the database read-only) for
 * `rerail update`, `rerail status` and the dashboard: one detector per step, each answering in one line.
 */
import { existsSync } from "node:fs";
import { join } from "node:path";
import { and, eq, isNull, sql } from "drizzle-orm";
import { homeRulesFilePath, readHomeRulesFile } from "../catalog/home-rules/home-rules-file.js";
import { textRealPath } from "../catalog/checkout-control.js";
import { ruleFilenameSlug } from "../catalog/migration/rule-migration.js";
import { rerailFilesToPort } from "../catalog/migration/rule-syntax-migration.js";
import { PACKS_FILE } from "../catalog/packs-file/packs-file.js";
import { REPOSITORY_MANIFEST_FILE } from "../catalog/repository-rules/repository-manifest.js";
import { lookupCheckout } from "../catalog/repository-registry.js";
import { runningCoreVersion } from "../catalog/rule-catalog.js";
import { WORKTREE_RULES_FOLDER } from "../catalog/worktree-pack.js";
import { runGit } from "../git.js";
import { openRerailDatabase, RERAIL_DATABASE_FILE } from "../storage/database.js";
import { libraryRules, ruleAttachments } from "../storage/schema.js";
import { installedPackRefreshPending } from "../catalog/migration/installed-pack-refresh-state.js";
import { repositoryPackPlans, repositoryPacksSummary } from "./repository-packs.js";
import { UPGRADE_STEP_ORDER, UPGRADE_STEP_SCOPES, type UpgradeStepScope } from "./upgrade-migration.js";

/** Machine pack refresh is a notice, not a source-migration step selectable with `--only`. */
export const MIGRATION_NOTICE_ORDER = ["installed-packs", ...UPGRADE_STEP_ORDER] as const;

/** Where a detector looks: the Rerail home, and the top level of the checkout it is asked about (none outside Git). */
export interface DetectionPlace {
  readonly home: string;
  readonly repository: string | undefined;
  readonly coreVersion: string;
}

/** A step with something to do, in one line. */
export interface PendingMigration {
  readonly step: (typeof MIGRATION_NOTICE_ORDER)[number];
  readonly scope: UpgradeStepScope;
  readonly summary: string;
}

/** How many custom rules attached to the repository at `root` this machine's database holds and its `.rerail/rules/` does not. */
function unmovedCustomRules(home: string, root: string): number {
  const path = join(home, RERAIL_DATABASE_FILE);
  if (!existsSync(path)) return 0;
  const db = openRerailDatabase(path, { readonly: true });
  try {
    const checkout = lookupCheckout(db, root);
    if (checkout === undefined) return 0;
    const ids = db.selectDistinct({ ruleId: libraryRules.ruleId }).from(ruleAttachments)
      .innerJoin(libraryRules, eq(libraryRules.ruleId, ruleAttachments.sourceId))
      .where(and(eq(ruleAttachments.sourceKind, "library_rule"), eq(ruleAttachments.repositoryKey, checkout.repositoryKey), isNull(libraryRules.copiedFromRuleId)))
      .all();
    const rules = join(root, WORKTREE_RULES_FOLDER);
    const homeRules = readHomeRulesFile(home);
    // A rule the person chose to keep personal is not asked about again.
    const personal = new Set(homeRules.state === "ok" ? Object.entries(homeRules.file.rules).filter(([, entry]) => entry.personal === true).map(([id]) => id) : []);
    return ids.filter(({ ruleId }) => {
      if (personal.has(ruleId)) return false;
      const slug = ruleFilenameSlug(ruleId);
      return !existsSync(join(rules, `${slug}.rerail`)) && !existsSync(join(rules, `${slug}.json`));
    }).length;
  } finally {
    db.$client.close();
  }
}

/**
 * How many custom rules this machine's database holds without a file in the Rerail home's `rules/` in step with them:
 * every one before the first sync (no `rules.json`), and after it those with no record, or an export under way. Edits on
 * either side since are the sync's (the daemon's, or the next `rerail migrate`), not a pending migration.
 */
function unsyncedPersonalRules(home: string): number {
  const path = join(home, RERAIL_DATABASE_FILE);
  if (!existsSync(path)) return 0;
  const db = openRerailDatabase(path, { readonly: true });
  try {
    const [rows] = db.all<{ count: number }>(sql`SELECT count(*) AS count FROM library_rules`);
    if (rows === undefined || rows.count === 0) return 0;
    const [table] = db.all<{ name: string }>(sql`SELECT name FROM sqlite_master WHERE type = 'table' AND name = 'home_rule_records'`);
    if (table === undefined || !existsSync(homeRulesFilePath(home))) return rows.count;
    const [open] = db.all<{ count: number }>(sql`SELECT count(*) AS count FROM library_rules
      WHERE rule_id NOT IN (SELECT rule_id FROM home_rule_records WHERE pending_row_digest IS NULL)`);
    return open?.count ?? 0;
  } finally {
    db.$client.close();
  }
}

/** Each step's detector. `rule-syntax`'s reads the rule files as text: whether a port loads is `rerail migrate`'s to say. */
const DETECTORS: Partial<Record<PendingMigration["step"], (place: DetectionPlace & { readonly repository: string }) => string | undefined>> = {
  "installed-packs": place => installedPackRefreshPending(place.home, place.coreVersion)
    ? `installed rule packs need a refresh for Rerail ${place.coreVersion}` : undefined,
  "personal-rules": place => {
    const unsynced = unsyncedPersonalRules(place.home);
    return unsynced === 0 ? undefined : `${unsynced === 1 ? "1 custom rule is" : `${unsynced} custom rules are`} kept only in this computer's database, not as a file in ${join(place.home, "rules")}/`;
  },
  "custom-rules": place => {
    const unmoved = unmovedCustomRules(place.home, place.repository);
    return unmoved === 0 ? undefined : `${unmoved === 1 ? "1 custom rule is" : `${unmoved} custom rules are`} kept in this computer's database, not in ${WORKTREE_RULES_FOLDER}/`;
  },
  "repository-packs": place => repositoryPacksSummary(repositoryPackPlans(place.repository, place.coreVersion)),
  "rule-syntax": place => {
    const files = rerailFilesToPort(place.repository, place.coreVersion);
    return files === 0 ? undefined : `${files === 1 ? "1 .rerail rule file is" : `${files} .rerail rule files are`} not marked with the rule language they are written for, or need a port`;
  },
  configuration: place => existsSync(join(place.repository, PACKS_FILE)) ? `${PACKS_FILE} can move into ${REPOSITORY_MANIFEST_FILE}` : undefined,
};

/** The steps with something to do for `place`, in their order. Never throws: a detector that fails to tell is skipped. */
export function pendingMigrations(place: DetectionPlace): PendingMigration[] {
  return MIGRATION_NOTICE_ORDER.flatMap(step => {
    const detect = DETECTORS[step];
    const scope = step === "installed-packs" ? "machine" : UPGRADE_STEP_SCOPES[step];
    if (detect === undefined || (scope === "repository" && place.repository === undefined)) return [];
    try {
      const summary = detect({ ...place, repository: place.repository ?? "" });
      return summary === undefined ? [] : [{ step, scope, summary }];
    } catch {
      return [];
    }
  });
}

/** The top level of the Git checkout `folder` is in, its real path; undefined outside Git. */
export function repositoryAt(folder: string): string | undefined {
  const top = runGit(folder, ["rev-parse", "--show-toplevel"]);
  return top.status === 0 ? textRealPath(top.stdout.replace(/\n$/u, "")) : undefined;
}

/**
 * What `rerail update` and `rerail status` say of the migrations pending for `home` and the checkout `workspace` is in:
 * a line for this computer's, to apply now, and one for the repository's, which wait for the team. None when nothing
 * is pending. Never throws.
 */
export function pendingMigrationLines(home: string, workspace: string, coreVersion: string = runningCoreVersion()): string[] {
  let repository: string | undefined;
  try {
    repository = repositoryAt(workspace);
  } catch {
    repository = undefined;
  }
  const pending = pendingMigrations({ home, repository, coreVersion });
  const machine = pending.filter(entry => entry.scope === "machine").map(entry => entry.summary);
  const team = pending.filter(entry => entry.scope === "repository").map(entry => entry.summary);
  return [
    ...machine.length === 0 ? [] : [`A migration of this computer's Rerail is pending (${machine.join("; ")}): run rerail migrate --apply.`],
    ...team.length === 0 ? [] : [`This repository can move to Rerail ${coreVersion}'s formats (${team.join("; ")}): rerail migrate shows the plan. It runs as it is until then; apply it with --repository-files once everyone who scans it runs Rerail ${coreVersion} or later.`],
  ];
}
