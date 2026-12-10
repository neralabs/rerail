export type {
  CodeRuleDslArguments,
  CodeRuleDslAstWhen,
  CodeRuleDslBinds,
  CodeRuleDslCalls,
  CodeRuleDslFileCondition,
  CodeRuleDslFormatArgs,
  CodeRuleDslImportTarget,
  CodeRuleDslLanguageOptions,
  CodeRuleDslLayout,
  CodeRuleDslParse,
  CodeRuleDslResolves,
  CodeRuleDslValueTest,
} from "./code-rule.js";
import type {
  CodeRuleDslArguments,
  CodeRuleDslAstWhen,
  CodeRuleDslBinds,
  CodeRuleDslCalls,
  CodeRuleDslFileCondition,
  CodeRuleDslFormatArgs,
  CodeRuleDslImportTarget,
  CodeRuleDslLanguageOptions,
  CodeRuleDslLayout,
  CodeRuleDslParse,
  CodeRuleDslResolves,
  CodeRuleDslValueTest,
} from "./code-rule.js";

/** Every part of a code rule's DSL a semantic check reads. */
export interface CodeRuleDslParts {
  readonly arguments?: CodeRuleDslArguments;
  readonly when?: CodeRuleDslAstWhen;
  readonly binds?: CodeRuleDslBinds;
  readonly calls?: CodeRuleDslCalls;
  readonly file?: CodeRuleDslFileCondition;
  readonly formatArgs?: CodeRuleDslFormatArgs;
  readonly importTarget?: CodeRuleDslImportTarget;
  readonly languageOptions?: CodeRuleDslLanguageOptions;
  readonly layout?: CodeRuleDslLayout;
  readonly parse?: CodeRuleDslParse;
  readonly resolves?: CodeRuleDslResolves;
  readonly value?: CodeRuleDslValueTest;
}
