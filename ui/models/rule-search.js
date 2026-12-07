/**
 * Finding rules across packs: what Search rules (`#search`) and the filters over a rule list derive from the rules
 * and packs the page holds. A rule lives in one place, a rule pack, a custom pack or Custom rules, and that is where
 * it is managed; its language, risk, tags, source and state are labels that help find it. Nothing here touches the
 * DOM (`render/rule-filters.js` draws it).
 *
 * - Where a rule lives (`homeOf`), the languages it affects (`languagesOf`), its tags, source and state.
 * - The filters: Language or framework (Search only), Risk, Tag, Source and State, several ticks each (`criteria`),
 *   and the typed word. A page's filters are its own (`pageShown`): a pack's page and Custom rules start with none
 *   each time they are opened, and Search keeps its own while the person looks at another page.
 * - Search's start: ticks wait for "Show rules" (`draft`), and the words searched last are offered again.
 * - The rule table's rows on Search and under a filter (`tableRows`): results grouped by where each rule lives, and
 *   on a pack's page how many more matches the other packs hold.
 */
import { andList, fmt, plural } from "../format.js";
import { categoryLabel, CUSTOM_PACK, CUSTOM_RULES, IN_REPO, isCustomPack, isLog, isRerailPack, isRunning, isWorktreePack, publisherLabel, RISK_LABELS } from "../derive.js";
import { data, ui, attachedPackOf, dimensionsOf, isAttached, isCustomRule, onCustomRules, packById, packOfRule, packRuleOf, rulesArray, searchText } from "../state.js";
import { LANGUAGES } from "./languages.generated.js";

/* ---------- what a rule answers to ---------- */

/** Whether the page shown is Search rules. */
export const onSearch = () => ui.view === "search";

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

/* The languages, as the Language Registry gives them (`languages.generated.js`, from languages/*.json). */
const LANGUAGE = new Map(LANGUAGES.map(language => [language.id, language]));
export const languageName = id => LANGUAGE.get(id)?.name;
/** A language's key in the Language or framework filter, apart from a pack's id. */
export const LANGUAGE_KEY = "l:";

/** Each file suffix and its language, longest first: a glob's language is the one of the longest suffix it ends with. */
const SUFFIXES = LANGUAGES.flatMap(language => language.suffixes.map(suffix => [suffix, language.id])).sort((a, b) => b[0].length - a[0].length);
/** The language whose files a scope glob takes, as the engine routes a file by its longest suffix (`.blade.php` is Blade, not PHP). */
const languageOfGlob = glob => {
  const lower = glob.toLowerCase();
  return SUFFIXES.find(([suffix]) => lower.length > suffix.length && lower.endsWith(suffix))?.[1];
};

const affects = new WeakMap();
/**
 * The languages a rule affects: the ones whose files its scope takes (`rule.scope.include`). A rule that takes every
 * file counts for the languages its rules run on: those of the language its document names (`rule.language`, the
 * grammar Rerail parses it with) and of the dialects that language runs on, so a TypeScript rule counts for
 * JavaScript too. So a React rule, which takes .ts and .js files, affects TypeScript and JavaScript, and a Django rule
 * affects Python.
 */
export function languagesOf(stored) {
  const known = affects.get(stored);
  if (known !== undefined) return known;
  const found = new Set();
  for (const glob of stored.rule.scope?.include ?? []) {
    const language = languageOfGlob(glob);
    if (language !== undefined) found.add(language);
  }
  if (found.size === 0) for (const language of LANGUAGE.get(stored.rule.language)?.runsOn ?? []) found.add(language);
  const languages = [...found];
  affects.set(stored, languages);
  return languages;
}

/** What a rule answers to in Language or framework: each language it affects (`l:python`), and where it lives. */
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
/** A rule's state as the State filter names it: steer, log (Log only) or off (not running). */
export const stateOf = stored => (!isRunning(stored) ? "off" : isLog(stored) ? "log" : "steer");
export const STATE_LABELS = [["steer", "Steer"], ["log", "Log only"], ["off", "Off"]];

/* ---------- the filters ---------- */

const SETS = ["pack", "risk", "tag", "source", "state"];
const emptySets = () => ({ pack: new Set(), risk: new Set(), tag: new Set(), source: new Set(), state: new Set() });
/** What is ticked on the page that shows. `pack` and `source` count on Search only: a pack's page is one pack, from one source. */
export const criteria = emptySets();
/** What is ticked on Search's start and waits for "Show rules": a tick that was never shown narrows nothing. */
export const draft = emptySets();

/** Tick or untick `what` (`<set>:<value>`, as a tick box names it) in `sets`; `on` undefined flips it. */
export function tick(what, on, sets = criteria) {
  const at = what.indexOf(":"), set = sets[what.slice(0, at)], value = what.slice(at + 1);
  if (!(set instanceof Set)) return;
  if (on ?? !set.has(value)) set.add(value); else set.delete(value);
}

export const draftOn = () => SETS.some(key => draft[key].size > 0);
export const draftKey = () => JSON.stringify(SETS.map(key => [...draft[key]]));
export function clearDraft() { for (const key of SETS) draft[key].clear(); }
/** "Show rules": what was ticked on the start becomes the filters. */
export function showDraft() {
  for (const key of SETS) for (const value of draft[key]) criteria[key].add(value);
  clearDraft();
}
/** A word typed while ticks wait on the start searches at once, and takes those ticks with it. */
function settle() { if (ui.query !== "" && draftOn() && onSearch()) showDraft(); }

/* The pack whose "See them" opened Search: its group is listed last, since the person has just seen it. */
let cameFrom = null;

/**
 * A page's filters are its own.
 * - A pack's page and Custom rules start with no filter and no typed word each time they are opened, so nobody comes
 *   back to a short list and wonders where the rules went.
 * - Search keeps its word and its ticks while the person looks at another page, and has them when they come back.
 * - Two links take the filters along, because that is what they offer: "Search all packs" under a narrowed page, and
 *   a language pack's "See them" (`carryToSearch`).
 */
let placeKey = null, searchKept = null, carry = false;
const placeNow = () => (onSearch() ? "search" : `${ui.view}:${ui.view === "pack" ? ui.pack : ""}`);
/** Run whenever a page is drawn, whatever the page: leaving a rule list for any page counts as leaving it. */
export function pageShown() {
  const key = placeNow();
  if (key === placeKey) return;
  const from = placeKey;
  placeKey = key;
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
  cameFrom = null;
}
/**
 * Take the page's filters to Search, which opens next: every pack again ("Search all packs"), or with `packId` every
 * rule that affects that language pack's language and nothing else ("See them"), as many as the line that offers it
 * counts: the page's word and ticks stay behind.
 */
export function carryToSearch(packId = null) {
  for (const key of packId === null ? ["pack", "source"] : SETS) criteria[key].clear();
  clearDraft();
  cameFrom = packId;
  if (packId !== null) {
    criteria.pack.add(`${LANGUAGE_KEY}${packId}`);
    ui.query = "";
  }
  carry = true;
}

const packTicks = () => (onSearch() ? criteria.pack.size : 0);
const NO_SOURCE = new Set();
/** The sources ticked on the page shown: Search's; any other page's rules come from one source. */
export const sourcesHere = () => (onSearch() ? criteria.source : NO_SOURCE);
/** Whether a tick narrows the page shown. */
export function criteriaOn() {
  pageShown();
  settle();
  return criteria.risk.size + criteria.tag.size + criteria.state.size + packTicks() + sourcesHere().size > 0;
}
/** Whether the page's list is narrowed: a tick, or a typed word. */
export const filtering = () => criteriaOn() || ui.query !== "";
/** Search before anything is asked: its start shows, and no rule is listed. */
export const starting = () => onSearch() && !filtering();

/** The typed word finds a rule by its text (`searchText`) or by one of its tags. */
export const wordFinds = (stored, word) => searchText(stored).includes(word) || tagsOf(stored).some(tag => tag.toLowerCase().includes(word));
/** The tags that are why the typed word found a rule: the ones it is in, when nothing else in the rule's text has it. */
export const foundByTags = stored => (ui.query === "" || searchText(stored).includes(ui.query) ? [] : tagsOf(stored).filter(tag => tag.toLowerCase().includes(ui.query)));

/** Whether a rule passes `sets` and the typed word; `skip` leaves one filter out, to count its choices. */
function keeps(stored, skip = null, sets = criteria) {
  const packs = sets === criteria ? packTicks() : sets.pack.size, sources = sets === criteria ? sourcesHere() : sets.source;
  if (skip !== "risk" && sets.risk.size > 0 && !sets.risk.has(riskOf(stored))) return false;
  if (skip !== "tag" && sets.tag.size > 0 && !tagsOf(stored).some(tag => sets.tag.has(tag))) return false;
  if (skip !== "state" && sets.state.size > 0 && !sets.state.has(stateOf(stored))) return false;
  if (skip !== "pack" && packs > 0 && !keysOf(stored).some(key => sets.pack.has(key))) return false;
  if (skip !== "source" && sources.size > 0 && !sources.has(sourceOf(stored))) return false;
  return !ui.query || wordFinds(stored, ui.query);
}
/** Whether the page shown lists a rule: it passes the page's filters and the typed word. */
export function matches(stored) { pageShown(); settle(); return keeps(stored); }
/** How many of `rules` the ticks waiting on Search's start would show. */
export const draftCount = rules => rules.filter(stored => keeps(stored, null, draft)).length;

/**
 * Each filter's choices over `base`, as groups of `[value, label, count]`: the count is how many rules the choice
 * would leave, given the other ticks in `sets` and the typed word. A filter with nothing to tell apart has none.
 */
export function choices(base, sets = criteria) {
  const count = (key, has) => base.filter(stored => keeps(stored, key, sets) && has(stored)).length;
  // Languages: the ones the rules affect. A pack that spans three or more languages (Function complexity) does not
  // bring a language in by itself, so a Python repository is not offered Rust for one rule.
  const perHome = new Map();
  for (const stored of base) {
    const key = homeOf(stored).key;
    if (!perHome.has(key)) perHome.set(key, new Set());
    for (const language of languagesOf(stored)) perHome.get(key).add(language);
  }
  const offered = new Set([...perHome.values()].filter(set => set.size < 3).flatMap(set => [...set]));
  const languages = LANGUAGES.filter(({ id }) => offered.has(id) || sets.pack.has(`${LANGUAGE_KEY}${id}`))
    .map(({ id, name }) => [`${LANGUAGE_KEY}${id}`, name, count("pack", stored => languagesOf(stored).includes(id))]).sort((a, b) => a[1].localeCompare(b[1]));
  // Frameworks and Repository: those packs added here, each its own rules. Custom: Custom rules, then the custom packs.
  const added = data.packs.filter(pack => isAttached(pack) && !isWorktreePack(pack));
  const packChoices = packs => packs.map(pack => [pack.id, pack.name, count("pack", stored => homePack(stored)?.id === pack.id)]).sort((a, b) => a[1].localeCompare(b[1]));
  const loose = base.some(stored => homePack(stored) === undefined) || sets.pack.has("custom");
  const pack = [
    ["Languages", languages],
    ["Frameworks", packChoices(added.filter(p => !isCustomPack(p) && p.category === "framework"))],
    ["Repository", packChoices(added.filter(p => !isCustomPack(p) && p.category === "repository"))],
    ["Custom", [...(loose ? [["custom", CUSTOM_RULES, count("pack", stored => homePack(stored) === undefined)]] : []), ...packChoices(added.filter(isCustomPack))]],
  ];
  const risks = RISK_LABELS.filter(([risk]) => sets.risk.has(risk) || base.some(stored => riskOf(stored) === risk));
  const tags = [...new Set([...base.flatMap(tagsOf), ...sets.tag])].sort((a, b) => a.localeCompare(b));
  // Source: Rerail first, then other installed packs, then the repo; nothing to choose when every rule has one source.
  const order = source => (source === "rerail" ? 0 : source === "repo" ? 2 : 1);
  const sources = [...new Set([...base.map(sourceOf), ...sets.source])].sort((a, b) => order(a) - order(b) || a.localeCompare(b));
  return {
    pack,
    risk: [["", risks.map(([risk, label]) => [risk, label, count("risk", stored => riskOf(stored) === risk)])]],
    tag: [["", tags.map(tag => [tag, tag, count("tag", stored => tagsOf(stored).includes(tag))])]],
    source: [["", sources.length < 2 ? [] : sources.map(source => [source, sourceName(source), count("source", stored => sourceOf(stored) === source)])]],
    state: [["", STATE_LABELS.map(([state, label]) => [state, label, count("state", stored => stateOf(stored) === state)])]],
  };
}

/** What is applied on the page shown, in the filters' order, as `[what, label, risk?]`: the typed word, then each tick. */
export function applied() {
  const name = id => (id.startsWith(LANGUAGE_KEY) ? languageName(id.slice(LANGUAGE_KEY.length)) ?? id : id === "custom" ? CUSTOM_RULES : packById(id)?.name ?? id);
  return [
    ...(ui.query === "" ? [] : [["word", `“${ui.query}”`]]),
    ...(onSearch() ? [...criteria.pack].map(id => [`pack:${id}`, name(id)]) : []),
    ...RISK_LABELS.filter(([risk]) => criteria.risk.has(risk)).map(([risk, label]) => [`risk:${risk}`, label, risk]),
    ...[...criteria.tag].sort().map(tag => [`tag:${tag}`, tag]),
    ...[...sourcesHere()].map(source => [`source:${source}`, sourceName(source)]),
    ...STATE_LABELS.filter(([state]) => criteria.state.has(state)).map(([state, label]) => [`state:${state}`, label]),
  ];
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
/** The recent searches Search's start offers: the newest four that still find a rule here. */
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

/* ---------- Search's page, and the rule table's extra rows ---------- */

/** The count under Search's name: how many rules it searches, the custom ones apart. */
export function searchCount(all) {
  const packs = data.packs.filter(pack => isAttached(pack) && !isWorktreePack(pack) && !isCustomPack(pack)).length;
  const custom = all.filter(stored => { const pack = homePack(stored); return pack === undefined || isCustomPack(pack); }).length;
  return custom === 0 ? `${fmt(all.length)} rules in ${fmt(packs)} rule ${plural(packs, "pack")}`
    : `${fmt(all.length)} rules: ${fmt(all.length - custom)} in ${fmt(packs)} rule ${plural(packs, "pack")}, ${fmt(custom)} custom`;
}

/** How many of `rules` live in each place, the most first: "Django (4)". */
export function byHomeCount(rules) {
  const counts = new Map();
  for (const stored of rules) { const { label } = homeOf(stored); counts.set(label, (counts.get(label) ?? 0) + 1); }
  return [...counts].sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0])).map(([label, n]) => `${label} (${fmt(n)})`);
}
/** At most three names, then how many more. */
export const someNames = names => (names.length <= 3 ? andList(names) : `${names.slice(0, 3).join(", ")} and ${fmt(names.length - 3)} more`);

/** A row of the rule table that is not a rule (`render/rule-filters.js` draws it); `rule.id` keys it like a rule's row. */
const extra = (kind, id, fields) => ({ extra: kind, rule: { id }, ...fields });

/** `shown` with a heading before each place's rules: the place with the most first, the pack "See them" came from last. */
function grouped(shown) {
  const groups = new Map();
  for (const stored of shown) {
    const home = homeOf(stored);
    if (!groups.has(home.key)) groups.set(home.key, { ...home, rules: [] });
    groups.get(home.key).rules.push(stored);
  }
  const last = g => (g.key === cameFrom ? 1 : 0);
  return [...groups.values()].sort((a, b) => last(a) - last(b) || b.rules.length - a.rules.length || a.label.localeCompare(b.label))
    .flatMap(g => [extra("group", `group:${g.key}`, { label: g.label, kind: g.kind, hash: g.hash, n: g.rules.length, on: g.rules.filter(isRunning).length }), ...g.rules]);
}

/**
 * The rule table's rows for `shown`, a page's rules as filtered and sorted. Search with nothing asked lists no rule,
 * only its start: it is for finding, not a page of every rule. Asked, it groups its results by where each rule lives;
 * the Sort's order holds within a group. A pack's page or Custom rules under a filter or a typed word ends with how
 * many more matches the other places hold, and the way to them.
 */
export function tableRows(shown) {
  const asked = filtering();
  if (onSearch()) return asked ? grouped(shown) : [extra("start", "search-start", { total: shown.length, draft: draftKey(), recent: recentSearches() })];
  if (!asked) return shown;
  const here = onCustomRules() ? stored => homePack(stored) === undefined : stored => homePack(stored)?.id === ui.pack;
  const elsewhere = rulesArray().filter(stored => !here(stored) && keeps(stored));
  if (elsewhere.length === 0) return shown;
  // "In other packs", unless this is Custom rules (every pack is another place) or some matches are custom rules.
  const where = onCustomRules() ? "in packs" : elsewhere.some(stored => homePack(stored) === undefined) ? "elsewhere" : "in other packs";
  return [...shown, extra("elsewhere", "search-elsewhere", { n: elsewhere.length, names: byHomeCount(elsewhere), none: shown.length === 0, where })];
}

/* ---------- a language pack's page: the rules for its language that live elsewhere ---------- */

/** The language a pack is for, when it is a language's own pack (Python, SQL, TypeScript…); null for any other pack. */
export const packLanguage = pack => (pack.category === "language" && LANGUAGE.has(pack.id) ? pack.id : null);
/** The repository's rules that affect `pack`'s language and live somewhere else: another pack, or Custom rules. */
export const alsoRules = pack => (packLanguage(pack) === null ? []
  : rulesArray().filter(stored => homeOf(stored).key !== pack.id && languagesOf(stored).includes(packLanguage(pack))));

/* ---------- the menu ---------- */

/* The kinds in the catalog's order, and each one's label in the menu: the kind's own word, as a plural where it is
   one of many. "Repository" is a team's own pack that is installed, to share across repos. */
const KIND_ORDER = ["language", "framework", "repository"];
const KIND_LABELS = { language: "Languages", framework: "Frameworks", repository: "Repository" };
const byLabel = (a, b) => a.label.localeCompare(b.label, undefined, { sensitivity: "base" });

/**
 * The menu's items under Rule packs (`items`: the packs added here, each with its `pack`), in groups: the installed
 * packs under a label per kind, A to Z inside each. Custom packs are not here: they sit with Custom rules
 * (`menuCustomPacks`). With packs of one kind only there is nothing to tell apart, so the one group has no label.
 */
export function menuGroups(items) {
  const packs = items.filter(i => !isCustomPack(i.pack));
  const kinds = [...new Set(packs.map(i => i.pack.category))].sort((a, b) => (KIND_ORDER.indexOf(a) + 1 || 99) - (KIND_ORDER.indexOf(b) + 1 || 99) || a.localeCompare(b));
  if (kinds.length < 2) return [{ label: null, items: [...packs].sort(byLabel) }];
  return kinds.map(kind => ({ label: KIND_LABELS[kind] ?? (categoryLabel(kind) || kind), items: packs.filter(i => i.pack.category === kind).sort(byLabel) }));
}

/** More custom packs than this fold into one line of the menu: a monorepo may keep a folder of rules in every service. */
export const CUSTOM_PACKS_FOLD_OVER = 6;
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
