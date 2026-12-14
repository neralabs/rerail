/**
 * The reviewed journeys: the six flows (`journeys/flows/`) and the agent tier's skills journey, which plays the first
 * two with a real Claude Code, in the order a person meets them: the order of the index page. Each journey's steps and their
 * performance budgets are in `steps/<journey>.ts`, reviewed like code; a journey's author owns which steps there are,
 * design and product own the budgets (`budgets.ts`) and the fixes.
 */
import { agentSkills } from "./steps/agent-skills.js";
import { firstDay } from "./steps/first-day.js";
import { ownRules } from "./steps/own-rules.js";
import { packs } from "./steps/packs.js";
import { team } from "./steps/team.js";
import { updateAndLeave } from "./steps/update-and-leave.js";
import { workingDay } from "./steps/working-day.js";
import type { JourneySpec } from "./types.js";

export const REVIEWED_JOURNEYS: JourneySpec[] = [
  firstDay,
  ownRules,
  agentSkills,
  packs,
  team,
  workingDay,
  updateAndLeave,
];

/** The reviewed journey with `id`, or undefined. */
export function reviewedJourney(id: string): JourneySpec | undefined {
  return REVIEWED_JOURNEYS.find((journey) => journey.id === id);
}
