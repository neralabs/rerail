/** The uninstall journey's steps (`journeys/flows/uninstall.journey.ts`). */
import { agentCall, exactly, installing, sessionStart, typed } from "../budgets.js";
import type { JourneySpec } from "../types.js";

export const uninstall: JourneySpec = {
  id: "uninstall",
  title: "Uninstalling with a backup, then installing again",
  who: "A developer who removes Rerail for now and keeps their rules and history to bring back later.",
  goal: "Uninstall Rerail keeping a backup, set it up again, and have the rules and history back.",
  mistake: "After the reinstall, the agent writes a call the person's rule from before forbids.",
  steps: [
    {
      id: "remove",
      title: "Agent uninstalls, keeping a backup",
      where: "Coding agent",
      input: { kind: "command", text: "rerail install --remove" },
      did: "The agent ran the removal /rerail-uninstall names, keeping a backup.",
      expected: "Rerail removed from every coding agent and the computer, and the backup of the rules and history named.",
      budget: typed,
    },
    {
      id: "set-up-again",
      title: "Run npx @neralabs/rerail setup again",
      where: "Terminal",
      input: { kind: "command", text: "npx @neralabs/rerail@<candidate> setup" },
      did: "Ran npx @neralabs/rerail setup again in the same repository.",
      expected: "It downloads and installs, saying each step as it starts, then asks its first question.",
      budget: installing,
    },
    {
      id: "restored",
      title: "The rules and history are back",
      where: "Dashboard",
      did: "Once Rerail was set up again, looked for the rule and the session from before the uninstall, as the dashboard's Rules and Sessions pages list them.",
      expected: "Both back, as the uninstall's message says they will be once Rerail is installed again and the backup restored.",
      budget: { interactions: exactly(0) },
    },
    {
      id: "session-start",
      title: "A new session starts",
      where: "Coding agent",
      input: { kind: "call", text: "Claude Code SessionStart in <repo>" },
      did: "Opened a Claude Code session, after the backup's database was put back by hand, since no command restores it.",
      expected: "The session starts without waiting, and Rerail says it is on.",
      budget: sessionStart,
    },
    {
      id: "steered",
      title: "Agent is steered by the rule from before",
      where: "Coding agent",
      input: { kind: "call", text: "Claude Code Write src/uninstallCallAgain.ts: uninstallCall();" },
      did: "The agent wrote a call the rule from the backup forbids.",
      expected: "A steer naming the rule, in the answer to the edit's own result.",
      budget: { ...agentCall, steer: true },
    },
  ],
};
