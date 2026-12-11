/**
 * Ruff's flake8-todos and flake8-fixme rules, as the catalog lists them.
 */

// FIX001-FIX004 report the markers themselves (FIXME, TODO, XXX, HACK) wherever they appear.
export const FIXME_RULES = ["FIX001", "FIX002", "FIX003", "FIX004"] as const;

// The TD rules check a marker's shape: TODO, then an author, a link and a colon.
export const TODO_RULES = ["TD001", "TD002", "TD003", "TD004", "TD005", "TD006", "TD007"] as const;

export function isTodoRule(code: string): boolean {
  return (TODO_RULES as readonly string[]).includes(code) || (FIXME_RULES as readonly string[]).includes(code);
}
