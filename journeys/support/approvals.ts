/**
 * Whether the installed candidate predates the removal of the approval guard. Nothing asks for an approval once the
 * guard is gone, so journeys assert that on every candidate from the first release without it, and fail if a release
 * brings the guard back. They never probe for the guard to decide: a probe would skip the check that catches its return.
 * An earlier candidate cannot meet those assertions, so they are skipped for it, with {@link APPROVAL_GUARD_SKIP_REASON}.
 */
import { existsSync, readFileSync, realpathSync } from "node:fs";
import { expect } from "vitest";
import { candidateCoreVersion, FIRST_CORE_WITHOUT_APPROVAL_GUARD, predatesRelease } from "./candidate-features.js";
import { daemonClient } from "./daemon-client.js";
import { openDashboard } from "./dashboard.js";
import type { Sandbox } from "./sandbox.js";
import { lastSteerPath } from "./scripted-agent.js";

export const APPROVAL_GUARD_SKIP_REASON = "the candidate predates the approval guard's removal";

/** What a skipped part of a test needs of its context: vitest's `annotate`. */
export interface TestNotes {
  annotate(message: string, type?: string): Promise<unknown>;
}

/**
 * Notes on the running test that `what`, a part of it, was skipped for `reason`, where the rest of the test ran and
 * counts. A test skipped whole calls `context.skip(reason)` instead; neither is a `console.warn` beside a pass.
 */
export async function skippedPart(context: TestNotes, what: string, reason: string): Promise<void> {
  await context.annotate(`${what}: skipped: ${reason}`, "skipped");
}

/** Whether core `version` is older than the first release without the approval guard; a prerelease of that release is not. */
export function predatesApprovalRemoval(version: string): boolean {
  return predatesRelease(version, FIRST_CORE_WITHOUT_APPROVAL_GUARD);
}

/** Whether the candidate installed in the sandbox (`rerail version` prints `rerail <version>`) predates the guard's removal. */
export async function candidatePredatesApprovalRemoval(sandbox: Pick<Sandbox, "rerail">): Promise<boolean> {
  return predatesApprovalRemoval(await candidateCoreVersion(sandbox));
}

/** Where each surface may ask for an approval, and whether it does: the API, the CLI's session summary, the last steer, the dashboard. */
export interface ApprovalAsked {
  api: boolean;
  cli: boolean;
  steer: boolean;
  dashboard: boolean;
}

/**
 * Words of the approval guard's text: a rule or pack that waits for approval, the `rules approve` command, and what
 * approving does. A rule's own message that merely mentions an approval flow is not one of them.
 */
const APPROVAL_TEXT = /\bawaiting approval\b|\bwaits? for (your )?approval\b|\bto approve\b|\brerail rules approve\b|\bapprove (it|them|the rule)\b|\buntil you approve\b/iu;

/** Whether `text` is the approval guard speaking. */
export function asksForApproval(text: string): boolean {
  return APPROVAL_TEXT.test(text);
}

interface RuleListed {
  approval?: { approved: boolean };
}

/**
 * Whether the daemon lists a rule or a pack with an approval not given, in the one repository the sandbox started. A
 * daemon that lists none throws: it would answer "nothing waits" having read no repository's rules.
 */
async function listedAsWaiting(sandbox: Sandbox): Promise<boolean> {
  const api = daemonClient(sandbox);
  const checkout = realpathSync(sandbox.repo);
  const { repositories } = await api.get<{ repositories: Array<{ repositoryKey: string }> }>("/api/repositories");
  if (repositories.length !== 1) throw new Error(`the daemon lists ${repositories.length} repositories, not the one the sandbox started, so whether a rule waits for approval cannot be read`);
  const lists: RuleListed[][] = [(await api.get<{ rules: RuleListed[] }>("/api/repository/rules", { repository: repositories[0]!.repositoryKey, checkout })).rules];
  lists.push((await api.get<{ packs: RuleListed[] }>("/api/rule-packs", { checkout })).packs);
  return lists.some((list) => list.some((entry) => entry.approval !== undefined && !entry.approval.approved));
}

/**
 * Whether the session's HUD counts rules awaiting approval, as the status line reads it. A session the daemon does not
 * present throws: a HUD that was never read must not read as one counting none.
 */
async function hudCountsWaiting(sandbox: Sandbox, sessionId: string): Promise<boolean> {
  const presented = await daemonClient(sandbox).get<{ context?: { session: { hud: { awaitingApproval?: number | null } } | null } }>("/api/presentation", {
    repository: realpathSync(sandbox.repo),
    host: "claude-code",
    sessionId,
    onDemand: "true",
  });
  const session = presented.context?.session;
  if (session === undefined || session === null) throw new Error(`the daemon presents no Claude Code session ${sessionId}, so its HUD cannot be read`);
  return (session.hud.awaitingApproval ?? 0) > 0;
}

/** Whether the Overview shows an approval banner or box, or any page of it an Approve button. */
async function dashboardAsks(sandbox: Sandbox): Promise<boolean> {
  const dashboard = await openDashboard(sandbox);
  try {
    const { page } = dashboard;
    // The page draws the approval banners and the body below its tiles (the lists, or the block that says what to do next)
    // in one pass, once it has read the repository's rules. Before that the body is hidden, and a banner may follow.
    try {
      await page.locator("#content .ov .ovlists:not([hidden]), #content .ov .ovempty:not([hidden])").first().waitFor({ timeout: 30_000 });
    } catch (error) {
      throw new Error("the dashboard's Overview never drew its body, so what it says about approvals cannot be read", { cause: error });
    }
    const banner = page.locator("#content .ov .welcome.warn, #content .ov .welcome.yours").filter({ hasText: /approv/iu });
    return (await banner.count()) + (await page.locator('#content [data-act="approve"]').count()) > 0;
  } finally {
    await dashboard.close();
  }
}

/** The text of `rerail session claude-code <session>`. */
async function sessionSummary(sandbox: Sandbox, sessionId: string): Promise<string> {
  const summary = await sandbox.rerail(["session", "claude-code", sessionId]);
  if (summary.status !== 0) throw new Error(`rerail session claude-code ${sessionId} exited ${summary.status}\n${summary.stdout}\n${summary.stderr}`);
  return summary.stdout;
}

/** The text of the session's last steer, or none when it was never steered. */
function lastSteer(sandbox: Sandbox, sessionId: string): string {
  const kept = lastSteerPath(sandbox, sessionId);
  return existsSync(kept) ? readFileSync(kept, "utf8") : "";
}

/**
 * Whether anything asks for an approval, surface by surface, for the one repository the sandbox started and, when
 * `sessionId` names a Claude Code session of it, that session's summary and last steer:
 * - `api`: a rule or pack the daemon lists with an approval not given, or a count of rules awaiting approval above 0
 *   in the session's HUD;
 * - `cli`: the approval line of `rerail session claude-code <session>`;
 * - `steer`: the text of the session's last steer (`lastSteerPath`);
 * - `dashboard`: the Overview's approval banner or box, or an Approve button (`e2e/approval.spec.ts`'s selectors).
 */
export async function approvalAsked(sandbox: Sandbox, sessionId?: string): Promise<ApprovalAsked> {
  const waiting = await listedAsWaiting(sandbox);
  const hud = sessionId !== undefined && await hudCountsWaiting(sandbox, sessionId);
  const cli = sessionId !== undefined && asksForApproval(await sessionSummary(sandbox, sessionId));
  const steer = sessionId !== undefined && asksForApproval(lastSteer(sandbox, sessionId));
  return { api: waiting || hud, cli, steer, dashboard: await dashboardAsks(sandbox) };
}

/**
 * Asserts nothing asks for an approval: the API, the CLI, the last steer and the dashboard (`approvalAsked`). A
 * candidate that predates the guard's removal still asks, so it is skipped for it, noted on the test with the reason
 * ({@link skippedPart}), and the answer says which happened. The skip is decided by the candidate's version alone: a release that brings the guard back
 * fails here instead of skipping.
 */
export async function assertNothingAsksForApproval(sandbox: Sandbox, sessionId: string, context: TestNotes): Promise<"checked" | "skipped"> {
  if (await candidatePredatesApprovalRemoval(sandbox)) {
    await skippedPart(context, "nothing asks for approval", APPROVAL_GUARD_SKIP_REASON);
    return "skipped";
  }
  expect(await approvalAsked(sandbox, sessionId), `where an approval is asked for (session ${sessionId})`).toEqual({ api: false, cli: false, steer: false, dashboard: false });
  return "checked";
}
