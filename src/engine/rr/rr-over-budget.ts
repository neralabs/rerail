/**
 * The `.rerail` rule sets Rerail turned off for a repository (its common Git folder) because a run of them passed its
 * deadline or its memory budget (decision 0796, which replaces 0781 §3). A repository's worktrees hold nearly the same
 * files, so a run that did not fit in one checkout does not fit in the next worktree either, and each would hold the
 * pool's one turn for its whole budget for the same end. So no checkout of the repository runs that set again until
 * the person acts: each check of it is recorded as not checked, saying why and what to do.
 *
 * The person's own setting keeps the rules on. A stop is kept in the Rerail home, so a restart does not make the same
 * slow run again, and ends where the person:
 * - raises the budget the run passed (`RERAIL_RR_DEADLINE_MS`, `RERAIL_RR_MEMORY_MB`) and restarts the daemon;
 * - changes the rules' files (a pack update, an edit) or their options, or turns one off or on: that is another set,
 *   which runs;
 * - chooses Try again in the dashboard (`clearBudgetStops`).
 * A rule is the same rule where its files' bytes, as the catalog read them, and its values are (`ruleFingerprint`): a
 * stop shows a rule as turned off only as it was when the stop was made, so an edited rule reads as running at once. A
 * rule a cold run of any set ran since its stop, or that a later stop names, is taken out of it where the run held the
 * same rule. A stop none of whose rules is left ends.
 */
import { createHash } from "node:crypto";
import { lstatSync, readFileSync, rmSync } from "node:fs";
import { join } from "node:path";
import { z } from "zod";
import { checkoutRecords } from "../catalog/checkouts/checkout-removal.js";
import { filePlacementInputs } from "../catalog/checkouts/git-placement.js";
import { replaceFileSync } from "../file-replace.js";
import { stableJsonText } from "../stable-json.js";
import { defaultRerailHome } from "../storage/rerail-home.js";
import { rrBudgets, rrMemoryBytes, type RrBudgets } from "./rr-budgets.js";
import type { RrRuleSet } from "./rr-checkout-session.js";
import { told } from "./rr-repository-session.js";

/** The file in the Rerail home the stops are kept in. */
export const BUDGET_STOPS_FILE = "rr-budget-stops.json";

/** A rule set Rerail turned off for a repository because a run of it passed a budget. */
export interface BudgetStop {
  /** The repository the stop is kept for (its common Git folder). */
  readonly repository: string;
  /** The ids of the set's rules it still shows as turned off. */
  readonly ruleIds: readonly string[];
  /** Each of them, by id, with what it was when the stop was made (`ruleFingerprint`): the rule it shows as turned off. */
  readonly rules: Readonly<Record<string, string>>;
  /** The budget the run passed. */
  readonly reason: "deadline" | "memory";
  /** The budgets that run was given. */
  readonly budgets: RrBudgets;
  /** The checkout whose run passed it. */
  readonly passedIn: string;
  /** When the run passed it (epoch ms). */
  readonly since: number;
  /** The checkouts of the repository whose checks of the set were recorded as not checked since. */
  readonly checkouts: readonly string[];
}

const keptStopSchema = z.object({
  key: z.string(),
  repository: z.string(),
  /** The set's rules it still shows as turned off, by id, each with what it was then (`ruleFingerprint`). */
  rules: z.record(z.string(), z.string()),
  reason: z.enum(["deadline", "memory"]),
  budgets: z.object({ deadlineMs: z.number(), threads: z.number(), memoryBytes: z.number(), store: z.boolean() }),
  /** The deadline the run asked for before any override (null: the default), to read the budget as set now. */
  asked: z.number().nullable(),
  passedIn: z.string(),
  since: z.number(),
  checkouts: z.array(z.string()),
  /** The budget the run passed, as the daemon's environment set it then (`configuredLimit`): raising it ends the stop. */
  limit: z.number(),
});
type KeptStop = z.infer<typeof keptStopSchema>;
const keptStopsSchema = z.object({ version: z.literal(1), stops: z.array(keptStopSchema) });

/** The stops of the current Rerail home's file (`path`), by set (`setKey`), read at first use. */
let kept: { readonly path: string; readonly stops: Map<string, KeptStop> } | undefined;

/** Counts each change a reader shows: the dashboard's rules answer is dated by it (`budgetStopsVersion`). */
let version = 0;

/** A number that changes whenever a stop starts, ends, or records another checkout: what dates the dashboard's rules answer. */
export function budgetStopsVersion(): number {
  return version;
}

/** The stops of the current Rerail home, read from its file the first time, or again once the home changes. */
function stops(): Map<string, KeptStop> {
  const path = join(defaultRerailHome(), BUDGET_STOPS_FILE);
  if (kept?.path !== path) kept = { path, stops: readKept(path) };
  return kept.stops;
}

function readKept(path: string): Map<string, KeptStop> {
  try {
    const { stops: list } = keptStopsSchema.parse(JSON.parse(readFileSync(path, "utf8")));
    return new Map(list.map(stop => [stop.key, stop]));
  } catch (error) {
    // Missing, unreadable or not ours: no rule set is stopped, and the next stop replaces it.
    if ((error as NodeJS.ErrnoException).code !== "ENOENT") told(`the rule sets turned off for their budget in ${path} could not be read, so none is: ${errorText(error)}`);
    return new Map();
  }
}

function errorText(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

/** Writes the stops back, and tells the readers that what they show changed. */
function changed(): void {
  version += 1;
  if (kept === undefined) return;
  try {
    replaceFileSync(kept.path, `${JSON.stringify({ version: 1, stops: [...kept.stops.values()] }, null, 2)}\n`, { mode: 0o600 });
  } catch (error) {
    // A stop not kept costs a restarted daemon one more run past the budget, never a rule shown wrong while it runs.
    told(`the rule sets turned off for their budget could not be kept in ${kept.path}, so a restarted daemon runs them again: ${errorText(error)}`);
  }
}

/**
 * The repositories of checkouts read so far, by checkout, with the identity of the `.git` entry each was read from: a
 * checkout removed and its path reused, by a clone or a worktree of another repository, has another entry, read again.
 */
const repositories = new Map<string, { readonly entry: string; readonly common: string }>();
checkoutRecords(repositories);

/**
 * What tells `root`'s `.git` entry from another at its path: its file id, read as bigint as `git-placement.ts` reads it
 * (a number rounds a Windows file id), and its creation time, since a new entry can take a removed one's id. Where the
 * file system keeps no creation time, its change time instead, which also changes when the entry's folder does, so the
 * repository is read again then. Undefined where there is no entry or it cannot be read.
 */
function gitEntryIdentity(root: string): string | undefined {
  try {
    const found = lstatSync(join(root, ".git"), { bigint: true, throwIfNoEntry: false });
    if (found === undefined) return undefined;
    return `${found.dev}:${found.ino}:${found.birthtimeNs === 0n ? `c${found.ctimeNs}` : found.birthtimeNs}`;
  } catch {
    return undefined;
  }
}

/** The repository of the checkout at `root`: its common Git folder, read from its `.git` entry; the checkout itself outside Git. */
export function repositoryOf(root: string): string {
  const entry = gitEntryIdentity(root);
  // A folder outside Git is read again, as it may become a checkout, and so is one whose entry cannot be read now.
  if (entry === undefined) return filePlacementInputs(root)?.realCommon ?? root;
  const known = repositories.get(root);
  if (known?.entry === entry) return known.common;
  const common = filePlacementInputs(root)?.realCommon;
  if (common === undefined) return root;
  repositories.set(root, { entry, common });
  return common;
}

/**
 * What a `.rerail` rule is, as a stop holds it: the SHA-256 of each file it was read from (its documents and the files
 * they include) as the catalog read them, which a run checks before it reads them, and its option values. A worktree's
 * copy with the same bytes is the same rule; an edit, a pack update or other values is another.
 */
export function ruleFingerprint(files: readonly { readonly sha256: string }[], config: unknown): string {
  // The catalog's own key ordering (`stableJsonText`), so equal values give one fingerprint.
  return createHash("sha256").update(JSON.stringify([files.map(file => file.sha256).sort(), stableJsonText(config ?? null) ?? null])).digest("hex");
}

/** Each rule of `rules` by id, with its fingerprint: a rule set's `fingerprints`. */
export function ruleSetFingerprints(rules: readonly { readonly id: string; readonly files: readonly { readonly sha256: string }[]; readonly config: unknown }[]): Record<string, string> {
  return Object.fromEntries(rules.map(rule => [rule.id, ruleFingerprint(rule.files, rule.config)]));
}

/**
 * What identifies `rules` over the checkout at `root` in its repository: its rules, each as it is
 * (`ruleFingerprint`). Another worktree's copy of the same rules is the same set; an edit, a pack update, other values,
 * or a worktree whose copy differs is another.
 */
function setKey(root: string, rules: RrRuleSet): string {
  const each = Object.entries(rules.fingerprints).sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0));
  return createHash("sha256").update(JSON.stringify([repositoryOf(root), each])).digest("hex");
}

/**
 * The budget `reason` as this process's environment sets it for a run that asked for `asked` (null: the default
 * deadline) and was given `budgets`: the override where one is set (`RERAIL_RR_DEADLINE_MS`, `RERAIL_RR_MEMORY_MB`),
 * else the default; never below what the run had. An override that holds no value it takes counts as none: the run
 * would fail for it anyway.
 */
function configuredLimit(reason: "deadline" | "memory", asked: number | null, budgets: RrBudgets): number {
  const had = reason === "memory" ? budgets.memoryBytes : budgets.deadlineMs;
  try {
    return Math.max(had, reason === "memory" ? rrMemoryBytes() : rrBudgets(asked ?? undefined).deadlineMs);
  } catch {
    return had;
  }
}

/** Whether the budget `stop`'s run passed is set higher since, in this process's environment: the person's fix. */
function budgetRaised(stop: KeptStop): boolean {
  return configuredLimit(stop.reason, stop.asked, stop.budgets) > stop.limit;
}

/** Ends the stops whose budget was set higher since. */
function endRaised(all: Map<string, KeptStop>): void {
  const raised = [...all].filter(([, stop]) => budgetRaised(stop));
  for (const [key] of raised) all.delete(key);
  if (raised.length > 0) changed();
}

/**
 * Takes the rules `held` names out of the stops of `repository` but the one at `except`, where a stop held each as it
 * is now, ending each stop none of whose rules is left: a later stop names them, or a run of them completed. Whether
 * any stop changed.
 */
function release(all: Map<string, KeptStop>, repository: string, held: Readonly<Record<string, string>>, except?: string): boolean {
  let any = false;
  for (const [key, stop] of all) {
    if (key === except || stop.repository !== repository || !releaseFrom(stop, held)) continue;
    if (Object.keys(stop.rules).length === 0) all.delete(key);
    any = true;
  }
  return any;
}

/** Takes out of `stop` each rule `held` holds as the stop does. Whether it held any. */
function releaseFrom(stop: KeptStop, held: Readonly<Record<string, string>>): boolean {
  const same = Object.keys(stop.rules).filter(id => Object.hasOwn(held, id) && stop.rules[id] === held[id]);
  for (const id of same) delete stop.rules[id];
  return same.length > 0;
}

/** The stop that keeps a run of `rules` over the checkout at `root` from being made; undefined where it may be made. */
export function blockingStop(root: string, rules: RrRuleSet): BudgetStop | undefined {
  const all = stops();
  if (all.size === 0) return undefined;
  endRaised(all);
  const stop = all.get(setKey(root, rules));
  return stop === undefined ? undefined : view(stop);
}

/** The checkout at `root` recorded a check of `rules` as not checked because their set is stopped. */
export function skippedFor(root: string, rules: RrRuleSet): void {
  const all = stops();
  if (all.size === 0) return;
  const stop = all.get(setKey(root, rules));
  if (stop === undefined || stop.checkouts.includes(root)) return;
  stop.checkouts.push(root);
  stop.checkouts.sort();
  changed();
}

/**
 * A run of `rules` over the checkout at `root`, which asked for the deadline `asked` (undefined: the default), passed
 * a budget (`reason`, of `budgets`) at `now`: their set is turned off for the repository until the person acts, and
 * its rules are shown as turned off by this stop alone. Gives the stop, and whether the set was not stopped before.
 */
export function rememberStop(
  root: string,
  rules: RrRuleSet,
  reason: "deadline" | "memory",
  budgets: RrBudgets,
  asked?: number,
  now: number = Date.now(),
): { readonly stop: BudgetStop; readonly first: boolean } {
  const all = stops();
  const key = setKey(root, rules);
  const before = all.get(key);
  const repository = repositoryOf(root);
  const stop: KeptStop = {
    key,
    repository,
    rules: { ...rules.fingerprints },
    reason,
    budgets: { ...budgets },
    asked: asked ?? null,
    passedIn: root,
    since: before?.since ?? now,
    checkouts: [...new Set([...(before?.checkouts ?? []), root])].sort(),
    limit: configuredLimit(reason, asked ?? null, budgets),
  };
  all.set(key, stop);
  release(all, repository, rules.fingerprints, key);
  changed();
  return { stop: view(stop), first: before === undefined };
}

/**
 * A cold run of `rules` over the checkout at `root` completed: the set fits, so it is no longer stopped, and its rules
 * are taken out of the repository's other stops, each ending once none of its rules is left. Whether its own set was
 * stopped.
 */
export function clearStop(root: string, rules: RrRuleSet): boolean {
  const all = stops();
  if (all.size === 0) return false;
  const own = all.delete(setKey(root, rules));
  if (release(all, repositoryOf(root), rules.fingerprints) || own) changed();
  return own;
}

/**
 * The person chose Try again: ends the stops `mine` names (those of one repository) that show rule `ruleId`, or every
 * one of them where none is named. The next check of each set runs it, every rule of it. How many ended.
 */
export function clearBudgetStops(mine: (stop: BudgetStop) => boolean, ruleId?: string): number {
  const all = stops();
  let cleared = 0;
  for (const [key, stop] of all) {
    if (!mine(view(stop)) || (ruleId !== undefined && !Object.hasOwn(stop.rules, ruleId))) continue;
    all.delete(key);
    cleared += 1;
  }
  if (cleared > 0) changed();
  return cleared;
}

/**
 * Every stop of the Rerail home, oldest first: what the dashboard shows as rules turned off. One whose budget was set
 * higher since ends here, so a restarted daemon shows its rules as running before their next check runs them.
 */
export function budgetStops(): BudgetStop[] {
  const all = stops();
  endRaised(all);
  return [...all.values()].map(view).sort((a, b) => a.since - b.since);
}

/** Forgets every stop, the kept file included: for tests, which share this process. */
export function forgetBudgetStops(): void {
  if (kept !== undefined) rmSync(kept.path, { force: true });
  kept = undefined;
  repositories.clear();
  version += 1;
}

function view({ key: _key, asked: _asked, limit: _limit, checkouts, rules, ...rest }: KeptStop): BudgetStop {
  return { ...rest, ruleIds: Object.keys(rules), rules: { ...rules }, checkouts: [...checkouts] };
}
