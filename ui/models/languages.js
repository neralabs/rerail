/**
 * The languages as the dashboard shows them, over the Language Registry's (`languages.generated.js`, from
 * languages/*.json): which languages a rule runs on, a language's name, and which language a pack is filed under on
 * Add rule packs. The registry says what a language is, and the daemon says which languages a rule reads and a pack is
 * for; this module only decides how the dashboard groups them. Nothing here touches the DOM.
 */
import { LANGUAGES } from "./languages.generated.js";

const BY_ID = new Map(LANGUAGES.map(language => [language.id, language]));

/**
 * Languages that are one to the person: a language whose rules also run on another (the registry's `runsOn`:
 * TypeScript's rules run on JavaScript) is shown with that one. Most JavaScript rules run on TypeScript files too, so
 * two rows would count the same rules twice: they share one row in the menu, one page and one choice in the filter.
 */
const SHOWN_WITH = new Map(LANGUAGES.flatMap(language => {
  const other = language.runsOn.find(id => id !== language.id && BY_ID.has(id));
  return other === undefined ? [] : [[language.id, other]];
}));
const shownAs = id => SHOWN_WITH.get(id) ?? id;
/** Each language shown, with its name: its own, then the names of the languages shown with it ("JavaScript and TypeScript"). */
const NAMES = new Map(LANGUAGES.filter(language => !SHOWN_WITH.has(language.id))
  .map(language => [language.id, [language.name, ...LANGUAGES.filter(other => SHOWN_WITH.get(other.id) === language.id).map(other => other.name)].join(" and ")]));

/** A language's name as the dashboard says it; undefined for an id that is no language here, or that is shown with another. */
export const languageName = id => NAMES.get(id);
/** The language whose page lists `id`'s rules: its own, or the one it is shown with (TypeScript's is JavaScript's). An id that is no language stays as it is. */
export const shownLanguage = id => shownAs(id);
/** The ids of the languages shown, in the registry's order. */
export const languageIds = () => [...NAMES.keys()];

/**
 * The languages a rule runs on, as the dashboard shows them: the ones whose files it reads, as the daemon works them out
 * (`languages` on each rule of `GET /api/repository/rules`), each shown as the language it is shown with. So a React
 * rule, which reads .ts and .js files, runs on JavaScript and TypeScript, and a Django rule on Python. A rule that
 * reads tool calls, or no language's files in particular, runs on none.
 */
export const languagesShown = ids => [...new Set(ids.map(shownAs))];

/** A pack for this many languages shown, or more, is no one language's: Add rule packs files it under More. */
const MANY_LANGUAGES = 3;

/**
 * The language a pack is filed under on Add rule packs: the first of its `languages`, as shown. The daemon sends those
 * its pack.json states, or, where it states none, those its rules read, in the rules' order. Null for a pack whose rules
 * read no language, or that is for many languages (Function complexity, Rerail's own). So the TypeScript pack is filed
 * under JavaScript and TypeScript, and Blade, which states PHP first, under PHP.
 */
export function filedLanguage(pack) {
  const shown = languagesShown(pack.languages ?? []);
  return shown.length === 0 || shown.length >= MANY_LANGUAGES ? null : shown[0];
}

/**
 * `packs` under the language each is filed under (`filedLanguage`), as `[name, packs]`, the languages in the registry's
 * order, then "More" for the rest; `null` when that makes fewer than two groups: there is nothing to tell apart.
 */
export function packsByLanguage(packs) {
  const of = pack => filedLanguage(pack) ?? "more";
  const groups = [...languageIds().map(id => [NAMES.get(id), packs.filter(pack => of(pack) === id)]), ["More", packs.filter(pack => of(pack) === "more")]]
    .filter(([, list]) => list.length > 0);
  return groups.length < 2 ? null : groups;
}
