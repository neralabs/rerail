import { randomUUID } from "node:crypto";
import { rmSync } from "node:fs";
import { join } from "node:path";
import { vi } from "vitest";
import { describeDeadlineMs } from "../../src/engine/index.js";
import { daemonClient, type DaemonClient } from "./daemon-client.js";
import type { Sandbox } from "./sandbox.js";
import { scriptedSession, steerFor, type Host, type ScriptedSession, type Steer, type TurnResult } from "./scripted-agent.js";

/**
 * How long a session's audits may run before a journey gives up on them. An edit's check runs its checkout's rules,
 * and after the rules change, or in a checkout whose rules have not run yet, it waits for their read and their first
 * run cold: the Python pack's read passes a minute on a CI runner, the TypeScript packs' first run of a checkout tens of
 * seconds (`OPEN_WAIT_MS` in `src/engine/rr/rr-checkout-runs.ts`). The product allows that read `describeDeadlineMs` (5
 * minutes, decision 0771 §8); the journey's limit is that and a margin, 3 minutes on Windows, whose runners read two
 * to three times slower than Linux, 1 elsewhere, as `COLD_PACK_READ_MS` in `test/support/installed-packs.ts`. So an
 * audit that runs out ends with the product's own failure, not the journey's wait.
 */
export const AUDIT_SETTLES_WITHIN_MS = describeDeadlineMs() + (process.platform === "win32" ? 180_000 : 60_000);

/**
 * Waits for every audit of the session to finish. A hook returns after a short wait whether or not the audit is done (a
 * Python rule set takes a second or more), and the violations an audit finds are written when it ends. One edit can
 * start more than one audit, and the one that started last can end first: the session's latest audit alone
 * (`/api/sessions/:id`) may be done while an earlier one still runs (#1534).
 */
export async function auditSettled(api: DaemonClient, sessionId: string): Promise<void> {
  const deadline = Date.now() + AUDIT_SETTLES_WITHIN_MS;
  while (Date.now() < deadline) {
    const { total } = await api.get<{ total: number }>("/api/audits", { sessionId, status: "running", limit: "1" });
    if (total === 0) return;
    await new Promise((resolve) => setTimeout(resolve, 100));
  }
  throw new Error(`an audit of session ${sessionId} was still running after ${AUDIT_SETTLES_WITHIN_MS / 1000} s`);
}

/**
 * The steer for the session's write of `file`, whose turn was `turn`: the turn's own, or, where the write's check
 * outlasted the turn's hooks (its rules read or first run cold, see {@link AUDIT_SETTLES_WITHIN_MS}), the late steer the
 * session's next call carries once the session's audits have ended (`docs/in-session-surfaces.md`, "Leads by trigger").
 * `next` is that call's turn, undefined when the write's own turn steered.
 */
export async function steerOfWrite(api: DaemonClient, session: ScriptedSession, sessionId: string, file: string, turn: TurnResult): Promise<{ steer: Steer | undefined; next: TurnResult | undefined }> {
  if (steerFor(file, turn) !== undefined) return { steer: steerFor(file, turn), next: undefined };
  await auditSettled(api, sessionId);
  const next = await session.shell("git status --short");
  return { steer: steerFor(file, turn, next), next };
}

/**
 * Makes calls in the session until one is answered with its code rules running: none of the call's boundaries answered
 * before they were (`gaps.codeRulesPendingBoundaries` of `/api/sessions/:id`). A release before
 * `FIRST_CORE_STEERING_A_NEW_SESSIONS_FIRST_EDIT` does not wait for a new session's rules at its first edit, which it
 * then checks only at a later call once they run (#623), as late as their opening takes; from then on an edit is checked
 * at its own call.
 */
export async function untilRulesRun(api: DaemonClient, session: ScriptedSession, sessionId: string): Promise<void> {
  const pending = async (): Promise<number> => (await api.get<{ gaps: { codeRulesPendingBoundaries: number } }>(`/api/sessions/${sessionId}`)).gaps.codeRulesPendingBoundaries;
  const deadline = Date.now() + AUDIT_SETTLES_WITHIN_MS;
  let before = await pending();
  for (;;) {
    await session.shell("git status --short");
    const after = await pending();
    if (after === before) return;
    if (Date.now() >= deadline) throw new Error(`session ${sessionId}'s code rules were not running ${AUDIT_SETTLES_WITHIN_MS / 1000} s after its start`);
    before = after;
  }
}

/** The file {@link warmCheckoutRules} writes: plain TypeScript in `src/`, which the checkout's rules take and find nothing in. */
const WARM_FILE = join("src", "rerail-warm.ts");

/**
 * Runs the checkout's rules as they are now once, and waits for that run: a scripted session of `host` writes a file
 * they find nothing in, its check waits behind the checkout's first run of the rules (cold after they changed, tens of
 * seconds on a CI runner), and the session ends once the check has. The file is removed. A real coding agent in print
 * mode ends its session seconds after its edit, and the session's end stops the checks still running (`closeSession` in
 * `src/runtime/runtime.ts`), so a journey whose real session must be steered starts it in a checkout whose rules have
 * run, as a person's are once Rerail has checked an edit there since the rules last changed. Their run is kept in the
 * content store, so the real session's first edit is checked warm.
 */
export async function warmCheckoutRules(sandbox: Sandbox, host: Host): Promise<void> {
  const sessionId = `warm-${randomUUID()}`;
  const session = scriptedSession(sandbox, host, sessionId);
  await session.start();
  try {
    await session.write(WARM_FILE, "export const warm = 1;\n");
    await auditSettled(daemonClient(sandbox), sessionId);
  } finally {
    await session.stop();
    rmSync(join(sandbox.repo, WARM_FILE), { force: true });
  }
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
