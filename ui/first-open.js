/**
 * What the Overview and the pages in its place show, as pure functions of what the poll loaded: the repository's
 * first-open state (which banner, which empty block), the tiles' figures and the Most violations logged ranking.
 * Nothing here reads `data` or `ui`; `views/overview.js` passes in what it needs.
 */
import { CUSTOM_RULES, isCustomPack, isWorktreePack, violationOutcomes, violationsOf } from "./derive.js";
import { andList, fmt, plural } from "./format.js";

/**
 * @typedef {"no-repo" | "missing" | "not-set-up" | "stopped" | "no-packs" | "packs-no-session" | "mature"} FirstOpenState
 * @typedef {object} RepositoryFacts
 * @property {boolean} scoped         The URL names a repository or checkout.
 * @property {boolean} missing        The daemon does not know it.
 * @property {boolean} setUp          It has a configuration.
 * @property {boolean} stopped        Rerail is stopped where the page looks.
 * @property {number} ruleCount       Rules added to it, on or off (packs' and created by you).
 * @property {number} sessionsEver    Sessions recorded in it since install.
 */

/**
 * The repository's state, first match wins: no repository in the URL, one the daemon does not know, not set up,
 * stopped, no rule added (a design decision of #196: no banner, the empty block is the message), rules but no session yet
 * (the welcome banner), and sessions have run (no banner; the page is the answer).
 * @param {RepositoryFacts} facts
 * @returns {FirstOpenState}
 */
export function firstOpenState({ scoped, missing, setUp, stopped, ruleCount, sessionsEver }) {
  if (!scoped) return "no-repo";
  if (missing) return "missing";
  if (!setUp) return "not-set-up";
  if (stopped) return "stopped";
  if (ruleCount === 0) return "no-packs";
  if (sessionsEver === 0) return "packs-no-session";
  return "mature";
}

/**
 * The banner above the tiles: Start for a stopped repository, the welcome until it is dismissed for one whose rules
 * have not met a session yet, else none.
 * @param {FirstOpenState} state
 * @param {boolean} welcomeDismissed
 * @returns {"stopped" | "welcome" | null}
 */
export function bannerFor(state, welcomeDismissed) {
  if (state === "stopped") return "stopped";
  if (state === "packs-no-session" && !welcomeDismissed) return "welcome";
  return null;
}

/**
 * What the Overview shows under the tiles: the empty block for no rules, the one for rules that have met no session,
 * the one for a range without violations, or the two lists. A stopped repository shows what its data says.
 * @param {{ ruleCount: number, sessionsEver: number, topCount: number }} facts
 * @returns {"no-rules" | "no-sessions" | "no-violations" | "lists"}
 */
export function overviewBody({ ruleCount, sessionsEver, topCount }) {
  if (ruleCount === 0) return "no-rules";
  if (topCount > 0) return "lists";
  return sessionsEver === 0 ? "no-sessions" : "no-violations";
}

/**
 * Steers, for N violations (decision 0793): the steers that reached a coding agent in range, as the sessions' status
 * lines count them (`sessions.steers`; from an older daemon, the rules' `rerails`), and the violations they were for,
 * those a steer reached the agent for, declined ones included (`deliveredViolations`; from an older daemon, those
 * recorded on Steer). Steers are events, not violations: one violation steered at three edits is three steers, so the
 * steers can outnumber their violations. Unattributed violations steered no one. Unmeasured rules (conversation rules,
 * inactive code rules) record none.
 * @param {Record<string, { measured?: boolean, rerails?: number, violations?: number, distinctViolations?: number, loggedViolations?: number, declinedViolations?: number, declinedLoggedViolations?: number, deliveredViolations?: number, declinedDeliveredViolations?: number }>} activity
 * @param {{ steers?: number } | null | undefined} sessions
 * @returns {{ steers: number, violations: number }}
 */
export function steerTally(activity, sessions) {
  let rerails = 0, violations = 0;
  for (const a of Object.values(activity)) {
    if (a.measured === false) continue;
    rerails += a.rerails ?? 0;
    const { all, logged } = violationOutcomes(a);
    violations += Math.min(a.deliveredViolations ?? all - logged, all - logged);
  }
  return { steers: sessions?.steers ?? rerails, violations };
}

/**
 * The violations in range of rules no longer in the repository (`has` says which rules are in it): History by rule
 * lists them, and Most violations logged, which lists the repository's rules, cannot (#1426).
 * @param {Record<string, { measured?: boolean, violations?: number, distinctViolations?: number }>} activity
 * @param {(id: string) => boolean} has
 * @returns {{ rules: number, violations: number }}
 */
export function removedRuleTally(activity, has) {
  let rules = 0, violations = 0;
  for (const [id, a] of Object.entries(activity)) {
    if (a.measured === false || violationsOf(a) === 0 || has(id)) continue;
    rules += 1;
    violations += violationsOf(a);
  }
  return { rules, violations };
}

/**
 * What Most violations logged says of the violations it leaves out (`removedRuleTally`), so its counts and History by
 * rule's are not read as disagreeing; empty when it leaves none out. History by rule lists those rules.
 * @param {{ rules: number, violations: number }} tally
 */
export function removedRulesNote({ rules, violations }) {
  if (violations === 0) return "";
  const from = rules === 1 ? "a rule" : `${fmt(rules)} rules`;
  return `${fmt(violations)} more ${violations === 1 ? "is" : "are"} from ${from} no longer in this repo: View all lists ${rules === 1 ? "it" : "them"}.`;
}

/** How many rules Most violations logged lists. */
export const TOP_RULES = 10;

/**
 * The rules with violations in range, most first; ties by title, then id, so the order never shuffles between polls.
 * @template {{ id: string, title: string, fires: number }} R
 * @param {R[]} rules
 * @returns {R[]}
 */
export function topRules(rules, limit = TOP_RULES) {
  return rules.filter(r => r.fires > 0)
    .sort((a, b) => b.fires - a.fires || a.title.localeCompare(b.title) || a.id.localeCompare(b.id))
    .slice(0, limit);
}

/**
 * The Rules on tile's line: where the rules come from. Custom packs are counted apart from rule packs, as the menu
 * lists them: "in 13 rule packs, 2 custom packs and Custom rules".
 * @param {number} packCount  Rule packs added here with at least one rule, custom packs left out.
 * @param {number} mineCount  Custom rules here: the checkout's own and the ones kept on this computer.
 * @param {number} [customPackCount]  The repo's custom packs with at least one rule.
 */
export function rulesOnSource(packCount, mineCount, customPackCount = 0) {
  if (customPackCount > 0) {
    return `in ${andList([...(packCount > 0 ? [`${packCount} rule ${plural(packCount, "pack")}`] : []),
      `${customPackCount} custom ${plural(customPackCount, "pack")}`, ...(mineCount > 0 ? [CUSTOM_RULES] : [])])}`;
  }
  if (packCount > 0) return `in ${packCount} rule ${packCount === 1 ? "pack" : "packs"}${mineCount > 0 ? ` and ${CUSTOM_RULES}` : ""}`;
  return mineCount > 0 ? `all in ${CUSTOM_RULES}` : "no rules added yet";
}

/**
 * What the welcome counts: the rule packs added here, by name, as Rule packs in the menu lists them; the repo's custom
 * packs, which the menu lists under Custom; and whether the checkout's own rules (`.rerail/rules`) are here too.
 * Those are no pack's: the menu lists them in Custom rules.
 * @template {{ name: string; publisher: string }} P
 * @param {readonly P[]} packs
 * @returns {{ packs: P[]; customPacks: P[]; repoRules: boolean }}
 */
export function welcomeSources(packs) {
  const byName = (a, b) => a.name.localeCompare(b.name, undefined, { sensitivity: "base" });
  return {
    packs: packs.filter(pack => !isWorktreePack(pack) && !isCustomPack(pack)).sort(byName),
    customPacks: packs.filter(isCustomPack).sort(byName),
    repoRules: packs.some(isWorktreePack),
  };
}

/**
 * Where the welcome's button goes, and what it says: an added pack's page (with several, the first by name, as the
 * Rules on tile opens), else Custom rules when the repo has its own rules, else a custom pack when those are all
 * there is, else Add rule packs.
 * @param {{ packs: readonly { id: string; name: string }[]; customPacks?: readonly { id: string }[]; repoRules: boolean }} sources  `welcomeSources`' answer.
 * @returns {{ to: string; label: string }}
 */
export function welcomeButton({ packs, customPacks = [], repoRules }) {
  const [first] = packs;
  if (first !== undefined) return { to: `pack/${first.id}`, label: packs.length === 1 ? `View the ${first.name} pack` : "View one of the packs" };
  if (repoRules) return { to: "created", label: `See ${CUSTOM_RULES}` };
  const [custom] = customPacks;
  return custom !== undefined ? { to: `pack/${custom.id}`, label: customPacks.length === 1 ? "View the custom pack" : "View one of the custom packs" }
    : { to: "packs", label: "See your rule packs" };
}

/** Minutes an open session may stay silent and still read as in progress. */
export const LIVE_MINUTES = 30;

/**
 * An open session's state at `now`: "live" while heard from within {@link LIVE_MINUTES}, "stale" after (no end
 * recorded), `null` once it ended. Silence is measured from its newest event, else from its start.
 * @param {{ endedAt: number | null, startedAt: number, lastEventAt: number | null }} session
 * @param {number} now
 * @returns {"live" | "stale" | null}
 */
export function liveState(session, now) {
  if (session.endedAt !== null) return null;
  const last = session.lastEventAt ?? session.startedAt;
  return now - last <= LIVE_MINUTES * 60_000 ? "live" : "stale";
}
