/** The old-violations journey's steps (`journeys/flows/old-violations.journey.ts`). */
import { agentCall, sessionStart } from "../budgets.js";
import type { JourneySpec } from "../types.js";

export const oldViolations: JourneySpec = {
  id: "old-violations",
  title: "Code that already breaks a rule, in Claude Code",
  who: "A developer whose repository holds code, written before a rule they created, that breaks it.",
  goal: "Be steered only for what the coding agent changes, never for the code already there.",
  mistake: "The agent changes one line of a file that already breaks the rule, and the new line breaks it too.",
  steps: [
    {
      id: "session-start",
      title: "Session starts",
      where: "Coding agent",
      input: { kind: "call", text: "Claude Code SessionStart in <repo>" },
      did: "Opened a Claude Code session in the checkout, whose committed files break the rule.",
      expected: "The session starts without waiting, and no steer for the committed files.",
      budget: sessionStart,
    },
    {
      id: "one-line-edit",
      title: "Agent edits one line of an old file",
      where: "Coding agent",
      input: { kind: "call", text: "Claude Code Write src/legacyTool.ts: the whole file, line 3 changed" },
      did: "The agent changed one line of a committed file that breaks the rule, with its edit tool, and the new line breaks it too.",
      expected: "A steer for the changed line only, in the answer to the edit's own result.",
      budget: { ...agentCall, steer: true },
    },
    {
      id: "switch-branch",
      title: "Agent switches branch",
      where: "Coding agent",
      input: { kind: "call", text: "Claude Code Bash: git checkout -q other" },
      did: "The agent ran git checkout to another branch, which rewrites a file with more calls the rule forbids.",
      expected: "No steer: the agent did not write those lines.",
      budget: agentCall,
    },
  ],
};
