/**
 * The reviewed journeys' steps and their performance budgets, reviewed like code. Design and product own the budget
 * values and the fixes; a journey's author owns which steps there are. The starting values are placeholders, not fitted
 * to any run:
 *
 * - a question or command that answers at once: 1 s optimal, 10 s acceptable (the standard response-time limits: the
 *   person's flow is kept, their attention is lost);
 * - a download or install that says each step as it starts: 30 s, 120 s;
 * - a hook's answer to a coding agent's call, which the agent waits on: 200 ms, 1 s;
 * - a dashboard view after a click: 1 s, 3 s;
 * - interactions: what the flow needs today, acceptable equal to optimal, so a new question or click shows as over.
 */
import type { Budget, JourneySpec, Threshold } from "./types.js";

const AT_ONCE: Threshold = { optimal: 1_000, acceptable: 10_000 };
const LONG_RUNNING: Threshold = { optimal: 30_000, acceptable: 120_000 };
const HOOK_ANSWER: Threshold = { optimal: 200, acceptable: 1_000 };
const DASHBOARD_VIEW: Threshold = { optimal: 1_000, acceptable: 3_000 };

const exactly = (count: number): Threshold => ({ optimal: count, acceptable: count });

/** A command or answer the person types, answered at once. */
const typed: Budget = { responseMs: AT_ONCE, interactions: exactly(1) };
/** A coding agent's tool call, answered by Rerail's hooks. */
const agentCall: Budget = { responseMs: HOOK_ANSWER, interactions: exactly(1) };
/** A click on the dashboard. */
const click: Budget = { responseMs: DASHBOARD_VIEW, interactions: exactly(1) };

export const REVIEWED_JOURNEYS: JourneySpec[] = [
  {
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
        budget: { responseMs: LONG_RUNNING, interactions: exactly(1) },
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
        budget: { responseMs: LONG_RUNNING, interactions: exactly(1) },
      },
      {
        id: "session-start",
        title: "First session starts",
        where: "Coding agent",
        did: "Opened a Claude Code session in the repository.",
        expected: "The session starts without waiting, and Rerail says it is on.",
        budget: { responseMs: HOOK_ANSWER, interactions: exactly(0) },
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
  },
  {
    id: "rule-creation",
    title: "A person creates a rule and the coding agent is steered by it",
    who: "A developer who wants Rerail to enforce a convention of their own.",
    goal: "Write a rule, add it, and see it steer the agent at once.",
    mistake: "The agent writes a call the new rule forbids.",
    steps: [
      {
        id: "test",
        title: "rerail rules test the draft",
        where: "Terminal",
        did: "Ran rerail rules test on the rule's draft.",
        expected: "What the rule would catch, at once.",
        budget: typed,
      },
      {
        id: "add",
        title: "rerail rules add",
        where: "Terminal",
        did: "Ran rerail rules add on the draft.",
        expected: "The rule added and on.",
        budget: typed,
      },
      {
        id: "show",
        title: "The rule is listed",
        where: "Terminal",
        did: "Ran rerail rules show with the rule's id.",
        expected: "The rule, as added.",
        budget: typed,
      },
      {
        id: "broken",
        title: "Agent breaks the rule",
        where: "Coding agent",
        did: "The agent wrote a call the rule forbids.",
        expected: "A steer naming the rule, in the answer to the edit's own result.",
        budget: { ...agentCall, steer: true },
      },
      {
        id: "fixed",
        title: "Agent's fix passes",
        where: "Coding agent",
        did: "The agent replaced the call.",
        expected: "No steer.",
        budget: agentCall,
      },
      {
        id: "created-page",
        title: "The rule on Created by you",
        where: "Dashboard",
        did: "Opened the dashboard's Created by you page.",
        expected: "The rule listed.",
        budget: click,
      },
    ],
  },
  {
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
        did: "The agent wrote a file that breaks the noisy rule.",
        expected: "A steer naming the rule, in the answer to the edit's own result.",
        budget: { ...agentCall, steer: true },
      },
      {
        id: "open-sheet",
        title: "Open the rule's sheet",
        where: "Dashboard",
        did: "Opened the rule on the dashboard.",
        expected: "The rule's sheet, with its switch on.",
        budget: click,
      },
      {
        id: "turn-off",
        title: "Turn it off",
        where: "Dashboard",
        did: "Clicked the rule's switch.",
        expected: "The switch off, and a note saying so.",
        budget: click,
      },
      {
        id: "quiet",
        title: "Next write is not steered by it",
        where: "Coding agent",
        did: "The agent wrote another file that breaks both rules.",
        expected: "A steer for the steady rule only.",
        budget: agentCall,
      },
      {
        id: "turn-on",
        title: "Turn it back on",
        where: "Dashboard",
        did: "Clicked the switch again.",
        expected: "The switch on, from the agent's next turn.",
        budget: click,
      },
      {
        id: "steers-again",
        title: "Next write steers again",
        where: "Coding agent",
        did: "The agent wrote a third file that breaks both rules.",
        expected: "A steer naming both rules, in the answer to the edit's own result.",
        budget: { ...agentCall, steer: true },
      },
    ],
  },
  {
    id: "feedback",
    title: "The coding agent declines a steer, with a reason",
    who: "A developer whose agent has a good reason not to follow a steer.",
    goal: "See the agent's reason kept, and find it again on the dashboard.",
    mistake: "The agent writes a call a rule forbids, for a reason the rule does not know.",
    steps: [
      {
        id: "steered",
        title: "Agent is steered",
        where: "Coding agent",
        did: "The agent wrote a call a rule forbids.",
        expected: "A steer naming the rule, in the answer to the edit's own result.",
        budget: { ...agentCall, steer: true },
      },
      {
        id: "decline",
        title: "Agent declines with rerail feedback",
        where: "Coding agent",
        did: "The agent ran rerail feedback with the rule's id and its reason, as the steer says to.",
        expected: "The note kept.",
        budget: typed,
      },
      {
        id: "list",
        title: "rerail feedback list shows the reason",
        where: "Terminal",
        did: "Ran rerail feedback list for the rule.",
        expected: "The rule and the reason.",
        budget: typed,
      },
      {
        id: "session-history",
        title: "The session's history shows it",
        where: "Dashboard",
        did: "Opened the session on the dashboard.",
        expected: "The steer marked declined, with the reason.",
        budget: click,
      },
      {
        id: "history-by-rule",
        title: "History by rule shows it",
        where: "Dashboard",
        did: "Opened History for the rule.",
        expected: "The declined steer and its reason.",
        budget: click,
      },
    ],
  },
];

/** The reviewed journey with `id`, or undefined. */
export function reviewedJourney(id: string): JourneySpec | undefined {
  return REVIEWED_JOURNEYS.find((journey) => journey.id === id);
}
