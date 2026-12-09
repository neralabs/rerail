/**
 * CLI workflows for migrating machine-local library rules (`library_rules`) into repository-owned `.rerail/rules/`
 * files: `rerail rules migrate`, the upgrade-time refresh prompt (`migrateLibraryRulesOnRefresh`), and the concise
 * `rerail status` summary (`libraryRuleMigrationStatusLines`).
 */
import { existsSync, readFileSync } from "node:fs";
import { stat } from "node:fs/promises";
import { homedir } from "node:os";
import { basename, join, resolve } from "node:path";
import { createInterface, type Interface as ReadlineInterface } from "node:readline";
import { and, eq, inArray } from "drizzle-orm";
import { agentRunsText, agentSession } from "../../engine/agent-session.js";
import {
  cleanMigratedLibraryRules,
  findMovableLibraryRules,
  migrateLibraryRulesToCheckout,
  type MigrationCheckout,
  type MigrationCleanResult,
  type MigrationWriteResult,
  type RepositoryMigrationPlan,
  type SkippedMigrationRule,
} from "../../engine/catalog/migration/rule-migration.js";
import { repositoryIdentityLocationAsync } from "../../engine/catalog/repository-identity.js";
import { folderContains, type RepositoryKey, type RuleCatalog } from "../../engine/catalog/repository-model.js";
import { lookupCheckoutAt } from "../../engine/catalog/repository-registry.js";
import { loadRuleCatalog } from "../../engine/catalog/rule-catalog.js";
import { readSettings, type ReadSetting } from "../../engine/catalog/rule-configuration.js";
import { readLibraryRow, storedLibraryRows } from "../../engine/catalog/rule-library.js";
import { stderrRowLog } from "../../engine/catalog/rule-quarantine.js";
import { WORKTREE_PACK_ID, WORKTREE_RULES_FOLDER, worktreeRuleCatalog } from "../../engine/catalog/worktree-pack.js";
import { replaceFileSync } from "../../engine/file-replace.js";
import { compareDeterministicStrings } from "../../engine/stable-json.js";
import {
  defaultRerailDatabasePath,
  openRerailDatabase,
  RERAIL_DATABASE_FILE,
  type RerailDatabase,
} from "../../engine/storage/database.js";
import { defaultRerailHome } from "../../engine/storage/rerail-home.js";
import { libraryRules, repositories, ruleAttachments, ruleSettings } from "../../engine/storage/schema.js";

/** Environment variable that suppresses the interactive migration prompt during `rerail update` / `install --refresh`. */
export const NO_MIGRATE_PROMPT_ENV = "RERAIL_NO_MIGRATE_PROMPT";

/**
 * Marker file in the Rerail home recording repositories the user explicitly skipped during `rerail update` /
 * `install --refresh` so subsequent updates do not re-prompt for rules they chose to keep local.
 */
export const RULE_MIGRATION_PROMPTED_FILE = "rule-migration-prompted.json";

/** Maximum number of rule IDs printed inline before truncating with `(+N more)`. */
const MAX_INLINE_RULES = 5;

/** Maximum retries for invalid interactive menu or custom checkout path entries. */
const MAX_PROMPT_ATTEMPTS = 2;

/** Injectable terminal IO for `rerail rules migrate` and `migrateLibraryRulesOnRefresh`. */
export interface RuleMigrationIo {
  readonly interactive: boolean;
  say(text: string): void;
  warn?(text: string): void;
  ask?(prompt: string): Promise<string | undefined>;
  close?(): void;
}

/** Options for {@link migrateLibraryRulesOnRefresh}. */
export interface MigrateOnRefreshOptions {
  readonly io?: RuleMigrationIo;
  readonly env?: NodeJS.ProcessEnv;
}

interface ParsedMigrateArgs {
  readonly repo?: string;
  readonly ruleIds: readonly string[];
  readonly clean: boolean;
  readonly force: boolean;
  readonly all: boolean;
  readonly noPrompt: boolean;
}

function plural(count: number, singular: string, pluralForm = `${singular}s`): string {
  return `${count} ${count === 1 ? singular : pluralForm}`;
}

function formatRuleList(ruleIds: readonly string[], limit = MAX_INLINE_RULES): string {
  if (ruleIds.length <= limit) return ruleIds.join(", ");
  return `${ruleIds.slice(0, limit).join(", ")} (+${ruleIds.length - limit} more)`;
}

function errorMessage(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

function formatCheckoutMeta(checkout: MigrationCheckout): string {
  const parts: string[] = [];
  if (checkout.main) parts.push("main checkout");
  if (checkout.branch !== null) parts.push(`branch ${checkout.branch}`);
  if (checkout.inProgressGitOp !== null) parts.push(`${checkout.inProgressGitOp} in progress`);
  if (checkout.dirty) parts.push("uncommitted changes");
  return parts.length === 0 ? "checkout" : parts.join(", ");
}

function isRecommendedCheckoutSafe(checkout: MigrationCheckout | undefined): checkout is MigrationCheckout {
  return checkout !== undefined && !checkout.dirty && checkout.inProgressGitOp === null;
}

function readSkippedRefreshRepositories(home: string): Set<string> {
  const path = join(home, RULE_MIGRATION_PROMPTED_FILE);
  try {
    const raw: unknown = JSON.parse(readFileSync(path, "utf8"));
    if (typeof raw !== "object" || raw === null || !("skippedRepositories" in raw)) return new Set();
    const list = (raw as { skippedRepositories?: unknown }).skippedRepositories;
    if (!Array.isArray(list)) return new Set();
    return new Set(list.filter((item): item is string => typeof item === "string"));
  } catch {
    return new Set();
  }
}

function recordSkippedRefreshRepositories(home: string, newlySkipped: readonly string[]): void {
  if (newlySkipped.length === 0) return;
  const merged = readSkippedRefreshRepositories(home);
  for (const key of newlySkipped) merged.add(key);
  const path = join(home, RULE_MIGRATION_PROMPTED_FILE);
  try {
    replaceFileSync(
      path,
      `${JSON.stringify({ skippedRepositories: [...merged].sort(compareDeterministicStrings), updatedAt: Date.now() }, null, 2)}\n`,
      { mode: 0o600 },
    );
  } catch {
    // Home is not writable: the prompt may appear again on a future update, which is harmless.
  }
}

function formatPathArg(path: string): string {
  return /\s/u.test(path) ? JSON.stringify(path) : path;
}

function expandTilde(input: string): string {
  if (input === "~") return homedir();
  if (input.startsWith("~/") || input.startsWith("~\\")) return join(homedir(), input.slice(2));
  return input;
}

function parseMigrateArguments(args: readonly string[], usage: () => string): ParsedMigrateArgs {
  let repo: string | undefined;
  const ruleIds: string[] = [];
  let clean = false;
  let force = false;
  let all = false;
  let noPrompt = false;

  for (let index = 0; index < args.length; index += 1) {
    const arg = args[index] ?? "";
    if (arg === "--clean") {
      clean = true;
    } else if (arg === "--force") {
      force = true;
    } else if (arg === "--all") {
      all = true;
    } else if (arg === "--no-prompt") {
      noPrompt = true;
    } else if (arg === "--repo" || arg === "--rule") {
      const value = args[index + 1];
      if (value === undefined || value.startsWith("--")) {
        throw new Error(`${arg} requires a value`);
      }
      if (arg === "--repo") repo = value;
      else ruleIds.push(value);
      index += 1;
    } else {
      throw new Error(`Unknown rules migrate option: ${arg}\n\n${usage()}`);
    }
  }

  if (force && !clean) throw new Error("rules migrate --force goes with --clean");
  if (repo !== undefined && all) throw new Error("rules migrate takes --repo or --all, not both");
  return { ...(repo === undefined ? {} : { repo }), ruleIds, clean, force, all, noPrompt };
}

/**
 * Default process-backed IO. Readline is created lazily on the first `ask()` call so non-interactive paths never
 * attach listeners to `process.stdin`.
 */
function createDefaultIo(interactive: boolean): RuleMigrationIo {
  let rl: ReadlineInterface | undefined;
  let closed = false;
  let pendingResolve: ((answer: string | undefined) => void) | undefined;

  const ensureReadline = (): ReadlineInterface | undefined => {
    if (closed) return undefined;
    if (rl !== undefined) return rl;
    rl = createInterface({ input: process.stdin, output: process.stdout });
    rl.on("SIGINT", () => {
      closed = true;
      const resolvePending = pendingResolve;
      pendingResolve = undefined;
      rl?.close();
      process.stdout.write("\n");
      resolvePending?.(undefined);
    });
    rl.on("close", () => {
      closed = true;
      const resolvePending = pendingResolve;
      pendingResolve = undefined;
      resolvePending?.(undefined);
    });
    return rl;
  };

  return {
    interactive,
    say: text => {
      process.stdout.write(`${text}\n`);
    },
    warn: text => {
      process.stderr.write(`${text}\n`);
    },
    ...(interactive
      ? {
          ask: (prompt: string): Promise<string | undefined> => {
            const iface = ensureReadline();
            if (iface === undefined) return Promise.resolve(undefined);
            return new Promise<string | undefined>(resolveAnswer => {
              pendingResolve = resolveAnswer;
              iface.question(prompt, answer => {
                if (pendingResolve === resolveAnswer) {
                  pendingResolve = undefined;
                  resolveAnswer(answer);
                }
              });
            });
          },
        }
      : {}),
    close: () => {
      closed = true;
      rl?.close();
      rl = undefined;
    },
  };
}

function isEffectiveInteractive(
  io: RuleMigrationIo,
  env: NodeJS.ProcessEnv,
  noPrompt: boolean,
  checkSuppressEnv = false,
): boolean {
  if (!io.interactive || io.ask === undefined || noPrompt) return false;
  if (agentSession(env) !== undefined) return false;
  if (checkSuppressEnv && env[NO_MIGRATE_PROMPT_ENV] === "1") return false;
  return true;
}

function repositoryDisplayName(db: RerailDatabase, repositoryKey: RepositoryKey, fallbackPath?: string): string {
  const row = db
    .select({ displayName: repositories.displayName })
    .from(repositories)
    .where(eq(repositories.repositoryKey, repositoryKey))
    .get();
  return row?.displayName ?? (fallbackPath === undefined ? repositoryKey : basename(fallbackPath));
}

function printSkippedRules(skipped: readonly SkippedMigrationRule[], io: RuleMigrationIo): void {
  if (skipped.length === 0) return;
  io.say(`Skipped (${skipped.length}):`);
  for (const item of skipped) {
    io.say(`  ${item.ruleId} [${item.reason}]: ${item.detail}`);
  }
}

function printWriteResult(result: MigrationWriteResult, displayName: string, io: RuleMigrationIo): void {
  const { written, alreadyInRepo, skipped, failed } = result;
  if (written.length === 0 && alreadyInRepo.length === 0 && skipped.length === 0 && failed.length === 0) {
    io.say(`No custom rules on this computer are attached to ${displayName}.`);
    return;
  }

  if (written.length > 0) {
    io.say(`Wrote ${plural(written.length, "custom rule")} to ${result.checkoutPath}:`);
    for (const item of written) {
      io.say(`  ${item.relativePath} (${item.ruleId})`);
      for (const helperPath of item.helperPaths) {
        io.say(`    helper: ${helperPath}`);
      }
      for (const warning of item.warnings) {
        io.say(`    warning: ${warning}`);
      }
    }
  }

  if (alreadyInRepo.length > 0) {
    io.say(`Already in ${WORKTREE_RULES_FOLDER}/ (${alreadyInRepo.length}):`);
    for (const item of alreadyInRepo) {
      io.say(`  ${item.ruleId}${item.relativePath === undefined ? "" : ` (${item.relativePath})`}`);
    }
  }

  printSkippedRules(skipped, io);

  if (failed.length > 0) {
    io.say(`Failed (${failed.length}):`);
    for (const item of failed) {
      io.say(`  ${item.ruleId}: ${item.reason}`);
    }
  }

  if (written.length > 0) {
    io.say(`Commit and push the new files in ${WORKTREE_RULES_FOLDER}/ so teammates and every checkout share them.`);
    io.say("Once merged to your default branch, run `rerail rules migrate --clean` to remove the local fallback copies.");
  } else if (alreadyInRepo.length > 0) {
    io.say("Once merged to your default branch, run `rerail rules migrate --clean` to remove the local fallback copies.");
  }
}

function printCleanResult(result: MigrationCleanResult, displayName: string, io: RuleMigrationIo): void {
  const { cleaned, waitingForMerge, notInRepo } = result;
  if (cleaned.length === 0 && waitingForMerge.length === 0 && notInRepo.length === 0) {
    io.say(`No migrated custom rules to clean up for ${displayName}.`);
    return;
  }

  if (cleaned.length > 0) {
    io.say(`Cleaned up ${plural(cleaned.length, "local library rule")} for ${displayName}:`);
    for (const item of cleaned) {
      const detail = item.removedFromLibrary
        ? "removed from local library"
        : "detached from this repository; still attached elsewhere";
      io.say(`  ${item.ruleId} (${detail})`);
    }
  }

  if (waitingForMerge.length > 0) {
    io.say(`Waiting for merge (${waitingForMerge.length}):`);
    for (const item of waitingForMerge) {
      io.say(`  ${item.ruleId}: ${item.detail}`);
    }
  }

  if (notInRepo.length > 0) {
    io.say(`Not yet in ${WORKTREE_RULES_FOLDER}/ (${notInRepo.length}):`);
    for (const ruleId of notInRepo) {
      io.say(`  ${ruleId} (run \`rerail rules migrate\` first)`);
    }
  }
}

async function validateCustomCheckout(
  db: RerailDatabase,
  plan: RepositoryMigrationPlan,
  rawPath: string,
): Promise<{ readonly ok: true; readonly checkoutPath: string } | { readonly ok: false; readonly reason: string }> {
  const candidate = resolve(expandTilde(rawPath.trim()));
  try {
    const info = await stat(candidate);
    if (!info.isDirectory()) return { ok: false, reason: `"${candidate}" is not a directory.` };
  } catch {
    return { ok: false, reason: `Directory does not exist: "${candidate}".` };
  }

  const location = await repositoryIdentityLocationAsync(candidate);
  const found = lookupCheckoutAt(db, location);
  if (found === undefined || found.repositoryKey !== plan.repositoryKey) {
    return { ok: false, reason: `"${candidate}" is not a checkout of ${plan.displayName}.` };
  }
  return { ok: true, checkoutPath: found.checkoutPath };
}

type PromptDecision =
  | { readonly action: "migrate"; readonly checkoutPath: string }
  | { readonly action: "skip" }
  | { readonly action: "eof" };

async function promptForCustomCheckoutPath(
  db: RerailDatabase,
  plan: RepositoryMigrationPlan,
  io: RuleMigrationIo,
): Promise<PromptDecision> {
  for (let attempt = 0; attempt < MAX_PROMPT_ATTEMPTS; attempt += 1) {
    const answer = await io.ask!(`Checkout path for ${plan.displayName} (leave blank to skip): `);
    if (answer === undefined) return { action: "eof" };
    const trimmed = answer.trim();
    if (trimmed === "") return { action: "skip" };
    const checked = await validateCustomCheckout(db, plan, trimmed);
    if (checked.ok) return { action: "migrate", checkoutPath: checked.checkoutPath };
    io.say(checked.reason);
  }
  io.say(`Skipping ${plan.displayName} for now.`);
  return { action: "skip" };
}

async function promptPlanChoice(
  db: RerailDatabase,
  plan: RepositoryMigrationPlan,
  pendingRuleIds: readonly string[],
  io: RuleMigrationIo,
): Promise<PromptDecision> {
  io.say("");
  io.say(`${plan.displayName}: ${plural(pendingRuleIds.length, "custom rule")} on this computer not yet in ${WORKTREE_RULES_FOLDER}/`);
  io.say(`  Rules: ${formatRuleList(pendingRuleIds)}`);

  const recommended = plan.recommendedCheckout;
  const recommendedSafe = isRecommendedCheckoutSafe(recommended);
  if (recommended !== undefined) {
    const defaultTag = recommendedSafe ? " [default]" : "";
    io.say(`  1. Write to ${recommended.checkoutPath} (${formatCheckoutMeta(recommended)})${defaultTag}`);
    io.say("  2. Enter another checkout path");
    io.say("  3. Skip for now");
  } else {
    io.say("  1. Enter another checkout path");
    io.say("  2. Skip for now");
  }

  for (let attempt = 0; attempt < MAX_PROMPT_ATTEMPTS; attempt += 1) {
    const prompt = recommended === undefined
      ? "Choose [1/2] (Enter to skip): "
      : recommendedSafe
        ? "Choose [1/2/3] (Enter for 1): "
        : "Choose [1/2/3] (Enter to skip): ";
    const raw = await io.ask!(prompt);
    if (raw === undefined) return { action: "eof" };
    const choice = raw.trim().toLowerCase();

    if (recommended !== undefined) {
      if (choice === "1" || (choice === "" && recommendedSafe)) {
        return { action: "migrate", checkoutPath: recommended.checkoutPath };
      }
      if (choice === "2") return await promptForCustomCheckoutPath(db, plan, io);
      if ((choice === "" && !recommendedSafe) || choice === "3" || choice === "s" || choice === "skip") {
        return { action: "skip" };
      }
      io.say("Please enter 1, 2, or 3.");
    } else {
      if (choice === "1") return await promptForCustomCheckoutPath(db, plan, io);
      if (choice === "" || choice === "2" || choice === "s" || choice === "skip") return { action: "skip" };
      io.say("Please enter 1 or 2.");
    }
  }
  return { action: "skip" };
}

function pendingRulesOf(plan: RepositoryMigrationPlan, ruleIds: readonly string[]): readonly string[] {
  const filter = ruleIds.length > 0 ? new Set(ruleIds) : undefined;
  return plan.movable
    .filter(rule => !rule.alreadyInRecommendedCheckout && (filter === undefined || filter.has(rule.ruleId)))
    .map(rule => rule.ruleId);
}

/** Run the interactive per-repo prompt loop over repositories with pending movable rules. */
async function promptMigratePlans(
  db: RerailDatabase,
  installedCatalog: RuleCatalog,
  plans: readonly RepositoryMigrationPlan[],
  io: RuleMigrationIo,
  ruleIds: readonly string[],
): Promise<{ readonly failedCount: number; readonly skippedRepositories: readonly RepositoryKey[] }> {
  let failedCount = 0;
  const skippedRepositories: RepositoryKey[] = [];
  for (const plan of plans) {
    const pendingRuleIds = pendingRulesOf(plan, ruleIds);
    if (pendingRuleIds.length === 0) continue;

    const decision = await promptPlanChoice(db, plan, pendingRuleIds, io);
    if (decision.action === "eof") {
      io.say("Migration paused; run `rerail rules migrate` anytime to continue.");
      break;
    }
    if (decision.action === "skip") {
      io.say(`Skipped ${plan.displayName}.`);
      skippedRepositories.push(plan.repositoryKey);
      continue;
    }

    try {
      const result = await migrateLibraryRulesToCheckout(db, installedCatalog, {
        repositoryKey: plan.repositoryKey,
        checkoutPath: decision.checkoutPath,
        ...(ruleIds.length > 0 ? { ruleIds } : {}),
      });
      printWriteResult(result, plan.displayName, io);
      failedCount += result.failed.length;
    } catch (error) {
      (io.warn ?? io.say)(`Could not migrate ${plan.displayName}: ${errorMessage(error)}`);
      failedCount += 1;
    }
  }
  return { failedCount, skippedRepositories };
}

function printNonInteractiveSummary(
  plans: readonly RepositoryMigrationPlan[],
  ruleIds: readonly string[],
  io: RuleMigrationIo,
): void {
  const entries = plans
    .map(plan => ({ plan, pending: pendingRulesOf(plan, ruleIds) }))
    .filter(entry => entry.pending.length > 0);
  if (entries.length === 0) return;

  const totalRules = entries.reduce((sum, entry) => sum + entry.pending.length, 0);
  io.say(
    `Custom rules on this computer (${plural(totalRules, "rule")} across ${plural(entries.length, "repository", "repositories")}) `
    + `are not yet in ${WORKTREE_RULES_FOLDER}/:`,
  );
  for (const { plan, pending } of entries) {
    io.say(`  ${plan.displayName}: ${plural(pending.length, "rule")} (${formatRuleList(pending)})`);
    const target = plan.recommendedCheckout === undefined
      ? "<path>"
      : formatPathArg(plan.recommendedCheckout.checkoutPath);
    io.say(`    Run: rerail rules migrate --repo ${target}`);
  }
  io.say("Or run `rerail rules migrate` in an interactive terminal to migrate them.");
}

async function resolveExplicitRepo(
  db: RerailDatabase,
  repoDir: string,
): Promise<{ readonly repositoryKey: RepositoryKey; readonly checkoutPath: string }> {
  const target = resolve(repoDir);
  let info;
  try {
    info = await stat(target);
  } catch {
    throw new Error(`Checkout path does not exist: ${target}`);
  }
  if (!info.isDirectory()) throw new Error(`Checkout path is not a directory: ${target}`);
  const location = await repositoryIdentityLocationAsync(target);
  const found = lookupCheckoutAt(db, location);
  if (found === undefined) throw new Error(`Rerail has no recorded repository at ${target}.`);
  return { repositoryKey: found.repositoryKey, checkoutPath: found.checkoutPath };
}

async function runSingleRepoAction(
  db: RerailDatabase,
  installedCatalog: RuleCatalog,
  target: { readonly repositoryKey: RepositoryKey; readonly checkoutPath: string },
  parsed: ParsedMigrateArgs,
  io: RuleMigrationIo,
): Promise<number> {
  const displayName = repositoryDisplayName(db, target.repositoryKey, target.checkoutPath);
  if (parsed.clean) {
    const result = await cleanMigratedLibraryRules(db, installedCatalog, {
      repositoryKey: target.repositoryKey,
      checkoutPath: target.checkoutPath,
      ...(parsed.ruleIds.length > 0 ? { ruleIds: parsed.ruleIds } : {}),
      force: parsed.force,
    });
    printCleanResult(result, displayName, io);
    return result.waitingForMerge.length > 0 || result.notInRepo.length > 0 ? 1 : 0;
  }

  const result = await migrateLibraryRulesToCheckout(db, installedCatalog, {
    repositoryKey: target.repositoryKey,
    checkoutPath: target.checkoutPath,
    ...(parsed.ruleIds.length > 0 ? { ruleIds: parsed.ruleIds } : {}),
  });
  printWriteResult(result, displayName, io);
  return result.failed.length > 0 ? 1 : 0;
}

async function runAllReposClean(
  db: RerailDatabase,
  installedCatalog: RuleCatalog,
  plans: readonly RepositoryMigrationPlan[],
  parsed: ParsedMigrateArgs,
  io: RuleMigrationIo,
): Promise<number> {
  const filter = parsed.ruleIds.length > 0 ? new Set(parsed.ruleIds) : undefined;
  const candidates = plans.filter(plan =>
    plan.movable.some(rule => filter === undefined || filter.has(rule.ruleId)),
  );
  if (candidates.length === 0) {
    io.say("No migrated custom rules on this computer need cleaning up.");
    return 0;
  }

  let unfinished = false;
  for (const plan of candidates) {
    if (plan.recommendedCheckout === undefined) {
      io.say(`${plan.displayName}: no checkout found on disk; run \`rerail rules migrate --clean --repo <path>\`.`);
      unfinished = true;
      continue;
    }
    const result = await cleanMigratedLibraryRules(db, installedCatalog, {
      repositoryKey: plan.repositoryKey,
      checkoutPath: plan.recommendedCheckout.checkoutPath,
      ...(parsed.ruleIds.length > 0 ? { ruleIds: parsed.ruleIds } : {}),
      force: parsed.force,
    });
    printCleanResult(result, plan.displayName, io);
    if (result.waitingForMerge.length > 0 || result.notInRepo.length > 0) unfinished = true;
  }
  return unfinished ? 1 : 0;
}

async function runAllReposMigrate(
  db: RerailDatabase,
  installedCatalog: RuleCatalog,
  plans: readonly RepositoryMigrationPlan[],
  parsed: ParsedMigrateArgs,
  io: RuleMigrationIo,
  env: NodeJS.ProcessEnv,
): Promise<number> {
  const pendingPlans = plans.filter(plan => pendingRulesOf(plan, parsed.ruleIds).length > 0);
  if (pendingPlans.length === 0) {
    const alreadyMigrated = plans.filter(plan => plan.movable.length > 0);
    if (alreadyMigrated.length > 0) {
      io.say(
        `All movable custom rules across ${plural(alreadyMigrated.length, "repository", "repositories")} `
        + `are already in ${WORKTREE_RULES_FOLDER}/. Run \`rerail rules migrate --clean\` once merged.`,
      );
    } else if (plans.some(plan => plan.skipped.length > 0)) {
      for (const plan of plans) {
        if (plan.skipped.length === 0) continue;
        io.say(`${plan.displayName}:`);
        printSkippedRules(plan.skipped, io);
      }
    } else {
      io.say("No custom rules on this computer need migrating.");
    }
    return 0;
  }

  if (isEffectiveInteractive(io, env, parsed.noPrompt)) {
    const { failedCount } = await promptMigratePlans(db, installedCatalog, pendingPlans, io, parsed.ruleIds);
    return failedCount > 0 ? 1 : 0;
  }

  printNonInteractiveSummary(pendingPlans, parsed.ruleIds, io);
  return 0;
}

/**
 * `rerail rules migrate`: move machine-local library rules into repository-owned `.rerail/rules/` files, or clean up
 * local fallback copies once merged (`--clean`).
 */
export async function runRuleMigrationCommand(
  args: readonly string[],
  usage: () => string,
  io?: RuleMigrationIo,
  env: NodeJS.ProcessEnv = process.env,
): Promise<number> {
  const parsed = parseMigrateArguments(args, usage);
  const session = agentSession(env);
  if (parsed.clean && session !== undefined) {
    throw new Error(`${agentRunsText("rules migrate --clean", session)}: only a person removes a migrated rule's local copy. Run it in a terminal of your own.`);
  }
  const defaultInteractive = !parsed.noPrompt && Boolean(process.stdin.isTTY && process.stdout.isTTY) && session === undefined;
  const activeIo = io ?? createDefaultIo(defaultInteractive);
  const ownsIo = io === undefined;

  const home = defaultRerailHome(env);
  const databasePath = defaultRerailDatabasePath(env);
  if (!existsSync(databasePath)) {
    activeIo.say("No Rerail database found; there are no custom rules on this computer to migrate.");
    if (ownsIo) activeIo.close?.();
    return 0;
  }

  const db = openRerailDatabase(databasePath, parsed.clean ? undefined : { readonly: true });
  try {
    const installedCatalog = loadRuleCatalog(home);

    if (parsed.repo !== undefined) {
      const target = await resolveExplicitRepo(db, parsed.repo);
      return await runSingleRepoAction(db, installedCatalog, target, parsed, activeIo);
    }

    if (!parsed.all) {
      const location = await repositoryIdentityLocationAsync(process.cwd());
      const cwdCheckout = lookupCheckoutAt(db, location);
      if (cwdCheckout !== undefined) {
        const cwdPlans = await findMovableLibraryRules(db, installedCatalog, { repositoryKey: cwdCheckout.repositoryKey });
        const cwdPlan = cwdPlans[0];
        if (cwdPlan !== undefined && (cwdPlan.movable.length > 0 || parsed.clean)) {
          return await runSingleRepoAction(db, installedCatalog, cwdCheckout, parsed, activeIo);
        }
        if (cwdPlan !== undefined && cwdPlan.skipped.length > 0) {
          const allPlans = await findMovableLibraryRules(db, installedCatalog);
          const anyMovableElsewhere = allPlans.some(plan => plan.movable.length > 0);
          if (!anyMovableElsewhere) {
            return await runSingleRepoAction(db, installedCatalog, cwdCheckout, parsed, activeIo);
          }
        }
      }
    }

    const plans = await findMovableLibraryRules(db, installedCatalog);
    return parsed.clean
      ? await runAllReposClean(db, installedCatalog, plans, parsed, activeIo)
      : await runAllReposMigrate(db, installedCatalog, plans, parsed, activeIo, env);
  } finally {
    db.$client.close();
    if (ownsIo) activeIo.close?.();
  }
}

/**
 * Upgrade-time hook called from `refreshActiveVersion` (`rerail update` → `rerail install --refresh`).
 *
 * Inspects machine-local library rules and offers to move any rules not yet in each repository's recommended checkout
 * into `.rerail/rules/`. Never throws or fails the refresh; when non-interactive (or inside an agent session or
 * suppressed by `RERAIL_NO_MIGRATE_PROMPT=1`), prints a concise actionable notice without waiting on stdin.
 */
export async function migrateLibraryRulesOnRefresh(
  home: string,
  options: MigrateOnRefreshOptions = {},
): Promise<void> {
  const databasePath = join(home, RERAIL_DATABASE_FILE);
  if (!existsSync(databasePath)) return;

  const env = options.env ?? process.env;
  const defaultInteractive = Boolean(process.stdin.isTTY && process.stdout.isTTY)
    && agentSession(env) === undefined
    && env[NO_MIGRATE_PROMPT_ENV] !== "1";
  const activeIo = options.io ?? createDefaultIo(defaultInteractive);
  const ownsIo = options.io === undefined;

  let db: RerailDatabase | undefined;
  try {
    db = openRerailDatabase(databasePath, { readonly: true });
    const installedCatalog = loadRuleCatalog(home);
    const plans = await findMovableLibraryRules(db, installedCatalog);
    const skippedEarlier = readSkippedRefreshRepositories(home);
    const pendingPlans = plans.filter(
      plan => !skippedEarlier.has(plan.repositoryKey) && plan.movable.some(rule => !rule.alreadyInRecommendedCheckout),
    );
    if (pendingPlans.length === 0) return;

    if (isEffectiveInteractive(activeIo, env, false, true)) {
      activeIo.say(`Custom rules now live in ${WORKTREE_RULES_FOLDER}/ inside each repository so teammates and every checkout share them.`);
      const { skippedRepositories } = await promptMigratePlans(db, installedCatalog, pendingPlans, activeIo, []);
      recordSkippedRefreshRepositories(home, skippedRepositories);
      return;
    }

    const totalRules = pendingPlans.reduce(
      (sum, plan) => sum + plan.movable.filter(rule => !rule.alreadyInRecommendedCheckout).length,
      0,
    );
    const repoNames = formatRuleList(pendingPlans.map(plan => plan.displayName));
    activeIo.say(
      `Note: ${plural(totalRules, "custom rule")} across ${plural(pendingPlans.length, "repository", "repositories")} `
      + `(${repoNames}) ${totalRules === 1 ? "is" : "are"} still kept on this computer instead of ${WORKTREE_RULES_FOLDER}/. `
      + "Run `rerail rules migrate` to move them into your repository.",
    );
  } catch {
    // Refresh must never fail because the database is busy, unreadable, or migration could not run.
    (activeIo.warn ?? activeIo.say)(
      `Note: could not check custom rules kept on this computer; run \`rerail rules migrate\` to move any into ${WORKTREE_RULES_FOLDER}/.`,
    );
  } finally {
    db?.$client.close();
    if (ownsIo) activeIo.close?.();
  }
}

function resolveEffectiveOn(settings: readonly ReadSetting[], folders: readonly string[]): boolean {
  const atFolder = (folder: string): boolean => {
    for (const setting of settings) {
      if (setting.on !== null && folderContains(setting.folder, folder)) return setting.on;
    }
    return true;
  };
  if (folders.length === 0) return atFolder("");
  const resolved = folders.map(atFolder);
  const first = resolved[0]!;
  if (resolved.every(value => value === first)) return first;
  return atFolder("");
}

/**
 * Concise `rerail status` lines for machine-local custom rules attached to `repositoryKey`.
 *
 * Returns 0 lines when the repository has no movable library rules, or 1 concise line naming either unmigrated rules
 * or dual-present local fallback copies. Fast (single indexed query when clean) and never throws.
 */
export function libraryRuleMigrationStatusLines(
  db: RerailDatabase,
  installedCatalog: RuleCatalog,
  checkoutPath: string,
  repositoryKey: RepositoryKey,
): string[] {
  try {
    const attachedRows = db
      .select({ sourceId: ruleAttachments.sourceId, folder: ruleAttachments.folder })
      .from(ruleAttachments)
      .innerJoin(libraryRules, eq(libraryRules.ruleId, ruleAttachments.sourceId))
      .where(and(eq(ruleAttachments.sourceKind, "library_rule"), eq(ruleAttachments.repositoryKey, repositoryKey)))
      .all();

    const foldersByRule = new Map<string, string[]>();
    for (const row of attachedRows) {
      const existing = foldersByRule.get(row.sourceId) ?? [];
      if (!existing.includes(row.folder)) existing.push(row.folder);
      foldersByRule.set(row.sourceId, existing);
    }
    const uniqueIds = [...foldersByRule.keys()];
    if (uniqueIds.length === 0) return [];

    const rows = storedLibraryRows(db, inArray(libraryRules.ruleId, uniqueIds));
    const readableIds: string[] = [];
    for (const row of rows) {
      const read = readLibraryRow(row, db.$client.name, stderrRowLog(db));
      if (!read.ok) continue;
      if (read.rule.copiedFromRuleId !== null) continue;
      readableIds.push(read.rule.document.rule.id);
    }
    if (readableIds.length === 0) return [];

    const repoSettings = readSettings(db, {
      where: and(
        eq(ruleSettings.ownerKind, "repository"),
        eq(ruleSettings.ownerId, repositoryKey),
        eq(ruleSettings.targetKind, "rule"),
      ),
      named: stderrRowLog(db),
    });

    const worktreeCatalog = worktreeRuleCatalog(installedCatalog, checkoutPath);
    let notInCheckout = 0;
    let inBoth = 0;
    for (const ruleId of readableIds) {
      if (worktreeCatalog.packOf.get(ruleId) === WORKTREE_PACK_ID) {
        inBoth += 1;
        continue;
      }
      const settingsForRule = repoSettings
        .filter(setting => setting.ownerKind === "repository" && setting.targetKind === "rule" && setting.targetId === ruleId)
        .sort((left, right) => right.folder.length - left.folder.length || compareDeterministicStrings(left.folder, right.folder));
      if (resolveEffectiveOn(settingsForRule, foldersByRule.get(ruleId) ?? [])) {
        notInCheckout += 1;
      }
    }

    if (notInCheckout > 0) {
      const repoName = repositoryDisplayName(db, repositoryKey, checkoutPath);
      return [
        `Custom rules on this computer: ${plural(notInCheckout, "rule")} in ${repoName} not yet in ${WORKTREE_RULES_FOLDER}/ — run rerail rules migrate`,
      ];
    }
    if (inBoth > 0) {
      return [
        `Custom rules on this computer: ${plural(inBoth, "migrated rule")} still ${inBoth === 1 ? "has" : "have"} a local fallback copy — run rerail rules migrate --clean once merged`,
      ];
    }
    return [];
  } catch {
    return [];
  }
}
