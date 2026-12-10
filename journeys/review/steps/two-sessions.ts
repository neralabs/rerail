/** The two-sessions journey's steps (`journeys/flows/two-sessions.journey.ts`). */
import { agentCall, sessionStart } from "../budgets.js";
import type { JourneySpec } from "../types.js";

export const twoSessions: JourneySpec = {
  id: "two-sessions",
  title: "Two sessions at once in one checkout",
  who: "A developer running two Claude Code sessions in the same checkout at once.",
  goal: "Have each session steered for its own writes only, never for the other's.",
  mistake: "Both sessions' agents write files that break a rule the developer created, their calls interleaving.",
  steps: [
    {
      id: "first-start",
      title: "First session starts",
      where: "Coding agent",
      input: { kind: "call", text: "Claude Code SessionStart, the first session" },
      did: "Opened a Claude Code session in the repository.",
      expected: "The session starts without waiting, and Rerail says it is on.",
      budget: sessionStart,
    },
    {
      id: "second-start",
      title: "Second session starts in the same checkout",
      where: "Coding agent",
      input: { kind: "call", text: "Claude Code SessionStart, a second session in the same checkout" },
      did: "Opened a second Claude Code session in the same checkout, the first still open.",
      expected: "The session starts without waiting, and Rerail says it is on.",
      budget: sessionStart,
    },
    {
      id: "first-edit-1",
      title: "First session's edit is steered",
      where: "Coding agent",
      input: { kind: "call", text: "First session: Write src/interleaved-first-1.ts: twoCall();" },
      did: "The first session's agent wrote a file that breaks the rule.",
      expected: "A steer naming its own file only, in the answer to the edit's own result.",
      budget: { ...agentCall, steer: true },
    },
    {
      id: "second-edit-1",
      title: "Second session's edit is steered",
      where: "Coding agent",
      input: { kind: "call", text: "Second session: Write src/interleaved-second-1.ts: twoCall();" },
      did: "The second session's agent wrote a file that breaks the rule, right after the first session's.",
      expected: "A steer naming its own file only, not the first session's, in the answer to the edit's own result.",
      budget: { ...agentCall, steer: true },
    },
    {
      id: "first-edit-2",
      title: "First session's next edit is steered",
      where: "Coding agent",
      input: { kind: "call", text: "First session: Write src/interleaved-first-2.ts: twoCall();" },
      did: "The first session's agent wrote another file that breaks the rule.",
      expected: "A steer naming its own file only, in the answer to the edit's own result.",
      budget: { ...agentCall, steer: true },
    },
    {
      id: "second-edit-2",
      title: "Second session's next edit is steered",
      where: "Coding agent",
      input: { kind: "call", text: "Second session: Write src/interleaved-second-2.ts: twoCall();" },
      did: "The second session's agent wrote another file that breaks the rule.",
      expected: "A steer naming its own file only, in the answer to the edit's own result.",
      budget: { ...agentCall, steer: true },
    },
  ],
};
