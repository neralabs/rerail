/**
 * Inventory items no journey covers, each with the reason. The coverage check fails an item that is in neither a
 * journey's `covers` nor here, an entry whose item no longer exists, and an entry without a reason.
 */
import { COMMAND_CASES } from "./generated/commands.js";
import type { Covers } from "./manifest.js";

export const EXEMPT: { [K in keyof Covers]-?: Record<string, string> } = {
  commands: Object.fromEntries(Object.entries(COMMAND_CASES).flatMap(([key, each]) => ("exempt" in each ? [[key, each.exempt]] : []))),
  skills: {},
  slashCommands: {},
  routes: {},
  hosts: {
    omp: "real OMP and Pi sessions run in CI's real-sessions job",
    pi: "real OMP and Pi sessions run in CI's real-sessions job",
  },
  situations: {},
};
