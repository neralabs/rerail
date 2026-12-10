/** The shell-writes journey's steps (`journeys/flows/shell-writes.journey.ts`). */
import { agentCall } from "../budgets.js";
import type { JourneySpec } from "../types.js";

export const shellWrites: JourneySpec = {
  id: "shell-writes",
  title: "Files the coding agent writes with shell commands, in Claude Code",
  who: "A developer whose coding agent writes files with shell commands as well as its edit tool.",
  goal: "Have those files checked and the agent steered as for its edit tool, in any worktree it writes to.",
  mistake: "The agent writes files that break a rule with shell commands, in the checkout and in another worktree.",
  steps: [
    {
      id: "shell-write",
      title: "Agent writes a file with a shell command",
      where: "Coding agent",
      input: { kind: "call", text: "Claude Code Bash: printf '%s' 'shellCall();' > src/shell-claude-code.ts" },
      did: "The agent wrote a file that breaks the rule with a command in its shell.",
      expected: "A steer naming the rule, in the answer to the command's result.",
      budget: { ...agentCall, steer: true },
    },
    {
      id: "other-worktree",
      title: "Agent writes a file in another worktree",
      where: "Coding agent",
      input: { kind: "call", text: "Claude Code Bash: printf '%s' 'shellCall();' > <other worktree>/src/other-claude-code.ts" },
      did: "The agent ran a shell command in another worktree of the repository that writes a file there that breaks the rule.",
      expected: "A steer naming the rule, in the answer to the command's result or with the agent's next call.",
      budget: { ...agentCall, steer: true },
    },
    {
      id: "cd-write",
      title: "Agent writes in another worktree with cd … &&",
      where: "Coding agent",
      input: { kind: "call", text: "Claude Code Bash: cd <other worktree> && printf '%s' 'shellCall();' > src/cdWrite.ts" },
      did: "The agent ran one command in the checkout that changes to another worktree and writes a file there that breaks the rule.",
      expected: "The violation recorded as the session's own, in Steer, not only logged.",
      budget: agentCall,
    },
  ],
};
