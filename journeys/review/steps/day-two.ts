/** The day-two journey's steps (`journeys/flows/day-two.journey.ts`). */
import { agentCall, sessionStart } from "../budgets.js";
import type { JourneySpec } from "../types.js";

export const dayTwo: JourneySpec = {
  id: "day-two",
  title: "The next day, after the daemon stopped",
  who: "A developer who set Rerail up in a Python repository on an earlier day, and whose computer restarted since.",
  goal: "Start a new session and have it checked, with no command to start Rerail first.",
  mistake: "The agent writes a file that breaks a rule the developer created, before and after the daemon is killed.",
  steps: [
    {
      id: "session-start",
      title: "Session starts the stopped daemon",
      where: "Coding agent",
      input: { kind: "call", text: "Claude Code SessionStart in <repo>, the daemon stopped" },
      did: "Opened a Claude Code session in the repository, the daemon stopped since the day before.",
      expected: "The session starts without waiting, the daemon starts, and Rerail says it is on.",
      budget: sessionStart,
    },
    {
      id: "edit",
      title: "Agent's edit is steered",
      where: "Coding agent",
      input: { kind: "call", text: "Claude Code Write src/morning.ts: dayTwoCall();" },
      did: "The agent wrote a file that breaks the rule.",
      expected: "A steer naming the rule, in the answer to the edit's own result.",
      budget: { ...agentCall, steer: true },
    },
    {
      id: "after-kill",
      title: "Next call after the daemon is killed",
      where: "Coding agent",
      input: { kind: "call", text: "Claude Code Bash: git status --short" },
      did: "The agent made its next call, after the daemon was killed mid-session.",
      expected: "The call goes ahead without waiting, and a new daemon starts in the background.",
      budget: agentCall,
    },
    {
      id: "steered-again",
      title: "Next edit is steered again",
      where: "Coding agent",
      input: { kind: "call", text: "Claude Code Write src/afterKill.ts: dayTwoCall();" },
      did: "The agent wrote another file that breaks the rule.",
      expected: "A steer naming the rule, from the new daemon, in the answer to the edit's own result.",
      budget: { ...agentCall, steer: true },
    },
  ],
};
