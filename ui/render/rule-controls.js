/**
 * The controls over a rule list (a pack's page, Custom rules and Search rules): the search box, with an X while it
 * holds a word; then the filters as menus of tick boxes (Language or framework and Source on Search only, Risk, Tag,
 * State), with Sort and a slot at the right end of their row (the page's whole-pack switch, on the On/off column);
 * then one line that says what is applied: how many rules are shown, the typed word and each tick as a pill that
 * removes it, and Clear all. They set `ui.query`, `ui.sort` and the page's `criteria` (models/rule-search.js), which
 * `shownRules` (pack-model.js) reads. A view that shows them spreads `ruleControlActions` into its actions and passes
 * its input and change events to `ruleControlInput`/`ruleControlChange`.
 */
import { h, icon, setAttr, setClass, setContent, setText, searchIcon } from "../dom.js";
import { fmt, plural } from "../format.js";
import { RISK_LABELS } from "../derive.js";
import { ui, rulesArray } from "../state.js";
import { go, invalidate } from "../shell.js";
import { PAGE_SORTS } from "../pack-model.js";
import { applied, carryToSearch, choices, clearCriteria, clearDraft, criteria, draft, matches, onSearch, rememberSearch, showDraft, sourcesHere, starting, tick } from "../models/rule-search.js";

const RISKS = new Set(RISK_LABELS.map(([risk]) => risk));
/** A risk's label for a chip or a choice, its glyph first; a risk with no glyph shows the word alone. */
export const riskMark = (risk, label) => (RISKS.has(risk) ? [icon(`risk-${risk}`, 11), label] : [label]);

let built = null;

function build() {
  const search = h("input", { id: "q", type: "search", placeholder: "Search rules, ids or descriptions", "aria-label": "Search rules" });
  const wordX = h("button.wordx", { "data-act": "fwordclear", "aria-label": "Clear the search", title: "Clear the search", hidden: true }, icon("close", 12));
  const box = h("div.search", null, searchIcon(14), search, wordX);
  const menu = (key, label) => {
    const n = h("span.n"), pop = h("div.fpop");
    return { key, n, pop, d: h("details.fmenu", null, h("summary", null, h("span", null, label), n), pop) };
  };
  const menus = [menu("pack", "Language or framework"), menu("risk", "Risk"), menu("tag", "Tag"), menu("source", "Source"), menu("state", "State")];
  const filters = h("span.fmenus", null, menus.map(m => m.d));
  const sort = h("select", { id: "sort", "aria-label": "Sort" }, PAGE_SORTS.map(([v, label]) => h("option", { value: v }, label)));
  const sortCtl = h("label.sortctl", null, h("span", null, "Sort"), sort);
  const slot = h("span.ctlslot");
  const appliedLine = h("div.crow.fapplied", { hidden: true });
  const root = h("div.controls", null,
    h("div.crow", null, box),
    h("div.crow", null, filters, h("span.grow"), sortCtl, slot),
    appliedLine);
  // One menu open at a time; a click outside, or Esc, closes it. Esc closes the open menu only, and gives the keyboard
  // back to its name when the keyboard was in it: it is heard before the page's own Esc (capture), which would close
  // the sheet too.
  document.addEventListener("click", e => { for (const m of menus) if (m.d.open && !m.d.contains(e.target)) m.d.open = false; });
  document.addEventListener("keydown", e => {
    const open = e.key === "Escape" ? menus.find(m => m.d.open && m.d.isConnected) : undefined;
    if (open === undefined) return;
    open.d.open = false;
    if (open.d.contains(document.activeElement)) open.d.querySelector("summary").focus();
    e.stopPropagation();
  }, { capture: true });
  built = { root, search, wordX, box, menus, filters, sort, sortCtl, slot, appliedLine };
}

/**
 * A filter's choices as tick boxes: `groups` of `[value, label, count]` under each group's label; a tick's `attr`
 * names `<key>:<value>`. A choice that would leave nothing is quieter, and can still be ticked. A tick draws the
 * choices again, with new counts: the keyboard stays on the box that was ticked, so a second can be ticked.
 */
export function paintChoices(list, key, groups, picked, attr = "data-f") {
  const held = list.contains(document.activeElement) ? document.activeElement.getAttribute(attr) : null;
  setContent(list, JSON.stringify([groups, [...picked]]), () => groups.filter(([, options]) => options.length > 0).flatMap(([heading, options]) => [
    heading ? h("div.fpoph", null, heading) : null,
    ...options.map(([value, label, n]) => h(`label.fopt${n === 0 ? ".zero" : ""}`, null,
      h("input", { type: "checkbox", [attr]: `${key}:${value}`, ...(picked.has(value) ? { checked: "" } : {}) }),
      h("span.t", null, ...(key === "risk" ? riskMark(value, label) : [label])), h("span.c", null, fmt(n)))),
  ]));
  for (const input of list.querySelectorAll("input")) input.checked = picked.has(input.getAttribute(attr).slice(key.length + 1));
  if (held !== null && !list.contains(document.activeElement)) list.querySelector(`[${attr}="${CSS.escape(held)}"]`)?.focus();
}

/** The menus over `all`, the page's rules: each choice with its count, each menu with how many of its choices are ticked. */
function syncFilters(all) {
  const find = onSearch(), groups = choices(find ? rulesArray() : all), sources = sourcesHere();
  for (const m of built.menus) {
    const picked = m.key === "source" ? sources : criteria[m.key];
    setText(m.n, picked.size === 0 ? "" : fmt(picked.size));
    setClass(m.d, "on", picked.size > 0);
    paintChoices(m.pop, m.key, groups[m.key], picked);
    // Language or framework and Source are Search's: any other page is one pack, from one source. A filter with
    // nothing to choose from (no rule here has a risk, or a tag) does not show.
    setAttr(m.d, "hidden", ((m.key === "pack" || m.key === "source") && !find) || groups[m.key].every(([, options]) => options.length === 0));
  }
  // Search's start has the choices on the page itself; the menus and the Sort wait for results.
  const start = starting();
  setAttr(built.filters, "hidden", start);
  setAttr(built.sortCtl, "hidden", start);
}

/** The line of what is applied: how many rules it leaves, the typed word and each tick as a pill, then Clear all. */
function syncApplied(all) {
  const chosen = applied();
  const base = onSearch() ? rulesArray() : all, left = chosen.length === 0 ? 0 : base.filter(matches).length;
  const result = left === 0 ? "No rule matches" : `Showing ${fmt(left)} of ${fmt(base.length)} ${plural(base.length, "rule")}`;
  setAttr(built.appliedLine, "hidden", chosen.length === 0);
  setContent(built.appliedLine, JSON.stringify([chosen, result]), () => [
    h("span.fresult", { role: "status" }, result),
    ...chosen.map(([what, label, risk]) => (what === "word"
      ? h("button.fpicked", { "data-act": "fwordclear", title: `Remove the word ${ui.query}` }, label, icon("close", 10))
      : h("button.fpicked", { "data-act": "ftick", "data-i": what, title: `Remove ${label}` }, ...(risk ? riskMark(risk, label) : [label]), icon("close", 10)))),
    h("button.btn.sm.ghost.link.fclear", { "data-act": "fclear", title: chosen.length === 1 ? "Remove it" : "Remove all of these" }, "Clear all"),
  ]);
}

/**
 * The controls' element, built once, set to the page's search, filters and sort over `all`, the page's rules; `slot`
 * is the end of the filters' row.
 */
export function ruleControls(all) {
  if (built === null) build();
  syncFilters(all);
  syncApplied(all);
  if (built.sort.value !== ui.sort) built.sort.value = ui.sort;
  if (built.search.value.trim().toLowerCase() !== ui.query && document.activeElement !== built.search) built.search.value = ui.query;
  // The box shows it holds a word: its magnifier takes the brand colour, and the X shows.
  setClass(built.box, "hasword", ui.query !== "");
  setAttr(built.wordX, "hidden", ui.query === "");
  return { root: built.root, slot: built.slot };
}

/** Empty the search box and keep the keyboard in it. */
function clearWord() {
  ui.query = "";
  if (built !== null) { built.search.value = ""; built.search.focus(); }
}

export const ruleControlActions = {
  /** A pill of the applied line: untick it. */
  ftick: what => { tick(what); invalidate(); },
  fwordclear: () => { clearWord(); invalidate(); },
  fclear: () => { clearCriteria(); if (built !== null) built.search.value = ""; invalidate(); },
  /** Under a narrowed page: the same word and ticks, over every pack. */
  searchall: () => { carryToSearch(); go({ view: "search" }); },
  /** A language pack's "See them": Search, on every rule that affects that pack's language. */
  seealso: packId => { carryToSearch(packId); go({ view: "search" }); },
  /** A recent search on Search's start: search that word again. */
  sword: word => { ui.query = String(word).toLowerCase(); rememberSearch(ui.query); invalidate(); },
  /** Search's start: "Show rules", and its Clear. */
  sshow: () => { showDraft(); invalidate(); },
  sdraftclear: () => { clearDraft(); invalidate(); },
};

/** Input events on the page: the search box. Returns whether it was one of the controls'. */
export function ruleControlInput(el) {
  if (el.id !== "q") return false;
  ui.query = el.value.trim().toLowerCase();
  invalidate();
  return true;
}

/**
 * Change events on the page: a tick in a filter's menu or on Search's start, the sort, and the search box on Enter or
 * when the keyboard leaves it, when a word searched on Search joins the recent searches (a word typed on a pack's
 * page is that page's own). Returns whether it was one of the controls'.
 */
export function ruleControlChange(el) {
  if (el.dataset?.fdraft) tick(el.dataset.fdraft, el.checked, draft);
  else if (el.dataset?.f) tick(el.dataset.f, el.checked);
  else if (el.id === "sort") ui.sort = el.value;
  else if (el.id === "q") { if (onSearch()) rememberSearch(ui.query); return true; }
  else return false;
  invalidate();
  return true;
}
