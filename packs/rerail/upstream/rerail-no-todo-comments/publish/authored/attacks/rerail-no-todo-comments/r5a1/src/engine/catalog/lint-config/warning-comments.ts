/**
 * ESLint's no-warning-comments, as the catalog configures it.
 */

// TODO, FIXME and XXX are the rule's default terms; a config may replace them.
export const DEFAULT_TERMS = ["todo", "fixme", "xxx"] as const;

export function terms(configured?: string[]): string[] {
  return configured ?? [...DEFAULT_TERMS];
}
