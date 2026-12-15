/**
 * Operations on repository-owned rule configuration: repositories and checkouts, effective rules,
 * settings, attachments, start and stop, the library, By Rerail rules and pack recommendations. Every operation
 * names its target in the query or body (`repository`, `checkout`, `folder`); an MCP caller's checkout is the
 * default. GETs never record a checkout. Coding agents may change a repository's attachments and settings only
 * while it is not set up, to add a rule they created in the same call, or to add the copy of a By Rerail rule they
 * edited; they may never turn Follow .gitignore off; people may change anything.
 */
import { existsSync } from "node:fs";
import { isAbsolute, join, relative, sep } from "node:path";
import { and, eq, sql } from "drizzle-orm";
import { z, ZodError } from "zod";
import { resetRepositoryHistoryIn, type RerailDatabase } from "../engine/storage/database.js";
import { CodeRuleCompileError, EngineUnavailableError } from "../engine/code-rule/code-rule-compile.js";
import {
  CALLER_CWD_HEADER,
  normalizeFolder,
  type ApiCaller,
  type CheckoutContext,
  type EffectiveRule,
  type LibraryRule,
  type PersonalRuleEntry,
  type RepositoryKey,
  type RepositoryStatus,
  type RuleAttachment,
  type RuleCatalog,
  type RuleConfig,
  type RuleSetting,
  type RuleSettingTargetKind,
  type RuleSuppressions,
} from "../engine/catalog/repository-model.js";
import {
  attachPersonalRuleInConfig,
  copyRerailRuleToPersonal,
  detachPersonalRuleInConfig,
  isPersonalRulesMigrated,
  loadPersonalCatalog,
  personalHomeForDatabase,
  removePersonalRuleFile,
  withPersonalRules,
  writePersonalRuleFile,
} from "../engine/catalog/personal-rules/personal-pack.js";
import {
  PersonalConfigBusyError,
  PersonalConfigError,
  personalConfigPath,
  personalTargetMatchesRepository,
  readPersonalConfig,
  resolvePersonalTargetFolders,
  updatePersonalConfig,
  withPersonalConfigLockSync,
} from "../engine/catalog/personal-rules/personal-config.js";
import { compareDeterministicStrings } from "../engine/stable-json.js";
import { checkoutRealpath, physicalPath } from "../engine/catalog/checkout-control.js";
import { idRefusedNotice, repositoryIdentityLocationAsync } from "../engine/catalog/repository-identity.js";
import {
  acceptCheckout,
  checkoutStatus,
  linkAlias,
  listedCheckoutStates,
  listRepositories,
  parentCheckouts,
  placedCheckout,
  repositoryHistoryIds,
  type RepositoryListing,
} from "../engine/catalog/repository-registry.js";
import { setCheckoutStarted, setRepositoryStarted, stateOf } from "../runtime/repository-start.js";
import {
  addAttachment, listRepositoryRules, readSettings, recordSetUp, removeAttachment, setRuleSetting, setRuleSettingKeepingOptions, type ReadSetting,
} from "../engine/catalog/rule-configuration.js";
import {
  copyRerailRuleToLibrary,
  getLibraryRule,
  listLibraryRules,
  quarantinedLibraryRules,
  removeLibraryRule,
  validateLibraryDocument,
  writeLibraryRule,
} from "../engine/catalog/rule-library.js";
import { configureBundledCodeRule } from "../engine/catalog/rule-config.js";
import { BLOCK_STEERS_NOTE, type RuleMode } from "../engine/catalog/rule-mode.js";
import { untitledRuleRefusal } from "../engine/catalog/rule-schema.js";
import { blockModeEnabled, conversationRulesEnabled, experimentOffMessage, personalRulesEnabled, type ExperimentalFeature } from "../engine/experimental-features.js";
import { internalTesting } from "../engine/internal-testing.js";
import { cachedRecommendRulePacks, recentScan, rulePacksThatFit } from "../engine/catalog/rule-packs.js";
import { sessionRuleCatalog } from "../engine/catalog/packs-file/checkout-packs.js";
import { cachedIsDirectory, checkoutRecordedRules, checkoutsOnDisk, recordCheckoutRules, recordedRepositoryRules, recordedRuleFiles, teamRuleIdConflict } from "../engine/catalog/repository-rules/recorded-rules.js";
import {
  checkoutBranchName,
  cleanMigratedLibraryRules,
  migrateLibraryRulesToCheckout,
  retireMergedLibraryRules,
} from "../engine/catalog/migration/rule-migration.js";
import { recordedRuleCatalog, WORKTREE_PACK_ID, WORKTREE_RULES_FOLDER, worktreeRuleOrigin, worktreeRulesDirectory } from "../engine/catalog/worktree-pack.js";
import { rerailRuleFiles } from "../engine/catalog/rerail-rules/rerail-rule.js";
import { type BudgetStop, budgetStops, clearBudgetStops, repositoryOf, ruleFingerprint } from "../engine/rr/rr-over-budget.js";
import { checkouts, libraryRules, repositories, ruleAttachments, ruleSettings, RULE_KINDS } from "../engine/storage/schema.js";
import { ruleKindOf, type RuleDocument } from "../engine/catalog/rule-store.js";
import { ApiError, defineOperation, experimentalSummary, writtenWhenFree, type Operation, type RerailApiStores } from "./operation.js";
import {
  attachmentRecordSchema,
  attachmentsSetBodySchema,
  blockNoteShape,
  budgetStopInactive,
  followGitignoreBodySchema,
  type InactiveRule,
  inactiveOf,
  libraryRuleMoveBodySchema,
  libraryRuleMoveResultSchema,
  libraryRuleRemoveLocalBodySchema,
  libraryRuleRemoveLocalResultSchema,
  libraryRuleRecordSchema,
  libraryUpsertBodySchema,
  libraryUpsertResultSchema,
  linkBodySchema,
  quarantinedRuleSchema,
  rerailRuleBody,
  repositoryCheckoutsSchema,
  repositoryContextSchema,
  repositoryRulesSchema,
  repositorySummarySchema,
  resetBodySchema,
  resetResultSchema,
  rerailRuleSchema,
  ruleDocumentRecord,
  ruleSettingRecordSchema,
  settingsSetBodySchema,
  startBodySchema,
  startResultSchema,
  targetShape,
  tryAgainBodySchema,
  tryAgainResultSchema,
  userConfigSchema,
  userConfigSetBodySchema,
} from "./repository-contracts.js";
import { publishedRulePacksSchema, rulePackRecommendationsSchema } from "./rule-pack-contracts.js";
import { rulesDashboardUrl } from "./session-contracts.js";

interface TargetInput {
  readonly repository?: string | undefined;
  readonly checkout?: string | undefined;
  readonly folder?: string | undefined;
}

/** The mode a write sets, beside the one stored where it writes (undefined or null where none is). */
interface ModeWrite {
  readonly mode: RuleMode | null | undefined;
  readonly stored: RuleMode | null | undefined;
}

/**
 * Internal testing: refuses a write that puts a rule on `block` while Block mode is off, or stores a conversation rule
 * while conversation rules are off, in the daemon (`400 experimental-off`). A rule already on Block keeps it: writing
 * `block` where `block` is stored, as an edit of that rule or setting does, is not refused.
 */
function refuseExperimentsOff(writes: readonly ModeWrite[], kind?: "code" | "conversation"): void {
  const off = (feature: ExperimentalFeature, more = ""): ApiError => new ApiError(400, "experimental-off", `${experimentOffMessage(feature, "start the Rerail daemon with")}${more}`);
  if (kind === "conversation" && !conversationRulesEnabled()) throw off("CONVERSATION_RULES");
  if (writes.some(write => write.mode === "block" && write.stored !== "block") && !blockModeEnabled()) {
    throw off("BLOCK_MODE", ` ${BLOCK_STEERS_NOTE} Save it on steer.`);
  }
}

/** `{ note }` when a write puts a rule on `block`, which steers until block enforcement lands; else nothing. */
function blockNote(modes: ReadonlyArray<RuleMode | null | undefined>): { note?: string } {
  return modes.includes("block") ? { note: BLOCK_STEERS_NOTE } : {};
}

export interface Target {
  readonly repository: RepositoryListing;
  readonly checkout: CheckoutContext | undefined;
  /** Whether what Rerail recorded places `checkout` ({@link placedCheckout}), not its remote alone; false without one. */
  readonly recorded: boolean;
  /** The folder the target names: `folder`, else the folder `checkout` points into, else the agent's folder. */
  readonly folder: string;
}

function folderOf(folder: string): string {
  try {
    return normalizeFolder(folder);
  } catch (error) {
    throw new ApiError(400, "invalid-folder", (error as Error).message);
  }
}

/** The repository `key` names, by its own key or an alias. */
function findRepository(db: RerailDatabase, key: string): RepositoryListing | undefined {
  return listRepositories(db).find(repository => repository.repositoryKey === key || repository.aliases.includes(key));
}

function requireRepository(db: RerailDatabase, key: string): RepositoryListing {
  const repository = findRepository(db, key);
  if (repository === undefined) throw new ApiError(404, "repository-not-found", `repository ${key} is not known to Rerail`);
  return repository;
}

/** `path` relative to `root` when it lies inside it (or is it); undefined outside. A folder named `..cache` is inside. */
export function within(root: string, path: string): string | undefined {
  const inside = relative(root, path);
  return inside === ".." || inside.startsWith(`..${sep}`) || isAbsolute(inside) ? undefined : inside;
}

/** One answer for a path that doesn't exist and one Rerail hasn't seen, so the API is no existence oracle. */
function checkoutNotFound(path: string): ApiError {
  return new ApiError(404, "checkout-not-found", `Rerail has not seen a checkout at ${path}. Start Rerail there first: rerail start`);
}

/**
 * The checkout `path` is in and the folder inside it, never recording one: the API only acts on checkouts the CLI,
 * hooks or a trusted runtime recorded. Writes need the checkout itself recorded, not just its clone. `recorded` says
 * whether what Rerail recorded places it ({@link placedCheckout}), not its remote alone.
 */
export function checkoutAt(stores: RerailApiStores, path: string, write: boolean): { checkout: CheckoutContext; folder: string; recorded: boolean; ownRow: boolean } {
  let physical: string;
  try {
    physical = checkoutRealpath(path);
  } catch {
    throw checkoutNotFound(path);
  }
  const placed = placedCheckout(stores.checkouts(), physical);
  const rowAtPath = placed !== undefined && (!write || stores.database().select({ path: checkouts.checkoutPath }).from(checkouts)
    .where(eq(checkouts.checkoutPath, placed.checkout.checkoutPath)).get() !== undefined);
  if (placed === undefined || !rowAtPath) throw checkoutNotFound(path);
  const inside = within(placed.checkout.checkoutPath, physical);
  return { checkout: placed.checkout, folder: inside === undefined ? "" : folderOf(inside.split(sep).join("/")), recorded: placed.recorded, ownRow: placed.ownRow };
}

/**
 * The checkout a coding agent works in, `path`, as {@link checkoutAt} gives it, where what Rerail recorded places it.
 * The agent can change its checkout's remote and clone id file, so neither places it alone: a checkout whose recorded
 * row its clone id file no longer names, one only its remote or a clone id copied in names, and one a recording no
 * person asked for filed so and no person accepted yet, is refused, never taken for the repository they name.
 */
function agentCheckoutAt(stores: RerailApiStores, path: string, write: boolean): { checkout: CheckoutContext; folder: string; recorded: boolean; ownRow: boolean } {
  const located = checkoutAt(stores, path, write);
  if (located.recorded) return located;
  // Names no repository: which one a copied clone id or a remote would give is not the agent's to learn.
  throw new ApiError(403, "agent-not-permitted",
    `a coding agent works only in a checkout Rerail recorded and a person accepted, while its clone id file names the clone it was recorded with, or in a linked worktree of one; `
    + `${located.checkout.checkoutPath} is neither, and its remote alone does not place an agent in a repository. A person accepts it by running rerail start there`);
}

/** The repository a coding agent's own checkout belongs to ({@link agentCheckoutAt}); undefined for a person, or an agent whose call names no checkout. */
export function callerRepositoryKey(stores: RerailApiStores, caller: ApiCaller): string | undefined {
  return caller.kind === "person" || caller.checkout === undefined ? undefined : agentCheckoutAt(stores, caller.checkout, false).checkout.repositoryKey;
}

/**
 * Refuse a coding agent's call about what it does not work in: another repository, unless the target is a checkout
 * inside the agent's own checkout tree (a nested repository it edits as part of its work) that what Rerail recorded
 * places; one only its remote or a copied clone id places is the agent's to name. `does` says what it may do where it
 * may.
 */
function guardAgentRepository(stores: RerailApiStores, caller: ApiCaller, target: Pick<Target, "repository" | "checkout" | "recorded">, does: "reads" | "changes rules and settings"): void {
  if (caller.kind === "person") return;
  const own = callerRepositoryKey(stores, caller);
  const { repository, checkout } = target;
  if (own === repository.repositoryKey) return;
  if (own !== undefined && caller.checkout !== undefined && checkout !== undefined && target.recorded && within(caller.checkout, checkout.checkoutPath) !== undefined) return;
  throw new ApiError(403, "agent-not-permitted",
    `a coding agent ${does} only in the repository it works in${own === undefined ? "" : `, ${own}`}; a person can see ${repository.displayName} in the dashboard`);
}

function personalHomeOf(stores: RerailApiStores): string | undefined {
  if (!personalRulesEnabled()) return undefined;
  return stores.personalHome !== undefined ? stores.personalHome() : personalHomeForDatabase(stores.database().$client.name);
}

/**
 * The catalog an operation reads. On `checkout`: the installed packs, the packs its `.rerail/packs.json` keeps in the
 * repository, its own rules with those its repository's main checkouts hold (`sessionRuleCatalog`), and personal rules
 * from `$RERAIL_HOME`. On the repository `repositoryKey` alone: installed packs, main checkouts' `.rerail/rules`, and
 * personal rules. Neither: installed packs and personal rules.
 */
export function checkoutRuleCatalog(stores: RerailApiStores, checkout: CheckoutContext | undefined, repositoryKey?: RepositoryKey): RuleCatalog {
  const installed = stores.ruleCatalog();
  const personalHome = personalHomeOf(stores);
  if (checkout !== undefined) {
    return sessionRuleCatalog(installed, checkout.checkoutPath, recordedRuleFiles(stores.database(), installed, checkout), undefined, personalHome);
  }
  if (repositoryKey === undefined) return withPersonalRules(installed, personalHome);
  return withPersonalRules(
    recordedRuleCatalog(installed, repositoryKey, recordedRuleFiles(stores.database(), installed, { repositoryKey })),
    personalHome,
  );
}

/** The key of the repository `key` (a key or an alias names), or undefined where Rerail knows none. */
export function repositoryKeyOf(stores: RerailApiStores, key: string): RepositoryKey | undefined {
  return findRepository(stores.database(), key)?.repositoryKey;
}

/**
 * The checkout and repository an operation acts on: the `checkout` (with `repository`, if given, matching it), else
 * the `repository`, else the calling agent's checkout. `write` targets default to the whole repository. A coding agent
 * reaches only the repository it works in, whatever it names: another's rules, settings and checkouts are not its
 * business, and its paths are the person's. It is refused before a mismatch is told, which would name the repository a
 * checkout it may not reach belongs to.
 */
export function resolveTarget(stores: RerailApiStores, input: TargetInput, caller: ApiCaller, write: boolean): Target {
  const db = stores.database();
  const located = input.checkout !== undefined
    ? checkoutAt(stores, input.checkout, write)
    : input.repository === undefined && caller.kind === "agent" && caller.checkout !== undefined
      ? { ...agentCheckoutAt(stores, caller.checkout, write), folder: caller.folder }
      : undefined;
  if (located === undefined && input.repository === undefined) {
    throw new ApiError(400, "target-required", "name a repository or a checkout");
  }
  const repository = requireRepository(db, located?.checkout.repositoryKey ?? input.repository!);
  const folder = input.folder !== undefined ? folderOf(input.folder) : write ? "" : located?.folder ?? "";
  const target = { repository, checkout: located?.checkout, recorded: located?.recorded ?? false, folder };
  guardAgentRepository(stores, caller, target, write ? "changes rules and settings" : "reads");
  if (located !== undefined && input.repository !== undefined && findRepository(db, input.repository)?.repositoryKey !== repository.repositoryKey) {
    throw new ApiError(400, "target-mismatch", `checkout ${located.checkout.checkoutPath} belongs to ${repository.repositoryKey}, not ${input.repository}`);
  }
  return target;
}

/** A coding agent changes a checkout's own settings or start state only in its own checkout or one nested in it. */
function guardAgentCheckout(caller: ApiCaller, checkout: CheckoutContext): void {
  if (caller.kind === "person") return;
  if (caller.checkout === undefined || within(caller.checkout, checkout.checkoutPath) === undefined) {
    throw new ApiError(403, "agent-not-permitted", "a coding agent changes checkout settings and start state only in its own checkout and the checkouts inside it");
  }
}

/**
 * Refuse an agent's change to a repository's attachments or settings: another repository's always (an agent at work in
 * one repository never plants a rule, and the steer text it carries, in another's future sessions), and its own
 * repository's once it is set up unless `allowed` says why it may.
 */
function guardAgent(stores: RerailApiStores, caller: ApiCaller, target: Target, allowed = false): void {
  if (caller.kind === "person") return;
  guardAgentRepository(stores, caller, target, "changes rules and settings");
  if (target.repository.configuredAt === null || allowed) return;
  const url = rulesDashboardUrl(stores.dashboardOrigin(), {
    repositoryKey: target.repository.repositoryKey,
    checkoutPath: target.checkout?.checkoutPath ?? null,
  });
  throw new ApiError(403, "agent-not-permitted",
    `${target.repository.displayName} is set up, so a coding agent can't change its rules for the whole repository. `
    + `Change them for this worktree instead, or ask the person to change them in the dashboard: ${url}`);
}

function effectiveStatus(db: RerailDatabase, checkout: CheckoutContext): RepositoryStatus {
  return checkoutStatus(db, checkout);
}

export function repositorySummary(
  repository: RepositoryListing,
  db?: Pick<RerailDatabase, "select">,
): z.infer<typeof repositorySummarySchema> {
  return {
    repositoryKey: repository.repositoryKey,
    name: repository.displayName,
    aliases: [...repository.aliases],
    setUp: repository.configuredAt !== null,
    configuredAt: repository.configuredAt,
    started: repository.started,
    state: stateOf({ started: repository.started, setUp: repository.configuredAt !== null, startedBy: "repository" }),
    followGitignore: repository.followGitignore,
    checkoutCount: repository.checkouts.length,
    ...(db === undefined ? {} : {
      activeCheckoutCount: repository.checkouts.filter(checkout => checkout.accepted && cachedIsDirectory(checkout.checkoutPath)).length,
    }),
  };
}

/**
 * The session `repository_id`s of a repository's history (see {@link repositoryHistoryIds}). An unknown key matches
 * only itself.
 */
export function historyRepositoryIds(stores: RerailApiStores, key: string): string[] {
  const repository = findRepository(stores.database(), key);
  return repository === undefined ? [key] : repositoryHistoryIds(repository);
}

/**
 * The session `repository_id`s whose history `caller` may read, narrowed to `repository` when it names one; undefined
 * is every repository's. A person reads the whole machine's history. A coding agent reads only the history of the
 * repository its own checkout belongs to, as what Rerail recorded places that checkout ({@link agentCheckoutAt}):
 * transcripts hold prompts and tool output, and violations hold source, so an agent at work in one repository never
 * reads another's. An agent with no checkout reads none, and is told so. An agent in a checkout what Rerail recorded
 * does not place (not accepted, or placed by its remote or a clone id file alone) reads none either: sessions are
 * recorded under the repository's key, not the checkout's clone, so none there is told apart as its own.
 */
export function historyScope(stores: RerailApiStores, caller: ApiCaller, repository: string | undefined): string[] | undefined {
  if (caller.kind === "person") return repository === undefined ? undefined : historyRepositoryIds(stores, repository);
  if (caller.checkout === undefined) {
    throw new ApiError(403, "agent-not-permitted",
      `a coding agent reads only the history of the repository it works in; connect through Rerail's MCP bridge from a session in that repository, which names it in ${CALLER_CWD_HEADER}`);
  }
  const located = checkoutAt(stores, caller.checkout, false);
  if (!located.recorded) return [];
  const { repositoryKey } = located.checkout;
  if (repository !== undefined && repository !== repositoryKey && findRepository(stores.database(), repository)?.repositoryKey !== repositoryKey) {
    throw new ApiError(403, "agent-not-permitted",
      `a coding agent reads only the history of the repository it works in, ${repositoryKey}; a person can read ${repository}'s in the dashboard`);
  }
  return historyRepositoryIds(stores, repositoryKey);
}

/**
 * The canonical checkout path `checkout` filters history to, or undefined when omitted. A coding agent may only filter
 * to a checkout recorded in its own repository; naming another repository's checkout (or one outside its repository) is
 * refused with `403 agent-not-permitted`.
 */
export function historyCheckout(
  stores: RerailApiStores,
  caller: ApiCaller,
  checkout: string | undefined,
): string | undefined {
  if (checkout === undefined) return undefined;
  const resolved = physicalPath(checkout);
  if (caller.kind === "person") {
    try {
      return checkoutAt(stores, resolved, false).checkout.checkoutPath;
    } catch {
      return resolved;
    }
  }
  if (caller.checkout === undefined) {
    throw new ApiError(403, "agent-not-permitted",
      `a coding agent reads only the history of the repository it works in; connect through Rerail's MCP bridge from a session in that repository, which names it in ${CALLER_CWD_HEADER}`);
  }
  const own = checkoutAt(stores, caller.checkout, false);
  const requested = checkoutAt(stores, resolved, false);
  if (!own.recorded || !requested.recorded || requested.checkout.repositoryKey !== own.checkout.repositoryKey) {
    throw new ApiError(403, "agent-not-permitted",
      `a coding agent reads only the history of the repository it works in${own.recorded ? `, ${own.checkout.repositoryKey}` : ""}`);
  }
  return requested.checkout.checkoutPath;
}

/**
 * When each effective rule was added here and, for a rule created by you, when it was last edited and which By Rerail
 * rule it is an edited copy of.
 */
interface RuleDates {
  /** `created_at` by attachment: `sourceKind\0sourceId\0folder`. */
  readonly added: ReadonlyMap<string, number>;
  /** `updated_at` by library rule id. */
  readonly updated: ReadonlyMap<string, number>;
  /** `copied_from_rule_id` by library rule id, for the edited copies only. */
  readonly copiedFrom: ReadonlyMap<string, string>;
  /** Movable library rule ids attached to this repository (used to detect local fallbacks beside `.rerail/rules/`). */
  readonly localFallbacks: ReadonlySet<string>;
}

function ruleDatesOf(db: RerailDatabase, repositoryKey: string, catalog: RuleCatalog): RuleDates {
  const attachments = db.select({
    sourceKind: ruleAttachments.sourceKind, sourceId: ruleAttachments.sourceId, folder: ruleAttachments.folder, createdAt: ruleAttachments.createdAt,
  }).from(ruleAttachments).where(eq(ruleAttachments.repositoryKey, repositoryKey)).all();
  const migrated = catalog.personal?.migrated === true;
  const library = migrated
    ? []
    : db.select({ ruleId: libraryRules.ruleId, updatedAt: libraryRules.updatedAt, copiedFromRuleId: libraryRules.copiedFromRuleId })
      .from(libraryRules).all();
  const movableLibraryIds = new Set(library.filter(row => row.copiedFromRuleId === null).map(row => row.ruleId));
  const localFallbacks = new Set(
    migrated
      ? []
      : attachments
        .filter(row => row.sourceKind === "library_rule" && movableLibraryIds.has(row.sourceId))
        .map(row => row.sourceId),
  );
  const repo = findRepository(db, repositoryKey);
  const repoAliases = repo?.aliases ?? [];
  const updated = new Map(library.map(row => [row.ruleId, row.updatedAt]));
  const copiedFrom = new Map(library.flatMap(row => (row.copiedFromRuleId === null ? [] : [[row.ruleId, row.copiedFromRuleId] as const])));
  if (catalog.personal !== undefined) {
    for (const entry of catalog.personal.rules.values()) {
      updated.set(entry.ruleId, entry.updatedAt);
      if (entry.copiedFromRuleId !== null) copiedFrom.set(entry.ruleId, entry.copiedFromRuleId);
      else copiedFrom.delete(entry.ruleId);
      if (entry.copiedFromRuleId === null && personalTargetMatchesRepository(entry, repositoryKey, repoAliases)) {
        localFallbacks.add(entry.ruleId);
      }
    }
  }
  return {
    added: new Map(attachments.map(row => [`${row.sourceKind}\0${row.sourceId}\0${row.folder}`, row.createdAt])),
    updated,
    copiedFrom,
    localFallbacks,
  };
}

/** The `.rerail` rules Rerail turned off for their budget, as one view of a repository reads them. */
export interface StoppedRules {
  /** Each rule id's stops, oldest first. */
  readonly byRule: ReadonlyMap<string, readonly BudgetStop[]>;
  /** Whether `stop` holds `rule` as it is now, its files and values, for this view. */
  readonly holds: (stop: BudgetStop, rule: EffectiveRule) => boolean;
}

const NONE_STOPPED: StoppedRules = { byRule: new Map(), holds: () => false };

/**
 * The `.rerail` rules of repository `repositoryKey` that Rerail turned off: a run of their set over one of its
 * checkouts passed a budget, and the person has not acted since (decision 0796, `rr-over-budget.ts`). A stop is the
 * repository's where it was made in the common Git folder of one of its recorded checkouts, or one of them ran or
 * skipped the set (a checkout outside Git is its own repository). A rule reads as turned off only by a stop that holds
 * it as it is now: on `checkout`, as that checkout holds it, its own files and values; on the repository, as the
 * repository's rules hold it or as one of the checkouts the stop names still does, so a worktree's own copy turned off
 * there reads as turned off too. An edited rule, or one with other values, runs, so it reads as running at once.
 */
export function stoppedRules(stores: RerailApiStores, repositoryKey: string, checkout?: CheckoutContext): StoppedRules {
  const stops = budgetStops();
  if (stops.length === 0) return NONE_STOPPED;
  const mine = repositoryStops(stores, repositoryKey);
  const byRule = new Map<string, BudgetStop[]>();
  for (const stop of stops.filter(mine)) for (const id of stop.ruleIds) byRule.set(id, [...(byRule.get(id) ?? []), stop]);
  if (byRule.size === 0) return NONE_STOPPED;
  const holdsHere = (stop: BudgetStop, rule: EffectiveRule) => stop.rules[rule.document.rule.id] === fingerprintOf(rule);
  if (checkout !== undefined) return { byRule, holds: holdsHere };
  const held = stoppedCheckoutFingerprints(stores, repositoryKey, [...byRule.values()].flat());
  return {
    byRule,
    holds: (stop, rule) => holdsHere(stop, rule)
      || stopCheckouts(stop).some(path => held.get(path)?.get(rule.document.rule.id)?.has(stop.rules[rule.document.rule.id]!) === true),
  };
}

/** The fingerprint of a `.rerail` rule as `rule` holds it: its files as the catalog read them, and its values. */
function fingerprintOf(rule: EffectiveRule): string | undefined {
  return rule.document.kind === "rerail" ? ruleFingerprint(rerailRuleFiles(rule.document.rule), rule.config) : undefined;
}

/** The checkouts where `stop` was made or skipped its set. */
const stopCheckouts = (stop: BudgetStop): readonly string[] => [stop.passedIn, ...stop.checkouts];

/**
 * For each recorded checkout of repository `repositoryKey` that `stops` name, the fingerprints of its own `.rerail`
 * rules (files and values) by rule id, for the rules those stops hold. A checkout no longer on disk holds none.
 */
function stoppedCheckoutFingerprints(
  stores: RerailApiStores,
  repositoryKey: string,
  stops: readonly BudgetStop[],
): ReadonlyMap<string, ReadonlyMap<string, ReadonlySet<string>>> {
  const ids = new Set(stops.flatMap(stop => stop.ruleIds));
  const byCheckout = new Map<string, ReadonlyMap<string, ReadonlySet<string>>>();
  for (const checkout of stoppedCheckouts(stores, repositoryKey, stops)) {
    const byId = new Map<string, Set<string>>();
    for (const rule of checkoutRules(stores, checkout)) {
      const fingerprint = fingerprintOf(rule);
      if (fingerprint === undefined || !ids.has(rule.document.rule.id)) continue;
      byId.set(rule.document.rule.id, (byId.get(rule.document.rule.id) ?? new Set()).add(fingerprint));
    }
    byCheckout.set(checkout.checkoutPath, byId);
  }
  return byCheckout;
}

/** The recorded checkouts of repository `repositoryKey`, on disk now, where `stops` were made or skipped their sets. */
function stoppedCheckouts(stores: RerailApiStores, repositoryKey: string, stops: readonly BudgetStop[]): CheckoutContext[] {
  const recorded = repositoryCheckoutPaths(stores, repositoryKey);
  const paths = new Set(stops.flatMap(stopCheckouts).filter(path => recorded.has(path) && existsSync(path)));
  return [...paths].flatMap(path => {
    const checkout = stores.checkouts()(path);
    return checkout?.repositoryKey === repositoryKey ? [checkout] : [];
  });
}

/**
 * What the repository view of `repositoryKey`'s rules Rerail turned off reads beyond its own catalog: each checkout a
 * stop names, as its catalog reads its rules now. Part of that view's entity tag, so a worktree's edit to its own copy
 * of a turned-off rule shows. Empty where nothing is turned off.
 */
export function stoppedCheckoutsDigest(stores: RerailApiStores, repositoryKey: string): string {
  const all = budgetStops();
  // Nothing turned off, the common case: no checkout is read.
  if (all.length === 0) return "";
  const stops = all.filter(repositoryStops(stores, repositoryKey));
  if (stops.length === 0) return "";
  return stoppedCheckouts(stores, repositoryKey, stops)
    .map(checkout => `${checkout.checkoutPath}=${checkoutRuleCatalog(stores, checkout, repositoryKey).digest}`).join(",");
}

/** Whether a stop is repository `repositoryKey`'s, as {@link stoppedRules} reads it: what Try again ends too. */
function repositoryStops(stores: RerailApiStores, repositoryKey: string): (stop: BudgetStop) => boolean {
  const paths = repositoryCheckoutPaths(stores, repositoryKey);
  const commons = new Set([...paths].map(repositoryOf));
  return stop => commons.has(stop.repository) || paths.has(stop.passedIn) || stop.checkouts.some(path => paths.has(path));
}

/** The rules `checkout` holds: the repository's, with its own `.rerail` rules and the settings of it and its parents. */
function checkoutRules(stores: RerailApiStores, checkout: CheckoutContext): readonly EffectiveRule[] {
  const db = stores.database();
  return listRepositoryRules(db, checkoutRuleCatalog(stores, checkout, checkout.repositoryKey), checkout.repositoryKey, {
    checkoutPath: checkout.checkoutPath,
    parentCheckoutPaths: parentCheckouts(db, checkout).map(parent => parent.checkoutPath),
  }).rules;
}

/**
 * How many of repository `repositoryKey`'s `.rerail` rules that are on Rerail turned off for their budget: what a
 * session's status line says apart from its rules that run. On `checkout`, the session's, as that checkout holds its
 * rules; otherwise as the repository view reads them. A stop of rules since turned off or taken out counts none.
 */
export function turnedOffRuleCount(stores: RerailApiStores, repositoryKey: string, checkout?: CheckoutContext): number {
  const stopped = stoppedRules(stores, repositoryKey, checkout);
  if (stopped.byRule.size === 0) return 0;
  const rules = checkout === undefined
    ? listRepositoryRules(stores.database(), checkoutRuleCatalog(stores, undefined, repositoryKey), repositoryKey).rules
    : checkoutRules(stores, checkout);
  return new Set(rules.filter(rule => rule.on && stoppedInactive(rule, stopped) !== undefined).map(rule => rule.document.rule.id)).size;
}

/** The paths of repository `repositoryKey`'s recorded checkouts. */
function repositoryCheckoutPaths(stores: RerailApiStores, repositoryKey: string): Set<string> {
  return new Set(stores.database().select({ path: checkouts.checkoutPath }).from(checkouts)
    .where(eq(checkouts.repositoryKey, repositoryKey)).all().map(row => row.path));
}

/** Why `rule` does not run, where it is a `.rerail` rule Rerail turned off (`stopped`) as it is now. */
function stoppedInactive(rule: EffectiveRule, stopped: StoppedRules): InactiveRule | undefined {
  if (rule.document.kind !== "rerail") return undefined;
  const stop = stopped.byRule.get(rule.document.rule.id)?.findLast(each => stopped.holds(each, rule));
  return stop === undefined ? undefined : budgetStopInactive(stop);
}

/** `record`, given why Rerail turned its rule off (`inactive`) where nothing else keeps it from running first. */
function withStopped<T extends object>(record: T, inactive: InactiveRule | undefined): T | (T & { inactive: InactiveRule }) {
  if (inactive === undefined || "inactive" in record && record.inactive !== undefined) return record;
  return { ...record, inactive };
}

function effectiveRuleRecord(
  rule: EffectiveRule,
  dates: RuleDates,
  catalog: RuleCatalog,
  stopped: StoppedRules,
  shadowedIds: ReadonlySet<string>,
): z.infer<typeof repositoryRulesSchema>["rules"][number] {
  const isWorktreeRule = rule.source.kind === "pack" && rule.source.packId === WORKTREE_PACK_ID;
  const hasLocalFallback = isWorktreeRule && dates.localFallbacks.has(rule.document.rule.id);
  const ruleOrigin = isWorktreeRule ? worktreeRuleOrigin(catalog, rule.document.rule.id) : undefined;
  const shadowsPersonalRule = isWorktreeRule && shadowedIds.has(rule.document.rule.id);
  const personalEntry = rule.source.kind === "library_rule" ? catalog.personal?.rules.get(rule.source.id) : undefined;
  const personalOrigin = personalEntry === undefined
    ? undefined
    : {
      fileName: personalEntry.fileName,
      scope: personalEntry.repositories.includes("*") ? "all" as const : "repositories" as const,
      repositories: [...personalEntry.repositories],
    };
  const shared = {
    addedAt: dates.added.get(`${rule.source.kind}\0${rule.source.id}\0${rule.attachmentFolder}`) ?? (personalEntry?.updatedAt ?? null),
    updatedAt: rule.source.kind === "library_rule" ? dates.updated.get(rule.source.id) ?? null : null,
    copiedFromRuleId: rule.source.kind === "library_rule" ? dates.copiedFrom.get(rule.source.id) ?? null : null,
    ...(hasLocalFallback ? { hasLocalFallback: true } : {}),
    ...(ruleOrigin === undefined ? {} : { ruleOrigin }),
    ...(personalOrigin === undefined ? {} : { personalOrigin }),
    ...(shadowsPersonalRule ? { shadowsPersonalRule: true } : {}),
    source: { ...rule.source },
    folder: rule.attachmentFolder,
    on: rule.on,
    mode: rule.mode,
    onSource: rule.decidedBy.on,
    modeSource: rule.decidedBy.mode,
    suppressions: rule.suppressions,
    suppressionsSource: rule.decidedBy.suppressions,
    config: rule.config === null ? null : { ...rule.config },
    configSource: { ...rule.decidedBy.config },
    configError: rule.configError,
    revision: rule.revision,
    payloadHash: rule.payloadHash,
  };
  return { ...withStopped(ruleDocumentRecord(rule.document, rule.notRun), stoppedInactive(rule, stopped)), ...shared };
}

/** How many rules a repository has, one per rule id however many folders add it, and how many of them run. */
export interface RepositoryRuleCounts {
  readonly total: number;
  readonly on: number;
}

/**
 * {@link RepositoryRuleCounts} of repository `repositoryKey`'s own rules (`GET /api/repository/rules` with no checkout),
 * counted as the dashboard's repository list counts that answer (`ruleCountsOf` in ui/repo-rules.js): a rule runs
 * where it is on at every folder that adds it, its options apply at each, and Rerail evaluates its document. A
 * session's count can differ: it reads one checkout's own settings and rules too.
 */
export function repositoryRuleCounts(stores: RerailApiStores, repositoryKey: string): RepositoryRuleCounts {
  const byId = new Map<string, { folders: Set<string>; runs: boolean }>();
  const stopped = stoppedRules(stores, repositoryKey);
  const catalog = checkoutRuleCatalog(stores, undefined, repositoryKey);
  for (const rule of listRepositoryRules(stores.database(), catalog, repositoryKey).rules) {
    const known = byId.get(rule.document.rule.id) ?? { folders: new Set<string>(), runs: true };
    byId.set(rule.document.rule.id, known);
    // A folder already counted for the rule is not counted again, as the dashboard reads only its first entry there.
    if (known.folders.has(rule.attachmentFolder)) continue;
    known.folders.add(rule.attachmentFolder);
    known.runs &&= runsAtFolder(rule) && stoppedInactive(rule, stopped) === undefined;
  }
  return { total: byId.size, on: [...byId.values()].filter(rule => rule.runs).length };
}

/** Whether `rule` runs at the folder that adds it: on, its options apply, and Rerail evaluates its document. */
function runsAtFolder(rule: EffectiveRule): boolean {
  if (!rule.on || rule.configError !== null) return false;
  const record = ruleDocumentRecord(rule.document, rule.notRun);
  return !("inactive" in record) || record.inactive === undefined;
}

/** Every repository Rerail knows, as `GET /api/repositories` lists them to a person, each with its {@link repositoryRuleCounts}. */
export function repositoriesWithRuleCounts(stores: RerailApiStores): { repository: z.infer<typeof repositorySummarySchema>; counts: RepositoryRuleCounts }[] {
  const db = stores.database();
  return listRepositories(db).map(repository => ({
    repository: repositorySummary(repository, db),
    counts: repositoryRuleCounts(stores, repository.repositoryKey),
  }));
}

function libraryRecord(rule: LibraryRule): z.infer<typeof libraryRuleRecordSchema> {
  const shared = {
    revision: rule.revision,
    payloadHash: rule.payloadHash,
    copiedFromRuleId: rule.copiedFromRuleId,
    createdAt: rule.createdAt,
    updatedAt: rule.updatedAt,
  };
  switch (rule.document.kind) {
    case "code": return { kind: "code", rule: rule.document.rule, ...shared, ...inactiveOf("code", rule.document.rule) };
    case "conversation": return { kind: "conversation", rule: rule.document.rule, ...shared, ...inactiveOf("conversation", rule.document.rule) };
    case "rerail": return { kind: "rerail", rule: rerailRuleBody(rule.document.rule), ...shared };
  }
}

function personalRuleRecord(entry: PersonalRuleEntry): z.infer<typeof libraryRuleRecordSchema> {
  const shared = {
    revision: entry.revision,
    payloadHash: entry.payloadHash,
    copiedFromRuleId: entry.copiedFromRuleId,
    createdAt: entry.updatedAt,
    updatedAt: entry.updatedAt,
  };
  switch (entry.document.kind) {
    case "code": return { kind: "code", rule: entry.document.rule, ...shared, ...inactiveOf("code", entry.document.rule) };
    case "conversation": return { kind: "conversation", rule: entry.document.rule, ...shared, ...inactiveOf("conversation", entry.document.rule) };
    case "rerail": return { kind: "rerail", rule: rerailRuleBody(entry.document.rule), ...shared };
  }
}

interface SettingChange {
  readonly folder: string;
  readonly targetKind: RuleSettingTargetKind;
  readonly targetId: string;
  readonly on?: boolean | null | undefined;
  readonly mode?: RuleMode | null | undefined;
  readonly suppressions?: RuleSuppressions | null | undefined;
  readonly config?: RuleConfig | null | undefined;
}

/**
 * One change per (folder, target): a later entry's fields override an earlier one's, and a field it omits keeps the
 * earlier value, so `{ on: false }` then `{ mode: "log" }` asks for both.
 */
function foldedChanges(changes: readonly SettingChange[]): SettingChange[] {
  const folded = new Map<string, SettingChange>();
  for (const change of changes) {
    const key = `${change.folder}\0${change.targetKind}\0${change.targetId}`;
    const earlier = folded.get(key);
    folded.set(key, {
      folder: change.folder,
      targetKind: change.targetKind,
      targetId: change.targetId,
      on: change.on === undefined ? earlier?.on : change.on,
      mode: change.mode === undefined ? earlier?.mode : change.mode,
      suppressions: change.suppressions === undefined ? earlier?.suppressions : change.suppressions,
      config: change.config === undefined ? earlier?.config : change.config,
    });
  }
  return [...folded.values()];
}

/** Why options for `id` do not apply where it is your library or personal rule, JSON or `.rerail`, which takes none; undefined where it is not one. */
function libraryOptionsRefusal(stores: RerailApiStores, id: string): string | undefined {
  const home = personalHomeOf(stores);
  if (home !== undefined) {
    const personal = loadPersonalCatalog(home);
    if (personal.rules.has(id)) return `config applies to rules by Rerail; ${id} is your personal rule`;
    if (personal.migrated) return undefined;
  }
  const library = stores.database().select({ ruleId: libraryRules.ruleId }).from(libraryRules).where(eq(libraryRules.ruleId, id)).get();
  return library === undefined ? undefined : `config applies to rules by Rerail; ${id} is your library rule`;
}

/**
 * Rejects a `config` that can't apply: it is for one code rule by Rerail over the whole repository, and each option
 * must be one the rule's document declares, with a value its declaration allows.
 */
function checkConfig(stores: RerailApiStores, catalog: RuleCatalog, change: SettingChange): void {
  if (change.config === undefined || change.config === null) return;
  const id = change.targetId;
  if (change.targetKind !== "rule") throw new ApiError(400, "invalid-setting", `config applies to one rule, not to pack ${id}`);
  if (change.folder !== "") throw new ApiError(400, "invalid-setting", "config applies to a rule over the whole repository; set it with folder \"\"");
  const library = libraryOptionsRefusal(stores, id);
  if (library !== undefined) throw new ApiError(400, "invalid-setting", library);
  const configured = configureBundledCodeRule(catalog, id, change.config);
  if (!configured.ok) throw new ApiError(400, "invalid-setting", configured.reason);
}

/**
 * The `.rerail` rules a setting's target holds: the rule it names, or each such rule of the pack it names. A rule of
 * yours is one when the library stores it as written in `.rerail`, read or not.
 */
function rerailRulesOf(stores: RerailApiStores, catalog: RuleCatalog, change: SettingChange): string[] {
  if (change.targetKind === "rule") {
    const personalEntry = catalog.personal?.rules.get(change.targetId);
    if (personalEntry !== undefined) return personalEntry.document.kind === "rerail" ? [change.targetId] : [];
    if (catalog.personal?.migrated !== true) {
      const library = stores.database().select({ kind: sql<unknown>`json_extract(${libraryRules.document}, '$.kind')` })
        .from(libraryRules).where(eq(libraryRules.ruleId, change.targetId)).get();
      if (library !== undefined) return library.kind === "rerail" ? [change.targetId] : [];
    }
  }
  const ids = change.targetKind === "rule" ? [change.targetId] : (catalog.packs.get(change.targetId)?.rules ?? []).map(rule => rule.id);
  return ids.filter(id => catalog.documents.get(id)?.kind === "rerail");
}

/** Rejects a setting that cannot apply (`checkConfig`), or that puts a rule written in `.rerail` on block, which is not supported yet. */
function checkSetting(stores: RerailApiStores, catalog: RuleCatalog, change: SettingChange): void {
  const rerail = change.mode === "block" ? rerailRulesOf(stores, catalog, change) : [];
  if (rerail.length > 0) throw new ApiError(400, "invalid-setting", `block mode is not supported yet for a rule written in .rerail (${rerail.join(", ")}); use steer`);
  checkConfig(stores, catalog, change);
}

/** Whether the repository is not set up yet, read inside the caller's transaction. */
function notSetUp(db: Pick<RerailDatabase, "select">, repositoryKey: string): boolean {
  return db.select({ configuredAt: repositories.configuredAt }).from(repositories)
    .where(eq(repositories.repositoryKey, repositoryKey)).get()?.configuredAt === null;
}

/**
 * The setting `owner` stores for `change`'s folder and target, if any. Options whose stored text does not read are none
 * here (`readSettings`): a change that names no options keeps that text (`keepsOptions`), and one that names them mends the row.
 */
function storedSetting(db: Pick<RerailDatabase, "select">, owner: RuleSetting["owner"], change: SettingChange): ReadSetting | undefined {
  return readSettings(db, {
    where: and(
      eq(ruleSettings.ownerKind, owner.kind),
      eq(ruleSettings.ownerId, owner.kind === "repository" ? owner.repositoryKey : owner.checkoutPath),
      eq(ruleSettings.folder, change.folder),
      eq(ruleSettings.targetKind, change.targetKind),
      eq(ruleSettings.targetId, change.targetId),
    ),
  })[0];
}

/** The mode `change` writes to `owner`'s setting, beside the mode stored there. */
function settingModeWrite(db: Pick<RerailDatabase, "select">, owner: RuleSetting["owner"], change: SettingChange): ModeWrite {
  return { mode: change.mode, stored: storedSetting(db, owner, change)?.mode };
}

/** The setting `change` asks for: an omitted field keeps the stored value. */
function mergedSetting(db: Pick<RerailDatabase, "select">, owner: RuleSetting["owner"], change: SettingChange): RuleSetting {
  const stored = storedSetting(db, owner, change);
  return {
    owner,
    folder: change.folder,
    targetKind: change.targetKind,
    targetId: change.targetId,
    on: change.on === undefined ? stored?.on ?? null : change.on,
    mode: change.mode === undefined ? stored?.mode ?? null : change.mode,
    suppressions: change.suppressions === undefined ? stored?.suppressions ?? null : change.suppressions,
    config: change.config === undefined ? stored?.config ?? null : change.config,
  };
}

/**
 * Whether `change` names no options while those `owner`'s setting stores do not read: its write keeps that text, so the
 * rule keeps its `configError` until a change names options, `null` included, rather than running with its defaults.
 */
function keepsOptions(db: Pick<RerailDatabase, "select">, owner: RuleSetting["owner"], change: SettingChange): boolean {
  return change.config === undefined && (storedSetting(db, owner, change)?.unread ?? null) !== null;
}

/** Writes each of `changes` that keeps its stored options (`keepsOptions`); returns the others' settings for the caller to write. */
function writeKeptOptions(db: Pick<RerailDatabase, "select" | "insert" | "update" | "delete">, owner: RuleSetting["owner"], changes: readonly SettingChange[]): RuleSetting[] {
  const others: RuleSetting[] = [];
  for (const change of changes) {
    const setting = mergedSetting(db, owner, change);
    if (keepsOptions(db, owner, change)) setRuleSettingKeepingOptions(db, setting);
    else others.push(setting);
  }
  return others;
}

/** Adds `add` to repository `repositoryKey`, set up already, and writes `settings` there, in the caller's transaction. */
function addWithSettings(
  tx: Pick<RerailDatabase, "select" | "insert" | "update" | "delete">,
  repositoryKey: string,
  add: readonly Omit<RuleAttachment, "repositoryKey">[],
  settings: readonly RuleSetting[],
): void {
  for (const entry of add) addAttachment(tx, { repositoryKey, ...entry });
  for (const setting of settings) setRuleSetting(tx, setting);
}

function settingRecord(setting: RuleSetting): z.infer<typeof ruleSettingRecordSchema> {
  return {
    owner: setting.owner.kind,
    ownerId: setting.owner.kind === "repository" ? setting.owner.repositoryKey : setting.owner.checkoutPath,
    folder: setting.folder,
    targetKind: setting.targetKind,
    targetId: setting.targetId,
    on: setting.on,
    mode: setting.mode,
    suppressions: setting.suppressions ?? null,
    config: setting.config === undefined || setting.config === null ? null : { ...setting.config },
  };
}

function attachmentsOf(db: RerailDatabase, repository: RepositoryListing, home: string | undefined): z.infer<typeof attachmentRecordSchema>[] {
  const personal = home === undefined ? undefined : loadPersonalCatalog(home);
  const migrated = personal?.migrated === true;
  const rows = db.select({ folder: ruleAttachments.folder, sourceKind: ruleAttachments.sourceKind, sourceId: ruleAttachments.sourceId })
    .from(ruleAttachments).where(eq(ruleAttachments.repositoryKey, repository.repositoryKey))
    .orderBy(ruleAttachments.folder, ruleAttachments.sourceKind, ruleAttachments.sourceId).all()
    .filter(row => !(migrated && row.sourceKind === "library_rule"));
  const seen = new Set(rows.map(row => `${row.folder}\0${row.sourceKind}\0${row.sourceId}`));
  if (personal !== undefined) {
    for (const entry of personal.rules.values()) {
      const folders = resolvePersonalTargetFolders(entry, repository.repositoryKey, repository.aliases);
      if (folders === undefined) continue;
      for (const folder of folders) {
        const key = `${folder}\0library_rule\0${entry.ruleId}`;
        if (seen.has(key)) continue;
        seen.add(key);
        rows.push({ folder, sourceKind: "library_rule", sourceId: entry.ruleId });
      }
    }
  }
  rows.sort((a, b) =>
    compareDeterministicStrings(a.folder, b.folder)
    || compareDeterministicStrings(a.sourceKind, b.sourceKind)
    || compareDeterministicStrings(a.sourceId, b.sourceId),
  );
  return rows;
}

/**
 * A checkout of the repository that is on disk to scan: the target's, else the main checkout, else the most recently
 * seen. Git tells the main checkout from linked worktrees off the thread, so the daemon answers hooks meanwhile.
 */
export async function checkoutOnDisk(target: Target): Promise<string> {
  if (target.checkout !== undefined && existsSync(target.checkout.checkoutPath)) return target.checkout.checkoutPath;
  const present = target.repository.checkouts.filter(checkout => existsSync(checkout.checkoutPath));
  const main = await mainCheckout(present);
  const recent = [...present].sort((left, right) => right.lastSeenAt - left.lastSeenAt)[0];
  const chosen = main ?? recent;
  if (chosen === undefined) throw new ApiError(409, "no-checkout-on-disk", `no checkout of ${target.repository.repositoryKey} is on this machine's disk`);
  return chosen.checkoutPath;
}

/**
 * The first of `present` recorded as a main/primary checkout (including bare-clone primaries), else the first Git
 * reads as a main checkout, asking about one at a time.
 */
async function mainCheckout<C extends { readonly checkoutPath: string; readonly main?: boolean }>(present: readonly C[]): Promise<C | undefined> {
  const recordedMain = present.find(checkout => checkout.main === true);
  if (recordedMain !== undefined) return recordedMain;
  for (const checkout of present) if ((await repositoryIdentityLocationAsync(checkout.checkoutPath)).main) return checkout;
  return undefined;
}

/** Library and engine errors as API errors. */
function libraryWrite<T>(write: () => T): T {
  try {
    return write();
  } catch (error) {
    if (error instanceof ApiError) throw error;
    if (error instanceof PersonalConfigBusyError) throw new ApiError(409, "personal-config-busy", error.message);
    if (error instanceof PersonalConfigError) throw new ApiError(409, "invalid-personal-config", error.message);
    if (error instanceof CodeRuleCompileError || error instanceof ZodError) throw new ApiError(400, "invalid-rule", error.message);
    if (error instanceof EngineUnavailableError) throw new ApiError(503, "kernel-unavailable", error.message);
    throw new ApiError(409, "rule-conflict", (error as Error).message);
  }
}

function ruleSourceExists(stores: RerailApiStores, kind: "pack" | "rerail_rule" | "library_rule", id: string): boolean {
  const ruleCatalog = stores.ruleCatalog();
  if (kind === "pack") return ruleCatalog.packs.has(id);
  if (kind === "rerail_rule") return ruleCatalog.documents.has(id);
  const home = personalHomeOf(stores);
  if (home !== undefined) {
    const personal = loadPersonalCatalog(home);
    if (personal.rules.has(id)) return true;
    if (personal.migrated) return false;
  }
  return getLibraryRule(stores.database(), id) !== undefined;
}

const libraryRuleId = z.object({ id: z.string().min(1) });
const kindFilter = z.object({ kind: z.enum(RULE_KINDS).optional() }).strict();

export const repositoryOperations: readonly Operation[] = [
  defineOperation({
    id: "user_config_get",
    method: "GET",
    path: "/api/user-config",
    experiment: "PERSONAL_RULES",
    summary: internalTesting(experimentalSummary("PERSONAL_RULES", "Read the person's user config from ~/.rerail/config.json: defaultLocation (team or personal) for new rules. Coding agents see only defaultLocation.")),
    output: userConfigSchema,
    handler: (stores, _input, caller) => {
      const home = personalHomeOf(stores);
      if (home === undefined) {
        return {
          defaultLocation: "team" as const,
          ...(caller.kind === "person" ? { error: null } : {}),
        };
      }
      const read = readPersonalConfig(home);
      return {
        defaultLocation: read.ok ? read.config.defaultLocation : "team" as const,
        ...(caller.kind === "person" ? { configPath: personalConfigPath(home), error: read.ok ? null : read.reason } : {}),
      };
    },
  }),
  defineOperation({
    id: "user_config_set",
    method: "PUT",
    path: "/api/user-config",
    experiment: "PERSONAL_RULES",
    summary: internalTesting(experimentalSummary("PERSONAL_RULES", "Update defaultLocation (team or personal) in ~/.rerail/config.json. People only: a coding agent may never change personal config.")),
    body: userConfigSetBodySchema,
    output: userConfigSchema,
    handler: (stores, input, caller) => {
      if (caller.kind === "agent") {
        throw new ApiError(403, "agent-not-permitted", "only a person can change the default rule location, in the dashboard's Settings or ~/.rerail/config.json");
      }
      const home = personalHomeOf(stores);
      if (home === undefined) {
        throw new ApiError(409, "no-personal-home", "cannot save ~/.rerail/config.json without a filesystem Rerail home");
      }
      try {
        updatePersonalConfig(home, current => ({ ...current, defaultLocation: input.defaultLocation }));
      } catch (error) {
        if (error instanceof PersonalConfigBusyError) throw new ApiError(409, "personal-config-busy", error.message);
        if (error instanceof PersonalConfigError) throw new ApiError(409, "invalid-personal-config", error.message);
        throw error;
      }
      return {
        defaultLocation: input.defaultLocation,
        configPath: personalConfigPath(home),
        error: null,
      };
    },
  }),
  defineOperation({
    id: "repositories_list",
    method: "GET",
    path: "/api/repositories",
    summary: "List every repository Rerail knows on this machine: key, name, aliases, whether it is set up and started, and how many checkouts it has. A coding agent sees only the repository it works in.",
    output: z.object({ repositories: z.array(repositorySummarySchema) }),
    handler: (stores, _input, caller) => {
      const own = callerRepositoryKey(stores, caller);
      const listed = listRepositories(stores.database()).filter(repository => caller.kind === "person" || repository.repositoryKey === own);
      const db = stores.database();
      return { repositories: listed.map(repository => repositorySummary(repository, db)) };
    },
  }),
  defineOperation({
    id: "repository_context_get",
    method: "GET",
    path: "/api/repository",
    summary: "Show one repository: key, aliases, set up and started, its clones and their checkouts (own and effective state, containing checkout), and the checkout and folder the target or calling agent is in. Without a target an MCP call uses the calling agent's checkout.",
    query: z.object({ ...targetShape }).strict(),
    output: repositoryContextSchema,
    handler: (stores, input, caller) => {
      const target = resolveTarget(stores, input, caller, false);
      // Every checkout's state from the listing the target was found in: no statement per checkout.
      const stateAt = listedCheckoutStates(target.repository);
      const clones = new Map<string, z.infer<typeof repositoryContextSchema>["clones"][number]["checkouts"]>();
      for (const record of target.repository.checkouts) {
        const { status, parentCheckoutPath } = stateAt(record.checkoutPath);
        clones.set(record.cloneId, [...(clones.get(record.cloneId) ?? []), {
          checkoutPath: record.checkoutPath,
          started: record.started,
          state: stateOf(status),
          startedBy: status.startedBy,
          parentCheckoutPath,
          onDisk: existsSync(record.checkoutPath),
        }]);
      }
      return {
        repository: repositorySummary(target.repository, stores.database()),
        clones: [...clones].map(([cloneId, checkouts]) => ({ cloneId, checkouts })),
        checkout: target.checkout === undefined ? null : {
          checkoutPath: target.checkout.checkoutPath,
          folder: target.folder,
          // As the runtime reads it: the row at its path decides, even one another repository recorded there.
          state: stateOf(effectiveStatus(stores.database(), target.checkout)),
          ...(target.checkout.idRefused === undefined ? {} : { idRefused: idRefusedNotice(target.checkout.idRefused, target.checkout.recordedCloneId) }),
        },
      };
    },
  }),
  defineOperation({
    id: "repository_checkouts_list",
    method: "GET",
    path: "/api/repository/checkouts",
    summary: "List a repository's checkouts on this computer that a person accepted, main checkouts first: each one's path, whether it is a clone's own checkout (main) or a linked worktree, its Git branch (or detached at <short-sha>, null outside Git), its effective state, and the rules in its .rerail/rules that no main checkout holds (onlyHere): a linked worktree's rules, which run there alone until they reach a main checkout. Reads each checkout's .rerail/rules and its branch, so it is for a person picking a checkout, not for polling.",
    query: z.object({ ...targetShape }).strict(),
    output: repositoryCheckoutsSchema,
    handler: async (stores, input, caller) => {
      const target = resolveTarget(stores, input, caller, false);
      const db = stores.database();
      const installed = stores.ruleCatalog();
      const repositoryKey = target.repository.repositoryKey;
      const present = checkoutsOnDisk(db, repositoryKey);
      // What each checkout holds now, its own folder read, so a worktree no session works in is listed as it is.
      for (const checkout of present) recordCheckoutRules(db, installed, { repositoryKey, checkoutPath: checkout.checkoutPath });
      const running = new Set(recordedRepositoryRules(db, repositoryKey).map(rule => rule.ruleId));
      const stateAt = listedCheckoutStates(target.repository);
      return {
        repositoryKey,
        checkouts: await Promise.all(present.map(async ({ checkoutPath, main }) => ({
          checkoutPath,
          main,
          branch: await checkoutBranchName(checkoutPath).catch(() => null),
          state: stateOf(stateAt(checkoutPath).status),
          onlyHere: checkoutRecordedRules(db, checkoutPath).filter(rule => !running.has(rule.ruleId))
            .map(({ ruleId, fileName }) => ({ ruleId, fileName })),
        }))),
      };
    },
  }),
  defineOperation({
    id: "repository_rules_get",
    method: "GET",
    path: "/api/repository/rules",
    summary: "List a repository's rules, each at the folder of the attachment that adds it, with its on/off, mode, whether linters' suppression comments silence it (suppressions), its option values (config), and what decided each (a checkout's or the repository's setting, the pack's starting value, or the rule's default). With a checkout, that checkout's own settings and its containing checkouts' apply. References that can't be resolved are listed as unavailable.",
    query: z.object({ ...targetShape }).strict(),
    output: repositoryRulesSchema,
    handler: async (stores, input, caller) => {
      const target = resolveTarget(stores, input, caller, false);
      const db = stores.database();
      const checkoutOnDiskNow = target.checkout !== undefined && existsSync(target.checkout.checkoutPath);
      if (checkoutOnDiskNow) {
        await retireMergedLibraryRules(db, stores.ruleCatalog(), {
          repositoryKey: target.repository.repositoryKey,
          checkoutPath: target.checkout!.checkoutPath,
        }).catch(() => undefined);
      }
      const catalog = checkoutRuleCatalog(stores, target.checkout, target.repository.repositoryKey);
      const view = listRepositoryRules(db, catalog, target.repository.repositoryKey, target.checkout === undefined ? {} : {
        checkoutPath: target.checkout.checkoutPath,
        parentCheckoutPaths: parentCheckouts(db, target.checkout).map(parent => parent.checkoutPath),
      });
      const dates = ruleDatesOf(db, target.repository.repositoryKey, catalog);
      const stopped = stoppedRules(stores, target.repository.repositoryKey, target.checkout);
      const shadowedIds = new Set(view.shadowedPersonal.map(entry => entry.ruleId));
      const rules = view.rules.map(rule => effectiveRuleRecord(rule, dates, catalog, stopped, shadowedIds));
      const checkoutBranch = checkoutOnDiskNow && rules.some(rule => rule.source.kind === "library_rule")
        ? await checkoutBranchName(target.checkout!.checkoutPath).catch(() => null)
        : null;
      return {
        repositoryKey: target.repository.repositoryKey,
        checkoutPath: target.checkout?.checkoutPath ?? null,
        ...(checkoutBranch !== null ? { checkoutBranch } : {}),
        setUp: target.repository.configuredAt !== null,
        rules,
        unavailable: view.unavailable.map(reference => ({ ...reference })),
        ...(view.shadowedPersonal.length === 0 ? {} : {
          shadowedPersonalRules: view.shadowedPersonal.map(entry => ({
            ruleId: entry.ruleId,
            title: entry.title,
            kind: entry.kind === "rerail" ? "code" as const : entry.kind,
            fileName: entry.fileName,
            folders: [...entry.folders],
            shadowedBy: entry.shadowedBy,
          })),
        }),
      };
    },
  }),
  defineOperation({
    id: "repository_settings_set",
    method: "PUT",
    path: "/api/repository/settings",
    summary: "Turn rules or whole packs on or off, change their mode, or choose whether linters' suppression comments (eslint-disable, noqa, ...) silence them (suppressions: honour or ignore), for the repository or for one checkout (this worktree), optionally in one folder. config sets the option values of one code rule by Rerail over the whole repository (folder \"\"); an unknown option or a value the option does not allow is rejected. null clears a value so the next owner decides; an omitted value is kept. Stored options that are no JSON object (a damaged file or a hand edit) stay as stored until a change names config, and this answer gives them as config null; the rule's configError in repository_rules_get says why. A coding agent may change checkout settings at any time, and the repository's only before it is set up.",
    body: settingsSetBodySchema,
    output: z.object({ settings: z.array(ruleSettingRecordSchema), ...blockNoteShape }),
    handler: async (stores, input, caller) => {
      const target = resolveTarget(stores, input, caller, true);
      const db = stores.database();
      let owner: RuleSetting["owner"];
      if (input.owner === "checkout") {
        if (target.checkout === undefined) throw new ApiError(400, "target-required", "a checkout setting needs a checkout");
        guardAgentCheckout(caller, target.checkout);
        owner = { kind: "checkout", checkoutPath: target.checkout.checkoutPath };
      } else {
        guardAgent(stores, caller, target);
        owner = { kind: "repository", repositoryKey: target.repository.repositoryKey };
      }
      const changes = input.targets.map((change): SettingChange => ({
        folder: target.folder, targetKind: change.kind, targetId: change.id,
        on: input.on, mode: input.mode, suppressions: input.suppressions, config: input.config,
      }));
      refuseExperimentsOff(changes.map(change => settingModeWrite(db, owner, change)));
      const catalog = checkoutRuleCatalog(stores, target.checkout, target.repository.repositoryKey);
      for (const change of changes) checkSetting(stores, catalog, change);
      // Merged over the settings as the database holds them once the write lock is free, and saved in that transaction.
      const settings = await writtenWhenFree(stores, database => {
        const merged = changes.map(change => mergedSetting(database, owner, change));
        for (const setting of writeKeptOptions(database, owner, changes)) setRuleSetting(database, setting);
        return merged;
      });
      return { settings: settings.map(settingRecord), ...blockNote([input.mode]) };
    },
  }),
  defineOperation({
    id: "repository_attachments_set",
    method: "PUT",
    path: "/api/repository/attachments",
    summary: "Add or remove rule packs, By Rerail rules and your library rules in a repository, per folder (whole repository by default), with optional repository settings (on, mode, suppressions, config, as repository_settings_set takes them). The first call that adds anything, or passes configure: true, sets the repository up; it does not start Rerail. A coding agent changes only the repository it works in: it may add rule packs there at any time, with no settings and nothing removed in the same call, and do anything else here only before the repository is set up.",
    body: attachmentsSetBodySchema,
    output: z.object({ repository: repositorySummarySchema, attachments: z.array(attachmentRecordSchema), ...blockNoteShape }),
    handler: (stores, input, caller) => {
      const target = resolveTarget(stores, input, caller, true);
      const add = (input.add ?? []).map(entry => ({ ...entry, folder: folderOf(entry.folder ?? "") }));
      const remove = (input.remove ?? []).map(entry => ({ ...entry, folder: folderOf(entry.folder ?? "") }));
      // A coding agent adds packs to the repository it works in, set up or not, as `rerail packs add` does. Only that
      // one: resolveTarget also lets it reach a checkout nested in its own, which may be another repository's clone or
      // submodule, set up there. Removing, settings and rules stay a person's once it is set up.
      const ownRepository = callerRepositoryKey(stores, caller) === target.repository.repositoryKey;
      const packsOnly = ownRepository && add.length > 0 && add.every(entry => entry.sourceKind === "pack") && remove.length === 0 && (input.settings ?? []).length === 0;
      guardAgent(stores, caller, target, packsOnly);
      const db = stores.database();
      const repositoryKey = target.repository.repositoryKey;
      const home = personalHomeOf(stores);
      const personal = home === undefined ? undefined : loadPersonalCatalog(home);
      if (home !== undefined && personal?.configError !== null && personal?.configError !== undefined
        && [...add, ...remove].some(entry => entry.sourceKind === "library_rule")) {
        throw new ApiError(409, "invalid-personal-config", `${personalConfigPath(home)}: ${personal.configError}`);
      }
      const missing = add.find(entry => !ruleSourceExists(stores, entry.sourceKind, entry.sourceId));
      if (missing !== undefined) throw new ApiError(404, "rule-source-not-found", `${missing.sourceKind} ${missing.sourceId} does not exist`);
      const owner = { kind: "repository" as const, repositoryKey };
      const changes = foldedChanges((input.settings ?? []).map(change => ({ ...change, folder: folderOf(change.folder ?? "") })));
      refuseExperimentsOff(changes.map(change => settingModeWrite(db, owner, change)));
      const catalog = checkoutRuleCatalog(stores, target.checkout, target.repository.repositoryKey);
      for (const change of changes) checkSetting(stores, catalog, change);
      const personalAdd = add.filter(entry => entry.sourceKind === "library_rule" && personal?.rules.has(entry.sourceId) === true);
      const sqliteAdd = add.filter(entry => !(entry.sourceKind === "library_rule" && personal?.rules.has(entry.sourceId) === true));
      const personalRemove = remove.filter(entry => entry.sourceKind === "library_rule" && personal?.rules.has(entry.sourceId) === true);
      const sqliteRemove = remove.filter(entry => !(entry.sourceKind === "library_rule" && personal?.rules.has(entry.sourceId) === true));
      const commitAll = (): void => {
        if (home !== undefined && (personalAdd.length > 0 || personalRemove.length > 0)) {
          const configRead = readPersonalConfig(home);
          if (!configRead.ok) throw new PersonalConfigError(`${personalConfigPath(home)}: ${configRead.reason}`);
        }
        // The attachments and the settings that go with them are one change: nobody sees a pack before its settings.
        db.transaction(tx => {
          const settings = writeKeptOptions(tx, owner, changes);
          if (notSetUp(tx, repositoryKey) && (add.length > 0 || input.configure === true)) {
            recordSetUp(tx, repositoryKey, {
              packs: sqliteAdd.filter(entry => entry.sourceKind === "pack").map(entry => ({ packId: entry.sourceId, folder: entry.folder })),
              rules: sqliteAdd.filter(entry => entry.sourceKind !== "pack"),
              settings,
            });
          } else {
            addWithSettings(tx, repositoryKey, sqliteAdd, settings);
          }
          for (const entry of sqliteRemove) removeAttachment(tx, { repositoryKey, ...entry });
        }, { behavior: "immediate" });
        if (home !== undefined && (personalAdd.length > 0 || personalRemove.length > 0)) {
          for (const entry of personalAdd) attachPersonalRuleInConfig(home, entry.sourceId, repositoryKey, entry.folder);
          for (const entry of personalRemove) detachPersonalRuleInConfig(home, entry.sourceId, repositoryKey, entry.folder, target.repository.aliases);
        }
      };
      libraryWrite(() => (home !== undefined && (personalAdd.length > 0 || personalRemove.length > 0)
        ? withPersonalConfigLockSync(home, commitAll)
        : commitAll()));
      const latestRepo = requireRepository(db, repositoryKey);
      return {
        repository: repositorySummary(latestRepo, db),
        attachments: attachmentsOf(db, latestRepo, home),
        ...blockNote(changes.map(change => change.mode)),
      };
    },
  }),
  defineOperation({
    id: "repository_start",
    method: "POST",
    path: "/api/repository/start",
    summary: "Start Rerail in a checkout and the checkouts inside it (scope checkout), or in every checkout of the repository, clearing their own values (scope repository). A repository that is not set up is started but runs no rules until it is.",
    body: startBodySchema,
    output: startResultSchema,
    handler: (stores, input, caller) => startOrStop(stores, input, caller, true),
  }),
  defineOperation({
    id: "repository_stop",
    method: "POST",
    path: "/api/repository/stop",
    summary: "Stop Rerail in a checkout and the checkouts inside it (scope checkout), or in every checkout of the repository, clearing their own values (scope repository). Rules and history are kept.",
    body: startBodySchema,
    output: startResultSchema,
    handler: (stores, input, caller) => startOrStop(stores, input, caller, false),
  }),
  defineOperation({
    id: "repository_rules_try_again",
    method: "POST",
    path: "/api/repository/rules/try-again",
    summary: "Run again a .rerail rule Rerail turned off in a repository because a run of it passed its deadline or memory (inactive code budget-stop), or every such rule there where ruleId is omitted: each runs at its next check, reading the checkout cold. People only: deciding what a slow rule costs is the person's.",
    body: tryAgainBodySchema,
    output: tryAgainResultSchema,
    handler: (stores, input, caller) => {
      if (caller.kind === "agent") throw new ApiError(403, "agent-not-permitted", "only a person runs again a rule Rerail turned off for its budget, in the dashboard");
      const { repository } = resolveTarget(stores, input, caller, false);
      return { repositoryKey: repository.repositoryKey, cleared: clearBudgetStops(repositoryStops(stores, repository.repositoryKey), input.ruleId) };
    },
  }),
  defineOperation({
    id: "repository_reset",
    method: "POST",
    path: "/api/repository/reset",
    summary: "Clear a repository's execution history across all its checkouts, as `rerail reset` does: sessions recorded under its key, aliases and clone ids, with their events, work links, audits and violations. Ended sessions are removed; running ones keep recording. Rules, settings and other repositories are unchanged. People only.",
    body: resetBodySchema,
    output: resetResultSchema,
    handler: (stores, input, caller) => {
      if (caller.kind === "agent") throw new ApiError(403, "agent-not-permitted", "only a person can clear a repository's history, in the dashboard or the CLI");
      const target = resolveTarget(stores, input, caller, true);
      return {
        repositoryKey: target.repository.repositoryKey,
        ...resetRepositoryHistoryIn(stores.database(), repositoryHistoryIds(target.repository)),
      };
    },
  }),
  defineOperation({
    id: "repository_follow_gitignore_set",
    method: "PUT",
    path: "/api/repository/follow-gitignore",
    summary: "Choose whether a repository's audits leave out files Git ignores (.gitignore, .git/info/exclude, global excludes; tracked files are always audited). On by default. It applies to every checkout of the repository, from the next session started there. A coding agent may turn it on, only before the repository is set up, and never off: letting Rerail read ignored files is the person's choice, in the dashboard's Settings.",
    body: followGitignoreBodySchema,
    output: z.object({ repository: repositorySummarySchema }),
    handler: (stores, input, caller) => {
      if (caller.kind === "agent" && !input.followGitignore) {
        throw new ApiError(403, "agent-not-permitted",
          "only a person can turn Follow .gitignore off, which lets audits and rule tests read files Git ignores; ask them to change it in the dashboard");
      }
      const target = resolveTarget(stores, input, caller, true);
      guardAgent(stores, caller, target);
      const db = stores.database();
      const repositoryKey = target.repository.repositoryKey;
      db.update(repositories).set({ followGitignore: input.followGitignore, updatedAt: Date.now() })
        .where(eq(repositories.repositoryKey, repositoryKey)).run();
      return { repository: repositorySummary(requireRepository(db, repositoryKey), db) };
    },
  }),
  defineOperation({
    id: "repository_link",
    method: "POST",
    path: "/api/repository/aliases",
    summary: "Make another remote address (a rename, an ssh host alias, a mirror) resolve to this repository. People only.",
    body: linkBodySchema,
    output: z.object({ repositoryKey: z.string(), alias: z.string() }),
    handler: (stores, input, caller) => {
      if (caller.kind === "agent") throw new ApiError(403, "agent-not-permitted", "only a person can link repository addresses, in the dashboard or the CLI");
      const target = resolveTarget(stores, input, caller, true);
      try {
        return { repositoryKey: target.repository.repositoryKey, alias: linkAlias(stores.database(), target.repository.repositoryKey, input.address) };
      } catch (error) {
        throw new ApiError(409, "link-conflict", (error as Error).message);
      }
    },
  }),
  defineOperation({
    id: "checkouts_accept",
    method: "POST",
    path: "/api/checkouts/accept",
    summary: "Accept a recorded checkout into the repository it is recorded under, as rerail start there does. A checkout a coding agent's session recorded by its remote alone (or by a clone id no recorded checkout's Git lists it under) into a repository Rerail already knew places no coding agent in that repository until a person accepts it. People only.",
    body: z.object({ checkout: z.string().min(1).describe("The checkout's folder, as Rerail recorded it.") }).strict(),
    output: z.object({ checkoutPath: z.string(), repositoryKey: z.string() }),
    handler: async (stores, input, caller) => {
      if (caller.kind === "agent") throw new ApiError(403, "agent-not-permitted", "only a person accepts a checkout into a repository, with rerail start there or in the dashboard");
      const { checkout, ownRow } = checkoutAt(stores, input.checkout, true);
      // A row its clone id file no longer names stays unplaced, and is left as it is: recording the clone there again is `rerail start`'s.
      if (!ownRow) {
        throw new ApiError(409, "checkout-not-accepted",
          `${checkout.checkoutPath} holds another clone than the one Rerail recorded there (its clone id file was removed or replaced); run rerail start there to record it again`);
      }
      await writtenWhenFree(stores, database => acceptCheckout(database, checkout.checkoutPath));
      return { checkoutPath: checkout.checkoutPath, repositoryKey: checkout.repositoryKey };
    },
  }),
  defineOperation({
    id: "rule_packs_recommend",
    method: "GET",
    path: "/api/rule-packs/recommendations",
    summary: "Recommend installed rule packs for a repository by matching a checkout's files and dependency manifests against each pack, each with the folder to add it in (the whole repository for repository packs). Local; changes nothing. A checkout is rescanned at most once a minute.",
    query: z.object({ ...targetShape }).strict(),
    output: rulePackRecommendationsSchema,
    handler: async (stores, input, caller) => {
      const target = resolveTarget(stores, input, caller, false);
      const checkoutPath = await checkoutOnDisk(target);
      return {
        repositoryKey: target.repository.repositoryKey,
        checkoutPath,
        recommendations: cachedRecommendRulePacks(checkoutPath)
          .map(({ pack, ruleCount, reason, folder }) => ({ packId: pack.id, ruleCount, reason, folder })),
      };
    },
  }),
  defineOperation({
    id: "rule_packs_published",
    method: "GET",
    path: "/api/rule-packs/published",
    summary: "List the rule packs rerail packs recommend offers, installed or not: each pack published on npm that fits this Rerail, at npm's version, or at the installed version where that stands in (npm cannot give the pack, or the one installed is newer). Each comes with its version, rule count, the version installed if any, and why it is suggested for a checkout when it fits (matched locally, as for the recommendations). A person's read asks npm when no list is held or the one held is a day old, and the first waits for it, but not within five minutes of a read that failed; a coding agent's read only returns what is held. Installs nothing: rerail packs add <id>@<version> installs a pack and adds it to the repository of the checkout it runs in, and repository_attachments_set adds it to a repository.",
    query: z.object({ ...targetShape }).strict(),
    output: publishedRulePacksSchema,
    handler: async (stores, input, caller) => {
      const reader = stores.publishedRulePacks();
      if (reader === undefined) throw new ApiError(503, "published-packs-unavailable", "this daemon does not read npm for published rule packs");
      const target = resolveTarget(stores, input, caller, false);
      const checkoutPath = await checkoutOnDisk(target);
      const published = await reader.read(caller.kind === "person");
      const head = { repositoryKey: target.repository.repositoryKey, checkoutPath };
      if ("unread" in published) return { ...head, readAt: null, unread: published.unread, packs: [] };
      const fits = new Map(rulePacksThatFit(recentScan(checkoutPath), published.packs.map(found => found.pack)).map(found => [found.pack.id, found]));
      const loaded = stores.ruleCatalog().packs;
      return {
        ...head,
        readAt: published.readAt,
        packs: published.packs.map(({ pack, packageName, version, ruleCount }) => {
          const fit = fits.get(pack.id);
          const installed = loaded.get(pack.id);
          return {
            id: pack.id, name: pack.name, category: pack.category, covers: pack.covers, publisher: pack.publisher, packageName, version, ruleCount,
            installedVersion: installed?.packageName === packageName ? installed.version : null,
            ...(fit === undefined ? {} : { reason: fit.reason, folder: fit.folder }),
          };
        }),
      };
    },
  }),
  defineOperation({
    id: "rerail_rules_list",
    method: "GET",
    path: "/api/rerail-rules",
    summary: "List the By Rerail rules of the installed rule packs, each with the pack it belongs to (null for rules in no pack).",
    query: kindFilter,
    output: z.object({ rules: z.array(rerailRuleSchema) }),
    handler: (stores, input) => {
      const ruleCatalog = stores.ruleCatalog();
      return {
        rules: [...ruleCatalog.documents.values()]
          .filter(document => input.kind === undefined || ruleKindOf(document) === input.kind)
          .map(document => ({ ...ruleDocumentRecord(document, ruleCatalog.notRun.get(document.rule.id)), packId: ruleCatalog.packOf.get(document.rule.id) ?? null })),
      };
    },
  }),
  defineOperation({
    id: "library_rules_list",
    method: "GET",
    path: "/api/library-rules",
    summary: "List personal rules in ~/.rerail/rules/ (and any unmigrated library rules). A coding agent sees only those that apply to its own repository or to no repository.",
    query: kindFilter,
    output: z.object({
      rules: z.array(libraryRuleRecordSchema),
      quarantined: z.array(quarantinedRuleSchema).describe("Stored rules that fail validation; they never run."),
    }),
    handler: (stores, input, caller) => {
      const readable = libraryRuleReadable(stores, caller);
      const home = personalHomeOf(stores);
      const personal = home === undefined ? undefined : loadPersonalCatalog(home);
      const byId = new Map<string, z.infer<typeof libraryRuleRecordSchema>>();
      if (personal === undefined || !personal.migrated) {
        for (const rule of listLibraryRules(stores.database(), input.kind === undefined ? {} : { kind: input.kind })) {
          if (readable(rule.document.rule.id)) byId.set(rule.document.rule.id, libraryRecord(rule));
        }
      }
      if (personal !== undefined) {
        for (const entry of personal.rules.values()) {
          if (input.kind !== undefined && ruleKindOf(entry.document) !== input.kind) continue;
          if (readable(entry.ruleId)) byId.set(entry.ruleId, personalRuleRecord(entry));
        }
      }
      const rules = [...byId.entries()]
        .sort(([a], [b]) => compareDeterministicStrings(a, b))
        .map(([, record]) => record);
      const quarantined = personal?.migrated === true
        ? []
        : quarantinedLibraryRules(stores.database())
          .filter(entry => (input.kind === undefined || entry.kind === input.kind) && readable(entry.ruleId));
      return { rules, quarantined };
    },
  }),
  defineOperation({
    id: "library_rules_get",
    method: "GET",
    path: "/api/library-rules/{id}",
    summary: "Fetch one personal rule from ~/.rerail/rules/ (or an unmigrated library rule). A coding agent fetches only one that applies to its own repository or to no repository.",
    params: libraryRuleId,
    output: z.object({ rule: libraryRuleRecordSchema }),
    handler: (stores, input, caller) => {
      const home = personalHomeOf(stores);
      const personal = home === undefined ? undefined : loadPersonalCatalog(home);
      const personalEntry = personal?.rules.get(input.id);
      if (personalEntry !== undefined) {
        if (!libraryRuleReadable(stores, caller)(input.id)) throw new ApiError(404, "rule-not-found", `library rule ${input.id} does not exist`);
        return { rule: personalRuleRecord(personalEntry) };
      }
      if (personal?.migrated === true) throw new ApiError(404, "rule-not-found", `library rule ${input.id} does not exist`);
      const rule = getLibraryRule(stores.database(), input.id);
      // Another repository's rule answers as one that does not exist.
      if (rule === undefined || !libraryRuleReadable(stores, caller)(input.id)) throw new ApiError(404, "rule-not-found", `library rule ${input.id} does not exist`);
      return { rule: libraryRecord(rule) };
    },
  }),
  defineOperation({
    id: "library_rules_upsert",
    method: "PUT",
    path: "/api/library-rules/{id}",
    summary: "Update an existing rule kept on this computer, or save an edited copy of a By Rerail rule; a code rule is compiled in the kernel first. Brand-new custom rules belong in .rerail/rules/ and are refused (409 new-rules-in-repo) unless RERAIL_EXPERIMENTAL_PERSONAL_RULES=1 is set, which enables creating and targeting personal rules in ~/.rerail/rules/ and ~/.rerail/config.json (still refusing an existing team rule's id). The rule needs a title (rule.title). With attach: true the rule is also attached to the repository in folder, setting the repository up if it is not yet. Writing the id of a By Rerail rule that is not also a local/personal rule stores an edited copy instead, attached wherever the original is in the target repository, and switches the original off there.",
    params: libraryRuleId,
    body: libraryUpsertBodySchema,
    output: libraryUpsertResultSchema,
    handler: (stores, input, caller) => {
      if (input.rule.id !== input.id) throw new ApiError(400, "rule-id-mismatch", `path id ${input.id} does not match rule.id ${input.rule.id}`);
      if (input.repositories !== undefined && !personalRulesEnabled()) {
        throw new ApiError(404, "experimental-off", experimentOffMessage("PERSONAL_RULES", "start the Rerail daemon with"));
      }
      const db = stores.database();
      const home = personalHomeOf(stores);
      const personal = home === undefined ? undefined : loadPersonalCatalog(home);
      const existingPersonal = personal?.rules.get(input.id);
      const existingSqlite = personal?.migrated === true
        ? undefined
        : db.select({ copiedFrom: libraryRules.copiedFromRuleId }).from(libraryRules).where(eq(libraryRules.ruleId, input.id)).get();
      const existingCopiedFrom = existingPersonal !== undefined
        ? existingPersonal.copiedFromRuleId
        : existingSqlite !== undefined
          ? existingSqlite.copiedFrom
          : undefined;
      const existsAlready = existingPersonal !== undefined || existingSqlite !== undefined;
      const priorMode = existingPersonal !== undefined
        ? existingPersonal.document.rule.mode
        : existingSqlite !== undefined
          ? getLibraryRule(db, input.id)?.document.rule.mode
          : undefined;

      refuseExperimentsOff([{ mode: input.rule.mode, stored: priorMode }], input.kind);
      const untitled = untitledRuleRefusal(input.rule);
      if (untitled !== undefined) throw new ApiError(400, "rule-title-required", untitled);
      const ruleCatalog = stores.ruleCatalog();
      // A personal/library rule a later release bundled the id of wins over the By Rerail rule, so writing it edits it.
      if (!existsAlready && ruleCatalog.documents.has(input.id)) {
        // Copy-on-edit: an agent may add the copy to its own repository, set up or not, as people may.
        const target = resolveTarget(stores, input, caller, true);
        guardAgent(stores, caller, target, true);
        if (home !== undefined) {
          const copied = libraryWrite(() => copyRerailRuleToPersonal(db, home, ruleCatalog, target.repository.repositoryKey, input.id, input.rule, { changedByAgent: caller.kind === "agent" }));
          return {
            rule: personalRuleRecord(copied.entry),
            copiedFromRuleId: input.id,
            attached: { repositoryKey: target.repository.repositoryKey, folders: [...copied.folders] },
            ...blockNote([input.rule.mode]),
          };
        }
        const copied = libraryWrite(() => copyRerailRuleToLibrary(db, ruleCatalog, target.repository.repositoryKey, input.id, input.rule, { changedByAgent: caller.kind === "agent" }));
        return {
          rule: libraryRecord(copied.rule),
          copiedFromRuleId: input.id,
          attached: { repositoryKey: target.repository.repositoryKey, folders: [...copied.folders] },
          ...blockNote([input.rule.mode]),
        };
      }
      if (input.repositories !== undefined && caller.kind === "agent") {
        const own = callerRepositoryKey(stores, caller);
        if (input.repositories.includes("*")) {
          throw new ApiError(403, "agent-not-permitted", "a coding agent cannot scope a personal rule to all repositories");
        }
        for (const repo of input.repositories) {
          const resolved = findRepository(db, repo)?.repositoryKey ?? repo;
          if (own === undefined || resolved !== own) {
            throw new ApiError(403, "agent-not-permitted", "a coding agent can only target its own repository");
          }
        }
      }
      // An agent editing an existing rule changes it in every repository that runs it, so each must be its own, and
      // set-up ones must allow it. Edits to a copy of a By Rerail rule are allowed as making the copy was, so a set-up
      // repository of its own does not refuse them; a rule the agent creates in this call may be added where it likes.
      if (caller.kind === "agent" && existsAlready) guardRepositoriesUsing(stores, caller, input.id, existingCopiedFrom !== null);
      const target = input.attach === true ? resolveTarget(stores, input, caller, true) : undefined;
      if (target !== undefined) guardAgent(stores, caller, target, !existsAlready || existingCopiedFrom !== null);
      if (!existsAlready && !personalRulesEnabled()) {
        throw new ApiError(
          409,
          "new-rules-in-repo",
          "New custom rules live in the repository's .rerail/rules/ folder, not on this computer. Save the rule file to .rerail/rules/ instead (only edits to existing local rules or By Rerail pack rules use library_rules_upsert, unless RERAIL_EXPERIMENTAL_PERSONAL_RULES=1 is set).",
        );
      }
      if (!existsAlready) {
        const collisionTarget = target === undefined
          ? undefined
          : { repositoryKey: target.repository.repositoryKey, ...(target.checkout === undefined ? {} : { checkoutPath: target.checkout.checkoutPath }) };
        if (teamRuleIdConflict(db, ruleCatalog, input.id, collisionTarget)) {
          throw new ApiError(
            409,
            "team-rule-id-taken",
            `Rule ${input.id} is already a team rule in ${WORKTREE_RULES_FOLDER}/. Override it with settings instead of creating a personal rule with the same id.`,
          );
        }
      }
      if (existingPersonal !== undefined && ruleKindOf(existingPersonal.document) !== input.kind) {
        throw new ApiError(409, "rule-conflict", `rule ${input.id} is a ${ruleKindOf(existingPersonal.document)} rule and cannot change kind to ${input.kind}`);
      }
      const document = libraryWrite(() => validateLibraryDocument(input.rule, input.kind));
      const note = blockNote([input.rule.mode]);
      if (home !== undefined) {
        const explicitRepositories = input.repositories !== undefined
          ? input.repositories
          : !existsAlready && target === undefined
            ? []
            : undefined;
        libraryWrite(() => writePersonalRuleFile(home, document, {
          ...(explicitRepositories === undefined ? {} : { repositories: explicitRepositories }),
          ...(input.repositories !== undefined && input.folder !== undefined ? { folders: [folderOf(input.folder)] } : {}),
          ...(input.repositories === undefined && target !== undefined
            ? { attachRepository: { repositoryKey: target.repository.repositoryKey, folder: target.folder } }
            : {}),
          changedByAgent: caller.kind === "agent",
          ...(input.kind === "conversation"
            ? { revision: input.revision ?? (existingPersonal === undefined ? 1 : existingPersonal.revision + 1) }
            : {}),
        }));
        if (target !== undefined) {
          const repositoryKey = target.repository.repositoryKey;
          db.transaction(tx => {
            if (notSetUp(tx, repositoryKey)) recordSetUp(tx, repositoryKey, { packs: [], rules: [] });
          }, { behavior: "immediate" });
        }
        const entry = loadPersonalCatalog(home).rules.get(input.id);
        if (entry === undefined) throw new ApiError(500, "internal", `personal rule ${input.id} was not stored`);
        if (target === undefined) return { rule: personalRuleRecord(entry), copiedFromRuleId: null, attached: null, ...note };
        return { rule: personalRuleRecord(entry), copiedFromRuleId: null, attached: { repositoryKey: target.repository.repositoryKey, folders: [target.folder] }, ...note };
      }
      // In-memory database fallback for unit tests without a filesystem Rerail home.
      libraryWrite(() => db.transaction(tx => {
        writeLibraryRule(tx, ruleCatalog, document, { ...(input.revision === undefined ? {} : { revision: input.revision }), changedByAgent: caller.kind === "agent" });
        if (target === undefined) return;
        const repositoryKey = target.repository.repositoryKey;
        const attachment = { folder: target.folder, sourceKind: "library_rule" as const, sourceId: input.id };
        if (notSetUp(tx, repositoryKey)) recordSetUp(tx, repositoryKey, { packs: [], rules: [attachment] });
        else addAttachment(tx, { repositoryKey, ...attachment });
      }, { behavior: "immediate" }));
      const rule = getLibraryRule(db, input.id);
      if (rule === undefined) throw new ApiError(500, "internal", `library rule ${input.id} was not stored`);
      if (target === undefined) return { rule: libraryRecord(rule), copiedFromRuleId: null, attached: null, ...note };
      return { rule: libraryRecord(rule), copiedFromRuleId: null, attached: { repositoryKey: target.repository.repositoryKey, folders: [target.folder] }, ...note };
    },
  }),
  defineOperation({
    id: "library_rules_remove",
    method: "DELETE",
    path: "/api/library-rules/{id}",
    summary: "Delete a rule kept on this computer (or, when RERAIL_EXPERIMENTAL_PERSONAL_RULES=1 is set, a personal rule from ~/.rerail/rules/ and ~/.rerail/config.json). A coding agent can't delete a rule a set-up repository or all repositories use.",
    params: libraryRuleId,
    output: z.object({ removed: z.literal(1) }),
    handler: (stores, input, caller) => {
      const db = stores.database();
      if (caller.kind === "agent") guardRepositoriesUsing(stores, caller, input.id);
      const home = personalHomeOf(stores);
      if (home !== undefined) {
        const removedPersonal = libraryWrite(() => removePersonalRuleFile(home, input.id));
        const removedSqlite = isPersonalRulesMigrated(home) ? false : removeLibraryRule(db, input.id);
        if (!removedPersonal && !removedSqlite) throw new ApiError(404, "rule-not-found", `library rule ${input.id} does not exist`);
        return { removed: 1 as const };
      }
      if (!removeLibraryRule(db, input.id)) throw new ApiError(404, "rule-not-found", `library rule ${input.id} does not exist`);
      return { removed: 1 as const };
    },
  }),
  defineOperation({
    id: "library_rule_move",
    method: "POST",
    path: "/api/library-rules/{id}/move",
    summary: "Write a movable rule kept on this computer into the target repository's .rerail/rules/ directory without removing its local fallback copy or running Git writes. Refuses edited copies of By Rerail rules, quarantined rules, git-ignored paths and conflicting helper files. People only.",
    params: libraryRuleId,
    body: libraryRuleMoveBodySchema,
    output: libraryRuleMoveResultSchema,
    handler: async (stores, input, caller) => {
      if (caller.kind === "agent") {
        throw new ApiError(403, "agent-not-permitted", "only a person moves a library rule into .rerail/rules/, in the dashboard or with rerail rules move");
      }
      const target = resolveTarget(stores, input, caller, true);
      const checkoutPath = await checkoutOnDisk(target);
      let result;
      try {
        result = await migrateLibraryRulesToCheckout(stores.database(), stores.ruleCatalog(), {
          repositoryKey: target.repository.repositoryKey,
          checkoutPath,
          ruleIds: [input.id],
        });
      } catch (error) {
        if (error instanceof ApiError) throw error;
        throw new ApiError(409, "migration-failed", error instanceof Error ? error.message : String(error));
      }
      const written = result.written[0];
      if (written !== undefined) {
        return {
          ruleId: written.ruleId,
          checkoutPath: result.checkoutPath,
          branch: result.branch,
          filePath: written.path,
          relativePath: written.relativePath,
          alreadyInRepo: false,
          warnings: [...written.warnings],
        };
      }
      const existing = result.alreadyInRepo[0];
      if (existing !== undefined) {
        const relativePath = existing.relativePath ?? `${WORKTREE_RULES_FOLDER}/`;
        const filePath = existing.relativePath !== undefined
          ? join(result.checkoutPath, ...existing.relativePath.split("/"))
          : worktreeRulesDirectory(result.checkoutPath);
        return {
          ruleId: existing.ruleId,
          checkoutPath: result.checkoutPath,
          branch: result.branch,
          filePath,
          relativePath,
          alreadyInRepo: true,
          warnings: [],
        };
      }
      const skipped = result.skipped[0];
      if (skipped !== undefined) {
        const reason: string = skipped.reason;
        const code = reason === "copied-from-rerail"
          ? "copied-from-rerail"
          : reason === "turned-off"
            ? "rule-turned-off"
            : "rule-quarantined";
        throw new ApiError(409, code, skipped.detail);
      }
      const failed = result.failed[0];
      if (failed !== undefined) {
        if (failed.reason.endsWith("does not exist.")) throw new ApiError(404, "rule-not-found", failed.reason);
        throw new ApiError(409, "migration-failed", failed.reason);
      }
      throw new ApiError(409, "migration-failed", `Could not migrate library rule "${input.id}".`);
    },
  }),
  defineOperation({
    id: "library_rule_remove_local",
    method: "POST",
    path: "/api/library-rules/{id}/remove-local",
    summary: "Remove the local fallback copy of a migrated rule once it exists in .rerail/rules/ on the repository's default branch (or in the checkout when force is true), preserving repository and checkout rule settings. People only.",
    params: libraryRuleId,
    body: libraryRuleRemoveLocalBodySchema,
    output: libraryRuleRemoveLocalResultSchema,
    handler: async (stores, input, caller) => {
      if (caller.kind === "agent") {
        throw new ApiError(403, "agent-not-permitted", "only a person removes a migrated rule's local copy, in the dashboard or with rerail rules move --remove-local");
      }
      const target = resolveTarget(stores, input, caller, true);
      const checkoutPath = await checkoutOnDisk(target);
      const db = stores.database();
      let result;
      try {
        result = await cleanMigratedLibraryRules(db, stores.ruleCatalog(), {
          repositoryKey: target.repository.repositoryKey,
          checkoutPath,
          ruleIds: [input.id],
          ...(input.force === undefined ? {} : { force: input.force }),
        });
      } catch (error) {
        if (error instanceof ApiError) throw error;
        throw new ApiError(409, "clean-failed", error instanceof Error ? error.message : String(error));
      }
      const cleaned = result.cleaned[0];
      if (cleaned !== undefined) {
        return {
          ruleId: cleaned.ruleId,
          cleaned: true,
          detachedOnly: !cleaned.removedFromLibrary,
        };
      }
      const waiting = result.waitingForMerge[0];
      if (waiting !== undefined) {
        const diverged = "diverged" in waiting && waiting.diverged === true;
        return {
          ruleId: waiting.ruleId,
          cleaned: false,
          waitingForMerge: {
            defaultBranch: waiting.defaultBranch ?? null,
            reason: waiting.detail,
            ...(diverged ? { diverged: true } : {}),
          },
        };
      }
      if (result.notInRepo.includes(input.id)) {
        throw new ApiError(409, "not-in-repo", `Rule "${input.id}" is not in ${WORKTREE_RULES_FOLDER}/ in this checkout yet. Move it to the repo before removing the local copy.`);
      }
      const home = personalHomeOf(stores);
      const personalCopied = home === undefined ? null : loadPersonalCatalog(home).rules.get(input.id)?.copiedFromRuleId ?? null;
      if (personalCopied !== null) {
        throw new ApiError(409, "copied-from-rerail",
          `Rule "${input.id}" is an edited copy of By Rerail rule "${personalCopied}" and cannot be cleaned as a migrated rule.`);
      }
      const existing = db.select({ copiedFrom: libraryRules.copiedFromRuleId }).from(libraryRules).where(eq(libraryRules.ruleId, input.id)).get();
      if (existing !== undefined && existing.copiedFrom !== null) {
        throw new ApiError(409, "copied-from-rerail",
          `Rule "${input.id}" is an edited copy of By Rerail rule "${existing.copiedFrom}" and cannot be cleaned as a migrated rule.`);
      }
      throw new ApiError(404, "rule-not-found", `No local fallback copy of rule "${input.id}" is attached to ${target.repository.displayName}.`);
    },
  }),
];

/**
 * Refuse an agent's change to a personal/library rule that applies to all repositories, another repository, or a
 * set-up one unless `allowed` says why it may.
 */
function guardRepositoriesUsing(stores: RerailApiStores, caller: ApiCaller, ruleId: string, allowed = false): void {
  const db = stores.database();
  const home = personalHomeOf(stores);
  const personal = home === undefined ? undefined : loadPersonalCatalog(home);
  const personalEntry = personal?.rules.get(ruleId);
  if (personalEntry !== undefined) {
    if (personalEntry.repositories.includes("*")) {
      throw new ApiError(403, "agent-not-permitted", "a coding agent cannot edit or delete a personal rule that applies to all repositories");
    }
    const own = callerRepositoryKey(stores, caller);
    for (const repo of personalEntry.repositories) {
      const found = findRepository(db, repo);
      if (found !== undefined) {
        guardAgent(stores, caller, { repository: found, checkout: undefined, recorded: false, folder: "" }, allowed);
      } else if (own === undefined || repo !== own) {
        throw new ApiError(403, "agent-not-permitted", "a coding agent cannot edit or delete a personal rule targeted to another repository");
      }
    }
  }
  if (personal?.migrated === true) return;
  const users = db.selectDistinct({ key: ruleAttachments.repositoryKey }).from(ruleAttachments)
    .where(and(eq(ruleAttachments.sourceKind, "library_rule"), eq(ruleAttachments.sourceId, ruleId))).all();
  for (const { key } of users) guardAgent(stores, caller, { repository: requireRepository(db, key), checkout: undefined, recorded: false, folder: "" }, allowed);
}

/**
 * Whether `caller` may read a personal/library rule, by its id: a person reads every one; a coding agent only one
 * that applies to its own repository (including `"*"`) or to no repository.
 */
function libraryRuleReadable(stores: RerailApiStores, caller: ApiCaller): (ruleId: string) => boolean {
  if (caller.kind === "person") return () => true;
  const own = callerRepositoryKey(stores, caller);
  const ownRepo = own === undefined ? undefined : findRepository(stores.database(), own);
  const ownAliases = ownRepo?.aliases ?? [];
  const home = personalHomeOf(stores);
  const personal = home === undefined ? undefined : loadPersonalCatalog(home);
  const users = new Map<string, Set<string>>();
  if (personal?.migrated !== true) {
    const rows = stores.database().selectDistinct({ id: ruleAttachments.sourceId, key: ruleAttachments.repositoryKey }).from(ruleAttachments)
      .where(eq(ruleAttachments.sourceKind, "library_rule")).all();
    for (const { id, key } of rows) users.set(id, (users.get(id) ?? new Set<string>()).add(key));
  }
  return ruleId => {
    const entry = personal?.rules.get(ruleId);
    if (entry !== undefined) {
      if (entry.repositories.length === 0) return true;
      if (entry.repositories.includes("*")) return true;
      return own !== undefined && personalTargetMatchesRepository(entry, own, ownAliases);
    }
    const keys = users.get(ruleId);
    return keys === undefined || (own !== undefined && keys.has(own));
  };
}

/**
 * The rules `rules_activity` reports: those present in the repository, or without one every By Rerail rule and
 * every rule created by you. An unknown repository has none. `notRun` says why this Rerail no longer runs an installed
 * pack's rule, as `RuleCatalog.notRun` does.
 */
export function activityRules(
  stores: RerailApiStores,
  key: string | undefined,
  checkoutPath?: string,
): { id: string; kind: RuleDocument["kind"]; rule: unknown; notRun: string | null }[] {
  const db = stores.database();
  const ruleCatalog = stores.ruleCatalog();
  if (key === undefined) {
    const home = personalHomeOf(stores);
    const personal = home === undefined ? undefined : loadPersonalCatalog(home);
    const customById = new Map<string, { id: string; kind: RuleDocument["kind"]; rule: unknown; notRun: string | null }>();
    if (personal === undefined || !personal.migrated) {
      for (const rule of listLibraryRules(db)) {
        customById.set(rule.document.rule.id, { id: rule.document.rule.id, kind: rule.document.kind, rule: rule.document.rule as unknown, notRun: null });
      }
    }
    if (personal !== undefined) {
      for (const entry of personal.rules.values()) {
        customById.set(entry.ruleId, { id: entry.ruleId, kind: entry.document.kind, rule: entry.document.rule as unknown, notRun: null });
      }
    }
    return [
      ...[...ruleCatalog.documents.values()].map(document => ({
        id: document.rule.id, kind: document.kind, rule: document.rule as unknown, notRun: ruleCatalog.notRun.get(document.rule.id) ?? null,
      })),
      ...customById.values(),
    ];
  }
  const repository = findRepository(db, key);
  if (repository === undefined) return [];
  let checkout: CheckoutContext | undefined;
  if (checkoutPath !== undefined) {
    try {
      const found = checkoutAt(stores, checkoutPath, false).checkout;
      if (found.repositoryKey === repository.repositoryKey) checkout = found;
    } catch {
      checkout = undefined;
    }
  }
  const catalog = checkoutRuleCatalog(stores, checkout, repository.repositoryKey);
  const view = listRepositoryRules(db, catalog, repository.repositoryKey, checkout === undefined ? {} : {
    checkoutPath: checkout.checkoutPath,
    parentCheckoutPaths: parentCheckouts(db, checkout).map(parent => parent.checkoutPath),
  });
  const present = new Map(view.rules
    .map(rule => [rule.document.rule.id, { kind: rule.document.kind, rule: rule.document.rule as unknown, notRun: rule.notRun }] as const));
  return [...present].map(([id, entry]) => ({ id, ...entry }));
}

function startOrStop(
  stores: RerailApiStores,
  input: z.infer<typeof startBodySchema>,
  caller: ApiCaller,
  started: boolean,
): z.infer<typeof startResultSchema> {
  if (caller.kind === "agent" && input.scope === "repository") {
    throw new ApiError(403, "agent-not-permitted", "a coding agent starts and stops Rerail only in its own checkout; the whole repository is the dashboard's or the CLI's");
  }
  const target = resolveTarget(stores, input, caller, true);
  const db = stores.database();
  if (input.scope === "repository") setRepositoryStarted(db, target.repository.repositoryKey, started);
  else if (target.checkout === undefined) throw new ApiError(400, "target-required", "scope checkout needs a checkout");
  else {
    guardAgentCheckout(caller, target.checkout);
    setCheckoutStarted(db, target.checkout, started);
  }
  return {
    repository: repositorySummary(requireRepository(db, target.repository.repositoryKey), db),
    checkout: target.checkout === undefined ? null : {
      checkoutPath: target.checkout.checkoutPath,
      state: stateOf(effectiveStatus(db, target.checkout)),
    },
  };
}
