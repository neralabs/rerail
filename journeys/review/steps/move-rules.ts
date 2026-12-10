/** The move-rules journey's steps (`journeys/flows/move-rules.journey.ts`). */
import { agentCall, typed } from "../budgets.js";
import type { JourneySpec } from "../types.js";

export const moveRules: JourneySpec = {
  id: "move-rules",
  title: "Moving rules to another machine",
  who: "A developer setting up a second computer for a repository they already use Rerail in.",
  goal: "Bring the rules they created, and the repository's rule settings, to the other machine in one file.",
  mistake: "On the second machine, the agent writes calls two imported rules forbid: one that steers and one that only logs.",
  steps: [
    {
      id: "export",
      title: "rerail rules export on machine A",
      where: "Terminal",
      input: { kind: "command", text: "rerail rules export --output moved-rules.json" },
      did: "On machine A, ran rerail rules export to a file.",
      expected: "The rules created there and the repository's rule settings in the file, and how many rules it exported.",
      budget: typed,
    },
    {
      id: "import",
      title: "rerail rules import on machine B",
      where: "Terminal",
      input: { kind: "command", text: "rerail rules import moved-rules.json" },
      did: "On machine B, ran rerail rules import with the file.",
      expected: "The same rules, with the same modes and on or off, and how many rules it imported.",
      budget: typed,
    },
    {
      id: "logged",
      title: "Agent breaks the rule that only logs",
      where: "Coding agent",
      input: { kind: "call", text: "Claude Code Write src/movedLogging.ts: movedLogging();" },
      did: "On machine B, the agent wrote a call the imported Log only rule forbids.",
      expected: "No steer: the rule only logs.",
      budget: agentCall,
    },
    {
      id: "steered",
      title: "Agent breaks the rule that steers",
      where: "Coding agent",
      input: { kind: "call", text: "Claude Code Write src/movedSteering.ts: movedSteering();" },
      did: "On machine B, the agent wrote a call the imported steering rule forbids.",
      expected: "A steer naming the rule, in the answer to the edit's own result.",
      budget: { ...agentCall, steer: true },
    },
  ],
};
