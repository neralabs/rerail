/**
 * A tree's Rerail configuration (Decision 0800 §4): `.rerail/rerail.json`'s `core`, checked against the running Rerail,
 * and the packs the tree declares with the file they came from: the manifest's `packs`, or, when the manifest has no
 * `packs` key or there is none, the earlier `.rerail/packs.json`. Both files listing packs is refused: the pack list has
 * one definition. The working tree's configuration, or the one at a commit (`--rules-ref`). `rerail scan`, sessions,
 * set-up and `rerail config` read the pack list through here and nowhere else, so none can disagree about a commit.
 */
import { lstatSync } from "node:fs";
import { join } from "node:path";
import { loadNativeBinding, type NativeGitRevisionSource } from "../../native/native.js";
import { activeCoreVersion } from "../rule-catalog.js";
import {
  checkPackFolders,
  declaredPackLabel,
  MAX_PACKS_FILE_BYTES,
  PACKS_FILE,
  PacksFileError,
  parsePacksFile,
  readPacksFile,
  repositoryPackDirectory,
  type DeclaredPack,
} from "../packs-file/packs-file.js";
import { readRuleFileText } from "../rule-documents.js";
import { stableJsonText } from "../../stable-json.js";
import {
  checkReferencedConfigurationText,
  checkRepositoryManifest,
  checkRepositoryManifestText,
  MAX_REPOSITORY_MANIFEST_BYTES,
  REPOSITORY_MANIFEST_FILE,
  REPOSITORY_MANIFEST_SIZE_LABEL,
  type RepositoryManifestCheck,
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

export interface TreeConfiguration {
  /** The manifest's valid `core`; undefined without a manifest, or when its `core` cannot be read. */
  readonly core: TreeCore | undefined;
  /** The packs the tree declares; undefined when it declares none in either file, or they cannot be read. */
  readonly packs: DeclaredPacks | undefined;
  /**
   * Why the configuration cannot be used. `manifest`: `.rerail/rerail.json` is refused (0797 §2's gate), and the packs
   * are then not read. `packs`: the pack list cannot be read.
   */
  readonly problem?: ConfigurationProblem & { readonly kind: "manifest" | "packs" };
  /**
   * The paths, relative to the top level, of what a folder's configuration was read from or looked for (each referenced
   * folder, its `.rerail`, its `.rerail/rerail.json` and its `.rerail/rules`): a session reads the configuration again
   * when one of them changes, as it does for the top level's two files.
   */
  readonly watched: readonly string[];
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
function manifestAtCommit(at: RulesRefTree, running: () => string): RepositoryManifestCheck {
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
  return lstatSync(join(root, ".rerail"), { throwIfNoEntry: false })?.isDirectory() === true
    && lstatSync(join(root, PACKS_FILE), { throwIfNoEntry: false }) !== undefined;
}

/** What a referenced folder holds where its configuration should be. */
type ReferencedRead =
  | { readonly status: "ok"; readonly text: string }
  | { readonly status: "absent"; readonly packsFile: boolean }
  | { readonly status: "link" }
  | { readonly status: "refused"; readonly reason: string };

/** `<folder>/.rerail/rerail.json` in the working tree at `root`, every part of its path reached through no symbolic link. */
function referencedInWorkingTree(root: string, folder: string, label: string): ReferencedRead {
  let at = root;
  for (const segment of [...folder.split("/"), ".rerail"]) {
    at = join(at, segment);
    const info = lstatSync(at, { throwIfNoEntry: false });
    if (info === undefined) return { status: "absent", packsFile: false };
    if (info.isSymbolicLink()) return { status: "link" };
    if (!info.isDirectory()) return { status: "absent", packsFile: false };
  }
  const path = join(at, "rerail.json");
  const file = lstatSync(path, { throwIfNoEntry: false });
  if (file === undefined) return { status: "absent", packsFile: lstatSync(join(at, "packs.json"), { throwIfNoEntry: false }) !== undefined };
  if (!file.isFile()) return { status: "refused", reason: `${label} is not a regular file` };
  if (file.size > MAX_REPOSITORY_MANIFEST_BYTES) return { status: "refused", reason: `${label} is larger than ${REPOSITORY_MANIFEST_SIZE_LABEL}` };
  return { status: "ok", text: readRuleFileText(path, MAX_REPOSITORY_MANIFEST_BYTES) };
}

/** `<folder>/.rerail/rerail.json` in the tree `at` names; a symbolic link on the way is no folder there. */
function referencedAtCommit(at: RulesRefTree, folder: string, label: string): ReferencedRead {
  const file = `${folder}/${REPOSITORY_MANIFEST_FILE}`;
  const entry = entryAt(at, file);
  if (entry === undefined) return { status: "absent", packsFile: entryAt(at, `${folder}/${PACKS_FILE}`) !== undefined };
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

/**
 * The folders `configs` names, each with its own `.rerail/rerail.json` (Decision 0800 §9), read under the file `from`
 * (relative to the top level), with the folders each of those references in turn: their packs as the top level sees
 * them (`underFolder`), each folder's own `.rerail/rules/` as a pack judging that folder, and the files read. Every
 * path a folder's file names stays inside its folder. Returns the problem that stops the read, naming its file.
 */
function referencedConfigurations(
  root: string, at: RulesRefTree | undefined, configs: readonly string[], from: string,
): { packs: DeclaredPack[]; fileOf: Map<DeclaredPack, string>; files: string[]; watched: string[]; problem?: ConfigurationProblem } {
  const named = (file: string): string => at === undefined ? file : `${at.ref}:${file}`;
  const packs: DeclaredPack[] = [];
  const fileOf = new Map<DeclaredPack, string>();
  const files: string[] = [];
  const watched: string[] = [];
  const queue = configs.map(folder => ({ folder, from }));
  for (let next = queue.shift(); next !== undefined; next = queue.shift()) {
    const { folder } = next;
    const file = `${folder}/${REPOSITORY_MANIFEST_FILE}`;
    const listing = `${named(next.from)} lists ${folder} in configs`;
    watched.push(folder, `${folder}/.rerail`, file, `${folder}/.rerail/rules`);
    const read = at === undefined ? referencedInWorkingTree(root, folder, named(file)) : referencedAtCommit(at, folder, named(file));
    if (read.status === "link") return { packs, fileOf, files, watched, problem: { file: next.from, message: `${listing}, whose path goes through a symbolic link` } };
    if (read.status === "absent") {
      const instead = read.packsFile ? `, only a .rerail/packs.json, which is read at the top level alone: a folder's configuration is its ${REPOSITORY_MANIFEST_FILE}` : "";
      return { packs, fileOf, files, watched, problem: { file: next.from, message: `${listing}, which holds no ${file}${instead}` } };
    }
    if (read.status === "refused") return { packs, fileOf, files, watched, problem: { file, message: read.reason } };
    const parsed = checkReferencedConfigurationText(read.text, named(file));
    if (!parsed.ok) return { packs, fileOf, files, watched, problem: { file, message: parsed.reason } };
    files.push(file);
    const own = parsed.configuration.packs.map(pack => underFolder(pack, folder));
    // The folder and its `.rerail` were reached through no symbolic link; a link at `rules` is no folder either.
    const rules = `${folder}/.rerail/rules`;
    const hasRules = at === undefined ? lstatSync(join(root, ...rules.split("/")), { throwIfNoEntry: false })?.isDirectory() === true : isFolderAt(at.source, rules);
    // The folder's own rules, read as a folder of rules its file lists, judging that folder alone.
    if (hasRules) own.push({ kind: "repository", path: `${folder}/.rerail`, folders: [folder] });
    for (const pack of own) {
      packs.push(pack);
      fileOf.set(pack, file);
    }
    queue.push(...parsed.configuration.configs.map(inside => ({ folder: `${folder}/${inside}`, from: file })));
  }
  return { packs, fileOf, files, watched };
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
      return { file: other, message: `${both} list ${pack.packageName} at ${earlier.version} and ${pack.version}: a pack runs at one version, so list the same one in both` };
    }
    if (stableJsonText(earlier.config ?? null) !== stableJsonText(pack.config ?? null)) {
      return { file: other, message: `${both} set different config for ${pack.packageName}: a pack runs with one set of options, so set the same config in both, or none` };
    }
  }
  return undefined;
}

/**
 * The configuration of the working tree at `root`, or of the tree `at` names (`--rules-ref`). `coreVersion` is the
 * running Rerail's; `activeCoreVersion()` when undefined, read only when the tree has a manifest.
 */
export function treeConfiguration(root: string, at?: RulesRefTree, coreVersion?: string): TreeConfiguration {
  let resolved = coreVersion;
  const running = (): string => resolved ??= activeCoreVersion();
  const manifestFile = at === undefined ? REPOSITORY_MANIFEST_FILE : `${at.ref}:${REPOSITORY_MANIFEST_FILE}`;
  const packsFile = at === undefined ? PACKS_FILE : `${at.ref}:${PACKS_FILE}`;
  const manifest = at === undefined ? checkRepositoryManifest(root, coreVersion) : manifestAtCommit(at, running);
  if (!manifest.ok) {
    const range = manifest.unsatisfiedCore?.range ?? manifest.core;
    const core = range === undefined ? undefined : { range, running: manifest.unsatisfiedCore?.current ?? running(), satisfied: manifest.unsatisfiedCore === undefined };
    return { core, packs: undefined, problem: { kind: "manifest", file: REPOSITORY_MANIFEST_FILE, message: manifest.reason }, watched: [] };
  }
  const core = manifest.manifest === undefined ? undefined : { range: manifest.manifest.core, running: running(), satisfied: true };
  const listed = manifest.manifest?.packs;
  let packs: readonly DeclaredPack[] | undefined = listed;
  let file = REPOSITORY_MANIFEST_FILE;
  if (listed !== undefined) {
    if (at === undefined ? packsFileInWorkingTree(root) : entryAt(at, PACKS_FILE) !== undefined) {
      const message = `${manifestFile} lists packs, and so does ${packsFile}: a repository lists its packs in one file. Remove ${packsFile}, or "packs" from ${manifestFile}.`;
      return { core, packs: undefined, problem: { kind: "packs", file: PACKS_FILE, message }, watched: [] };
    }
  } else {
    try {
      packs = at === undefined ? readPacksFile(root) : packsFileAtCommit(at);
    } catch (error) {
      // Any failure to read the file, the file system's too, leaves its packs out, with why.
      return { core, packs: undefined, problem: { kind: "packs", file: PACKS_FILE, message: error instanceof Error ? error.message : String(error) }, watched: [] };
    }
    if (packs !== undefined) file = PACKS_FILE;
  }
  const ref = at === undefined ? {} : { at };
  const label = at === undefined ? file : `${at.ref}:${file}`;
  const configs = manifest.manifest?.configs ?? [];
  if (configs.length === 0) return { core, packs: packs === undefined ? undefined : { packs, file, label, fileOf: new Map(), files: [file], ...ref }, watched: [] };
  const referenced = referencedConfigurations(root, at, configs, REPOSITORY_MANIFEST_FILE);
  const problem = referenced.problem ?? listedTwice([...packs ?? [], ...referenced.packs], referenced.fileOf, file, name => at === undefined ? name : `${at.ref}:${name}`);
  if (problem !== undefined) return { core, packs: undefined, problem: { kind: "packs", ...problem }, watched: referenced.watched };
  const files = [...new Set([file, REPOSITORY_MANIFEST_FILE, ...referenced.files])];
  return { core, packs: { packs: [...packs ?? [], ...referenced.packs], file, label, fileOf: referenced.fileOf, files, ...ref }, watched: referenced.watched };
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
