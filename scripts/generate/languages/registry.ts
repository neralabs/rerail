import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { basename, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { z } from "zod";

/**
 * The language registry (`languages/*.json`, format `rerail.language/v1`; see docs/language-packs.md): its schema, its
 * cross-entry rules, and the host module generated from it. The engine reads the same files in `native/build.rs`
 * (`native/src/build_languages.rs`), which applies the same rules, and a native test checks the generated module
 * against the engine's tables.
 */

const ROOT = resolve(fileURLToPath(import.meta.url), "..", "..", "..", "..");
export const LANGUAGES_DIRECTORY = resolve(ROOT, "languages");
export const LANGUAGE_REGISTRY_MODULE_PATH = resolve(ROOT, "src", "engine", "code-rule", "code-rule-language-registry.generated.ts");
export const DASHBOARD_LANGUAGES_MODULE_PATH = resolve(ROOT, "ui", "models", "languages.generated.js");
/** The languages only tests see: planned, in no product registry, host module or build (docs/language-packs.md). */
export const TEST_LANGUAGES_DIRECTORY = resolve(ROOT, "native", "test-languages");

export const LANGUAGE_REGISTRY_FORMAT = "rerail.language/v1";
/** The parser implementations a dialect may name: tree-sitter, Forte (Rerail's port, native/crates/forte/src/code_rule_dsl/blade/forte/), or the rule engine's own `.rerail` parser (native/crates/rr_syntax/src/syntax.rs). */
export const LANGUAGE_PARSERS = ["tree-sitter", "forte", "rr", "bitlex", "literal"] as const;

const name = z.string().regex(/^[a-z][a-z0-9-]*$/u, "Must be lowercase letters, digits and dashes, starting with a letter.");
const support = z.enum(["supported", "refused", "not-supported-yet"]);
const dialectSchema = z
  .object({
    label: name,
    variant: z.string().regex(/^[A-Z][A-Za-z0-9]*$/u, "Must be the engine's GrammarDialect variant (a Rust type name).").optional(),
    /** None: a dialect read only as a guest grammar (decision 0238), never selected by a file. */
    suffixes: z.array(z.string().regex(/^\.[^/A-Z]+$/u, "Must be a lowercase `.suffix`.")),
    parser: z.enum(LANGUAGE_PARSERS).optional(),
    grammar: z.string().regex(/^(?:vendored:[a-z][a-z0-9-]*|native:[a-z][a-z0-9-]*|ast-grep:[A-Z][A-Za-z0-9]*)$/u, "Must be vendored:<name>, native:<name> or ast-grep:<Language>.").optional(),
    tapeTag: z.number().int().min(1).max(255).optional(),
  })
  .strict();

export const languageEntrySchema = z
  .object({
    format: z.literal(LANGUAGE_REGISTRY_FORMAT),
    id: name,
    status: z.enum(["supported", "planned"]),
    family: name,
    dialects: z.array(dialectSchema).min(1),
    runsOn: z.array(name).min(1).optional(),
    /** The language whose `lang-<id>` build feature builds this guest language. The engine reads it; the host does not. */
    builtWith: name.optional(),
    capabilities: z.record(z.string(), support),
    suppressions: z.array(name),
    /** `dialects`: the embedded language's dialects the embedding gives, every one where absent; a language embeds itself only through dialects it names (Markdown's inline grammar). */
    /** `places` (decision 0470): a `call-argument` embed's calls whose positional argument holds the language, by the callee's qualified name. */
    /** `demand` (decision 0597): built only where a rule asks for a program at its place, never at a file's load (a Vue template's code, each piece a program of its own). */
    embeds: z
      .array(
        z
          .object({
            language: name,
            via: name,
            dialects: z.array(name).min(1).optional(),
            places: z.array(z.object({ callee: z.string().regex(/^[A-Za-z_][A-Za-z0-9_]*(\.[A-Za-z_][A-Za-z0-9_]*)*$/), argument: z.number().int().min(0) }).strict()).min(1).optional(),
            demand: z.boolean().optional(),
          })
          .strict(),
      )
      .optional(),
    /** Grammars of a part of a dialect (decision 0082): `name` is `dialect` parsed from `start`. The engine reads them; the host does not. */
    // A grammar of a part of a dialect: parsed from the node kind `start` by its hand-written parser (decision 0466),
    // its tapes under a tag of its own.
    fragments: z.array(z.object({ name, dialect: name, start: z.string().regex(/^[a-z][a-z0-9_]*$/), tapeTag: z.number().int().min(1).max(255) }).strict()).optional(),
  })
  .strict()
  .superRefine((entry, context) => {
    const issue = (path: (string | number)[], message: string) => context.addIssue({ code: "custom", path, message });
    if (!entry.dialects.some((dialect) => dialect.suffixes.length > 0)) issue(["dialects"], "A language has a dialect that lists a file suffix.");
    entry.dialects.forEach((dialect, index) => {
      if (entry.status !== "supported") return;
      for (const key of ["variant", "parser", "grammar", "tapeTag"] as const) {
        if (dialect[key] === undefined) issue(["dialects", index, key], `A supported dialect needs a ${key}; a supported language needs a grammar for every dialect.`);
      }
    });
    if (entry.status === "planned") {
      if (entry.runsOn !== undefined) issue(["runsOn"], "A planned language runs on no dialect yet.");
      if (Object.values(entry.capabilities).includes("supported")) issue(["capabilities"], "A planned language supports no capability yet.");
    }
    if (new Set(entry.suppressions).size !== entry.suppressions.length) issue(["suppressions"], "Suppressions repeat.");
    for (const embed of entry.embeds ?? []) if (embed.language === entry.id && embed.dialects === undefined) issue(["embeds"], "A language embeds itself only through dialects it names.");
    for (const embed of entry.embeds ?? []) if ((embed.via === "call-argument") !== (embed.places !== undefined)) issue(["embeds"], "Places belong to `call-argument`, which has at least one.");
    for (const embed of entry.embeds ?? []) if (embed.demand && embed.places !== undefined) issue(["embeds"], "A program built on demand has no places.");
  });

export type LanguageEntry = z.infer<typeof languageEntrySchema>;

/** One language file of the registry: its name, and the entry it holds. */
export type RegistryEntry = { file: string; entry: LanguageEntry };

/** Claims of a key by one file: the second claim of a kind and key is a problem. */
type ClaimKey = (kind: string, key: string, file: string) => void;

function claimDialects({ file, entry }: RegistryEntry, claim: ClaimKey): void {
  for (const dialect of entry.dialects) {
    claim("dialect label", dialect.label, file);
    for (const suffix of dialect.suffixes) claim("suffix", suffix, file);
    if (dialect.tapeTag !== undefined) claim("tape tag", String(dialect.tapeTag), file);
  }
  for (const fragment of entry.fragments ?? []) claim("tape tag", String(fragment.tapeTag), file);
}

function embedProblems({ file, entry }: RegistryEntry, entries: readonly RegistryEntry[], ids: ReadonlySet<string>): string[] {
  const embeds = entry.embeds ?? [];
  const problems = embeds.filter(embed => !ids.has(embed.language)).map(embed => `${file}: embeds unknown language ${embed.language}`);
  if (entry.status !== "supported") return problems;
  for (const embed of embeds) {
    const embedded = entries.find(({ entry: candidate }) => candidate.id === embed.language)?.entry;
    for (const label of embed.dialects ?? []) {
      if (embedded && !embedded.dialects.some((dialect) => dialect.label === label)) problems.push(`${file}: embeds ${embed.language}'s dialect ${label}, which it has not`);
    }
    if (embedded && embedded.status !== "supported") {
      problems.push(
        `${file}: embeds planned language ${embed.language}; a supported language embeds only supported ones`,
      );
    }
  }
  return problems;
}

/** A supported language's `runsOn`: it starts with its first dialect, names its own, and each is a supported dialect of its family. */
function runsOnProblems({ file, entry }: RegistryEntry, dialects: ReadonlyMap<string, LanguageEntry>): string[] {
  const problems: string[] = [];
  const own = entry.dialects.map(dialect => dialect.label);
  const runsOn = entry.runsOn ?? own;
  if (runsOn[0] !== own[0]) problems.push(`${file}: runsOn starts with the language's first dialect, ${own[0]}`);
  if (new Set(runsOn).size !== runsOn.length) problems.push(`${file}: runsOn repeats a dialect`);
  for (const label of own) if (!runsOn.includes(label)) problems.push(`${file}: runsOn omits its own dialect ${label}`);
  return [...problems, ...runsOn.filter(label => !isFamilyDialect(dialects.get(label), entry.family)).map(label => `${file}: runsOn dialect ${label} is not a supported dialect of family ${entry.family}`)];
}

const isFamilyDialect = (owner: LanguageEntry | undefined, family: LanguageEntry["family"]): boolean => owner?.status === "supported" && owner.family === family;

function familySuppressionProblems({ file, entry }: RegistryEntry, entries: readonly RegistryEntry[]): string[] {
  const suppressions = JSON.stringify(entry.suppressions);
  return entries
    .filter(({ entry: sibling }) => isFamilyDialect(sibling, entry.family) && JSON.stringify(sibling.suppressions) !== suppressions)
    .map(({ file: other }) => `${file} and ${other} share family ${entry.family} but not its suppressions`);
}

/** Cross-entry rules: unique ids, labels, suffixes and tape tags; one capability vocabulary; runsOn and embeds resolve; a family's languages share its suppressions. */
export function languageRegistryProblems(entries: readonly RegistryEntry[]): string[] {
  const problems: string[] = [];
  const owners = new Map<string, string>();
  const claim: ClaimKey = (kind, key, file) => {
    const other = owners.get(`${kind}:${key}`);
    if (other === undefined) owners.set(`${kind}:${key}`, file);
    else problems.push(`${file}: ${kind} ${key} is also ${other}'s`);
  };
  const ids = new Set(entries.map(({ entry }) => entry.id));
  const capabilities = JSON.stringify(Object.keys(entries[0]?.entry.capabilities ?? {}).toSorted());
  const dialects = new Map(entries.flatMap(({ entry }) => entry.dialects.map(dialect => [dialect.label, entry] as const)));
  for (const item of entries) {
    const { file, entry } = item;
    if (`${entry.id}.json` !== basename(file)) problems.push(`${file}: id ${entry.id} must equal the file name`);
    claim("id", entry.id, file);
    if (JSON.stringify(Object.keys(entry.capabilities).toSorted()) !== capabilities) problems.push(`${file}: capabilities must name the same capabilities as ${entries[0]!.file}`);
    claimDialects(item, claim);
    problems.push(...embedProblems(item, entries, ids));
    if (entry.status === "supported") problems.push(...runsOnProblems(item, dialects), ...familySuppressionProblems(item, entries));
  }
  return problems;
}

/** Supported languages in the order they were added (their first dialect's tape tag), then planned ones by id. */
function compareEntries(left: LanguageEntry, right: LanguageEntry): number {
  const rank = (entry: LanguageEntry) => (entry.status === "supported" ? entry.dialects[0]!.tapeTag! : 256);
  return rank(left) - rank(right) || (left.id < right.id ? -1 : left.id > right.id ? 1 : 0);
}

/** Every `.json` file of `directory` parsed against the schema, reported as `label/<file>`; schema problems go to `problems`. */
function readEntries(directory: string, label: string, problems: string[]): RegistryEntry[] {
  const entries: RegistryEntry[] = [];
  for (const file of readdirSync(directory).filter(file => file.endsWith(".json")).toSorted()) {
    const parsed = languageEntrySchema.safeParse(JSON.parse(readFileSync(resolve(directory, file), "utf8")));
    if (parsed.success) entries.push({ file: `${label}/${file}`, entry: parsed.data });
    else problems.push(...parsed.error.issues.map(issue => `${label}/${file}: ${issue.path.join("/") || "(root)"}: ${issue.message}`));
  }
  return entries;
}

/**
 * Every registry file in `directory`, parsed, validated, and in registry order; throws naming each problem. The product
 * registry is `languages/`; `testDirectory` (`native/test-languages/`) adds the planned languages only tests see, checked by
 * the same rules and against the registry for repeated ids, labels, suffixes and tape tags. The generated host module
 * never takes it: tests that need it (`exemplarLanguageRegistry` in test/support) read both.
 */
export function readLanguageRegistry(directory = LANGUAGES_DIRECTORY, testDirectory?: string): LanguageEntry[] {
  const problems: string[] = [];
  const entries = readEntries(directory, "languages", problems);
  if (entries.length === 0 && problems.length === 0) problems.push("languages/ holds no language");
  if (testDirectory !== undefined) {
    for (const test of readEntries(testDirectory, "native/test-languages", problems)) {
      if (test.entry.status !== "planned") problems.push(`${test.file}: a test-only language is planned: it must not need an engine variant`);
      entries.push(test);
    }
  }
  if (problems.length === 0) problems.push(...languageRegistryProblems(entries));
  if (problems.length > 0) throw new Error(`Invalid language registry:\n${problems.join("\n")}`);
  return entries.map(({ entry }) => entry).toSorted(compareEntries);
}

/** The values of the generated host module, from `entries`: the registry and the named lists the host's types and schemas read. */
export function languageRegistryExports(entries: readonly LanguageEntry[]) {
  const supported = entries.filter(entry => entry.status === "supported");
  const unique = (values: readonly string[]) => [...new Set(values)];
  return {
    LANGUAGE_REGISTRY: entries,
    CODE_RULE_LANGUAGE_IDS: entries.map(entry => entry.id),
    CODE_RULE_AST_LANGUAGES: supported.map(entry => entry.id),
    CODE_RULE_PLANNED_LANGUAGES: entries.filter(entry => entry.status === "planned").map(entry => entry.id),
    CODE_RULE_LANGUAGE_FAMILIES: unique(supported.map(entry => entry.family)),
    CODE_RULE_SEMANTIC_CAPABILITIES: Object.keys(entries[0]?.capabilities ?? {}),
    CODE_RULE_SUPPRESSIONS: unique(supported.flatMap(entry => entry.suppressions)),
  };
}

const literalList = (values: readonly string[]) => `[${values.map(value => JSON.stringify(value)).join(", ")}]`;

/** `src/engine/code-rule/code-rule-language-registry.generated.ts`: the registry, and the named lists the host's types and schemas read. */
export function renderLanguageRegistryModule(entries: readonly LanguageEntry[] = readLanguageRegistry()): string {
  const exported = languageRegistryExports(entries);
  return [
    "// Generated by scripts/generate/languages/registry.ts; do not edit. Source: languages/*.json (`npm run generate:languages`).",
    "",
    "/** The language registry (rerail.language/v1): supported languages in the order they were added, then planned ones. */",
    `export const LANGUAGE_REGISTRY = /* registry */ ${JSON.stringify(exported.LANGUAGE_REGISTRY, null, 2)} /* end registry */ as const;`,
    "",
    "/** Every language a rule may name: supported, then planned. */",
    `export const CODE_RULE_LANGUAGE_IDS = ${literalList(exported.CODE_RULE_LANGUAGE_IDS)} as const;`,
    "/** The languages the engine reads. */",
    `export const CODE_RULE_AST_LANGUAGES = ${literalList(exported.CODE_RULE_AST_LANGUAGES)} as const;`,
    "/** The languages a rule may name that the engine does not read yet. */",
    `export const CODE_RULE_PLANNED_LANGUAGES = ${literalList(exported.CODE_RULE_PLANNED_LANGUAGES)} as const;`,
    "/** The semantic families of the supported languages. */",
    `export const CODE_RULE_LANGUAGE_FAMILIES = ${literalList(exported.CODE_RULE_LANGUAGE_FAMILIES)} as const;`,
    "/** The capabilities every entry declares support for. */",
    `export const CODE_RULE_SEMANTIC_CAPABILITIES = ${literalList(exported.CODE_RULE_SEMANTIC_CAPABILITIES)} as const;`,
    "/** The suppression comments the supported languages honour. */",
    `export const CODE_RULE_SUPPRESSIONS = ${literalList(exported.CODE_RULE_SUPPRESSIONS)} as const;`,
    "",
  ].join("\n");
}

/**
 * Each language's name as people read it, for the dashboard's Language or framework filter. The registry holds no such
 * name (a dialect's `variant` is a Rust type name: `Cpp`, `CSharp`), and its files are part of the engine's identity
 * (`native/build.rs`), so the names live here. Every language the dashboard lists needs one: generating fails without.
 */
export const LANGUAGE_NAMES: Readonly<Record<string, string>> = {
  python: "Python", typescript: "TypeScript", javascript: "JavaScript", php: "PHP", blade: "Blade", rust: "Rust", sql: "SQL", vue: "Vue",
  java: "Java", go: "Go", csharp: "C#", c: "C", cpp: "C++", html: "HTML", css: "CSS", json: "JSON", markdown: "Markdown", rr: "Rerail rule files",
  kotlin: "Kotlin", swift: "Swift", scala: "Scala",
};

/**
 * The languages the dashboard lists (every one but a guest language, built with another and read only inside its files),
 * each with its name, the file suffixes of its dialects, and the languages its rules run on (`runsOn`, its dialects'
 * languages: a `typescript` rule runs on JavaScript files too). Throws for a listed language with no name in
 * `LANGUAGE_NAMES`, or a name for no listed language.
 */
export function dashboardLanguages(entries: readonly LanguageEntry[]) {
  const listed = entries.filter(entry => entry.builtWith === undefined);
  const languageOf = new Map(entries.flatMap(entry => entry.dialects.map(dialect => [dialect.label, entry.id] as const)));
  const problems = [
    ...listed.filter(entry => LANGUAGE_NAMES[entry.id] === undefined).map(entry => `languages/${entry.id}.json: no name in LANGUAGE_NAMES (scripts/generate/languages/registry.ts)`),
    ...Object.keys(LANGUAGE_NAMES).filter(id => !listed.some(entry => entry.id === id)).map(id => `LANGUAGE_NAMES names ${id}, which the dashboard does not list`),
  ];
  if (problems.length > 0) throw new Error(`Invalid language names:\n${problems.join("\n")}`);
  return listed.map(entry => ({
    id: entry.id,
    name: LANGUAGE_NAMES[entry.id]!,
    suffixes: entry.dialects.flatMap(dialect => dialect.suffixes),
    runsOn: [...new Set((entry.runsOn ?? entry.dialects.map(dialect => dialect.label)).map(label => languageOf.get(label)!))],
  }));
}

/**
 * `ui/models/languages.generated.js`: the dashboard's languages (`dashboardLanguages`), so it keeps no table of the
 * languages themselves. The one table left there is `PACK_LANGUAGE` in `ui/models/languages.js` (the language each of
 * Rerail's packs is filed under on Add rule packs), until a pack says its languages.
 */
export function renderDashboardLanguagesModule(entries: readonly LanguageEntry[] = readLanguageRegistry()): string {
  return [
    "// Generated by scripts/generate/languages/registry.ts; do not edit. Source: languages/*.json (`npm run generate:languages`).",
    "",
    "/**",
    " * The languages a rule can affect, for the Language or framework filter: each one's id (what a rule's `language`",
    " * names), its name, the file suffixes of its dialects, and the languages its rules run on.",
    " */",
    "export const LANGUAGES = [",
    ...dashboardLanguages(entries).map(language => `  ${JSON.stringify(language)},`),
    "];",
    "",
  ].join("\n");
}

if (process.argv[1] !== undefined && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  // Both are rendered before either is written: a language with no name writes neither.
  const entries = readLanguageRegistry();
  const host = renderLanguageRegistryModule(entries), dashboard = renderDashboardLanguagesModule(entries);
  writeFileSync(LANGUAGE_REGISTRY_MODULE_PATH, host);
  writeFileSync(DASHBOARD_LANGUAGES_MODULE_PATH, dashboard);
  process.stdout.write(`Wrote ${LANGUAGE_REGISTRY_MODULE_PATH}\nWrote ${DASHBOARD_LANGUAGES_MODULE_PATH}\n`);
}
