/**
 * Migration of machine-local library rules (`library_rules`) into repository-owned `.rerail/rules/` files.
 *
 * Discovery (`findMovableLibraryRules`) inspects attached library rules per repository, separates movable rules from
 * skipped rules (copies of By Rerail rules, quarantined rows, and turned-off rules), and identifies existing checkouts
 * on disk.
 * Writing (`migrateLibraryRulesToCheckout`) materializes rules into `<checkout>/.rerail/rules/` without mutating the
 * database or running git writes, validating every written rule through `worktreeRuleCatalog` and rolling back on load
 * failure. Cleanup (`cleanMigratedLibraryRules`) removes library attachments (and orphaned library rows) once rules
 * exist and match on the repository's default branch (or in the checkout when forced), while preserving `rule_settings`.
 */
import { existsSync, lstatSync, mkdirSync, mkdtempSync, readFileSync, rmdirSync, rmSync, writeFileSync } from "node:fs";
import { stat } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { and, asc, eq, inArray, isNull } from "drizzle-orm";
import { compiledCodeRuleLanguageNotSupported } from "../../code-rule/code-rule-compile.js";
import type { CodeRuleLanguageNotSupported } from "../../code-rule/code-rule-language-support.js";
import { codeRuleSchema, type CodeRule } from "../../code-rule/code-rule-schema.js";
import { removeScratch, replaceFileSync } from "../../file-replace.js";
import { GitUnavailableError, runGitAsync } from "../../git.js";
import { compareDeterministicStrings, stableJsonText } from "../../stable-json.js";
import type { RerailDatabase } from "../../storage/database.js";
import {
  checkouts,
  libraryRules,
  repositories,
  ruleAttachments,
  ruleCatalogIdentities,
  ruleSettings,
  type RuleKind,
} from "../../storage/schema.js";
import { physicalPath } from "../checkout-control.js";
import {
  folderContains,
  type PersonalCatalog,
  type PersonalRuleEntry,
  type RepositoryKey,
  type RuleCatalog,
} from "../repository-model.js";
import {
  detachPersonalRuleInConfig,
  isPersonalRulesMigrated,
  loadPersonalCatalog,
  personalHomeForDatabase,
  removePersonalRuleFile,
} from "../personal-rules/personal-pack.js";
import { readPersonalConfig, resolvePersonalTargetFolders } from "../personal-rules/personal-config.js";
import { personalRulesEnabled } from "../../experimental-features.js";
import { repositoryIdentityLocationAsync, type RepositoryIdentityLocation } from "../repository-identity.js";
import { listRepositories, lookupCheckoutAt } from "../repository-registry.js";
import {
  policyIdOf,
  storedRerailRuleOf,
  storedRerailRuleSchema,
  type StoredRerailRule,
} from "../rerail-rules/created-rerail-rule.js";
import { RERAIL_DOCUMENT_EXTENSION } from "../rerail-rules/rerail-rule.js";
import { readSettings, type ReadSetting } from "../rule-configuration.js";
import { MAX_RULE_FILE_BYTES, MAX_RULES_FOLDER_ENTRIES, readJsonDocument } from "../rule-documents.js";
import { readLibraryRow, storedLibraryRows, type StoredLibraryRow } from "../rule-library.js";
import type { RuleMode } from "../rule-mode.js";
import { stderrRowLog } from "../rule-quarantine.js";
import { conversationRuleSchema, type ConversationRule } from "../rule-schema.js";
import { ruleKindOf, type RuleDocument } from "../rule-store.js";
import {
  ruleFilesIn,
  WORKTREE_PACK_ID,
  WORKTREE_RULES_FOLDER,
  worktreeRuleCatalog,
  worktreeRulesDirectory,
} from "../worktree-pack.js";

/** Windows reserved device names that cannot be used as a file stem on NTFS. */
const WINDOWS_RESERVED_STEM = /^(?:con|prn|aux|nul|com[0-9]|lpt[0-9])$/iu;

/** Remote branch refs checked after `refs/remotes/origin/HEAD`, in priority order. */
const REMOTE_DEFAULT_BRANCH_CANDIDATES = [
  "refs/remotes/origin/main",
  "refs/remotes/origin/master",
] as const;

/** Local branch refs used as fallback when no remote default branch ref exists, in priority order. */
const LOCAL_DEFAULT_BRANCH_CANDIDATES = [
  "refs/heads/main",
  "refs/heads/master",
] as const;

/** Explanation for skipping a rule that is currently turned off in a repository. */
const TURNED_OFF_DETAIL =
  "Rule is turned off in this repository; .rerail/rules/ files cannot store an off state yet, so moving it would turn it on for teammates. Turn it on first if you want to move it.";

/** In-progress git state detected in a checkout's git directory. */
export type InProgressGitOp = "rebase" | "merge" | "cherry-pick";

/** A recorded checkout that currently exists on disk and can receive migrated `.rerail/rules/` files. */
export interface MigrationCheckout {
  readonly checkoutPath: string;
  readonly main: boolean;
  readonly branch: string | null;
  readonly lastSeenAt: number;
  readonly accepted: boolean;
  readonly dirty: boolean;
  readonly inProgressGitOp: InProgressGitOp | null;
}

/** A readable, non-copied library rule attached to a repository that can be migrated into `.rerail/rules/`. */
export interface MovableLibraryRule {
  readonly ruleId: string;
  readonly kind: RuleKind;
  readonly format: "rerail" | "json";
  readonly title: string;
  readonly folders: readonly string[];
  readonly effectiveMode: RuleMode;
  readonly effectiveOn: boolean;
  readonly alreadyInRecommendedCheckout: boolean;
  readonly alreadyOnDefaultBranch?: boolean;
}

/** Why a library rule attached to a repository is skipped instead of auto-migrated. */
export type SkippedMigrationReason = "copied-from-rerail" | "quarantined" | "turned-off";

/** A library rule attached to a repository that cannot be auto-moved into `.rerail/rules/`. */
export interface SkippedMigrationRule {
  readonly ruleId: string;
  readonly reason: SkippedMigrationReason;
  readonly detail: string;
  readonly copiedFromRuleId?: string;
}

/** Migration plan for one repository that has at least one attached library rule. */
export interface RepositoryMigrationPlan {
  readonly repositoryKey: RepositoryKey;
  readonly displayName: string;
  readonly checkouts: readonly MigrationCheckout[];
  readonly recommendedCheckout: MigrationCheckout | undefined;
  readonly movable: readonly MovableLibraryRule[];
  readonly skipped: readonly SkippedMigrationRule[];
}

export interface FindMovableLibraryRulesOptions {
  readonly repositoryKey?: RepositoryKey;
}

export interface MigrateLibraryRulesOptions {
  readonly repositoryKey: RepositoryKey;
  readonly checkoutPath: string;
  readonly ruleIds?: readonly string[];
}

/** A library rule written into `<checkout>/.rerail/rules/` and verified to load in the worktree pack. */
export interface WrittenMigratedRule {
  readonly ruleId: string;
  readonly kind: RuleKind;
  readonly format: "rerail" | "json";
  /** Absolute path to the written rule file. */
  readonly path: string;
  /** Repository-relative POSIX path (e.g. `.rerail/rules/my-rule.json`). */
  readonly relativePath: string;
  /** Repository-relative POSIX paths of newly written or reused helper files included by a `.rerail` rule. */
  readonly helperPaths: readonly string[];
  readonly mode: RuleMode;
  readonly warnings: readonly string[];
  /** Why the written JSON code rule does not run yet (unsupported language or capability), if any. */
  readonly inactive?: CodeRuleLanguageNotSupported;
}

/** A requested rule that is already loaded from the checkout's `.rerail/rules/` directory. */
export interface AlreadyInRepoRule {
  readonly ruleId: string;
  readonly relativePath?: string;
}

/** A rule that failed validation, ignore checks, helper-file conflict checks, or worktree catalog loading. */
export interface FailedMigrationRule {
  readonly ruleId: string;
  readonly reason: string;
}

/** Outcome of materializing a repository's movable library rules into a checkout. */
export interface MigrationWriteResult {
  readonly repositoryKey: RepositoryKey;
  readonly checkoutPath: string;
  readonly branch: string | null;
  readonly written: readonly WrittenMigratedRule[];
  readonly alreadyInRepo: readonly AlreadyInRepoRule[];
  readonly skipped: readonly SkippedMigrationRule[];
  readonly failed: readonly FailedMigrationRule[];
}

/** Rules discovered in `.rerail/rules/` on the repository's default git branch. */
export interface DefaultBranchRuleIds {
  readonly branch: string;
  readonly ruleIds: ReadonlySet<string>;
}

/** Presence check of specific rule IDs on the repository's default git branch. */
export interface DefaultBranchRuleIdCheck {
  readonly branch: string;
  readonly present: ReadonlySet<string>;
  readonly missing: ReadonlySet<string>;
}

export interface CleanMigratedLibraryRulesOptions {
  readonly repositoryKey: RepositoryKey;
  readonly checkoutPath: string;
  readonly ruleIds?: readonly string[];
  readonly force?: boolean;
}

export interface RetireMergedLibraryRulesOptions {
  readonly repositoryKey: RepositoryKey;
  readonly checkoutPath: string;
}

/** A library rule whose attachment to the repository was removed during cleanup. */
export interface CleanedLibraryRule {
  readonly ruleId: string;
  /** True when no other repository still attached the rule, so its `library_rules` and identity rows were deleted too. */
  readonly removedFromLibrary: boolean;
}

/** A rule present in the checkout's `.rerail/rules/` (or on the default branch with different/invalid content) that is not ready to clean up. */
export interface WaitingMigrationRule {
  readonly ruleId: string;
  readonly defaultBranch: string | undefined;
  readonly detail: string;
  readonly diverged?: boolean;
}

/** Outcome of cleaning up library rule attachments after migrating rules into `.rerail/rules/`. */
export interface MigrationCleanResult {
  readonly repositoryKey: RepositoryKey;
  readonly checkoutPath: string;
  readonly defaultBranch: string | undefined;
  readonly cleaned: readonly CleanedLibraryRule[];
  readonly waitingForMerge: readonly WaitingMigrationRule[];
  readonly notInRepo: readonly string[];
}

/**
 * Derive a clean filename slug (without extension) from a rule id: strips a leading `local:` prefix if present,
 * lowercases, replaces runs of non-`[a-z0-9-]` characters with `-`, trims leading/trailing `-`, falls back to
 * `"rule"`, and avoids reserved Windows device names.
 */
export function ruleFilenameSlug(ruleId: string): string {
  const withoutLocal = ruleId.replace(/^local:/iu, "");
  const collapsed = withoutLocal.toLowerCase().replace(/[^a-z0-9-]+/gu, "-").replace(/^-+|-+$/gu, "");
  const slug = collapsed.length > 0 ? collapsed : "rule";
  return WINDOWS_RESERVED_STEM.test(slug) ? `${slug}-rule` : slug;
}

/** Explain clearly why an edited copy of a By Rerail rule is not auto-moved into `.rerail/rules/`. */
function copiedFromRerailDetail(copiedFromRuleId: string): string {
  return `This rule is an edited copy of By Rerail rule "${copiedFromRuleId}". Moving it into .rerail/rules/ would steer teammates with both the original By Rerail rule and this copy until .rerail holds rule settings.`;
}

/** Display title for a rule document, matching `worktree-pack.ts`'s `packRuleOf`. */
function titleOf(document: RuleDocument): string {
  const described = document.kind === "conversation" ? undefined : document.rule.description?.trim();
  const titled = document.kind === "rerail" ? undefined : document.rule.title?.trim();
  return titled || described || document.rule.id;
}

/** Repository-level settings for one rule, sorted deepest folder first. */
function repositoryRuleSettings(settings: readonly ReadSetting[], ruleId: string): ReadSetting[] {
  return settings
    .filter(setting => setting.ownerKind === "repository" && setting.targetKind === "rule" && setting.targetId === ruleId)
    .sort((left, right) => right.folder.length - left.folder.length || compareDeterministicStrings(left.folder, right.folder));
}

/** Resolve one nullable setting field (`mode` or `on`) for a rule attached at `folders`, falling back to `fallback`. */
function resolveEffectiveField<T>(
  settings: readonly ReadSetting[],
  folders: readonly string[],
  pick: (setting: ReadSetting) => T | null,
  fallback: T,
): T {
  const atFolder = (folder: string): T => {
    for (const setting of settings) {
      const value = pick(setting);
      if (value !== null && folderContains(setting.folder, folder)) return value;
    }
    return fallback;
  };
  if (folders.length === 0) return atFolder("");
  const resolved = folders.map(atFolder);
  const first = resolved[0]!;
  if (resolved.every(value => value === first)) return first;
  // Folders disagree: fall back to any repository-root setting, else the rule's own default.
  return atFolder("");
}

/** Whether `path` currently exists on disk as a directory. */
async function directoryExists(path: string): Promise<boolean> {
  try {
    return (await stat(path)).isDirectory();
  } catch {
    return false;
  }
}

/** Current branch name in `checkoutPath`, `detached at <short-sha>` when detached, or `null` outside git / on failure. */
async function checkoutBranch(checkoutPath: string, git: boolean): Promise<string | null> {
  if (!git) return null;
  try {
    const symbolic = await runGitAsync(checkoutPath, ["symbolic-ref", "--short", "HEAD"]);
    if (symbolic.status === 0 && symbolic.stdout.trim().length > 0) return symbolic.stdout.trim();
    const detached = await runGitAsync(checkoutPath, ["rev-parse", "--short", "HEAD"]);
    if (detached.status === 0 && detached.stdout.trim().length > 0) return `detached at ${detached.stdout.trim()}`;
    return null;
  } catch (error) {
    if (error instanceof GitUnavailableError) return null;
    return null;
  }
}

/** Current git branch name in `checkoutPath`, `detached at <short-sha>` when detached, or `null` outside git / on failure. */
export async function checkoutBranchName(checkoutPath: string): Promise<string | null> {
  if (!(await directoryExists(checkoutPath))) return null;
  try {
    const location = await repositoryIdentityLocationAsync(checkoutPath);
    return await checkoutBranch(checkoutPath, location.git);
  } catch {
    return null;
  }
}

/** Whether `checkoutPath` has uncommitted working-tree or index changes (`git status --porcelain`). */
async function checkoutDirty(checkoutPath: string, git: boolean): Promise<boolean> {
  if (!git) return false;
  try {
    const status = await runGitAsync(checkoutPath, ["status", "--porcelain"]);
    return status.status === 0 && status.stdout.trim().length > 0;
  } catch (error) {
    if (error instanceof GitUnavailableError) return false;
    return false;
  }
}

/** Detect an in-progress rebase, merge, or cherry-pick in `checkoutPath`'s git directory. */
async function checkoutInProgressGitOp(checkoutPath: string, git: boolean): Promise<InProgressGitOp | null> {
  if (!git) return null;
  try {
    const gitDirResult = await runGitAsync(checkoutPath, ["rev-parse", "--git-dir"]);
    if (gitDirResult.status !== 0) return null;
    const rawGitDir = gitDirResult.stdout.trim();
    if (rawGitDir.length === 0) return null;
    const gitDir = resolve(checkoutPath, rawGitDir);
    if (existsSync(join(gitDir, "rebase-merge")) || existsSync(join(gitDir, "rebase-apply"))) return "rebase";
    if (existsSync(join(gitDir, "MERGE_HEAD"))) return "merge";
    if (existsSync(join(gitDir, "CHERRY_PICK_HEAD"))) return "cherry-pick";
    return null;
  } catch (error) {
    if (error instanceof GitUnavailableError) return null;
    return null;
  }
}

/** Recorded checkouts of `repositoryKey` that currently exist on disk, main first then most recently seen. */
async function existingRepositoryCheckouts(db: RerailDatabase, repositoryKey: RepositoryKey): Promise<MigrationCheckout[]> {
  const rows = db
    .select({
      checkoutPath: checkouts.checkoutPath,
      lastSeenAt: checkouts.lastSeenAt,
      accepted: checkouts.accepted,
    })
    .from(checkouts)
    .where(eq(checkouts.repositoryKey, repositoryKey))
    .all();

  const present: MigrationCheckout[] = [];
  for (const row of rows) {
    if (!(await directoryExists(row.checkoutPath))) continue;
    const location = await repositoryIdentityLocationAsync(row.checkoutPath);
    const [branch, dirty, inProgressGitOp] = await Promise.all([
      checkoutBranch(row.checkoutPath, location.git),
      checkoutDirty(row.checkoutPath, location.git),
      checkoutInProgressGitOp(row.checkoutPath, location.git),
    ]);
    present.push({
      checkoutPath: row.checkoutPath,
      main: location.main,
      branch,
      lastSeenAt: row.lastSeenAt,
      accepted: row.accepted,
      dirty,
      inProgressGitOp,
    });
  }
  present.sort(
    (left, right) =>
      Number(right.main) - Number(left.main)
      || right.lastSeenAt - left.lastSeenAt
      || compareDeterministicStrings(left.checkoutPath, right.checkoutPath),
  );
  return present;
}

/** Attached library rule folders for one repository, grouped by rule id with sorted unique folders. */
function attachedLibraryFolders(
  db: RerailDatabase,
  repositoryKey?: RepositoryKey,
): Map<RepositoryKey, Map<string, string[]>> {
  const where = repositoryKey === undefined
    ? eq(ruleAttachments.sourceKind, "library_rule")
    : and(eq(ruleAttachments.sourceKind, "library_rule"), eq(ruleAttachments.repositoryKey, repositoryKey));
  const rows = db
    .select({
      repositoryKey: ruleAttachments.repositoryKey,
      sourceId: ruleAttachments.sourceId,
      folder: ruleAttachments.folder,
    })
    .from(ruleAttachments)
    .innerJoin(libraryRules, eq(libraryRules.ruleId, ruleAttachments.sourceId))
    .where(where)
    .orderBy(asc(ruleAttachments.repositoryKey), asc(ruleAttachments.sourceId), asc(ruleAttachments.folder))
    .all();

  const byRepo = new Map<RepositoryKey, Map<string, string[]>>();
  for (const row of rows) {
    let byRule = byRepo.get(row.repositoryKey);
    if (byRule === undefined) {
      byRule = new Map();
      byRepo.set(row.repositoryKey, byRule);
    }
    const existing = byRule.get(row.sourceId) ?? [];
    if (!existing.includes(row.folder)) existing.push(row.folder);
    byRule.set(row.sourceId, existing);
  }
  return byRepo;
}

/** Read and classify attached library or personal filesystem rules for a repository. */
type MigrationRuleRecord =
  | { readonly storage: "sqlite"; readonly row: StoredLibraryRow; readonly folders: readonly string[] }
  | { readonly storage: "personal"; readonly entry: PersonalRuleEntry; readonly folders: readonly string[] };

interface MovableRuleInfo {
  readonly ruleId: string;
  readonly document: RuleDocument;
  readonly payloadHash: string;
  readonly storedRerail: StoredRerailRule | undefined;
}

interface ClassifiedLibraryRule {
  readonly record: MigrationRuleRecord;
  readonly folders: readonly string[];
  readonly state:
    | { readonly status: "movable"; readonly rule: MovableRuleInfo }
    | { readonly status: "skipped"; readonly skipped: SkippedMigrationRule };
}

function classifyLibraryRecord(
  db: RerailDatabase,
  record: MigrationRuleRecord,
): ClassifiedLibraryRule {
  if (record.storage === "personal") {
    const { entry, folders } = record;
    if (entry.copiedFromRuleId !== null) {
      return {
        record,
        folders,
        state: {
          status: "skipped",
          skipped: {
            ruleId: entry.ruleId,
            reason: "copied-from-rerail",
            detail: copiedFromRerailDetail(entry.copiedFromRuleId),
            copiedFromRuleId: entry.copiedFromRuleId,
          },
        },
      };
    }
    return {
      record,
      folders,
      state: {
        status: "movable",
        rule: {
          ruleId: entry.ruleId,
          document: entry.document,
          payloadHash: entry.payloadHash,
          storedRerail: entry.document.kind === "rerail" ? storedRerailRuleOf(entry.document.rule) : undefined,
        },
      },
    };
  }

  const { row, folders } = record;
  const read = readLibraryRow(row, db.$client.name, stderrRowLog(db));
  if (!read.ok) {
    return {
      record,
      folders,
      state: {
        status: "skipped",
        skipped: {
          ruleId: row.ruleId,
          reason: "quarantined",
          detail: read.quarantined.reason,
        },
      },
    };
  }
  if (read.rule.copiedFromRuleId !== null) {
    return {
      record,
      folders,
      state: {
        status: "skipped",
        skipped: {
          ruleId: row.ruleId,
          reason: "copied-from-rerail",
          detail: copiedFromRerailDetail(read.rule.copiedFromRuleId),
          copiedFromRuleId: read.rule.copiedFromRuleId,
        },
      },
    };
  }
  const storedRerail = read.rule.document.kind === "rerail" && typeof row.document !== "string" && row.document.kind === "rerail"
    ? storedRerailRuleSchema.safeParse(row.document.rule).data
    : undefined;
  return {
    record,
    folders,
    state: {
      status: "movable",
      rule: {
        ruleId: read.rule.document.rule.id,
        document: read.rule.document,
        payloadHash: read.rule.payloadHash,
        storedRerail,
      },
    },
  };
}

function collectMigrationRecords(
  db: RerailDatabase,
  repositoryKey?: RepositoryKey,
): {
  readonly home: string | undefined;
  readonly personal: PersonalCatalog | undefined;
  readonly byRepo: Map<RepositoryKey, Map<string, MigrationRuleRecord>>;
  readonly repoAliases: Map<RepositoryKey, readonly string[]>;
} {
  const home = personalRulesEnabled() ? personalHomeForDatabase(db.$client.name) : undefined;
  const personal = home === undefined ? undefined : loadPersonalCatalog(home);
  const byRepo = new Map<RepositoryKey, Map<string, MigrationRuleRecord>>();
  const repoAliases = new Map<RepositoryKey, readonly string[]>();

  const allRepos = listRepositories(db);
  const repoRows = repositoryKey === undefined
    ? allRepos
    : allRepos.filter(repo => repo.repositoryKey === repositoryKey);
  for (const row of repoRows) repoAliases.set(row.repositoryKey, row.aliases);

  const useSqlite = personal === undefined || !personal.migrated;
  if (useSqlite) {
    const attachmentsByRepo = attachedLibraryFolders(db, repositoryKey);
    const allRuleIds = [...new Set([...attachmentsByRepo.values()].flatMap(byRule => [...byRule.keys()]))];
    const libraryById = allRuleIds.length === 0
      ? new Map<string, StoredLibraryRow>()
      : new Map(storedLibraryRows(db, inArray(libraryRules.ruleId, allRuleIds)).map(row => [row.ruleId, row]));
    for (const [repoKey, byRule] of attachmentsByRepo) {
      const map = new Map<string, MigrationRuleRecord>();
      for (const [ruleId, folders] of byRule) {
        const row = libraryById.get(ruleId);
        if (row !== undefined) map.set(ruleId, { storage: "sqlite", row, folders });
      }
      if (map.size > 0) byRepo.set(repoKey, map);
    }
  }

  if (personal !== undefined && personal.rules.size > 0) {
    for (const repo of repoRows) {
      const aliases = repoAliases.get(repo.repositoryKey) ?? [];
      for (const entry of personal.rules.values()) {
        const folders = resolvePersonalTargetFolders(entry, repo.repositoryKey, aliases);
        if (folders === undefined || folders.length === 0) continue;
        let map = byRepo.get(repo.repositoryKey);
        if (map === undefined) {
          map = new Map();
          byRepo.set(repo.repositoryKey, map);
        }
        map.set(entry.ruleId, { storage: "personal", entry, folders });
      }
    }
  }

  return { home, personal, byRepo, repoAliases };
}

/**
 * Discover repositories that have machine-local library rules attached and build a migration plan for each.
 *
 * Results are ordered deterministically by `repositoryKey`. Repositories with no `library_rule` attachments are omitted.
 */
export async function findMovableLibraryRules(
  db: RerailDatabase,
  installedCatalog: RuleCatalog,
  options: FindMovableLibraryRulesOptions = {},
): Promise<RepositoryMigrationPlan[]> {
  const { byRepo } = collectMigrationRecords(db, options.repositoryKey);
  if (byRepo.size === 0) return [];

  const repoKeys = [...byRepo.keys()].sort(compareDeterministicStrings);
  const repoRows = db
    .select({ repositoryKey: repositories.repositoryKey, displayName: repositories.displayName })
    .from(repositories)
    .where(inArray(repositories.repositoryKey, repoKeys))
    .all();
  const displayNames = new Map(repoRows.map(row => [row.repositoryKey, row.displayName]));

  const plans: RepositoryMigrationPlan[] = [];
  for (const repositoryKey of repoKeys) {
    const byRule = byRepo.get(repositoryKey);
    if (byRule === undefined || byRule.size === 0) continue;

    const repoCheckouts = await existingRepositoryCheckouts(db, repositoryKey);
    const recommendedCheckout = repoCheckouts[0];
    const recommendedCatalog = recommendedCheckout === undefined
      ? undefined
      : worktreeRuleCatalog(installedCatalog, recommendedCheckout.checkoutPath);
    const defaultBranchInfo = recommendedCheckout === undefined
      ? undefined
      : await defaultBranchRuleIds(recommendedCheckout.checkoutPath);

    const repoSettings = readSettings(db, {
      where: and(
        eq(ruleSettings.ownerKind, "repository"),
        eq(ruleSettings.ownerId, repositoryKey),
        eq(ruleSettings.targetKind, "rule"),
      ),
      named: stderrRowLog(db),
    });

    const movable: MovableLibraryRule[] = [];
    const skipped: SkippedMigrationRule[] = [];

    for (const ruleId of [...byRule.keys()].sort(compareDeterministicStrings)) {
      const record = byRule.get(ruleId);
      if (record === undefined) continue;
      const classified = classifyLibraryRecord(db, record);
      if (classified.state.status === "skipped") {
        skipped.push(classified.state.skipped);
        continue;
      }
      const { rule } = classified.state;
      const { folders } = record;
      const settingsForRule = repositoryRuleSettings(repoSettings, ruleId);
      const effectiveMode = resolveEffectiveField(settingsForRule, folders, s => s.mode, rule.document.rule.mode);
      const effectiveOn = resolveEffectiveField(settingsForRule, folders, s => s.on, true);
      if (!effectiveOn) {
        skipped.push({
          ruleId,
          reason: "turned-off",
          detail: TURNED_OFF_DETAIL,
        });
        continue;
      }
      const alreadyInRecommendedCheckout = recommendedCatalog !== undefined
        && recommendedCatalog.packOf.get(ruleId) === WORKTREE_PACK_ID;

      movable.push({
        ruleId,
        kind: ruleKindOf(rule.document),
        format: rule.document.kind === "rerail" ? "rerail" : "json",
        title: titleOf(rule.document),
        folders,
        effectiveMode,
        effectiveOn,
        alreadyInRecommendedCheckout,
        ...(defaultBranchInfo === undefined ? {} : { alreadyOnDefaultBranch: defaultBranchInfo.ruleIds.has(ruleId) }),
      });
    }

    plans.push({
      repositoryKey,
      displayName: displayNames.get(repositoryKey) ?? repositoryKey,
      checkouts: repoCheckouts,
      recommendedCheckout,
      movable,
      skipped,
    });
  }

  return plans;
}

/** Validate `checkoutPath` exists on disk and belongs to `repositoryKey`, returning its physical root and location. */
async function resolveCheckoutForRepository(
  db: RerailDatabase,
  repositoryKey: RepositoryKey,
  checkoutPath: string,
): Promise<{ readonly checkoutRoot: string; readonly location: RepositoryIdentityLocation }> {
  const repository = db
    .select({ repositoryKey: repositories.repositoryKey })
    .from(repositories)
    .where(eq(repositories.repositoryKey, repositoryKey))
    .get();
  if (repository === undefined) {
    throw new Error(`Unknown repository: ${repositoryKey}`);
  }

  let info;
  try {
    info = await stat(checkoutPath);
  } catch {
    throw new Error(`Checkout path does not exist: ${checkoutPath}`);
  }
  if (!info.isDirectory()) {
    throw new Error(`Checkout path is not a directory: ${checkoutPath}`);
  }

  const location = await repositoryIdentityLocationAsync(checkoutPath);
  const checkoutRoot = physicalPath(location.workspaceRoot);
  const found = lookupCheckoutAt(db, location);
  if (found === undefined) {
    throw new Error(`Checkout ${checkoutRoot} does not belong to repository ${repositoryKey}`);
  }
  if (found.repositoryKey !== repositoryKey) {
    throw new Error(`Checkout ${checkoutRoot} belongs to repository ${found.repositoryKey}, not ${repositoryKey}`);
  }
  return { checkoutRoot, location };
}

/** Assert that `.rerail` and `.rerail/rules` (when present) are real directories and never symbolic links. */
function assertSafeWorktreeRulesPath(checkoutRoot: string): void {
  const dotRerail = join(checkoutRoot, ".rerail");
  const dotInfo = lstatSync(dotRerail, { throwIfNoEntry: false });
  if (dotInfo !== undefined) {
    if (dotInfo.isSymbolicLink()) throw new Error(`Refusing to follow symbolic link at ${dotRerail}`);
    if (!dotInfo.isDirectory()) throw new Error(`${dotRerail} exists and is not a directory`);
  }
  const rulesDir = worktreeRulesDirectory(checkoutRoot);
  const rulesInfo = lstatSync(rulesDir, { throwIfNoEntry: false });
  if (rulesInfo !== undefined) {
    if (rulesInfo.isSymbolicLink()) throw new Error(`Refusing to follow symbolic link at ${rulesDir}`);
    if (!rulesInfo.isDirectory()) throw new Error(`${rulesDir} exists and is not a directory`);
  }
}

/** Map rule IDs already present in `<checkoutRoot>/.rerail/rules/` to their repository-relative path. */
function existingWorktreeRulePaths(checkoutRoot: string, catalog: RuleCatalog): Map<string, string> {
  const paths = new Map<string, string>();
  const pack = catalog.packs.get(WORKTREE_PACK_ID);
  if (pack === undefined) return paths;

  const rulesDir = worktreeRulesDirectory(checkoutRoot);
  const files = ruleFilesIn(rulesDir) ?? [];
  for (const file of files) {
    if (!file.regular || file.size > MAX_RULE_FILE_BYTES) continue;
    const relPath = `${WORKTREE_RULES_FOLDER}/${file.name}`;
    try {
      if (file.name.endsWith(RERAIL_DOCUMENT_EXTENSION)) {
        const id = policyIdOf(readFileSync(file.path, "utf8"));
        if (id !== undefined && catalog.packOf.get(id) === WORKTREE_PACK_ID && !paths.has(id)) {
          paths.set(id, relPath);
        }
      } else if (file.name.endsWith(".json")) {
        const parsed = readJsonDocument(file.path);
        const id = typeof parsed === "object" && parsed !== null && "id" in parsed && typeof parsed.id === "string"
          ? parsed.id
          : undefined;
        if (id !== undefined && catalog.packOf.get(id) === WORKTREE_PACK_ID && !paths.has(id)) {
          paths.set(id, relPath);
        }
      }
    } catch {
      // Unreadable files are already skipped by worktreeRuleCatalog.
    }
  }
  return paths;
}

/** Choose a non-colliding file name in `rulesDir` (`<slug><ext>`, `<slug>-2<ext>`, `<slug>-3<ext>`, ...). */
function chooseRuleFileName(rulesDir: string, ruleId: string, ext: ".rerail" | ".json"): string {
  const slug = ruleFilenameSlug(ruleId);
  for (let suffix = 1; ; suffix += 1) {
    const candidate = suffix === 1 ? `${slug}${ext}` : `${slug}-${suffix}${ext}`;
    const fullPath = join(rulesDir, candidate);
    if (lstatSync(fullPath, { throwIfNoEntry: false }) === undefined) return candidate;
  }
}

/** True when Git ignores `relPath` (exit code 0 from `git check-ignore -q -- <relPath>`). */
async function isGitIgnored(checkoutRoot: string, git: boolean, relPath: string): Promise<boolean> {
  if (!git) return false;
  try {
    const result = await runGitAsync(checkoutRoot, ["check-ignore", "-q", "--", relPath]);
    return result.status === 0;
  } catch (error) {
    if (error instanceof GitUnavailableError) return false;
    return false;
  }
}

/** Prefix a single code-rule `include` glob with a normalized folder, avoiding double-prefixing. */
function prefixGlob(folder: string, glob: string): string {
  const trimmed = glob.replace(/^\.?\//u, "");
  if (trimmed === folder || trimmed.startsWith(`${folder}/`)) return trimmed;
  return `${folder}/${trimmed}`;
}

/** Compute the JSON code rule object with baked `effectiveMode` and subfolder `scope.include` scoping. */
function migratedJsonCodeRule(rule: CodeRule, effectiveMode: RuleMode, folders: readonly string[]): CodeRule {
  const subfolderOnly = folders.length > 0 && !folders.includes("");
  let scope = rule.scope;
  if (subfolderOnly) {
    if (scope === undefined) {
      scope = { include: folders.map(folder => `${folder}/**`), exclude: [] };
    } else {
      const prefixed: string[] = [];
      for (const folder of folders) {
        for (const pattern of scope.include) {
          const next = prefixGlob(folder, pattern);
          if (!prefixed.includes(next)) prefixed.push(next);
        }
      }
      scope = { include: prefixed, exclude: [...scope.exclude] };
    }
  }
  return {
    ...rule,
    mode: effectiveMode,
    ...(scope === undefined ? {} : { scope }),
  };
}

/** Insert `line` right after the `.mode` line (or `.policy` line, else at the start of `source`). */
function insertDirectiveAfterHeader(source: string, line: string, preferAfterMode: boolean): string {
  const eol = source.includes("\r\n") ? "\r\n" : "\n";
  const anchor = preferAfterMode
    ? (/^[ \t]*\.mode\b[^\r\n]*/mu.exec(source) ?? /^[ \t]*\.policy\b[^\r\n]*/mu.exec(source))
    : /^[ \t]*\.policy\b[^\r\n]*/mu.exec(source);
  if (anchor === null) return `${line}${eol}${source}`;
  const insertAt = anchor.index + anchor[0].length;
  return `${source.slice(0, insertAt)}${eol}${line}${source.slice(insertAt)}`;
}

/** Inspect `.scope` directive lines in a `.rerail` source file (outside comments). */
function inspectRerailScopeDirectives(source: string): {
  readonly hasToolCalls: boolean;
  readonly hasGiven: boolean;
  readonly hasReportDirs: boolean;
  readonly hasInclude: boolean;
  readonly hasDirs: boolean;
} {
  let hasToolCalls = false;
  let hasGiven = false;
  let hasReportDirs = false;
  let hasInclude = false;
  let hasDirs = false;
  const directivePattern = /^[ \t]*\.scope[ \t]+(.+)$/gmu;
  for (const match of source.matchAll(directivePattern)) {
    // Strip trailing // comment when not preceded by a quote; leading keywords never contain quotes.
    const rest = match[1]!.replace(/\/\/.*$/u, "").trim();
    if (rest === "tool_calls") hasToolCalls = true;
    else if (rest === "given") hasGiven = true;
    else if (/^report\s+dirs\b/u.test(rest)) hasReportDirs = true;
    else if (/^include\b/u.test(rest)) hasInclude = true;
    else if (/^dirs\b/u.test(rest)) hasDirs = true;
  }
  return { hasToolCalls, hasGiven, hasReportDirs, hasInclude, hasDirs };
}

/**
 * Rewrite `.mode` and subfolder `.scope` on a `.rerail` rule's source text while keeping the resulting document valid
 * `.rerail` syntax.
 */
function serializeRerailSource(
  stored: StoredRerailRule,
  documentMode: RuleMode,
  effectiveMode: RuleMode,
  folders: readonly string[],
): { readonly source: string; readonly warnings: string[] } {
  let source = stored.source;
  const warnings: string[] = [];

  // Bake mode unless `block` (unsupported by `.rerail` rules in worktrees).
  if (effectiveMode === "block") {
    if (documentMode !== "block") {
      warnings.push(
        `Repository setting has mode "block", which .rerail rules do not support yet; keeping .mode ${documentMode} in the rule file.`,
      );
    }
  } else if (effectiveMode !== documentMode) {
    const modeLine = /^([ \t]*\.mode[ \t]+)(?:log|steer|block)([ \t]*(?:\/\/.*)?)$/mu;
    if (modeLine.test(source)) {
      source = source.replace(modeLine, (_whole, head: string, tail: string) => `${head}${effectiveMode}${tail}`);
    } else {
      source = insertDirectiveAfterHeader(source, `.mode ${effectiveMode}`, false);
    }
  }

  // Handle subfolder-only attachments (`folders` not containing `""`).
  const subfolderOnly = folders.length > 0 && !folders.includes("");
  if (subfolderOnly) {
    const scopes = inspectRerailScopeDirectives(source);
    const dirLiterals = folders.map(folder => JSON.stringify(folder)).join(", ");
    if (scopes.hasToolCalls) {
      warnings.push(
        `Rule was attached only to folder(s) ${folders.join(", ")}, which .scope tool_calls rules cannot restrict in .rerail/rules/.`,
      );
    } else if (scopes.hasGiven) {
      warnings.push(
        `Rule uses .scope given and was not auto-scoped to folder(s) ${folders.join(", ")}.`,
      );
    } else if (scopes.hasReportDirs) {
      warnings.push(
        `Rule already defines .scope report dirs and was not auto-scoped to folder(s) ${folders.join(", ")}; review its .scope directives manually.`,
      );
    } else if (scopes.hasInclude || scopes.hasDirs) {
      // `.scope report dirs` intersects (AND) with existing `.scope include` / `.scope dirs` in the engine.
      source = insertDirectiveAfterHeader(source, `.scope report dirs ${dirLiterals}`, true);
    } else {
      // No existing include/dirs restriction: `.scope dirs` scopes both file discovery and findings cleanly.
      source = insertDirectiveAfterHeader(source, `.scope dirs ${dirLiterals}`, true);
    }
  }

  return { source, warnings };
}

/** Check symlink safety for every path component under `rulesDir` down to `relHelperPath`. */
function helperPathSymlinkError(rulesDir: string, relHelperPath: string): string | undefined {
  const segments = relHelperPath.split("/");
  let current = rulesDir;
  for (let index = 0; index < segments.length; index += 1) {
    current = join(current, segments[index]!);
    const info = lstatSync(current, { throwIfNoEntry: false });
    if (info === undefined) continue;
    if (info.isSymbolicLink()) return `Refusing to follow symbolic link at ${WORKTREE_RULES_FOLDER}/${segments.slice(0, index + 1).join("/")}`;
    if (index < segments.length - 1 && !info.isDirectory()) {
      return `${WORKTREE_RULES_FOLDER}/${segments.slice(0, index + 1).join("/")} exists and is not a directory`;
    }
    if (index === segments.length - 1 && !info.isFile()) {
      return `${WORKTREE_RULES_FOLDER}/${relHelperPath} exists and is not a regular file`;
    }
  }
  return undefined;
}

/** Prepared helper file write for a `.rerail` rule. */
interface PreparedHelperFile {
  readonly relPath: string;
  readonly gitRelPath: string;
  readonly targetPath: string;
  readonly text: string;
  readonly reuseExisting: boolean;
}

/** Validate all included helper files for a `.rerail` rule before writing anything to disk. */
async function prepareRerailHelperFiles(
  checkoutRoot: string,
  rulesDir: string,
  git: boolean,
  files: Readonly<Record<string, string>>,
): Promise<{ readonly ok: true; readonly helpers: PreparedHelperFile[] } | { readonly ok: false; readonly reason: string }> {
  const helpers: PreparedHelperFile[] = [];
  for (const relPath of Object.keys(files).sort(compareDeterministicStrings)) {
    const text = files[relPath]!;
    const gitRelPath = `${WORKTREE_RULES_FOLDER}/${relPath}`;
    if (await isGitIgnored(checkoutRoot, git, gitRelPath)) {
      return {
        ok: false,
        reason: `Git ignores "${gitRelPath}" (matched by .gitignore or exclude rules); unignore ${WORKTREE_RULES_FOLDER}/ before migrating this rule.`,
      };
    }
    const symlinkProblem = helperPathSymlinkError(rulesDir, relPath);
    if (symlinkProblem !== undefined) return { ok: false, reason: symlinkProblem };

    const targetPath = join(rulesDir, ...relPath.split("/"));
    const existing = lstatSync(targetPath, { throwIfNoEntry: false });
    if (existing !== undefined) {
      const currentText = readFileSync(targetPath, "utf8");
      if (currentText !== text) {
        return {
          ok: false,
          reason: `Included helper file "${gitRelPath}" already exists with different contents; refusing to overwrite it.`,
        };
      }
      helpers.push({ relPath, gitRelPath, targetPath, text, reuseExisting: true });
    } else {
      helpers.push({ relPath, gitRelPath, targetPath, text, reuseExisting: false });
    }
  }
  return { ok: true, helpers };
}

/** Ensure `dir` exists beneath `rulesDir`, returning newly created directories (parent-first) for rollback. */
function ensureSubdirectories(rulesDir: string, targetDir: string): string[] {
  const created: string[] = [];
  const missing: string[] = [];
  for (let current = targetDir; current !== rulesDir && current !== dirname(current); current = dirname(current)) {
    if (lstatSync(current, { throwIfNoEntry: false }) !== undefined) break;
    missing.unshift(current);
  }
  for (const dir of missing) {
    mkdirSync(dir);
    created.push(dir);
  }
  return created;
}

/** Best-effort rollback of files and empty directories created for a single rule that failed worktree validation. */
function rollbackWrittenFiles(files: readonly string[], dirs: readonly string[]): void {
  for (const file of files) {
    try {
      rmSync(file, { force: true });
    } catch {
      // Best-effort rollback.
    }
  }
  for (const dir of [...dirs].reverse()) {
    try {
      rmdirSync(dir);
    } catch {
      // Directory is non-empty (e.g. contains pre-existing files) or already removed.
    }
  }
}

/** Find the load error reported by `worktreeRuleCatalog` for `ruleFilePath`, if any. */
function worktreeLoadError(catalog: RuleCatalog, ruleFilePath: string): string {
  const canonical = physicalPath(ruleFilePath);
  const match = catalog.skipped.find(entry => physicalPath(entry.path) === canonical || entry.path === ruleFilePath);
  return match?.reason ?? `Written rule file ${ruleFilePath} failed to load in ${WORKTREE_RULES_FOLDER}/`;
}

/**
 * Materialize movable library rules attached to `options.repositoryKey` into `<checkoutPath>/.rerail/rules/`.
 *
 * Never mutates `library_rules` or `rule_attachments`, never runs `git add` or `git commit`, never follows symlinks
 * for `.rerail` or `.rerail/rules`, refuses git-ignored paths and conflicting helper files, and rolls back any rule
 * whose written file fails to load through `worktreeRuleCatalog`.
 */
export async function migrateLibraryRulesToCheckout(
  db: RerailDatabase,
  installedCatalog: RuleCatalog,
  options: MigrateLibraryRulesOptions,
): Promise<MigrationWriteResult> {
  const { checkoutRoot, location } = await resolveCheckoutForRepository(db, options.repositoryKey, options.checkoutPath);
  assertSafeWorktreeRulesPath(checkoutRoot);
  const branch = await checkoutBranch(checkoutRoot, location.git);

  const rulesDir = worktreeRulesDirectory(checkoutRoot);
  const existingCatalog = worktreeRuleCatalog(installedCatalog, checkoutRoot);
  const existingPaths = existingWorktreeRulePaths(checkoutRoot, existingCatalog);

  const { personal, byRepo } = collectMigrationRecords(db, options.repositoryKey);
  const byRule = byRepo.get(options.repositoryKey) ?? new Map<string, MigrationRuleRecord>();

  const repoSettings = readSettings(db, {
    where: and(
      eq(ruleSettings.ownerKind, "repository"),
      eq(ruleSettings.ownerId, options.repositoryKey),
      eq(ruleSettings.targetKind, "rule"),
    ),
    named: stderrRowLog(db),
  });

  const targetRuleIds = options.ruleIds === undefined
    ? [...byRule.keys()].sort(compareDeterministicStrings)
    : [...new Set(options.ruleIds)];

  const knownUnattachedIds = new Set<string>();
  if (options.ruleIds !== undefined) {
    if (personal !== undefined) {
      for (const id of targetRuleIds) {
        if (personal.rules.has(id)) knownUnattachedIds.add(id);
      }
    }
    if (personal === undefined || !personal.migrated) {
      const rows = targetRuleIds.length === 0 ? [] : storedLibraryRows(db, inArray(libraryRules.ruleId, targetRuleIds));
      for (const row of rows) knownUnattachedIds.add(row.ruleId);
    }
  }

  const written: WrittenMigratedRule[] = [];
  const alreadyInRepo: AlreadyInRepoRule[] = [];
  const skipped: SkippedMigrationRule[] = [];
  const failed: FailedMigrationRule[] = [];

  for (const ruleId of targetRuleIds) {
    const record = byRule.get(ruleId);
    if (record === undefined) {
      if (knownUnattachedIds.has(ruleId)) {
        failed.push({ ruleId, reason: `Library rule "${ruleId}" is not attached to repository ${options.repositoryKey}.` });
      } else {
        failed.push({ ruleId, reason: `Library rule "${ruleId}" does not exist.` });
      }
      continue;
    }

    const classified = classifyLibraryRecord(db, record);
    if (classified.state.status === "skipped") {
      skipped.push(classified.state.skipped);
      continue;
    }

    const { rule } = classified.state;
    const { folders } = record;
    const settingsForRule = repositoryRuleSettings(repoSettings, ruleId);
    const effectiveMode = resolveEffectiveField(settingsForRule, folders, s => s.mode, rule.document.rule.mode);
    const effectiveOn = resolveEffectiveField(settingsForRule, folders, s => s.on, true);
    if (!effectiveOn) {
      skipped.push({
        ruleId,
        reason: "turned-off",
        detail: TURNED_OFF_DETAIL,
      });
      continue;
    }

    if (existingCatalog.packOf.get(ruleId) === WORKTREE_PACK_ID) {
      const existingPath = existingPaths.get(ruleId);
      alreadyInRepo.push(existingPath === undefined ? { ruleId } : { ruleId, relativePath: existingPath });
      continue;
    }

    const kind = ruleKindOf(rule.document);
    const format: "rerail" | "json" = rule.document.kind === "rerail" ? "rerail" : "json";
    const ext: ".rerail" | ".json" = format === "rerail" ? ".rerail" : ".json";

    const fileName = chooseRuleFileName(rulesDir, ruleId, ext);
    const relPath = `${WORKTREE_RULES_FOLDER}/${fileName}`;
    const fullPath = join(rulesDir, fileName);

    if (await isGitIgnored(checkoutRoot, location.git, relPath)) {
      failed.push({
        ruleId,
        reason: `Git ignores "${relPath}" (matched by .gitignore or exclude rules); unignore ${WORKTREE_RULES_FOLDER}/ before migrating this rule.`,
      });
      continue;
    }

    let content: string;
    let migratedCodeRule: CodeRule | undefined;
    let writtenMode: RuleMode = effectiveMode;
    const warnings: string[] = [];
    let helpers: PreparedHelperFile[] = [];

    if (rule.document.kind === "rerail") {
      const rawStored = rule.storedRerail;
      if (rawStored === undefined) {
        failed.push({ ruleId, reason: `Stored .rerail rule "${ruleId}" could not be read for migration.` });
        continue;
      }
      const prepared = await prepareRerailHelperFiles(checkoutRoot, rulesDir, location.git, rawStored.files);
      if (!prepared.ok) {
        failed.push({ ruleId, reason: prepared.reason });
        continue;
      }
      helpers = prepared.helpers;
      const serialized = serializeRerailSource(rawStored, rule.document.rule.mode, effectiveMode, folders);
      content = serialized.source;
      writtenMode = effectiveMode === "block" ? rule.document.rule.mode : effectiveMode;
      warnings.push(...serialized.warnings);
    } else if (rule.document.kind === "code") {
      migratedCodeRule = migratedJsonCodeRule(rule.document.rule, effectiveMode, folders);
      content = `${JSON.stringify(migratedCodeRule, null, 2)}\n`;
    } else {
      const subfolderOnly = folders.length > 0 && !folders.includes("");
      if (subfolderOnly) {
        warnings.push(
          `Conversation rule was attached only to folder(s) ${folders.join(", ")}; conversation rules in ${WORKTREE_RULES_FOLDER}/ apply to the whole repository.`,
        );
      }
      content = `${JSON.stringify({ ...rule.document.rule, mode: effectiveMode }, null, 2)}\n`;
    }

    assertSafeWorktreeRulesPath(checkoutRoot);
    const dotRerail = join(checkoutRoot, ".rerail");
    const dotRerailExisted = existsSync(dotRerail);
    const rulesDirExisted = existsSync(rulesDir);
    const createdFiles: string[] = [];
    const createdDirs: string[] = [];
    if (!dotRerailExisted) createdDirs.push(dotRerail);
    if (!rulesDirExisted) createdDirs.push(rulesDir);
    try {
      mkdirSync(rulesDir, { recursive: true });
      for (const helper of helpers) {
        if (helper.reuseExisting) continue;
        createdDirs.push(...ensureSubdirectories(rulesDir, dirname(helper.targetPath)));
        replaceFileSync(helper.targetPath, helper.text, { mode: 0o644 });
        createdFiles.push(helper.targetPath);
      }
      replaceFileSync(fullPath, content, { mode: 0o644 });
      createdFiles.push(fullPath);
    } catch (error) {
      rollbackWrittenFiles(createdFiles, createdDirs);
      failed.push({ ruleId, reason: error instanceof Error ? error.message : String(error) });
      continue;
    }

    const verifiedCatalog = worktreeRuleCatalog(installedCatalog, checkoutRoot);
    if (verifiedCatalog.packOf.get(ruleId) !== WORKTREE_PACK_ID) {
      const reason = worktreeLoadError(verifiedCatalog, fullPath);
      rollbackWrittenFiles(createdFiles, createdDirs);
      failed.push({ ruleId, reason });
      continue;
    }

    const inactive = migratedCodeRule === undefined ? undefined : compiledCodeRuleLanguageNotSupported(migratedCodeRule);

    written.push({
      ruleId,
      kind,
      format,
      path: fullPath,
      relativePath: relPath,
      helperPaths: helpers.map(helper => helper.gitRelPath),
      mode: writtenMode,
      warnings,
      ...(inactive === undefined ? {} : { inactive }),
    });
  }

  return {
    repositoryKey: options.repositoryKey,
    checkoutPath: checkoutRoot,
    branch,
    written,
    alreadyInRepo,
    skipped,
    failed,
  };
}

/** Format a full git branch ref for human-facing messages (`refs/remotes/origin/main` -> `origin/main`, `refs/heads/main` -> `main`). */
export function formatDefaultBranchName(ref: string): string {
  if (ref.startsWith("refs/remotes/")) return ref.slice("refs/remotes/".length);
  if (ref.startsWith("refs/heads/")) return ref.slice("refs/heads/".length);
  return ref;
}

/** Whether `checkoutPath` has an `origin` git remote configured. */
async function hasOriginRemote(checkoutPath: string): Promise<boolean> {
  const remotes = await runGitAsync(checkoutPath, ["remote"]);
  if (remotes.status !== 0) return false;
  return remotes.stdout.split(/\r?\n/u).some(line => line.trim() === "origin");
}

/** Resolve `ref` to its commit SHA in `checkoutPath`, or `undefined` if it does not resolve to a commit. */
async function resolveRefCommitSha(checkoutPath: string, ref: string): Promise<string | undefined> {
  try {
    const verified = await runGitAsync(checkoutPath, ["rev-parse", "--verify", "--quiet", `${ref}^{commit}`]);
    if (verified.status !== 0) return undefined;
    const sha = verified.stdout.trim();
    return sha.length > 0 ? sha : undefined;
  } catch (error) {
    if (error instanceof GitUnavailableError) return undefined;
    return undefined;
  }
}

/** Verify that `ref` resolves to a commit in `checkoutPath`. */
async function refPointsToCommit(checkoutPath: string, ref: string): Promise<boolean> {
  const verified = await runGitAsync(checkoutPath, ["rev-parse", "--verify", "--quiet", `${ref}^{commit}`]);
  return verified.status === 0;
}

/**
 * Find the repository's default branch ref without mutating the checkout.
 *
 * When an `origin` remote exists, checks `refs/remotes/origin/HEAD` (resolving its symbolic target when present),
 * `refs/remotes/origin/main`, and `refs/remotes/origin/master` first so unpushed local commits are not mistaken for
 * merged default-branch state. Falls back to `refs/heads/main` and `refs/heads/master` when no remote default branch
 * ref exists. Returns the first valid ref name pointing at a commit, or `undefined` outside git / when none exists.
 */
export async function findDefaultBranch(checkoutPath: string): Promise<string | undefined> {
  try {
    if (await hasOriginRemote(checkoutPath)) {
      const symbolic = await runGitAsync(checkoutPath, ["symbolic-ref", "--quiet", "refs/remotes/origin/HEAD"]);
      if (symbolic.status === 0) {
        const target = symbolic.stdout.trim();
        if (target.length > 0 && await refPointsToCommit(checkoutPath, target)) return target;
      } else if (await refPointsToCommit(checkoutPath, "refs/remotes/origin/HEAD")) {
        return "refs/remotes/origin/HEAD";
      }
      for (const candidate of REMOTE_DEFAULT_BRANCH_CANDIDATES) {
        if (await refPointsToCommit(checkoutPath, candidate)) return candidate;
      }
    }
    for (const candidate of LOCAL_DEFAULT_BRANCH_CANDIDATES) {
      if (await refPointsToCommit(checkoutPath, candidate)) return candidate;
    }
    return undefined;
  } catch (error) {
    if (error instanceof GitUnavailableError) return undefined;
    return undefined;
  }
}

/** Extract a rule ID from a JSON or `.rerail` file's raw text; undefined when unreadable or missing an ID. */
function extractRuleIdFromText(name: string, text: string): string | undefined {
  if (name.endsWith(RERAIL_DOCUMENT_EXTENSION)) return policyIdOf(text);
  if (name.endsWith(".json")) {
    try {
      const parsed: unknown = JSON.parse(text);
      if (typeof parsed === "object" && parsed !== null && "id" in parsed && typeof parsed.id === "string" && parsed.id.trim().length > 0) {
        return parsed.id;
      }
    } catch {
      return undefined;
    }
  }
  return undefined;
}

/**
 * Read rule IDs from `.rerail/rules/*.json` and `.rerail/rules/*.rerail` on the repository's default branch using
 * pure read-only git commands (`git ls-tree` and `git show`). Returns `undefined` when no default branch exists.
 */
export async function defaultBranchRuleIds(checkoutPath: string): Promise<DefaultBranchRuleIds | undefined> {
  const branch = await findDefaultBranch(checkoutPath);
  if (branch === undefined) return undefined;

  const ruleIds = new Set<string>();
  try {
    const listed = await runGitAsync(checkoutPath, ["ls-tree", "-z", branch, "--", `${WORKTREE_RULES_FOLDER}/`]);
    if (listed.status !== 0 || listed.stdout.length === 0) return { branch, ruleIds };

    const entries = listed.stdout.split("\0").filter(entry => entry.length > 0);
    for (const entry of entries) {
      const tab = entry.indexOf("\t");
      if (tab === -1) continue;
      const meta = entry.slice(0, tab).split(/\s+/u);
      const mode = meta[0];
      const type = meta[1];
      const relPath = entry.slice(tab + 1);
      // Skip symlinks (120000), subtrees, and anything not directly under `.rerail/rules/`.
      if (mode === "120000" || type !== "blob") continue;
      if (!relPath.startsWith(`${WORKTREE_RULES_FOLDER}/`)) continue;
      const fileName = relPath.slice(WORKTREE_RULES_FOLDER.length + 1);
      if (fileName.includes("/")) continue;
      if (!fileName.endsWith(".json") && !fileName.endsWith(RERAIL_DOCUMENT_EXTENSION)) continue;

      const shown = await runGitAsync(checkoutPath, ["show", `${branch}:${relPath}`], { maxBuffer: MAX_RULE_FILE_BYTES });
      if (shown.status !== 0) continue;
      const id = extractRuleIdFromText(fileName, shown.stdout);
      if (id !== undefined) ruleIds.add(id);
    }
  } catch (error) {
    if (error instanceof GitUnavailableError) return undefined;
    throw error;
  }

  return { branch, ruleIds };
}

/**
 * Check which of `ruleIds` already exist in `.rerail/rules/` on `checkoutPath`'s default branch.
 * Returns `undefined` when no default branch is found.
 */
export async function defaultBranchHasRuleIds(
  checkoutPath: string,
  ruleIds: readonly string[],
): Promise<DefaultBranchRuleIdCheck | undefined> {
  const read = await defaultBranchRuleIds(checkoutPath);
  if (read === undefined) return undefined;
  const present = new Set<string>();
  const missing = new Set<string>();
  for (const id of ruleIds) {
    if (read.ruleIds.has(id)) present.add(id);
    else missing.add(id);
  }
  return { branch: read.branch, present, missing };
}

/** A rule loaded and validated from `<defaultBranch>:.rerail/rules/` via `worktreeRuleCatalog`. */
type LoadedDefaultBranchRule =
  | { readonly kind: "code"; readonly rule: CodeRule }
  | { readonly kind: "conversation"; readonly rule: ConversationRule }
  | { readonly kind: "rerail"; readonly stored: StoredRerailRule };

/** Result of extracting and validating `<defaultBranch>:.rerail/rules/` through `worktreeRuleCatalog`. */
interface DefaultBranchLoadedRules {
  readonly loaded: ReadonlyMap<string, LoadedDefaultBranchRule>;
  /** Rule IDs whose file existed on the default branch but failed to load in `worktreeRuleCatalog`, mapped to reason. */
  readonly skippedReasons: ReadonlyMap<string, string>;
}

/** Validate a relative POSIX path inside `.rerail/rules/` before writing into a temporary verification directory. */
function isSafeInnerRulesPath(innerPath: string): boolean {
  return innerPath.length > 0
    && !innerPath.startsWith("/")
    && innerPath.split("/").every(part => part !== "" && part !== "." && part !== ".." && !part.includes("\\") && !part.includes(":"));
}

/**
 * Extract `<branch>:.rerail/rules/` into a clean temporary directory, validate and load it through
 * `worktreeRuleCatalog`, and capture each loaded rule's parsed content (including `.rerail` helper files) before
 * removing the temporary directory.
 */
async function loadDefaultBranchRules(
  checkoutPath: string,
  branch: string,
  installedCatalog: RuleCatalog,
): Promise<DefaultBranchLoadedRules> {
  const loaded = new Map<string, LoadedDefaultBranchRule>();
  const skippedReasons = new Map<string, string>();

  let listed;
  try {
    listed = await runGitAsync(checkoutPath, ["ls-tree", "-r", "-l", "-z", branch, "--", `${WORKTREE_RULES_FOLDER}/`]);
  } catch (error) {
    if (error instanceof GitUnavailableError) return { loaded, skippedReasons };
    throw error;
  }
  if (listed.status !== 0 || listed.stdout.length === 0) return { loaded, skippedReasons };

  const entries = listed.stdout.split("\0").filter(entry => entry.length > 0);
  if (entries.length === 0) return { loaded, skippedReasons };

  const tempRoot = physicalPath(mkdtempSync(join(tmpdir(), "rerail-default-branch-")));
  try {
    const tempRulesDir = worktreeRulesDirectory(tempRoot);
    mkdirSync(tempRulesDir, { recursive: true });

    const topLevelRulePaths = new Map<string, string>();
    let extractedCount = 0;

    for (const entry of entries) {
      if (extractedCount >= MAX_RULES_FOLDER_ENTRIES) break;
      const tab = entry.indexOf("\t");
      if (tab === -1) continue;
      const meta = entry.slice(0, tab).trim().split(/\s+/u);
      const mode = meta[0];
      const type = meta[1];
      const sizeText = meta[3];
      const relPath = entry.slice(tab + 1);
      if (mode === "120000" || type !== "blob") continue;
      if (!relPath.startsWith(`${WORKTREE_RULES_FOLDER}/`)) continue;
      const innerPath = relPath.slice(WORKTREE_RULES_FOLDER.length + 1);
      if (!isSafeInnerRulesPath(innerPath)) continue;

      const size = sizeText === undefined ? Number.NaN : Number(sizeText);
      if (!Number.isNaN(size) && size > MAX_RULE_FILE_BYTES) continue;

      const shown = await runGitAsync(checkoutPath, ["show", `${branch}:${relPath}`], { maxBuffer: MAX_RULE_FILE_BYTES });
      if (shown.status !== 0) continue;

      const targetPath = join(tempRulesDir, ...innerPath.split("/"));
      mkdirSync(dirname(targetPath), { recursive: true });
      writeFileSync(targetPath, shown.stdout, "utf8");
      extractedCount += 1;

      if (!innerPath.includes("/") && (innerPath.endsWith(".json") || innerPath.endsWith(RERAIL_DOCUMENT_EXTENSION))) {
        const id = extractRuleIdFromText(innerPath, shown.stdout);
        if (id !== undefined && !topLevelRulePaths.has(id)) {
          topLevelRulePaths.set(id, physicalPath(targetPath));
        }
      }
    }

    const catalog = worktreeRuleCatalog(installedCatalog, tempRoot);
    const worktreeSkipped = catalog.skipped.slice(installedCatalog.skipped.length);
    const pack = catalog.packs.get(WORKTREE_PACK_ID);

    if (pack !== undefined) {
      for (const packRule of pack.rules) {
        const doc = catalog.documents.get(packRule.id);
        if (doc === undefined) continue;
        if (doc.kind === "code") {
          loaded.set(packRule.id, { kind: "code", rule: doc.rule });
        } else if (doc.kind === "conversation") {
          loaded.set(packRule.id, { kind: "conversation", rule: doc.rule });
        } else {
          // Capture included helper files while `tempRoot` is still on disk.
          loaded.set(packRule.id, { kind: "rerail", stored: storedRerailRuleOf(doc.rule) });
        }
      }
    }

    for (const [ruleId, filePath] of topLevelRulePaths) {
      if (loaded.has(ruleId)) continue;
      const match = worktreeSkipped.find(entry => physicalPath(entry.path) === filePath || entry.path === filePath);
      const reason = match?.reason ?? worktreeSkipped[0]?.reason ?? `failed to load in ${WORKTREE_RULES_FOLDER}/`;
      skippedReasons.set(ruleId, reason);
    }
  } finally {
    await removeScratch(tempRoot);
    // Clear the cached `worktreeCatalogs` entry for the removed temporary directory.
    worktreeRuleCatalog(installedCatalog, tempRoot);
  }

  return { loaded, skippedReasons };
}

/** Normalize `.rerail` source / helper text for cross-platform comparison (CRLF -> LF, trimmed). */
function normalizeRerailText(text: string): string {
  return text.replace(/\r\n/gu, "\n").trim();
}

/** Compare two `.rerail` included-helper maps by sorted keys and LF-normalized content. */
function rerailHelperFilesMatch(
  left: Readonly<Record<string, string>>,
  right: Readonly<Record<string, string>>,
): boolean {
  const leftKeys = Object.keys(left).sort(compareDeterministicStrings);
  const rightKeys = Object.keys(right).sort(compareDeterministicStrings);
  if (leftKeys.length !== rightKeys.length) return false;
  for (let index = 0; index < leftKeys.length; index += 1) {
    const key = leftKeys[index]!;
    if (key !== rightKeys[index]) return false;
    if (normalizeRerailText(left[key]!) !== normalizeRerailText(right[key]!)) return false;
  }
  return true;
}

/**
 * Verify that a rule loaded from `<defaultBranch>:.rerail/rules/` matches either the expected migrated output of
 * `libraryRule` (with repository mode baking and subfolder scoping) or the raw un-baked `libraryRule` document.
 */
function defaultBranchRuleMatchesLibrary(
  branchRule: LoadedDefaultBranchRule,
  libraryRule: MovableRuleInfo,
  effectiveMode: RuleMode,
  folders: readonly string[],
): boolean {
  if (libraryRule.document.kind === "code") {
    if (branchRule.kind !== "code") return false;
    const branchJson = stableJsonText(branchRule.rule);
    if (branchJson === undefined) return false;
    const expectedMigrated = codeRuleSchema.parse(migratedJsonCodeRule(libraryRule.document.rule, effectiveMode, folders));
    if (branchJson === stableJsonText(expectedMigrated)) return true;
    return branchJson === stableJsonText(libraryRule.document.rule);
  }

  if (libraryRule.document.kind === "conversation") {
    if (branchRule.kind !== "conversation") return false;
    const branchJson = stableJsonText(branchRule.rule);
    if (branchJson === undefined) return false;
    const expectedMigrated = conversationRuleSchema.parse({ ...libraryRule.document.rule, mode: effectiveMode });
    if (branchJson === stableJsonText(expectedMigrated)) return true;
    return branchJson === stableJsonText(libraryRule.document.rule);
  }

  if (branchRule.kind !== "rerail") return false;
  const rawStored = libraryRule.storedRerail;
  if (rawStored === undefined) return false;

  if (!rerailHelperFilesMatch(branchRule.stored.files, rawStored.files)) return false;
  const branchSource = normalizeRerailText(branchRule.stored.source);
  const expectedMigrated = serializeRerailSource(rawStored, libraryRule.document.rule.mode, effectiveMode, folders);
  return branchSource === normalizeRerailText(expectedMigrated.source)
    || branchSource === normalizeRerailText(rawStored.source);
}

/** Build the waiting-for-merge message when a rule is in the checkout but not yet on the default branch. */
function notYetOnDefaultBranchDetail(ruleId: string, defaultBranch: string | undefined): string {
  if (defaultBranch === undefined) {
    return `Rule "${ruleId}" is in this checkout's ${WORKTREE_RULES_FOLDER}/, but no default branch was found to confirm merge status. Pass --force to remove your local copy now.`;
  }
  const friendly = formatDefaultBranchName(defaultBranch);
  if (defaultBranch.startsWith("refs/remotes/")) {
    return `Rule "${ruleId}" is in this checkout's ${WORKTREE_RULES_FOLDER}/ but not yet on ${friendly}. Merge your changes and run \`git fetch\`, or pass --force to remove your local copy now.`;
  }
  return `Rule "${ruleId}" is in this checkout's ${WORKTREE_RULES_FOLDER}/ but not yet on ${friendly}. Merge your changes to ${friendly} first, or pass --force to remove your local copy now.`;
}

/**
 * Remove machine-local library rule attachments (and orphaned `library_rules` + `rule_catalog_identities` rows) for
 * rules already present and matching in `.rerail/rules/` on the default branch (or in `checkoutPath` when
 * `force: true`).
 *
 * Preserves `rule_settings` so existing repository/checkout `on`, `mode`, and other settings continue applying to the
 * migrated `.rerail/rules/` rule by ID.
 */
export async function cleanMigratedLibraryRules(
  db: RerailDatabase,
  installedCatalog: RuleCatalog,
  options: CleanMigratedLibraryRulesOptions,
): Promise<MigrationCleanResult> {
  const { checkoutRoot } = await resolveCheckoutForRepository(db, options.repositoryKey, options.checkoutPath);
  const force = options.force === true;

  const worktreeCatalog = worktreeRuleCatalog(installedCatalog, checkoutRoot);
  const defaultBranch = await findDefaultBranch(checkoutRoot);

  const { home, byRepo, repoAliases } = collectMigrationRecords(db, options.repositoryKey);
  const byRule = byRepo.get(options.repositoryKey) ?? new Map<string, MigrationRuleRecord>();

  const candidateIds = options.ruleIds === undefined
    ? [...byRule.keys()].sort(compareDeterministicStrings)
    : [...new Set(options.ruleIds)].filter(id => byRule.has(id));

  const movableCandidates: Array<{
    readonly ruleId: string;
    readonly record: MigrationRuleRecord;
    readonly folders: readonly string[];
    readonly rule: MovableRuleInfo;
  }> = [];
  for (const ruleId of candidateIds) {
    const record = byRule.get(ruleId);
    if (record === undefined) continue;
    const classified = classifyLibraryRecord(db, record);
    if (classified.state.status !== "movable") continue;
    movableCandidates.push({ ruleId, record, folders: record.folders, rule: classified.state.rule });
  }

  const defaultBranchRules = !force && defaultBranch !== undefined && movableCandidates.length > 0
    ? await loadDefaultBranchRules(checkoutRoot, defaultBranch, installedCatalog)
    : undefined;

  const repoSettings = !force && movableCandidates.length > 0
    ? readSettings(db, {
        where: and(
          eq(ruleSettings.ownerKind, "repository"),
          eq(ruleSettings.ownerId, options.repositoryKey),
          eq(ruleSettings.targetKind, "rule"),
        ),
        named: stderrRowLog(db),
      })
    : [];

  const eligibleSqlite: Array<{ readonly ruleId: string; readonly expectedPayloadHash: string }> = [];
  const eligiblePersonal: Array<{ readonly ruleId: string; readonly expectedPayloadHash: string }> = [];
  const waitingForMerge: WaitingMigrationRule[] = [];
  const notInRepo: string[] = [];

  for (const { ruleId, record, folders, rule } of movableCandidates) {
    const inCheckout = worktreeCatalog.packOf.get(ruleId) === WORKTREE_PACK_ID;
    const pushEligible = (): void => {
      if (record.storage === "personal") eligiblePersonal.push({ ruleId, expectedPayloadHash: rule.payloadHash });
      else eligibleSqlite.push({ ruleId, expectedPayloadHash: rule.payloadHash });
    };

    if (force) {
      if (inCheckout) pushEligible();
      else notInRepo.push(ruleId);
      continue;
    }

    const branchRule = defaultBranchRules?.loaded.get(ruleId);
    if (branchRule !== undefined) {
      const settingsForRule = repositoryRuleSettings(repoSettings, ruleId);
      const effectiveMode = resolveEffectiveField(settingsForRule, folders, s => s.mode, rule.document.rule.mode);
      if (defaultBranchRuleMatchesLibrary(branchRule, rule, effectiveMode, folders)) {
        pushEligible();
      } else {
        const friendly = formatDefaultBranchName(defaultBranch!);
        waitingForMerge.push({
          ruleId,
          defaultBranch,
          diverged: true,
          detail: `Rule "${ruleId}" on ${friendly} has different content from your local copy. Review the difference, or pass --force to remove your local copy anyway.`,
        });
      }
      continue;
    }

    const branchLoadError = defaultBranchRules?.skippedReasons.get(ruleId);
    if (branchLoadError !== undefined) {
      const friendly = formatDefaultBranchName(defaultBranch!);
      waitingForMerge.push({
        ruleId,
        defaultBranch,
        detail: `Rule "${ruleId}" exists on ${friendly} but failed to load (${branchLoadError}). Fix the rule file (and any included helper files) on ${friendly} first, or pass --force to remove your local copy now.`,
      });
      continue;
    }

    if (inCheckout) {
      waitingForMerge.push({
        ruleId,
        defaultBranch,
        detail: notYetOnDefaultBranchDetail(ruleId, defaultBranch),
      });
    } else {
      notInRepo.push(ruleId);
    }
  }

  const changedConcurrently: WaitingMigrationRule[] = [];
  const cleaned: CleanedLibraryRule[] = [];

  if (eligiblePersonal.length > 0 && home !== undefined) {
    const aliases = repoAliases.get(options.repositoryKey) ?? [];
    for (const candidate of eligiblePersonal) {
      const latest = loadPersonalCatalog(home).rules.get(candidate.ruleId);
      if (latest === undefined || latest.payloadHash !== candidate.expectedPayloadHash) {
        changedConcurrently.push({
          ruleId: candidate.ruleId,
          defaultBranch,
          diverged: true,
          detail: latest === undefined
            ? `Rule "${candidate.ruleId}" was removed concurrently before cleanup could finish.`
            : `Rule "${candidate.ruleId}" changed in your personal rules while verifying cleanup. Review your local changes and re-run cleanup.`,
        });
        continue;
      }
      if (latest.repositories.includes("*")) {
        removePersonalRuleFile(home, candidate.ruleId);
        cleaned.push({ ruleId: candidate.ruleId, removedFromLibrary: true });
      } else {
        detachPersonalRuleInConfig(home, candidate.ruleId, options.repositoryKey, undefined, aliases);
        const configRead = readPersonalConfig(home);
        const remaining = configRead.ok ? configRead.config.rules[candidate.ruleId]?.repositories ?? [] : [];
        if (remaining.length === 0) {
          removePersonalRuleFile(home, candidate.ruleId);
          cleaned.push({ ruleId: candidate.ruleId, removedFromLibrary: true });
        } else {
          cleaned.push({ ruleId: candidate.ruleId, removedFromLibrary: false });
        }
      }
    }
  }

  if (eligibleSqlite.length > 0) {
    const sqliteCleaned = db.transaction(tx => {
        const result: CleanedLibraryRule[] = [];
        for (const candidate of eligibleSqlite) {
          const current = tx
            .select({ payloadHash: libraryRules.payloadHash })
            .from(libraryRules)
            .where(eq(libraryRules.ruleId, candidate.ruleId))
            .get();
          if (current === undefined || current.payloadHash !== candidate.expectedPayloadHash) {
            changedConcurrently.push({
              ruleId: candidate.ruleId,
              defaultBranch,
              diverged: true,
              detail: current === undefined
                ? `Rule "${candidate.ruleId}" was removed concurrently before cleanup could finish.`
                : `Rule "${candidate.ruleId}" changed in your local library while verifying cleanup. Review your local changes and re-run cleanup.`,
            });
            continue;
          }

          tx.delete(ruleAttachments)
            .where(and(
              eq(ruleAttachments.repositoryKey, options.repositoryKey),
              eq(ruleAttachments.sourceKind, "library_rule"),
              eq(ruleAttachments.sourceId, candidate.ruleId),
            ))
            .run();

          const remaining = tx
            .select({ repositoryKey: ruleAttachments.repositoryKey })
            .from(ruleAttachments)
            .where(and(eq(ruleAttachments.sourceKind, "library_rule"), eq(ruleAttachments.sourceId, candidate.ruleId)))
            .limit(1)
            .get();

          if (remaining === undefined) {
            tx.delete(libraryRules).where(eq(libraryRules.ruleId, candidate.ruleId)).run();
            tx.delete(ruleCatalogIdentities).where(eq(ruleCatalogIdentities.ruleId, candidate.ruleId)).run();
            result.push({ ruleId: candidate.ruleId, removedFromLibrary: true });
          } else {
            result.push({ ruleId: candidate.ruleId, removedFromLibrary: false });
          }
        }
        return result;
      }, { behavior: "immediate" });
    cleaned.push(...sqliteCleaned);
  }

  waitingForMerge.push(...changedConcurrently);

  return {
    repositoryKey: options.repositoryKey,
    checkoutPath: checkoutRoot,
    defaultBranch,
    cleaned,
    waitingForMerge,
    notInRepo,
  };
}

/** Maximum number of `(db, checkoutRoot, repositoryKey)` entries retained in `retireMergedCache`. */
const MAX_RETIRE_MERGED_CACHE_ENTRIES = 256;

/**
 * Memoizes checked `(defaultBranch, defaultBranchSha, candidateRuleIdsAndHashes)` states per
 * `(db, checkoutRoot, repositoryKey)` where nothing further can be retired, avoiding repeated git tree extraction.
 */
const retireMergedCache = new Map<string, string>();

function setRetireMergedCache(key: string, value: string): void {
  if (retireMergedCache.has(key)) {
    retireMergedCache.delete(key);
  } else if (retireMergedCache.size >= MAX_RETIRE_MERGED_CACHE_ENTRIES) {
    const oldestKey = retireMergedCache.keys().next().value;
    if (oldestKey !== undefined) retireMergedCache.delete(oldestKey);
  }
  retireMergedCache.set(key, value);
}

/** Clear the in-memory memoization cache used by `retireMergedLibraryRules` (intended for tests). */
export function clearRetireMergedCache(): void {
  retireMergedCache.clear();
}

/**
 * Safely and automatically retire machine-local library rule copies for `options.repositoryKey` once identical copies
 * are present and validated on the repository's default branch.
 *
 * Uses two zero-git fast paths (attached movable library rules in DB, then overlap with the checkout's
 * `.rerail/rules/`) plus bounded memoization keyed by `(checkoutRoot, defaultBranchCommitSha, candidates)` so repeat
 * reads do not re-extract the default-branch git tree.
 */
export async function retireMergedLibraryRules(
  db: RerailDatabase,
  installedCatalog: RuleCatalog,
  options: RetireMergedLibraryRulesOptions,
): Promise<readonly CleanedLibraryRule[]> {
  // Never auto-delete personal filesystem rules or archived SQLite rows once migrated (when personal rules are enabled).
  const home = personalRulesEnabled() ? personalHomeForDatabase(db.$client.name) : undefined;
  if (home !== undefined && isPersonalRulesMigrated(home)) return [];

  // Fast-path 1: zero git or filesystem calls when the repository has no movable library rules attached.
  const attachedRows = db
    .select({
      ruleId: libraryRules.ruleId,
      payloadHash: libraryRules.payloadHash,
    })
    .from(ruleAttachments)
    .innerJoin(libraryRules, eq(libraryRules.ruleId, ruleAttachments.sourceId))
    .where(and(
      eq(ruleAttachments.repositoryKey, options.repositoryKey),
      eq(ruleAttachments.sourceKind, "library_rule"),
      isNull(libraryRules.copiedFromRuleId),
    ))
    .orderBy(asc(libraryRules.ruleId))
    .all();
  if (attachedRows.length === 0) return [];

  if (!(await directoryExists(options.checkoutPath))) return [];
  const checkoutRoot = physicalPath(options.checkoutPath);

  // Fast-path 2: only inspect git when at least one attached local rule also exists in this checkout's `.rerail/rules/`.
  const worktreeCatalog = worktreeRuleCatalog(installedCatalog, checkoutRoot);
  const overlapping: Array<{ readonly ruleId: string; readonly payloadHash: string }> = [];
  const seenIds = new Set<string>();
  for (const row of attachedRows) {
    if (seenIds.has(row.ruleId)) continue;
    seenIds.add(row.ruleId);
    if (worktreeCatalog.packOf.get(row.ruleId) === WORKTREE_PACK_ID) {
      overlapping.push(row);
    }
  }
  if (overlapping.length === 0) return [];

  overlapping.sort((left, right) => compareDeterministicStrings(left.ruleId, right.ruleId));

  const defaultBranch = await findDefaultBranch(checkoutRoot);
  if (defaultBranch === undefined) return [];

  const defaultBranchSha = await resolveRefCommitSha(checkoutRoot, defaultBranch);
  if (defaultBranchSha === undefined) return [];

  const candidateSignature = overlapping.map(candidate => `${candidate.ruleId}=${candidate.payloadHash}`).join("\0");
  const cacheKey = `${db.$client.name}\0${checkoutRoot}\0${options.repositoryKey}`;
  const cacheValue = `${defaultBranch}\0${defaultBranchSha}\0${candidateSignature}`;
  if (retireMergedCache.get(cacheKey) === cacheValue) {
    setRetireMergedCache(cacheKey, cacheValue);
    return [];
  }

  const result = await cleanMigratedLibraryRules(db, installedCatalog, {
    repositoryKey: options.repositoryKey,
    checkoutPath: checkoutRoot,
    ruleIds: overlapping.map(candidate => candidate.ruleId),
    force: false,
  });

  const cleanedIds = new Set(result.cleaned.map(item => item.ruleId));
  const remaining = overlapping.filter(candidate => !cleanedIds.has(candidate.ruleId));
  if (remaining.length > 0) {
    const remainingSignature = remaining.map(candidate => `${candidate.ruleId}=${candidate.payloadHash}`).join("\0");
    setRetireMergedCache(cacheKey, `${defaultBranch}\0${defaultBranchSha}\0${remainingSignature}`);
  } else {
    retireMergedCache.delete(cacheKey);
  }

  return result.cleaned;
}
