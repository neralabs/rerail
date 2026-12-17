/**
 * Finding rules across packs: what Search rules (`#search`), a language's page (`#language/<id>`), the filters over a
 * rule list and the menu derive from the rules and packs the page holds. A rule lives in one place, a rule pack, a
 * custom pack or Custom rules, and that is where it is managed; its language, risk, tags, source and state are labels
 * that help find it. Nothing here touches the DOM (`render/rule-controls.js` and `render/search-rows.js` draw it).
 *
 * - Where a rule lives (`homeOf`), the languages it runs on (`languagesOf`), its tags, source and state.
 * - The filters: Language or framework (Search; on a language's page it is Rule pack), Risk, Tag, Source, State and
 *   Update (the rules a Rerail update added or updated, while they are marked: `pack-updates.js`),
 *   several ticks each (`criteria`), and the typed word. Ticks in one filter widen the list and a second filter
 *   narrows it. A language holds its packs: a pack ticked under a language takes the language's own tick away. A
 *   page's filters are its own (`pageShown`): a pack's page, a language's page and Custom rules start with none each
 *   time they are opened, and Search keeps its own while the person looks at another page.
 * - The rule table's rows (`tableRows`): on Search and a language's page every rule, under where it lives; on a
 *   pack's page the rules under the groups the pack files them in, and under a filter how many more matches the other
 *   places hold. A long list shows each place's first rules and a line that opens the rest.
 * - The menu's rows under Rule packs (`menuGroups`): one per language, the open language's packs under it.
 */
import { andList, fmt, plural } from "../format.js";
import { categoryLabel, CUSTOM_PACK, CUSTOM_RULES, IN_REPO, isCustomPack, isLog, isRerailPack, isRunning, isWorktreePack, publisherLabel, RISK_LABELS, tagLabel } from "../derive.js";
import { data, ui, attachedPackOf, dimensionsOf, fires, isAttached, isCustomRule, onCustomRules, packById, packDefinitionPending, packGroups, packOfRule, packRuleOf, rulesArray, searchText } from "../state.js";
import { filedLanguage, languageIds, languageName, languagesShown, shownLanguage } from "./languages.js";
import { updateApplied, updateChoices, updateKeeps } from "./pack-updates.js";

/* ---------- the pages ---------- */

/** Whether the page shown is Search rules. */
export const onSearch = () => ui.view === "search";
/** The language whose page shows (`#language/<id>`), or null on any other page. */
export const languageHere = () => (ui.view === "language" ? ui.language : null);
/** Whether the page lists rules from several places, each under where it lives: Search rules, or a language's page. */
export const acrossPacks = () => onSearch() || languageHere() !== null;

/* ---------- what a rule answers to ---------- */

/** The pack a rule lives in; undefined for a custom rule, which lives in no pack. */
export const homePack = stored => (isCustomRule(stored) ? undefined : attachedPackOf(stored) ?? packOfRule(stored));

/**
 * Where a rule lives, as Search names and links it: Custom rules, or its pack with its kind ("Framework", "Custom
 * pack", and for a pack that is not Rerail's its publisher too).
 */
export function homeOf(stored) {
  const pack = homePack(stored);
  if (pack === undefined) return { key: "custom", label: CUSTOM_RULES, hash: "created", kind: "" };
  return { key: pack.id, label: pack.name, hash: `pack/${pack.id}`,
    kind: isCustomPack(pack) ? CUSTOM_PACK : isRerailPack(pack) ? categoryLabel(pack.category) : `${categoryLabel(pack.category)} · ${publisherLabel(pack)}` };
}

/** A language's key in the Language or framework filter, apart from a pack's id. */
export const LANGUAGE_KEY = "l:";

const affects = new WeakMap();
/** The languages a rule runs on, as shown (`languagesShown` in languages.js), read once per rule. */
export function languagesOf(stored) {
  let languages = affects.get(stored);
  if (languages === undefined) { languages = languagesShown(stored.languages); affects.set(stored, languages); }
  return languages;
}

/** The languages each place's rules run on, by the place's key (a pack's id, or `custom`). */
function homeLanguages() {
  const per = new Map();
  for (const stored of rulesArray()) {
    const key = homeOf(stored).key;
    if (!per.has(key)) per.set(key, new Set());
    for (const language of languagesOf(stored)) per.get(key).add(language);
  }
  return new Map([...per].map(([key, set]) => [key, [...set]]));
}
/**
 * The languages the repository has rules for, as the Language or framework filter offers them. A place that spans
 * three or more (Function complexity) does not bring a language in by itself, so a Python repository is not offered
 * Rust for one rule.
 */
const offeredLanguages = per => new Set([...per.values()].filter(list => list.length < 3).flat());
/** The rule packs added here, the custom packs and the checkout's own rules apart. */
const addedPacks = () => data.packs.filter(pack => isAttached(pack) && !isWorktreePack(pack) && !isCustomPack(pack));
/**
 * The languages the menu has a row for: the ones a rule pack added here brings in. A custom rule for another
 * language is found on Search; it does not add a row under Rule packs, nor close the one language a repository has.
 */
const menuLanguages = per => offeredLanguages(new Map(addedPacks().map(pack => [pack.id, per.get(pack.id) ?? []])));
/** The rule packs added here that hold a rule for `language`: the packs a language's row and page list under it. */
const packsFor = (language, per) => addedPacks().filter(pack => (per.get(pack.id) ?? []).includes(language));
/**
 * The languages the Language or framework filter has a row for: the ones offered, and a language that is still ticked
 * though it is no longer offered (Search keeps its ticks, so it stays to be unticked).
 */
const listedLanguages = offered => new Set([...offered, ...[...criteria.pack].filter(key => key.startsWith(LANGUAGE_KEY)).map(key => key.slice(LANGUAGE_KEY.length))]);
/**
 * The packs the Language or framework filter lists under `language`: the packs for that language and no other one
 * listed (`listedLanguages`). A pack with rules for two or more of the languages listed (Function complexity) sits
 * under none of them: it is listed once, with the other packs, so it has one tick box and its tick takes no
 * language's tick away.
 */
const packsUnder = (language, per, listed) => packsFor(language, per).filter(pack => (per.get(pack.id) ?? []).filter(id => listed.has(id)).length < 2);

/** What a rule answers to in Language or framework: each language it runs on (`l:python`), and where it lives. */
const keysOf = stored => [...languagesOf(stored).map(language => `${LANGUAGE_KEY}${language}`), homeOf(stored).key];

/** A rule's tags: as its pack gives them, or as a custom rule carries them; none until rules have tags. */
export const tagsOf = stored => packRuleOf(stored.rule.id)?.rule.tags ?? stored.rule.tags ?? [];

/**
 * Where a rule comes from: "rerail" (By Rerail), "repo" (In the repo: a custom rule, or a rule of a custom pack), and
 * for any other installed pack "by:<publisher>" or "from:<folder | tarball>". Never who wrote a rule: Rerail cannot
 * know that.
 */
export function sourceOf(stored) {
  const pack = homePack(stored);
  if (pack === undefined || isCustomPack(pack)) return "repo";
  if (isRerailPack(pack)) return "rerail";
  return pack.installedFrom === undefined ? `by:${pack.publisher}` : `from:${pack.installedFrom}`;
}
export const sourceName = source => (source === "rerail" ? "By Rerail" : source === "repo" ? IN_REPO
  : source.startsWith("from:") ? `From a ${source.slice(5)}` : `By ${source.slice(3)}`);

const riskOf = stored => dimensionsOf(stored)?.risk;
/** A rule's state as the State filter names it: steer, log or off (not running). */
export const stateOf = stored => (!isRunning(stored) ? "off" : isLog(stored) ? "log" : "steer");
export const STATE_LABELS = [["steer", "Steer"], ["log", "Log"], ["off", "Off"]];

/* ---------- the filters ---------- */

const SETS = ["pack", "risk", "tag", "source", "state", "update"];
const emptySets = () => ({ pack: new Set(), risk: new Set(), tag: new Set(), source: new Set(), state: new Set(), update: new Set() });
/** What is ticked on the page that shows. `pack` and `source` count across packs only: a pack's page is one pack, from one source. */
export const criteria = emptySets();

/**
 * Tick or untick `what` (`<set>:<value>`, as a tick box names it); `on` undefined flips it. A language holds its
 * packs (`packsUnder`): ticking a pack under a ticked language narrows to that pack, so the language's own tick goes,
 * and ticking the language again takes its packs' ticks away, back to every rule of the language. Two packs ticked
 * widen (Django or Celery), as two ticks in any one filter do. A pack that sits under no language (it is for several,
 * or for none) is one more tick beside the languages: it takes no tick away, and no language's tick takes its own.
 * Unticking a language can bring such a pack under a language still ticked; that language's tick already keeps every
 * rule of it, so the pack's own tick goes, as ticking the language would have taken it.
 */
export function tick(what, on) {
  const at = what.indexOf(":"), set = criteria[what.slice(0, at)], value = what.slice(at + 1);
  if (!(set instanceof Set)) return;
  if (on ?? !set.has(value)) set.add(value); else set.delete(value);
  if (set !== criteria.pack) return;
  const per = homeLanguages(), listed = listedLanguages(offeredLanguages(per));
  if (!set.has(value)) {
    if (!value.startsWith(LANGUAGE_KEY)) return;
    for (const key of [...set].filter(key => key.startsWith(LANGUAGE_KEY))) for (const pack of packsUnder(key.slice(LANGUAGE_KEY.length), per, listed)) set.delete(pack.id);
    return;
  }
  if (value.startsWith(LANGUAGE_KEY)) { for (const pack of packsUnder(value.slice(LANGUAGE_KEY.length), per, listed)) set.delete(pack.id); return; }
  const languages = per.get(value) ?? [];
  if (addedPacks().some(pack => pack.id === value) && languages.filter(id => listed.has(id)).length < 2) for (const language of languages) set.delete(`${LANGUAGE_KEY}${language}`);
}

/* The pack whose "See them" opened the language's page shown: its group is listed last, since the person has just seen it. */
let cameFrom = null, comingFrom = null;
/* The places whose rules the person listed in full on the page shown ("Show all 538 rules in Python"). */
const opened = new Set();
/** List every rule of the place or section `key` (as its "Show all" line names it) on the page shown. */
export function openGroup(key) { opened.add(key); }

/**
 * A page's filters are its own.
 * - A pack's page, a language's page and Custom rules start with no filter and no typed word each time they are
 *   opened, so nobody comes back to a short list and wonders where the rules went.
 * - Search keeps its word and its ticks while the person looks at another page, and has them when they come back.
 * - One link takes the filters along, because that is what it offers: "Search all packs" under a narrowed page
 *   (`carryToSearch`). A notice's link names the ticks its page opens with (`carryTicks`).
 * A page also starts folded: what the person listed in full on the page before is not kept.
 */
let placeKey = null, searchKept = null, carry = false;
const placeNow = () => (onSearch() ? "search" : `${ui.view}:${ui.view === "pack" ? ui.pack : ui.view === "language" ? ui.language : ""}`);
/** Run whenever a page is drawn, whatever the page: leaving a rule list for any page counts as leaving it. */
export function pageShown() {
  const key = placeNow();
  if (key === placeKey) return;
  const from = placeKey;
  placeKey = key;
  opened.clear();
  cameFrom = comingFrom;
  comingFrom = null;
  if (from === null) return;
  if (from === "search") searchKept = { word: ui.query, sets: Object.fromEntries(SETS.map(k => [k, new Set(criteria[k])])) };
  if (carry) { carry = false; return; }
  const next = key === "search" ? searchKept : null;
  for (const k of SETS) criteria[k] = new Set(next?.sets[k] ?? []);
  ui.query = next?.word ?? "";
}

/** Remove the typed word and every tick of the page shown. */
export function clearCriteria() {
  ui.query = "";
  for (const key of SETS) criteria[key].clear();
}
/** Take the page's word and ticks to Search, which opens next, over every pack again ("Search all packs"). */
export function carryToSearch() {
  criteria.pack.clear();
  criteria.source.clear();
  carry = true;
}
/**
 * A notice's link ("Show the new and updated rules"): the page `place` (`pack:<id>`, `language:<id>`) lists the rules
 * `ticks` name, and nothing else is applied there. On the page that shows, the ticks are set at once.
 */
export function carryTicks(ticks, place) {
  clearCriteria();
  for (const what of ticks) tick(what, true);
  carry = place !== placeKey;
}
/** A language pack's "See them": its language's page opens next, and lists the pack the person came from last. */
export function comeFrom(packId) { comingFrom = packId; }

const packTicks = () => (acrossPacks() ? criteria.pack.size : 0);
const NO_SOURCE = new Set();
/** The sources ticked on the page shown: Search's or a language's page's; any other page's rules come from one source. */
export const sourcesHere = () => (acrossPacks() ? criteria.source : NO_SOURCE);
/** Whether a tick narrows the page shown. */
export function criteriaOn() {
  pageShown();
  return criteria.risk.size + criteria.tag.size + criteria.state.size + criteria.update.size + packTicks() + sourcesHere().size > 0;
}
/** Whether the page's list is narrowed: a tick, or a typed word. */
export const filtering = () => criteriaOn() || ui.query !== "";

/** Whether the typed word is in a tag, as its id (`error-handling`) or as the dashboard names it ("error handling"). */
const tagHas = (tag, word) => tag.includes(word) || tagLabel(tag).toLowerCase().includes(word);
/** The typed word finds a rule by its text (`searchText`) or by one of its tags. */
export const wordFinds = (stored, word) => searchText(stored).includes(word) || tagsOf(stored).some(tag => tagHas(tag, word));
/** The tags that are why the typed word found a rule: the ones it is in, when nothing else in the rule's text has it. */
export const foundByTags = stored => (ui.query === "" || searchText(stored).includes(ui.query) ? [] : tagsOf(stored).filter(tag => tagHas(tag, ui.query)));

/** Whether a rule passes the page's filters and the typed word; `skip` leaves one filter out, to count its choices. */
function keeps(stored, skip = null) {
  const sources = sourcesHere();
  if (skip !== "risk" && criteria.risk.size > 0 && !criteria.risk.has(riskOf(stored))) return false;
  if (skip !== "tag" && criteria.tag.size > 0 && !tagsOf(stored).some(tag => criteria.tag.has(tag))) return false;
  if (skip !== "state" && criteria.state.size > 0 && !criteria.state.has(stateOf(stored))) return false;
  if (skip !== "pack" && packTicks() > 0 && !keysOf(stored).some(key => criteria.pack.has(key))) return false;
  if (skip !== "source" && sources.size > 0 && !sources.has(sourceOf(stored))) return false;
  if (skip !== "update" && criteria.update.size > 0 && !updateKeeps(criteria.update, stored)) return false;
  return !ui.query || wordFinds(stored, ui.query);
}
/** Whether the page shown lists a rule: it passes the page's filters and the typed word. */
export function matches(stored) { pageShown(); return keeps(stored); }

const byLabel = (a, b) => a.label.localeCompare(b.label, undefined, { sensitivity: "base" });
const byName = (a, b) => a[1].localeCompare(b[1]);
/** The pack named after its language reads "Python pack" beside it, so the two are not the same word. */
const packLabel = (pack, language) => (language !== null && pack.name === languageName(language) ? `${pack.name} pack` : pack.name);

/**
 * Each filter's choices over `base`, as groups of `[value, label, count, under?]`: the count is how many rules the
 * choice would leave, given the other filters' ticks and the typed word. A filter with nothing to tell apart has none.
 *
 * Language or framework goes language first: "All Python" is every rule that runs on Python code, and once it is
 * ticked (or one of its packs is) the packs for that language alone follow it, set in (`under`), to narrow by
 * (`packsUnder`). Then the packs for no language here or for several of them, and Custom rules with the custom packs.
 * On a language's page the filter is that language's packs.
 */
export function choices(base) {
  const count = (key, has) => base.filter(stored => keeps(stored, key) && has(stored)).length;
  const per = homeLanguages(), listed = listedLanguages(offeredLanguages(per)), here = languageHere();
  const packChoices = (packs, language = null) => packs.map(pack => [pack.id, packLabel(pack, language), count("pack", stored => homePack(stored)?.id === pack.id)]).sort(byName);
  const loose = base.some(stored => homePack(stored) === undefined) || criteria.pack.has("custom");
  const custom = [...(loose ? [["custom", CUSTOM_RULES, count("pack", stored => homePack(stored) === undefined)]] : []),
    ...packChoices(data.packs.filter(pack => isAttached(pack) && isCustomPack(pack)))];
  const languages = languageIds().filter(id => listed.has(id))
    .map(id => [id, languageName(id), count("pack", stored => languagesOf(stored).includes(id))]).sort(byName);
  const nested = languages.flatMap(([id, name, n]) => {
    const kids = packsUnder(id, per, listed), open = criteria.pack.has(`${LANGUAGE_KEY}${id}`) || kids.some(pack => criteria.pack.has(pack.id));
    return [[`${LANGUAGE_KEY}${id}`, `All ${name}`, n], ...(open ? packChoices(kids, id).map(choice => [...choice, true]) : [])];
  });
  const homed = new Set(languages.flatMap(([id]) => packsUnder(id, per, listed).map(pack => pack.id)));
  const pack = here !== null
    ? [["", packChoices(packsFor(here, per), here)], ["Custom", custom]]
    : [["", nested], ["Other packs", packChoices(addedPacks().filter(p => !homed.has(p.id)))], ["Custom", custom]];
  const risks = RISK_LABELS.filter(([risk]) => criteria.risk.has(risk) || base.some(stored => riskOf(stored) === risk));
  const tags = [...new Set([...base.flatMap(tagsOf), ...criteria.tag])].sort((a, b) => tagLabel(a).localeCompare(tagLabel(b)));
  // Source: Rerail first, then other installed packs, then the repo; nothing to choose when every rule has one source.
  const order = source => (source === "rerail" ? 0 : source === "repo" ? 2 : 1);
  const sources = [...new Set([...base.map(sourceOf), ...criteria.source])].sort((a, b) => order(a) - order(b) || a.localeCompare(b));
  return {
    pack,
    risk: [["", risks.map(([risk, label]) => [risk, label, count("risk", stored => riskOf(stored) === risk)])]],
    tag: [["", tags.map(tag => [tag, tagLabel(tag), count("tag", stored => tagsOf(stored).includes(tag))])]],
    source: [["", sources.length < 2 ? [] : sources.map(source => [source, sourceName(source), count("source", stored => sourceOf(stored) === source)])]],
    state: [["", STATE_LABELS.map(([state, label]) => [state, label, count("state", stored => stateOf(stored) === state)])]],
    update: updateChoices(base, count, criteria.update),
  };
}

/**
 * The choices a filter's menu offers, of `groups` (one filter's, from `choices`): a choice that would leave no rule
 * is not offered, so a menu is never a list of dead ends; one that is ticked stays, so it can be unticked.
 */
export const offeredChoices = (groups, picked) => groups.map(([heading, options]) => [heading, options.filter(([value, , n]) => n > 0 || picked.has(value))])
  .filter(([, options]) => options.length > 0);

/** What is applied on the page shown, in the filters' order, as `[what, label, risk?]`: the typed word, then each tick. */
export function applied() {
  const name = id => (id.startsWith(LANGUAGE_KEY) ? languageName(id.slice(LANGUAGE_KEY.length)) ?? id : id === "custom" ? CUSTOM_RULES : packById(id)?.name ?? id);
  return [
    ...(ui.query === "" ? [] : [["word", `“${ui.query}”`]]),
    ...(acrossPacks() ? [...criteria.pack].map(id => [`pack:${id}`, name(id)]) : []),
    ...RISK_LABELS.filter(([risk]) => criteria.risk.has(risk)).map(([risk, label]) => [`risk:${risk}`, label, risk]),
    ...[...criteria.tag].map(tag => [`tag:${tag}`, tagLabel(tag)]).sort((a, b) => a[1].localeCompare(b[1])),
    ...[...sourcesHere()].map(source => [`source:${source}`, sourceName(source)]),
    ...STATE_LABELS.filter(([state]) => criteria.state.has(state)).map(([state, label]) => [`state:${state}`, label]),
    ...updateApplied(criteria.update),
  ];
}
/**
 * `applied()` as the line under the filters reads it: the typed word and each filter's ticks, one set after another.
 * The ticks of one filter are one set, since any one of them lets a rule through; every set must.
 */
export function appliedSets() {
  const sets = [];
  for (const one of applied()) {
    const kind = one[0] === "word" ? "word" : one[0].slice(0, one[0].indexOf(":"));
    if (sets.length > 0 && sets[sets.length - 1].kind === kind) sets[sets.length - 1].items.push(one); else sets.push({ kind, items: [one] });
  }
  return sets;
}

/* ---------- recent searches ---------- */

const RECENT_SHOWN = 4, RECENT_KEPT = 8;
/* Kept in the browser, per repository, as the theme is; nothing is asked of the daemon. */
const recentKey = () => `rerail-recent-searches:${data.repository?.repositoryKey ?? ""}`;
function recentWords() {
  try {
    const kept = JSON.parse(localStorage.getItem(recentKey()) ?? "[]");
    return Array.isArray(kept) ? kept.filter(word => typeof word === "string") : [];
  } catch { return []; /* storage blocked, or not a list */ }
}
/** The recent searches Search offers while nothing is asked: the newest four that still find a rule here. */
export const recentSearches = () => recentWords().filter(word => rulesArray().some(stored => wordFinds(stored, word))).slice(0, RECENT_SHOWN);
/**
 * Keep a word searched on Search, newest first: on Enter, when the keyboard leaves the box, or when it is picked
 * again. A word that found nothing is not kept, and a longer word takes the place of its own beginning ("time", then
 * "timeout").
 */
export function rememberSearch(word) {
  if (word.length < 2 || !rulesArray().some(stored => wordFinds(stored, word))) return;
  const kept = [word, ...recentWords().filter(old => old !== word && !word.startsWith(old))].slice(0, RECENT_KEPT);
  try { localStorage.setItem(recentKey(), JSON.stringify(kept)); } catch { /* private mode: not kept */ }
}

/* ---------- the pages' counts, and the rule table's extra rows ---------- */

/** The count under Search's name: how many rules it searches, the custom ones apart. */
export function searchCount(all) {
  const packs = addedPacks().length;
  const custom = all.filter(stored => { const pack = homePack(stored); return pack === undefined || isCustomPack(pack); }).length;
  return custom === 0 ? `${fmt(all.length)} rules in ${fmt(packs)} rule ${plural(packs, "pack")}`
    : `${fmt(all.length)} rules: ${fmt(all.length - custom)} in ${fmt(packs)} rule ${plural(packs, "pack")}, ${fmt(custom)} custom`;
}
/** The count under a language's name: its rules, in how many places they live, and how many are on. */
export function languageCount(all) {
  const homes = new Set(all.map(stored => homeOf(stored).key)).size;
  return `${fmt(all.length)} ${plural(all.length, "rule")} in ${fmt(homes)} ${plural(homes, "place")} · ${fmt(all.filter(isRunning).length)} on`;
}

/** How many of `rules` live in each place, the most first: "Django (4)". */
export function byHomeCount(rules) {
  const counts = new Map();
  for (const stored of rules) { const { label } = homeOf(stored); counts.set(label, (counts.get(label) ?? 0) + 1); }
  return [...counts].sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0])).map(([label, n]) => `${label} (${fmt(n)})`);
}
/** At most three names, then how many more. */
export const someNames = names => (names.length <= 3 ? andList(names) : `${names.slice(0, 3).join(", ")} and ${fmt(names.length - 3)} more`);

/** A row of the rule table that is not a rule (`render/search-rows.js` draws it); `rule.id` keys it like a rule's row. */
const extra = (kind, id, fields) => ({ extra: kind, rule: { id }, ...fields });
const firedOf = rules => rules.reduce((sum, stored) => sum + fires(stored.rule.id), 0);

/* A list longer than this, in more than one group, shows each group's first rules and a line that opens the rest, so
   every pack is in reach without scrolling past one pack's hundreds of rules. */
const FOLD_LIST_OVER = 40, FOLD_GROUP_AT = 5;
/** A group's heading, its rules as listed, and while the list is folded the line that opens the rest of them. */
function groupRows(head, key, label, rules, whole, fold) {
  if (!fold || opened.has(key) || rules.length <= FOLD_GROUP_AT + 1) return [head, ...rules];
  return [head, ...rules.slice(0, FOLD_GROUP_AT), extra("rest", `rest:${key}`, { key, label, n: rules.length, part: rules.length < whole })];
}
/**
 * What a group's heading counts: the group's own numbers, the same as in the menu and on its page, whatever filter is
 * on (rules on, of all its rules, and its violations), then how many of its rules are listed here.
 */
const totals = (whole, shown) => ({ n: whole.length, on: whole.filter(isRunning).length, fired: firedOf(whole), shown: shown.length });
/** Groups in the order their numbers give: most violations, then most rules, then the name. */
const byWeight = (a, b) => b.fired - a.fired || b.n - a.n || a.label.localeCompare(b.label);

/**
 * `shown` with a heading before each place's rules: the place with the most violations first, the pack "See
 * them" came from last. The Sort's order holds within a place.
 */
function grouped(shown) {
  const groups = new Map();
  for (const stored of shown) {
    const home = homeOf(stored);
    if (!groups.has(home.key)) groups.set(home.key, { ...home, rules: [] });
    groups.get(home.key).rules.push(stored);
  }
  const here = languageHere(), everyRule = rulesArray(), fold = groups.size > 1 && shown.length > FOLD_LIST_OVER;
  const last = g => (g.key === cameFrom ? 1 : 0);
  return [...groups.values()].map(g => ({ ...g, ...totals(everyRule.filter(stored => homeOf(stored).key === g.key), g.rules) }))
    .sort((a, b) => last(a) - last(b) || byWeight(a, b))
    .flatMap(g => groupRows(extra("group", `group:${g.key}`, {
      key: g.key, label: g.label, name: g.key === "custom" ? g.label : packLabel({ name: g.label }, here), kind: g.kind, hash: g.hash, n: g.n, on: g.on, fired: g.fired, shown: g.shown,
    }), g.key, g.label, g.rules, g.n, fold));
}

/**
 * `shown`, a pack's rules, under the group each rule has in its pack (Python: Ruff and Bandit), so a big pack's rules
 * are easier to find and take in. A pack with one group has no sections. The section with the most violations
 * comes first; the Sort's order holds inside a section.
 */
function sectioned(shown) {
  const pack = onCustomRules() || ui.view !== "pack" ? undefined : packById(ui.pack);
  if (pack === undefined || packGroups(pack).length < 2) return shown;
  const groupOf = stored => packRuleOf(stored.rule.id)?.rule.group ?? "Other";
  const sections = new Map();
  for (const stored of shown) {
    const label = groupOf(stored);
    if (!sections.has(label)) sections.set(label, { label, rules: [] });
    sections.get(label).rules.push(stored);
  }
  const inPack = rulesArray().filter(stored => homeOf(stored).key === pack.id), fold = sections.size > 1 && shown.length > FOLD_LIST_OVER;
  return [...sections.values()].map(g => ({ ...g, ...totals(inPack.filter(stored => groupOf(stored) === g.label), g.rules) })).sort(byWeight)
    .flatMap(g => {
      const key = `section:${pack.id}:${g.label}`;
      return groupRows(extra("section", key, { key, label: g.label, n: g.n, on: g.on, fired: g.fired, shown: g.shown }), key, g.label, g.rules, g.n, fold);
    });
}

/**
 * Whether a rule's place is known, so a pack's page can count it among the other places: a rule whose pack definition
 * is still pending has no pack yet, and would be counted as a custom rule until `/api/rule-packs` answers.
 */
const placed = stored => !packDefinitionPending(stored);

/**
 * The rule table's rows for `shown`, a page's rules as filtered and sorted. Search and a language's page list every
 * rule from the start, under where it lives, and each tick or typed word narrows the list at once. A pack's page
 * lists its rules under the pack's groups; under a filter or a typed word it, and Custom rules, end with how many
 * more matches the other places hold, and the way to them.
 */
export function tableRows(shown) {
  if (acrossPacks()) return grouped(shown);
  const rows = sectioned(shown);
  if (!filtering()) return rows;
  const here = onCustomRules() ? stored => homePack(stored) === undefined : stored => homePack(stored)?.id === ui.pack;
  const elsewhere = rulesArray().filter(stored => !here(stored) && placed(stored) && keeps(stored));
  if (elsewhere.length === 0) return rows;
  // "In other packs", unless this is Custom rules (every pack is another place) or some matches are custom rules.
  const where = onCustomRules() ? "in packs" : elsewhere.some(stored => homePack(stored) === undefined) ? "elsewhere" : "in other packs";
  return [...rows, extra("elsewhere", "search-elsewhere", { n: elsewhere.length, names: byHomeCount(elsewhere), none: shown.length === 0, where })];
}

/* ---------- a language: its page, and its own pack's page ---------- */

/** The rules that run on `language`, wherever they live: its page's rules. */
export const languageRules = language => rulesArray().filter(stored => languagesOf(stored).includes(language));

/**
 * The language a pack is for, when it is a language's own pack (Python, SQL, TypeScript…); null for any other pack.
 * That is the language the pack is named for when it states it (Blade's pack is Blade's, though Add rule packs files it
 * under PHP, the first it states), else the one it is filed under.
 */
export const packLanguage = pack => {
  if (pack.category !== "language") return null;
  const own = shownLanguage(pack.id);
  return languagesShown(pack.languages ?? []).includes(own) ? own : filedLanguage(pack);
};
/** The repository's rules that run on `pack`'s language and live somewhere else: another pack, or Custom rules. */
export const alsoRules = pack => (packLanguage(pack) === null ? []
  : languageRules(packLanguage(pack)).filter(stored => placed(stored) && homeOf(stored).key !== pack.id));

/* ---------- the menu ---------- */

/* The kinds in the catalog's order, and each one's label in the menu: the kind's own word, as a plural where it is
   one of many. "Repository" is a team's own pack that is installed, to share across repos. */
const KIND_ORDER = ["language", "framework", "repository"];
const KIND_LABELS = { language: "Languages", framework: "Frameworks", repository: "Repository" };
const kindLabel = kind => KIND_LABELS[kind] ?? (categoryLabel(kind) || kind);
const byKind = (a, b) => (KIND_ORDER.indexOf(a) + 1 || 99) - (KIND_ORDER.indexOf(b) + 1 || 99) || a.localeCompare(b);

/** How many of a language's packs the menu lists under it before "N more packs". */
const MENU_PACKS = 5;
/**
 * The language whose packs the menu lists under it: the one whose page shows, or that the pack whose page shows is
 * for. A repository with one language keeps it open on every page, so its row is never a click that says nothing new.
 */
function openLanguage(per, offered) {
  if (offered.size === 1) return [...offered][0];
  if (ui.view === "language") return ui.language;
  if (ui.view !== "pack") return null;
  return (per.get(ui.pack) ?? []).filter(language => offered.has(language)).sort()[0] ?? null;
}

/**
 * The menu's rows under Rule packs (`items`: the packs added here, each with its `pack`), in groups. The menu has one
 * row per language, not one per pack, so it says what the repository has rules for and does not grow with the packs.
 * A language's row opens its page and counts every rule for the language, in any pack. The open language
 * (`openLanguage`) lists its packs under it (`sub`), the ones with the most violations first, five at most,
 * then a row to the rest on the language's page (`more`); the pack whose page shows is always listed. A pack whose
 * rules run on no language here (a team's own pack, say) keeps a row of its own, under its kind. Custom packs are not here: they sit with
 * Custom rules (`menuCustomPacks`). Without a language to list, the packs are listed under a label per kind.
 */
export function menuGroups(items) {
  const packs = items.filter(i => !isCustomPack(i.pack));
  const per = homeLanguages(), offered = menuLanguages(per), open = openLanguage(per, offered);
  const underKinds = list => [...new Set(list.map(i => i.pack.category))].sort(byKind).map(kind => ({ label: kindLabel(kind), items: list.filter(i => i.pack.category === kind).sort(byLabel) }));
  if (offered.size === 0) {
    const groups = underKinds(packs);
    return groups.length < 2 ? [{ label: null, items: [...packs].sort(byLabel) }] : groups;
  }
  const rows = languageIds().filter(id => offered.has(id)).map(id => {
    const rules = languageRules(id), on = fmt(rules.filter(isRunning).length), total = fmt(rules.length), name = languageName(id);
    return { hash: `language/${id}`, label: name, pack: { id, name, category: "language" }, current: ui.view === "language" && ui.language === id,
      n: { short: `${on}/${total}`, long: `${on} of ${total} rules on, in every rule pack for ${name}` } };
  }).sort(byLabel).flatMap(row => {
    if (row.pack.id !== open) return [row];
    // The same order as the language's page: most violations, then most rules, then the name.
    const kids = packs.filter(i => (per.get(i.pack.id) ?? []).includes(open)).map(i => {
      const rules = rulesArray().filter(stored => homeOf(stored).key === i.pack.id);
      return { ...i, label: packLabel(i.pack, open), sub: true, size: rules.length, fired: firedOf(rules) };
    }).sort((a, b) => b.fired - a.fired || b.size - a.size || byLabel(a, b));
    const top = kids.length <= MENU_PACKS + 1 ? kids : kids.slice(0, MENU_PACKS);
    const shown = top.some(i => i.current) || !kids.some(i => i.current) ? top : [...top, kids.find(i => i.current)];
    const rest = kids.length - shown.length;
    return [row, ...shown, ...(rest > 0 ? [{ hash: row.hash, label: `${fmt(rest)} more ${plural(rest, "pack")}`, pack: null, current: false, n: null, sub: true, more: true }] : [])];
  });
  const loose = packs.filter(i => !(per.get(i.pack.id) ?? []).some(language => offered.has(language)));
  return [{ label: loose.length > 0 ? KIND_LABELS.language : null, items: rows }, ...underKinds(loose)];
}

/** More custom packs than this fold into one line of the menu: a monorepo may keep a folder of rules in every service. */
export const CUSTOM_PACKS_FOLD_OVER = 5;
/**
 * A custom pack's name in the menu: its folder, without the "/.rerail" every such path ends in ("api" for
 * "api/.rerail"). Its hover, its own page and Search keep the full path.
 */
export const customPackLabel = pack => pack.name.replace(/\/\.rerail$/, "") || pack.name;
/** What a custom pack's item says on hover: its full path, what it is and where it lives. */
export const customPackTip = pack => `${pack.name} · ${CUSTOM_PACK} · ${IN_REPO}`;
/** The menu's custom packs, right under Custom rules, A to Z by folder. */
export const menuCustomPacks = items => items.filter(i => isCustomPack(i.pack))
  .sort((a, b) => customPackLabel(a.pack).localeCompare(customPackLabel(b.pack), undefined, { sensitivity: "base" }));
/**
 * What the folded custom packs' line counts, as every row of the menu does: the rules that are on, of all the rules,
 * across `custom` (their menu items).
 */
export function customPacksCount(custom) {
  const ids = new Set(custom.map(i => i.pack.id)), rules = rulesArray().filter(stored => ids.has(homeOf(stored).key));
  const on = fmt(rules.filter(isRunning).length), total = fmt(rules.length);
  return { short: `${on}/${total}`, long: `${on} of ${total} rules on, in ${fmt(custom.length)} custom packs` };
}
