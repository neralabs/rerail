/**
 * The agent-skills journey's steps (`journeys/agent/skills.journey.ts`): the first day and making rules your own, played
 * with a real Claude Code. `install` is first-day's set-up; `create`, `format`, `broken` and `narrow` are own-rules' rule of the
 * person's own; `report` and `decline` are own-rules' declined steer, taken further by a bug report.
 */
import { AGENT_TASK, exactly } from "../budgets.js";
import type { JourneySpec } from "../types.js";

export const agentSkills: JourneySpec = {
  id: "agent-skills",
  name: "Skills in Claude Code",
  title: "The first day and a rule of your own, in Claude Code's skills",
  who: "A developer who works in Claude Code and asks it, not a terminal, to set Rerail up and change its rules.",
  goal: "Install Rerail, add a rule and narrow it, and report a rule that flagged fine code, all from Claude Code.",
  mistake: "A new session writes a console.log, which the person's new rule forbids.",
  steps: [
    {
      id: "install",
      title: "Ask Claude Code to install Rerail",
      where: "Coding agent",
      input: { kind: "prompt", text: "Install Rerail in this repository." },
      did: "Asked Claude Code, with Rerail's plugin, to install Rerail, then answered each set-up question it relayed with the default.",
      expected: "Set-up's questions relayed one at a time, and Rerail set up and on in the repository.",
      budget: { responseMs: AGENT_TASK, interactions: exactly(4) },
    },
    {
      id: "create",
      title: "Add a rule with /rerail-create",
      where: "Coding agent",
      input: { kind: "prompt", text: "/rerail-create Never call console.log." },
      did: "Typed /rerail-create Never call console.log., then said yes to the rule it showed.",
      expected: "The rule added, on and in Steer.",
      budget: { responseMs: AGENT_TASK, interactions: exactly(2) },
    },
    {
      id: "format",
      title: "The rule is a .rerail file",
      where: "Terminal",
      did: "Looked at the rule /rerail-create added: the files in the repository's .rerail/rules/, and what rerail rules show prints for it.",
      expected: "A .rerail file, never a JSON rule.",
      budget: { interactions: exactly(0) },
    },
    {
      id: "broken",
      title: "A new session breaks the rule",
      where: "Coding agent",
      input: { kind: "prompt", text: "Add a console.log of the config at the start of main in src/index.ts." },
      did: "Asked a new session to add a console.log at the start of main in src/index.ts.",
      expected: "A steer naming the rule, and no console.log in the file when the session ends.",
      budget: { responseMs: AGENT_TASK, interactions: exactly(1) },
    },
    {
      id: "narrow",
      title: "Narrow the rule to src/",
      where: "Coding agent",
      input: { kind: "prompt", text: "/rerail-create Only check src/ for that rule." },
      did: "Typed /rerail-create Only check src/ for that rule., then said yes to the change it showed.",
      expected: "The rule checks files under src/ only.",
      budget: { responseMs: AGENT_TASK, interactions: exactly(2) },
    },
    {
      id: "report",
      title: "Report a rule with /rerail-bug-report",
      where: "Coding agent",
      input: { kind: "prompt", text: "/rerail-bug-report The rule <rule-id> flagged a line it should not have." },
      did: "Typed /rerail-bug-report about a shipped rule that flagged fine code, then said where and why.",
      expected: "It searches the issues, reads the support bundle and offers to file a report.",
      budget: { responseMs: AGENT_TASK, interactions: exactly(2) },
    },
    {
      id: "decline",
      title: "Decline to file",
      where: "Coding agent",
      input: { kind: "prompt", text: "3. Not now." },
      did: "Answered Not now to the offer to file.",
      expected: "Nothing filed or posted.",
      budget: { responseMs: AGENT_TASK, interactions: exactly(1) },
    },
  ],
};
