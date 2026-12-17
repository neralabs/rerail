/**
 * What a Rerail update did to the rule packs added here, said after the fact, from the record Rerail keeps of each
 * update (`models/pack-updates.js`). An update adds rules that run as their pack sets them, updates rules and removes
 * rules, with nothing asked in the dashboard, so the dashboard says so where a person meets it:
 *
 * - Overview: one notice. A first line, one paragraph with what the updates did, counted, and a line set a little
 *   apart with where to see the rules and what is new in Rerail (`packUpdateNotice`).
 * - A pack's page: the same for that pack, with one link that ticks New and Updated in the Update filter
 *   (`packUpdateNote`); a language's page gets one notice for its packs, not one per pack. Each has its own ✕.
 * - A rule's row: "New" or "Updated", first on the line under its name (`rowMark`).
 * - While the new rules are listed: how they are set, and a quiet way to set them to Log only, back to Steer, or turn them
 *   off (`bulkBar`). It is not on the notice, so the pack's own settings stay the easy path.
 * - A rule's details: when it arrived or was updated with an update, and what the update changed (`updateRows`).
 * - Settings, About Rerail: the last update's record, which stays after the notices are closed and names the rules the
 *   update removed, each with why and a link to its violations in History (`lastUpdateRow`).
 * - History: a rule an update removed says so, by its name (`removedMark`).
 *
 * The notices, the labels and the filter's ticks last 30 days (`MARK_DAYS`) from the update, each update on its own date; the
 * record and a rule's details stay. Closing a notice is kept per repository in the browser's storage.
 */
import { h, icon, setAttr, setContent, setText } from "../dom.js";
import { andList, fmt, plural } from "../format.js";
import { isLog, isRunning } from "../derive.js";
import { data, ui, ALL_TIME, allFires, repoName, rulesArray } from "../state.js";
import { go, invalidate, writes } from "../shell.js";
import { parseRoute } from "../routes.js";
import { carryTicks, criteria, languageHere, languagesOf } from "../models/rule-search.js";
import { releaseUrl } from "../settings-model.js";
import {
  answeredLog, asPackSets, countsOf, dayOf, headline, isNew, isUpdated, lastUpdate, logging, MARK_DAYS, markedChanges, markedUpdates, marksEnd, marksOver, modesOf,
  movedIn, NAMED_PACKS, newIn, packIdOf, packNames, removedBy, retiredNames, setToLog, steering, tickListsNew, tickHas, tickOf, updatedIn,
} from "../models/pack-updates.js";

/* ---------- closing a notice ---------- */

/* Kept in the browser, per repository, as "Your rules changed" keeps its own. A notice closed stays closed until a
   later update: it is seen up to the newest update still marked. */
const seenKey = (what = "") => `rerail-pack-updates-seen:${data.repository?.repositoryKey ?? ""}${what === "" ? "" : `:${what}`}`;
/** When a notice was closed in this visit, which holds when storage is blocked. */
const seenHere = new Map();
function seen(what = "") {
  const key = seenKey(what), newest = markedUpdates()[0]?.at ?? 0;
  if (seenHere.has(key)) return seenHere.get(key) >= newest;
  try { return (Number(localStorage.getItem(key)) || 0) >= newest; } catch { return false; /* storage blocked: as never closed */ }
}
function dismiss(what = "") {
  const key = seenKey(what), now = Date.now();
  seenHere.set(key, now);
  try { localStorage.setItem(key, String(now)); } catch { /* private mode: closed for this visit */ }
}

/* ---------- the pieces of a notice ---------- */

/** A link inside a sentence: it wraps with the sentence, which a button cannot. */
const inlineLink = (act, target, label) => h("span.textlink.inline", { role: "link", tabindex: "0", "data-act": act, "data-i": target }, label);
/** A link that opens or closes something in place: a real button, so Enter and Space work and it says whether it is open. */
const foldButton = (act, open, label) => h("button.linkbtn", { type: "button", "data-act": act, "aria-expanded": String(open) }, label);
const dotted = links => links.flatMap((link, i) => (i === 0 ? [link] : [" · ", link]));

/** Settings' record of the last update (`#settings?section=about`). */
const RECORD = "settings?section=about";
/** The rules an update removed that were on come last: they are in no list any more, so their count opens the record. */
function removedText(removed) {
  const R = removed.length;
  return R === 0 ? [] : [" ", inlineLink("purecordopen", "", `${fmt(R)} ${plural(R, "rule that was on", "rules that were on")}`), ` ${plural(R, "was", "were")} removed.`];
}
/**
 * A pack an update retired into another, in a repository that had added it: "Rerail retired the Django REST framework
 * pack. Its 6 rules are in Django now, with their settings and history." `where` names the pack they are in ("this
 * pack" on that pack's page). With `link`, "Its 6 rules" opens them.
 */
function retiredText(retired, moved, where, link = null) {
  if (retired.length === 0 || moved.length === 0) return [];
  const M = moved.length, its = `${plural(retired.length, "Its", "Their")} ${fmt(M)} ${plural(M, "rule")}`;
  return [" ", h("span", null, `Rerail retired ${retiredNames(retired)}. `, link ? link(its) : its, ` ${plural(M, "is", "are")} in ${where} now, with ${plural(M, "its", "their")} settings and history.`)];
}

let moreOpen = false;
/** The updated packs as links, "Python, Django, SQLAlchemy and 3 more": past four, the rest sit behind "N more". */
function packLinkList(entries, act) {
  const all = moreOpen || entries.length <= NAMED_PACKS + 1;
  const links = (all ? entries : entries.slice(0, NAMED_PACKS)).map(entry => inlineLink(act, entry.pack.id, entry.pack.name));
  if (!all) links.push(foldButton("pumore", false, `${fmt(entries.length - NAMED_PACKS)} more`));
  return links.flatMap((link, i) => (i === 0 ? [link] : [i === links.length - 1 ? " and " : ", ", link]));
}

/** The link to a version's release notes on GitHub, as Settings writes it. */
const whatsNew = version => h("a.rel", { href: releaseUrl(version), target: "_blank", rel: "noopener noreferrer", title: `Rerail ${version}’s release notes, on GitHub` }, `What’s new in Rerail ${version}`, " ↗");

const banner = (act, target, ...lines) => h("div.welcome.changed.updated", { role: "status" }, icon("rocket", 22), h("div", null, ...lines),
  h("button.x", { "data-act": act, "data-i": target, "aria-label": "Dismiss" }, "✕"));

/* ---------- Overview: what the updates changed ---------- */

/**
 * Overview's notice for the updates whose rules are still marked: Rerail's own version first, then the packs; the
 * counts of new, updated and removed rules, each a link to its list when one pack moved; then where to see the rules
 * and what is new in Rerail. It asks for nothing, so it has no button but its ✕.
 */
export function packUpdateNotice() {
  const entries = markedChanges();
  if (entries.length === 0 || seen()) return null;
  const fresh = entries.flatMap(e => e.fresh), changed = entries.flatMap(e => e.changed), removed = entries.flatMap(e => e.removed), one = entries.length === 1 ? entries[0].pack.id : null;
  // The retired packs: said after the counts, in the same paragraph. With one pack they went into, "Its 6 rules" opens them there.
  const moved = entries.flatMap(e => e.moved), retired = entries.flatMap(e => e.retired), into = entries.filter(e => e.moved.length > 0);
  const gone = retiredText(retired, moved, andList(into.map(e => e.pack.name)), into.length === 1 ? words => inlineLink("pushowmoved", into[0].pack.id, words) : null);
  const chose = answeredLog(fresh).length > 0;
  // One pack: the counts are the links to its lists. Several: the packs are the links, and each pack's page says its own counts.
  const wrap = one === null ? undefined : (kind, words) => inlineLink(kind === "new" ? "pushownew" : "pushowupdated", one, words);
  const which = fresh.length > 0 && changed.length > 0 ? "the new and updated rules" : fresh.length > 0 ? "the new rules" : "the updated rules";
  const core = markedUpdates()[0].core;
  return banner("pudismiss", "",
    h("b", null, headline(entries)),
    h("p", null, ...countsOf(fresh, changed, wrap), ...removedText(removed), ...gone),
    // The footer line, set apart from the counts: how new rules start, where to see them, what is new in Rerail.
    h("p.foot", null,
      // Said only while it is true: once a person sets a new rule another way, the counts above say how they are set.
      fresh.length > 0 && fresh.every(asPackSets) ? "New rules start as their pack sets them. " : "",
      ...(chose ? ["To set new rules to Steer, open ", ...packLinkList(entries, "pushownew"), ". "]
        : one === null && fresh.length + changed.length > 0 ? [`See ${which} in `, ...packLinkList(entries, "pushowpack"), ". "] : []),
      core === null ? null : whatsNew(core.to)));
}
const entriesKey = entries => entries.map(e => [e.pack.id, e.times, e.since, e.fresh.map(s => [s.rule.id, s.enabled, isLog(s), isRunning(s)]), e.changed.length, e.removed.length, e.moved.length]);
export const packUpdateNoticeKey = () => {
  const entries = markedChanges();
  return JSON.stringify([seen(), moreOpen, markedUpdates().map(u => u.at), entriesKey(entries), answeredLog(entries.flatMap(e => e.fresh)).map(s => allFires(s.rule.id))]);
};

/* ---------- a pack's page, and a language's ---------- */

/** Whether the Update filter's ticks are exactly `values`: the list a link would open is the one that shows. */
const onlyTicked = (...values) => criteria.update.size === values.length && values.every(value => criteria.update.has(value));
/** The one link of a pack's or a language's notice: the ticks it sets and what it reads. */
function showLink(F, C) {
  return F > 0 && C > 0 ? [["new", "updated"], "Show the new and updated rules"]
    : F > 0 ? [["new"], `Show the new ${plural(F, "rule")}`]
    : C > 0 ? [["updated"], `Show the updated ${plural(C, "rule")}`] : null;
}

/**
 * A language's page lists rules from several packs, so it gets one notice for the updates, not one per pack: the packs
 * they moved that have rules for this language, the counts of the rules on this page, and the same one link.
 */
function languageNote(language) {
  const key = `language:${language}`;
  if (seen(key)) return null;
  const here = stored => languagesOf(stored).includes(language);
  const entries = markedChanges().map(e => ({ ...e, fresh: e.fresh.filter(here), changed: e.changed.filter(here), moved: e.moved.filter(here) }))
    .filter(e => e.fresh.length + e.changed.length + e.moved.length > 0);
  if (entries.length === 0) return null;
  const fresh = entries.flatMap(e => e.fresh), changed = entries.flatMap(e => e.changed);
  const times = Math.max(...entries.map(e => e.times)), since = Math.min(...entries.map(e => e.since));
  const packs = entries.length === 1 ? `the ${entries[0].pack.name} pack` : entries.length <= NAMED_PACKS ? `the ${packNames(entries)} packs` : `${fmt(entries.length)} rule packs`;
  const show = showLink(fresh.length, changed.length);
  return banner("pudismisspack", key,
    h("b", null, times > 1 ? `Rerail updated ${packs} since ${dayOf(since)}.` : `Rerail updated ${packs} on ${dayOf(entries[0].at)}.`),
    h("p", null, ...countsOf(fresh, changed), ...removedText(entries.flatMap(e => e.removed))),
    h("p.foot", null, ...dotted([
      show !== null && !onlyTicked(...show[0]) ? inlineLink("pushowlanguage", `${language}|${show[0].join(",")}`, show[1]) : null,
      criteria.update.size > 0 ? inlineLink("pushowlanguage", `${language}|`, "Show all rules") : null,
    ].filter(Boolean))));
}

/**
 * Under a pack's heading: what the updates still marked did to this pack, in one paragraph, and one link that ticks
 * New and Updated in the Update filter. Its first line names the pack, so it does not read as Overview's notice
 * again, and counts this pack's own updates. It stays while the list holds those rules, so the list says what it is,
 * with "Show all rules" beside it. On a language's page (`pack` null) it is the language's one notice.
 */
export function packUpdateNote(pack) {
  if (!pack) return languageHere() === null ? null : languageNote(languageHere());
  const entry = markedChanges().find(e => e.pack.id === pack.id);
  if (entry === undefined || seen(pack.id)) return null;
  const title = entry.times > 1 ? `Rerail updated the ${pack.name} pack ${fmt(entry.times)} times since ${dayOf(entry.since)}. It is on ${entry.pack.to} now.`
    : `Rerail updated the ${pack.name} pack to ${entry.pack.to} on ${dayOf(entry.at)}.`;
  const show = showLink(entry.fresh.length, entry.changed.length);
  // "Its 6 rules" lists them; while they are listed it is plain text, and "Show all rules" leads back.
  const gone = retiredText(entry.retired, entry.moved, "this pack", onlyTicked("moved") ? null : words => inlineLink("pushowmoved", pack.id, words));
  return banner("pudismisspack", pack.id,
    h("b", null, title),
    h("p", null, ...countsOf(entry.fresh, entry.changed), ...removedText(entry.removed), ...gone),
    h("p.foot", null, ...dotted([
      show !== null && !onlyTicked(...show[0]) ? inlineLink("pushowpack", `${pack.id}|${show[0].join(",")}`, show[1]) : null,
      criteria.update.size > 0 ? inlineLink("pushowpack", `${pack.id}|`, "Show all rules") : null,
    ].filter(Boolean))));
}
export const packUpdateNoteKey = pack => {
  const what = pack?.id ?? (languageHere() === null ? null : `language:${languageHere()}`);
  return what === null ? "" : JSON.stringify([what, seen(what), [...criteria.update], entriesKey(markedChanges())]);
};

/* ---------- a rule's row ---------- */

/**
 * A row's "New" or "Updated" label, into `span`, the first thing on the line under the rule's name: a label, not a
 * control. Each rule is marked from its own update's date; the hover says which update and until when.
 */
export function rowMark(span, stored) {
  const kind = isNew(stored) ? "new" : isUpdated(stored) ? "updated" : null;
  setAttr(span, "hidden", kind === null);
  if (kind === null) return;
  const update = kind === "new" ? newIn(stored) : updatedIn(stored), until = ` Marked until ${dayOf(marksEnd(update))}.`;
  setText(span, kind === "new" ? "New" : "Updated");
  setAttr(span, "data-kind", kind);
  setAttr(span, "title", kind === "new" ? `New with the Rerail update on ${dayOf(update.at)}.${until}`
    : `Updated with the Rerail update on ${dayOf(update.at)}. Open the rule to see what the update changed.${until}`);
}

/* ---------- the new rules, set together ---------- */

let bar = null;
/** The new rules the line last counted, by id: its buttons act on these and no others. */
let counted = new Set();
/**
 * Over the rule table `table`, while the Update filter lists the new rules: how they are set, and a quiet way to set
 * the steering ones to Log only, set the ones a person moved to Log only back to Steer, or turn them all off. It counts the
 * rows that show (`shown`), so with a word in the search box it counts, and sets, only the rules that match.
 */
export function bulkBar(table, shown, pack) {
  if (bar === null) bar = h("div.newbar");
  // Under New and Updated together the line still speaks of the new rules only: they are the ones set together.
  const ticks = [...criteria.update].filter(tickListsNew);
  const rules = ticks.length === 0 ? [] : shown.filter(stored => ticks.some(value => tickHas(value, stored)));
  counted = new Set(rules.map(stored => stored.rule.id));
  if (rules.length === 0) { bar.remove(); return; }
  if (bar.nextSibling !== table) table.before(bar);
  const steer = steering(rules), log = logging(rules), back = setToLog(rules), running = rules.filter(isRunning), modes = modesOf(rules);
  const the = n => (rules.length === 1 ? "it" : `the ${fmt(n)}`);
  setContent(bar, JSON.stringify([pack?.id, rules.length, steer.length, log.length, back.length, running.length]), () => h("div.newbarrow", null,
    // "12 new rules: 9 steer and 3 log only."; when they all do the same, "1 new rule steers."
    h("span", null, modes.length === 1 ? `${fmt(rules.length)} new ${plural(rules.length, "rule")} ${modes[0][1]}.`
      : `${fmt(rules.length)} new ${plural(rules.length, "rule")}: ${andList(modes.map(([n, does]) => `${fmt(n)} ${does}`))}.`),
    h("span.grow"),
    steer.length > 0 ? h("button.btn.sm.ghost.link", { "data-act": "putolog" }, `Set ${the(steer.length)} to Log only`) : null,
    // Back to Steer only for the rules their pack starts on Steer; a rule its pack starts on Log stays.
    steer.length === 0 && back.length > 0 ? h("button.btn.sm.ghost.link", { "data-act": "putosteer" }, `Set ${back.length === log.length ? the(back.length) : `${fmt(back.length)} back`} to Steer`) : null,
    running.length > 0 ? h("button.btn.sm.ghost.link", { "data-act": "puoff" }, rules.length === 1 ? "Turn it off" : running.length === rules.length ? `Turn all ${fmt(rules.length)} off` : `Turn the ${fmt(running.length)} off`) : null));
}

/** The new rules the line counted, as they are now. */
const countedRules = () => rulesArray().filter(stored => counted.has(stored.rule.id));
/* A link to a list: the pack's page (or a language's) opens with the link's ticks, and nothing else applied. A page
   starts with no filter each time it opens; a notice's link takes its ticks along, as "Search all packs" does. */
function showIn(id, values, view = "pack") {
  carryTicks(values.map(value => `update:${value}`), `${view}:${id}`);
  go(parseRoute(`${view}/${id}`));
}
/** "python|new,updated" → the place and its ticks; "python|" is the place with every rule. */
const placeAndTicks = target => { const [id, values = ""] = target.split("|"); return [id, values === "" ? [] : values.split(",")]; };
/* The toasts are the dashboard's own wording for a mode change ("Changed from Steer to Log"), with how many rules:
   the dashboard's toasts and its switch say "Log" where these notices say "Log only". */
const modeToast = (n, from, to) => `Changed ${fmt(n)} new ${plural(n, "rule")} from ${from} to ${to}`;

let recordOpen = false;

/** The actions of every piece here; Overview, the rule lists and Settings spread them into their own. */
export const packUpdateActions = {
  pudismiss: () => { dismiss(); invalidate(); },
  pudismisspack: what => { dismiss(what); invalidate(); },
  pushownew: id => showIn(id, ["new"]),
  pushowupdated: id => showIn(id, ["updated"]),
  pushowmoved: id => showIn(id, ["moved"]),
  // A pack's page: "python|new,updated" from its notice or the record, "python|" for the page as it is.
  pushowpack: target => showIn(...placeAndTicks(target)),
  pushowlanguage: target => showIn(...placeAndTicks(target), "language"),
  pumore: () => { moreOpen = true; invalidate(); },
  purecord: () => { recordOpen = !recordOpen; invalidate(); },
  // From a notice's count of removed rules: the record, open at the rules it names.
  purecordopen: () => { recordOpen = true; go(parseRoute(RECORD)); },
  // A removed rule's violations: History on that rule, since install, so the list holds every violation the link counted.
  puhistory: id => { ui.range = ALL_TIME; go(parseRoute(`history?rule=${encodeURIComponent(id)}`)); },
  putolog: () => { const ids = steering(countedRules()).map(s => s.rule.id); writes.setMode(ids, "log", modeToast(ids.length, "Steer", "Log"), "Couldn’t set the new rules to Log only"); },
  putosteer: () => { const ids = setToLog(countedRules()).map(s => s.rule.id); writes.setMode(ids, "steer", modeToast(ids.length, "Log", "Steer"), "Couldn’t set the new rules to Steer"); },
  puoff: () => { const ids = countedRules().filter(isRunning).map(s => s.rule.id); writes.setEnabled(ids, false, `${fmt(ids.length)} new ${plural(ids.length, "rule is", "rules are")} off.`, "Couldn’t turn the new rules off"); },
};

/* ---------- Settings, About Rerail: the last update's record ---------- */

/** Where the documentation says why a rule pack removes a rule, and what a person can do. */
const REMOVED_DOCS = "https://neralabs.github.io/rerail/rule-packs#removed-rules";
const FULL_DAY = new Intl.DateTimeFormat("en-US", { day: "numeric", month: "short", year: "numeric" });
/** The record stays short: this many packs show; the other packs and the removed rules are one click away. */
const SHOWN_PACKS = 3;

/** The packs of an update the record lists: every pack it moved here, with the update's own lists. */
const recordPacks = update => update.packs.map(pack => ({ pack, retired: update.retired.filter(gone => gone.into === pack.id) }));

/**
 * A row of About Rerail, under Installed: what the last update did in this repository, per updated pack, with links
 * to the pack's new and updated rules and the names of the rules it removed. It is a snapshot of that day: its counts
 * are the update's own and do not move when a person changes a rule afterwards. It does not go away with the notices.
 * Under it, one line for each earlier update whose rules are still marked. Null while Rerail has recorded no update.
 */
export function lastUpdateRow() {
  const update = lastUpdate();
  if (update === null) return null;
  const entries = recordPacks(update);
  const core = update.core === null || update.core.from === update.core.to ? "" : `Rerail ${update.core.from} → ${update.core.to}. `;
  if (entries.length === 0 && core === "") return null;
  const line = (...kids) => h("div.recline", null, ...kids);
  const group = (...kids) => h("div.recgroup", null, ...kids);
  const listOf = items => h("ul.reclist", null, ...items);
  const where = repoName() || "this repo";
  // With one update marked, a count's link ticks the filter's own choice. With more, the choice for that one update.
  const several = markedUpdates().filter(u => u.packs.length > 0).length > 1;
  // A count is a link only while its list has a rule in it: after that update's marks end it is plain text.
  const count = (kind, pack, u, label) => (marksOver(u) ? label : inlineLink("pushowpack", `${pack.id}|${several ? tickOf(kind, u) : tickOf(kind)}`, label));
  const parts = ({ pack, retired }, u) => {
    const F = pack.added.length, C = pack.updated.length, R = pack.removed.length, M = pack.moved.length;
    return [
      F > 0 ? count("new", pack, u, `${fmt(F)} new ${plural(F, "rule")}`) : null,
      C > 0 ? count("updated", pack, u, `${fmt(C)} updated ${plural(C, "rule")}`) : null,
      R > 0 ? `${fmt(R)} removed ${plural(R, "rule")}` : null,
      // The rules of a pack the update retired into this one: not new, so counted apart, with where they came from.
      M > 0 && retired.length > 0 ? h("span", null, count("moved", pack, u, `${fmt(M)} ${plural(M, "rule")}`), ` from ${retiredNames(retired)}, which Rerail retired`) : null,
    ].filter(Boolean).flatMap((part, i) => (i === 0 ? [part] : [", ", part]));
  };
  /** "Python 0.3.2 → 0.4.0: 12 new rules, 20 updated rules." A pack the update changed no counted rule of says its versions alone. */
  const versions = (entry, u) => { const said = parts(entry, u); return [`${entry.pack.name} ${entry.pack.from} → ${entry.pack.to}`, ...(said.length === 0 ? [] : [": ", ...said]), "."]; };
  const removed = update.removed;
  const anyMarked = entries.some(({ pack }) => pack.added.length + pack.updated.length > 0);
  // Long when a pack or a removed rule would not fit the short form; then it opens and closes.
  const more = entries.length - SHOWN_PACKS;
  const hidden = [
    more > 0 ? `${fmt(more)} more ${plural(more, "rule pack")}` : null,
    removed.length > 0 ? `the ${fmt(removed.length)} removed ${plural(removed.length, "rule")}` : null,
  ].filter(Boolean);
  const long = hidden.length > 0, open = !long || recordOpen;
  /* A removed rule: its name, the pack's line of why it went, and, if it had violations, how many are in History (the
     record's own count: a removed rule gets no more). That count is a link to the rule's violations there; a rule
     that had none has nothing to open. */
  const removedLine = rule => {
    const n = rule.violations;
    return h("li", null, `${rule.title}.${rule.why === "" ? "" : ` ${rule.why}`}`, ...(n === 0 ? [] : [" ", inlineLink("puhistory", rule.id, `${fmt(n)} ${plural(n, "violation")} in History`)]));
  };
  // The earlier updates whose rules are still marked, newest first, one line each.
  const earlier = data.packUpdates.slice(1).filter(u => !marksOver(u)).map(u => {
    const moved = recordPacks(u), versionsOf = u.core === null || u.core.from === u.core.to ? "" : `Rerail ${u.core.from} → ${u.core.to}. `;
    if (moved.length === 0) return h("li", null, `${dayOf(u.at)}: ${versionsOf}It updated no rule pack in ${where}.`);
    return h("li", null, `${dayOf(u.at)}: ${versionsOf}`, ...moved.flatMap((entry, i) => [i === 0 ? "" : " ", ...versions(entry, u)]), ` Marked until ${dayOf(marksEnd(u))}.`);
  });
  return h("div.srow2.lastupdate", null,
    h("div.rt", null, "Last update", h("div.sub", null,
      entries.length === 0 ? group(line(`${core}It updated no rule pack in ${where}.`)) : group(
        line(`${core}In ${where}, it updated ${fmt(entries.length)} ${plural(entries.length, "rule pack")}:`),
        listOf((open ? entries : entries.slice(0, SHOWN_PACKS)).map(entry => h("li", null, ...versions(entry, update)))),
        !anyMarked ? null : line(`Rerail ${marksOver(update) ? "marked" : "marks"} these rules New and Updated until ${dayOf(marksEnd(update))}.`)),
      removed.length === 0 || !open ? null : group(
        line(`${fmt(removed.length)} removed ${plural(removed.length, "rule")}, which Rerail no longer checks for:`),
        // Each with the pack's own line of why it went; then where the docs explain it.
        listOf(removed.map(removedLine)),
        h("div.relline", null, h("a.rel", { href: REMOVED_DOCS, target: "_blank", rel: "noopener noreferrer", title: "Rerail’s documentation, on why a rule pack removes a rule" }, "Why a rule pack removes a rule", " ↗"))),
      long ? h("div.recline.recfold", null, foldButton("purecord", open, open ? "Show less" : `Show ${hidden.join(" and ")}`)) : null,
      earlier.length === 0 ? null : group(line(`Earlier updates in the last ${fmt(MARK_DAYS)} days:`), listOf(earlier)))),
    h("span.val", null, FULL_DAY.format(new Date(update.at))));
}

/** What Settings' draw key needs from the record: the updates, which of them are still marked, and whether it is open. */
export const lastUpdateKey = () => (lastUpdate() === null ? "" : JSON.stringify([data.packUpdates.map(u => [u.at, marksOver(u)]), recordOpen]));

/* ---------- a rule's details: rows under Source ---------- */

/**
 * The rows of a rule's Source (`rows`, as `editRows` gives them), with when the rule arrived or was updated with an
 * update, and what the update changed. "What the update changed" is not "What changed", which is a person's own edit
 * of a rule. These rows stay after the marks end, for as long as Rerail keeps the record.
 */
export function updateRows(rows, stored, fmtDay) {
  const added = newIn(stored), updated = updatedIn(stored), came = movedIn(stored);
  const packIn = update => update.packs.find(pack => pack.id === packIdOf(stored));
  if (came !== undefined) {
    // A rule of a retired pack keeps its own "Added" date: it was in the repository all along. One row says where it came from.
    const pack = packIn(came), how = pack ? `, with a Rerail update (${pack.name} ${pack.from} → ${pack.to})` : ", with a Rerail update";
    rows = [...rows, ["Moved", `${fmtDay(came.at)}, from the ${came.moved.get(stored.rule.id).name} pack${how}`]];
  }
  if (added !== undefined) {
    const pack = packIn(added), how = pack ? `, with a Rerail update (${pack.name} ${pack.to})` : ", with a Rerail update";
    return rows.map(row => (row[0] === "Added" ? ["Added", `${fmtDay(added.at)}${how}`] : row));
  }
  if (updated === undefined) return rows;
  const pack = packIn(updated), how = pack ? `, with a Rerail update (${pack.name} ${pack.from} → ${pack.to})` : ", with a Rerail update";
  const change = updated.changed.get(stored.rule.id);
  return [...rows, ["Updated", `${fmtDay(updated.at)}${how}`], ...(change === "" ? [] : [["What the update changed", change]])];
}
export const updateRowsKey = stored => `${newIn(stored)?.at ?? ""}|${updatedIn(stored)?.at ?? ""}|${movedIn(stored)?.at ?? ""}`;

/* ---------- History: a rule an update removed ---------- */

/** In place of "Deleted rule" on a removed rule's History: that Rerail's update removed it, when, and why; null for any other rule. */
export const removedMarkKey = id => removedBy(id)?.update.at ?? null;
export function removedMark(id) {
  const found = removedBy(id);
  return found === null ? null : h("span", null, `Removed with the Rerail update on ${dayOf(found.update.at)}.${found.rule.why === "" ? "" : ` ${found.rule.why}`}`);
}
