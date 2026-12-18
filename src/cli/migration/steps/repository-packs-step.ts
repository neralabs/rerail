/**
 * `rerail migrate`'s repository-packs step: the packs a repository keeps in its own folders (`path` packs of its
 * configuration), whose `package.json` names the Rerail core they need. A range this Rerail refuses is reported, per
 * pack, with why.
 */
import { join } from "node:path";
import { RERAIL_PACKAGE_NAME } from "../../../engine/package-root.js";
import { treeConfiguration } from "../../../engine/catalog/repository-rules/tree-configuration.js";
import { admitsPreBreakingCore, RERAIL_PACK_CORE_FLOOR } from "../../../engine/catalog/rule-catalog.js";
import { readTextIfFile, type MigrationItem, type StepPlan, type UpgradeContext, type UpgradeStep } from "../upgrade-migration.js";

const NOTHING: StepPlan = { pending: false, lines: [], files: [], database: false, items: [], questions: [] };

/** Each `path` pack the repository's configuration lists, with what this Rerail makes of its core range. */
function repositoryPacks(context: Pick<UpgradeContext, "repository" | "coreVersion">): MigrationItem[] {
  const root = context.repository;
  if (root === undefined) return [];
  const configuration = treeConfiguration(root, undefined, context.coreVersion, { anyCore: true });
  return (configuration.packs?.packs ?? []).flatMap((pack): MigrationItem[] => {
    if (pack.kind !== "repository") return [];
    const manifest = join(pack.path, "package.json");
    let parsed: unknown;
    try {
      parsed = JSON.parse(readTextIfFile(join(root, manifest)) ?? "{}");
    } catch {
      parsed = undefined;
    }
    const peers = typeof parsed === "object" && parsed !== null && "peerDependencies" in parsed ? parsed.peerDependencies : undefined;
    const range = typeof peers === "object" && peers !== null && RERAIL_PACKAGE_NAME in peers ? (peers as Record<string, unknown>)[RERAIL_PACKAGE_NAME] : undefined;
    if (typeof range !== "string" || !admitsPreBreakingCore(range)) return [{ kind: "pack", id: pack.path, outcome: "keep", from: manifest }];
    return [{
      kind: "pack",
      id: pack.path,
      outcome: "refuse",
      from: manifest,
      reason: `its core range ${range} admits Rerail releases before ${RERAIL_PACK_CORE_FLOOR}, whose rule language differs, and Rerail ${context.coreVersion} refuses such a pack.`,
    }];
  });
}

export const repositoryPacksStep: UpgradeStep = {
  id: "repository-packs",
  title: "Rule packs kept in the repository",
  scope: "repository",
  detect(context) {
    const refused = repositoryPacks(context).filter(item => item.outcome === "refuse");
    return refused.length === 0 ? undefined : `${refused.length === 1 ? "1 repository pack is" : `${refused.length} repository packs are`} refused by this Rerail`;
  },
  async plan(context) {
    return { ...NOTHING, items: repositoryPacks(context) };
  },
  async apply(context) {
    return { lines: [], items: repositoryPacks(context) };
  },
};
