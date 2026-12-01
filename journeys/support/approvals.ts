/**
 * Whether the installed candidate predates the removal of the approval guard. Nothing asks for an approval once the
 * guard is gone, so journeys assert that on every candidate from the first release without it, and fail if a release
 * brings the guard back. They never probe for the guard to decide: a probe would skip the check that catches its return.
 * An earlier candidate cannot meet those assertions, so they are skipped for it, with {@link APPROVAL_GUARD_SKIP_REASON}.
 */
import { lt } from "semver";
import type { Sandbox } from "./sandbox.js";

// TODO(PR 1298): set to the first core release that includes PR 1298 (the approval guard's removal) once it merges and ships.
export const FIRST_CORE_WITHOUT_APPROVAL_GUARD = "0.2.3";

export const APPROVAL_GUARD_SKIP_REASON = "the candidate predates the approval guard's removal";

/** Whether core `version` is older than the first release without the approval guard; a prerelease of that release is older. */
export function predatesApprovalRemoval(version: string): boolean {
  return lt(version, FIRST_CORE_WITHOUT_APPROVAL_GUARD);
}

/** Whether the candidate installed in the sandbox (`rerail version` prints `rerail <version>`) predates the guard's removal. */
export async function candidatePredatesApprovalRemoval(sandbox: Pick<Sandbox, "rerail">): Promise<boolean> {
  const printed = await sandbox.rerail(["version"]);
  const version = /^rerail (\S+)/u.exec(printed.stdout.trim())?.[1];
  if (printed.status !== 0 || version === undefined) throw new Error(`rerail version printed ${JSON.stringify(printed.stdout.trim())} (exit ${printed.status})\n${printed.stderr}`);
  return predatesApprovalRemoval(version);
}
