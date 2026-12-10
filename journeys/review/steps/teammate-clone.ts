/** The teammate-clone journey's steps (`journeys/flows/teammate-clone.journey.ts`). */
import { agentCall, installing, sessionStart, typed } from "../budgets.js";
import type { JourneySpec } from "../types.js";

export const teammateClone: JourneySpec = {
  id: "teammate-clone",
  title: "A teammate's clone runs the rule the team committed",
  who: "A developer who clones a repository where a teammate committed a Rerail rule.",
  goal: "Set Rerail up in the clone and have the team's rule steer their coding agent, not the team's older code.",
  mistake: "The agent writes a call the committed rule forbids.",
  steps: [
    {
      id: "install",
      title: "Run npx @neralabs/rerail setup in the clone",
      where: "Terminal",
      input: { kind: "command", text: "npx @neralabs/rerail@<candidate> setup" },
      did: "Ran npx @neralabs/rerail setup in a new clone of the team's repository.",
      expected: "It downloads and installs, saying each step as it starts, then asks its first question.",
      budget: installing,
    },
    {
      id: "sessions",
      title: "Allow sessions",
      where: "Terminal",
      input: { kind: "answer", text: "Yes, that’s OK" },
      did: "Answered allow to reading the coding agent's sessions.",
      expected: "The next question at once.",
      budget: typed,
    },
    {
      id: "use-config",
      title: "Use the repository's own configuration",
      where: "Terminal",
      input: { kind: "answer", text: "Yes, use this configuration" },
      did: "Answered use to the question whether to use the repository's .rerail configuration.",
      expected: "Rerail on with the team's rule, with what to do next.",
      budget: typed,
    },
    {
      id: "session-start",
      title: "First session starts",
      where: "Coding agent",
      input: { kind: "call", text: "Claude Code SessionStart in the clone" },
      did: "Opened a Claude Code session in the clone.",
      expected: "The session starts without waiting, and Rerail says it is on.",
      budget: sessionStart,
    },
    {
      id: "plain-edit",
      title: "An edit beside the team's older code is not steered",
      where: "Coding agent",
      input: { kind: "call", text: "Claude Code Write src/plain.ts: export const plain = 1;" },
      did: "The agent wrote a file that breaks no rule, in a checkout where a committed file already breaks one.",
      expected: "No steer.",
      budget: agentCall,
    },
    {
      id: "steered",
      title: "Agent is steered by the team's rule",
      where: "Coding agent",
      input: { kind: "call", text: "Claude Code Write src/own.ts: teammateCall();" },
      did: "The agent wrote a call the committed rule forbids.",
      expected: "A steer naming the rule, in the answer to the edit's own result.",
      budget: { ...agentCall, steer: true },
    },
  ],
};
