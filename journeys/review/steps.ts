/**
 * The reviewed journeys, in the overall flow's order: the order of the index page. Each journey's steps and their
 * performance budgets are in `steps/<journey>.ts`, reviewed like code; a journey's author owns which steps there are,
 * design and product own the budgets (`budgets.ts`) and the fixes.
 */
import { agentSkills } from "./steps/agent-skills.js";
import { dayTwo } from "./steps/day-two.js";
import { feedback } from "./steps/feedback.js";
import { freshInstall } from "./steps/fresh-install.js";
import { moveRules } from "./steps/move-rules.js";
import { noisyRule } from "./steps/noisy-rule.js";
import { oldViolations } from "./steps/old-violations.js";
import { packCreation } from "./steps/pack-creation.js";
import { packUpgrade } from "./steps/pack-upgrade.js";
import { ruleCreation } from "./steps/rule-creation.js";
import { shellWrites } from "./steps/shell-writes.js";
import { teammateClone } from "./steps/teammate-clone.js";
import { twoSessions } from "./steps/two-sessions.js";
import { uninstall } from "./steps/uninstall.js";
import { upgrade } from "./steps/upgrade.js";
import { worktree } from "./steps/worktree.js";
import type { JourneySpec } from "./types.js";

export const REVIEWED_JOURNEYS: JourneySpec[] = [
  freshInstall,
  teammateClone,
  dayTwo,
  ruleCreation,
  agentSkills,
  packCreation,
  packUpgrade,
  noisyRule,
  feedback,
  oldViolations,
  shellWrites,
  twoSessions,
  worktree,
  moveRules,
  upgrade,
  uninstall,
];

/** The reviewed journey with `id`, or undefined. */
export function reviewedJourney(id: string): JourneySpec | undefined {
  return REVIEWED_JOURNEYS.find((journey) => journey.id === id);
}
