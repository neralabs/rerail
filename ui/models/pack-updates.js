/**
 * What Rerail's updates did to the rule packs added here, from the record Rerail keeps of each update
 * (`data.packUpdates`, newest first; `toPackUpdates` reads it): the rules an update added, the rules that were on and
 * it updated or removed, and the rules of a pack it retired into another. Each list is a snapshot taken when the
 * update ran. Nothing here touches the DOM (`render/pack-updates.js` draws it).
 *
 * - What an update did to a rule is a fact and stays: Settings' record and a rule's details say it for as long as
 *   Rerail keeps the record.
 * - The marks built on it end `MARK_DAYS` after that update, each update on its own date: a row's New or Updated
 *   label, the Update filter's ticks, and the notices.
 * - The Update filter is one more set of ticks beside Risk, Tag and State (`rule-search.js`): New, Updated, and the
 *   rules that came from a retired pack; a link of Settings' record ticks one update's rules (`new@<when>`).
 *
 * Words: a rule its pack's new version changed is "updated", since Rerail's update did it; "Edited" stays the word
 * for a person's own edit (`render/rule-changes.js`). A rule of a retired pack is not new: it was here all along.
 */
import { andList, fmt, plural } from "../format.js";
import { isLog, isRunning } from "../derive.js";
import { data, allFires, attachedPackOf, packOfRule, packRuleOf, rulesArray } from "../state.js";

const DAY_MS = 24 * 60 * 60 * 1000;
/** How long a rule stays marked New or Updated after the update that did it. */
export const MARK_DAYS = 30;

/* ---------- the record ---------- */

const text = value => (typeof value === "string" ? value : "");
const list = value => (Array.isArray(value) ? value : []);
const withId = entry => typeof entry?.id === "string" && entry.id !== "";

/** One update as the page keeps it; null for an entry without a time. */
function toUpdate(raw) {
  if (!Number.isFinite(raw?.at)) return null;
  const retired = list(raw.retired).filter(withId).map(gone => ({ id: gone.id, name: text(gone.name) || gone.id, into: text(gone.into) }));
  const retiredName = new Map(retired.map(gone => [gone.id, gone.name]));
  const packs = list(raw.packs).filter(withId).map(pack => ({
    id: pack.id, name: text(pack.name) || pack.id, from: text(pack.from), to: text(pack.to),
    added: list(pack.added).filter(id => typeof id === "string"),
    updated: list(pack.updated).filter(withId).map(rule => ({ id: rule.id, change: text(rule.change) })),
    removed: list(pack.removed).filter(withId).map(rule => ({
      id: rule.id, packId: pack.id, title: text(rule.title) || rule.id, why: text(rule.why), violations: Number.isFinite(rule.violations) && rule.violations > 0 ? rule.violations : 0,
    })),
    moved: list(pack.moved).filter(withId).map(rule => ({ id: rule.id, from: text(rule.from) })),
  }));
  return {
    at: raw.at,
    // Rerail's own versions; the same twice, or none, when only the rule packs moved (`rerail packs update`).
    core: typeof raw.core?.to === "string" && raw.core.to !== "" ? { from: text(raw.core.from) || raw.core.to, to: raw.core.to } : null,
    packs, retired,
    // The answer at the update: the new rules that would steer were set to Log.
    newRulesSetToLog: raw.newRulesSetToLog === true,
    fresh: new Set(packs.flatMap(pack => pack.added)),
    changed: new Map(packs.flatMap(pack => pack.updated.map(rule => [rule.id, rule.change]))),
    removed: packs.flatMap(pack => pack.removed),
    moved: new Map(packs.flatMap(pack => pack.moved.map(rule => [rule.id, { id: rule.from, name: retiredName.get(rule.from) ?? rule.from }]))),
  };
}

/**
 * The updates Rerail recorded for the scoped repository, as the daemon lists them, newest first. Each is
 * `{ at, core: { from, to }, newRulesSetToLog?, packs, retired }`; a pack is `{ id, name, from, to, added: [rule id],
 * updated: [{ id, change }], removed: [{ id, title, why, violations }], moved: [{ id, from }] }` and a retired pack
 * `{ id, name, into }`. `updated` and `removed` hold the rules that were on when the update ran; a removed rule's
 * `violations` is how many it had in History then, which is every one it will have. Anything else is
 * left out, so a daemon that sends no record shows nothing.
 */
export const toPackUpdates = raw => list(raw).map(toUpdate).filter(Boolean).sort((a, b) => b.at - a.at);

const updates = () => data.packUpdates;
/** The last update Rerail recorded here, whether or not its rules are still marked; null when there is none. */
export const lastUpdate = () => updates()[0] ?? null;
/** The last day an update's rules are marked. */
export const marksEnd = update => update.at + MARK_DAYS * DAY_MS;
export const marksOver = update => Date.now() > marksEnd(update);
/** The updates whose rules are still marked, newest first. */
export const markedUpdates = () => updates().filter(update => !marksOver(update));

/* ---------- which rules ---------- */

/** The update that added a rule, updated it, or brought it here from a pack it retired; undefined when none did. */
export const newIn = stored => updates().find(update => update.fresh.has(stored.rule.id));
export const updatedIn = stored => updates().find(update => update.changed.has(stored.rule.id));
export const movedIn = stored => updates().find(update => update.moved.has(stored.rule.id));
const stillMarked = update => update !== undefined && !marksOver(update);
export const isNew = stored => stillMarked(newIn(stored));
export const isUpdated = stored => stillMarked(updatedIn(stored));
export const isMoved = stored => stillMarked(movedIn(stored));
/** The pack a rule is in. */
export const packIdOf = stored => (attachedPackOf(stored) ?? packOfRule(stored))?.id;

/**
 * What `from` (updates, newest first) did in this repository, per pack they moved: the rules here they added
 * (`fresh`), the rules that were on and they updated (`changed`) or removed (`removed`), and the rules that came from
 * a pack they retired (`moved`, the packs in `retired`). `times` is how many of them moved the pack, `since` when the
 * first did, `at` when the last did. A pack they changed no such rule of is left out.
 */
export function changesOf(from) {
  const rules = rulesArray(), byPack = new Map();
  for (const update of from) {
    for (const pack of update.packs) {
      const mine = rules.filter(stored => packIdOf(stored) === pack.id);
      const entry = byPack.get(pack.id)
        ?? { pack: { id: pack.id, name: pack.name, from: pack.from, to: pack.to }, at: update.at, since: update.at, times: 0, fresh: [], changed: [], removed: [], moved: [], retired: [] };
      // Newest first: an earlier update moves the pack's first version, and the day it was first updated, back.
      entry.pack.from = pack.from; entry.since = update.at; entry.times += 1;
      entry.fresh.push(...mine.filter(stored => update.fresh.has(stored.rule.id)));
      entry.changed.push(...mine.filter(stored => update.changed.has(stored.rule.id)));
      entry.removed.push(...pack.removed);
      entry.moved.push(...mine.filter(stored => update.moved.has(stored.rule.id)));
      entry.retired.push(...update.retired.filter(gone => gone.into === pack.id));
      byPack.set(pack.id, entry);
    }
  }
  return [...byPack.values()].filter(entry => entry.fresh.length + entry.changed.length + entry.removed.length + entry.moved.length > 0);
}
/** The same for the updates whose rules are still marked: what the notices count. */
export const markedChanges = () => (data.loaded ? changesOf(markedUpdates()) : []);

/* ---------- how the new rules are set ---------- */

export const steering = rules => rules.filter(stored => isRunning(stored) && !isLog(stored));
export const logging = rules => rules.filter(stored => isRunning(stored) && isLog(stored));
/** The rules on Log that their pack starts on Steer: the ones a person, or the answer at the update, set to Log only. */
export const setToLog = rules => logging(rules).filter(stored => packRuleOf(stored.rule.id)?.rule.mode === "steer");
/** Whether a rule is still on or off, and on Steer or Log, as its pack starts it. */
export function asPackSets(stored) {
  const rule = packRuleOf(stored.rule.id)?.rule;
  return rule !== undefined && stored.enabled === rule.on && (!rule.on || isLog(stored) === (rule.mode === "log"));
}
/** How `rules` are set now, as the pieces of a list: `[14, "steer"]`, `[4, "log only"]`, `[1, "is off"]`. The
 * notices call the mode "Log only", so a person reads that the coding agent is not told. */
export function modesOf(rules) {
  const steer = steering(rules).length, log = logging(rules).length, off = rules.length - steer - log;
  return [
    steer > 0 ? [steer, plural(steer, "steers", "steer")] : null,
    log > 0 ? [log, `${plural(log, "logs", "log")} only`] : null,
    off > 0 ? [off, `${plural(off, "is", "are")} off`] : null,
  ].filter(Boolean);
}
/** Of the new rules `fresh`, the ones still on Log because the person answered so at the update that added them. */
export const answeredLog = fresh => setToLog(fresh).filter(stored => newIn(stored)?.newRulesSetToLog === true);

/* ---------- what a notice says ---------- */

const DAY = new Intl.DateTimeFormat("en-US", { day: "numeric", month: "short" });
/** "Dec 3", as the dashboard writes a day ("Dec 3, 2026" in a rule's details), without the year. */
export const dayOf = time => DAY.format(new Date(time));

/** Past this many updated packs a notice counts them in its first line and lists three, with the rest one click away. */
export const NAMED_PACKS = 3;
export const packNames = entries => andList(entries.map(entry => entry.pack.name));

/**
 * Overview's first line, over `entries` (`markedChanges`): "Rerail updated to 0.3.7 on Dec 3, and updated the Python
 * pack." Rerail itself first, then the packs; with several updates still marked, how many and since when.
 */
export function headline(entries) {
  const marked = markedUpdates(), last = marked[0];
  const packs = entries.length === 1 ? `the ${entries[0].pack.name} pack`
    : entries.length <= NAMED_PACKS ? `${fmt(entries.length)} rule packs: ${packNames(entries)}` : `${fmt(entries.length)} rule packs`;
  if (marked.length > 1) return `Rerail updated ${fmt(marked.length)} times since ${dayOf(marked.at(-1).at)}, and updated ${packs}.`;
  return last.core === null || last.core.from === last.core.to ? `Rerail updated ${packs} on ${dayOf(last.at)}.`
    : `Rerail updated to ${last.core.to} on ${dayOf(last.at)}, and updated ${packs}.`;
}

/**
 * What the updates did to `fresh` and `changed`, as the pieces of one paragraph: "3 new rules steer and 1 rule that
 * was on was updated." `wrap(kind, text)` turns a count into its link ("new" or "updated"); without it every piece is
 * text. "That were on": the count is the update's own, taken when it ran, so it stays true if a person turns one off
 * later.
 */
export function countsOf(fresh, changed, wrap = (kind, words) => words) {
  const F = fresh.length, C = changed.length, out = [];
  const chosen = answeredLog(fresh);
  const newRules = wrap("new", `${fmt(F)} new ${plural(F, "rule")}`);
  const updated = C === 0 ? [] : [wrap("updated", `${fmt(C)} ${plural(C, "rule that was on", "rules that were on")}`), ` ${plural(C, "was", "were")} updated.`];
  if (F > 0 && chosen.length > 0) {
    // The answer at the update: said first, with what those rules logged since, so the person can judge Steer. Then
    // the other new rules, so every new rule is accounted for. A new rule's violations are all since it arrived.
    const logged = chosen.reduce((sum, stored) => sum + allFires(stored.rule.id), 0);
    const who = chosen.length === F ? plural(F, "It is", "They are") : `${fmt(chosen.length)} ${plural(chosen.length, "is", "are")}`;
    const others = modesOf(fresh.filter(stored => !chosen.includes(stored))), rest = F - chosen.length;
    out.push("Rerail added ", newRules, `. ${who} set to Log only, as chosen at the update, and logged ${fmt(logged)} ${plural(logged, "violation")} since.`);
    if (others.length > 0) out.push(` ${andList(others.map(([n, does]) => `${fmt(n)} ${does}`))}, as ${plural(rest, "its", "their")} pack sets ${plural(rest, "it", "them")}.`);
    if (C > 0) out.push(" ", ...updated);
    return out;
  }
  const modes = modesOf(fresh);
  // One sentence when the new rules all do the same: "3 new rules steer and 1 rule that was on was updated."
  if (F > 0 && modes.length === 1) return [newRules, ` ${modes[0][1]}`, ...(C > 0 ? [" and ", ...updated] : ["."])];
  if (F > 0) out.push(newRules, `: ${andList(modes.map(([n, does]) => `${fmt(n)} ${does}`))}.`);
  if (C > 0) out.push(F > 0 ? " " : "", ...updated);
  return out;
}

/** "the Django REST framework pack" for one retired pack; "the Python practice and Python security packs" for more. */
export const retiredNames = retired => `the ${andList(retired.map(gone => gone.name))} ${plural(retired.length, "pack")}`;

/* ---------- the Update filter ---------- */

/* The ticks, one of the rule list's menus of tick boxes: "new", "updated" and "moved" for every update still marked,
   and "new@<when>" for one update's rules, which a link of Settings' record ticks when more than one update is still
   marked, so a count opens exactly the rules it counted. Two ticks widen, as in any filter: New or Updated. */
const KINDS = ["new", "updated", "moved"];
const listOf = (update, kind) => (kind === "new" ? update.fresh : kind === "updated" ? update.changed : update.moved);
/** The tick for `kind` ("new", "updated" or "moved"), of every update still marked or of `update` alone. */
export const tickOf = (kind, update = null) => (update === null ? kind : `${kind}@${update.at}`);
/** The update and kind a tick for one update names; null for any other tick, or once that update's marks have ended. */
function oneUpdate(value) {
  const m = /^(new|updated|moved)@(\d+)$/u.exec(value), update = m ? updates().find(u => u.at === Number(m[2])) : undefined;
  return stillMarked(update) ? { kind: m[1], update, has: stored => listOf(update, m[1]).has(stored.rule.id) } : null;
}
/** Whether tick `value` of the Update filter lists a rule. */
export const tickHas = (value, stored) => (value === "new" ? isNew(stored) : value === "updated" ? isUpdated(stored)
  : value === "moved" ? isMoved(stored) : oneUpdate(value)?.has(stored) ?? false);
/** Whether tick `value` lists the new rules: New itself, or one update's new rules. */
export const tickListsNew = value => value === "new" || oneUpdate(value)?.kind === "new";

/** The tick for the rules of retired packs: "From the Django REST framework pack". */
function movedLabel(rules) {
  const from = [...new Set(rules.map(stored => movedIn(stored)?.moved.get(stored.rule.id).name).filter(Boolean))];
  return from.length === 1 ? `From the ${from[0]} pack` : "From retired packs";
}
/** A tick's name in the menu and on the line of what is applied: "New", "Updated", "New, update on Nov 24". */
export function tickLabel(value) {
  const one = oneUpdate(value), kind = one?.kind ?? value;
  const name = kind === "new" ? "New" : kind === "updated" ? "Updated" : movedLabel(rulesArray().filter(one ? one.has : isMoved));
  return one ? `${name}, update on ${dayOf(one.update.at)}` : name;
}

/** Whether a rule passes the Update filter's ticks `set`: any one of them lists it. */
export const updateKeeps = (set, stored) => [...set].some(value => tickHas(value, stored));
const ticked = set => [...KINDS.filter(value => set.has(value)), ...[...set].filter(value => !KINDS.includes(value))];
/**
 * The Update filter's choices over `base`, as `rule-search.js` lists a filter's: New, Updated and the retired packs'
 * rules, each only while a rule here answers to it, then any tick for one update. `count(key, has)` is that module's.
 * A tick for one update whose marks have ended is let go: it has no rule left to list.
 */
export function updateChoices(base, count, set) {
  for (const value of [...set]) if (!KINDS.includes(value) && oneUpdate(value) === null) set.delete(value);
  const values = [...KINDS.filter(value => set.has(value) || base.some(stored => tickHas(value, stored))), ...[...set].filter(value => !KINDS.includes(value))];
  return [["", values.map(value => [value, tickLabel(value), count("update", stored => tickHas(value, stored))])]];
}
/** The Update filter's ticks on the line of what is applied, as `[what, label]`. */
export const updateApplied = set => ticked(set).map(value => [`update:${value}`, tickLabel(value)]);

/* ---------- a rule the update removed ---------- */

/** The update that removed rule `id` while it was on, with the rule as the record names it; null when none did. */
export function removedBy(id) {
  for (const update of updates()) {
    const rule = update.removed.find(removed => removed.id === id);
    if (rule) return { rule, update };
  }
  return null;
}
