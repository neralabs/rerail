/**
 * The Rerail configuration a repository keeps in its top level's `.rerail` (docs/repository-packs.md, "Set-up
 * and a repository's own configuration"): its own rules in `.rerail/rules/`, and the packs `.rerail/rerail.json`, or
 * the earlier `.rerail/packs.json`, lists (`treeConfiguration`). Set-up offers it before it offers to scan the
 * repository: using it runs that configuration and only it. A `.rerail` further down the tree counts only as a folder
 * the top level's file lists.
 */
import { relative, sep } from "node:path";
import {
  declaredPackCatalog,
  declaredPackIdentity,
  repositoryPackDirectory,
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
  /**
   * `ruleCount`: the rules that run, as a session loads the pack (`declaredPackCatalog`); undefined when it does not
   * load (`problem`). `leftOut`: each rule the pack lists that this Rerail leaves out, by its file and why.
   */
  | {
    readonly kind: "repository";
    readonly pack: RepositoryPack;
    readonly id: string | undefined;
    readonly ruleCount: number | undefined;
    readonly problem?: string;
    readonly leftOut?: readonly string[];
  };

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

/**
 * The repository pack `pack` in the checkout at `root`, which `label` lists, as a session on core `coreVersion` loads
 * it (`declaredPackCatalog`, the catalog's verdict, not its files read again): its id and the rules that run, each rule
 * it leaves out and why, or why the pack does not run at all.
 */
function repositoryPackSummary(root: string, pack: RepositoryPack, label: string, coreVersion: string): ConfiguredPack {
  try {
    const directory = repositoryPackDirectory(root, pack, label);
    const catalog = declaredPackCatalog([{ pack, directory, checkoutPath: directory }], () => label, { coreVersion, compile: true });
    const loaded = [...catalog.packs.values()].find(candidate => candidate.localSource?.path === directory);
    const left = catalog.skipped.filter(entry => entry.path === directory || entry.path.startsWith(`${directory}${sep}`));
    if (loaded === undefined) {
      const id = declaredPackIdentity({ pack, directory }, false).id;
      // A folder of rules holding no rule document adds no pack, and nothing of it is refused.
      if (left.length === 0) return { kind: "repository", pack, id, ruleCount: 0 };
      return { kind: "repository", pack, id, ruleCount: undefined, problem: `${label} lists ${pack.path}, which does not run: ${left[0]!.reason}` };
    }
    const leftOut = left.map(entry => `${relative(root, entry.path).split(sep).join("/")}: ${entry.reason}`);
    return { kind: "repository", pack, id: loaded.id, ruleCount: loaded.rules.length, ...(leftOut.length === 0 ? {} : { leftOut }) };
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
  // The repository packs are checked against the core this home runs, the one its sessions will load them with.
  const sessionCore = options?.coreVersion ?? managedCoreVersion(options?.home);
  const packs = declared === undefined ? [] : declared.packs.map((pack): ConfiguredPack => pack.kind === "published" ? { kind: "published", pack, file: labelOf(declared, pack) } : repositoryPackSummary(root, pack, labelOf(declared, pack), sessionCore));
  const why = problem?.message ?? callerProblem;
  return { ownRules, packs, channel: channelSlot(named, caller), ...(why === undefined ? {} : { problem: why }) };
}

/** Why the configuration cannot be used as it is: the file, or a listed folder, cannot be read, or a pack it keeps does not run. */
export function configurationProblems(configuration: RepositoryConfiguration): string[] {
  return [
    ...(configuration.problem === undefined ? [] : [configuration.problem]),
    ...configuration.packs.flatMap(pack => pack.kind === "repository" && pack.problem !== undefined ? [pack.problem] : []),
  ];
}

/** The rules of the packs the configuration keeps in the repository that this Rerail leaves out, each with why. */
export function configurationLeftOut(configuration: RepositoryConfiguration): string[] {
  return configuration.packs.flatMap(pack => pack.kind === "repository" ? pack.leftOut ?? [] : []);
}

