/**
 * A checkout whose folder was removed while its `.rerail` work waited for the pool's turn or ran (decision 0780): a
 * coding agent's worktree, removed once the agent's work in it was done (Claude Code removes a finished subagent's).
 * A run there reads nothing, so that work starts no child and fails none of its rules: its audit ends `interrupted`,
 * as work left unfinished does, with one failure that says the checkout was removed.
 */
import { statSync } from "node:fs";
import type { AuditResult } from "../audit/audit.js";

/**
 * Whether the checkout at `root` was removed: nothing is at its path, or no folder. A folder this process may not read
 * is still there: a run's failure there says why.
 */
export function checkoutRemoved(root: string): boolean {
  try {
    return statSync(root, { throwIfNoEntry: false })?.isDirectory() !== true;
  } catch {
    return false;
  }
}

/** The result of an audit whose checkout at `root` was removed before its `.rerail` rules could check it. */
export function removedCheckoutResult(root: string): AuditResult {
  const message = `The checkout ${root} was removed before its .rerail rules could check it: nothing was checked.`;
  return { status: "interrupted", violations: [], failures: [{ clauseId: "source", code: "source-incomplete", message, stage: "read" }] };
}
