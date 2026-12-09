/** The worktree journey's steps (`journeys/flows/worktree.journey.ts`). */
import { agentCall, sessionStart, typed } from "../budgets.js";
import type { JourneySpec } from "../types.js";

export const worktree: JourneySpec = {
  id: "worktree",
  title: "A session in a Claude Code worktree",
  who: "A developer whose Claude Code sessions work in worktrees Claude Code adds under .claude/worktrees/.",
  goal: "Have a session in a worktree checked by the repository's rules, as in the main checkout.",
  mistake: "The agent writes a file in the worktree that breaks a rule the developer created.",
  steps: [
    {
      id: "session-start",
      title: "Session starts in the worktree",
      where: "Coding agent",
      did: "Opened a Claude Code session in a worktree under .claude/worktrees/.",
      expected: "The session starts without waiting, and Rerail says it is on.",
      budget: sessionStart,
    },
    {
      id: "edit",
      title: "Agent's edit in the worktree is steered",
      where: "Coding agent",
      did: "The agent wrote a file in the worktree that breaks the rule.",
      expected: "A steer naming the rule, in the answer to the edit's own result.",
      budget: { ...agentCall, steer: true },
    },
    {
      id: "session-summary",
      title: "rerail session shows the session",
      where: "Terminal",
      did: "Ran rerail session claude-code with the session's id, in the worktree.",
      expected: "Rerail on in the repository, and the session steered once.",
      budget: typed,
    },
    {
      id: "from-main",
      title: "An edit in the worktree from the main checkout is steered",
      where: "Coding agent",
      did: "The agent of a session started in the main checkout wrote a file in the worktree that breaks the rule.",
      expected: "A steer naming the rule, in the answer to the edit's own result.",
      budget: { ...agentCall, steer: true },
    },
  ],
};
