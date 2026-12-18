/** The steps `rerail migrate` runs, in `UPGRADE_STEP_ORDER`. */
import { configurationStep } from "./steps/configuration-step.js";
import { customRulesStep } from "./steps/custom-rules-step.js";
import { repositoryPacksStep } from "./steps/repository-packs-step.js";
import { ruleSyntaxStep } from "./steps/rule-syntax-step.js";
import { UPGRADE_STEP_ORDER, type UpgradeStep } from "../../engine/migration/upgrade-migration.js";

const BY_ID = new Map<string, UpgradeStep>([customRulesStep, configurationStep, repositoryPacksStep, ruleSyntaxStep].map(step => [step.id, step]));

// `personal-rules` lands with the home rules' loader (customrules slice); until then the order skips it.
export const UPGRADE_STEPS: readonly UpgradeStep[] = UPGRADE_STEP_ORDER.flatMap(id => BY_ID.get(id) ?? []);
