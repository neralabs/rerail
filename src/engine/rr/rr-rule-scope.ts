/**
 * Where a checkout's `.rerail` rule applies: the folders its placement turns it on in, at which mode, and the files its
 * documents' `.language` and `.scope` take. A written file starts a run only for the rules that take it, and a finding
 * counts only where its rule's placement puts the rule on.
 */
import { globPattern } from "../catalog/rule-pack-matcher.js";
import { type CodeRulePlacement, folderContains } from "../catalog/repository-model.js";
import type { RuleMode } from "../catalog/rule-mode.js";
import type { RerailRuleEntry, RerailRunDocument } from "../code-rule/code-rule-dsl-catalog.js";
import {
  codeRuleDialectForPath,
  codeRuleLanguageDialects,
  isCodeRuleAstLanguage,
  type CodeRuleDialectLabel,
} from "../code-rule/code-rule-languages.js";

/**
 * The rule's mode at `path` (relative to the checkout): the deepest placement folder holding the path decides, as for
 * every code rule. Undefined outside every folder, and where that folder turns the rule off.
 */
export function modeAt(placement: CodeRulePlacement, path: string): RuleMode | undefined {
  if (placement.length === 1 && placement[0]!.folder === "") {
    return placement[0]!.mode ?? undefined;
  }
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

/** Whether one of `globs` matches `path`; undefined where a glob does not read here (the engine read it, so the caller runs the rule rather than skip it). */
function matchesAny(globs: readonly string[], path: string): boolean | undefined {
  try {
    return globPattern(globs).test(path);
  } catch {
    return undefined;
  }
}

function tryCompileGlob(globs: readonly string[]): RegExp | "invalid" {
  try {
    return globPattern(globs);
  } catch {
    return "invalid";
  }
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

function globListKey(globs: readonly string[]): string {
  if (globs.length === 0) return "";
  let key = "";
  for (const glob of globs) key += `${glob.length}:${glob}`;
  return key;
}

function placementKey(placement: CodeRulePlacement): string {
  let key = "";
  for (const entry of placement) key += `${entry.folder.length}:${entry.folder}=${entry.mode ?? ""};`;
  return key;
}

function matchesPlacementAndGlobs(matcher: CompiledScopeMatcher, path: string): boolean {
  if (modeAt(matcher.placement, path) === undefined) return false;
  if (matcher.include !== null && !matcher.include.test(path)) return false;
  if (matcher.exclude !== null && matcher.exclude.test(path)) return false;
  return true;
}

/**
 * Compiles a deduplicated, dialect-indexed `takes(path)` predicate over `rules`. Produces the exact
 * same answer as `rules.some(rule => takes(rule, path))` while evaluating each file's dialect once
 * and skipping duplicate scopes shared by rules in the same pack.
 */
export function compileRuleTakes(
  rules: readonly RerailRuleEntry[],
  options?: { readonly activeOnly?: boolean },
): (path: string) => boolean {
  const byDialect = new Map<CodeRuleDialectLabel, CompiledScopeMatcher[]>();
  const anyLanguage: CompiledScopeMatcher[] = [];
  const textMatchers: CompiledScopeMatcher[] = [];
  const seen = new Set<string>();
  const requireActive = options?.activeOnly === true;

  for (const rule of rules) {
    if (!rule.placement.some(entry => entry.mode !== null)) continue;
    if (requireActive && rule.placement.length === 0) continue;
    const pKey = placementKey(rule.placement);
    for (const document of rule.documents) {
      const { include, exclude, text } = document.scope;
      const scopeKey = `${pKey}\0${document.language ?? "*"}\0${globListKey(include)}\0${globListKey(exclude)}\0${globListKey(text)}`;
      if (seen.has(scopeKey)) continue;
      seen.add(scopeKey);

      const compiledInclude = include.length === 0 ? null : tryCompileGlob(include);
      const compiledExclude = exclude.length === 0 ? null : tryCompileGlob(exclude);
      const compiledText = text.length === 0 ? null : tryCompileGlob(text);
      const matcher: CompiledScopeMatcher = {
        placement: rule.placement,
        // Invalid include falls back to matching (matchesAny ?? true); invalid exclude falls back to not excluding.
        include: compiledInclude === "invalid" ? null : compiledInclude,
        exclude: compiledExclude === "invalid" ? null : compiledExclude,
        text: compiledText,
      };

      if (document.language === null || !isCodeRuleAstLanguage(document.language)) {
        anyLanguage.push(matcher);
      } else {
        for (const dialect of codeRuleLanguageDialects(document.language)) {
          let list = byDialect.get(dialect);
          if (list === undefined) {
            list = [];
            byDialect.set(dialect, list);
          }
          list.push(matcher);
        }
        if (compiledText !== null) textMatchers.push(matcher);
      }
    }
  }

  if (byDialect.size === 0 && anyLanguage.length === 0 && textMatchers.length === 0) {
    return () => false;
  }

  return (path: string): boolean => {
    const dialect = codeRuleDialectForPath(path);
    if (dialect !== undefined) {
      const dialectMatchers = byDialect.get(dialect);
      if (dialectMatchers !== undefined) {
        for (const matcher of dialectMatchers) {
          if (matchesPlacementAndGlobs(matcher, path)) return true;
        }
      }
    }
    for (const matcher of anyLanguage) {
      if (matchesPlacementAndGlobs(matcher, path)) return true;
    }
    if (textMatchers.length > 0 && !isHiddenBasename(path)) {
      for (const matcher of textMatchers) {
        if ((matcher.text === "invalid" || matcher.text!.test(path)) && matchesPlacementAndGlobs(matcher, path)) {
          return true;
        }
      }
    }
    return false;
  };
}

/** Whether `path` lies inside one of `folders` (relative to the same checkout): a checkout nested in it, for instance. */
export function insideAny(folders: readonly string[], path: string): boolean {
  return folders.some(folder => path.startsWith(`${folder}/`));
}
