/** The rule-creation journey's steps (`journeys/flows/rule-creation.journey.ts`). */
import { agentCall, click, typed } from "../budgets.js";
import type { JourneySpec } from "../types.js";

export const ruleCreation: JourneySpec = {
  id: "rule-creation",
  title: "A person creates a rule and the coding agent is steered by it",
  who: "A developer who wants Rerail to enforce a convention of their own.",
  goal: "Write a rule, add it, and see it steer the agent at once.",
  mistake: "The agent writes a call the new rule forbids.",
  steps: [
    {
      id: "test",
      title: "rerail rules test the draft",
      where: "Terminal",
      input: { kind: "command", text: "rerail rules test journey-create-rerail-person.rerail" },
      did: "Ran rerail rules test on the rule's draft.",
      expected: "What the rule would catch, at once.",
      budget: typed,
    },
    {
      id: "add",
      title: "rerail rules add",
      where: "Terminal",
      input: { kind: "command", text: "rerail rules add journey-create-rerail-person.rerail" },
      did: "Ran rerail rules add on the draft.",
      expected: "The rule added and on.",
      budget: typed,
    },
    {
      id: "show",
      title: "The rule is listed",
      where: "Terminal",
      input: { kind: "command", text: "rerail rules show local:journey-create-rerail-person" },
      did: "Ran rerail rules show with the rule's id.",
      expected: "The rule, as added.",
      budget: typed,
    },
    {
      id: "broken",
      title: "Agent breaks the rule",
      where: "Coding agent",
      input: { kind: "call", text: "Claude Code Write src/legacyRerailPerson.ts: legacyRerailPerson();" },
      did: "The agent wrote a call the rule forbids.",
      expected: "A steer naming the rule, in the answer to the edit's own result.",
      budget: { ...agentCall, steer: true },
    },
    {
      id: "fixed",
      title: "Agent's fix passes",
      where: "Coding agent",
      input: { kind: "call", text: "Claude Code Write src/legacyRerailPerson.ts: current();" },
      did: "The agent replaced the call.",
      expected: "No steer.",
      budget: agentCall,
    },
    {
      id: "created-page",
      title: "The rule on Created by you",
      where: "Dashboard",
      input: { kind: "click", text: "Opens Created by you" },
      did: "Opened the dashboard's Created by you page.",
      expected: "The rule listed.",
      budget: click,
    },
  ],
};
