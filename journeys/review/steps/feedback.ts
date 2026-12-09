/** The feedback journey's steps (`journeys/flows/feedback.journey.ts`). */
import { agentCall, click, typed } from "../budgets.js";
import type { JourneySpec } from "../types.js";

export const feedback: JourneySpec = {
  id: "feedback",
  title: "The coding agent declines a steer, with a reason",
  who: "A developer whose agent has a good reason not to follow a steer.",
  goal: "See the agent's reason kept, and find it again on the dashboard.",
  mistake: "The agent writes a call a rule forbids, for a reason the rule does not know.",
  steps: [
    {
      id: "steered",
      title: "Agent is steered",
      where: "Coding agent",
      did: "The agent wrote a call a rule forbids.",
      expected: "A steer naming the rule, in the answer to the edit's own result.",
      budget: { ...agentCall, steer: true },
    },
    {
      id: "decline",
      title: "Agent declines with rerail feedback",
      where: "Coding agent",
      did: "The agent ran rerail feedback with the rule's id and its reason, as the steer says to.",
      expected: "The note kept.",
      budget: typed,
    },
    {
      id: "list",
      title: "rerail feedback list shows the reason",
      where: "Terminal",
      did: "Ran rerail feedback list for the rule.",
      expected: "The rule and the reason.",
      budget: typed,
    },
    {
      id: "session-history",
      title: "The session's history shows it",
      where: "Dashboard",
      did: "Opened the session on the dashboard.",
      expected: "The steer marked declined, with the reason.",
      budget: click,
    },
    {
      id: "history-by-rule",
      title: "History by rule shows it",
      where: "Dashboard",
      did: "Opened History for the rule.",
      expected: "The declined steer and its reason.",
      budget: click,
    },
  ],
};
