/**
 * One-time idempotent migration from legacy SQLite `library_rules` (+ `rule_attachments`) into the filesystem
 * personal-rules layout (`$RERAIL_HOME/rules/` + `$RERAIL_HOME/config.json`).
 *
 * Invariants:
 * - Never writes inside any user repository or worktree.
 * - Validates preconditions (`config.json`, `$RERAIL_HOME/rules/` directory) before backing up, and reuses an
 *   existing pre-migration backup on retry rather than copying SQLite repeatedly.
 * - Commits `config.json` entries BEFORE writing any new rule file so partial failures or concurrent readers never
 *   see a repo-scoped or unattached rule default to `"*"`.
 * - Preserves each migrated rule's `updatedAt` mtime so Dashboard Overview does not report migrated rules as edited.
 * - Keeps legacy SQLite `library_rules` and `rule_attachments` rows archived in place for clean rollback.
 * - Writes `$RERAIL_HOME/personal-rules-migration.json` only when no recoverable conflicts remain, so helper
 *   conflicts stay incomplete and retryable instead of silently dropping active rules.
 */
import { createHash } from "node:crypto";
import { copyFileSync, existsSync, lstatSync, mkdirSync, readdirSync, readFileSync, rmSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { asc, eq } from "drizzle-orm";
import { replaceFileSync } from "../../file-replace.js";
import { withHomeLock } from "../../native/file-lock.js";
import { compareDeterministicStrings, stableJsonText } from "../../stable-json.js";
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
import type { LibraryRule } from "../repository-model.js";
import { readLibraryRow, storedLibraryRows, type StoredLibraryRow } from "../rule-library.js";
import {
  personalConfigPath,
  readPersonalConfig,
  updatePersonalConfig,
  type PersonalConfig,
  type PersonalRuleConfig,
} from "./personal-config.js";
import {
  clearPersonalCatalogCache,
  findPersonalRuleFileName,
  helperConflict,
  personalMigrationStatePath,
  personalRulesDirectory,
  writePersonalRuleFile,
  type WritePersonalRuleOptions,
  type WrittenPersonalRule,
} from "./personal-pack.js";
import type { RuleDocument } from "../rule-store.js";

export const PERSONAL_MIGRATION_SCHEMA = "rerail.personal-migration/1" as const;
export const PERSONAL_MIGRATION_VERSION = 1 as const;
const BACKUP_PREFIX = "pre-personal-rules-migration-";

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
  | {
    readonly status: "failed";
    readonly migratedCount: number;
    readonly error: string;
    readonly backupPath?: string;
    readonly skipped: readonly PersonalMigrationSkipped[];
  };

export interface PersonalMigrationOptions {
  readonly now?: Date;
  readonly lockWaitMs?: number;
  /** Test seam to simulate partial file-write failures during migration. */
  readonly writeRuleFile?: (home: string, document: RuleDocument, options: WritePersonalRuleOptions) => WrittenPersonalRule;
}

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

const BACKUP_COMPLETE_FILE = "backup-complete.json";
const MAX_KEPT_MIGRATION_BACKUPS = 2;

interface BackupCompleteMarker {
  /** SHA-256 digest of `library_rules` + `rule_attachments` rows and `config.json` bytes at backup time. */
  readonly inputDigest: string;
  readonly completedAt: string;
}

function readBackupCompleteMarker(backupDir: string): BackupCompleteMarker | undefined {
  const markerPath = join(backupDir, BACKUP_COMPLETE_FILE);
  const info = lstatSync(markerPath, { throwIfNoEntry: false });
  if (info === undefined || info.isSymbolicLink() || !info.isFile()) return undefined;
  try {
    const parsed = JSON.parse(readFileSync(markerPath, "utf8")) as Record<string, unknown>;
    if (typeof parsed.inputDigest !== "string" || typeof parsed.completedAt !== "string") {
      return undefined;
    }
    return { inputDigest: parsed.inputDigest, completedAt: parsed.completedAt };
  } catch {
    return undefined;
  }
}

/**
 * Computes a deterministic SHA-256 digest of the inputs this migration reads (`library_rules` rows, `library_rule`
 * rows in `rule_attachments`, and the parsed `$RERAIL_HOME/config.json`). Reading through SQLite captures
 * uncheckpointed WAL writes (`rerail.sqlite-wal`) while ignoring unrelated daemon/session writes in `rerail.sqlite`,
 * and hashing the parsed config treats an absent `config.json` identically to a default-valued one.
 */
function migrationInputDigest(
  config: PersonalConfig,
  rows: readonly StoredLibraryRow[],
  attached: ReadonlyMap<string, ReadonlyMap<string, readonly string[]>>,
): string {
  const hash = createHash("sha256");
  const sortedRows = [...rows].sort((a, b) => compareDeterministicStrings(a.ruleId, b.ruleId));
  for (const row of sortedRows) {
    const docText = typeof row.document === "string" ? row.document : (stableJsonText(row.document) ?? "");
    hash.update(
      `rule\0${row.ruleId}\0${row.kind}\0${row.revision}\0${row.payloadHash}\0${row.copiedFromRuleId ?? ""}\0${row.updatedAt}\0${row.changedByAgent ? "1" : "0"}\0${docText}\n`,
    );
  }
  for (const ruleId of [...attached.keys()].sort(compareDeterministicStrings)) {
    const byRepo = attached.get(ruleId)!;
    for (const repoKey of [...byRepo.keys()].sort(compareDeterministicStrings)) {
      const folders = [...byRepo.get(repoKey)!].sort(compareDeterministicStrings);
      hash.update(`attach\0${ruleId}\0${repoKey}\0${folders.join("\0")}\n`);
    }
  }
  hash.update(`config\0${stableJsonText(config) ?? ""}\n`);
  return `sha256:${hash.digest("hex")}`;
}

function sqliteTableExists(db: RerailDatabase, tableName: string): boolean {
  const row = db.$client
    .prepare("SELECT 1 AS present FROM sqlite_master WHERE type = 'table' AND name = ?")
    .get(tableName) as { present?: number } | undefined;
  return row?.present === 1;
}

function backupTimestamp(now: Date): string {
  return now.toISOString().replaceAll(":", "-").replaceAll(".", "-");
}

/**
 * Returns an existing completed pre-migration backup directory whose `backup-complete.json` marker matches
 * `inputDigest` (the SHA-256 of `library_rules`, `rule_attachments`, and `config.json`). Incomplete backups
 * (missing `backup-complete.json`) or backups from earlier migration inputs are ignored so a fresh backup is taken.
 */
function findExistingMigrationBackup(home: string, inputDigest: string): string | undefined {
  const backupsRoot = join(home, PERSONAL_BACKUPS_FOLDER);
  const info = lstatSync(backupsRoot, { throwIfNoEntry: false });
  if (info === undefined || info.isSymbolicLink() || !info.isDirectory()) return undefined;
  let entries: string[];
  try {
    entries = readdirSync(backupsRoot).filter(name => name.startsWith(BACKUP_PREFIX)).sort(compareDeterministicStrings);
  } catch {
    return undefined;
  }
  for (let index = entries.length - 1; index >= 0; index -= 1) {
    const candidate = join(backupsRoot, entries[index]!);
    const dirInfo = lstatSync(candidate, { throwIfNoEntry: false });
    if (dirInfo === undefined || dirInfo.isSymbolicLink() || !dirInfo.isDirectory()) continue;
    const dbInfo = lstatSync(join(candidate, RERAIL_DATABASE_FILE), { throwIfNoEntry: false });
    if (dbInfo?.isFile() !== true) continue;
    const marker = readBackupCompleteMarker(candidate);
    if (marker !== undefined && marker.inputDigest === inputDigest) {
      return candidate;
    }
  }
  return undefined;
}

/**
 * Removes incomplete stale backup folders and caps complete pre-migration backups to `maxKept`, always preserving
 * the oldest complete backup (the original pre-migration snapshot), the most recent complete backup(s), and
 * `protectedDir` (the just-written backup). Must be called AFTER the new backup's completion marker is written.
 */
function pruneOldMigrationBackups(
  backupsRoot: string,
  maxKept: number = MAX_KEPT_MIGRATION_BACKUPS,
  protectedDir?: string,
): void {
  const info = lstatSync(backupsRoot, { throwIfNoEntry: false });
  if (info === undefined || info.isSymbolicLink() || !info.isDirectory()) return;
  let entries: string[];
  try {
    entries = readdirSync(backupsRoot).filter(name => name.startsWith(BACKUP_PREFIX)).sort(compareDeterministicStrings);
  } catch {
    return;
  }
  const complete: Array<{ readonly path: string; readonly name: string; readonly completedAt: string }> = [];
  for (const name of entries) {
    const candidate = join(backupsRoot, name);
    const dirInfo = lstatSync(candidate, { throwIfNoEntry: false });
    if (dirInfo === undefined || dirInfo.isSymbolicLink() || !dirInfo.isDirectory()) continue;
    const dbInfo = lstatSync(join(candidate, RERAIL_DATABASE_FILE), { throwIfNoEntry: false });
    const marker = readBackupCompleteMarker(candidate);
    if (dbInfo?.isFile() === true && marker !== undefined) {
      complete.push({ path: candidate, name, completedAt: marker.completedAt });
    } else if (candidate !== protectedDir) {
      try {
        rmSync(candidate, { recursive: true, force: true });
      } catch {
        // Best-effort cleanup of incomplete backup directory.
      }
    }
  }
  complete.sort((a, b) => {
    const aMs = Date.parse(a.completedAt);
    const bMs = Date.parse(b.completedAt);
    if (Number.isFinite(aMs) && Number.isFinite(bMs) && aMs !== bMs) return aMs - bMs;
    const byText = compareDeterministicStrings(a.completedAt, b.completedAt);
    return byText !== 0 ? byText : compareDeterministicStrings(a.name, b.name);
  });
  if (complete.length <= maxKept) return;
  // Always keep complete[0] (the original pre-migration backup) and the newest (maxKept - 1) complete backups.
  const keepNewest = Math.max(1, maxKept - 1);
  const toDrop = complete.slice(1, complete.length - keepNewest);
  for (const stale of toDrop) {
    if (stale.path === protectedDir) continue;
    try {
      rmSync(stale.path, { recursive: true, force: true });
    } catch {
      // Best-effort pruning of middle backup directory.
    }
  }
}

async function ensureMigrationBackup(home: string, db: RerailDatabase, inputDigest: string, now: Date): Promise<string> {
  const existing = findExistingMigrationBackup(home, inputDigest);
  if (existing !== undefined) return existing;

  const backupsRoot = join(home, PERSONAL_BACKUPS_FOLDER);
  const madeRoot = mkdirSync(backupsRoot, { recursive: true, mode: 0o700 }) !== undefined;
  keepFolderPrivate(backupsRoot, { made: madeRoot });

  const baseName = `${BACKUP_PREFIX}${backupTimestamp(now)}`;
  let backupDir = join(backupsRoot, baseName);
  for (let suffix = 2; lstatSync(backupDir, { throwIfNoEntry: false }) !== undefined; suffix += 1) {
    backupDir = join(backupsRoot, `${baseName}-${suffix}`);
  }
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
  const marker: BackupCompleteMarker = {
    inputDigest,
    completedAt: now.toISOString(),
  };
  const markerPath = join(backupDir, BACKUP_COMPLETE_FILE);
  replaceFileSync(markerPath, `${JSON.stringify(marker, null, 2)}\n`, { mode: 0o600 });
  keepPrivate(markerPath);
  pruneOldMigrationBackups(backupsRoot, MAX_KEPT_MIGRATION_BACKUPS, backupDir);
  return backupDir;
}

function attachmentsByRule(db: RerailDatabase): Map<string, Map<string, string[]>> {
  if (!sqliteTableExists(db, "rule_attachments")) return new Map();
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
  rule: LibraryRule,
): PersonalRuleConfig {
  const metadata = {
    ...(rule.copiedFromRuleId === null ? {} : { copiedFromRuleId: rule.copiedFromRuleId }),
    ...(rule.changedByAgent ? { changedByAgent: true as const } : {}),
    ...(rule.document.kind === "conversation" && rule.revision !== 1 ? { revision: rule.revision } : {}),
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

/** Verifies `$RERAIL_HOME/rules/` is not a symlink/regular file and creates it before taking a backup. */
function validateRulesDirectory(home: string): string {
  const rulesDir = personalRulesDirectory(home);
  const info = lstatSync(rulesDir, { throwIfNoEntry: false });
  if (info !== undefined) {
    if (info.isSymbolicLink()) throw new Error(`${rulesDir} is a symbolic link`);
    if (!info.isDirectory()) throw new Error(`${rulesDir} is not a directory`);
    return rulesDir;
  }
  const made = mkdirSync(rulesDir, { recursive: true, mode: 0o700 }) !== undefined;
  keepFolderPrivate(rulesDir, { made });
  return rulesDir;
}

/**
 * Runs the one-time SQLite `library_rules` -> `$RERAIL_HOME/rules/` + `$RERAIL_HOME/config.json` migration if not
 * already completed on this `$RERAIL_HOME`. Never throws on lock/read failures — returns `{ status: "failed" }`.
 */
export async function migratePersonalRulesIfNeeded(
  home: string = defaultRerailHome(),
  options: PersonalMigrationOptions = {},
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
        waitMs: options.lockWaitMs ?? 5_000,
        withoutEngine: "folder",
        busy: () => new Error("another Rerail process is migrating personal rules"),
      },
      async () => await runMigrationLocked(resolvedHome, dbPath, options),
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

interface PlannedMigrationRule {
  readonly rule: LibraryRule;
  readonly ruleId: string;
  readonly alreadyOnDisk: boolean;
  readonly configEntry: PersonalRuleConfig;
}

async function runMigrationLocked(
  home: string,
  dbPath: string,
  options: PersonalMigrationOptions,
): Promise<PersonalMigrationOutcome> {
  const now = options.now ?? new Date();
  const writeRule = options.writeRuleFile ?? writePersonalRuleFile;

  const recheck = readPersonalMigrationState(home);
  if (recheck !== undefined && recheck.version >= PERSONAL_MIGRATION_VERSION) {
    return { status: "already-migrated", migratedCount: 0, skipped: [] };
  }

  let db: RerailDatabase | undefined;
  let backupPath: string | undefined;
  let migratedCount = 0;
  const skipped: PersonalMigrationSkipped[] = [];
  const addedConfigRuleIds = new Set<string>();
  const writtenRuleIds = new Set<string>();
  try {
    db = openRerailDatabase(dbPath, { readonly: true });
    if (!sqliteTableExists(db, "library_rules")) {
      return { status: "nothing-to-migrate", migratedCount: 0, skipped: [] };
    }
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

    // Validate preconditions BEFORE creating any backup so repeated failures do not copy SQLite repeatedly.
    const preflightConfig = readPersonalConfig(home);
    if (!preflightConfig.ok) {
      return { status: "failed", migratedCount: 0, error: preflightConfig.reason, skipped: [] };
    }
    const rulesDir = validateRulesDirectory(home);

    const attached = attachmentsByRule(db);
    const planned: PlannedMigrationRule[] = [];
    const helperConflicts: PersonalMigrationSkipped[] = [];
    const batchHelpers = new Map<string, string>();

    for (const row of rows) {
      const read = readLibraryRow(row, dbPath);
      if (!read.ok) {
        skipped.push({ ruleId: row.ruleId, reason: read.quarantined.reason });
        continue;
      }
      const { rule } = read;
      const ruleId = rule.document.rule.id;
      const alreadyOnDisk = findPersonalRuleFileName(home, ruleId) !== undefined;
      if (!alreadyOnDisk && rule.document.kind === "rerail") {
        const files = storedRerailRuleOf(rule.document.rule).files;
        let conflict = helperConflict(rulesDir, files);
        if (conflict === undefined) {
          for (const [relPath, content] of Object.entries(files)) {
            const prior = batchHelpers.get(relPath);
            if (prior !== undefined && prior !== content) {
              conflict = `helper file ${relPath} conflicts with another migrated rule`;
              break;
            }
          }
        }
        if (conflict !== undefined) {
          const item = { ruleId, reason: conflict };
          helperConflicts.push(item);
          skipped.push(item);
          continue;
        }
        for (const [relPath, content] of Object.entries(files)) batchHelpers.set(relPath, content);
      }
      planned.push({
        rule,
        ruleId,
        alreadyOnDisk,
        configEntry: ruleConfigFromAttachments(attached.get(ruleId), rule),
      });
    }

    const inputDigest = migrationInputDigest(preflightConfig.config, rows, attached);
    backupPath = await ensureMigrationBackup(home, db, inputDigest, now);

    // Commit `config.json` entries under the config lock BEFORE creating any rule files so a partial failure
    // or concurrent read never sees a new repo-scoped or unattached rule file default to "*".
    // For any rule whose file is not yet on disk, rebuild targeting from current SQLite attachments so attachments
    // added after a failed migration attempt are never lost to stale config entries.
    if (planned.length > 0) {
      updatePersonalConfig(home, current => {
        const nextRules: Record<string, PersonalRuleConfig> = { ...current.rules };
        for (const item of planned) {
          if (!item.alreadyOnDisk || !Object.hasOwn(nextRules, item.ruleId)) {
            if (!Object.hasOwn(nextRules, item.ruleId)) addedConfigRuleIds.add(item.ruleId);
            nextRules[item.ruleId] = item.configEntry;
          }
        }
        return { ...current, rules: nextRules };
      });
    }

    for (const item of planned) {
      if (!item.alreadyOnDisk) {
        writeRule(home, item.rule.document, { skipConfigUpdate: true, mtimeMs: item.rule.updatedAt });
      }
      writtenRuleIds.add(item.ruleId);
      migratedCount += 1;
    }

    if (helperConflicts.length > 0) {
      // Leave migration incomplete so the user sees the conflict + backup path and can resolve and retry.
      clearPersonalCatalogCache(home);
      const conflictSummary = helperConflicts.map(item => `${item.ruleId} (${item.reason})`).join("; ");
      return {
        status: "failed",
        migratedCount,
        backupPath,
        error: `helper file conflict kept ${helperConflicts.length} ${helperConflicts.length === 1 ? "rule" : "rules"} from migrating: ${conflictSummary}`,
        skipped,
      };
    }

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
    const unwrittenAdded = [...addedConfigRuleIds].filter(id => !writtenRuleIds.has(id));
    if (unwrittenAdded.length > 0) {
      try {
        updatePersonalConfig(home, current => {
          const nextRules = { ...current.rules };
          for (const id of unwrittenAdded) delete nextRules[id];
          return { ...current, rules: nextRules };
        });
      } catch {
        // Best-effort cleanup of unwritten config entries; retry also rebuilds targeting for missing files.
      }
    }
    clearPersonalCatalogCache(home);
    return {
      status: "failed",
      migratedCount,
      ...(backupPath === undefined ? {} : { backupPath }),
      error: error instanceof Error ? error.message : String(error),
      skipped,
    };
  } finally {
    db?.$client.close();
  }
}

/** Concise summary printed after migrating personal rules (includes backup path and any skipped rules). */
export function formatPersonalMigrationSummary(outcome: PersonalMigrationOutcome): string | undefined {
  if (outcome.status !== "migrated") return undefined;
  if (outcome.migratedCount === 0 && outcome.skipped.length === 0) return undefined;
  const lines: string[] = [];
  if (outcome.migratedCount > 0) {
    const noun = outcome.migratedCount === 1 ? "personal rule" : "personal rules";
    const skipNote = outcome.skipped.length > 0 ? ` (${outcome.skipped.length} skipped)` : "";
    lines.push(`Migrated ${outcome.migratedCount} ${noun} to ~/.rerail/rules/${skipNote} (backup: ${outcome.backupPath}).`);
  } else {
    const noun = outcome.skipped.length === 1 ? "personal rule" : "personal rules";
    lines.push(`Skipped ${outcome.skipped.length} ${noun} during migration (backup: ${outcome.backupPath}):`);
  }
  for (const item of outcome.skipped) {
    lines.push(`  Skipped ${item.ruleId}: ${item.reason}`);
  }
  return lines.join("\n");
}

/** Concise stderr message for a failed personal rules migration, naming the error, backup path, and any skipped rules. */
export function formatPersonalMigrationFailure(outcome: Extract<PersonalMigrationOutcome, { readonly status: "failed" }>): string;
export function formatPersonalMigrationFailure(outcome: PersonalMigrationOutcome): string | undefined;
export function formatPersonalMigrationFailure(outcome: PersonalMigrationOutcome): string | undefined {
  if (outcome.status !== "failed") return undefined;
  const backupNote = outcome.backupPath === undefined ? "" : ` (backup: ${outcome.backupPath})`;
  const lines = [`Personal rules migration failed: ${outcome.error}${backupNote}`];
  for (const item of outcome.skipped) {
    lines.push(`  Skipped ${item.ruleId}: ${item.reason}`);
  }
  return lines.join("\n");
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
