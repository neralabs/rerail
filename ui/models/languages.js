/**
 * Which languages a rule runs on, and which language a pack is filed under. The daemon sends neither yet, so the
 * dashboard works both out here, in one place: a rule's languages from the files its scope takes, and a pack's place
 * on Add rule packs from the table below (a pack that is not added has no rule here to read). Once a pack says its
 * languages and the daemon sends them, both tables go and this module only names the languages. Nothing here touches
 * the DOM.
 */

/** The languages, and the file endings that are theirs. */
const LANGUAGES = [
  ["python", "Python", [".py", ".pyi"]], ["javascript", "JavaScript", [".js", ".jsx", ".mjs", ".cjs"]], ["typescript", "TypeScript", [".ts", ".tsx", ".mts", ".cts"]],
  ["php", "PHP", [".php"]], ["blade", "Blade", [".blade.php"]], ["rust", "Rust", [".rs"]], ["sql", "SQL", [".sql"]], ["vue", "Vue", [".vue"]], ["java", "Java", [".java"]],
];
/**
 * Languages that are one to the person. Most JavaScript rules run on TypeScript files too, so two rows would count
 * the same rules twice: they share one row in the menu, one page and one choice in the filter.
 */
const SAME_LANGUAGE = { typescript: "javascript" };
const NAMES = { ...Object.fromEntries(LANGUAGES.map(([id, name]) => [id, name])), javascript: "JavaScript and TypeScript" };
const merged = id => SAME_LANGUAGE[id] ?? id;

/** A language's name as the dashboard says it; undefined for an id that is no language here. */
export const languageName = id => (Object.hasOwn(SAME_LANGUAGE, id) ? undefined : NAMES[id]);
/** The languages' ids, in the table's order. */
export const languageIds = () => LANGUAGES.map(([id]) => id).filter(id => !Object.hasOwn(SAME_LANGUAGE, id));

/**
 * The languages `rule` runs on: the ones whose files its scope takes (`rule.scope.include`). A rule that takes every
 * file counts for the language its document names (`rule.language`, the grammar Rerail parses it with); the
 * JavaScript pack's rules parse as TypeScript, which is the same language here. So a React rule, which takes .ts and
 * .js files, runs on JavaScript and TypeScript, and a Django rule on Python.
 */
export function languagesFor(rule) {
  const found = new Set();
  for (const glob of rule.scope?.include ?? []) {
    if (glob.endsWith(".blade.php")) { found.add("blade"); continue; }
    for (const [language, , endings] of LANGUAGES) if (language !== "blade" && endings.some(ending => glob.endsWith(ending))) found.add(language);
  }
  if (found.size === 0 && Object.hasOwn(NAMES, rule.language ?? "")) found.add(rule.language);
  return [...new Set([...found].map(merged))];
}

/* The language each of Rerail's packs is filed under on Add rule packs; a pack for several sits under its first. */
const PACK_LANGUAGE = {
  python: "python", "python-practice": "python", "python-security": "python", django: "python", drf: "python", fastapi: "python", pydantic: "python",
  sqlalchemy: "python", alembic: "python", celery: "python", pytest: "python",
  javascript: "javascript", typescript: "javascript", react: "javascript", next: "javascript", node: "javascript", "tanstack-query": "javascript", prisma: "javascript",
  vue: "vue", php: "php", blade: "php", rust: "rust", sql: "sql", "postgres-migrations": "sql",
};
const CATALOG_ORDER = ["python", "javascript", "php", "rust", "sql", "vue"];

/**
 * `packs` as Add rule packs lists them under a language each: `[name, packs]`, in the table's order, then "More" for
 * a pack filed under none (Function complexity, a team's own pack). Null when they all sit under one name: there is
 * nothing to tell apart.
 */
export function packsByLanguage(packs) {
  const of = pack => (Object.hasOwn(PACK_LANGUAGE, pack.id) ? PACK_LANGUAGE[pack.id] : "more");
  const groups = [...CATALOG_ORDER.map(id => [NAMES[id], packs.filter(pack => of(pack) === id)]), ["More", packs.filter(pack => of(pack) === "more")]]
    .filter(([, list]) => list.length > 0);
  return groups.length < 2 ? null : groups;
}
