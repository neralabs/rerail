/**
 * History by rule: which rules it lists (under its All · Log · Steered · Declined chips), which one it shows, and what it says
 * when there is nothing to list. `poll.js` reads `historyRuleId` to fetch that rule's violations in range.
 */
import { data, ui, sinceFor, titleOf, attachedPackOf, packDefinitionPending, packOfRule, packsAnswer } from "./state.js";
import { fmt } from "./format.js";
import { removedBy } from "./models/pack-updates.js";
import { CUSTOM_RULES, isFromPack, packOriginName, UNKNOWN_PACK_ORIGIN, violationOutcomes, violationsOf } from "./derive.js";

/**
 * History by rule's chips: the `ui.histOutcome` value and its label. The hash keeps `?outcome=logged` for Log.
 */
export const OUTCOME_CHIPS = [["all", "All"], ["logged", "Log"], ["steered", "Steered"], ["declined", "Declined"]];

/**
 * Rule `id`'s violations in the range by outcome (`violationOutcomes`; "logged" is Log). Zeros for a
 * rule the range has no activity for, or one not measured.
 * @returns {{ all: number, logged: number, steered: number, unsent: number, declined: number }}
 */
export function outcomesOf(id) {
  const a = data.activity[id];
  return a === undefined || a.measured === false ? { all: 0, logged: 0, steered: 0, unsent: 0, declined: 0 } : violationOutcomes(a);
}

/** Rule `id`'s violations in the range that `outcome` counts (`outcomesOf`); every one for "all". */
export function inRange(id, outcome = "all") {
  return outcomesOf(id)[outcome];
}

/**
 * Rule `id`'s violations in the range from changes no agent claimed: in none of its outcomes, shown beside them.
 * Zero for a rule not measured, or an answer from before attribution.
 */
export function unattributedOf(id) {
  const a = data.activity[id];
  return a === undefined || a.measured === false ? 0 : a.unattributedViolations ?? 0;
}

/** All and the separate Unattributed list need no outcome filter. */
export const findingsOutcome = () => (ui.histOutcome === "all" || ui.histAttribution !== null ? null : ui.histOutcome);

/** The rule and filter of the rows that can be shown in the detail. */
export function findingsOwner(id) {
  const filter = ui.histAttribution ?? findingsOutcome();
  return filter === null ? id : `${id}\u0000${filter}`;
}

/** A row's title: the stored rule's, else (a rule no longer here) the name Rerail's update record keeps for a rule it removed, else its id. */
export const historyTitle = id => {
  const stored = data.rules.get(id);
  return stored ? titleOf(stored) : removedBy(id)?.rule.title ?? id;
};

/** Pack origin label for a pack rule; empty while its pack definition is pending. */
function packRuleOrigin(stored) {
  const pack = attachedPackOf(stored) ?? packOfRule(stored);
  if (pack !== undefined) return packOriginName(pack);
  return packDefinitionPending(stored) || packsAnswer() === null ? "" : UNKNOWN_PACK_ORIGIN;
}

/** Where a rule comes from, as its list row and heading read: its rule pack (with a third party's publisher), else Custom rules. */
export function historyOrigin(id) {
  const stored = data.rules.get(id);
  if (!stored) return "No longer in this repo";
  return isFromPack(stored) ? packRuleOrigin(stored) : CUSTOM_RULES;
}

/** The listed rules the search box lets through: `query` (trimmed, any case) in the title, the id or the pack. */
export function filterRanked(ranked, query) {
  const q = query.trim().toLowerCase();
  if (q === "") return ranked;
  return ranked.filter(r => [r.title, r.id, r.origin].some(text => text.toLowerCase().includes(q)));
}

/**
 * The rules History lists: every rule with a violation in the range that `outcome` counts, most first, ties by title.
 * All also lists a rule whose only violations in range are unattributed, below those with counted ones. Each row also
 * carries how many of its violations the coding agent declined (`declined`) and how many no agent claimed
 * (`unattributed`), shown whatever the chip. Rules no longer here still list (their violations stay in history) under
 * their id.
 */
export function rankedRules(outcome = ui.histOutcome) {
  return Object.keys(data.activity)
    .filter(id => inRange(id, outcome) > 0 || (outcome === "all" && unattributedOf(id) > 0))
    .map(id => ({
      id, title: historyTitle(id), origin: historyOrigin(id), count: inRange(id, outcome), declined: inRange(id, "declined"),
      unattributed: unattributedOf(id),
    }))
    .sort((a, b) => b.count - a.count || b.unattributed - a.unattributed || a.title.localeCompare(b.title) || a.id.localeCompare(b.id));
}

/**
 * The rule History shows: the one chosen (a `?rule=` link, a click), whether or not it has violations in the range;
 * else the top of the list; `null` when the list is empty.
 */
export function historyRuleId(ranked = rankedRules()) {
  return ui.actRule ?? ranked[0]?.id ?? null;
}

/** Sessions since install, from whichever activity answer covers all time; `null` until it is in. */
function sessionsSinceInstall() {
  return sinceFor() === 0 ? data.activitySessions : data.activityAllSessions;
}

/**
 * What History shows when no rule has a violation in the range (whatever the chip), or `null` when some does:
 * - `nothingInRange`: violations exist, none in the range, whether or not any rule is on now;
 * - `noRules`: no rule is on, so there can be no violations;
 * - `noSessions`: rules are on, but no coding agent session ran yet;
 * - `noViolations` (`sessions`: the sessions started): sessions ran and Rerail never saw one.
 */
export function historyEmpty(ranked = rankedRules("all")) {
  if (ranked.length > 0) return null;
  const everLogged = (sessionsSinceInstall()?.withViolations ?? 0) > 0
    || Object.values(sinceFor() === 0 ? data.activity : data.activityAll)
      .some(a => a.measured !== false && (violationsOf(a) > 0 || (a.unattributedViolations ?? 0) > 0));
  if (everLogged) return { kind: "nothingInRange" };
  if (![...data.rules.values()].some(stored => stored.enabled)) return { kind: "noRules" };
  const sessions = sessionsSinceInstall()?.started ?? 0;
  return sessions === 0 ? { kind: "noSessions" } : { kind: "noViolations", sessions };
}

/**
 * How one steer of a violation went: Declined (a note answered it), Steered (it reached the agent), else Not sent.
 * @param {{ delivered?: boolean, declinedReasons?: readonly string[] }} steer
 * @returns {"declined" | "steered" | "unsent"}
 */
export const steerOutcome = steer => ((steer.declinedReasons?.length ?? 0) > 0 ? "declined" : steer.delivered === false ? "unsent" : "steered");

/**
 * A violation's steers as its History row sums them (decision 0793: one violation, found again, can be steered more
 * than once): "Steered 2× · declined 1×". A declined steer reached the agent, so it counts as steered too. Empty for a
 * violation steered at most once, whose outcome and the agent's reasons say it all.
 * @param {ReadonlyArray<{ delivered?: boolean, declinedReasons?: readonly string[] }>} steers
 */
export function steerSummary(steers) {
  if (steers.length < 2) return "";
  const count = outcome => steers.filter(steer => steerOutcome(steer) === outcome).length;
  const declined = count("declined"), unsent = count("unsent"), reached = steers.length - unsent;
  const parts = [[reached, "steered"], [declined, "declined"], [unsent, "not sent"]].filter(([n]) => n > 0).map(([n, word]) => `${word} ${n}×`);
  const text = parts.join(" · ");
  return text.charAt(0).toUpperCase() + text.slice(1);
}

/** "seen 3 times" for a violation more than one check saw, else empty: a check again adds no violation (decision 0793). */
export const foundLabel = findings => ((findings ?? 1) > 1 ? `seen ${fmt(findings)} times` : "");
