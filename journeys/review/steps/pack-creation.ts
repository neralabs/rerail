/** The pack-creation journey's steps (`journeys/flows/pack-creation.journey.ts`). */
import { agentCall, click, typed } from "../budgets.js";
import type { JourneySpec } from "../types.js";

export const packCreation: JourneySpec = {
  id: "pack-creation",
  title: "A person makes a rule pack in the repository and adds it",
  who: "A developer whose team keeps its own rules as a pack in the repository.",
  goal: "Add the pack and see its rules steer the coding agent at once.",
  mistake: "The agent writes a call one of the pack's rules forbids.",
  steps: [
    {
      id: "add",
      title: "rerail packs add the pack's folder",
      where: "Terminal",
      input: { kind: "command", text: "rerail packs add ./packs/journey-lint" },
      did: "Ran rerail packs add with the pack's folder, from the repository's root.",
      expected: "The pack installed, added to the repository, and its rules on.",
      budget: typed,
    },
    {
      id: "list",
      title: "The pack is listed",
      where: "Terminal",
      input: { kind: "command", text: "rerail packs list" },
      did: "Ran rerail packs list.",
      expected: "The pack, by its package name and version.",
      budget: typed,
    },
    {
      id: "broken",
      title: "Agent breaks a rule of the pack",
      where: "Coding agent",
      input: { kind: "call", text: "Claude Code Write src/legacy-fetch.ts: legacyFetch();" },
      did: "The agent wrote the example a rule of the pack catches.",
      expected: "A steer naming the rule, in the answer to the edit's own result.",
      budget: { ...agentCall, steer: true },
    },
    {
      id: "fixed",
      title: "Agent's fix passes",
      where: "Coding agent",
      input: { kind: "call", text: "Claude Code Write src/legacy-fetch.ts: current();" },
      did: "The agent wrote the rule's passing example.",
      expected: "No steer.",
      budget: agentCall,
    },
    {
      id: "packs-page",
      title: "The pack on Rule packs",
      where: "Dashboard",
      input: { kind: "click", text: "Opens Rule packs" },
      did: "Opened the dashboard's Rule packs page.",
      expected: "The pack added, at its version, with its rules.",
      budget: click,
    },
  ],
};
