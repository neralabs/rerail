/**
 * The languages as the dashboard shows them, over the Language Registry's (`languages.generated.js`, from
 * languages/*.json): which languages a rule runs on, a language's name, and which language a pack is filed under on
 * Add rule packs. The registry says what a language is; this module only decides how the dashboard groups by it.
 * One table is still the dashboard's own: the language each of Rerail's packs is filed under (`PACK_LANGUAGE`),
 * because a pack does not say its languages and a pack that is not added has no rule here to read. Once a pack says
 * them and the daemon sends them, that table goes. Nothing here touches the DOM.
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

/** Each file suffix and its language, longest first: a glob's language is the one of the longest suffix it ends with. */
const SUFFIXES = LANGUAGES.flatMap(language => language.suffixes.map(suffix => [suffix, language.id])).sort((a, b) => b[0].length - a[0].length);
/** The language whose files a scope glob takes, as the engine routes a file by its longest suffix (`.blade.php` is Blade, not PHP). */
const languageOfGlob = glob => {
  const lower = glob.toLowerCase();
  return SUFFIXES.find(([suffix]) => lower.length > suffix.length && lower.endsWith(suffix))?.[1];
};

/**
 * The languages a rule runs on, as the dashboard shows them: the ones whose files its scope takes
 * (`rule.scope.include`). A rule that takes every file counts for the languages its rules run on: those of the
 * language its document names (`rule.language`, the grammar Rerail parses it with). So a React rule, which takes .ts
 * and .js files, runs on JavaScript and TypeScript, and a Django rule on Python.
 */
export function languagesFor(rule) {
  const found = new Set();
  for (const glob of rule.scope?.include ?? []) {
    const language = languageOfGlob(glob);
    if (language !== undefined) found.add(language);
  }
  if (found.size === 0) for (const language of BY_ID.get(rule.language)?.runsOn ?? []) found.add(language);
  return [...new Set([...found].map(shownAs))];
}

/* The language each of Rerail's packs is filed under on Add rule packs; a pack for several sits under its first. */
const PACK_LANGUAGE = {
  python: "python", "python-practice": "python", "python-security": "python", django: "python", drf: "python", fastapi: "python", pydantic: "python",
  sqlalchemy: "python", alembic: "python", celery: "python", pytest: "python",
  javascript: "javascript", typescript: "javascript", react: "javascript", next: "javascript", node: "javascript", "tanstack-query": "javascript", prisma: "javascript",
  vue: "vue", php: "php", blade: "php", rust: "rust", sql: "sql", "postgres-migrations": "sql",
};

/**
 * `packs` under the language each is filed under, as `[name, packs]`, the languages in the registry's order, then
 * "More" for the rest (Function complexity, a team's own pack); `null` when that makes fewer than two groups: there is
 * nothing to tell apart.
 */
export function packsByLanguage(packs) {
  const of = pack => (Object.hasOwn(PACK_LANGUAGE, pack.id) ? PACK_LANGUAGE[pack.id] : "more");
  const groups = [...languageIds().map(id => [NAMES.get(id), packs.filter(pack => of(pack) === id)]), ["More", packs.filter(pack => of(pack) === "more")]]
    .filter(([, list]) => list.length > 0);
  return groups.length < 2 ? null : groups;
}
