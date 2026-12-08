/**
 * History, by session (`#sessions`, `?sessionId=<id>&host=<agent>` selects one): the repository's coding agent
 * sessions by day (All · With violations · Declined steers, `?filter=`), and the selected one's
 * transcript with the violations Rerail logged and steered in it and the steers the coding agent declined with its
 * reasons, filtered to one rule from its dropdown in either Show all events state.
 */
import { h, setAttr, setText, setClass, chevron, searchIcon, syncChildren } from "../dom.js";
import { fmt, plural, ago, clock, stamp, dayLabel, daysAgo, shortSessionId, startOfDay, truncate, SHARED_COUNT_TITLE } from "../format.js";
import { data, ui, repoName, sessionsPage, sessionFindingsPage, sessionTitleAnswer, titleOf as ruleTitle, packRuleOf } from "../state.js";
import { ensureTitle, loadSession, loadSessionFindings, loadMoreSessions, loadEarlier } from "../poll.js";
import { sessionTurns, sessionCorrections, sessionViolationTotal, sessionDeclinedTotal, loadedFrom, placeCorrections, resumeCommand, openState, lastEventAt, violationCounts } from "../sessions-model.js";
import { copyText, invalidate, loadMore, renderNow, toast } from "../shell.js";
import { renderTimeline, jumpTo, placeTicks } from "../render/timeline.js";

export const needs = ["rules", "sessions", "selectedSession"];

/* ---------- selection ---------- */

/** The load behind the current selection, while it runs; a fallback must not pre-empt a deep link's 404 check. */
let selecting = null;

/**
 * Select a session and load it: its head and first transcript page, and its violations (the previous selection's are
 * dropped). Resolves to the transcript's load error (`null` on success) so a caller can tell a missing session from a slow one.
 */
async function selectSession(id, then) {
  if (id !== ui.selectedSession) ui.sessRule = null;
  ui.selectedSession = id;
  ui.resumeOpen = false;
  invalidate();
  if (id === null) return null;
  const violations = loadSessionFindings(id).catch(e => console.warn("session violations failed", e));
  const load = loadSession(id).then(() => null, e => e);
  selecting = load;
  const [error] = await Promise.all([load, violations]);
  if (selecting === load) selecting = null;
  if (error) console.warn("session load failed", error);
  renderNow();
  if (then) then();
  return error;
}

/** Scroll the transcript to its first violation. */
function jumpToFirst() {
  const first = document.querySelector(".tl .corr");
  if (first) jumpTo(first.dataset.key);
}

/** Select session `id` from a link; the default one, with a note, when the daemon has no such session. */
async function selectLinked(id, jump) {
  const error = await selectSession(id, jump ? jumpToFirst : undefined);
  if (error === null || !error.message.endsWith("answered 404")) return;
  // The page falls back to the list's first row, the most recent session, only while the missing one is selected.
  const selected = ui.selectedSession === id, fallback = selected ? currentSession() : null;
  const instead = fallback?.sessionId === id ? null : fallback;
  if (selected) selectSession(instead?.sessionId ?? null);
  const shown = instead ? " Showing the most recent one." : "";
  toast(`Session ${shortSessionId(id, new URLSearchParams(location.search).get("host"))} isn’t in ${repoName() || "this repo"}.${shown}`);
}

/**
 * Entered with a session (a link, a violation's session): that one; else the one the view would show anyway. The
 * list's chip is the route's (`?filter=`; the Sessions with violations tile opens With violations), else All.
 */
export function enter(route) {
  ui.sessFilter = route.sessionFilter ?? "all";
  if (route.session !== undefined) selectLinked(route.session, route.jump === true);
  else selectSession(ui.selectedSession ?? currentSession()?.sessionId ?? null);
}

/** No selection, or one the list no longer has: pick what the view would show anyway and load it now, as a click would. */
export function afterPoll() {
  if (selecting !== null) return;
  const sess = currentSession();
  if (sess !== null && sess.sessionId !== ui.selectedSession) selectSession(sess.sessionId);
}

/* ---------- the view ---------- */

let v = null;
/** Session whose day group was last revealed; a new selection opens its day once, then the user owns the fold. */
let revealed = null;
/** The session list is shown by default; hiding it lasts for the visit. */
let listHidden = false;

function dayKey(d) {
  if (d < 7) return `d${d}`;
  if (d < 30) return `w${Math.floor(d / 7)}`;
  return "older";
}
const titleOf = id => data.titles.get(id) ?? "Untitled session";

function build() {
  const el = {};
  el.pick = h("select", { id: "spick", "aria-label": "Choose a session" });
  el.lead = h("p");
  el.search = h("input", { id: "sq", type: "search", placeholder: "Search title or id", "aria-label": "Search sessions" });
  el.chips = h("div.chips", { style: "margin-bottom:8px" },
    h("button.chip", { "data-act": "sfilter", "data-i": "all" }, "All"),
    h("button.chip", { "data-act": "sfilter", "data-i": "corr" }, "With violations"),
    h("button.chip", { "data-act": "sfilter", "data-i": "declined" }, "Declined steers"));
  el.list = h("div.srows");
  el.listBox = h("div.list.slist", null, h("div.slhead", null, h("span", null, "Session"), h("span", null, "Violations")), el.list);
  el.listEmpty = h("div.empty", { hidden: true }, h("p", null, "No sessions match."));
  el.more = h("div.smore", { hidden: true }, h("button.btn.sm", { "data-act": "sessmore" }));
  el.title = h("h2.clamp2");
  el.hpick = h("select", { id: "hpick", "aria-label": "Choose a session" });
  el.hpickLabel = h("span.m", { "aria-hidden": "true" });
  el.hpickWrap = h("h2.hpick", { hidden: true }, h("span.sel", null, el.hpickLabel, el.hpick, chevron(12)));
  // The header: the title and its one action; when the session ran; what Rerail saw in it.
  el.stateText = h("span");
  el.state = h("span.state", null, h("i.dot", { "aria-hidden": "true" }), el.stateText);
  el.started = h("span"); el.last = h("span", { hidden: true });
  el.events = h("span"); el.violations = h("span"); el.steered = h("span", { hidden: true }); el.steers = h("span", { hidden: true }); el.declined = h("span", { hidden: true });
  el.shared = h("span", { hidden: true, title: SHARED_COUNT_TITLE });
  el.resume = h("button.btn.sm.solid", { "data-act": "resumetoggle", "aria-expanded": "false" });
  el.resumeLbl = h("p.lbl");
  el.resumeText = h("textarea.one", { id: "resumeText", readonly: true, "aria-label": "Resume command" });
  el.resumeCopy = h("button.btn.sm.solid", { "data-act": "resumecopy" });
  el.resumeBox = h("div.pask.sresume", { hidden: true },
    h("button.x", { "data-act": "resumetoggle", "aria-label": "Close", title: "Close" }, "✕"),
    el.resumeLbl, el.resumeText, h("div.foot", null, h("span"), el.resumeCopy));
  // The one filter on the timeline: a rule that logged in this session, with how many; "All rules" lifts it.
  el.rule = h("select", { id: "srule", "aria-label": "Filter the timeline to one rule" });
  el.ruleCtl = h("label.sortctl.srule", null, el.rule);
  el.showAll = h("input", { type: "checkbox", id: "showAll" });
  el.rail = h("div.rail", { id: "rail" }, h("div.line"));
  el.tl = h("div.tl", { id: "tl" });
  el.scroll = h("div.scroll", { id: "sscroll" }, h("div.tlwrap", null, el.rail, el.tl));
  el.empty = h("div.list", { hidden: true }, h("div.empty", null, h("h3", null, "No sessions yet."), h("p", null, "The first coding agent session in this repo shows here.")));
  el.listToggle = h("button.ltoggle", { "data-act": "slisttoggle", "aria-pressed": "true" });
  el.ltrow = h("div.ltrow", null, el.listToggle);
  el.aside = h("aside", null,
    h("div.spick", null, h("label", { for: "spick" }, "Session"), el.pick),
    h("div.ssearch", null, searchIcon(13), el.search),
    el.chips, el.listBox, el.listEmpty, el.more);
  el.sess = h("div.sess", null,
    el.aside,
    h("section", null, h("div.list", null,
      h("div.shead", null,
        h("div.l1", null, el.title, el.hpickWrap, h("span.acts", null, el.resume)),
        h("div.l2.when", null, el.started, el.state, el.last),
        h("div.l2.stats", null, el.events, el.violations, el.steered, el.steers, el.declined, el.shared),
        el.resumeBox),
      h("div.tfilter", null, el.ruleCtl, h("label.tall", null, el.showAll, " Show all events")),
      el.scroll)));
  el.loading = h("p.muted", { role: "status", hidden: true }, "Loading sessions…");
  el.root = h("div", null, h("div.ghead.hhead", null, h("h2", null, "History by session"), el.lead), el.ltrow, el.loading, el.empty, el.sess);
  v = el;
}

function createListItem(item) {
  if (item.group) {
    return h("button.daygrp", { "data-act": "daytoggle", "data-i": item.dayKey, "aria-expanded": "false" }, chevron(), h("span.name"), h("span.cnt"));
  }
  const s = item.s;
  return h("button.srow", { "data-act": "ssel", "data-i": s.sessionId, "aria-current": "false" },
    h("span.l", null, h("span.t"), h("span.m", null, h("span.state"), h("span.vc", null, h("span.st"), h("span.dc"), h("span.sh", { title: SHARED_COUNT_TITLE })))),
    h("span.c.num", null, h("b")));
}

function updateListItem(node, item) {
  if (item.group) {
    setAttr(node, "aria-expanded", String(item.open));
    setText(node.querySelector(".name"), item.name);
    const withC = item.withC ? ` · ${fmt(item.withC)} with violations` : "";
    const cnt = node.querySelector(".cnt"), counts = `${fmt(item.count)} ${plural(item.count, "session")}${withC}`;
    setText(cnt, counts);
    setAttr(cnt, "title", counts);
    return;
  }
  const s = item.s;
  ensureTitle(s);
  const title = titleOf(s.sessionId);
  setAttr(node, "aria-current", String(s.sessionId === ui.selectedSession));
  const t = node.querySelector(".t");
  setText(t, title); setAttr(t, "title", title);
  const st = openState(s), state = node.querySelector(".state");
  setAttr(state, "class", `state ${st ?? ""}`);
  setText(state, rowState(st, s));
  setAttr(state, "title", "Last event");
  // The meta line reads "<state>  N steers · N declined"; the count column is the violations alone. Steers are events
  // (decision 0793), so one violation steered at three edits is three; an older daemon's row says how many it steered.
  const c = node.querySelector(".c"), { logged, steered, declined } = violationCounts(s);
  setClass(c, "zero", logged === 0);
  setText(c.querySelector("b"), fmt(logged));
  setText(node.querySelector(".m .st"), steersLabel(s, logged, steered));
  setText(node.querySelector(".m .dc"), declined === 0 ? "" : `${fmt(declined)} declined`);
  const shared = s.sharedViolations ?? 0;
  setText(node.querySelector(".m .sh"), shared === 0 ? "" : `${fmt(shared)} shared`);
  const ofDeclined = declined === 0 ? "" : `, ${fmt(declined)} of them declined by the coding agent`;
  const ofShared = shared === 0 ? "" : `, ${fmt(shared)} shared with another session`;
  const bySteers = s.steers === undefined ? "" : ` by ${fmt(s.steers)} ${plural(s.steers, "steer")}`;
  setAttr(c, "title", `${fmt(logged)} ${plural(logged, "violation")} logged, ${fmt(steered)} steered${bySteers}${ofDeclined}${ofShared}`);
}

/** A row's steers ("7 steers"), or from an older daemon's row its steered violations ("3 steered"); empty for neither. */
function steersLabel(s, logged, steered) {
  if (s.steers !== undefined) return s.steers === 0 ? "" : `${fmt(s.steers)} ${plural(s.steers, "steer")}`;
  return logged === 0 ? "" : `${fmt(steered)} steered`;
}

function rowState(st, s) {
  if (st === "live") return `in progress · ${ago(lastEventAt(s))}`;
  if (st === "stale") return `no end recorded · ${ago(lastEventAt(s))}`;
  return ago(lastEventAt(s));
}

/**
 * The session the right column shows: the selected one (from the loaded list, else its own head, so a deep-linked
 * session past the loaded pages still shows), else the newest. `afterPoll` selects (and loads) the fallback.
 */
function currentSession() {
  const rows = data.sessions.rows, id = ui.selectedSession;
  return rows.find(s => s.sessionId === id) ?? (id === null ? null : data.sessionDetail.get(id)?.head) ?? rows[0] ?? null;
}

function renderSessionAvailability(slot, sess) {
  const waiting = slot === null || (sess === null && ui.selectedSession !== null);
  setAttr(v.empty, "hidden", sess !== null || waiting);
  setAttr(v.loading, "hidden", sess !== null || !waiting);
}

export function render(root) {
  if (v === null) build();
  if (v.root.parentNode !== root) root.replaceChildren(v.root);
  const slot = sessionsPage(), sess = currentSession();
  renderSessionAvailability(slot, sess);
  setAttr(v.sess, "hidden", sess === null);
  setAttr(v.ltrow, "hidden", sess === null);
  setAttr(v.lead, "hidden", sess === null);
  if (sess === null) return;
  renderListToggle();
  renderList(slot, sess);
  renderHeader(sess);
  renderTranscript(sess);
}

function passesFilter(s) {
  if (ui.sessFilter === "corr") return s.violationCount > 0;
  if (ui.sessFilter === "declined") return violationCounts(s).declined > 0;
  return ui.sessFilter === "all";
}

/** A known ID match does not have to wait for its title. A possible title match does. */
function matchesQuery(s, q) {
  const id = s.sessionId;
  if (!q || shortSessionId(id, s.host).includes(q) || id.includes(q)) return true;
  ensureTitle(s);
  const title = sessionTitleAnswer(id);
  return title === null ? null : (title || "Untitled session").toLowerCase().includes(q);
}

function searchSessions(rows, q) {
  const visible = [];
  let pending = false;
  for (const s of rows.filter(passesFilter)) {
    const match = matchesQuery(s, q);
    if (match) visible.push(s);
    if (match === null) pending = true;
  }
  return { visible, pending };
}

/** Consecutive runs of sessions (already newest first) that started on the same day bucket. */
function groupByDay(sessions) {
  const groups = [];
  for (const s of sessions) {
    const d = daysAgo(s.startedAt), key = dayKey(d);
    let g = groups.at(-1);
    if (!g || g.key !== key) { g = { key, name: dayLabel(d), rows: [] }; groups.push(g); }
    g.rows.push(s);
  }
  return groups;
}

/** The list items one day group contributes: its header, then (when open) its loaded rows. */
function groupItems(g, forceOpen) {
  const open = forceOpen || ui.openDays.has(g.key);
  const items = [{ key: `g:${g.key}`, dayKey: g.key, group: true, open, name: g.name, count: g.rows.length, withC: g.rows.filter(s => s.violationCount > 0).length }];
  if (open) for (const s of g.rows) items.push({ key: s.sessionId, s });
  return items;
}

function sessionListState(slot, query) {
  const all = slot?.rows ?? [];
  const { visible, pending } = searchSessions(all, query);
  const total = slot === null ? null : Math.max(slot.total, all.length);
  return { all, visible, total, shown: pending ? null : visible.length };
}

function renderList(slot, sess) {
  const q = ui.sessQuery.trim().toLowerCase();
  const { all, visible, total, shown } = sessionListState(slot, q);
  // Filters and search run over the loaded pages; the total says how many more Load more can bring.
  const narrowed = ui.sessFilter !== "all" || q !== "";
  renderListControls(shown, total, narrowed);
  revealSelectedDay(sess);
  // A chip or a search opens every day group, so what it matches shows instead of hiding in a folded day.
  const items = groupByDay(visible).flatMap(g => groupItems(g, narrowed));
  syncChildren(v.list, items, i => i.key, createListItem, updateListItem);
  setAttr(v.listEmpty, "hidden", total === null || shown === null || items.length > 0);
  renderLoadMore(all.length, total);
  renderPicker(visible, sess);
  if (listHidden) renderHeadPicker(all, sess);
}

function sessionCountText(shown, total, narrowed) {
  if (total === null) return "Loading sessions…";
  if (shown === null) return "Searching sessions…";
  return narrowed ? `${fmt(shown)} of ${fmt(total)} sessions, newest first.` : `${fmt(total)} ${plural(total, "session")}, newest first.`;
}

/** The lead's count, the search box (left alone while the person types in it) and which chip is pressed. */
function renderListControls(shown, total, narrowed) {
  setText(v.lead, sessionCountText(shown, total, narrowed));
  if (v.search.value !== ui.sessQuery && document.activeElement !== v.search) v.search.value = ui.sessQuery;
  for (const c of v.chips.children) setAttr(c, "aria-pressed", String(c.dataset.i === ui.sessFilter));
}

/** A newly selected session opens its day once; after that the person owns the fold. */
function revealSelectedDay(sess) {
  if (sess.sessionId === revealed) return;
  revealed = sess.sessionId;
  ui.openDays.add(dayKey(daysAgo(sess.startedAt)));
}

/** Load more, while the daemon has more pages, with how many of the sessions are loaded. */
function renderLoadMore(loaded, total) {
  const more = total !== null && data.sessions.next !== null;
  setAttr(v.more, "hidden", !more);
  if (more) setText(v.more.firstChild, `Load more · ${fmt(loaded)} of ${fmt(total)} loaded`);
}

/** The narrow layout's Session picker, over the sessions the list shows. */
function renderPicker(visible, sess) {
  syncChildren(v.pick, visible.slice(0, 200), s => s.sessionId, s => h("option", { value: s.sessionId }),
    (o, s) => { setText(o, `${titleOf(s.sessionId)} · ${shortSessionId(s.sessionId, s.host)}`); });
  if (v.pick.value !== sess.sessionId) v.pick.value = sess.sessionId;
}

/** List hidden: the session heading is the picker, over every loaded session (and the selected one, if past them). */
function renderHeadPicker(all, sess) {
  const rows = all.some(s => s.sessionId === sess.sessionId) ? all : [sess, ...all];
  syncChildren(v.hpick, rows, s => s.sessionId, s => h("option", { value: s.sessionId }), (o, s) => { setText(o, titleOf(s.sessionId)); });
  if (v.hpick.value !== sess.sessionId) v.hpick.value = sess.sessionId;
  const title = titleOf(sess.sessionId);
  setText(v.hpickLabel, title); setAttr(v.hpick, "title", title);
}

function renderListToggle() {
  setClass(v.sess, "nolist", listHidden);
  setAttr(v.aside, "hidden", listHidden);
  setAttr(v.title, "hidden", listHidden);
  setAttr(v.hpickWrap, "hidden", !listHidden);
  setAttr(v.listToggle, "aria-pressed", String(!listHidden));
  const label = listHidden ? "Show the session list" : "Hide the session list";
  setAttr(v.listToggle, "title", label); setAttr(v.listToggle, "aria-label", label);
  setText(v.listToggle, listHidden ? "Show list" : "Hide list");
}

/**
 * The session's state: in progress, no end recorded (open but silent), or when it ended, as a time beside its start
 * (with the date only when it ended on another day), so its length reads from the two.
 */
function headerState(st, sess) {
  if (st === "live") return "In progress";
  if (st === "stale") return "No end recorded";
  const sameDay = startOfDay(sess.endedAt) === startOfDay(sess.startedAt);
  return `Ended ${sameDay ? clock(sess.endedAt) : stamp(sess.endedAt)}`;
}

/** A count in the header's stats line, hidden at zero when `hideZero`. */
function setCount(el, n, label, hideZero = false) {
  setAttr(el, "hidden", hideZero && n === 0);
  setText(el, `${fmt(n)} ${label}`);
}

/** "Started Nov 19, 12:09 PM · Ended 12:47 PM", or "Started … · ● In progress · last event 3m ago" while open. */
function renderWhen(sess) {
  const st = openState(sess);
  setText(v.started, `Started ${stamp(sess.startedAt)}`);
  // `data-state`, not the list's live/stale classes, so the separator before it stays the header's "·".
  setAttr(v.state, "data-state", st ?? "ended");
  setText(v.stateText, headerState(st, sess));
  setAttr(v.last, "hidden", st === null);
  setText(v.last, `last event ${ago(lastEventAt(sess))}`);
}

/** "6 events · 5 violations · 3 steered · 7 steers · 1 declined · 1 shared", over the whole session; a count the daemon has not given is left out. */
function renderStats(sess) {
  setCount(v.events, sess.eventCount, "events");
  // The violation count sits here; the controls row below is only the rule filter and Show all events.
  const violations = sessionViolationTotal(sess.sessionId) ?? sess.violationCount ?? null;
  if (violations === null) {
    setAttr(v.violations, "hidden", true);
  } else {
    setCount(v.violations, violations, plural(violations, "violation"));
  }
  // A deep-linked session past the loaded list has no list row, so no steered count to show.
  setCount(v.steered, violationCounts(sess).steered, "steered", true);
  // Steers are events, as the session's status line counts them (decision 0793): they can outnumber its violations.
  setCount(v.steers, sess.steers ?? 0, plural(sess.steers ?? 0, "steer"), true);
  setAttr(v.steers, "title", "Steers that reached the coding agent, as its status line counts them: one violation steered at three edits is three.");
  setCount(v.declined, sessionDeclinedTotal(sess), "declined", true);
  setAttr(v.declined, "title", "Steered violations whose steer the coding agent declined, with its reason on each card.");
  setCount(v.shared, sess.sharedViolations ?? 0, "shared", true);
}

function resumeLabel(rc, st) {
  if (!rc.cmd) return `Find in ${rc.name}`;
  return st === "live" ? "Continue session" : "Resume session";
}

function renderHeader(sess) {
  ensureTitle(sess);
  const title = titleOf(sess.sessionId);
  setText(v.title, title); setAttr(v.title, "title", title);
  // The session's id is in the resume box and the list's search, not on show; tests and links read it here.
  setAttr(v.title.closest(".shead"), "data-session", sess.sessionId);
  renderWhen(sess);
  renderStats(sess);
  const st = openState(sess);
  const rc = resumeCommand(sess);
  setText(v.resume, resumeLabel(rc, st));
  setAttr(v.resume, "aria-expanded", String(ui.resumeOpen));
  // While its box is open the button shows an open state instead of a second primary beside the box's Copy.
  setAttr(v.resume, "class", ui.resumeOpen ? "btn sm open" : "btn sm solid");
  setAttr(v.resumeBox, "hidden", !ui.resumeOpen);
  if (ui.resumeOpen) renderResumeBox(rc);
}

function renderResumeBox(rc) {
  setText(v.resumeLbl, rc.cmd ? `Run this in your terminal to continue the session in ${rc.name}, with its history.` : `Open ${rc.name} in ${rc.cwd} and find the session.`);
  setAttr(v.resumeText, "hidden", !rc.cmd);
  if (rc.cmd && v.resumeText.value !== rc.cmd) v.resumeText.value = rc.cmd;
  setText(v.resumeCopy, rc.cmd ? "Copy command" : "Copy id");
}

/** The rules that logged in the session's loaded violations, most first, ties by title: `{ id, title, count }`. */
function rulesLogged(cs) {
  const counts = new Map();
  for (const c of cs) counts.set(c.finding.ruleId, (counts.get(c.finding.ruleId) ?? 0) + 1);
  return [...counts].map(([id, count]) => {
    const stored = data.rules.get(id);
    return { id, count, title: stored ? ruleTitle(stored) : packRuleOf(id)?.rule.title ?? id };
  }).sort((a, b) => b.count - a.count || a.title.localeCompare(b.title));
}

/** The rule dropdown: All rules, then each rule that logged here with its count; a rule no longer logged lifts the filter. */
function renderRuleFilter(cs) {
  const rules = rulesLogged(cs);
  if (ui.sessRule !== null && !rules.some(r => r.id === ui.sessRule)) ui.sessRule = null;
  setAttr(v.ruleCtl, "hidden", rules.length === 0);
  const options = [{ id: "", title: "All rules", count: cs.length }, ...rules];
  syncChildren(v.rule, options, o => o.id, o => h("option", { value: o.id }), (node, o) => setText(node, `${truncate(o.title, 60)} · ${fmt(o.count)}`));
  const value = ui.sessRule ?? "";
  if (v.rule.value !== value) v.rule.value = value;
  setAttr(v.rule, "title", options.find(o => o.id === value)?.title ?? null);
}

function renderTranscript(sess) {
  const detail = data.sessionDetail.get(sess.sessionId);
  const from = loadedFrom(sess.sessionId);
  // Only as far back as the violations are loaded too, so no turn reads as clean for want of a page.
  const events = (detail?.events ?? []).filter(e => e.observedAt >= from);
  const cs = sessionCorrections(sess.sessionId);
  const total = sessionViolationTotal(sess.sessionId);
  // Placed over every rule, so a card lands where it would unfiltered; the timeline shows only the chosen rule's.
  const turns = placeCorrections(sessionTurns(events), cs);
  if (total === null) setAttr(v.ruleCtl, "hidden", true);
  else renderRuleFilter(cs);
  if (v.showAll.checked !== ui.showAll) v.showAll.checked = ui.showAll;
  const loaded = detail?.loaded === true;
  const violations = sessionFindingsPage(sess.sessionId)?.rows.length ?? 0;
  renderTimeline(v.tl, v.rail, sess, turns, cs, {
    loaded,
    total,
    earlier: loaded && from > -Infinity && {
      events: detail.events.length, eventCount: Math.max(sess.eventCount, detail.events.length), violations, total: total ?? violations,
    },
  });
}

/* ---------- actions ---------- */

function toggleSet(set, key) {
  if (set.has(key)) set.delete(key); else set.add(key);
}

export const actions = {
  ssel: id => selectSession(id),
  jump: id => jumpTo(id),
  etoggle: (id, b) => {
    const wasOpen = b.parentElement.dataset.open === "true";
    if (wasOpen) { ui.openEvents.delete(id); ui.closedEvents.add(id); } else { ui.openEvents.add(id); ui.closedEvents.delete(id); }
    invalidate();
  },
  foldtoggle: id => { toggleSet(ui.openFolds, id); invalidate(); },
  showall: () => { ui.showAll = true; invalidate(); },
  sfilter: id => { ui.sessFilter = id; invalidate(); },
  daytoggle: id => { toggleSet(ui.openDays, id); invalidate(); },
  sessmore: () => loadMore(loadMoreSessions, "sessions"),
  earlier: () => { const s = currentSession(); if (s) loadMore(() => loadEarlier(s.sessionId), "earlier events"); },
  resumetoggle: () => { ui.resumeOpen = !ui.resumeOpen; invalidate(); },
  slisttoggle: () => { listHidden = !listHidden; invalidate(); },
  resumecopy: (_, button) => {
    const s = currentSession(); if (!s) return;
    const rc = resumeCommand(s);
    copyText(rc.cmd ?? s.sessionId, { field: document.getElementById("resumeText"), message: rc.cmd ? "Resume command copied. Run it in your terminal." : "Session id copied.", button });
  },
};

export function onInput(el) {
  if (el.id === "sq") { ui.sessQuery = el.value; invalidate(); }
}

export function onChange(el) {
  if (el.id === "showAll") { ui.showAll = el.checked; invalidate(); }
  else if (el.id === "srule") { ui.sessRule = el.value || null; invalidate(); }
  else if (el.id === "spick" || el.id === "hpick") selectSession(el.value);
}

export function onResize() {
  placeTicks(document.getElementById("rail"), document.getElementById("tl"));
}
