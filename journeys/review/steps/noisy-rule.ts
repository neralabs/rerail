/** The noisy-rule journey's steps (`journeys/flows/noisy-rule.journey.ts`). */
import { agentCall, click } from "../budgets.js";
import type { JourneySpec } from "../types.js";

export const noisyRule: JourneySpec = {
  id: "noisy-rule",
  title: "Turning a noisy rule off and on from the dashboard",
  who: "A developer whose agent is steered by a rule more than they want.",
  goal: "Turn the rule off for now, and back on later, without leaving the dashboard.",
  mistake: "The agent writes a file that breaks the noisy rule and a steady one.",
  steps: [
    {
      id: "steered",
      title: "Agent is steered by the noisy rule",
      where: "Coding agent",
      input: { kind: "call", text: "Claude Code Write src/noisyCall.ts: noisyCall();" },
      did: "The agent wrote a file that breaks the noisy rule.",
      expected: "A steer naming the rule, in the answer to the edit's own result.",
      budget: { ...agentCall, steer: true },
    },
    {
      id: "open-sheet",
      title: "Open the rule's sheet",
      where: "Dashboard",
      input: { kind: "click", text: "Opens the rule's sheet" },
      did: "Opened the rule on the dashboard.",
      expected: "The rule's sheet, with its switch on.",
      budget: click,
    },
    {
      id: "turn-off",
      title: "Turn it off",
      where: "Dashboard",
      input: { kind: "click", text: "Clicks the rule's switch, turning it off" },
      did: "Clicked the rule's switch.",
      expected: "The switch off, and a note saying so.",
      budget: click,
    },
    {
      id: "quiet",
      title: "Next write is not steered by it",
      where: "Coding agent",
      input: { kind: "call", text: "Claude Code Write src/noisy1.ts: noisyCall(); steadyCall();" },
      did: "The agent wrote another file that breaks both rules.",
      expected: "A steer for the steady rule only.",
      budget: agentCall,
    },
    {
      id: "turn-on",
      title: "Turn it back on",
      where: "Dashboard",
      input: { kind: "click", text: "Clicks the rule's switch, turning it on" },
      did: "Clicked the switch again.",
      expected: "The switch on, from the agent's next turn.",
      budget: click,
    },
    {
      id: "steers-again",
      title: "Next write steers again",
      where: "Coding agent",
      input: { kind: "call", text: "Claude Code Write src/noisy2.ts: noisyCall(); steadyCall();" },
      did: "The agent wrote a third file that breaks both rules.",
      expected: "A steer naming both rules, in the answer to the edit's own result.",
      budget: { ...agentCall, steer: true },
    },
  ],
};
