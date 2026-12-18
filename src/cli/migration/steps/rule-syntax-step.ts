/**
 * `rerail migrate`'s rule-syntax step: the repository's `.rerail` and JSON rule files, in `.rerail/rules/` and in the
 * `path` packs its configuration lists, checked against this Rerail's rule language (Decision 0798), each reported
 * with whether it loads and, where it does not, why.
 */
import { checkConfiguration } from "../../config/config-cli.js";
import type { MigrationItem, StepPlan, UpgradeStep } from "../upgrade-migration.js";

const NOTHING: StepPlan = { pending: false, lines: [], files: [], database: false, items: [], questions: [] };

/** Each rule file the repository's configuration check finds a problem in, refused with that problem. */
async function ruleProblems(root: string, coreVersion: string): Promise<MigrationItem[]> {
  const document = await checkConfiguration(root, undefined, coreVersion);
  if (!document.rules.checked) return [];
  return document.problems.map(problem => ({ kind: "file", id: problem.file, outcome: "refuse", from: problem.file, reason: problem.message }));
}

export const ruleSyntaxStep: UpgradeStep = {
  id: "rule-syntax",
  title: "Rule files in the repository",
  scope: "repository",
  detect() {
    // Telling a rule file this Rerail does not load needs the engine; `rerail migrate` reports them.
    return undefined;
  },
  async plan(context) {
    if (context.repository === undefined) return NOTHING;
    return { ...NOTHING, items: await ruleProblems(context.repository, context.coreVersion) };
  },
  async apply(context) {
    return { lines: [], items: await ruleProblems(context.repository!, context.coreVersion) };
  },
};
