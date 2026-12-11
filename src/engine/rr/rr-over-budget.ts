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
 * A rule a cold run of any set ran since its stop, or that a later stop names, is no longer shown as turned off by it,
 * where that run held the same rule: its files' bytes and its values. A stop none of whose rules is left ends.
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
  /** The ids of the set's rules it still shows as turned off. */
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
  /** The set's rules it still shows as turned off, by id, each with what it was then (`ruleFingerprints`). */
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
 * Each rule of `rules` by id, with the digest of what it is: the bytes and values of each of its files. A run of a
 * rule releases it from a stop only where the stop held that same rule, so a worktree whose own copy of a rule differs
 * leaves the other checkouts' stop as it is.
 */
function ruleFingerprints(rules: RrRuleSet): Map<string, string> {
  if (rules.ids.length !== rules.policies.length) throw new Error(`a .rerail rule set names ${rules.ids.length} rules for ${rules.policies.length} rule files`);
  const parts = new Map<string, string[]>();
  rules.policies.forEach((path, index) => {
    const id = rules.ids[index]!;
    parts.set(id, [...(parts.get(id) ?? []), JSON.stringify([ruleFileSha256(path) ?? null, rules.options[path] ?? null])]);
  });
  return new Map([...parts].map(([id, files]) => [id, createHash("sha256").update(JSON.stringify(files.sort())).digest("hex")]));
}

/**
 * What identifies `rules` over the checkout at `root` in its repository: their files, those inside the checkout (its
 * own `.rerail/rules`) relative to it, so another worktree's copy of the same rule is the same rule, with the bytes of
 * each, so an edit or a pack update, or a worktree whose copy differs, is another set; and their values.
 */
function setKey(root: string, rules: RrRuleSet): string {
  const inside = (path: string): string => (path.startsWith(`${root}${sep}`) ? `.${sep}${relative(root, path)}` : path);
  const files = rules.policies.map(path => [inside(path), ruleFileSha256(path) ?? null]);
  const options = Object.entries(rules.options).map(([policy, values]) => [inside(policy), values]);
  return createHash("sha256").update(JSON.stringify([repositoryOf(root), files, options])).digest("hex");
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
function release(all: Map<string, KeptStop>, repository: string, held: ReadonlyMap<string, string>, except?: string): boolean {
  let any = false;
  for (const [key, stop] of all) {
    if (key === except || stop.repository !== repository) continue;
    const same = Object.keys(stop.rules).filter(id => stop.rules[id] === held.get(id));
    if (same.length === 0) continue;
    for (const id of same) delete stop.rules[id];
    if (Object.keys(stop.rules).length === 0) all.delete(key);
    any = true;
  }
  return any;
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
    rules: Object.fromEntries(ruleFingerprints(rules)),
    reason,
    budgets: { ...budgets },
    asked: asked ?? null,
    passedIn: root,
    since: before?.since ?? now,
    checkouts: [...new Set([...(before?.checkouts ?? []), root])].sort(),
    limit: configuredLimit(reason, asked ?? null, budgets),
  };
  all.set(key, stop);
  release(all, repository, ruleFingerprints(rules), key);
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
  if (release(all, repositoryOf(root), ruleFingerprints(rules)) || own) changed();
  return own;
}

/**
 * The person chose Try again: ends the stops `mine` names (those of one repository) that show rule `ruleId`, or every
 * one of them where none is named. The next check of each set runs it. How many ended.
 */
export function clearBudgetStops(mine: (stop: BudgetStop) => boolean, ruleId?: string): number {
  const all = stops();
  let cleared = 0;
  for (const [key, stop] of all) {
    if (!mine(view(stop)) || (ruleId !== undefined && !(ruleId in stop.rules))) continue;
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
  version += 1;
}

function view({ key: _key, asked: _asked, limit: _limit, checkouts, rules, ...rest }: KeptStop): BudgetStop {
  return { ...rest, ruleIds: Object.keys(rules), checkouts: [...checkouts] };
}
