/**
 * One-time idempotent migration from legacy SQLite `library_rules` (+ `rule_attachments`) into the filesystem
 * personal-rules layout (`$RERAIL_HOME/rules/` + `$RERAIL_HOME/config.json`).
 *
 * Invariants:
 * - Never writes inside any user repository or worktree.
 * - Always backs up `rerail.sqlite` (and any existing `config.json`) before writing files when there are rows to migrate.
 * - Keeps legacy SQLite `library_rules` and `rule_attachments` rows archived in place so rollbacks to older Rerail
 *   binaries continue working cleanly.
 * - Writes `$RERAIL_HOME/personal-rules-migration.json` only after all files and `config.json` succeed, so each machine
 *   migrates once and runtime stops reading archived SQLite `library_rules` rows to prevent double-running.
 */
import { copyFileSync, existsSync, lstatSync, mkdirSync, readFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { asc, eq } from "drizzle-orm";
import { replaceFileSync } from "../../file-replace.js";
import { withHomeLock } from "../../native/file-lock.js";
import { compareDeterministicStrings } from "../../stable-json.js";
import { openRerailDatabase, type RerailDatabase } from "../../storage/database.js";
import { keepFolderPrivate, keepPrivate } from "../../storage/private-files.js";
import {
  defaultRerailHome,
  PERSONAL_BACKUPS_FOLDER,
  PERSONAL_CONFIG_FILE,
  RERAIL_DATABASE_FILE,
} from "../../storage/rerail-home.js";
import { ruleAttachments } from "../../storage/schema.js";
import { storedRerailRuleOf } from "../rerail-rules/created-rerail-rule.js";
import { readLibraryRow, storedLibraryRows } from "../rule-library.js";
import {
  personalConfigPath,
  readPersonalConfig,
  writePersonalConfig,
  type PersonalConfig,
  type PersonalRuleConfig,
} from "./personal-config.js";
import {
  clearPersonalCatalogCache,
  findPersonalRuleFileName,
  personalMigrationStatePath,
  personalRulesDirectory,
  writePersonalRuleFile,
} from "./personal-pack.js";

export const PERSONAL_MIGRATION_SCHEMA = "rerail.personal-migration/1" as const;
export const PERSONAL_MIGRATION_VERSION = 1 as const;

export interface PersonalMigrationSkipped {
  readonly ruleId: string;
  readonly reason: string;
}

export interface PersonalMigrationState {
  readonly schema: typeof PERSONAL_MIGRATION_SCHEMA;
  readonly version: number;
  readonly completedAt: string;
  readonly migratedRules: number;
  readonly backupPath?: string;
  readonly skipped?: readonly PersonalMigrationSkipped[];
}

export type PersonalMigrationOutcome =
  | { readonly status: "already-migrated"; readonly migratedCount: 0; readonly skipped: readonly PersonalMigrationSkipped[] }
  | { readonly status: "nothing-to-migrate"; readonly migratedCount: 0; readonly skipped: readonly PersonalMigrationSkipped[] }
  | {
    readonly status: "migrated";
    readonly migratedCount: number;
    readonly backupPath: string;
    readonly skipped: readonly PersonalMigrationSkipped[];
  }
  | { readonly status: "failed"; readonly migratedCount: 0; readonly error: string; readonly skipped: readonly PersonalMigrationSkipped[] };

export function readPersonalMigrationState(home: string = defaultRerailHome()): PersonalMigrationState | undefined {
  const path = personalMigrationStatePath(home);
  try {
    const info = lstatSync(path, { throwIfNoEntry: false });
    if (info === undefined || !info.isFile()) return undefined;
    const parsed = JSON.parse(readFileSync(path, "utf8")) as Partial<PersonalMigrationState>;
    if (typeof parsed !== "object" || parsed === null || typeof parsed.version !== "number") return undefined;
    return parsed as PersonalMigrationState;
  } catch {
    return undefined;
  }
}

function writeMigrationState(home: string, state: PersonalMigrationState): void {
  const path = personalMigrationStatePath(home);
  const parent = dirname(path);
  const made = mkdirSync(parent, { recursive: true, mode: 0o700 }) !== undefined;
  keepFolderPrivate(parent, { made });
  replaceFileSync(path, `${JSON.stringify(state, null, 2)}\n`, { mode: 0o600 });
  keepPrivate(path);
}

function backupTimestamp(now: Date): string {
  return now.toISOString().replaceAll(":", "-").replaceAll(".", "-");
}

async function createMigrationBackup(home: string, db: RerailDatabase, now: Date): Promise<string> {
  const backupsRoot = join(home, PERSONAL_BACKUPS_FOLDER);
  const madeRoot = mkdirSync(backupsRoot, { recursive: true, mode: 0o700 }) !== undefined;
  keepFolderPrivate(backupsRoot, { made: madeRoot });

  const backupDir = join(backupsRoot, `pre-personal-rules-migration-${backupTimestamp(now)}`);
  const madeDir = mkdirSync(backupDir, { recursive: true, mode: 0o700 }) !== undefined;
  keepFolderPrivate(backupDir, { made: madeDir });

  const backupDbPath = join(backupDir, RERAIL_DATABASE_FILE);
  await db.$client.backup(backupDbPath);
  keepPrivate(backupDbPath);

  const configPath = personalConfigPath(home);
  const configStat = lstatSync(configPath, { throwIfNoEntry: false });
  if (configStat?.isFile() === true) {
    const backupConfigPath = join(backupDir, PERSONAL_CONFIG_FILE);
    copyFileSync(configPath, backupConfigPath);
    keepPrivate(backupConfigPath);
  }
  return backupDir;
}

function attachmentsByRule(db: RerailDatabase): Map<string, Map<string, string[]>> {
  const rows = db
    .select({
      sourceId: ruleAttachments.sourceId,
      repositoryKey: ruleAttachments.repositoryKey,
      folder: ruleAttachments.folder,
    })
    .from(ruleAttachments)
    .where(eq(ruleAttachments.sourceKind, "library_rule"))
    .orderBy(asc(ruleAttachments.sourceId), asc(ruleAttachments.repositoryKey), asc(ruleAttachments.folder))
    .all();

  const byRule = new Map<string, Map<string, string[]>>();
  for (const row of rows) {
    let byRepo = byRule.get(row.sourceId);
    if (byRepo === undefined) {
      byRepo = new Map();
      byRule.set(row.sourceId, byRepo);
    }
    const existing = byRepo.get(row.repositoryKey) ?? [];
    if (!existing.includes(row.folder)) existing.push(row.folder);
    byRepo.set(row.repositoryKey, existing);
  }
  return byRule;
}

function ruleConfigFromAttachments(
  byRepo: ReadonlyMap<string, readonly string[]> | undefined,
  copiedFromRuleId: string | null,
  changedByAgent: boolean,
): PersonalRuleConfig {
  const metadata = {
    ...(copiedFromRuleId === null ? {} : { copiedFromRuleId }),
    ...(changedByAgent ? { changedByAgent: true as const } : {}),
  };
  if (byRepo === undefined || byRepo.size === 0) {
    return { repositories: [], ...metadata };
  }
  const repoKeys = [...byRepo.keys()].sort(compareDeterministicStrings);
  const normalizedPerRepo = repoKeys.map(key => [...new Set(byRepo.get(key)!)].sort(compareDeterministicStrings));
  const firstFolders = normalizedPerRepo[0]!;
  const uniform = normalizedPerRepo.every(
    folders => folders.length === firstFolders.length && folders.every((f, i) => f === firstFolders[i]),
  );
  if (uniform) {
    const wholeRepoOnly = firstFolders.length === 1 && firstFolders[0] === "";
    return {
      repositories: repoKeys,
      ...(wholeRepoOnly ? {} : { folders: firstFolders }),
      ...metadata,
    };
  }
  const repositoryFolders: Record<string, readonly string[]> = {};
  for (let i = 0; i < repoKeys.length; i += 1) {
    repositoryFolders[repoKeys[i]!] = normalizedPerRepo[i]!;
  }
  return {
    repositories: repoKeys,
    repositoryFolders,
    ...metadata,
  };
}

/** Detects whether writing `files` into `rulesDir` would overwrite a helper file with different bytes or follow a symlink. */
function helperConflict(rulesDir: string, files: Readonly<Record<string, string>>): string | undefined {
  for (const [relPath, content] of Object.entries(files)) {
    const target = join(rulesDir, ...relPath.split("/"));
    const rel = relative(rulesDir, target);
    if (rel === "" || rel.startsWith("..") || rel.startsWith("/") || rel.includes("\\..")) {
      return `helper file ${relPath} escapes ${rulesDir}`;
    }
    const info = lstatSync(target, { throwIfNoEntry: false });
    if (info === undefined) continue;
    if (info.isSymbolicLink()) return `helper path ${relPath} is a symbolic link`;
    if (!info.isFile()) return `helper path ${relPath} is not a regular file`;
    const existing = readFileSync(target, "utf8");
    if (existing !== content) return `helper file ${relPath} already exists with different content`;
  }
  return undefined;
}

/**
 * Runs the one-time SQLite `library_rules` -> `$RERAIL_HOME/rules/` + `$RERAIL_HOME/config.json` migration if not
 * already completed on this `$RERAIL_HOME`. Never throws on lock/read failures — returns `{ status: "failed" }`.
 */
export async function migratePersonalRulesIfNeeded(
  home: string = defaultRerailHome(),
  options: { readonly now?: Date } = {},
): Promise<PersonalMigrationOutcome> {
  const resolvedHome = resolve(home);
  const existingState = readPersonalMigrationState(resolvedHome);
  if (existingState !== undefined && existingState.version >= PERSONAL_MIGRATION_VERSION) {
    return { status: "already-migrated", migratedCount: 0, skipped: [] };
  }

  const dbPath = join(resolvedHome, RERAIL_DATABASE_FILE);
  if (!existsSync(dbPath)) {
    return { status: "nothing-to-migrate", migratedCount: 0, skipped: [] };
  }

  try {
    return await withHomeLock(
      resolvedHome,
      {
        name: "personal-rules-migration",
        waitMs: 5_000,
        withoutEngine: "folder",
        busy: () => new Error("another Rerail process is migrating personal rules"),
      },
      async () => await runMigrationLocked(resolvedHome, dbPath, options.now ?? new Date()),
    );
  } catch (error) {
    return {
      status: "failed",
      migratedCount: 0,
      error: error instanceof Error ? error.message : String(error),
      skipped: [],
    };
  }
}

async function runMigrationLocked(home: string, dbPath: string, now: Date): Promise<PersonalMigrationOutcome> {
  const recheck = readPersonalMigrationState(home);
  if (recheck !== undefined && recheck.version >= PERSONAL_MIGRATION_VERSION) {
    return { status: "already-migrated", migratedCount: 0, skipped: [] };
  }

  let db: RerailDatabase | undefined;
  try {
    db = openRerailDatabase(dbPath, { readonly: true });
    const rows = storedLibraryRows(db);
    if (rows.length === 0) {
      // Fresh DB or no legacy library rules: record completion without creating an empty backups/ folder.
      writeMigrationState(home, {
        schema: PERSONAL_MIGRATION_SCHEMA,
        version: PERSONAL_MIGRATION_VERSION,
        completedAt: now.toISOString(),
        migratedRules: 0,
      });
      clearPersonalCatalogCache(home);
      return { status: "nothing-to-migrate", migratedCount: 0, skipped: [] };
    }

    const configRead = readPersonalConfig(home);
    if (!configRead.ok) {
      return { status: "failed", migratedCount: 0, error: configRead.reason, skipped: [] };
    }

    const backupPath = await createMigrationBackup(home, db, now);
    const attached = attachmentsByRule(db);
    const rulesDir = personalRulesDirectory(home);
    const nextRules: Record<string, PersonalRuleConfig> = { ...configRead.config.rules };
    const skipped: PersonalMigrationSkipped[] = [];
    let migratedCount = 0;

    for (const row of rows) {
      const read = readLibraryRow(row, dbPath);
      if (!read.ok) {
        skipped.push({ ruleId: row.ruleId, reason: read.quarantined.reason });
        continue;
      }
      const { rule } = read;
      const ruleId = rule.document.rule.id;
      const alreadyOnDisk = findPersonalRuleFileName(home, ruleId) !== undefined;
      if (!alreadyOnDisk) {
        if (rule.document.kind === "rerail") {
          const conflict = helperConflict(rulesDir, storedRerailRuleOf(rule.document.rule).files);
          if (conflict !== undefined) {
            skipped.push({ ruleId, reason: conflict });
            continue;
          }
        }
        writePersonalRuleFile(home, rule.document, { skipConfigUpdate: true });
      }
      if (!Object.hasOwn(nextRules, ruleId)) {
        nextRules[ruleId] = ruleConfigFromAttachments(attached.get(ruleId), rule.copiedFromRuleId, rule.changedByAgent);
      }
      migratedCount += 1;
    }

    const updatedConfig: PersonalConfig = {
      defaultLocation: configRead.config.defaultLocation,
      rules: nextRules,
      packs: configRead.config.packs,
      ...(configRead.config.extra === undefined ? {} : { extra: configRead.config.extra }),
    };
    writePersonalConfig(home, updatedConfig);
    writeMigrationState(home, {
      schema: PERSONAL_MIGRATION_SCHEMA,
      version: PERSONAL_MIGRATION_VERSION,
      completedAt: now.toISOString(),
      migratedRules: migratedCount,
      backupPath,
      ...(skipped.length > 0 ? { skipped } : {}),
    });
    clearPersonalCatalogCache(home);
    return { status: "migrated", migratedCount, backupPath, skipped };
  } catch (error) {
    return {
      status: "failed",
      migratedCount: 0,
      error: error instanceof Error ? error.message : String(error),
      skipped: [],
    };
  } finally {
    db?.$client.close();
  }
}

/** Concise one-line summary printed after migrating personal rules during `rerail update` or first run. */
export function formatPersonalMigrationSummary(outcome: PersonalMigrationOutcome): string | undefined {
  if (outcome.status !== "migrated" || outcome.migratedCount === 0) return undefined;
  const noun = outcome.migratedCount === 1 ? "personal rule" : "personal rules";
  const skipNote = outcome.skipped.length > 0 ? ` (${outcome.skipped.length} skipped)` : "";
  return `Migrated ${outcome.migratedCount} ${noun} to ~/.rerail/rules/${skipNote} (backup saved).`;
}

/**
 * First-run fallback for daemon and CLI startup (when upgraded outside `rerail update`).
 * Short-circuits with a single `lstat` once `$RERAIL_HOME/personal-rules-migration.json` exists and never throws.
 */
export async function ensurePersonalRulesMigrated(home: string = defaultRerailHome()): Promise<PersonalMigrationOutcome> {
  const existing = readPersonalMigrationState(home);
  if (existing !== undefined && existing.version >= PERSONAL_MIGRATION_VERSION) {
    return { status: "already-migrated", migratedCount: 0, skipped: [] };
  }
  return await migratePersonalRulesIfNeeded(home);
}
