/**
 * Whether the installed candidate still has the approval guard (removed after 0.2.2). A candidate that predates
 * the removal lists `rerail rules approve` in its usage text (any unknown `rules` action prints it); one after it has nothing to approve. Journeys never assert
 * the guard: they only skip approval-free assertions that a candidate with it cannot meet.
 */
import type { Sandbox } from "./sandbox.js";

export const APPROVAL_GUARD_SKIP_REASON = "the candidate still has the approval guard (its removal is not released)";

export async function candidateHasApprovalGuard(sandbox: Pick<Sandbox, "rerail">): Promise<boolean> {
  const usage = await sandbox.rerail(["rules", "--help"]);
  return /^\s*rerail rules approve\b/mu.test(`${usage.stdout}\n${usage.stderr}`);
}
