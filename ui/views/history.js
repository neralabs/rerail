/**
 * History by rule (`#history`; `#activity` before v8): the rules with violations in the range, most first, and the
 * chosen rule's violations, newest first by day, a page at a time. `?rule=<id>` (a rule's "See all", a steer link)
 * chooses the rule; without one the top rule shows. Each violation counts in one outcome: Log
 * (seen on Log, the coding agent not told), Steered (a steer of it reached the agent), Not sent (on Steer, and no
 * steer of it reached the agent), or Declined (a steer of it the agent declined with `rerail feedback`). The All · Log · Steered · Declined chips (`?outcome=`) rank the list
 * by one outcome's count. Each row is one violation (decision 0793), however many checks found it ("found 3 times"); it
 * shows its outcome, its steers when it had more than one, and the agent's reasons under a declined one.
 * Violations no agent claimed (unattributed) are in no outcome: the summary shows how many beside the rule's figures,
 * a link to those alone (`?attribution=unattributed`), and their rows read No session · unattributed. A shared violation's
 * row names each agent whose edits were in it. Each row names the checkout or worktree its check ran in.
 */
import { h, setAttr, setText, setContent, syncChildren, icon } from "../dom.js";
import { checkoutOf, fmt, plural, dayLabel, daysAgo, violationOwner, whenLabel, UNATTRIBUTED_TITLE } from "../format.js";
import { data, ui, ALL_TIME, rangeLabel, allFires, activityAllOf } from "../state.js";
import { MODE_LABEL, ruleMode, messageText, violationOutcome } from "../derive.js";
import { loadMoreFindings, readHistoryRule, refreshNow } from "../poll.js";
import { invalidate, loadMore } from "../shell.js";
import { removedMark, removedMarkKey } from "../render/pack-updates.js";
import { rangeControl, syncRange } from "../render/range.js";
import {
  OUTCOME_CHIPS, outcomesOf, rankedRules, filterRanked, historyRuleId, historyTitle, historyOrigin, historyEmpty, unattributedOf, findingsOutcome, findingsOwner,
  foundLabel, steerOutcome, steerSummary,
} from "../history-model.js";

export const needs = ["rules", "packs", "activity", "findings"];

/** The icon and colour of each mode's chip: what Rerail does on it. Block steers until blocking ships, so it shows as steered. */
const MODE_OUTCOME = { log: "logged", steer: "steered", block: "steered" };
/** A violation's time, 24-hour ("17:35"), as the design reads it. */
const CLOCK = new Intl.DateTimeFormat(undefined, { hour: "2-digit", minute: "2-digit", hourCycle: "h23" });
/** A steer's whole time, for its hover. */
const STAMP = new Intl.DateTimeFormat(undefined, { dateStyle: "medium", timeStyle: "short", hourCycle: "h23" });
const SVG_NS = "http://www.w3.org/2000/svg";
/** Phosphor bold glyphs on a 256 grid: the list toggle's lines, the search glass and the picker's caret. */
const LIST_PATH = "M228,128a12,12,0,0,1-12,12H40a12,12,0,0,1,0-24H216A12,12,0,0,1,228,128ZM40,76H216a12,12,0,0,0,0-24H40a12,12,0,0,0,0,24ZM216,180H40a12,12,0,0,0,0,24H216a12,12,0,0,0,0-24Z";
const SEARCH_PATH = "M232.49,215.51,185,168a92.12,92.12,0,1,0-17,17l47.53,47.54a12,12,0,0,0,17-17ZM44,112a68,68,0,1,1,68,68A68.07,68.07,0,0,1,44,112Z";
const CARET_PATH = "M216.49,104.49l-80,80a12,12,0,0,1-17,0l-80-80a12,12,0,0,1,17-17L128,159l71.51-71.52a12,12,0,0,1,17,17Z";
function glyph(d, size) {
  const svg = document.createElementNS(SVG_NS, "svg");
  for (const [k, v] of [["class", "ico"], ["width", String(size)], ["height", String(size)], ["viewBox", "0 0 256 256"], ["fill", "currentColor"], ["aria-hidden", "true"]]) svg.setAttribute(k, v);
  const path = document.createElementNS(SVG_NS, "path");
  path.setAttribute("d", d);
  svg.append(path);
  return svg;
}
let pane = null;
/** Hide list: the list column folds away, the chosen rule's violations take the width and its heading becomes a picker. */
let listHidden = false;
/** The list's search box. */
let query = "";

function build() {
  const lead = h("p");
  const toggle = h("button.hltoggle", { "data-act": "hlisttoggle" }, glyph(LIST_PATH, 14), h("span"));
  const range = rangeControl();
  const search = h("input", { id: "hq", type: "search", placeholder: "Search rules or packs", "aria-label": "Search rules" });
  const rows = h("div.hlist");
  const noMatch = h("div.empty.hnomatch", { hidden: true }, h("p", null, "No rules match."));
  const title = h("h2.clamp2");
  const pick = h("select", { id: "hpick", "aria-label": "Choose a rule" });
  const pickLabel = h("span.m", { "aria-hidden": "true" });
  const pickWrap = h("h2.hpick", { hidden: true }, h("span.sel", null, pickLabel, pick, glyph(CARET_PATH, 12)));
  const meta = h("div.l3");
  const kvs = h("dl.hkv");
  const summaryLine = h("div.hsum", null, h("span.tsum"), h("button.hun", { "data-act": "hunattributed", hidden: true }));
  const violations = h("div.hrows");
  const more = h("div.more", { hidden: true }, h("button.btn.sm", { "data-act": "hmore" }));
  const nothing = h("div.empty.hnone", { hidden: true }, h("h3"), h("p"),
    h("p.acts", null, h("button.btn.sm", { "data-act": "range", "data-i": ALL_TIME }, "Show since install")));
  const empty = h("div.list.hempty", { hidden: true }, h("div.empty", null, h("h3"), h("p")));
  const chips = h("div.chips.hchips", { role: "group", "aria-label": "Outcome" },
    OUTCOME_CHIPS.map(([v, label]) => h("button.chip", { "data-act": "houtcome", "data-i": v, "aria-pressed": "false" }, label)));
  // A chip that leaves the list empty: what the section says instead of a rule.
  const unmatched = h("div.empty", { hidden: true }, h("h3"), h("p"));
  const open = h("span.acts", null, h("button.btn.sm", { "data-act": "detail" }, "Open rule"));
  const detail = h("div.hdetail", null, h("div.l1", null, title, pickWrap, open), meta, kvs);
  const scroll = h("div.hscroll", null, nothing, violations, more);
  const aside = h("aside", null,
    h("div.hsearch", null, glyph(SEARCH_PATH, 13), search),
    chips,
    h("div.list.hlistbox", null, h("div.hlhead", null, h("span", null, "Rule"), h("span", null, "Violations")), rows, noMatch));
  const body = h("div.hist", null, aside,
    h("section", null, h("div.list", null, unmatched, detail, summaryLine, scroll)));
  pane = h("section.group.history", null,
    h("div.ghead.hh", null, h("h2", null, "History by rule"), lead, h("div.act", null, toggle, range)),
    empty, body);
  pane._a = { lead, range, toggle, search, chips, rows, noMatch, unmatched, detail, scroll, title, pick, pickLabel, pickWrap, open, meta, kvs, summaryLine, violations, more, nothing, empty, body };
}

const createListRow = () => h("button.hrow", { "data-act": "hsel" },
  h("span.l", null, h("span.t"), h("span.m", null, h("span.o"), h("span.dc"), h("span.un"))), h("span.c.num", null, h("b")));

function updateListRow(node, rule, selected) {
  setAttr(node, "data-i", rule.id);
  setAttr(node, "aria-current", String(rule.id === selected));
  const t = node.querySelector(".t");
  setText(t, rule.title);
  setAttr(t, "title", rule.title);
  setText(node.querySelector(".m .o"), rule.origin);
  setText(node.querySelector(".m .dc"), rule.declined === 0 ? "" : `${fmt(rule.declined)} declined`);
  setText(node.querySelector(".m .un"), rule.unattributed === 0 ? "" : `${fmt(rule.unattributed)} unattributed`);
  setText(node.querySelector(".c b"), fmt(rule.count));
}

/** The list column, filtered by the search box. */
function renderList(a, ranked, id) {
  if (a.search.value !== query) a.search.value = query;
  const shown = filterRanked(ranked, query);
  syncChildren(a.rows, shown, r => r.id, createListRow, (node, r) => updateListRow(node, r, id));
  setAttr(a.noMatch, "hidden", shown.length > 0);
}

/** The rule's heading: its title, or with the list hidden a picker over every listed rule (and the shown one). */
function renderHeading(a, ranked, id) {
  const title = historyTitle(id);
  setText(a.title, title);
  setAttr(a.title, "title", title);
  setAttr(a.title, "hidden", listHidden);
  setAttr(a.pickWrap, "hidden", !listHidden);
  if (!listHidden) return;
  const options = ranked.some(r => r.id === id) ? ranked : [{ id, title }, ...ranked];
  syncChildren(a.pick, options, r => r.id, r => h("option", { value: r.id }), (o, r) => setText(o, r.title));
  if (a.pick.value !== id) a.pick.value = id;
  setText(a.pickLabel, title);
  setAttr(a.pick, "title", title);
}

/** What the coding agent is told on the rule's violations: the newest loaded one's message, else the rule's own. */
function toldOf(id) {
  const newest = data.findings.owner === findingsOwner(id) ? data.findings.rows[0]?.message : undefined;
  const stored = data.rules.get(id);
  return newest ?? (stored ? messageText(stored) : "");
}

/** Open rule beside the title, the line under it (where from · id · On or Off), then the mode and what the agent is told. */
function renderMeta(a, id, told) {
  const stored = data.rules.get(id);
  const origin = historyOrigin(id);
  const mode = stored ? ruleMode(stored) : null;
  setAttr(a.open, "hidden", !stored);
  setAttr(a.open.firstChild, "data-i", id);
  setContent(a.meta, JSON.stringify([id, stored?.enabled, origin, stored ? null : removedMarkKey(id)]), () => [
    h("span", null, origin), h("span.mono", null, id),
    // A rule a Rerail update removed says so, with when and why, in place of "Deleted rule".
    stored ? h("span", null, stored.enabled ? "On" : "Off") : removedMark(id) ?? h("span", null, "Deleted rule"),
  ]);
  setAttr(a.kvs, "hidden", mode === null && told === "");
  setContent(a.kvs, JSON.stringify([mode, told]), () => [
    mode === null ? null : [h("dt", null, "On a violation"),
      h("dd", null, h(`span.oc.oc-${MODE_OUTCOME[mode] ?? "steered"}`, null, icon(MODE_OUTCOME[mode] ?? "steered", 14), MODE_LABEL[mode] ?? mode))],
    told === "" ? null : [h("dt", null, "What the agent sees"), h("dd", null, h("span.said2", { title: told }, h("span", null, told)))],
  ]);
}

const locationOf = x => (x.path ? `${x.path}${x.span ? `:${x.span.startLine + 1}` : ""}` : "");

function createViolation(item) {
  if (item.day !== undefined) return h("div.day", null, item.day);
  return h("div.ev.hr", null,
    h("span.when.num"),
    h("div.what", null, h("div.wl", null, h("span.loc.mono"), h("span.ck"), h("span.hoc"), h("span.hfound")), h("small.diff", { hidden: true }),
      h("div.hsteers", { hidden: true }, h("span.k"), h("ol.v")),
      h("div.hsaid", { hidden: true }, h("span.k", null, "Agent said"), h("span.v")),
      h("div.hclaim", { hidden: true }, h("span", null, "Shared by"), h("span.v"))),
    h("button.open", { "data-act": "session", title: "Open this session" }));
}

/** A violation's outcome badge: its text, and what it means on hover. */
const ROW_OUTCOME = {
  logged: ["Log", "Seen on Log, so the coding agent wasn't told."],
  steered: ["Steered", "Seen and sent to the coding agent."],
  unsent: ["Not sent", "Seen on Steer, but no steer of it reached a coding agent: Rerail dropped it (a newer edit of its file, or the session ended) or has yet to send it, or the repository's own check saw it, with no session and no agent to tell."],
  declined: ["Declined", "Sent to the coding agent, which didn’t follow it and recorded why with rerail feedback."],
  unattributed: ["Unattributed", UNATTRIBUTED_TITLE],
};

/**
 * Unattributed (no agent claimed its change), Log, Declined (a note answered its steer, so it reached the agent),
 * else Steered or Not sent (`violationOutcome`).
 */
const rowOutcome = x => (x.attribution === "unattributed" ? "unattributed"
  : !x.logged && (x.declinedReasons?.length ?? 0) > 0 ? "declined" : violationOutcome(x));

/**
 * The row's outcome (its dot and label, and a declined row's tint), and under it the violation's steers when it had
 * more than one, each with its time and the agent's reasons under a declined one; else under a declined row the
 * agent's reasons. A violation is Declined if any of its steers was (decision 0793).
 */
function updateOutcome(node, x) {
  const outcome = rowOutcome(x), [label, tip] = ROW_OUTCOME[outcome];
  node.dataset.outcome = outcome;
  const mark = node.querySelector(".hoc");
  setText(mark, label);
  setAttr(mark, "title", tip);
  const steers = x.steers ?? [], summary = steerSummary(steers);
  updateSteers(node.querySelector(".hsteers"), summary, steers, daysAgo(x.at));
  const said = node.querySelector(".hsaid"), says = outcome === "declined" && summary === "";
  setAttr(said, "hidden", !says);
  setText(said.lastChild, says ? x.declinedReasons.join("\n") : "");
}

/**
 * A violation's steers, oldest first: "10:31 Steered", "10:33 Declined" and the agent's reasons under it. The row is
 * filed under its own day (`day`, days ago), so a steer of another day says its day before its time ("Yesterday 10:31");
 * each says its whole time on hover.
 */
function updateSteers(list, summary, steers, day) {
  setAttr(list, "hidden", summary === "");
  setText(list.firstChild, summary);
  const shown = summary === "" ? [] : steers;
  setContent(list.lastChild, JSON.stringify([day, shown]), () => shown.map(steer => {
    const outcome = steerOutcome(steer), steerDay = daysAgo(steer.at), time = CLOCK.format(steer.at);
    return h("li", { "data-outcome": outcome },
      h("span.when.num", { title: STAMP.format(steer.at) }, steerDay === day ? time : `${dayLabel(steerDay)} ${time}`),
      h("span.hoc", null, ROW_OUTCOME[outcome][0]),
      outcome === "declined" ? h("span.said", null, steer.declinedReasons.join("\n")) : null);
  }));
}

/** One violation: when (24-hour), where, its session; its message only where it differs from what the header says. */
function updateViolation(node, item, told) {
  if (item.day !== undefined) return;
  const x = item.x;
  setText(node.querySelector(".when"), CLOCK.format(x.at));
  updateOutcome(node, x);
  const found = node.querySelector(".hfound");
  setText(found, foundLabel(x.findings));
  setAttr(found, "title", (x.findings ?? 1) > 1 ? `Checked again and still there: first seen ${whenLabel(x.firstAt)}. Each check adds no violation.` : null);
  const loc = node.querySelector(".loc");
  const where = locationOf(x);
  setText(loc, where || "No path recorded");
  loc.classList.toggle("muted", where === "");
  const checkout = checkoutOf(x), ck = node.querySelector(".ck");
  setText(ck, checkout?.label ?? "");
  setAttr(ck, "title", checkout?.title ?? null);
  const diff = node.querySelector(".diff");
  const differs = Boolean(x.message) && x.message !== told;
  setAttr(diff, "hidden", !differs);
  setText(diff, differs ? x.message : "");
  // The row's own button, not a shared violation's agent buttons under its location.
  const open = node.querySelector(":scope > .open");
  const owner = violationOwner(x);
  setAttr(open, "data-i", owner.session);
  setAttr(open, "disabled", owner.session === null);
  setAttr(open, "title", owner.title);
  setText(open, owner.label);
  updateClaimants(node.querySelector(".hclaim"), owner.claimants);
}

/** Under a shared violation, a button for each agent whose edits were in it, each opening that agent's session. */
function updateClaimants(claim, claimants) {
  setAttr(claim, "hidden", claimants.length === 0);
  setContent(claim.lastChild, JSON.stringify(claimants), () => claimants.map(c =>
    h("button.open", { "data-act": "session", "data-i": c.session, title: c.title }, c.label)));
}

/** The shown rule's loaded violations, by day; empty while its first page is still to come. */
function violationItems(id) {
  const slot = data.findings;
  if (slot.owner !== findingsOwner(id)) return [];
  const items = [];
  let lastDay = null;
  for (const x of slot.rows) {
    const day = dayLabel(daysAgo(x.at));
    if (day !== lastDay) { items.push({ key: `day:${day}`, day }); lastDay = day; }
    items.push({ key: `${x.auditId}:${x.id}`, x });
  }
  return items;
}

/** A rule with nothing in the range: what Rerail saw before, or that it never has. */
function renderNothing(nothing, id) {
  const earlier = allFires(id), [body, acts] = nothing.querySelectorAll("p");
  setText(nothing.querySelector("h3"), earlier === 0 ? "No violations yet." : "Nothing in this range.");
  setAttr(body, "hidden", earlier === 0);
  setAttr(acts, "hidden", earlier === 0);
  if (earlier > 0) setText(body, `${fmt(earlier)} ${plural(earlier, "violation")} before that, last seen ${whenLabel(activityAllOf(id).lastSeenAt)}.`);
}

/** "12 violations this week · 3 on Log · 6 steered · 1 not sent · 2 declined · 4 sessions": each violation in one outcome, zeros left out. */
function renderSummary(line, id) {
  const label = rangeLabel(), counts = outcomesOf(id);
  const activity = data.activity[id];
  const sessions = activity === undefined || activity.measured === false ? 0 : activity.sessions;
  const part = (n, text, cls = "span") => (n > 0 ? h(cls, null, `${fmt(n)} ${text}`) : null);
  setContent(line.firstChild, JSON.stringify([counts, label, sessions]), () => [
    h("span", null, h("b", null, fmt(counts.all)), ` ${plural(counts.all, "violation")} ${label}`),
    part(counts.logged, "on Log"), part(counts.steered, "steered"), part(counts.unsent ?? 0, "not sent"),
    part(counts.declined, "declined", "span.dc"),
    part(sessions, plural(sessions, "session")),
  ]);
  renderUnattributed(line.lastChild, unattributedOf(id));
}

/**
 * Beside the figures, never in them: how many of the rule's violations no agent claimed, a link to those alone, and
 * under that filter the way back to all of them.
 */
function renderUnattributed(link, n) {
  const only = ui.histAttribution === "unattributed";
  const back = ui.histOutcome === "all" ? "Show all" : `Show ${OUTCOME_CHIPS.find(([key]) => key === ui.histOutcome)[1]}`;
  setAttr(link, "hidden", n === 0 && !only);
  setAttr(link, "aria-pressed", String(only));
  setAttr(link, "title", only ? `${back} for this rule` : "Show only the violations of changes no agent claimed. No one was steered for them.");
  setText(link, only ? `Only ${fmt(n)} unattributed · ${back}` : `${fmt(n)} unattributed`);
}

/** The filtered count comes from the same query as the rows. */
function renderFilteredSummary(line, id, outcome, total) {
  const label = rangeLabel();
  setContent(line.firstChild, JSON.stringify([outcome, total, label]), () => [
    h("span", null, h("b", null, fmt(total)), ` ${OUTCOME_TEXT[outcome][0](total)} ${label}`),
  ]);
  renderUnattributed(line.lastChild, unattributedOf(id));
}

function renderFilteredNothing(nothing, outcome, hasMatches) {
  setText(nothing.querySelector("h3"), hasMatches
    ? "Matching violations could not be shown."
    : `No ${OUTCOME_TEXT[outcome][0](0)} ${rangeLabel()}.`);
  for (const part of nothing.querySelectorAll("p")) setAttr(part, "hidden", true);
}

function renderFindingsSummary(a, id, slot) {
  const outcome = findingsOutcome(), none = slot?.rows.length === 0, total = slot?.total ?? 0;
  if (outcome === null) renderSummary(a.summaryLine, id);
  else renderFilteredSummary(a.summaryLine, id, outcome, total);
  setAttr(a.nothing, "hidden", !none);
  setAttr(a.summaryLine.firstChild, "hidden", outcome === null ? none : total === 0);
  if (!none) return;
  if (outcome === null) renderNothing(a.nothing, id);
  else renderFilteredNothing(a.nothing, outcome, total > 0);
}

function renderViolations(a, id, told) {
  const slot = data.findings.owner === findingsOwner(id) && data.findings.pages > 0 ? data.findings : null;
  renderFindingsSummary(a, id, slot);
  syncChildren(a.violations, violationItems(id), i => i.key, createViolation, (node, item) => updateViolation(node, item, told));
  renderMore(a.more, slot);
}

/** "Load more · N left" while the loaded violations (`slot`, null before its first page) have a page after them. */
function renderMore(more, slot) {
  const left = slot === null || slot.next === null ? 0 : slot.total - slot.rows.length;
  setAttr(more, "hidden", left <= 0);
  if (left > 0) setText(more.firstChild, `Load more · ${fmt(left)} left`);
}

const EMPTY_TEXT = {
  noRules: ["No history yet.", () => "Add a rule pack or create a rule."],
  noSessions: ["No history yet.", () => "When a rule finds a violation, it shows here."],
  noViolations: ["No violations yet.", e => `Rerail saw none in ${fmt(e.sessions)} ${plural(e.sessions, "session")} in this repo.`],
  nothingInRange: ["Nothing in this range.", () => (ui.range === ALL_TIME ? "" : "Widen the range.")],
};

/**
 * Each chip's outcome as the lead names `n` of its violations ("violations on Log", "steered violations"), and what
 * its empty list says (title, then why).
 */
const OUTCOME_TEXT = {
  logged: [n => `${plural(n, "violation")} on Log`, label => [`No violations on Log ${label}.`, `Rerail saw no violation on Log ${label}.`]],
  steered: [n => `steered ${plural(n, "violation")}`, label => [`Nothing steered ${label}.`,
    `Every violation ${label} was on Log, Not sent, or Declined.`]],
  declined: [n => `declined ${plural(n, "violation")}`, label => [`Nothing declined ${label}.`,
    `The coding agent recorded no declined steer with rerail feedback ${label}. It can decline one without recording why.`]],
};

/** The line under the title: how many rules the list holds, and under a chip how many of its violations they count. */
function leadText(ranked) {
  const label = rangeLabel(), n = ranked.length, rules = `${fmt(n)} ${plural(n, "rule")}`;
  if (ui.histOutcome === "all") return `${rules} with violations ${label}, most first.`;
  const total = ranked.reduce((sum, r) => sum + r.count, 0);
  return `${rules} · ${fmt(total)} ${OUTCOME_TEXT[ui.histOutcome][0](total)} ${label}, most first.`;
}

/** A chip whose list is empty, while other violations are in range: what the section says in place of a rule. */
function renderUnmatched(a, show) {
  setAttr(a.unmatched, "hidden", !show);
  for (const part of [a.detail, a.summaryLine, a.scroll]) setAttr(part, "hidden", show);
  if (!show) return;
  const [title, why] = OUTCOME_TEXT[ui.histOutcome][1](rangeLabel());
  setText(a.unmatched.querySelector("h3"), title);
  setText(a.unmatched.querySelector("p"), why);
}

/** Until the activity answers are in (the range's, and since install's for the empty states), nothing is known to be empty. */
const activityKnown = () => data.activitySessions !== null && (ui.range === ALL_TIME || data.activityAllSessions !== null);

function renderEmptyState(a, empty, showBody) {
  const shown = !showBody && empty !== null && activityKnown();
  setAttr(a.empty, "hidden", !shown);
  if (!shown) return;
  const [title, text] = EMPTY_TEXT[empty.kind];
  setText(a.empty.querySelector("h3"), title);
  setText(a.empty.querySelector("p"), text(empty));
}

/** The list and, with a rule chosen, what it found. */
function renderHistoryBody(a, ranked, id) {
  a.body.classList.toggle("nolist", listHidden);
  const label = listHidden ? "Show list" : "Hide list";
  setAttr(a.toggle, "aria-pressed", String(!listHidden));
  setAttr(a.toggle, "aria-label", label);
  setText(a.toggle.lastChild, label);
  for (const c of a.chips.children) setAttr(c, "aria-pressed", String(c.dataset.i === ui.histOutcome));
  renderList(a, ranked, id);
  renderUnmatched(a, id === null);
  if (id === null) return;
  renderHeading(a, ranked, id);
  const told = toldOf(id);
  renderMeta(a, id, told);
  renderViolations(a, id, told);
}

function renderLeadAndRange(a, ranked, empty, showBody) {
  setText(a.lead, empty === null ? leadText(ranked) : "");
  // The range only matters once a violation was found: before, every range reads the same.
  setAttr(a.range, "hidden", empty !== null && empty.kind !== "nothingInRange" && !showBody);
}

const bodyShown = (empty, id) => empty === null || (id !== null && ui.actRule !== null);

export function render(root) {
  if (pane === null) build();
  if (pane.parentNode !== root) root.replaceChildren(pane);
  const a = pane._a;
  syncRange(a.range);
  const every = rankedRules("all");
  const ranked = ui.histOutcome === "all" ? every : rankedRules();
  const empty = historyEmpty(every);
  const id = historyRuleId(ranked);
  const showBody = bodyShown(empty, id);
  renderLeadAndRange(a, ranked, empty, showBody);
  renderEmptyState(a, empty, showBody);
  setAttr(a.toggle, "hidden", !showBody);
  setAttr(a.body, "hidden", !showBody);
  if (showBody) renderHistoryBody(a, ranked, id);
}

/**
 * Entered from a link or the menu: the route's rule (`?rule=<id>`, a "See all", a steer link), else the top of the list;
 * the route's chip (`?outcome=`), else All; only the rule's unattributed violations with `?attribution=unattributed`.
 */
export function enter(route) {
  const previous = findingsOutcome();
  ui.actRule = route.filterRule ?? null;
  ui.histOutcome = route.outcome ?? "all";
  ui.histAttribution = route.attribution ?? null;
  // The rule and its first page can be visible before the other dashboard reads finish.
  if (data.repository !== null && ui.actRule !== null && previous !== findingsOutcome()) readOutcome();
}

function readOutcome() {
  void readHistoryRule().then(invalidate, refreshNow);
}

/** The shown rule follows the ranking (the top one, before any is chosen): fetch its violations once it changes. */
export function afterPoll() {
  const id = historyRuleId();
  if (id !== null && data.findings.owner !== findingsOwner(id)) refreshNow();
}

/** Show rule `id`, every one of its violations, and fetch them. */
function selectRule(id) {
  ui.actRule = id;
  ui.histAttribution = null;
  invalidate();
  refreshNow();
}

export const actions = {
  hsel: id => selectRule(id),
  hmore: () => loadMore(loadMoreFindings, "violations"),
  hlisttoggle: () => { listHidden = !listHidden; invalidate(); },
  // A chip starts over at the top of its own list.
  houtcome: outcome => {
    ui.histOutcome = outcome;
    ui.actRule = null;
    ui.histAttribution = null;
    invalidate();
    readOutcome();
  },
  // The shown rule stays chosen while its list switches between every violation and the unattributed ones.
  hunattributed: () => {
    ui.actRule = historyRuleId();
    ui.histAttribution = ui.histAttribution === null ? "unattributed" : null;
    invalidate();
    refreshNow();
  },
};

export function onInput(el) {
  if (el.id === "hq") { query = el.value; invalidate(); }
}

export function onChange(el) {
  if (el.id === "hpick") selectRule(el.value);
}
