/**
 * The Rerail configuration a repository keeps in its top level's `.rerail` (docs/repository-packs.md, "Set-up
 * and a repository's own configuration"): its own rules in `.rerail/rules/`, and, while the headless scan's experiment
 * is on, the packs `.rerail/packs.json` lists. Set-up offers it before it offers to scan the repository: using it runs
 * that configuration and only it. A `.rerail` further down the tree counts only as a folder `packs.json` lists.
 */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { experimentEnabled } from "../engine/experimental-features.js";
import {
  folderPackId,
  PACKS_FILE,
  PacksFileError,
  readPacksFile,
  repositoryPackDirectory,
  repositoryPackLayout,
  type DeclaredPack,
  type PublishedPack,
  type RepositoryPack,
} from "../engine/catalog/packs-file/packs-file.js";
import { ruleFilesIn, worktreeRulesDirectory } from "../engine/catalog/worktree-pack.js";

/** A pack the repository's `.rerail/packs.json` lists, as set-up shows it. */
export type ConfiguredPack =
  | { readonly kind: "published"; readonly pack: PublishedPack }
  /** `ruleCount`: the rules its `pack.json` lists, or the rule documents in its folder; undefined when unreadable (`problem`). */
  | { readonly kind: "repository"; readonly pack: RepositoryPack; readonly id: string | undefined; readonly ruleCount: number | undefined; readonly problem?: string };

export interface RepositoryConfiguration {
  /** The rule documents in `.rerail/rules/`, read or not. */
  readonly ownRules: number;
  readonly packs: readonly ConfiguredPack[];
  /** Why `.rerail/packs.json` could not be read: its packs are then not offered. */
  readonly problem?: string;
}

/** The id and rule count of the repository pack `pack` in the checkout at `root`, or why it cannot be read. */
function repositoryPackSummary(root: string, pack: RepositoryPack): ConfiguredPack {
  try {
    const directory = repositoryPackDirectory(root, pack);
    const layout = repositoryPackLayout(directory);
    if (layout.kind === "rules") return { kind: "repository", pack, id: folderPackId(pack.path), ruleCount: ruleFilesIn(layout.rules)?.length ?? 0 };
    const listed = JSON.parse(readFileSync(join(directory, "pack.json"), "utf8")) as { id?: unknown; rules?: unknown };
    return {
      kind: "repository",
      pack,
      id: typeof listed.id === "string" ? listed.id : undefined,
      ruleCount: Array.isArray(listed.rules) ? listed.rules.length : undefined,
    };
  } catch (error) {
    return { kind: "repository", pack, id: undefined, ruleCount: undefined, problem: error instanceof Error ? error.message : String(error) };
  }
}

/**
 * The configuration in `.rerail` at the top level `root`; undefined when it has neither a rule document in
 * `.rerail/rules/` nor (with the experiment on) a `.rerail/packs.json`.
 */
export function repositoryConfiguration(root: string, env: NodeJS.ProcessEnv = process.env): RepositoryConfiguration | undefined {
  const ownRules = ruleFilesIn(worktreeRulesDirectory(root))?.length ?? 0;
  let declared: DeclaredPack[] | undefined;
  let problem: string | undefined;
  if (experimentEnabled("HEADLESS_SCAN", env)) {
    try {
      declared = readPacksFile(root);
    } catch (error) {
      if (!(error instanceof PacksFileError)) throw error;
      problem = error.message;
    }
  }
  if (ownRules === 0 && declared === undefined && problem === undefined) return undefined;
  const packs = (declared ?? []).map((pack): ConfiguredPack => pack.kind === "published" ? { kind: "published", pack } : repositoryPackSummary(root, pack));
  return { ownRules, packs, ...(problem === undefined ? {} : { problem }) };
}

/** Why the configuration cannot be used as it is: the file, or a listed folder, cannot be read. */
export function configurationProblems(configuration: RepositoryConfiguration): string[] {
  return [
    ...(configuration.problem === undefined ? [] : [configuration.problem]),
    ...configuration.packs.flatMap(pack => pack.kind === "repository" && pack.problem !== undefined ? [pack.problem] : []),
  ];
}

