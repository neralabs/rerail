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
 * - changes the rules' files (a pack update, an edit): their digest no longer matches;
 * - chooses Try again in the dashboard (`clearBudgetStops`).
 * A set whose rules or options differ (a rule turned off or added, another checkout's settings) is another set, which
 * runs. A rule a cold run of any set ran since its stop is no longer shown as stopped by it (`budgetStops`).
 */
import { createHash } from "node:crypto";
import { readFileSync, rmSync } from "node:fs";
import { join, relative, sep } from "node:path";
import { z } from "zod";
import { filePlacementInputs } from "../catalog/checkouts/git-placement.js";
import { replaceFileSync } from "../file-replace.js";
import { defaultRerailHome } from "../storage/rerail-home.js";
import { rrBudgets, rrMemoryBytes, type RrBudgets } from "./rr-budgets.js";
import type { RrRuleSet } from "./rr-checkout-session.js";
import { ruleFileSha256 } from "./rr-rule-reads.js";

/** The file in the Rerail home the stops are kept in. */
export const BUDGET_STOPS_FILE = "rr-budget-stops.json";

/** A rule set Rerail turned off for a repository because a run of it passed a budget. */
export interface BudgetStop {
  /** The repository the stop is kept for (its common Git folder). */
  readonly repository: string;
  /** The ids of the rules the set carries, where the caller named them. */
  readonly ruleIds: readonly string[];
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
  ruleIds: z.array(z.string()),
  reason: z.enum(["deadline", "memory"]),
  budgets: z.object({ deadlineMs: z.number(), threads: z.number(), memoryBytes: z.number(), store: z.boolean() }),
  passedIn: z.string(),
  since: z.number(),
  checkouts: z.array(z.string()),
  /** The digest of the set's rule files when the run passed its budget (`filesDigest`): a change to them ends the stop. */
  files: z.string(),
  /** The budget the run passed, as the daemon's environment set it then (`configuredLimit`): raising it ends the stop. */
  limit: z.number(),
});
type KeptStop = z.infer<typeof keptStopSchema>;
const keptStopsSchema = z.object({ version: z.literal(1), stops: z.array(keptStopSchema) });

/** The stops of the current Rerail home's file (`path`), by repository and set (`setKey`), read at first use. */
let kept: { readonly path: string; readonly stops: Map<string, KeptStop> } | undefined;

/** When a cold run of each rule last completed in this process, by repository and rule id (`ranKey`). */
const ran = new Map<string, number>();

const ranKey = (repository: string, id: string): string => `${repository}\0${id}`;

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
  } catch {
    // Missing, unreadable or not ours: no rule set is stopped, and the next stop replaces it.
    return new Map();
  }
}

/** Writes the stops back, and tells the readers that what they show changed. */
function changed(): void {
  version += 1;
  if (kept === undefined) return;
  try {
    replaceFileSync(kept.path, `${JSON.stringify({ version: 1, stops: [...kept.stops.values()] }, null, 2)}\n`, { mode: 0o600 });
  } catch {
    // A stop not kept costs a restarted daemon one more run past the budget, never a rule shown wrong while it runs.
  }
}

/** The repository of the checkout at `root`: its common Git folder, read from its `.git` entry; the checkout itself outside Git. */
export function repositoryOf(root: string): string {
  return filePlacementInputs(root)?.realCommon ?? root;
}

/**
 * What identifies `rules` over the checkout at `root` in its repository: their files, those inside the checkout (its
 * own `.rerail/rules`) relative to it, so another worktree's copy of the same rule is the same rule, and their values.
 */
function setKey(root: string, rules: RrRuleSet): string {
  const inside = (path: string): string => (path.startsWith(`${root}${sep}`) ? `.${sep}${relative(root, path)}` : path);
  const options = Object.entries(rules.options).map(([policy, values]) => [inside(policy), values]);
  return JSON.stringify([repositoryOf(root), rules.policies.map(inside), options]);
}

/** A digest of the bytes of `rules`' files, read over `root`'s copies: an edit to one, or a pack update, gives another. */
function filesDigest(root: string, rules: RrRuleSet): string {
  const hash = createHash("sha256");
  for (const path of rules.policies) {
    const name = path.startsWith(`${root}${sep}`) ? relative(root, path) : path;
    hash.update(`${name}\0${ruleFileSha256(path) ?? "missing"}\0`);
  }
  return hash.digest("hex");
}

/**
 * The budget `reason` as this process's environment sets it for a run asked for with `budgets`: the override where one
 * is set (`RERAIL_RR_DEADLINE_MS`, `RERAIL_RR_MEMORY_MB`), else the default; never below what the run had. An override
 * that holds no value it takes counts as none: the run would fail for it anyway.
 */
function configuredLimit(reason: "deadline" | "memory", budgets: RrBudgets): number {
  const had = reason === "memory" ? budgets.memoryBytes : budgets.deadlineMs;
  try {
    return Math.max(had, reason === "memory" ? rrMemoryBytes() : rrBudgets(budgets.deadlineMs).deadlineMs);
  } catch {
    return had;
  }
}

/** Whether the budget `stop`'s run passed is set higher since, in this process's environment: the person's fix. */
function budgetRaised(stop: KeptStop): boolean {
  return configuredLimit(stop.reason, stop.budgets) > stop.limit;
}

/**
 * The stop that keeps a run of `rules` over the checkout at `root` from being made; undefined where it may be made. A
 * stop whose budget was raised since, or whose rules' files changed, ends here.
 */
export function blockingStop(root: string, rules: RrRuleSet): BudgetStop | undefined {
  const all = stops();
  if (all.size === 0) return undefined;
  const key = setKey(root, rules);
  const stop = all.get(key);
  if (stop === undefined) return undefined;
  if (budgetRaised(stop) || filesDigest(root, rules) !== stop.files) {
    all.delete(key);
    changed();
    return undefined;
  }
  return view(stop);
}

/** The checkout at `root` recorded a check of `rules` as not checked because their set is stopped. */
export function skippedFor(root: string, rules: RrRuleSet): void {
  const stop = stops().get(setKey(root, rules));
  if (stop === undefined || stop.checkouts.includes(root)) return;
  stop.checkouts.push(root);
  stop.checkouts.sort();
  changed();
}

/**
 * A run of `rules` over the checkout at `root` passed a budget (`reason`, of `budgets`) at `now`: their set is turned
 * off for the repository until the person acts. Gives the stop, and whether the set was not stopped before.
 */
export function rememberStop(
  root: string,
  rules: RrRuleSet,
  reason: "deadline" | "memory",
  budgets: RrBudgets,
  now: number = Date.now(),
): { readonly stop: BudgetStop; readonly first: boolean } {
  const all = stops();
  const key = setKey(root, rules);
  const before = all.get(key);
  const stop: KeptStop = {
    key,
    repository: repositoryOf(root),
    ruleIds: [...(rules.ids ?? before?.ruleIds ?? [])],
    reason,
    budgets: { ...budgets },
    passedIn: root,
    since: before?.since ?? now,
    checkouts: [...new Set([...(before?.checkouts ?? []), root])].sort(),
    files: filesDigest(root, rules),
    limit: configuredLimit(reason, budgets),
  };
  all.set(key, stop);
  changed();
  return { stop: view(stop), first: before === undefined };
}

/** Whether every rule of `stop` was run by a cold run that completed since the stop. */
function ranSince(stop: KeptStop): boolean {
  return stop.ruleIds.every(id => (ran.get(ranKey(stop.repository, id)) ?? -Infinity) >= stop.since);
}

/**
 * A cold run of `rules` over the checkout at `root` completed at `now`: the set fits, so it is no longer stopped, and
 * none of its rules is shown as stopped by another set's older stop, which ends once none of its rules is left.
 * Whether its own set was stopped.
 */
export function clearStop(root: string, rules: RrRuleSet, now: number = Date.now()): boolean {
  const ids = rules.ids ?? [];
  const repository = repositoryOf(root);
  for (const id of ids) ran.set(ranKey(repository, id), now);
  const all = stops();
  const own = all.delete(setKey(root, rules));
  const touched = [...all].filter(([, stop]) => stop.repository === repository && stop.ruleIds.some(id => ids.includes(id)));
  for (const [key, stop] of touched) if (ranSince(stop)) all.delete(key);
  if (own || touched.length > 0) changed();
  return own;
}

/**
 * The person chose Try again: ends the stops of the repositories `repositories` (common Git folders) that carry rule
 * `ruleId`, or every one of theirs where none is named. The next check of each set runs it. How many ended.
 */
export function clearBudgetStops(repositories: ReadonlySet<string>, ruleId?: string): number {
  const all = stops();
  let cleared = 0;
  for (const [key, stop] of all) {
    if (!repositories.has(stop.repository) || (ruleId !== undefined && !stop.ruleIds.includes(ruleId))) continue;
    all.delete(key);
    cleared += 1;
  }
  if (cleared > 0) changed();
  return cleared;
}

/**
 * Every stop of the Rerail home, oldest first, each with only the rules no cold run of which completed since: what
 * the dashboard shows as rules turned off. A stop none of whose rules is left is not listed; one whose budget was set
 * higher since ends here, so a restarted daemon shows its rules as running before their next check runs them.
 */
export function budgetStops(): BudgetStop[] {
  const all = stops();
  const raised = [...all].filter(([, stop]) => budgetRaised(stop));
  for (const [key] of raised) all.delete(key);
  if (raised.length > 0) changed();
  return [...all.values()]
    .map(stop => ({ ...view(stop), ruleIds: stop.ruleIds.filter(id => (ran.get(ranKey(stop.repository, id)) ?? -Infinity) < stop.since) }))
    .filter(stop => stop.ruleIds.length > 0)
    .sort((a, b) => a.since - b.since);
}

/** Forgets every stop, the kept file included: for tests, which share this process. */
export function forgetBudgetStops(): void {
  if (kept !== undefined) rmSync(kept.path, { force: true });
  kept = undefined;
  ran.clear();
  version += 1;
}

function view({ key: _key, files: _files, limit: _limit, checkouts, ...rest }: KeptStop): BudgetStop {
  return { ...rest, checkouts: [...checkouts] };
}
