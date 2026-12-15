/**
 * CLI workflows for moving machine-local library rules (`library_rules`) into repository-owned `.rerail/rules/`
 * files: `rerail rules move`, the upgrade-time refresh notice (`migrateLibraryRulesOnRefresh`), and the concise
 * `rerail status` summary (`libraryRuleMigrationStatusLines`).
 */
import { existsSync } from "node:fs";
import { stat } from "node:fs/promises";
import { homedir } from "node:os";
import { basename, join, resolve } from "node:path";
import { createInterface, type Interface as ReadlineInterface } from "node:readline";
import { and, eq, inArray } from "drizzle-orm";
import { agentRunsText, agentSession } from "../../engine/agent-session.js";
import { experimentOffMessage, personalRulesEnabled } from "../../engine/experimental-features.js";
import {
  cleanMigratedLibraryRules,
  findMovableLibraryRules,
  migrateLibraryRulesToCheckout,
  retireMergedLibraryRules,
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
import { listRepositoryRules, readSettings, type ReadSetting } from "../../engine/catalog/rule-configuration.js";
import { readLibraryRow, storedLibraryRows } from "../../engine/catalog/rule-library.js";
import { stderrRowLog } from "../../engine/catalog/rule-quarantine.js";
import { WORKTREE_PACK_ID, WORKTREE_RULES_FOLDER, worktreeRuleCatalog } from "../../engine/catalog/worktree-pack.js";
import {
  formatPersonalMigrationFailure,
  formatPersonalMigrationSummary,
  migratePersonalRulesIfNeeded,
} from "../../engine/catalog/personal-rules/personal-migration.js";
import { personalConfigPath } from "../../engine/catalog/personal-rules/personal-config.js";
import {
  loadPersonalCatalog,
  personalHomeForDatabase,
  withPersonalRules,
} from "../../engine/catalog/personal-rules/personal-pack.js";
import { compareDeterministicStrings } from "../../engine/stable-json.js";
import {
  defaultRerailDatabasePath,
  openRerailDatabase,
  RERAIL_DATABASE_FILE,
  type RerailDatabase,
} from "../../engine/storage/database.js";
import { defaultRerailHome } from "../../engine/storage/rerail-home.js";
import { libraryRules, repositories, ruleAttachments, ruleSettings } from "../../engine/storage/schema.js";
import { clean } from "../../harness/setup-screens.js";

/** Maximum number of rule IDs printed inline before truncating with `(+N more)`. */
const MAX_INLINE_RULES = 5;

/** Maximum retries for invalid interactive menu or custom checkout path entries. */
const MAX_PROMPT_ATTEMPTS = 2;

/** Injectable terminal IO for `rerail rules move` and `migrateLibraryRulesOnRefresh`. */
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

interface ParsedMoveArgs {
  readonly repo?: string;
  readonly ruleIds: readonly string[];
  readonly removeLocal: boolean;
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

function formatPathArg(path: string): string {
  return /\s/u.test(path) ? JSON.stringify(path) : path;
}

function expandTilde(input: string): string {
  if (input === "~") return homedir();
  if (input.startsWith("~/") || input.startsWith("~\\")) return join(homedir(), input.slice(2));
  return input;
}

function parseMoveArguments(args: readonly string[], usage: () => string): ParsedMoveArgs {
  let repo: string | undefined;
  const ruleIds: string[] = [];
  let removeLocal = false;
  let force = false;
  let all = false;
  let noPrompt = false;

  for (let index = 0; index < args.length; index += 1) {
    const arg = args[index] ?? "";
    if (arg === "--remove-local") {
      removeLocal = true;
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
      throw new Error(`Unknown rules move option: ${arg}\n\n${usage()}`);
    }
  }

  if (force && !removeLocal) throw new Error("rules move --force can only be used with --remove-local");
  if (repo !== undefined && all) throw new Error("rules move takes --repo or --all, not both");
  return { ...(repo === undefined ? {} : { repo }), ruleIds, removeLocal, force, all, noPrompt };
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
): boolean {
  if (!io.interactive || io.ask === undefined || noPrompt) return false;
  if (agentSession(env) !== undefined) return false;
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

function printWriteResult(
  result: MigrationWriteResult,
  displayName: string,
  io: RuleMigrationIo,
  retiredCount = 0,
): void {
  const { written, alreadyInRepo, skipped, failed } = result;
  if (written.length === 0 && alreadyInRepo.length === 0 && skipped.length === 0 && failed.length === 0) {
    if (retiredCount === 0) {
      io.say(`No custom rules on this computer are attached to ${displayName}.`);
    }
    return;
  }

  if (written.length > 0) {
    const branchSuffix = result.branch === null ? "" : ` (${result.branch})`;
    io.say(`Wrote ${plural(written.length, "custom rule")} to ${result.checkoutPath}${branchSuffix}:`);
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
    io.say("To remove your personal copy once merged, run `rerail rules move --remove-local`.");
    for (const item of written) {
      if (item.inactive !== undefined) {
        io.warn?.(`● ${item.ruleId} is stored but does not run: ${clean(item.inactive.reason)}`);
      }
    }
  } else if (alreadyInRepo.length > 0) {
    io.say("To remove your personal copy once merged, run `rerail rules move --remove-local`.");
  }
}

function printRemoveLocalResult(result: MigrationCleanResult, displayName: string, io: RuleMigrationIo): void {
  const { cleaned, waitingForMerge, notInRepo } = result;
  if (cleaned.length === 0 && waitingForMerge.length === 0 && notInRepo.length === 0) {
    io.say(`No moved custom rules have a local copy to remove for ${displayName}.`);
    return;
  }

  if (cleaned.length > 0) {
    io.say(`Removed ${plural(cleaned.length, "local copy", "local copies")} for ${displayName}:`);
    for (const item of cleaned) {
      const detail = item.removedFromLibrary
        ? "removed from this computer"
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
      io.say(`  ${ruleId} (run \`rerail rules move\` first)`);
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
  | { readonly action: "move"; readonly checkoutPath: string }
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
    if (checked.ok) return { action: "move", checkoutPath: checked.checkoutPath };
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
        return { action: "move", checkoutPath: recommended.checkoutPath };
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
async function promptMovePlans(
  db: RerailDatabase,
  installedCatalog: RuleCatalog,
  plans: readonly RepositoryMigrationPlan[],
  io: RuleMigrationIo,
  ruleIds: readonly string[],
): Promise<number> {
  let failedCount = 0;
  for (const plan of plans) {
    const pendingRuleIds = pendingRulesOf(plan, ruleIds);
    if (pendingRuleIds.length === 0) continue;

    const decision = await promptPlanChoice(db, plan, pendingRuleIds, io);
    if (decision.action === "eof") {
      io.say("Move paused; run `rerail rules move` anytime to continue.");
      break;
    }
    if (decision.action === "skip") {
      io.say(`Skipped ${plan.displayName}.`);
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
      (io.warn ?? io.say)(`Could not move rules for ${plan.displayName}: ${errorMessage(error)}`);
      failedCount += 1;
    }
  }
  return failedCount;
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
    io.say(`    Run: rerail rules move --repo ${target}`);
  }
  io.say("Or run `rerail rules move` in an interactive terminal to move them.");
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
  parsed: ParsedMoveArgs,
  io: RuleMigrationIo,
): Promise<number> {
  const displayName = repositoryDisplayName(db, target.repositoryKey, target.checkoutPath);
  if (parsed.removeLocal) {
    const result = await cleanMigratedLibraryRules(db, installedCatalog, {
      repositoryKey: target.repositoryKey,
      checkoutPath: target.checkoutPath,
      ...(parsed.ruleIds.length > 0 ? { ruleIds: parsed.ruleIds } : {}),
      force: parsed.force,
    });
    printRemoveLocalResult(result, displayName, io);
    return result.waitingForMerge.length > 0 || result.notInRepo.length > 0 ? 1 : 0;
  }

  const retired = await retireMergedLibraryRules(db, installedCatalog, {
    repositoryKey: target.repositoryKey,
    checkoutPath: target.checkoutPath,
  });
  if (retired.length > 0) {
    io.say(
      `Retired ${plural(retired.length, "merged local copy", "merged local copies")}: `
      + formatRuleList(retired.map(item => item.ruleId)),
    );
  }

  const result = await migrateLibraryRulesToCheckout(db, installedCatalog, {
    repositoryKey: target.repositoryKey,
    checkoutPath: target.checkoutPath,
    ...(parsed.ruleIds.length > 0 ? { ruleIds: parsed.ruleIds } : {}),
  });
  printWriteResult(result, displayName, io, retired.length);
  return result.failed.length > 0 ? 1 : 0;
}

async function runAllReposRemoveLocal(
  db: RerailDatabase,
  installedCatalog: RuleCatalog,
  plans: readonly RepositoryMigrationPlan[],
  parsed: ParsedMoveArgs,
  io: RuleMigrationIo,
): Promise<number> {
  const filter = parsed.ruleIds.length > 0 ? new Set(parsed.ruleIds) : undefined;
  const candidates = plans.filter(plan =>
    plan.movable.some(rule => filter === undefined || filter.has(rule.ruleId)),
  );
  if (candidates.length === 0) {
    io.say("No moved custom rules on this computer have a local copy to remove.");
    return 0;
  }

  let unfinished = false;
  for (const plan of candidates) {
    if (plan.recommendedCheckout === undefined) {
      io.say(`${plan.displayName}: no checkout found on disk; run \`rerail rules move --remove-local --repo <path>\`.`);
      unfinished = true;
      continue;
    }
    const result = await cleanMigratedLibraryRules(db, installedCatalog, {
      repositoryKey: plan.repositoryKey,
      checkoutPath: plan.recommendedCheckout.checkoutPath,
      ...(parsed.ruleIds.length > 0 ? { ruleIds: parsed.ruleIds } : {}),
      force: parsed.force,
    });
    printRemoveLocalResult(result, plan.displayName, io);
    if (result.waitingForMerge.length > 0 || result.notInRepo.length > 0) unfinished = true;
  }
  return unfinished ? 1 : 0;
}

async function runAllReposMove(
  db: RerailDatabase,
  installedCatalog: RuleCatalog,
  plans: readonly RepositoryMigrationPlan[],
  parsed: ParsedMoveArgs,
  io: RuleMigrationIo,
  env: NodeJS.ProcessEnv,
): Promise<number> {
  const pendingPlans = plans.filter(plan => pendingRulesOf(plan, parsed.ruleIds).length > 0);
  if (pendingPlans.length === 0) {
    const alreadyMoved = plans.filter(plan => plan.movable.length > 0);
    if (alreadyMoved.length > 0) {
      io.say(
        `All movable custom rules across ${plural(alreadyMoved.length, "repository", "repositories")} `
        + `are already in ${WORKTREE_RULES_FOLDER}/. Run \`rerail rules move --remove-local\` to remove personal copies once merged.`,
      );
    } else if (plans.some(plan => plan.skipped.length > 0)) {
      for (const plan of plans) {
        if (plan.skipped.length === 0) continue;
        io.say(`${plan.displayName}:`);
        printSkippedRules(plan.skipped, io);
      }
    } else {
      io.say("No custom rules on this computer need moving.");
    }
    return 0;
  }

  if (isEffectiveInteractive(io, env, parsed.noPrompt)) {
    const failedCount = await promptMovePlans(db, installedCatalog, pendingPlans, io, parsed.ruleIds);
    return failedCount > 0 ? 1 : 0;
  }

  printNonInteractiveSummary(pendingPlans, parsed.ruleIds, io);
  return 0;
}

/**
 * `rerail rules move`: move machine-local library rules into repository-owned `.rerail/rules/` files, or remove
 * local copies once merged (`--remove-local`).
 */
export async function runRuleMigrationCommand(
  args: readonly string[],
  usage: () => string,
  io?: RuleMigrationIo,
  env: NodeJS.ProcessEnv = process.env,
): Promise<number> {
  const parsed = parseMoveArguments(args, usage);
  const session = agentSession(env);
  if (parsed.removeLocal && session !== undefined) {
    throw new Error(`${agentRunsText("rules move --remove-local", session)}: only a person removes a moved rule's local copy. Run it in a terminal of your own.`);
  }
  const defaultInteractive = !parsed.noPrompt && Boolean(process.stdin.isTTY && process.stdout.isTTY) && session === undefined;
  const activeIo = io ?? createDefaultIo(defaultInteractive);
  const ownsIo = io === undefined;

  const home = defaultRerailHome(env);
  const databasePath = defaultRerailDatabasePath(env);
  if (!existsSync(databasePath)) {
    activeIo.say("No Rerail database found; there are no custom rules on this computer to move.");
    if (ownsIo) activeIo.close?.();
    return 0;
  }

  const db = openRerailDatabase(databasePath);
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
        if (cwdPlan !== undefined && (cwdPlan.movable.length > 0 || parsed.removeLocal)) {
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
    return parsed.removeLocal
      ? await runAllReposRemoveLocal(db, installedCatalog, plans, parsed, activeIo)
      : await runAllReposMove(db, installedCatalog, plans, parsed, activeIo, env);
  } finally {
    db.$client.close();
    if (ownsIo) activeIo.close?.();
  }
}

/**
 * Upgrade-time hook called from `refreshActiveVersion` (`rerail update` → `rerail install --refresh`).
 *
 * Never prompts interactively, never writes `.rerail/rules/` files, and never throws or fails the refresh. Auto-retires
 * any already-merged matching local copies (best-effort) and prints one concise non-blocking notice if any custom rules
 * remain on this computer instead of `.rerail/rules/`.
 */
export async function migrateLibraryRulesOnRefresh(
  home: string,
  options: MigrateOnRefreshOptions = {},
): Promise<void> {
  const databasePath = join(home, RERAIL_DATABASE_FILE);
  if (!existsSync(databasePath)) return;

  const activeIo = options.io ?? createDefaultIo(false);
  const ownsIo = options.io === undefined;

  let db: RerailDatabase | undefined;
  try {
    db = openRerailDatabase(databasePath, { readonly: true });
    const installedCatalog = loadRuleCatalog(home);
    let plans = await findMovableLibraryRules(db, installedCatalog);

    const plansToRetire = plans.filter(
      plan => plan.recommendedCheckout !== undefined && plan.movable.some(rule => rule.alreadyInRecommendedCheckout),
    );
    if (plansToRetire.length > 0) {
      let retiredAny = false;
      let writeDb: RerailDatabase | undefined;
      try {
        writeDb = openRerailDatabase(databasePath);
        for (const plan of plansToRetire) {
          try {
            const retired = await retireMergedLibraryRules(writeDb, installedCatalog, {
              repositoryKey: plan.repositoryKey,
              checkoutPath: plan.recommendedCheckout!.checkoutPath,
            });
            if (retired.length > 0) retiredAny = true;
          } catch {
            // Best-effort auto-retirement: never block refresh or suppress the remaining notice.
          }
        }
        if (retiredAny) {
          plans = await findMovableLibraryRules(writeDb, installedCatalog);
        }
      } catch {
        // Database may be read-only or busy: skip best-effort retirement and continue with the notice.
      } finally {
        writeDb?.$client.close();
      }
    }

    const pendingPlans = plans.filter(plan => plan.movable.some(rule => !rule.alreadyInRecommendedCheckout));
    if (pendingPlans.length === 0) return;

    const totalRules = pendingPlans.reduce(
      (sum, plan) => sum + plan.movable.filter(rule => !rule.alreadyInRecommendedCheckout).length,
      0,
    );
    const repoNames = formatRuleList(pendingPlans.map(plan => plan.displayName));
    activeIo.say(
      `Note: ${plural(totalRules, "custom rule")} across ${plural(pendingPlans.length, "repository", "repositories")} `
      + `(${repoNames}) ${totalRules === 1 ? "is" : "are"} still kept on this computer instead of ${WORKTREE_RULES_FOLDER}/. `
      + "Run `rerail rules move` to move them into your repository.",
    );
  } catch {
    // Refresh must never fail because the database is busy, unreadable, or migration could not run.
    (activeIo.warn ?? activeIo.say)(
      `Note: could not check custom rules kept on this computer; run \`rerail rules move\` to move any into ${WORKTREE_RULES_FOLDER}/.`,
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
 * `rerail rules migrate [--repo <dir>]`: migrates pending personal rules from SQLite to `$RERAIL_HOME/rules/` +
 * `$RERAIL_HOME/config.json`, and when run inside a repository checkout checks `<repo>/.rerail/rules/` format.
 */
export async function runRulesMigrateCommand(
  args: readonly string[],
  usage: () => string,
  io?: RuleMigrationIo,
  env: NodeJS.ProcessEnv = process.env,
): Promise<number> {
  let repo: string | undefined;
  for (let index = 0; index < args.length; index += 1) {
    const arg = args[index] ?? "";
    if (arg === "--repo") {
      const value = args[index + 1];
      if (value === undefined || value.startsWith("--")) throw new Error("--repo requires a directory");
      repo = value;
      index += 1;
    } else {
      throw new Error(`Unknown rules migrate option: ${arg}\n\n${usage()}`);
    }
  }

  const activeIo = io ?? createDefaultIo(false);
  const ownsIo = io === undefined;
  try {
    const home = defaultRerailHome(env);
    const personalEnabled = personalRulesEnabled(env);

    const targetDir = resolve(repo ?? process.cwd());
    if (repo !== undefined) {
      let info;
      try {
        info = await stat(targetDir);
      } catch {
        throw new Error(`Checkout path does not exist: ${targetDir}`);
      }
      if (!info.isDirectory()) throw new Error(`Checkout path is not a directory: ${targetDir}`);
    }
    const location = await repositoryIdentityLocationAsync(targetDir).catch(() => undefined);
    if (repo !== undefined && location?.git !== true) {
      throw new Error(`Not a Git repository: ${targetDir}`);
    }
    const inRepo = location?.git === true;
    if (!inRepo || location === undefined) {
      if (!personalEnabled) {
        (activeIo.warn ?? activeIo.say)(
          `${experimentOffMessage("PERSONAL_RULES", "run with")} Run \`rerail rules migrate\` inside a repository checkout to validate its ${WORKTREE_RULES_FOLDER}/.`,
        );
        return 1;
      }
      const outcome = await migratePersonalRulesIfNeeded(home);
      if (outcome.status === "failed") {
        (activeIo.warn ?? activeIo.say)(formatPersonalMigrationFailure(outcome));
        return 1;
      }
      const summary = formatPersonalMigrationSummary(outcome);
      if (summary !== undefined) {
        activeIo.say(summary);
      } else {
        activeIo.say(
          `Personal rules are already up to date. Run \`rerail rules migrate\` inside a repository checkout to validate its ${WORKTREE_RULES_FOLDER}/.`,
        );
      }
      return 0;
    }

    let summary: string | undefined;
    if (personalEnabled) {
      const outcome = await migratePersonalRulesIfNeeded(home);
      if (outcome.status === "failed") {
        (activeIo.warn ?? activeIo.say)(formatPersonalMigrationFailure(outcome));
        return 1;
      }
      summary = formatPersonalMigrationSummary(outcome);
      if (summary !== undefined) activeIo.say(summary);
    }

    const installed = loadRuleCatalog(home);
    const checked = worktreeRuleCatalog(installed, location.workspaceRoot);
    const repoIssues = checked.skipped.slice(installed.skipped.length);
    if (repoIssues.length > 0) {
      const warn = activeIo.warn ?? activeIo.say;
      warn(`Repository ${WORKTREE_RULES_FOLDER}/ validation failed:`);
      for (const issue of repoIssues) {
        warn(`  - ${issue.path}: ${issue.reason}`);
      }
      return 1;
    }

    if (personalEnabled && summary === undefined) activeIo.say("Personal rules are already up to date.");
    activeIo.say(`This repository's ${WORKTREE_RULES_FOLDER}/ loaded cleanly (no repository format migrations for this version).`);
    return 0;
  } finally {
    if (ownsIo) activeIo.close?.();
  }
}

/**
 * Concise `rerail status` lines for personal rules (shadowed rules and invalid `~/.rerail/config.json`),
 * and legacy unmigrated SQLite rules when migration has not yet run.
 */
export function libraryRuleMigrationStatusLines(
  db: RerailDatabase,
  installedCatalog: RuleCatalog,
  checkoutPath: string,
  repositoryKey: RepositoryKey,
): string[] {
  try {
    const lines: string[] = [];
    const home = personalRulesEnabled() ? personalHomeForDatabase(db.$client.name) : undefined;
    const personal = home === undefined ? undefined : loadPersonalCatalog(home);
    if (home !== undefined && personal !== undefined) {
      if (personal.configError !== null) {
        lines.push(`Personal config (${personalConfigPath(home)}): ${personal.configError}`);
      }
      const catalog = withPersonalRules(worktreeRuleCatalog(installedCatalog, checkoutPath), home);
      const view = listRepositoryRules(db, catalog, repositoryKey, { checkoutPath });
      if (view.shadowedPersonal.length > 0) {
        const ids = view.shadowedPersonal.map(rule => rule.ruleId);
        lines.push(`Shadowed personal rules: ${formatRuleList(ids)} (${WORKTREE_RULES_FOLDER}/ takes precedence)`);
      }
      if (personal.migrated) return lines;
    }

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
    if (uniqueIds.length === 0) return lines;

    const rows = storedLibraryRows(db, inArray(libraryRules.ruleId, uniqueIds));
    const readableIds: string[] = [];
    for (const row of rows) {
      const read = readLibraryRow(row, db.$client.name, stderrRowLog(db));
      if (!read.ok) continue;
      if (read.rule.copiedFromRuleId !== null) continue;
      readableIds.push(read.rule.document.rule.id);
    }
    if (readableIds.length === 0) return lines;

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
      lines.push(`Custom rules on this computer: ${plural(notInCheckout, "rule")} in ${repoName} not yet in ${WORKTREE_RULES_FOLDER}/ — run rerail rules move`);
    } else if (inBoth > 0) {
      lines.push(`Custom rules on this computer: ${plural(inBoth, "moved rule")} still ${inBoth === 1 ? "has" : "have"} a local copy — run rerail rules move --remove-local once merged`);
    }
    return lines;
  } catch {
    return [];
  }
}
