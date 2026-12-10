/** The upgrade journey's steps (`journeys/flows/upgrade.journey.ts`). */
import { agentCall, installing, sessionStart } from "../budgets.js";
import type { JourneySpec } from "../types.js";

export const upgrade: JourneySpec = {
  id: "upgrade",
  title: "Updating from today's release with rerail update",
  who: "A developer on today's release of Rerail, with a rule of their own and history, when a new release comes out.",
  goal: "Update to the new release and keep their rule, history and steering as they were.",
  mistake: "After the update, the agent writes a call the person's rule forbids.",
  steps: [
    {
      id: "update",
      title: "Run rerail update",
      where: "Terminal",
      input: { kind: "command", text: "rerail update" },
      did: "Ran rerail update once the new release was out, with the old release's daemon still running.",
      expected: "It downloads and installs the new release and its packs, saying each step as it starts.",
      budget: installing,
    },
    {
      id: "session-start",
      title: "First session after the update starts",
      where: "Coding agent",
      input: { kind: "call", text: "Claude Code SessionStart in <repo>" },
      did: "Opened a Claude Code session in the repository.",
      expected: "The session starts without waiting, on the new release, its daemon replacing the old one, and Rerail says it is on.",
      budget: sessionStart,
    },
    {
      id: "steered",
      title: "Agent is steered by the person's rule",
      where: "Coding agent",
      input: { kind: "call", text: "Claude Code Write src/after.ts: console.log('debugging');" },
      did: "The agent wrote a call the person's rule forbids.",
      expected: "A steer naming the rule, in the answer to the edit's own result.",
      budget: { ...agentCall, steer: true },
    },
    {
      id: "fix",
      title: "Agent's fix passes",
      where: "Coding agent",
      input: { kind: "call", text: "Claude Code Write src/after.ts: logger.info('debugging');" },
      did: "The agent replaced the call.",
      expected: "No steer.",
      budget: agentCall,
    },
  ],
};
