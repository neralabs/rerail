/**
 * What the pack pages (`#pack/<id>`, `#created`), the catalog (`#packs`) and the pack sheet derive from the rules and
 * packs the page holds: a page's rules as filtered and sorted, the whole-pack switch's state, the catalog's kinds,
 * order and the packs suggested for the repository, the sheet's rules, and what adding a pack turns on. Nothing here
 * touches the DOM.
 */
import { categoryLabel, IN_REPO, isLog, isRunning, ON_COMPUTER, RISK_LABELS } from "./derive.js";
import { activityOf, dimensionsOf, fires, isAttached, isRepoRule, matches, RISK_FILTER, rulesAnswer, ruleSections, titleOf, ui, WHERE_COMPUTER, WHERE_REPO } from "./state.js";

/** The Filter select of a pack page: `ui.filter` values `matches()` reads. */
export const PAGE_FILTERS = [["all", "All rules"], ["on", "On"], ["steer", "Steer"], ["log", "Log only"], ["off", "Off"], ["fired", "Has violations"]];
/**
 * The Filter select's risk choices for a page's `rules`: one `risk:<risk>` per risk their packs give at least one of
 * them, in the risks' order, with how many rules have it. None when no rule on the page has dimensions.
 */
export function pageRiskFilters(rules) {
  const counts = new Map();
  for (const r of rules) {
    const risk = dimensionsOf(r)?.risk;
    if (risk !== undefined) counts.set(risk, (counts.get(risk) ?? 0) + 1);
  }
  return RISK_LABELS.filter(([risk]) => counts.has(risk)).map(([risk, label]) => [`${RISK_FILTER}${risk}`, `${label} (${counts.get(risk)})`]);
}
/**
 * The Filter select's choices for where a page's `rules` live, with how many live there: In the repo and On this
 * computer. None unless the page has rules in both places (only Custom rules can): a choice that keeps every rule, or
 * none, tells nothing.
 */
export function pageWhereFilters(rules) {
  const repo = rules.filter(isRepoRule).length, computer = rules.length - repo;
  return repo > 0 && computer > 0 ? [[WHERE_REPO, `${IN_REPO} (${repo})`], [WHERE_COMPUTER, `${ON_COMPUTER} (${computer})`]] : [];
}
/** The Sort select of a pack page: `ui.sort` values `sortPageRules` reads. */
export const PAGE_SORTS = [["violations", "Most violations logged"], ["recent", "Most recent violations logged"], ["newest", "Newest first"], ["az", "A to Z"]];

/** The rule list section a pack page shows: Custom rules, or the pack's. */
export const pageKey = (view, packId) => (view === "created" ? "mine" : `pack:${packId}`);

/** Every rule of a page's section (`pageKey`); `null` when the section is not here (the pack is not added). */
export function pageRules(key) {
  const section = ruleSections().find(s => s.key === key);
  return section === undefined ? null : section.groups.flatMap(g => g.all);
}

const byTitle = (a, b) => titleOf(a).localeCompare(titleOf(b));

/**
 * `rules` in the order `sort` names: most violations logged in range, the most recent violation first, the rule added
 * here most recently first (rules without a date last), or A to Z. Ties go A to Z.
 */
export function sortPageRules(rules, sort) {
  const c = [...rules];
  switch (sort) {
    case "az": return c.sort(byTitle);
    case "recent": return c.sort((a, b) => (activityOf(b.rule.id).lastSeenAt ?? 0) - (activityOf(a.rule.id).lastSeenAt ?? 0) || byTitle(a, b));
    case "newest": return c.sort((a, b) => (b.addedAt ?? -Infinity) - (a.addedAt ?? -Infinity) || byTitle(a, b));
    default: return c.sort((a, b) => fires(b.rule.id) - fires(a.rule.id) || byTitle(a, b));
  }
}

/** The rows a page shows: its rules the search and Filter let through, in the Sort's order. */
export const shownRules = rules => sortPageRules(rules.filter(matches), ui.sort);

/** How many of `rules` run (switched on, with options that apply): the page's "x of y on", as the sidebar counts. */
export const runningOf = rules => rules.filter(isRunning).length;

/**
 * The whole-pack switch over `rules`: how many are switched on, of how many, and its `aria-checked`: "true" when every
 * one is on, "mixed" when some are, "false" when none is (or there are none).
 */
export function packSwitch(rules) {
  const on = rules.filter(r => r.enabled).length, total = rules.length;
  return { on, total, state: total > 0 && on === total ? "true" : on > 0 ? "mixed" : "false" };
}

/** The counts line under a page's name: how many of `rules` steer, log only and are off ("6 steer · 15 log only"). */
export function enforcementCounts(rules) {
  const running = rules.filter(isRunning), log = running.filter(isLog).length, steer = running.length - log, off = rules.length - running.length;
  return [[steer, "steer"], [log, "log only"], [off, "off"]].filter(([n]) => n > 0).map(([n, word]) => `${n.toLocaleString("en-US")} ${word}`).join(" · ");
}

/** What a click on the whole-pack switch sets: off or mixed turns the rest on; on turns them all off. */
export const switchTurnsOn = state => state !== "true";

/* ---------- the catalog ---------- */

/** The catalog's kind chips: All, then each category the packs have, languages first, then frameworks. */
const KIND_ORDER = ["language", "framework", "repository"];
export function catalogKinds(packs) {
  const present = [...new Set(packs.map(p => p.category))]
    .sort((a, b) => (KIND_ORDER.indexOf(a) + 1 || 99) - (KIND_ORDER.indexOf(b) + 1 || 99) || a.localeCompare(b));
  return [["all", "All"], ...present.map(c => [c, categoryLabel(c) || c])];
}

/** The packs of kind `kind` ("all": every one): the installed ones, then those only published, each alphabetical by name. */
export function catalogPacks(packs, kind) {
  return packs.filter(p => kind === "all" || p.category === kind)
    .sort((a, b) => Number(a.published === true) - Number(b.published === true) || a.name.localeCompare(b.name, undefined, { sensitivity: "base" }));
}

/**
 * Every pack the catalog lists: the installed ones (`GET /api/rule-packs`), then each pack `published` lists
 * (`GET /api/rule-packs/published`) that is not installed, marked `published: true`. A pack installed since the list was
 * read is the installed one. While the installed list is pending (`installed === null`), nothing from `published` is
 * marked not installed: it could already be installed on this computer.
 */
export function catalogEntries(installed, published) {
  if (installed === null) return [];
  const ids = new Set(installed.map(p => p.id));
  return [...installed, ...(published?.packs ?? []).filter(p => !ids.has(p.id)).map(p => ({ ...p, published: true }))];
}

/**
 * What the catalog splits on: the recommendations of the installed packs, and each published pack of `entries` that fits
 * this repository; `null` while neither is read.
 */
export function catalogSuggestions(recommendations, entries) {
  const fitting = entries.filter(p => p.published && p.reason !== undefined).map(p => ({ packId: p.id, reason: p.reason }));
  return recommendations === null && fitting.length === 0 ? null : [...(recommendations ?? []), ...fitting];
}

/** The command that installs published pack `pack` at its version: one of Rerail's own by its id, any other by its package. */
export const installCommand = pack =>
  `rerail packs add ${pack.packageName === `@neralabs/rerail-pack-${pack.id}` ? pack.id : pack.packageName}@${pack.version}`;

/**
 * Why Rerail suggested pack `packId` for this repository, from `GET /api/rule-packs/recommendations` (`""` when it gave
 * no reason), or `null` when it did not suggest it or the recommendations are not read yet.
 */
export function suggestedReason(recommendations, packId) {
  const pick = (recommendations ?? []).find(r => r.packId === packId);
  return pick === undefined ? null : pick.reason ?? "";
}

/**
 * The catalog's packs in two groups, the ones the recommendations suggest for this repository first, each group in
 * the order given; `null` while the recommendations are not read or suggest no pack, when the catalog is one list.
 */
export function suggestedSplit(packs, recommendations) {
  if (!recommendations?.length) return null;
  const picked = new Set(recommendations.map(r => r.packId));
  return { suggested: packs.filter(p => picked.has(p.id)), others: packs.filter(p => !picked.has(p.id)) };
}

/**
 * The button on the suggested packs: the ones installed and not added yet, added in one click, as `{ packs, label }`.
 * "Add all 5" while none is added, "Add the other 3" once some are; `null` with one left, or none, since one has its
 * own Add pack. A pack only published on npm is installed first, so it is not counted.
 */
export function suggestedAddition(suggested) {
  if (rulesAnswer() === null) return null;
  const packs = suggested.filter(pack => !pack.published && !isAttached(pack));
  if (packs.length < 2) return null;
  return { packs, label: suggested.some(isAttached) ? `Add the other ${packs.length}` : `Add all ${packs.length}` };
}

/** A pack sheet gets a filter box once its pack has more rules than this. */
export const SHEET_FILTER_AT = 30;

/** A pack sheet's rows: the pack's rules whose title or id holds `query`, A to Z. */
export function sheetRules(pack, query) {
  const q = query.trim().toLowerCase();
  return pack.rules.filter(r => q === "" || `${r.title} ${r.id}`.toLowerCase().includes(q))
    .sort((a, b) => a.title.localeCompare(b.title));
}

/** A sheet's rows for a pack not added yet, by how each starts once it is: on, then off, each in the order given. */
export const startGroups = rows => ({ on: rows.filter(r => r.on), off: rows.filter(r => !r.on) });

/** The sentence for the `rules` a pack starts on that Rerail keeps but does not run for `code`, `why`; `null` for none. */
function startsOnNotRunning(rules, code, why) {
  const n = rules.filter(r => r.on && r.inactive?.code === code).length;
  if (n === 0) return null;
  return `${n === 1 ? "One it starts on doesn’t" : `${n} it starts on don’t`} run ${why}.`;
}

/**
 * What an added `pack` turns on: its rules, but not the opt-in ones the pack starts off; and of those it starts on, how
 * many this Rerail no longer runs as the pack writes them (`reads-left-out-token`), which its next version runs again,
 * and how many are conversation rules while the daemon runs without them (`experimental-off`).
 */
export function addedRulesText(pack) {
  const rules = pack?.rules ?? [];
  const off = rules.filter(r => !r.on).length;
  return [
    off === 0 ? "Its rules are on." : `${off} of its rules start off; turn them on from its page.`,
    startsOnNotRunning(rules, "reads-left-out-token", "on this Rerail until the pack’s next version"),
    startsOnNotRunning(rules, "experimental-off", "while conversation rules are off"),
  ].filter(sentence => sentence !== null).join(" ");
}
