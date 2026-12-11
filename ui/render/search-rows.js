/**
 * What a rule list shows beside its rules: the labels on a rule's second line (its risk as a chip; the same chips,
 * counted, under a pack on Add rule packs), the rule table's rows that are not rules (`tableRows` in
 * models/rule-search.js: a heading before each place's rules on Search and on a language's page, a heading before
 * each section of a pack's page, the line that lists the rest of a folded place, and under a narrowed page the
 * matches the other packs hold), and on a language pack's page the line that counts the rules for its language that
 * live elsewhere.
 */
import { h, icon, setAttr, setContent } from "../dom.js";
import { fmt, plural } from "../format.js";
import { isCustomPack, riskLabel, RISK_LABELS, tagLabel } from "../derive.js";
import { dimensionsOf, packById } from "../state.js";
import { alsoRules, byHomeCount, foundByTags, homePack, packLanguage, someNames } from "../models/rule-search.js";
import { languageName } from "../models/languages.js";
import { packIcon } from "./pack-panel.js";
import { riskMark } from "./rule-controls.js";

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
  const found = foundByTags(stored).map(tagLabel).filter(label => label !== (dimensions ? riskLabel(dimensions.risk) : null));
  setAttr(span, "hidden", dimensions === undefined && found.length === 0);
  setContent(span, JSON.stringify([dimensions, found]), () => [
    dimensions === undefined ? null : riskChip(dimensions),
    ...found.map(label => h("span.foundby", { title: `Found by its tag, ${label}. The Tag filter lists every tag.` }, `Tag: ${label}`)),
  ]);
}

/**
 * Under a pack on Add rule packs: the risks its rules protect against and how many rules have each, counted from the
 * rules' own dimensions, or for a pack that is only published, whose rules the page does not hold, from the counts the
 * published list carries (`pack.risks`). A pack whose rules have no risk shows nothing.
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

/** A place's own numbers in its heading, then how many of its rules are listed here when that is fewer. */
const totals = item => `${fmt(item.on)} of ${fmt(item.n)} ${plural(item.n, "rule")} on${item.fired > 0 ? ` · ${fmt(item.fired)} ${plural(item.fired, "violation")} logged` : ""}${item.shown < item.n ? ` · ${fmt(item.shown)} shown` : ""}`;

const ROWS = {
  // A place's heading on Search and on a language's page, a row of its own so the way into a pack is plain to see:
  // its icon and name, what it is, its numbers, and "Open pack" at the right. The pack opens with no filter: the
  // filters of the page it was opened from stay on that page.
  group: item => {
    const pack = packById(item.key);
    return h("div.grouprow", null,
      pack === undefined ? icon("pencil", 14) : isCustomPack(pack) ? icon("folder", 14) : packIcon(pack),
      h("b.gname", null, item.name),
      h("span.gmeta", null, `${item.kind ? `${item.kind} · ` : ""}${totals(item)}`),
      h("button.btn.sm.ghost.gopen", { "data-act": "nav", "data-i": item.hash, title: pack === undefined ? `Open ${item.label}` : `Open ${item.name}: every rule, and how the pack runs` },
        pack === undefined ? `Open ${item.label}` : "Open pack", icon("forward", 11)));
  },
  // A section's heading on a pack's page: the name the pack files these rules under, and the section's numbers.
  section: item => h("div.grouprow.sectionrow", null, h("b.gname", null, item.label), h("span.gmeta", null, totals(item))),
  // The rest of a place's rules, folded while the list is long.
  rest: item => h("div.morerow.restrow", null,
    h("button.rslink", { "data-act": "fopen", "data-i": item.key, title: `List every rule in ${item.label} here` },
      `Show all ${fmt(item.n)} ${item.part ? "of these rules" : "rules"} in ${item.label}`)),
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
  el.className = fresh.className;
  el.replaceChildren(...fresh.childNodes);
  el._key = key;
}

/* ---------- a language pack's page ---------- */

/**
 * Under what a language's pack covers (`line`, a paragraph of the page's heading), while other places hold rules for
 * its language: how many, where, and the way to them, which is the language's page. Hidden for any other page.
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
