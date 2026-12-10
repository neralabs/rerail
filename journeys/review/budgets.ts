/**
 * The performance budgets the reviewed journeys' steps share (`steps/`). Design and product own the values. The starting
 * values are placeholders, not fitted to any run:
 *
 * - a question or command that answers at once: 1 s optimal, 10 s acceptable (the standard response-time limits: the
 *   person's flow is kept, their attention is lost);
 * - a download or install that says each step as it starts: 30 s, 120 s;
 * - a hook's answer to a coding agent's call, which the agent waits on: 200 ms, 1 s;
 * - a dashboard view after a click: 1 s, 3 s;
 * - a real coding agent's task, from the person's request to the session's end: 2 min, 10 min;
 * - interactions: what the flow needs today, acceptable equal to optimal, so a new question or click shows as over.
 */
import type { Budget, Threshold } from "./types.js";

export const AT_ONCE: Threshold = { optimal: 1_000, acceptable: 10_000 };
export const LONG_RUNNING: Threshold = { optimal: 30_000, acceptable: 120_000 };
export const HOOK_ANSWER: Threshold = { optimal: 200, acceptable: 1_000 };
export const DASHBOARD_VIEW: Threshold = { optimal: 1_000, acceptable: 3_000 };
export const AGENT_TASK: Threshold = { optimal: 120_000, acceptable: 600_000 };

/** A count the flow needs exactly: acceptable equal to optimal. */
export const exactly = (count: number): Threshold => ({ optimal: count, acceptable: count });

/** A command or answer the person types, answered at once. */
export const typed: Budget = { responseMs: AT_ONCE, interactions: exactly(1) };
/** A command that downloads or installs, saying each step as it starts. */
export const installing: Budget = { responseMs: LONG_RUNNING, interactions: exactly(1) };
/** A coding agent's tool call, answered by Rerail's hooks. */
export const agentCall: Budget = { responseMs: HOOK_ANSWER, interactions: exactly(1) };
/** A coding agent's session start, which the person does not type: no interaction, answered by Rerail's hooks. */
export const sessionStart: Budget = { responseMs: HOOK_ANSWER, interactions: exactly(0) };
/** A click on the dashboard. */
export const click: Budget = { responseMs: DASHBOARD_VIEW, interactions: exactly(1) };
