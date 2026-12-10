import { vi } from "vitest";
import type { DaemonClient } from "./daemon-client.js";

/**
 * Waits for every audit of the session to finish. A hook returns after a short wait whether or not the audit is done (a
 * Python rule set takes a second or more), and the violations an audit finds are written when it ends. One edit can
 * start more than one audit, and the one that started last can end first: the session's latest audit alone
 * (`/api/sessions/:id`) may be done while an earlier one still runs (#1534).
 */
export async function auditSettled(api: DaemonClient, sessionId: string): Promise<void> {
  const deadline = Date.now() + 60_000;
  while (Date.now() < deadline) {
    const { total } = await api.get<{ total: number }>("/api/audits", { sessionId, status: "running", limit: "1" });
    if (total === 0) return;
    await new Promise((resolve) => setTimeout(resolve, 100));
  }
  throw new Error(`an audit of session ${sessionId} was still running after 60 s`);
}

/** A finding as `GET /api/violations` lists it: whose it is, and whether it was logged rather than steered. */
export interface RecordedFinding {
  id: string;
  ruleId: string;
  path: string | null;
  sessionId: string | null;
  auditId: string;
  logged: boolean;
}

/** How long a write in another worktree may take to be recorded: #1030 saw 3.5 s. */
const RECORDED_WITHIN_MS = 30_000;

/**
 * Waits for findings of rule `ruleId` in a file whose path ends with `file`, recorded since `since` (epoch ms) for any
 * session or for the repository, and answers them. A write in another worktree of the repository is found by the walk
 * of the repository's worktrees, which runs after the hook of the call that wrote it has answered; the session is
 * steered at a later call.
 */
export async function awaitFindings(api: DaemonClient, query: { ruleId: string; since: number }, file: string): Promise<RecordedFinding[]> {
  let found: RecordedFinding[] = [];
  await vi.waitFor(async () => {
    const { violations } = await api.get<{ violations: RecordedFinding[] }>("/api/violations", { ruleId: query.ruleId, since: String(query.since), limit: "200" });
    found = violations.filter((each) => each.path?.endsWith(file) === true);
    if (found.length === 0) throw new Error(`no finding of ${query.ruleId} in ${file} was recorded within ${RECORDED_WITHIN_MS / 1000} s`);
  }, { timeout: RECORDED_WITHIN_MS, interval: 500 });
  return found;
}
