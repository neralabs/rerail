/**
 * What a rule list shows beside its rules: the labels on a rule's second line (its risk as a chip; the same chips,
 * counted, under a pack on Add rule packs), the rule table's
 * rows that are not rules (`tableRows` in models/rule-search.js: a heading before each place's results on Search, Search's
 * start, and under a narrowed page the matches the other packs hold), and on a language pack's page the line that
 * counts the rules for its language that live elsewhere.
 */
import { h, icon, setAttr, setContent } from "../dom.js";
import { fmt, plural } from "../format.js";
import { riskLabel, RISK_LABELS } from "../derive.js";
import { dimensionsOf, repoName, rulesArray } from "../state.js";
import { alsoRules, byHomeCount, choices, draft, draftCount, draftOn, foundByTags, homePack, languageName, packLanguage, recentSearches, someNames } from "../models/rule-search.js";
import { paintChoices, riskMark } from "./rule-controls.js";

/** What goes wrong when a rule of each risk is broken, in a line (docs/rule-dimensions.md). */
const RISK_SAYS = {
  security: "Someone can read, change or run what they should not: injection, missing auth, secrets, exposed data.",
  "data-safety": "Stored data is lost, corrupted, duplicated or left inconsistent.",
  availability: "The app goes down, blocks or fails to deploy.",
  correctness: "A wrong result or broken behaviour, with no data lost.",
  performance: "Needless work or cost: queries in loops, re-renders, unbounded reads.",
  maintainability: "Code that is harder to change safely.",
  "test-quality": "Tests that pass without checking what they claim.",
};
const SEVERITY = { critical: "Critical", high: "High", medium: "Medium", low: "Low" };

/**
 * A rule's risk as a chip, on its row and in its details: a label, not a control (the filters are above the list). Its hover says what goes wrong,
 * then the severity, layer and hazard. The severity is not on the row: "critical" on a rule reads as something wrong
 * with it now.
 */
export function riskChip(dimensions) {
  const severity = SEVERITY[dimensions.severity] ?? dimensions.severity;
  const more = [`Severity: ${severity}`, `Layer: ${dimensions.layer}`, ...(dimensions.hazard ? [`Hazard: ${dimensions.hazard}`] : [])].join(" · ");
  return h("span.badge.rchip", { title: `${RISK_SAYS[dimensions.risk] ?? ""} ${more}.`.trim() }, ...riskMark(dimensions.risk, riskLabel(dimensions.risk)));
}

/**
 * The labels at the start of a rule's second line, into `span`: its risk, when its pack gives it one. A rule's tags
 * are not on its row (a rule could have many, and the Tag filter is one click away), with one exception: when the
 * typed word found the rule by a tag alone, the row names that tag, so it says why it is listed.
 */
export function rowLabels(span, stored) {
  const dimensions = dimensionsOf(stored);
  // A tag with the same name as the rule's risk is not said twice.
  const found = foundByTags(stored).filter(tag => tag !== (dimensions ? riskLabel(dimensions.risk) : null));
  setAttr(span, "hidden", dimensions === undefined && found.length === 0);
  setContent(span, JSON.stringify([dimensions, found]), () => [
    dimensions === undefined ? null : riskChip(dimensions),
    ...found.map(tag => h("span.foundby", { title: `Found by its tag, ${tag}. The Tag filter lists every tag.` }, `Tag: ${tag}`)),
  ]);
}

/**
 * Under a pack on Add rule packs: the risks its rules protect against and how many rules have each, counted from the
 * rules' own dimensions. A pack whose rules have no risk shows nothing; nor does a pack that is only published, whose
 * rules the page does not hold, until the published list carries the counts (`pack.risks`).
 */
export function packRisks(pack) {
  const counts = new Map(Object.entries(pack.risks ?? {}));
  for (const rule of pack.rules ?? []) if (rule.dimensions) counts.set(rule.dimensions.risk, (counts.get(rule.dimensions.risk) ?? 0) + 1);
  const risks = RISK_LABELS.filter(([risk]) => counts.has(risk));
  if (risks.length === 0) return null;
  const withRisk = risks.reduce((sum, [risk]) => sum + counts.get(risk), 0), total = pack.rules?.length ?? pack.ruleCount ?? withRisk;
  return h("span.packrisks", { title: `What ${pack.name}’s rules protect against. ${fmt(withRisk)} of its ${fmt(total)} rules have a risk.` },
    risks.map(([risk, label]) => h("span.badge.rchip", { title: RISK_SAYS[risk] }, ...riskMark(risk, label), h("span.c", null, fmt(counts.get(risk))))));
}

/* ---------- the rule table's rows that are not rules ---------- */

/** How many of the repository's rules have a risk, as a line: searching by risk reaches only those. */
function riskReach() {
  const all = rulesArray(), withRisk = all.filter(stored => dimensionsOf(stored) !== undefined).length;
  return `${fmt(withRisk)} of ${fmt(all.length)} rules have a risk so far.`;
}

/**
 * Search's start, before anything is asked: it lists no rule. The words searched last are offered again, and the
 * filters' choices are on the page itself as tick boxes, one filter a column, to pick several; "Show N rules" then
 * lists them. The count on the button and beside each choice follows the ticks. A typed word searches at once.
 */
function startRow(item) {
  const base = rulesArray(), groups = choices(base, draft);
  const on = draftOn(), n = on ? draftCount(base) : 0;
  // One filter's choices under its name; nothing when it has none to offer.
  const part = (label, key, ...more) => {
    if (groups[key].every(([, options]) => options.length === 0)) return [];
    const list = h("div.flist");
    paintChoices(list, key, groups[key], draft[key], "data-fdraft");
    return [h("h4", null, label), list, ...more];
  };
  // One filter a column, in the menus' order; the two short ones, Source and State, share the last.
  const column = (...parts) => (parts.flat().length === 0 ? null : h("section.sstartcol", null, ...parts));
  const recent = item.recent === "" ? [] : item.recent.split("|");
  return h("div.sstart", null,
    h("b", null, `Search ${fmt(item.total)} rules in ${repoName() || "this repo"}.`),
    // Recent searches; on a first visit there are none, and the line gives one plain example in their place.
    recent.length > 0
      ? h("p.sstartwords", null, h("span", null, "Type a rule’s name or id above. Recent searches:"),
        ...recent.map(word => h("button.badge.chiplink", { "data-act": "sword", "data-i": word, title: `Search “${word}” again` }, word)))
      : h("p", null, "Type a rule’s name, its id, or a word such as “timeout” above. Your recent searches will show here."),
    h("p", null, "Or tick what you are looking for, then show the rules."),
    h("div.sstartcols", null,
      column(part("Language or framework", "pack")),
      column(part("Risk", "risk", h("p.freach", null, riskReach()))),
      column(part("Tag", "tag")),
      column(part("Source", "source"), part("State", "state"))),
    h("div.sstartfoot", null,
      h("button.btn.solid", { "data-act": "sshow", ...(n === 0 ? { disabled: "" } : {}) }, !on ? "Show rules" : n === 0 ? "No rule matches" : `Show ${fmt(n)} ${plural(n, "rule")}`),
      on ? h("button.btn.sm.ghost.link", { "data-act": "sdraftclear", title: "Untick everything" }, "Clear") : h("span.sstartnote", null, "Tick one or more to start.")));
}

const ROWS = {
  start: startRow,
  // A place's heading in Search: its name opens it, where its rules are managed. It opens with no filter: Search's
  // filters stay on Search.
  group: item => h("div.grouprow", null,
    h("button.rslink.grouplink", { "data-act": "nav", "data-i": item.hash, title: `Open ${item.label}` }, item.label, icon("forward", 11)),
    h("span", null, `${item.kind ? `${item.kind} · ` : ""}${fmt(item.n)} ${plural(item.n, "rule")} · ${fmt(item.on)} on`)),
  // Under a narrowed page: the matches the other places hold, and the way to them.
  elsewhere: item => h("div.morerow", null,
    h("span", null, item.none ? `No match on this page. ${fmt(item.n)} ${plural(item.n, "match", "matches")} ${item.where}: ${someNames(item.names)}. `
      : `${fmt(item.n)} more ${plural(item.n, "match", "matches")} ${item.where}: ${someNames(item.names)}. `),
    h("button.rslink", { "data-act": "searchall" }, "Search all packs")),
};
/** What an extra row shows, as text: the row is drawn again when it changes. */
const rowKey = item => JSON.stringify(item);

/** An extra row of the rule table (`item.extra` names its kind). */
export function extraRow(item) {
  const el = ROWS[item.extra](item);
  el._key = rowKey(item);
  return el;
}
export function updateExtraRow(el, item) {
  const key = rowKey(item);
  if (el._key === key) return;
  const fresh = ROWS[item.extra](item);
  // A tick on the start draws it again with new counts: the keyboard stays on the box that was ticked.
  const held = el.contains(document.activeElement) ? document.activeElement.getAttribute("data-fdraft") : null;
  el.className = fresh.className;
  el.replaceChildren(...fresh.childNodes);
  el._key = key;
  if (held) el.querySelector(`[data-fdraft="${CSS.escape(held)}"]`)?.focus();
}

/* ---------- a language pack's page ---------- */

/**
 * Under what a language's pack covers (`line`, a paragraph of the page's heading), while other places hold rules for
 * its language: how many, where, and the way to them, which is Search with that language ticked. Hidden for any other
 * page.
 */
export function alsoLine(line, pack) {
  const rules = pack ? alsoRules(pack) : [];
  setAttr(line, "hidden", rules.length === 0);
  if (rules.length === 0) return;
  const names = byHomeCount(rules);
  const where = rules.some(stored => homePack(stored) === undefined) ? "in other packs and Custom rules" : names.length === 1 ? "in another pack" : "in other packs";
  setContent(line, JSON.stringify([pack.id, names]), () => [
    `${fmt(rules.length)} more ${plural(rules.length, "rule")} ${rules.length === 1 ? "affects" : "affect"} ${languageName(packLanguage(pack))} code, ${where}: ${someNames(names)}. `,
    h("button.rslink", { "data-act": "seealso", "data-i": pack.id }, rules.length === 1 ? "See it" : "See them"),
  ]);
}
