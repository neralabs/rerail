/** The marker shapes the catalog's comment rules know. */
// Each linter differs in the colon it wants. TODO lines need an author for ruff's TD002, not for ESLint.
export const MARKER_SHAPES = ["TODO(author): text", "FIXME: text", "XXX text"] as const;

export function needsAuthor(linter: string): boolean {
  return linter === "ruff";
}
