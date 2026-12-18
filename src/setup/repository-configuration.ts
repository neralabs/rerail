/**
 * The Rerail configuration a repository keeps in its top level's `.rerail` (docs/repository-packs.md, "Set-up
 * and a repository's own configuration"): its own rules in `.rerail/rules/`, and the packs `.rerail/rerail.json`, or
 * the earlier `.rerail/packs.json`, lists (`treeConfiguration`). Set-up offers it before it offers to scan the
 * repository: using it runs that configuration and only it. A `.rerail` further down the tree counts only as a folder
 * the top level's file lists.
 */
import { readFileSync } from "node:fs";
import { join } from "node:path";
import {
  folderPackId,
  repositoryPackDirectory,
  repositoryPackLayout,
  type PublishedPack,
  type RepositoryPack,
} from "../engine/catalog/packs-file/packs-file.js";
import { managedCoreVersion } from "../engine/catalog/rule-catalog.js";
import { repositoryManifestStamp, type RerailChannel } from "../engine/catalog/repository-rules/repository-manifest.js";
import { callerChannel, channelSlot } from "./configuration-resolution.js";
import { labelOf, treeConfiguration } from "../engine/catalog/repository-rules/tree-configuration.js";
import { ruleFilesIn, worktreeRulesDirectory } from "../engine/catalog/worktree-pack.js";

/** A pack the repository's configuration lists, as set-up shows it. */
export type ConfiguredPack =
  /** `file`: the configuration file that lists it, relative to the top level. */
  | { readonly kind: "published"; readonly pack: PublishedPack; readonly file: string }
  /** `ruleCount`: the rules its `pack.json` lists, or the rule documents in its folder; undefined when unreadable (`problem`). */
  | { readonly kind: "repository"; readonly pack: RepositoryPack; readonly id: string | undefined; readonly ruleCount: number | undefined; readonly problem?: string };

export interface RepositoryConfiguration {
  /** The rule documents in `.rerail/rules/`, read or not. */
  readonly ownRules: number;
  readonly packs: readonly ConfiguredPack[];
  /**
   * The channel a published pack without a version follows (Decision 0807): the one `.rerail/rerail.json` names, else
   * `RERAIL_CHANNEL`, else `latest`.
   */
  readonly channel: RerailChannel;
  /** Why `.rerail/rerail.json` or the pack list could not be used: the repository's configuration is then not offered to use as-is. */
  readonly problem?: string;
}

/** Options controlling which Rerail core version `.rerail/rerail.json` is checked against during set-up. */
export interface RepositoryConfigurationOptions {
  /** The Rerail home set-up is configuring; used to resolve `managedCoreVersion(home)` when `coreVersion` is omitted. */
  readonly home?: string;
  /** Explicit core version override (primarily for tests). */
  readonly coreVersion?: string;
}

/** The id and rule count of the repository pack `pack` in the checkout at `root`, which `label` lists, or why it cannot be read. */
function repositoryPackSummary(root: string, pack: RepositoryPack, label: string): ConfiguredPack {
  try {
    const directory = repositoryPackDirectory(root, pack, label);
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
 * The configuration in `.rerail` at the top level `root`; undefined when it has no `.rerail/rules/` documents, declares
 * no packs, and has no failing `.rerail/rerail.json` or pack list. Checks `.rerail/rerail.json` against
 * `options.coreVersion` or `managedCoreVersion(options.home)` (the home set-up is configuring).
 */
export function repositoryConfiguration(
  root: string,
  options?: RepositoryConfigurationOptions,
): RepositoryConfiguration | undefined {
  const ownRules = ruleFilesIn(worktreeRulesDirectory(root))?.length ?? 0;
  const coreVersion = repositoryManifestStamp(root) === "-" ? undefined : options?.coreVersion ?? managedCoreVersion(options?.home);
  const { packs: declared, problem, channel: named } = treeConfiguration(root, undefined, coreVersion);
  if (problem?.kind === "manifest") return { ownRules, packs: [], channel: channelSlot(named, undefined), problem: problem.message };
  if (ownRules === 0 && declared === undefined && problem === undefined) return undefined;
  // `RERAIL_CHANNEL` is read only for a file that names no channel; a value that is no channel is the configuration's problem.
  let caller: RerailChannel | undefined;
  let callerProblem: string | undefined;
  try {
    caller = named === undefined ? callerChannel(undefined) : undefined;
  } catch (error) {
    callerProblem = error instanceof Error ? error.message : String(error);
  }
  const packs = declared === undefined ? [] : declared.packs.map((pack): ConfiguredPack => pack.kind === "published" ? { kind: "published", pack, file: labelOf(declared, pack) } : repositoryPackSummary(root, pack, labelOf(declared, pack)));
  const why = problem?.message ?? callerProblem;
  return { ownRules, packs, channel: channelSlot(named, caller), ...(why === undefined ? {} : { problem: why }) };
}

/** Why the configuration cannot be used as it is: the file, or a listed folder, cannot be read. */
export function configurationProblems(configuration: RepositoryConfiguration): string[] {
  return [
    ...(configuration.problem === undefined ? [] : [configuration.problem]),
    ...configuration.packs.flatMap(pack => pack.kind === "repository" && pack.problem !== undefined ? [pack.problem] : []),
  ];
}

