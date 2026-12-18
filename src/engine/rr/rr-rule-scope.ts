/**
 * Where a checkout's `.rerail` rule applies: the folders its placement turns it on in, at which mode, and the files its
 * documents' `.language` and `.scope` take. A written file starts a run only for the rules that take it, and a finding
 * counts only where its rule's placement puts the rule on.
 */
import { globPattern } from "../catalog/rule-pack-matcher.js";
import { type CodeRulePlacement, folderContains } from "../catalog/repository-model.js";
import type { RuleMode } from "../catalog/rule-mode.js";
import type { RuleDocument } from "../catalog/rule-store.js";
import type { RerailRuleEntry, RerailRunDocument } from "../code-rule/code-rule-dsl-catalog.js";
import {
  CODE_RULE_DIALECT_LABELS,
  CODE_RULE_DIALECTS,
  type CodeRuleAstLanguage,
  type CodeRuleDialectLabel,
  codeRuleDialectForPath,
  codeRuleDialectLanguage,
  codeRuleHostLanguage,
  codeRuleLanguageDialects,
  isCodeRuleAstLanguage,
} from "../code-rule/code-rule-languages.js";

/**
 * The rule's mode at `path` (relative to the checkout): the deepest placement folder holding the path decides, as for
 * every code rule. Undefined outside every folder, and where that folder turns the rule off.
 */
export function modeAt(placement: CodeRulePlacement, path: string): RuleMode | undefined {
  if (placement.length === 1 && placement[0]!.folder === "") return placement[0]!.mode ?? undefined;
  let bestLength = -1;
  let bestMode: RuleMode | undefined;
  for (const entry of placement) {
    if (entry.folder.length > bestLength && folderContains(entry.folder, path)) {
      bestLength = entry.folder.length;
      bestMode = entry.mode ?? undefined;
    }
  }
  return bestMode;
}

const COMPILED_GLOBS = new Map<string, RegExp | "invalid">();
const MAX_CACHED_GLOBS = 4096;

function globListKey(globs: readonly string[]): string {
  let key = "";
  for (const glob of globs) key += `${glob.length}:${glob}`;
  return key;
}

function cachedGlob(globs: readonly string[]): RegExp | "invalid" {
  const key = globListKey(globs);
  const hit = COMPILED_GLOBS.get(key);
  if (hit !== undefined) return hit;
  let compiled: RegExp | "invalid";
  try {
    compiled = globPattern(globs);
  } catch {
    compiled = "invalid";
  }
  if (COMPILED_GLOBS.size >= MAX_CACHED_GLOBS) COMPILED_GLOBS.clear();
  COMPILED_GLOBS.set(key, compiled);
  return compiled;
}

/** Whether one of `globs` matches `path`; undefined where a glob does not read here (the engine read it, so the caller runs the rule rather than skip it). */
function matchesAny(globs: readonly string[], path: string): boolean | undefined {
  const compiled = cachedGlob(globs);
  return compiled === "invalid" ? undefined : compiled.test(path);
}

/**
 * Whether a file of the rule's `.language` is at `path`: one of the language's dialects reads it. A rule of no
 * language, or of one the registry does not name, reads any file.
 */
function ofLanguage(language: string | null, path: string): boolean {
  if (language === null || !isCodeRuleAstLanguage(language)) return true;
  const dialect = codeRuleDialectForPath(path);
  return dialect !== undefined && codeRuleLanguageDialects(language).includes(dialect);
}

function isHiddenBasename(path: string): boolean {
  return path.charCodeAt(path.lastIndexOf("/") + 1) === 46;
}

/**
 * Whether a `.scope text` glob of `text` reads `path` as text. The engine reads no hidden file (`.draft.html`) as text
 * (`corpus::scoped`), so a write of one starts no run.
 */
function readsAsText(text: readonly string[], path: string): boolean {
  if (text.length === 0 || isHiddenBasename(path)) return false;
  return matchesAny(text, path) !== false;
}

/** Whether the document reads `path` as a file: one of its `.language`, or one a `.scope text` glob reads as text. */
function readsAsFile(document: Pick<RerailRunDocument, "scope" | "language">, path: string): boolean {
  return ofLanguage(document.language, path) || readsAsText(document.scope.text, path);
}

/**
 * Whether a document of a rule reads `path`, as its run selects files (`RerailScope`): one of its `include` globs
 * matches (any, when it has none), none of its `exclude` globs does, and it reads the file ({@link readsAsFile}).
 */
export function inRuleScope(document: Pick<RerailRunDocument, "scope" | "language">, path: string): boolean {
  if (!readsAsFile(document, path)) return false;
  const { include, exclude } = document.scope;
  const included = include.length === 0 || (matchesAny(include, path) ?? true);
  return included && (exclude.length === 0 || matchesAny(exclude, path) !== true);
}

/** Whether a write of `path` is one for `rule` to judge: its placement turns it on there and one of its documents takes the file. */
export function takes(rule: RerailRuleEntry, path: string): boolean {
  return modeAt(rule.placement, path) !== undefined && rule.documents.some(document => inRuleScope(document, path));
}

interface CompiledScopeMatcher {
  readonly placement: CodeRulePlacement;
  readonly include: RegExp | null;
  readonly exclude: RegExp | null;
  readonly text: RegExp | "invalid" | null;
}

function matchesPlacementAndGlobs(matcher: CompiledScopeMatcher, path: string): boolean {
  if (modeAt(matcher.placement, path) === undefined) return false;
  if (matcher.include !== null && !matcher.include.test(path)) return false;
  if (matcher.exclude !== null && matcher.exclude.test(path)) return false;
  return true;
}

function knownLanguage(language: string | null): language is CodeRuleAstLanguage {
  return language !== null && isCodeRuleAstLanguage(language);
}

function restriction(globs: readonly string[]): RegExp | null {
  if (!globs.length) return null;
  const pattern = cachedGlob(globs);
  return pattern === "invalid" ? null : pattern;
}

/** Share identical scopes and ask for a file's dialect once, even for a pack of hundreds of rules. */
export function compileRuleTakes(rules: readonly RerailRuleEntry[]): (path: string) => boolean {
  const byDialect = new Map<CodeRuleDialectLabel, CompiledScopeMatcher[]>();
  const any: CompiledScopeMatcher[] = [];
  const text: CompiledScopeMatcher[] = [];
  const seen = new Set<string>();
  function add(placement: CodeRulePlacement, { language, scope }: RerailRunDocument): void {
    const key = JSON.stringify([placement, language, scope]);
    if (seen.has(key)) return;
    seen.add(key);
    const matcher = {
      placement, include: restriction(scope.include), exclude: restriction(scope.exclude),
      text: scope.text.length ? cachedGlob(scope.text) : null,
    };
    if (!knownLanguage(language)) {
      any.push(matcher);
      return;
    }
    for (const dialect of codeRuleLanguageDialects(language)) append(dialect, matcher);
    if (matcher.text !== null) text.push(matcher);
  }
  function append(dialect: CodeRuleDialectLabel, matcher: CompiledScopeMatcher): void {
    const list = byDialect.get(dialect);
    if (list === undefined) byDialect.set(dialect, [matcher]);
    else list.push(matcher);
  }
  for (const rule of rules) {
    if (rule.placement.some(entry => entry.mode !== null)) rule.documents.forEach(doc => add(rule.placement, doc));
  }
  return path => {
    const matches = (matcher: CompiledScopeMatcher): boolean => matchesPlacementAndGlobs(matcher, path);
    if (any.some(matches)) return true;
    const dialect = codeRuleDialectForPath(path);
    if (dialect !== undefined && byDialect.get(dialect)?.some(matches)) return true;
    return !isHiddenBasename(path) && text.some(m => (m.text === "invalid" || m.text?.test(path)) && matches(m));
  };
}

/**
 * Paths `glob` may take, to ask whether it takes a file named with `suffix` (`.ts`): each alternative of its braces
 * with its wildcards filled, as written (`src/**\/*.ts` is `src/x.ts`) and with its last `*` standing for a name that
 * ends in `suffix` (`**\/*` is `x.ts`, `**\/*.test.*` is `x.test.x.ts`, `**\/*.php` is `x.blade.php` for `.blade.php`).
 * Each `**\/` is filled both as no folder and as one (`src/x/x.ts`), so an exclude of the top folder's files alone
 * (`*.ts`, `src/*.ts`) leaves a path the rule reads.
 * The caller tries each with the glob itself, so a path made here that the glob does not take decides nothing.
 */
function probePaths(glob: string, suffix: string): string[] {
  const brace = /\{([^{}]*)\}/u.exec(glob);
  if (brace !== null) return brace[1]!.split(",").flatMap(choice => probePaths(glob.slice(0, brace.index) + choice + glob.slice(brace.index + brace[0].length), suffix));
  const wildcards = (text: string): string => text.replace(/\*\*|[*?]/gu, "x");
  const fill = (text: string): string[] => [
    wildcards(text.replace(/(?:^|\/)\*\*\//gu, match => match.slice(0, -3))),
    ...(text.includes("**/") ? [wildcards(text.replace(/(^|\/)\*\*\//gu, "$1x/"))] : []),
  ];
  const last = glob.lastIndexOf("*");
  if (last < 0) return fill(glob);
  // What follows the last `*` may be the suffix's own end: `*.php` names a `.blade.php` file as `x.blade` and `.php`.
  const tail = glob.slice(last + 1);
  const names = [suffix, ...(tail.length > 0 && suffix.endsWith(tail) ? [suffix.slice(0, -tail.length)] : [])];
  return [...fill(glob), ...names.flatMap(name => fill(`${glob.slice(0, last)}x${name}${tail}`))];
}

/**
 * Whether `document` reads, in `dialect`, a file its scope takes ({@link inRuleScope}): a path one of its `include`
 * globs takes (any, when it has none), named with one of the dialect's suffixes, that no `exclude` glob takes.
 */
function takesDialect(document: Pick<RerailRunDocument, "scope" | "language">, dialect: CodeRuleDialectLabel): boolean {
  const include = document.scope.include.length === 0 ? ["**/*"] : document.scope.include;
  return CODE_RULE_DIALECTS[dialect].suffixes.some(suffix => include.some(glob => probePaths(glob, suffix)
    .some(path => codeRuleDialectForPath(path) === dialect && inRuleScope(document, path))));
}

/** The dialects a file is read in by its name: every one but a guest language's, which is read only inside another's files. */
const FILE_DIALECTS = CODE_RULE_DIALECT_LABELS.filter(dialect => codeRuleHostLanguage(codeRuleDialectLanguage(dialect)) === codeRuleDialectLanguage(dialect));

/**
 * The languages whose files `document` reads, as {@link inRuleScope} selects them, in the registry's order: those of
 * the dialects its `.language` runs on (the registry's `runsOn`: a `typescript` document reads `.tsx` and `.js` files
 * too) whose files its scope takes. So a `typescript` document that takes every file is TypeScript and JavaScript, and
 * one scoped to `**\/*.ts` is TypeScript. A document in a guest language counts as one in the language it is read
 * inside (an `eslint-directive` document reads the comments of TypeScript and JavaScript files). A document of no
 * language, or of one the engine does not read, counts for the languages its `include` globs take files of, and for
 * none when it has none: it reads every file, of no language in particular. A file read only as text (`.scope text`)
 * makes no language: the rule reads it as text, whatever it is.
 */
export function languagesInScope(document: Pick<RerailRunDocument, "scope" | "language">): CodeRuleAstLanguage[] {
  const language = document.language;
  if (language !== null && isCodeRuleAstLanguage(language) && codeRuleHostLanguage(language) !== language) {
    return languagesInScope({ ...document, language: codeRuleHostLanguage(language) });
  }
  const dialects = language !== null && isCodeRuleAstLanguage(language) ? codeRuleLanguageDialects(language)
    : document.scope.include.length === 0 ? [] : FILE_DIALECTS;
  return [...new Set(dialects.filter(dialect => takesDialect(document, dialect)).map(codeRuleDialectLanguage))];
}

/** Every language a JSON code rule's queries name (each `language` key below its clauses), each once. */
function namedLanguages(value: unknown, into = new Set<string>()): Set<string> {
  if (typeof value !== "object" || value === null) return into;
  for (const [key, child] of Object.entries(value)) {
    if (key === "language" && typeof child === "string") into.add(child);
    else namedLanguages(child, into);
  }
  return into;
}

/**
 * The languages whose files a rule reads ({@link languagesInScope}), each once: a `.rerail` rule's over all its
 * documents (its `parts` too), a JSON code rule's over the languages its queries name, with its scope (a rule whose
 * queries name none, a text rule, counts as a document of no language). A rule that reads the coding agent's tool calls
 * reads no file, and has none.
 */
export function ruleLanguages(document: RuleDocument): readonly CodeRuleAstLanguage[] {
  if (document.kind === "conversation" || (document.kind === "rerail" && document.rule.toolCalls)) return [];
  let languages = KNOWN_LANGUAGES.get(document.rule);
  if (languages === undefined) {
    languages = document.kind === "rerail" ? documentsLanguages([document.rule, ...document.rule.parts]) : codeRuleLanguages(document.rule);
    KNOWN_LANGUAGES.set(document.rule, languages);
  }
  return languages;
}

/** Each rule body's languages once worked out: the catalog keeps one body per rule until it is read again, and the dashboard asks for them at every poll. */
const KNOWN_LANGUAGES = new WeakMap<object, readonly CodeRuleAstLanguage[]>();

/** The languages whose files the documents of one rule read, each once ({@link languagesInScope}). */
export function documentsLanguages(documents: readonly Pick<RerailRunDocument, "scope" | "language">[]): CodeRuleAstLanguage[] {
  return [...new Set(documents.flatMap(languagesInScope))];
}

/**
 * The languages whose files a JSON code rule reads: its scope read as one document per language its queries name, or as
 * one of no language where they name none.
 */
export function codeRuleLanguages(rule: Extract<RuleDocument, { kind: "code" }>["rule"]): CodeRuleAstLanguage[] {
  const scope = { include: rule.scope?.include ?? [], exclude: rule.scope?.exclude ?? [], text: [] };
  const languages = [...namedLanguages(rule.clauses)];
  return documentsLanguages(languages.length === 0 ? [{ scope, language: null }] : languages.map(language => ({ scope, language })));
}

/** Whether `path` lies inside one of `folders` (relative to the same checkout): a checkout nested in it, for instance. */
export function insideAny(folders: readonly string[], path: string): boolean {
  return folders.some(folder => path.startsWith(`${folder}/`));
}
