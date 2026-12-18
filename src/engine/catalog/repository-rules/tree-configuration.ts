/**
 * A tree's Rerail configuration (Decision 0800 §4): `.rerail/rerail.json`'s `core`, checked against the running Rerail,
 * and the packs the tree declares with the file they came from: the manifest's `packs`, or, when the manifest has no
 * `packs` key or there is none, the earlier `.rerail/packs.json`. Both files listing packs is refused: the pack list has
 * one definition. The working tree's configuration, or the one at a commit (`--rules-ref`). `rerail scan`, sessions,
 * set-up and `rerail config` read the pack list through here and nowhere else, so none can disagree about a commit.
 */
import { join } from "node:path";
import { loadNativeBinding, type NativeGitRevisionSource } from "../../native/native.js";
import { runningCoreVersion, satisfiesCoreRange } from "../rule-catalog.js";
import {
  checkPackFolders,
  declaredPackIdentity,
  declaredPackLabel,
  MAX_PACKS_FILE_BYTES,
  PACKS_FILE,
  PacksFileError,
  parsePacksFile,
  readPacksFile,
  repositoryPackDirectory,
  type DeclaredPack,
  type DeclaredPackDirectory,
  type DeclaredPackIdentity,
} from "../packs-file/packs-file.js";
import { entryBudget, listRulesFolderThrough, lstatOrMissing, readRuleFileText, TooManyRuleEntriesError } from "../rule-documents.js";
import { diskRuleFileReads, ruleFileReads } from "../watch/rule-file-reads.js";
import { compareDeterministicStrings, stableJsonText } from "../../stable-json.js";
import { MAX_RULE_DOCUMENT_BYTES, ruleFilesIn, ruleIdOfText, WORKTREE_RULES_FOLDER, worktreeRulesDirectory } from "../worktree-pack.js";
import {
  admitsCoreBeforeChannelFloor,
  channelFloorMessage,
  channelFloorUse,
  checkReferencedConfigurationText,
  checkRepositoryManifest,
  checkRepositoryManifestText,
  MAX_REPOSITORY_MANIFEST_BYTES,
  REPOSITORY_MANIFEST_FILE,
  REPOSITORY_MANIFEST_SIZE_LABEL,
  type RepositoryManifestCheck,
  type RerailChannel,
} from "./repository-manifest.js";

/** The commit `--rules-ref` names, and its tree as it is read: one resolution, which every read at the ref takes. */
export interface RulesRefTree {
  readonly ref: string;
  readonly commit: string;
  readonly source: NativeGitRevisionSource;
}

/**
 * The commit `ref` (`--rules-ref`) names in `root`, and its tree: resolved once, before anything is read at it. Throws,
 * with Git's reason, when `ref` names nothing, or names a tree and not a commit.
 */
export function resolveRulesRef(root: string, ref: string, invocation: string): RulesRefTree {
  let source: NativeGitRevisionSource;
  try {
    source = new (loadNativeBinding().GitRevisionSource)(root, ref, "rules-ref", invocation);
  } catch (error) {
    const detail = error instanceof Error ? error.message : String(error);
    throw new Error(`Cannot resolve --rules-ref ${ref} in ${root}. ${detail}`, { cause: error });
  }
  const commit = source.commit;
  if (!commit) throw new Error(`--rules-ref ${ref} resolved to tree ${source.tree}. This option requires a commit.`);
  return { ref, commit, source };
}

/** Git's modes of a regular file (not a symbolic link or a submodule). */
export const isRegularMode = (mode: number): boolean => mode === 0o100644 || mode === 0o100755;

/** Whether `path` is a folder in `source`'s tree: each part of it a tree, so a symbolic link on the way is none. */
export const isFolderAt = (source: NativeGitRevisionSource, path: string): boolean => source.pathStatus(`${path}/`).status === "selected";

/**
 * The packs a tree declares, and the files they came from. A pack a folder's own `.rerail/rerail.json` lists (Decision
 * 0800 §9) is given here as the top level sees it: its `path` and `folders` relative to the top level, its `folders`
 * the whole folder when the entry gives none.
 */
export interface DeclaredPacks {
  readonly packs: readonly DeclaredPack[];
  /** The top level's file that lists packs, relative to it: `.rerail/rerail.json` or `.rerail/packs.json`. */
  readonly file: string;
  /** How messages name that file: `file`, or `<ref>:<file>` at `--rules-ref`. */
  readonly label: string;
  /** For each pack a folder's own file lists, that file, relative to the top level; the others are `file`'s. */
  readonly fileOf: ReadonlyMap<DeclaredPack, string>;
  /** Every configuration file the packs were read from, relative to the top level, the top level's first. */
  readonly files: readonly string[];
  /** The tree at `--rules-ref` the files were read from, or undefined for the working tree. */
  readonly at?: RulesRefTree;
}

/** The file that lists `pack`, as messages name it: relative to the top level, after `<ref>:` at a ref. */
export function labelOf(declared: DeclaredPacks, pack: DeclaredPack): string {
  const file = declared.fileOf.get(pack) ?? declared.file;
  return declared.at === undefined ? file : `${declared.at.ref}:${file}`;
}

/** What makes a configuration invalid: the file it is in, relative to the top level, and what is wrong. */
export interface ConfigurationProblem {
  readonly file: string;
  readonly message: string;
}

/** The manifest's `core`, and whether the running Rerail is inside it. */
export interface TreeCore {
  readonly range: string;
  readonly running: string;
  readonly satisfied: boolean;
}

/** A referenced folder whose first or last rule changes which packs the configuration lists, and whether it held one. */
interface ReferencedRules {
  readonly rulesIn: string;
  readonly present: boolean;
}
/** What a configuration was read from: a path to stamp, or a referenced folder's rules. */
type ConfigurationInput = string | ReferencedRules;

export interface TreeConfiguration {
  /** The manifest's valid `core`; undefined without a manifest, or when its `core` cannot be read. */
  readonly core: TreeCore | undefined;
  /** The channel the manifest names (Decision 0807); undefined when it names none, has none, or cannot be read. */
  readonly channel?: RerailChannel;
  /** The packs the tree declares; undefined when it declares none in either file, or they cannot be read. */
  readonly packs: DeclaredPacks | undefined;
  /**
   * Why the configuration cannot be used. `manifest`: `.rerail/rerail.json` is refused (0797 §2's gate), and the packs
   * are then not read. `packs`: the pack list cannot be read.
   */
  readonly problem?: ConfigurationProblem & { readonly kind: "manifest" | "packs" };
  /**
   * Each referenced folder, its `.rerail`, the configuration file and whether its rules folder held a rule.
   * A session reads the configuration again when one changes, as it does for the top level's two files.
   */
  readonly watched: readonly ConfigurationInput[];
}

/** The entry for `file` (`.rerail/<name>`) in the tree `at` names; undefined when `.rerail` is no folder there or has no such entry. */
function entryAt(at: RulesRefTree, file: string): { mode: number } | undefined {
  const [folder, name] = [file.slice(0, file.lastIndexOf("/")), file.slice(file.lastIndexOf("/") + 1)];
  // Each part of the path is looked up in its own tree, so a symbolic link `.rerail` holds nothing, as it would be left
  // unread in a checkout.
  if (!isFolderAt(at.source, folder)) return undefined;
  return (at.source.readDirectory(folder) ?? []).find(found => found.name === name);
}

/** `.rerail/rerail.json` in the tree `at` names, checked as the working tree's is (`checkRepositoryManifest`). */
function manifestAtCommit(at: RulesRefTree, running: () => string | null): RepositoryManifestCheck {
  const label = `${at.ref}:${REPOSITORY_MANIFEST_FILE}`;
  const entry = entryAt(at, REPOSITORY_MANIFEST_FILE);
  if (entry === undefined) return { ok: true, manifest: undefined };
  if (!isRegularMode(entry.mode)) return { ok: false, path: label, reason: `${label} is not a regular file` };
  const read = at.source.readSourceChecked(REPOSITORY_MANIFEST_FILE, MAX_REPOSITORY_MANIFEST_BYTES);
  if (read.status === "too-large") return { ok: false, path: label, reason: `${label} is larger than ${REPOSITORY_MANIFEST_SIZE_LABEL}` };
  if (read.status === "absent") return { ok: true, manifest: undefined };
  return checkRepositoryManifestText(read.bytes.toString("utf8"), label, running(), label);
}

/** The packs `.rerail/packs.json` in the tree `at` names declares, or undefined when it has none. Throws `PacksFileError`. */
function packsFileAtCommit(at: RulesRefTree): DeclaredPack[] | undefined {
  const label = `${at.ref}:${PACKS_FILE}`;
  const entry = entryAt(at, PACKS_FILE);
  if (entry === undefined) return undefined;
  if (!isRegularMode(entry.mode)) throw new PacksFileError(`${label} is not a regular file`);
  const read = at.source.readSourceChecked(PACKS_FILE, MAX_PACKS_FILE_BYTES);
  if (read.status === "too-large") throw new PacksFileError(`${label} is larger than 1 MiB`);
  if (read.status === "absent") return undefined;
  return parsePacksFile(read.bytes.toString("utf8"), label);
}

/** Whether the working tree at `root` has anything at `.rerail/packs.json`, inside a `.rerail` that is a folder. */
function packsFileInWorkingTree(root: string): boolean {
  const reads = ruleFileReads();
  return lstatOrMissing(join(root, ".rerail"), reads)?.isDirectory() === true
    && lstatOrMissing(join(root, PACKS_FILE), reads) !== undefined;
}

/** What a referenced folder holds where its configuration should be. */
type ReferencedRead =
  | { readonly status: "ok"; readonly text: string }
  | { readonly status: "absent"; readonly packsFile: boolean }
  | { readonly status: "link" }
  | { readonly status: "refused"; readonly reason: string };

/**
 * How many configuration files one tree's configuration is read from, the top level's among them. At a ref, trees that
 * reuse one subtree under many names would otherwise make the walk through `configs` grow exponentially from a few
 * kilobytes of objects.
 */
export const MAX_CONFIGURATION_FILES = 256;

/** Whether `name`, in a folder of rules, is a rule document: what a folder's own `.rerail/rules/` is read for. */
const isRuleDocumentName = (name: string | null | undefined): boolean => typeof name === "string" && (name.endsWith(".json") || name.endsWith(".rerail"));

/** The message of `error`, whatever was thrown. */
const messageOf = (error: unknown): string => error instanceof Error ? error.message : String(error);

/** `<folder>/.rerail/rerail.json` in the working tree at `root`, every part of its path reached through no symbolic link. */
function referencedInWorkingTree(root: string, folder: string, label: string): ReferencedRead {
  const reads = ruleFileReads();
  let at = root;
  for (const segment of [...folder.split("/"), ".rerail"]) {
    at = join(at, segment);
    const info = lstatOrMissing(at, reads);
    if (info === undefined) return { status: "absent", packsFile: false };
    if (info.isSymbolicLink()) return { status: "link" };
    if (!info.isDirectory()) return { status: "absent", packsFile: false };
  }
  const path = join(at, "rerail.json");
  const file = lstatOrMissing(path, reads);
  if (file === undefined) return { status: "absent", packsFile: lstatOrMissing(join(at, "packs.json"), reads) !== undefined };
  if (file.isSymbolicLink()) return { status: "link" };
  if (!file.isFile()) return { status: "refused", reason: `${label} is not a regular file` };
  if (file.size > MAX_REPOSITORY_MANIFEST_BYTES) return { status: "refused", reason: `${label} is larger than ${REPOSITORY_MANIFEST_SIZE_LABEL}` };
  return { status: "ok", text: readRuleFileText(path, MAX_REPOSITORY_MANIFEST_BYTES) };
}

/**
 * Whether `<folder>/.rerail/rules` holds a rule document (`.json`, `.rerail`) in the working tree at `root`, or in the
 * tree `at` names: only then does the folder have rules of its own to run. The folder and its `.rerail` were reached
 * through no symbolic link; a link at `rules` is no folder either. A folder of more entries than a read lists counts as
 * holding rules, so loading it says why it is refused.
 */
function holdsOwnRules(root: string, at: RulesRefTree | undefined, folder: string): boolean {
  const rules = `${folder}/.rerail/rules`;
  if (at !== undefined) return isFolderAt(at.source, rules) && (at.source.readDirectory(rules) ?? []).some(entry => isRuleDocumentName(entry.name));
  const directory = join(root, ...rules.split("/"));
  const reads = ruleFileReads();
  if (lstatOrMissing(directory, reads)?.isDirectory() !== true) return false;
  try {
    return (listRulesFolderThrough(reads, directory, entryBudget()) ?? []).some(entry => isRuleDocumentName(entry.name));
  } catch (error) {
    if (error instanceof TooManyRuleEntriesError) return true;
    throw error;
  }
}

/**
 * The watch reports an edit inside `rules` on its listing, not on the directory entry in `.rerail`. Keep the answer
 * the configuration used and check the listing on reuse, even when the folder had no rules to stamp as a pack.
 */
export function referencedRulesStamp(root: string, input: ReferencedRules, recheck: boolean): string {
  try {
    const present = recheck ? holdsOwnRules(root, undefined, input.rulesIn) : input.present;
    return present ? "rules" : "empty";
  } catch {
    // Let the configuration reader report the error rather than reuse the last answer.
    return "unreadable";
  }
}

/** Git's mode of a symbolic link. */
const SYMLINK_MODE = 0o120000;

/**
 * `<folder>/.rerail/rerail.json` in the tree `at` names; a symbolic link on the way, or at the file, is one, as in a
 * working tree (`referencedInWorkingTree`).
 */
function referencedAtCommit(at: RulesRefTree, folder: string, label: string): ReferencedRead {
  if (at.source.pathStatus(`${folder}/.rerail/`).status === "symlink") return { status: "link" };
  const file = `${folder}/${REPOSITORY_MANIFEST_FILE}`;
  const entry = entryAt(at, file);
  if (entry === undefined) return { status: "absent", packsFile: entryAt(at, `${folder}/${PACKS_FILE}`) !== undefined };
  if (entry.mode === SYMLINK_MODE) return { status: "link" };
  if (!isRegularMode(entry.mode)) return { status: "refused", reason: `${label} is not a regular file` };
  const read = at.source.readSourceChecked(file, MAX_REPOSITORY_MANIFEST_BYTES);
  if (read.status === "too-large") return { status: "refused", reason: `${label} is larger than ${REPOSITORY_MANIFEST_SIZE_LABEL}` };
  if (read.status === "absent") return { status: "absent", packsFile: false };
  return { status: "ok", text: read.bytes.toString("utf8") };
}

/** `pack`, which the file of `folder` lists, as the top level sees it: its paths under `folder`, judging `folder` at most. */
function underFolder(pack: DeclaredPack, folder: string): DeclaredPack {
  const folders = pack.folders === undefined ? [folder] : pack.folders.map(inside => `${folder}/${inside}`);
  return pack.kind === "published" ? { ...pack, folders } : { ...pack, path: `${folder}/${pack.path}`, folders };
}

/** How messages tell a pack apart from the others: its package, or its folder. */
const packKey = (pack: DeclaredPack): string => pack.kind === "published" ? pack.packageName : `path:${pack.path}`;

/** What the folders a configuration references give, and the problem that stopped the read, naming its file. */
interface ReferencedConfigurations {
  readonly packs: DeclaredPack[];
  readonly fileOf: Map<DeclaredPack, string>;
  /** The packs that are a folder's own `.rerail/rules/`, which no entry lists. */
  readonly own: Set<DeclaredPack>;
  readonly files: string[];
  readonly watched: ConfigurationInput[];
  readonly problem?: ConfigurationProblem;
}

/**
 * The folders `configs` names, each with its own `.rerail/rerail.json` (Decision 0800 §9), read under the file `from`
 * (relative to the top level), with the folders each of those references in turn: their packs as the top level sees
 * them (`underFolder`), each folder's own `.rerail/rules/`, when it holds a rule document, as a pack judging that
 * folder, and the files read. Every path a folder's file names stays inside its folder. At most
 * {@link MAX_CONFIGURATION_FILES} files are read, the top level's among them. A folder is referenced once: one reached
 * again (`configs: ["web", "web/api"]` above a `web` that lists `api`) is a problem naming both files, as a folder
 * listed as a pack twice is, since its packs and its own rules would otherwise be listed twice. Returns
 * the problem that stops the read, naming its file; a file the system refuses to read is one too.
 */
function referencedConfigurations(root: string, at: RulesRefTree | undefined, configs: readonly string[], from: string): ReferencedConfigurations {
  const named = (file: string): string => at === undefined ? file : `${at.ref}:${file}`;
  const found: Omit<ReferencedConfigurations, "problem"> = { packs: [], fileOf: new Map(), own: new Set(), files: [], watched: [] };
  const stop = (problem: ConfigurationProblem): ReferencedConfigurations => ({ ...found, problem });
  const queue = configs.map(folder => ({ folder, from }));
  // Each folder referenced, with the file that referenced it first.
  const referencedBy = new Map<string, string>();
  // The top level's file is one of the files read.
  let reads = 1;
  for (let next = queue.shift(); next !== undefined; next = queue.shift()) {
    const { folder } = next;
    const file = `${folder}/${REPOSITORY_MANIFEST_FILE}`;
    const listing = `${named(next.from)} lists ${folder} in configs`;
    const earlier = referencedBy.get(folder);
    if (earlier !== undefined) {
      // One file never lists a folder twice (`configFolders`), so the two references are in two files.
      return stop({ file: next.from, message: `${listing}, and so does ${named(earlier)}: a folder's configuration is referenced from one place, so remove one of the references` });
    }
    referencedBy.set(folder, next.from);
    if (reads === MAX_CONFIGURATION_FILES) {
      return stop({ file: next.from, message: `${listing}, past the ${MAX_CONFIGURATION_FILES} configuration files Rerail reads for one repository, the top level's among them` });
    }
    reads += 1;
    found.watched.push(folder, `${folder}/.rerail`, file, `${folder}/.rerail/rules`);
    let read: ReferencedRead;
    try {
      read = at === undefined ? referencedInWorkingTree(root, folder, named(file)) : referencedAtCommit(at, folder, named(file));
    } catch (error) {
      return stop({ file, message: `${named(file)} cannot be read: ${messageOf(error)}` });
    }
    if (read.status === "link") return stop({ file: next.from, message: `${listing}, whose path goes through a symbolic link` });
    if (read.status === "absent") {
      const instead = read.packsFile ? `, only a .rerail/packs.json, which is read at the top level alone: a folder's configuration is its ${REPOSITORY_MANIFEST_FILE}` : "";
      return stop({ file: next.from, message: `${listing}, which holds no ${file}${instead}` });
    }
    if (read.status === "refused") return stop({ file, message: read.reason });
    const parsed = checkReferencedConfigurationText(read.text, named(file));
    if (!parsed.ok) return stop({ file, message: parsed.reason });
    found.files.push(file);
    const listed = parsed.configuration.packs.map(pack => underFolder(pack, folder));
    let ownRules: boolean;
    try {
      ownRules = holdsOwnRules(root, at, folder);
      found.watched.push({ rulesIn: folder, present: ownRules });
    } catch (error) {
      return stop({ file, message: `${named(`${folder}/.rerail/rules`)} cannot be read: ${messageOf(error)}` });
    }
    for (const pack of listed) {
      found.packs.push(pack);
      found.fileOf.set(pack, file);
    }
    // The folder's own rules, read as a folder of rules its file lists, judging that folder alone.
    if (ownRules) {
      const own: DeclaredPack = { kind: "repository", path: `${folder}/.rerail`, folders: [folder] };
      found.packs.push(own);
      found.fileOf.set(own, file);
      found.own.add(own);
    }
    queue.push(...parsed.configuration.configs.map(inside => ({ folder: `${folder}/${inside}`, from: file })));
  }
  return found;
}

/** The folders a pack is attached at, in one order, so two entries that judge the same folders compare equal. */
const attachedFolders = (pack: DeclaredPack): string => [...pack.folders ?? [""]].sort(compareDeterministicStrings).join("\0");

/**
 * `packs` with each folder's own rules (`own`) that an entry also lists as a `path` pack left out, as that entry's: the
 * documented `{ "path": "web/.rerail", "folders": ["web"] }` and `configs: ["web"]` are one pack. An entry that judges
 * other folders than the folder's own rules do cannot be the same pack, and is refused naming both.
 */
function withOwnRulesListed(
  packs: readonly DeclaredPack[], referenced: ReferencedConfigurations, rootFile: string, named: (file: string) => string,
): { packs: DeclaredPack[]; problem?: ConfigurationProblem } {
  const kept: DeclaredPack[] = [];
  for (const pack of packs) {
    // Another folder's own rules are never the entry: each folder is read once, so its own rules are one pack.
    const entry = referenced.own.has(pack) && pack.kind === "repository"
      ? packs.find(other => other !== pack && !referenced.own.has(other) && other.kind === "repository" && other.path === pack.path)
      : undefined;
    if (entry === undefined) {
      kept.push(pack);
      continue;
    }
    if (attachedFolders(entry) === attachedFolders(pack)) continue;
    const entryFile = referenced.fileOf.get(entry) ?? rootFile;
    const folder = pack.folders![0]!;
    const judging = entry.folders === undefined ? "the whole repository" : entry.folders.join(", ");
    return {
      packs: kept,
      problem: {
        file: entryFile,
        message: `${named(entryFile)} lists ${declaredPackLabel(pack)} as a pack judging ${judging}, and it is ${folder}'s own rules, which ${named(referenced.fileOf.get(pack)!)} runs judging ${folder} alone: give the entry "folders": ["${folder}"], or remove it`,
      },
    };
  }
  return { packs: kept };
}

/**
 * Why `packs` cannot all run, naming the two files that list one pack: a published pack at two versions or with two
 * `config`s (one version, and one set of options, per pack), or one folder listed as a pack twice.
 */
function listedTwice(packs: readonly DeclaredPack[], fileOf: ReadonlyMap<DeclaredPack, string>, rootFile: string, named: (file: string) => string): ConfigurationProblem | undefined {
  const first = new Map<string, DeclaredPack>();
  for (const pack of packs) {
    const earlier = first.get(packKey(pack));
    if (earlier === undefined) {
      first.set(packKey(pack), pack);
      continue;
    }
    const [one, other] = [fileOf.get(earlier) ?? rootFile, fileOf.get(pack) ?? rootFile];
    const both = `${named(one)} and ${named(other)}`;
    if (pack.kind === "repository" || earlier.kind === "repository") {
      return { file: other, message: `${both} both list the folder ${declaredPackLabel(pack)} as a pack: list it in one of them` };
    }
    if (earlier.kind === "published" && earlier.version !== pack.version) {
      const at = (version: string | undefined): string => version ?? "the channel's version";
      return { file: other, message: `${both} list ${pack.packageName} at ${at(earlier.version)} and ${at(pack.version)}: a pack runs at one version, so list the same one in both` };
    }
    if (stableJsonText(earlier.config ?? null) !== stableJsonText(pack.config ?? null)) {
      return { file: other, message: `${both} set different config for ${pack.packageName}: a pack runs with one set of options, so set the same config in both, or none` };
    }
  }
  return undefined;
}

/** How `treeConfiguration` reads a tree. */
export interface TreeConfigurationOptions {
  /**
   * Read the configuration whichever Rerail runs, as `rerail config resolve` does: a `core` that leaves the running
   * Rerail out is reported (`satisfied: false`), not a problem, and the rest of the file is read.
   */
  readonly anyCore?: boolean;
}

/**
 * The configuration of the working tree at `root`, or of the tree `at` names (`--rules-ref`). `coreVersion` is the
 * running Rerail's; `runningCoreVersion()` when undefined, read only when the tree has a manifest.
 */
export function treeConfiguration(root: string, at?: RulesRefTree, coreVersion?: string, { anyCore = false }: TreeConfigurationOptions = {}): TreeConfiguration {
  let resolved = coreVersion;
  const running = (): string => resolved ??= runningCoreVersion();
  const manifestFile = at === undefined ? REPOSITORY_MANIFEST_FILE : `${at.ref}:${REPOSITORY_MANIFEST_FILE}`;
  const packsFile = at === undefined ? PACKS_FILE : `${at.ref}:${PACKS_FILE}`;
  const gate = anyCore ? null : coreVersion;
  const manifest = at === undefined ? checkRepositoryManifest(root, gate) : manifestAtCommit(at, () => anyCore ? null : running());
  if (!manifest.ok) {
    const range = manifest.unsatisfiedCore?.range ?? manifest.core;
    const satisfied = manifest.unsatisfiedCore === undefined && (!anyCore || range === undefined || satisfiesCoreRange(running(), range));
    const core = range === undefined ? undefined : { range, running: manifest.unsatisfiedCore?.current ?? running(), satisfied };
    return { core, packs: undefined, problem: { kind: "manifest", file: REPOSITORY_MANIFEST_FILE, message: manifest.reason }, watched: [] };
  }
  const core = manifest.manifest === undefined
    ? undefined
    : { range: manifest.manifest.core, running: running(), satisfied: !anyCore || satisfiesCoreRange(running(), manifest.manifest.core) };
  const channel = manifest.manifest?.channel;
  const withChannel = <T extends object>(value: T): T & { channel?: RerailChannel } => channel === undefined ? value : { ...value, channel };
  const listed = manifest.manifest?.packs;
  let packs: readonly DeclaredPack[] | undefined = listed;
  let file = REPOSITORY_MANIFEST_FILE;
  if (listed !== undefined) {
    if (at === undefined ? packsFileInWorkingTree(root) : entryAt(at, PACKS_FILE) !== undefined) {
      return withChannel({ core, packs: undefined, problem: { kind: "packs" as const, file: PACKS_FILE, message: packsListedTwiceMessage(manifestFile, packsFile) }, watched: [] });
    }
  } else {
    try {
      packs = at === undefined ? readPacksFile(root, ruleFileReads()) : packsFileAtCommit(at);
    } catch (error) {
      // Any failure to read the file, the file system's too, leaves its packs out, with why.
      return withChannel({ core, packs: undefined, problem: { kind: "packs" as const, file: PACKS_FILE, message: messageOf(error) }, watched: [] });
    }
    if (packs !== undefined) file = PACKS_FILE;
  }
  const ref = at === undefined ? {} : { at };
  const label = at === undefined ? file : `${at.ref}:${file}`;
  const configs = manifest.manifest?.configs ?? [];
  if (configs.length === 0) return withChannel({ core, packs: packs === undefined ? undefined : { packs, file, label, fileOf: new Map(), files: [file], ...ref }, watched: [] });
  const { referenced, merged, problem } = withReferenced(root, at, configs, packs ?? [], file, core?.range);
  if (problem !== undefined) return withChannel({ core, packs: undefined, problem: { kind: "packs" as const, ...problem }, watched: referenced.watched });
  const files = [...new Set([file, REPOSITORY_MANIFEST_FILE, ...referenced.files])];
  return withChannel({ core, packs: { packs: merged, file, label, fileOf: referenced.fileOf, files, ...ref }, watched: referenced.watched });
}

/**
 * The folders `configs` references (Decision 0800 §9), read under the top level's `packs` (listed in `file`) and its
 * `core` range `range`: what they give, the packs of every file together, and the first problem of reading them beside
 * one another, naming its file.
 */
function withReferenced(
  root: string, at: RulesRefTree | undefined, configs: readonly string[], packs: readonly DeclaredPack[], file: string, range: string | undefined,
): { referenced: ReferencedConfigurations; merged: DeclaredPack[]; problem?: ConfigurationProblem } {
  const referenced = referencedConfigurations(root, at, configs, REPOSITORY_MANIFEST_FILE);
  if (referenced.problem !== undefined) return { referenced, merged: [], problem: referenced.problem };
  const named = (name: string): string => at === undefined ? name : `${at.ref}:${name}`;
  const merged = withOwnRulesListed([...packs, ...referenced.packs], referenced, file, named);
  const problem = merged.problem ?? listedTwice(merged.packs, referenced.fileOf, file, named) ?? referencedBeforeChannelFloor(referenced, range, named);
  return { referenced, merged: merged.packs, ...(problem === undefined ? {} : { problem }) };
}

/** Why a tree whose `manifestFile` lists packs is refused while `packsFile` is there too. */
export function packsListedTwiceMessage(manifestFile: string = REPOSITORY_MANIFEST_FILE, packsFile: string = PACKS_FILE): string {
  return `${manifestFile} lists packs, and so does ${packsFile}: a repository lists its packs in one file. Remove ${packsFile}, or "packs" from ${manifestFile}; when both list the same packs, rerail config migrate removes ${packsFile}.`;
}

/**
 * Why the folders a top-level `.rerail/rerail.json` in the working tree at `root` would reference (`configs`) cannot be
 * read beside the `packs` it would list under its `core`, as `treeConfiguration` reads them: for a command that writes
 * that file (`rerail config migrate`) and checks the result before it does. Undefined when they can.
 */
export function referencedConfigurationProblem(root: string, configs: readonly string[], packs: readonly DeclaredPack[], core: string): ConfigurationProblem | undefined {
  return configs.length === 0 ? undefined : withReferenced(root, undefined, configs, packs, REPOSITORY_MANIFEST_FILE, core).problem;
}

/**
 * A pack a referenced folder's file lists without `version` under a top-level `core`, `range`, that admits a release
 * before the channel floor (Decision 0807): one would refuse the entry, so the top level's `core` must exclude it.
 */
function referencedBeforeChannelFloor(referenced: ReferencedConfigurations, range: string | undefined, named: (file: string) => string): ConfigurationProblem | undefined {
  if (range === undefined || !admitsCoreBeforeChannelFloor(range)) return undefined;
  for (const pack of referenced.packs) {
    const uses = channelFloorUse(undefined, [pack]);
    if (uses === undefined) continue;
    const file = referenced.fileOf.get(pack)!;
    return { file, message: channelFloorMessage(`${named(file)}, which ${named(REPOSITORY_MANIFEST_FILE)} references,`, range, uses) };
  }
  return undefined;
}

/**
 * The id each rule document directly in the top level's `.rerail/rules/` names (`ruleIdOfText`), with the file that
 * names it first, relative to the top level: in the working tree at `root`, or in the tree `at` names. A file that
 * cannot be read or parsed names none: loading it says why. A symbolic link is never followed.
 */
export function topLevelRuleIds(root: string, at?: RulesRefTree): ReadonlyMap<string, string> {
  const ids = new Map<string, string>();
  const add = (name: string, text: () => string | undefined): void => {
    let id: string | null | undefined;
    try {
      const read = text();
      id = read === undefined ? undefined : ruleIdOfText(name, read);
    } catch {
      return;
    }
    if (typeof id === "string" && !ids.has(id)) ids.set(id, `${WORKTREE_RULES_FOLDER}/${name}`);
  };
  if (at !== undefined) {
    if (!isFolderAt(at.source, WORKTREE_RULES_FOLDER)) return ids;
    const entries = (at.source.readDirectory(WORKTREE_RULES_FOLDER) ?? []).flatMap(entry => isRuleDocumentName(entry.name) && isRegularMode(entry.mode) ? [entry.name!] : []);
    for (const name of entries.sort(compareDeterministicStrings)) {
      add(name, () => {
        const read = at.source.readSourceChecked(`${WORKTREE_RULES_FOLDER}/${name}`, MAX_RULE_DOCUMENT_BYTES);
        return read.status === "ok" ? read.bytes.toString("utf8") : undefined;
      });
    }
    return ids;
  }
  if (lstatOrMissing(join(root, ".rerail"), diskRuleFileReads())?.isDirectory() !== true) return ids;
  for (const file of ruleFilesIn(worktreeRulesDirectory(root)) ?? []) {
    if (file.regular) add(file.name, () => readRuleFileText(file.path));
  }
  return ids;
}

/** A declared pack that cannot run beside the others, and why, naming the file that lists it. */
export interface PackConflict {
  readonly pack: DeclaredPack;
  readonly problem: ConfigurationProblem;
}

/** The packs a scan cannot run beside the top level's (`packConflicts`); its message is theirs, one after another. */
export class PackConflictError extends PacksFileError {
  constructor(readonly problems: readonly ConfigurationProblem[]) {
    super(problems.map(problem => problem.message).join(". "));
  }
}

/** A declared pack, with the pack id and rule ids it brings in. */
export interface IdentifiedPack {
  readonly pack: DeclaredPack;
  readonly identity: DeclaredPackIdentity;
}

/** Each of `directories`, the packs `declared` lists, identified from its files before it loads (`declaredPackIdentity`). */
export function identifiedFromFiles(declared: DeclaredPacks, directories: readonly DeclaredPackDirectory[]): IdentifiedPack[] {
  const references = declared.fileOf.size > 0;
  return directories.map(entry => ({ pack: entry.pack, identity: declaredPackIdentity(entry, references) }));
}

/**
 * The declared packs in `entries`, in the order `declared` lists them, that cannot run beside what the top level
 * already holds (Decision 0800 §9), each with why. A scan identifies each from its files (`identifiedFromFiles`); a
 * session identifies a published pack by the one installed. The top level wins:
 * - two packs of different entries with one id (`a/b/.rerail` and `a-b/.rerail` are both `a-b-rerail`) cannot both
 *   run: the later is refused, naming both;
 * - a pack a referenced folder's file brings in, with a rule whose id the top level's `.rerail/rules/` (`topRules`,
 *   `topLevelRuleIds`), a pack the top level's file lists, or a pack an earlier-referenced file brings in already
 *   holds, is refused naming its file, the rule and what holds it: one rule id is one rule across the top level and
 *   every folder it references, so a folder cannot turn off a rule of the top level's by reusing its id.
 * A pack two files list (one version, one `config`, `treeConfiguration`) is one pack, and is not refused against
 * itself. Packs the top level alone lists keep their order of loading, as before.
 */
export function packConflicts(declared: DeclaredPacks, entries: readonly IdentifiedPack[], topRules: ReadonlyMap<string, string>): PackConflict[] {
  const named = (file: string): string => declared.at === undefined ? file : `${declared.at.ref}:${file}`;
  const fileOf = (pack: DeclaredPack): string => declared.fileOf.get(pack) ?? declared.file;
  const listing = (pack: DeclaredPack): string => `${declaredPackLabel(pack)} (listed in ${named(fileOf(pack))})`;
  const packHolder = new Map<string, DeclaredPack>();
  const ruleHolder = new Map<string, { readonly key?: string; readonly holder: string }>(
    [...topRules].map(([id, file]) => [id, { holder: `the top level's ${named(file)}` }] as const),
  );
  const conflicts: PackConflict[] = [];
  for (const { pack, identity } of entries) {
    const file = fileOf(pack);
    const holder = identity.id === undefined ? undefined : packHolder.get(identity.id);
    if (holder !== undefined && packKey(holder) !== packKey(pack)) {
      conflicts.push({ pack, problem: { file, message: `${named(file)} lists ${declaredPackLabel(pack)}, whose pack id ${identity.id} is also the id of ${listing(holder)}: two packs cannot have one id, so rename one of them` } });
      continue;
    }
    if (identity.id !== undefined && holder === undefined) packHolder.set(identity.id, pack);
    const taken = declared.fileOf.has(pack)
      ? identity.ruleIds.find(id => ruleHolder.has(id) && ruleHolder.get(id)!.key !== packKey(pack))
      : undefined;
    if (taken !== undefined) {
      const message = `${named(file)} brings in the rule ${taken} (in ${declaredPackLabel(pack)}), which ${ruleHolder.get(taken)!.holder} already holds: a rule id names one rule across the top level and every folder it references, so rename one of them`;
      conflicts.push({ pack, problem: { file, message } });
      continue;
    }
    for (const id of identity.ruleIds) if (!ruleHolder.has(id)) ruleHolder.set(id, { key: packKey(pack), holder: listing(pack) });
  }
  return conflicts;
}

/**
 * Checks that every folder `pack` names is a folder at the tree `at` names: each part of its path a tree, so a symbolic
 * link on the way (a blob) or a missing folder is refused, as in a working tree. `label` names the file that lists it.
 */
export function checkPackFoldersAtCommit(at: RulesRefTree, label: string, pack: DeclaredPack): void {
  for (const folder of pack.folders ?? []) {
    if (!isFolderAt(at.source, folder)) throw new PacksFileError(`${label} lists the folder ${folder} for ${declaredPackLabel(pack)}, which is not a folder at that commit`);
  }
}

/**
 * Why the folders `declared` names cannot be used, one message each: a `folders` entry or a repository pack's `path`
 * that is not a folder of its tree reached through no symbolic link, and, in a working tree, a repository pack's
 * folder that holds what a pack is never read from (`repositoryPackDirectory`). What only loading the packs can tell
 * is left to a scan or a session. Each names the file that lists the pack.
 */
export function declaredFolderProblems(root: string, declared: DeclaredPacks): ConfigurationProblem[] {
  const problems: ConfigurationProblem[] = [];
  const { at } = declared;
  for (const pack of declared.packs) {
    const label = labelOf(declared, pack);
    const check = (run: () => unknown): void => {
      try {
        run();
      } catch (error) {
        if (!(error instanceof PacksFileError)) throw error;
        problems.push({ file: declared.fileOf.get(pack) ?? declared.file, message: error.message });
      }
    };
    check(() => at === undefined ? checkPackFolders(root, pack, label) : checkPackFoldersAtCommit(at, label, pack));
    if (pack.kind !== "repository") continue;
    check(() => {
      if (at === undefined) return repositoryPackDirectory(root, pack, label);
      if (!isFolderAt(at.source, pack.path)) throw new PacksFileError(`${label} lists ${pack.path}, which is not a folder at that commit`);
      return undefined;
    });
  }
  return problems;
}
