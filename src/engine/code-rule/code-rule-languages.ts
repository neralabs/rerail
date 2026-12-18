import type { CodeRuleSourceLanguage } from "./code-rule.js";
import {
  LANGUAGE_REGISTRY,
  CODE_RULE_AST_LANGUAGES,
  CODE_RULE_LANGUAGE_FAMILIES,
  CODE_RULE_LANGUAGE_IDS,
  CODE_RULE_PLANNED_LANGUAGES,
  CODE_RULE_SEMANTIC_CAPABILITIES,
  CODE_RULE_SUPPRESSIONS,
} from "./code-rule-language-registry.generated.js";

/**
 * The languages the host knows, all read from the language registry (`languages/*.json`, docs/language-packs.md)
 * through its generated module. The engine generates its own tables from the same files. Nothing here names a
 * language: a language is added to the registry, never to this file.
 */

export { LANGUAGE_REGISTRY, CODE_RULE_AST_LANGUAGES, CODE_RULE_LANGUAGE_FAMILIES, CODE_RULE_LANGUAGE_IDS, CODE_RULE_PLANNED_LANGUAGES, CODE_RULE_SEMANTIC_CAPABILITIES, CODE_RULE_SUPPRESSIONS };

/** Every language a rule may name. */
export type CodeRuleLanguageId = (typeof CODE_RULE_LANGUAGE_IDS)[number];
/** A language the engine reads. */
export type CodeRuleAstLanguage = (typeof CODE_RULE_AST_LANGUAGES)[number];
/** A language a rule may name that the engine does not read yet. */
export type CodeRulePlannedLanguage = (typeof CODE_RULE_PLANNED_LANGUAGES)[number];
export type CodeRuleLanguageFamily = (typeof CODE_RULE_LANGUAGE_FAMILIES)[number];
export type CodeRuleSemanticCapability = (typeof CODE_RULE_SEMANTIC_CAPABILITIES)[number];
export type CodeRuleSuppression = (typeof CODE_RULE_SUPPRESSIONS)[number];
/** Whether a language reads a capability: `refused` rules are invalid, `not-supported-yet` rules are kept inactive. */
export type CodeRuleCapabilitySupport = "supported" | "refused" | "not-supported-yet";

type RegistryEntry = (typeof LANGUAGE_REGISTRY)[number];
type SupportedEntry = Extract<RegistryEntry, { status: "supported" }>;
export type CodeRuleDialectLabel = SupportedEntry["dialects"][number]["label"];

interface CodeRuleDialect {
  label: CodeRuleDialectLabel;
  suffixes: readonly string[];
  family: CodeRuleLanguageFamily;
}

const SUPPORTED: readonly SupportedEntry[] = LANGUAGE_REGISTRY.filter((entry): entry is SupportedEntry => entry.status === "supported");
const ENTRIES = Object.fromEntries(LANGUAGE_REGISTRY.map(entry => [entry.id, entry])) as Readonly<Record<CodeRuleLanguageId, RegistryEntry>>;
/** Each language's status, typed as every status the registry format allows: a registry may hold no planned language. */
const STATUSES: Readonly<Record<string, "supported" | "planned">> = Object.fromEntries(LANGUAGE_REGISTRY.map(entry => [entry.id, entry.status]));

/** Each supported dialect: its file label, the file suffixes that select it, and the family it is read with. */
export const CODE_RULE_DIALECTS = Object.fromEntries(
  SUPPORTED.flatMap(entry =>
    entry.dialects.map((dialect): [CodeRuleDialectLabel, CodeRuleDialect] => [dialect.label, { label: dialect.label, suffixes: dialect.suffixes, family: entry.family }]),
  ),
) as Readonly<Record<CodeRuleDialectLabel, CodeRuleDialect>>;

/** Lowercases ASCII A-Z without touching non-ASCII letters or allocating when already lowercase. */
function asciiLowerBasename(path: string): string {
  const slash = path.lastIndexOf("/");
  const base = slash < 0 ? path : path.slice(slash + 1);
  for (let i = 0; i < base.length; i += 1) {
    const code = base.charCodeAt(i);
    if (code >= 65 && code <= 90) return base.slice(0, i) + lowerAscii(base.slice(i));
  }
  return base;
}

function lowerAscii(base: string): string {
  let out = "";
  for (let i = 0; i < base.length; i += 1) {
    const code = base.charCodeAt(i);
    out += code >= 65 && code <= 90 ? String.fromCharCode(code + 32) : base[i]!;
  }
  return out;
}

const dotPrefixedMaps = new WeakMap<ReadonlyMap<string, unknown>, boolean>();

function isDotPrefixed(languages: ReadonlyMap<string, unknown>): boolean {
  let cached = dotPrefixedMaps.get(languages);
  if (cached === undefined) {
    cached = true;
    for (const key of languages.keys()) {
      if (!key.startsWith(".")) {
        cached = false;
        break;
      }
    }
    dotPrefixedMaps.set(languages, cached);
  }
  return cached;
}

/**
 * The language `languages` maps a path's basename to: its longest listed suffix (`.blade.php` before `.php`),
 * keys lowercase with their dot and the basename lowercased in ASCII only. The basename must be longer than the
 * suffix: a file named only by one (`.php`) has none, as `extname` reads it. The native repository index
 * (`WorkspaceIndexTask::source_language`) applies the same rule to the same map.
 */
export function languageOfPath<T>(languages: ReadonlyMap<string, T>, path: string): T | undefined {
  const name = asciiLowerBasename(path);
  if (isDotPrefixed(languages)) return dotSuffix(languages, name);
  return longestSuffix(languages, name);
}

function dotSuffix<T>(languages: ReadonlyMap<string, T>, name: string): T | undefined {
  // A dotfile cannot be its own extension. Check the longest suffix first.
  let dot = name.indexOf(".", 1);
  while (dot !== -1) {
    const match = languages.get(name.slice(dot));
    if (match !== undefined) return match;
    dot = name.indexOf(".", dot + 1);
  }
  return undefined;
}

function longestSuffix<T>(languages: ReadonlyMap<string, T>, name: string): T | undefined {
  let found: { suffix: string; language: T } | undefined;
  for (const [suffix, language] of languages) {
    if (name.length > suffix.length && name.endsWith(suffix) && suffix.length > (found?.suffix.length ?? -1)) {
      found = { suffix, language };
    }
  }
  return found?.language;
}

export const isCodeRuleAstLanguage = (language: string): language is CodeRuleAstLanguage => ENTRIES[language as CodeRuleLanguageId]?.status === "supported";
export const isCodeRulePlannedLanguage = (language: string): language is CodeRulePlannedLanguage => STATUSES[language] === "planned";
export const codeRuleLanguageFamily = (language: CodeRuleAstLanguage): CodeRuleLanguageFamily => ENTRIES[language].family as CodeRuleLanguageFamily;
/** The dialects a language's rules run on, the first being the one its own text is read in. */
export const codeRuleLanguageDialects = (language: CodeRuleAstLanguage): readonly CodeRuleDialectLabel[] => {
  const entry = ENTRIES[language] as SupportedEntry;
  return "runsOn" in entry ? entry.runsOn : entry.dialects.map(dialect => dialect.label);
};
export const codeRuleDialectFamily = (dialect: CodeRuleDialectLabel): CodeRuleLanguageFamily => CODE_RULE_DIALECTS[dialect].family;
/** The language each supported dialect is one of (`tsx` is TypeScript's). */
const DIALECT_LANGUAGES: ReadonlyMap<CodeRuleDialectLabel, CodeRuleAstLanguage> = new Map(
  SUPPORTED.flatMap(entry => entry.dialects.map(dialect => [dialect.label, entry.id as CodeRuleAstLanguage] as const)),
);
/** The language a supported dialect is one of: the registry entry that lists it (`tsx` is `typescript`'s). */
export const codeRuleDialectLanguage = (dialect: CodeRuleDialectLabel): CodeRuleAstLanguage => DIALECT_LANGUAGES.get(dialect)!;
/**
 * The language whose files a guest language is read inside (its `builtWith`: a Python format string is read inside
 * Python files), else the language itself.
 */
export const codeRuleHostLanguage = (language: CodeRuleAstLanguage): CodeRuleAstLanguage => {
  const entry: RegistryEntry = ENTRIES[language];
  return "builtWith" in entry ? (entry.builtWith as CodeRuleAstLanguage) : language;
};
/** Every supported dialect, in the registry's order. */
export const CODE_RULE_DIALECT_LABELS: readonly CodeRuleDialectLabel[] = [...DIALECT_LANGUAGES.keys()];
/** Each supported dialect suffix and the dialect it selects, for `languageOfPath`. Planned languages route nothing. */
export const CODE_RULE_DIALECT_SUFFIXES: ReadonlyMap<string, CodeRuleDialectLabel> = new Map(
  Object.values(CODE_RULE_DIALECTS).flatMap(dialect => dialect.suffixes.map(suffix => [suffix, dialect.label] as const)),
);
/** The dialect a path routes to, as the host's walk and the native repository index route it (see `languageOfPath`). */
export const codeRuleDialectForPath = (path: string): CodeRuleDialectLabel | undefined => languageOfPath(CODE_RULE_DIALECT_SUFFIXES, path);
/** What a language's registry entry declares for a capability. */
export const codeRuleLanguageCapability = (language: CodeRuleLanguageId, capability: CodeRuleSemanticCapability): CodeRuleCapabilitySupport =>
  ENTRIES[language].capabilities[capability];
export const codeRuleLanguageImplements = (language: CodeRuleAstLanguage, capability: CodeRuleSemanticCapability): boolean =>
  codeRuleLanguageCapability(language, capability) === "supported";
export const codeRuleLanguageSuppressions = (language: CodeRuleAstLanguage): readonly CodeRuleSuppression[] => ENTRIES[language].suppressions as readonly CodeRuleSuppression[];
/** How a registry entry's files embed another language: the `via`s of its `embeds`, each once, in declaration order. */
export const codeRuleLanguageEmbedVias = (language: CodeRuleLanguageId): readonly string[] => {
  const entry: RegistryEntry = ENTRIES[language];
  return "embeds" in entry ? [...new Set(entry.embeds.map(embed => embed.via))] : [];
};
/** Eager, whole-program `via`s accepted by JSON `ast.embedded` clauses (`GrammarDialect::program_embeds`). */
export const codeRuleLanguageProgramEmbedVias = (language: CodeRuleLanguageId): readonly string[] => {
  const entry: RegistryEntry = ENTRIES[language];
  return "embeds" in entry
    ? [...new Set(entry.embeds.filter(embed => !("demand" in embed && embed.demand) && !("places" in embed)).map(embed => embed.via))]
    : [];
};
/** Every language whose files embed another, with its `via`s (`codeRuleLanguageEmbedVias`). */
export const CODE_RULE_EMBEDDING_LANGUAGES: readonly (readonly [CodeRuleLanguageId, readonly string[]])[] = CODE_RULE_LANGUAGE_IDS.map(
  language => [language, codeRuleLanguageEmbedVias(language)] as const,
).filter(([, vias]) => vias.length > 0);

/** Listed files read as text only (regex rules over their content): formats that are no registry language. */
const TEXT_SOURCE_SUFFIXES: ReadonlyMap<string, CodeRuleSourceLanguage> = new Map<string, CodeRuleSourceLanguage>([
  [".json", "json"],
  [".yaml", "yaml"],
  [".yml", "yaml"],
  [".toml", "toml"],
  [".md", "markdown"],
  [".mdx", "markdown"],
  [".rst", "text"],
  [".txt", "text"],
  [".sh", "text"],
  [".bash", "text"],
  [".zsh", "text"],
  [".html", "text"],
  [".css", "text"],
  [".scss", "text"],
]);

/** Each planned language's suffixes: their files are read as text until the engine reads the language. */
const PLANNED_SUFFIXES: readonly string[] = LANGUAGE_REGISTRY.flatMap(entry => (STATUSES[entry.id] === "planned" ? entry.dialects.flatMap(dialect => dialect.suffixes) : []));

/**
 * The listed suffixes and the file label each selects: every supported dialect's, each planned language's (as text),
 * and the other text files'. A supported dialect's suffix wins over a text one. A listed file in some code rule's
 * scope is read; an unlisted one only for a rule that reads text (`UNLISTED_TEXT_LANGUAGE`). The native repository
 * index receives the same map.
 */
export const SOURCE_LANGUAGES: ReadonlyMap<string, CodeRuleSourceLanguage> = new Map<string, CodeRuleSourceLanguage>([
  ...CODE_RULE_DIALECT_SUFFIXES,
  ...[...PLANNED_SUFFIXES.map(suffix => [suffix, "text"] as const), ...TEXT_SOURCE_SUFFIXES].filter(([suffix]) => !CODE_RULE_DIALECT_SUFFIXES.has(suffix)),
]);

/**
 * Files listed by their whole name, as no suffix names them (a name longer than its suffix is needed): the package
 * ignore files that decide which files of a package npm publishes (`file.package.published`), which AST rules read
 * too. Keyed lowercase; a listed name wins over the suffixes. The native repository index receives the same map.
 */
export const SOURCE_NAMES: ReadonlyMap<string, CodeRuleSourceLanguage> = new Map<string, CodeRuleSourceLanguage>([
  [".npmignore", "text"],
  [".gitignore", "text"],
]);

/**
 * The label of a listed file `path` (its whole name in `SOURCE_NAMES`, else its suffix in `SOURCE_LANGUAGES`), or
 * undefined for an unlisted file.
 */
export function sourceLanguageOfPath(path: string): CodeRuleSourceLanguage | undefined {
  const name = path.slice(path.lastIndexOf("/") + 1).replace(/[A-Z]+/g, upper => upper.toLowerCase());
  return SOURCE_NAMES.get(name) ?? languageOfPath(SOURCE_LANGUAGES, path);
}

/**
 * The label an unlisted file (one `sourceLanguageOfPath` has no label for: `Justfile`, `LICENSE`, `*.lock`) is read
 * with. Such a file is read only where a code rule that reads text (a `regex` or `file` clause) has it in scope, and
 * one holding a NUL byte is binary and skipped silently; the native repository index applies the same label.
 */
export const UNLISTED_TEXT_LANGUAGE: CodeRuleSourceLanguage = "text";
