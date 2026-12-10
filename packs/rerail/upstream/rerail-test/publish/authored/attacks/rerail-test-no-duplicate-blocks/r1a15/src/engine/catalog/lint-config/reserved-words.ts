/**
 * Reserved words as the two linters the pack ports read them. ESLint's `no-shadow-restricted-names` list and
 * typescript-eslint's list are kept verbatim from each tool's release so a diff against upstream stays one-to-one.
 */

/** ESLint 9.x, lib/rules/utils/keywords.js. */
export const ESLINT_KEYWORDS: readonly string[] = [
  "break",
  "case",
  "catch",
  "class",
  "const",
  "continue",
  "debugger",
  "default",
  "delete",
  "do",
  "else",
  "export",
  "extends",
  "finally",
  "for",
  "function",
];

/** typescript-eslint 8.x, packages/utils/src/ts-eslint keywords (same order as upstream). */
export const TS_ESLINT_KEYWORDS: readonly string[] = [
  "break",
  "case",
  "catch",
  "class",
  "const",
  "continue",
  "debugger",
  "default",
  "delete",
  "do",
  "else",
  "enum",
  "export",
  "extends",
  "finally",
  "for",
  "function",
  "implements",
  "interface",
];
