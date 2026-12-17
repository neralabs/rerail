/**
 * The scope of a rule a coding agent can write: no file named like one holding secrets. A rule's findings in a file say
 * which clause fired where, so whoever writes the rule chooses what they tell about the file: one clause per guess at
 * its next character reads the file through them. Such rules are those an agent wrote in the library, and a checkout's
 * own (its `.rerail/rules/` folder and the packs its `.rerail` configuration lists), which any edit in the checkout can
 * write. A rule written in `.rerail` reads no such file whoever wrote it (the run is given the names: `rr-child.ts`),
 * and a conversation rule reads no file.
 */
import type { CodeRuleDslDocument } from "../code-rule/code-rule.js";
import { SENSITIVE_FILE_NAMES, SENSITIVE_FOLDER_NAMES } from "../path-boundary.js";
import type { LibraryRule } from "./repository-model.js";
import type { RuleDocument } from "./rule-store.js";

/**
 * `name` (a {@link SENSITIVE_FILE_NAMES} entry: `*` any run of characters, `{a,b}` either word) as a scope glob part that
 * matches it case-insensitively, as `sensitiveByName` does: each letter a class of its two cases.
 */
function caseless(name: string): string {
  return [...name].map(character => {
    const lower = character.toLowerCase();
    const upper = character.toUpperCase();
    return lower === upper ? character : `[${lower}${upper}]`;
  }).join("");
}

/** The scope globs of every path `sensitiveByName` judges secret-like: by its file name, or by a folder on the way. */
export const SECRET_PATH_GLOBS: readonly string[] = [
  ...SENSITIVE_FILE_NAMES.map(name => `**/${caseless(name)}`),
  ...SENSITIVE_FOLDER_NAMES.map(folder => `**/${caseless(folder)}/**`),
];

/**
 * Each JSON code rule with {@link SECRET_PATH_GLOBS} added to its scope's exclusions, by the rule: one rule is one
 * object while it is read, so every checkout's catalog compiles the one copy (`runningDocument`).
 */
const outsideSecrets = new WeakMap<CodeRuleDslDocument, CodeRuleDslDocument>();

/** `document` as a rule a coding agent can write runs: a JSON code rule where it ran, less secret-like files. */
export function outsideSecretPaths(document: RuleDocument): RuleDocument {
  if (document.kind !== "code") return document;
  let rule = outsideSecrets.get(document.rule);
  if (rule === undefined) {
    const scope = document.rule.scope ?? { include: ["**"], exclude: [] };
    rule = { ...document.rule, scope: { include: scope.include, exclude: [...scope.exclude, ...SECRET_PATH_GLOBS] } };
    outsideSecrets.set(document.rule, rule);
  }
  return { kind: "code", rule };
}

/** The library rule as it runs: one a coding agent wrote as it is now (`changedByAgent`) on no secret-like file. */
export function runningLibraryRule(rule: LibraryRule): LibraryRule {
  return rule.changedByAgent ? { ...rule, document: outsideSecretPaths(rule.document) } : rule;
}
