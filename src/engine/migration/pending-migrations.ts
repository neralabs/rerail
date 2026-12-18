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
import { PACKS_FILE } from "../catalog/packs-file/packs-file.js";
import { REPOSITORY_MANIFEST_FILE } from "../catalog/repository-rules/repository-manifest.js";
import { treeConfiguration } from "../catalog/repository-rules/tree-configuration.js";
import { lookupCheckout } from "../catalog/repository-registry.js";
import { admitsPreBreakingCore, RERAIL_PACK_CORE_FLOOR, runningCoreVersion } from "../catalog/rule-catalog.js";
import { WORKTREE_RULES_FOLDER } from "../catalog/worktree-pack.js";
import { runGit } from "../git.js";
import { RERAIL_PACKAGE_NAME } from "../package-root.js";
import { openRerailDatabase, RERAIL_DATABASE_FILE } from "../storage/database.js";
import { libraryRules, ruleAttachments } from "../storage/schema.js";
import { readTextIfFile, UPGRADE_STEP_ORDER, UPGRADE_STEP_SCOPES, type MigrationItem, type UpgradeStepId, type UpgradeStepScope } from "./upgrade-migration.js";

/** Where a detector looks: the Rerail home, and the top level of the checkout it is asked about (none outside Git). */
export interface DetectionPlace {
  readonly home: string;
  readonly repository: string | undefined;
  readonly coreVersion: string;
}

/** A step with something to do, in one line. */
export interface PendingMigration {
  readonly step: UpgradeStepId;
  readonly scope: UpgradeStepScope;
  readonly summary: string;
}

/**
 * Each `path` pack the configuration of the working tree at `root` lists, as `rerail migrate` reports it: kept when its
 * `package.json` core range is one Rerail `coreVersion` runs, refused with why when the range admits a release before
 * the rule-language change.
 */
export function repositoryPackRanges(root: string, coreVersion: string): MigrationItem[] {
  const configuration = treeConfiguration(root, undefined, coreVersion, { anyCore: true });
  return (configuration.packs?.packs ?? []).flatMap((pack): MigrationItem[] => {
    if (pack.kind !== "repository") return [];
    const manifest = join(pack.path, "package.json");
    let parsed: unknown;
    try {
      parsed = JSON.parse(readTextIfFile(join(root, manifest)) ?? "{}");
    } catch {
      parsed = undefined;
    }
    const peers = typeof parsed === "object" && parsed !== null && "peerDependencies" in parsed ? parsed.peerDependencies : undefined;
    const range = typeof peers === "object" && peers !== null && RERAIL_PACKAGE_NAME in peers ? (peers as Record<string, unknown>)[RERAIL_PACKAGE_NAME] : undefined;
    if (typeof range !== "string" || !admitsPreBreakingCore(range)) return [{ kind: "pack", id: pack.path, outcome: "keep", from: manifest }];
    return [{
      kind: "pack",
      id: pack.path,
      outcome: "refuse",
      from: manifest,
      reason: `its core range ${range} admits Rerail releases before ${RERAIL_PACK_CORE_FLOOR}, whose rule language differs, and Rerail ${coreVersion} refuses such a pack.`,
    }];
  });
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

/** Each step's detector; a step whose pending state needs a rule compiled (`rule-syntax`) has none: `rerail migrate` reports it. */
const DETECTORS: Partial<Record<UpgradeStepId, (place: DetectionPlace & { readonly repository: string }) => string | undefined>> = {
  "personal-rules": place => {
    const unsynced = unsyncedPersonalRules(place.home);
    return unsynced === 0 ? undefined : `${unsynced === 1 ? "1 custom rule is" : `${unsynced} custom rules are`} kept only in this computer's database, not as a file in ${join(place.home, "rules")}/`;
  },
  "custom-rules": place => {
    const unmoved = unmovedCustomRules(place.home, place.repository);
    return unmoved === 0 ? undefined : `${unmoved === 1 ? "1 custom rule is" : `${unmoved} custom rules are`} kept in this computer's database, not in ${WORKTREE_RULES_FOLDER}/`;
  },
  "repository-packs": place => {
    const refused = repositoryPackRanges(place.repository, place.coreVersion).filter(item => item.outcome === "refuse").length;
    return refused === 0 ? undefined : `${refused === 1 ? "1 pack in the repository is" : `${refused} packs in the repository are`} refused by this Rerail`;
  },
  configuration: place => existsSync(join(place.repository, PACKS_FILE)) ? `${PACKS_FILE} can move into ${REPOSITORY_MANIFEST_FILE}` : undefined,
};

/** The steps with something to do for `place`, in their order. Never throws: a detector that fails to tell is skipped. */
export function pendingMigrations(place: DetectionPlace): PendingMigration[] {
  return UPGRADE_STEP_ORDER.flatMap(step => {
    const detect = DETECTORS[step];
    const scope = UPGRADE_STEP_SCOPES[step];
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
