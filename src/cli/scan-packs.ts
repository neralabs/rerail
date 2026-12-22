/**
 * The packs a headless `rerail scan` runs when the repository declares them, in `.rerail/rerail.json` or the earlier
 * `.rerail/packs.json` (`treeConfiguration`, docs/repository-packs.md). The file, and every pack it keeps in the repository, come from the tree the scan's rules
 * come from: the working tree, or the `--rules-ref` commit, and so do the option values it sets for a pack's rules.
 * A published pack is installed at its exact version, separately from the home's installed packs, so what the home
 * has installed changes nothing. Immutable installations retain their paths between scans so the engine can reuse
 * rule descriptions. A listed pack that does not run, or an option its rules refuse, fails the scan.
 */
import { mkdirSync, writeFileSync } from "node:fs";
import { basename, dirname, isAbsolute, join, relative, sep } from "node:path";
import { declaredPackRuleConfigs, type DeclaredRuleConfig } from "../engine/catalog/packs-file/pack-config.js";
import type { RuleCatalog, RuleConfig } from "../engine/catalog/repository-model.js";
import { runningCoreVersion, installedPacksPrefix } from "../engine/catalog/rule-catalog.js";
import {
  checkPackFoldersAtCommit,
  isFolderAt,
  isRegularMode,
  labelOf,
  identifiedFromFiles,
  PackConflictError,
  packConflicts,
  topLevelRuleIds,
  type DeclaredPacks,
  type RulesRefTree,
} from "../engine/catalog/repository-rules/tree-configuration.js";
import {
  checkPackFolders,
  declaredPackCatalog,
  declaredPackLabel,
  packAttachmentFolders,
  PacksFileError,
  repositoryPackDirectory,
  repositoryPackLayout,
  type DeclaredPack,
  type DeclaredPackDirectory,
  type PublishedPack,
  type RepositoryPack,
} from "../engine/catalog/packs-file/packs-file.js";
import type { NativeGitRevisionSource } from "../engine/native/native.js";
import { DEFAULT_RERAIL_CHANNEL, type RerailChannel } from "../engine/catalog/repository-rules/repository-manifest.js";
import { resolvePackVersion, type ResolvedVersion } from "../setup/configuration-resolution.js";
import { npmPackStore, npmResolutionRegistry, type PackStore, type ResolutionRegistry } from "../setup/rule-pack-store.js";
import { installScanPacks } from "./scan/pack-install.js";

/** One pack a scan ran, as its report names it. */
export interface ScanPack {
  readonly id: string;
  readonly packageName: string | null;
  readonly version: string | null;
  /**
   * `npm`: a published pack the repository lists, fetched for the scan. `repository`: a pack it keeps in the
   * repository, at `path`. `home`: installed in the Rerail home, from its configuration or `--pack`.
   */
  readonly from: "npm" | "repository" | "home";
  /**
   * For `npm` and `repository`: the configuration file that lists it, relative to the top level, so a pack two files
   * list (Decision 0800 §9) is told apart.
   */
  readonly file?: string;
  readonly path?: string;
  /** The folders the repository's file gives it; absent when it judges the whole repository. */
  readonly folders?: readonly string[];
  /** The option values the repository's file sets for its rules; absent when they run at their defaults. */
  readonly config?: RuleConfig;
}

/** Where a scan attaches one of its packs: the whole repository (`""`) or one folder. */
export interface ScanPackAttachment {
  readonly packId: string;
  readonly folder: string;
}

/**
 * The catalog a scan runs on when the repository declares its packs, those packs as the report names them, where
 * each is attached, and the option values the file sets for their rules.
 */
export interface DeclaredScanPacks {
  readonly catalog: RuleCatalog;
  readonly packs: readonly ScanPack[];
  readonly attachments: readonly ScanPackAttachment[];
  readonly ruleConfigs: readonly DeclaredRuleConfig[];
}

/** A file of a pack at a ref larger than this is left out, and the pack then fails to load with why. */
const MAX_REF_PACK_FILE_BYTES = 16 * 1024 * 1024;

/** Git's mode of a tree entry that is a folder. */
const TREE_MODE = 0o040000;

/**
 * Whether `inside`, a path inside a repository pack's folder, is one a pack is read from: `pack.json`, `package.json`,
 * `rules/`, and for a folder of rules without either, the rule documents directly in it and the `lib/` they include.
 */
const packFileInside = (inside: string): boolean => inside === "pack.json" || inside === "package.json" || inside.startsWith("rules/")
  || inside.startsWith("lib/") || (!inside.includes("/") && (inside.endsWith(".json") || inside.endsWith(".rerail")));

/**
 * The regular files below `folder` in `source`'s tree, by their paths inside it, each part a plain name: a symbolic
 * link or a submodule is none, and a name that is not UTF-8 or not a plain name (`..`, or a `\` or `:` Windows reads as
 * a path) is left out, so nothing is written outside the folder it is written to.
 */
function regularFilesBelow(source: NativeGitRevisionSource, folder: string, inside = ""): string[] {
  return (source.readDirectory(inside === "" ? folder : `${folder}/${inside}`) ?? []).flatMap(({ name, mode }) => {
    if (name == null || name === "" || name === "." || name === ".." || /[\\:/]/u.test(name)) return [];
    const path = inside === "" ? name : `${inside}/${name}`;
    if (mode === TREE_MODE) return regularFilesBelow(source, folder, path);
    return isRegularMode(mode) ? [path] : [];
  });
}

/**
 * The repository pack `pack` as it is in the tree `at` names, written under `into`: its `pack.json`, `package.json`
 * and `rules/`, which is all a pack is read from. A folder keeps its name, which a pack without a `package.json` must
 * have. A symbolic link is not written, so a pack that needs one fails to load, as it would from a checkout that
 * refuses it, and nor is a file whose path has a part that is not a plain name, so nothing is written outside `into`.
 */
function repositoryPackAtCommit(at: RulesRefTree, label: string, pack: RepositoryPack, into: string): string {
  if (!isFolderAt(at.source, pack.path)) {
    throw new PacksFileError(`${label} lists ${pack.path}, which is not a folder at that commit`);
  }
  const directory = join(into, basename(pack.path));
  const files = regularFilesBelow(at.source, pack.path).filter(packFileInside);
  mkdirSync(directory, { recursive: true });
  for (const inside of files) {
    const read = at.source.readSourceChecked(`${pack.path}/${inside}`, MAX_REF_PACK_FILE_BYTES);
    if (read.status !== "ok") continue;
    const target = join(directory, ...inside.split("/"));
    if (relative(directory, target).startsWith("..") || isAbsolute(relative(directory, target))) continue;
    mkdirSync(join(target, ".."), { recursive: true });
    writeFileSync(target, read.bytes);
  }
  return directory;
}

/** How a scan gets the version of a published pack that follows the channel (Decision 0807). */
export interface ScanChannel {
  /** The channel slot: the one the configuration names, else the scan's `--channel` or `RERAIL_CHANNEL`, else `latest`. */
  readonly channel: RerailChannel;
  /** Where its versions are read: npm (`npmResolutionRegistry`) by default. */
  readonly registry: ResolutionRegistry;
}

/**
 * The exact version each of `published` runs at: the one its file pins, or, for a pack that follows the channel, the
 * one `resolvePackVersion` gives on `channel` for the core that runs, as `rerail config install` resolved it. Throws,
 * naming the file that lists it, when there is none.
 */
async function publishedVersions(published: readonly PublishedPack[], declared: DeclaredPacks, { channel, registry }: ScanChannel): Promise<Map<PublishedPack, string>> {
  const core = runningCoreVersion();
  // Every lookup at once; a pack two files list follows the channel in both (`treeConfiguration`): one lookup.
  const following = new Map<string, Promise<ResolvedVersion>>();
  for (const pack of published) {
    if (pack.version === undefined && !following.has(pack.packageName)) following.set(pack.packageName, resolvePackVersion(pack, channel, core, registry, labelOf(declared, pack)));
  }
  const versions = new Map<PublishedPack, string>();
  for (const pack of published) {
    const found = pack.version === undefined ? await following.get(pack.packageName)! : { version: pack.version, from: null };
    if ("problem" in found) throw new Error(found.problem.message);
    versions.set(pack, found.version);
  }
  return versions;
}

/**
 * Installs `published` at their exact versions, `versions`, separately from the home's installed packs. Immutable
 * registry versions keep stable paths; mutable stores use `scratch`. No install script runs. Throws, naming each
 * pack and npm's reason, when npm cannot give them.
 */
async function installPublished(
  published: readonly PublishedPack[], versions: ReadonlyMap<PublishedPack, string>, scratch: string, declared: DeclaredPacks, storeOf: (home: string) => PackStore,
): Promise<Map<PublishedPack, string>> {
  if (published.length === 0) return new Map();
  // A pack two files list, at the one version they must agree on, is installed once.
  const specs = [...new Set(published.map(pack => `${pack.packageName}@${versions.get(pack)!}`))];
  let home: string;
  try {
    home = await installScanPacks(specs, scratch, storeOf);
  } catch (error) {
    const labels = [...new Set(published.map(pack => labelOf(declared, pack)))];
    const detail = error instanceof Error ? error.message : String(error);
    throw new Error(`${labels.join(" and ")} could not prepare ${specs.join(", ")} for the scan: ${detail}`, { cause: error });
  }
  const modules = join(installedPacksPrefix(home), "node_modules");
  return new Map(published.map(pack => [pack, join(modules, ...pack.packageName.split("/"))]));
}

/** The pack of `catalog` a declared pack loaded as, listed in the file `file`; undefined when it did not load. */
function loadedPack(catalog: RuleCatalog, entry: DeclaredPackDirectory, file: string): ScanPack | undefined {
  const { pack, checkoutPath } = entry;
  const found = [...catalog.packs.values()].find(candidate => pack.kind === "published"
    ? candidate.packageName === pack.packageName && candidate.localSource === undefined
    : candidate.localSource?.path === checkoutPath);
  if (found === undefined) return undefined;
  return {
    id: found.id,
    packageName: found.packageName,
    version: found.version,
    ...(pack.kind === "published" ? { from: "npm" as const, file } : { from: "repository" as const, file, path: pack.path }),
    ...(pack.folders === undefined ? {} : { folders: pack.folders }),
    ...(pack.config === undefined ? {} : { config: pack.config }),
  };
}

/** Checks every folder the declared packs name: in the working tree, or at `declared.at`. */
function checkDeclaredFolders(root: string, declared: DeclaredPacks): void {
  for (const pack of declared.packs) {
    if (declared.at === undefined) checkPackFolders(root, pack, labelOf(declared, pack));
    else checkPackFoldersAtCommit(declared.at, labelOf(declared, pack), pack);
  }
}

/**
 * The folder each declared pack is read from: a published pack installed separately from the home's packs; a
 * repository pack in the working tree, or written under `scratch` from `declared.at`.
 */
async function declaredPackDirectories(
  root: string, declared: DeclaredPacks, scratch: string, storeOf: (home: string) => PackStore, versions: ReadonlyMap<PublishedPack, string>,
): Promise<DeclaredPackDirectory[]> {
  const published = await installPublished(declared.packs.filter((pack): pack is PublishedPack => pack.kind === "published"), versions, scratch, declared, storeOf);
  const directories: DeclaredPackDirectory[] = [];
  for (const [index, pack] of declared.packs.entries()) {
    if (pack.kind === "published") {
      directories.push({ pack, directory: published.get(pack)! });
      continue;
    }
    const checkoutPath = join(root, ...pack.path.split("/"));
    const directory = declared.at === undefined
      ? repositoryPackDirectory(root, pack, labelOf(declared, pack))
      : repositoryPackAtCommit(declared.at, labelOf(declared, pack), pack, join(scratch, "repository-packs", String(index)));
    directories.push({ pack, directory, checkoutPath });
  }
  return directories;
}

/**
 * Why `catalog` left out the declared pack `entry`, or a rule document of it: of a folder of rules without
 * `pack.json` (`repositoryPackLayout`), or of a repository pack with one, whose rules are judged one by one. One line
 * per entry left out, naming the document.
 */
function leftOut(catalog: RuleCatalog, entry: DeclaredPackDirectory): string[] {
  const layout = entry.pack.kind === "repository" ? repositoryPackLayout(entry.directory) : { kind: "pack" as const };
  if (layout.kind === "pack") {
    const inside = `${entry.directory}${sep}`;
    return catalog.skipped
      .filter(left => left.path === entry.directory || (entry.pack.kind === "repository" && left.path.startsWith(inside)))
      .map(left => left.path === entry.directory ? left.reason : `${relative(entry.directory, left.path).split(sep).join("/")}: ${left.reason}`);
  }
  return catalog.skipped
    .filter(left => left.path === layout.rules || dirname(left.path) === layout.rules)
    .map(left => left.path === layout.rules ? left.reason : `${basename(left.path)}: ${left.reason}`);
}

/**
 * Each declared pack as `catalog` loaded it, beside its declaration. Throws, naming the file that lists each pack and
 * the pack, when one did not load, left a rule document out, or npm installed another version than the one listed or
 * resolved (`versions`).
 */
function loadedDeclaredPacks(
  catalog: RuleCatalog, directories: readonly DeclaredPackDirectory[], declared: DeclaredPacks, versions: ReadonlyMap<PublishedPack, string>,
): Array<{ pack: DeclaredPack; loaded: ScanPack }> {
  const problems = new Map<string, string[]>();
  const fail = (pack: DeclaredPack, problem: string): void => {
    const label = labelOf(declared, pack);
    problems.set(label, [...problems.get(label) ?? [], `${declaredPackLabel(pack)}: ${problem}`]);
  };
  const loaded: Array<{ pack: DeclaredPack; loaded: ScanPack }> = [];
  for (const entry of directories) {
    const found = loadedPack(catalog, entry, declared.fileOf.get(entry.pack) ?? declared.file);
    const left = leftOut(catalog, entry);
    if (found === undefined) fail(entry.pack, left[0] ?? "it did not load");
    else if (left.length > 0) fail(entry.pack, left.join("; "));
    else if (entry.pack.kind === "published" && found.version !== versions.get(entry.pack)) fail(entry.pack, `npm installed ${found.version ?? "no version"}`);
    else loaded.push({ pack: entry.pack, loaded: found });
  }
  if (problems.size > 0) throw new Error([...problems].map(([label, list]) => `${label} lists packs that do not run: ${list.join("; ")}`).join(". "));
  return loaded;
}

/**
 * The catalog of the packs `declared` lists, for a scan of the checkout at `root`: its repository packs read from the
 * working tree, or from `declared.at`; its published packs installed separately, a pack that follows the channel
 * at the version `following` gives for the core that runs. Every listed pack must load, at the version listed or
 * resolved: one that does not fails the scan, naming it and why. So does a `config` its rules do not declare or allow
 * (`declaredPackRuleConfigs`), and a pack that cannot run beside what the top level holds (`packConflicts`, against
 * the top level's `.rerail/rules/` in the same tree): a `PackConflictError`.
 */
export async function declaredScanPacks(
  root: string, declared: DeclaredPacks, scratch: string, storeOf: (home: string) => PackStore = npmPackStore,
  following: ScanChannel = { channel: DEFAULT_RERAIL_CHANNEL, registry: npmResolutionRegistry() },
): Promise<DeclaredScanPacks> {
  checkDeclaredFolders(root, declared);
  const versions = await publishedVersions(declared.packs.filter((pack): pack is PublishedPack => pack.kind === "published"), declared, following);
  const directories = await declaredPackDirectories(root, declared, scratch, storeOf, versions);
  const conflicts = packConflicts(declared, identifiedFromFiles(declared, directories), declared.fileOf.size === 0 ? new Map() : topLevelRuleIds(root, declared.at));
  if (conflicts.length > 0) throw new PackConflictError(conflicts.map(conflict => conflict.problem));
  const catalog = declaredPackCatalog(directories, pack => labelOf(declared, pack), { coreVersion: runningCoreVersion(), compile: true });
  const loaded = loadedDeclaredPacks(catalog, directories, declared, versions);
  // A pack two files list runs once, at each one's folders, with the one `config` they agree on (`treeConfiguration`).
  const attachments = new Map(loaded.flatMap(({ pack, loaded: { id } }) => packAttachmentFolders(pack).map(folder => [`${id}\0${folder}`, { packId: id, folder }] as const)));
  const ruleConfigs = new Map(loaded.flatMap(({ pack, loaded: { id } }) => declaredPackRuleConfigs(catalog, pack, id, labelOf(declared, pack))).map(config => [config.ruleId, config] as const));
  return {
    catalog,
    packs: loaded.map(({ loaded: pack }) => pack),
    attachments: [...attachments.values()],
    ruleConfigs: [...ruleConfigs.values()],
  };
}
