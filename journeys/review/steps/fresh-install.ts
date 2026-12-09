/** The fresh-install journey's steps (`journeys/flows/fresh-install.journey.ts`). */
import { agentCall, click, installing, sessionStart, typed } from "../budgets.js";
import type { JourneySpec } from "../types.js";

export const freshInstall: JourneySpec = {
  id: "fresh-install",
  title: "Fresh install in a React and TypeScript repository, with Claude Code",
  who: "A developer trying Rerail for the first time, accepting set-up's defaults.",
  goal: "Turn Rerail on and see it steer the coding agent's first broken rule.",
  mistake: "The agent writes a file that breaks a rule of a pack set-up suggested.",
  steps: [
    {
      id: "install",
      title: "Run npx @neralabs/rerail setup",
      where: "Terminal",
      did: "Ran npx @neralabs/rerail setup in a new React and TypeScript repository.",
      expected: "It downloads and installs, saying each step as it starts, then asks its first question.",
      budget: installing,
    },
    {
      id: "sessions",
      title: "Allow sessions",
      where: "Terminal",
      did: "Answered allow to reading the coding agent's sessions.",
      expected: "The next question at once.",
      budget: typed,
    },
    {
      id: "scan",
      title: "Let it scan the repo",
      where: "Terminal",
      did: "Answered yes to scanning the repo for rule packs.",
      expected: "Suggested packs, each with why, about as fast as a linter starts.",
      budget: typed,
    },
    {
      id: "start-packs",
      title: "Start with the suggested packs",
      where: "Terminal",
      did: "Answered start.",
      expected: "The packs installed and Rerail on, with what to do next.",
      budget: installing,
    },
    {
      id: "session-start",
      title: "First session starts",
      where: "Coding agent",
      did: "Opened a Claude Code session in the repository.",
      expected: "The session starts without waiting, and Rerail says it is on.",
      budget: sessionStart,
    },
    {
      id: "first-edit",
      title: "Agent's first edit breaks a rule",
      where: "Coding agent",
      did: "The agent wrote a file that breaks one of the packs' rules.",
      expected: "A steer naming the rule, in the answer to the edit's own result.",
      budget: { ...agentCall, steer: true },
    },
    {
      id: "fix",
      title: "Agent's fix passes",
      where: "Coding agent",
      did: "The agent wrote the rule's passing example.",
      expected: "No steer.",
      budget: agentCall,
    },
    {
      id: "overview",
      title: "Open the dashboard Overview",
      where: "Dashboard",
      did: "Opened the dashboard link set-up printed.",
      expected: "The repository and each of its packs.",
      budget: click,
    },
  ],
};
