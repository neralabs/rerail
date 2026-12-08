/**
 * The `.rerail` rule sets whose first run over a checkout passed its deadline or its memory budget in this process,
 * by repository (its common Git folder) (decision 0781). A repository's worktrees hold nearly the same files, so a
 * first run that did not fit in one checkout does not fit in the next worktree either, and each would hold the
 * pool's turn for its whole budget for the same end. A first run of a set known here is not made in any checkout of
 * the repository: its checks are recorded as not checked, saying why. Kept for the process's life: rules that change
 * are another set, which runs again, and a daemon started again tries each set once more.
 */
import { relative, sep } from "node:path";
import { filePlacementInputs } from "../catalog/checkouts/git-placement.js";
import type { RrRuleSet } from "./rr-checkout-session.js";

/** Why each set's first run did not fit, by repository and set (`overBudgetKey`). */
const known = new Map<string, string>();

/** The repository of the checkout at `root`: its common Git folder, read from its `.git` entry; the checkout itself outside Git. */
export function repositoryOf(root: string): string {
  return filePlacementInputs(root)?.realCommon ?? root;
}

/**
 * What identifies `rules` over the checkout at `root` in its repository: their files, those inside the checkout (its
 * own `.rerail/rules`) relative to it, so another worktree's copy of the same rule is the same rule, and their values.
 */
function overBudgetKey(root: string, rules: RrRuleSet): string {
  const inside = (path: string): string => (path.startsWith(`${root}${sep}`) ? `.${sep}${relative(root, path)}` : path);
  const options = Object.entries(rules.options).map(([policy, values]) => [inside(policy), values]);
  return JSON.stringify([repositoryOf(root), rules.policies.map(inside), options]);
}

/** Why a first run of `rules` over the checkout at `root` is not made: one over another checkout of its repository passed a budget. */
export function knownOverBudget(root: string, rules: RrRuleSet): string | undefined {
  return known.get(overBudgetKey(root, rules));
}

/**
 * The first run of `rules` over the checkout at `root` passed a budget, as `why` says: no checkout of its repository
 * makes that run again in this process. Whether the repository did not know it yet.
 */
export function rememberOverBudget(root: string, rules: RrRuleSet, why: string): boolean {
  const key = overBudgetKey(root, rules);
  if (known.has(key)) return false;
  known.set(key, why);
  return true;
}
