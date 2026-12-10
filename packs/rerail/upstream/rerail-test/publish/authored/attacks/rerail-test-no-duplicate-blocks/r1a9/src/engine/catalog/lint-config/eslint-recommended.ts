/**
 * eslint:recommended as each ESLint major the eslint pack's ports name ships it, read as data: a rule the preset turns
 * on keeps the pack's value when a config extends `eslint:recommended` (v8, `.eslintrc`) or `js.configs.recommended`
 * (v9, flat config). Each set is the release's own list (eslint@8.57.0 conf/eslint-recommended.js and
 * @eslint/js@9.12.0 src/configs/eslint-recommended.js), so each changes only with its release.
 */

/** eslint@8.57.0. */
export const ESLINT_RECOMMENDED_V8: ReadonlySet<string> = new Set([
  "constructor-super",
  "for-direction",
  "getter-return",
  "no-async-promise-executor",
  "no-case-declarations",
  "no-class-assign",
  "no-compare-neg-zero",
  "no-cond-assign",
  "no-const-assign",
  "no-constant-condition",
  "no-control-regex",
  "no-debugger",
  "no-delete-var",
  "no-dupe-args",
  "no-dupe-class-members",
  "no-dupe-else-if",
  "no-dupe-keys",
  "no-duplicate-case",
  "no-empty",
  "no-empty-character-class",
  "no-empty-pattern",
  "no-extra-semi",
  "no-mixed-spaces-and-tabs",
  "no-new-symbol",
]);

/** @eslint/js@9.12.0. */
export const ESLINT_RECOMMENDED_V9: ReadonlySet<string> = new Set([
  "constructor-super",
  "for-direction",
  "getter-return",
  "no-async-promise-executor",
  "no-case-declarations",
  "no-class-assign",
  "no-compare-neg-zero",
  "no-cond-assign",
  "no-const-assign",
  "no-constant-binary-expression",
  "no-constant-condition",
  "no-control-regex",
  "no-debugger",
  "no-delete-var",
  "no-dupe-args",
  "no-dupe-class-members",
  "no-dupe-else-if",
  "no-dupe-keys",
  "no-duplicate-case",
  "no-empty",
  "no-empty-character-class",
  "no-empty-pattern",
  "no-empty-static-block",
  "no-new-native-nonconstructor",
]);

/** The recommended set of the ESLint major a config is read for. */
export function eslintRecommended(major: 8 | 9): ReadonlySet<string> {
  return major === 8 ? ESLINT_RECOMMENDED_V8 : ESLINT_RECOMMENDED_V9;
}
