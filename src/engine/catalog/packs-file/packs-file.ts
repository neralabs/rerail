/**
 * The rule packs a repository enables, declared in the repository so every machine that scans a commit runs the same
 * packs (docs/repository-packs.md): the entries of `.rerail/rerail.json`'s `packs`, or of the earlier
 * `.rerail/packs.json` (`rerail.packs/1`), read alike (`parseDeclaredPacks`). A published pack is named by its id or
 * package name at one exact version; a pack kept in the repository by its folder, relative to the repository's root.
 * Either may name the folders it judges (`folders`); without them it judges the whole repository. Either may set
 * option values for its rules (`config`, resolved by `pack-config.ts`). Reading the file only says which packs, where
 * and with which options: fetching them is the caller's.
 */
import { join } from "node:path";
import semver from "semver";
import { z } from "zod";
import { parseJsonWithoutDuplicateKeys } from "../../json-duplicate-keys.js";
import type { RuleCatalog, RuleConfig } from "../repository-model.js";
import { readRuleCatalog } from "../rule-catalog.js";
import { folderPackCatalog, ruleFilesIn, ruleIdOfText, WORKTREE_PACK_ID, type FolderPackIdentity } from "../worktree-pack.js";
import { packIdOfPackage, rulePackPackageOf, unreadablePackEntry, type RulePackLocalSource } from "../rule-packs.js";
import {
  entryBudget,
  listRulesFolderThrough,
  lstatOrMissing,
  readRuleFileText,
  TooManyRuleEntriesError,
  unreadableEntryAt,
  type UnreadableEntry,
} from "../rule-documents.js";
import { diskRuleFileReads, type RuleFileReads } from "../watch/rule-file-reads.js";

/** The earlier file a repository declares its packs in, relative to its top level; `.rerail/rerail.json` is the other. */
export const PACKS_FILE = ".rerail/packs.json";
/**
 * The `schema` the file must carry: the shape repositories already commit, so `folders` and `config` stay optional in
 * it. A key added to it stays optional and leaves a file without it meaning what it did (docs/repository-packs.md).
 */
export const PACKS_FILE_SCHEMA = "rerail.packs/1";
/** A packs file larger than this is refused unread, as a rule document that large is. */
export const MAX_PACKS_FILE_BYTES = 1024 * 1024;

/**
 * What either kind of entry may add. `folders`: where the pack judges, each relative to the repository's top level
 * with `/` separators, as rule attachments name folders; undefined for the whole repository. `config`: option name →
 * value, for every rule of the pack that declares the option; undefined for the rules' defaults.
 */
interface DeclaredPackFields {
  readonly folders?: readonly string[];
  readonly config?: RuleConfig;
}

/**
 * A pack published to npm, at one exact version, or following the repository's channel: `version` undefined, the
 * version `resolveConfiguration` picks for the core that runs (Decision 0807). Only `.rerail/rerail.json` and the files
 * it references list a pack without a version.
 */
export interface PublishedPack extends DeclaredPackFields {
  readonly kind: "published";
  readonly packageName: string;
  readonly id: string;
  readonly version?: string;
}

/**
 * A pack kept in the repository: `path` is its folder, relative to the repository's top level, with `/` separators. A
 * folder with `pack.json` is the pack that file says; a folder without one is its rule documents, in its `rules/` or
 * directly in it, as the pack `folderPackId(path)`.
 */
export interface RepositoryPack extends DeclaredPackFields {
  readonly kind: "repository";
  readonly path: string;
}

/**
 * The id a folder of rules without `pack.json` takes as a pack: its path in lowercase, each run of characters other
 * than letters and digits a dash, and `pack-` before one that would not start with a letter
 * (`platform-clients-react/.rerail` → `platform-clients-react-rerail`). Never `worktree`, a checkout's own rules.
 */
export function folderPackId(path: string): string {
  const slug = path.toLowerCase().replace(/[^a-z0-9]+/gu, "-").replace(/^-+|-+$/gu, "");
  const id = /^[a-z]/u.test(slug) ? slug : slug === "" ? "pack" : `pack-${slug}`;
  return id === WORKTREE_PACK_ID ? `folder-${id}` : id;
}

export type DeclaredPack = PublishedPack | RepositoryPack;

/** The folders a declared pack is attached at: each of its `folders`, or the whole repository (`""`). */
export function packAttachmentFolders(pack: DeclaredPack): readonly string[] {
  return pack.folders ?? [""];
}

/** A packs file that cannot be read or does not say what it must. Its message names the file and what is wrong. */
export class PacksFileError extends Error {
  override readonly name = "PacksFileError";
}

/** `<id|package>@<version>`, the package of a pack that follows the channel, or the folder: how messages name a declared pack. */
export function declaredPackLabel(pack: DeclaredPack): string {
  if (pack.kind === "repository") return pack.path;
  return pack.version === undefined ? pack.packageName : `${pack.packageName}@${pack.version}`;
}

/**
 * The shape of a list of pack entries, in either file: each entry is told apart by its keys (`parseDeclaredPacks`), so
 * its error says which pack it is.
 */
export const declaredPackEntriesSchema = z.array(z.record(z.string(), z.unknown()));

/** The file's shape. */
const packsFileSchema = z.object({
  schema: z.literal(PACKS_FILE_SCHEMA),
  packs: declaredPackEntriesSchema,
}).strict();

/** Why `path` is not a repository-relative folder inside the repository, or undefined when it is one. */
export function pathProblem(path: string): string | undefined {
  if (path === "") return "is empty";
  // A control character (C0, DEL or C1; NUL among them) names no folder a person writes, and NUL is no file name the
  // system takes. An explicit range, not a Unicode property escape: this reaches the hook bundles, which an older Node
  // must parse.
  if (/[\x00-\x1f\x7f-\x9f]/u.test(path)) return "has a control character";
  if (path.includes("\\")) return "uses \\; separate folders with /";
  if (path.startsWith("/") || /^[A-Za-z]:/u.test(path)) return "is absolute; give it relative to the repository's root";
  if (path.split("/").some(segment => segment === "" || segment === "." || segment === "..")) return "must name a folder inside the repository, without empty, . or .. parts";
  return undefined;
}

/** An entry's `folders`: a non-empty list of distinct folders inside the repository, or undefined when it has none. */
function declaredFolders(value: unknown, at: string): readonly string[] | undefined {
  if (value === undefined) return undefined;
  if (!Array.isArray(value) || value.length === 0) throw new PacksFileError(`${at}.folders must be a list of at least one folder; leave it out for the whole repository`);
  return value.map((folder: unknown, index) => {
    if (typeof folder !== "string") throw new PacksFileError(`${at}.folders[${index}] is not a string`);
    const problem = pathProblem(folder);
    if (problem !== undefined) throw new PacksFileError(`${at}.folders[${index}] ${JSON.stringify(folder)} ${problem}`);
    if (value.indexOf(folder) !== index) throw new PacksFileError(`${at}.folders lists ${folder} twice`);
    return folder;
  });
}

/** An entry's `config`: a non-empty object of option names and values, or undefined when it has none. */
function declaredConfig(value: unknown, at: string): RuleConfig | undefined {
  if (value === undefined) return undefined;
  if (typeof value !== "object" || value === null || Array.isArray(value) || Object.keys(value).length === 0) {
    throw new PacksFileError(`${at}.config must be an object of option names and their values; leave it out for the rules' defaults`);
  }
  return value as RuleConfig;
}

/** A repository pack's `path`: a folder inside the repository. */
function repositoryPackPath(path: unknown, at: string): string {
  if (typeof path !== "string") throw new PacksFileError(`${at}.path is not a string`);
  const problem = pathProblem(path);
  if (problem !== undefined) throw new PacksFileError(`${at}.path ${JSON.stringify(path)} ${problem}`);
  return path;
}

/** A published pack's `id`: a pack id or package name. */
function publishedPackName(id: unknown, at: string): { packageName: string; id: string } {
  if (typeof id !== "string") throw new PacksFileError(`${at}.id is not a string`);
  const packageName = rulePackPackageOf(id);
  if (packageName === undefined) throw new PacksFileError(`${at}.id ${JSON.stringify(id)} is neither a pack id (complexity) nor a rule pack's package name (@acme/rerail-pack-sql)`);
  return { packageName, id: packIdOfPackage(packageName)! };
}

/** A published pack's `version`: one exact version. */
function exactVersion(version: unknown, at: string): string {
  // One exact version: npm resolves it to the same content forever, unlike a range or a dist-tag.
  if (typeof version !== "string" || !/^\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?$/u.test(version) || semver.valid(version) !== version) {
    throw new PacksFileError(`${at}.version must be one exact version, such as 1.4.0, not ${JSON.stringify(version)}: a range or a tag runs other content as new versions publish`);
  }
  return version;
}

/** How `parseDeclaredPacks` reads a list: `following` takes a published pack without `version` (Decision 0807). */
export interface DeclaredPacksOptions {
  readonly following?: boolean;
}

function declaredPack(entry: Readonly<Record<string, unknown>>, at: string, following: boolean): DeclaredPack {
  const { folders: listed, config: set, ...rest } = entry;
  const folders = declaredFolders(listed, at);
  const config = declaredConfig(set, at);
  const where = { ...(folders === undefined ? {} : { folders }), ...(config === undefined ? {} : { config }) };
  const keys = Object.keys(rest).sort().join(",");
  if (keys === "path") return { kind: "repository", path: repositoryPackPath(rest.path, at), ...where };
  if (keys === "id,version") return { kind: "published", ...publishedPackName(rest.id, at), version: exactVersion(rest.version, at), ...where };
  if (keys === "id" && following) return { kind: "published", ...publishedPackName(rest.id, at), ...where };
  const published = following ? `"id", and optionally "version",` : `"id" and "version"`;
  throw new PacksFileError(`${at} must have ${published} for a published pack, or "path" for a pack in the repository, and optionally "folders" and "config", not ${keys === "" ? "no keys" : keys.split(",").map(key => JSON.stringify(key)).join(", ")}`);
}

/**
 * The packs `entries` declare, in their order: the `packs` of `.rerail/rerail.json` or of `.rerail/packs.json`, read
 * alike. Throws `PacksFileError`, naming `label` and the entry, for an entry that is neither a published pack at an
 * exact version nor a folder inside the repository, `folders` that are not distinct folders inside the repository, a
 * `config` that is not an object of options, or a pack listed twice. Whether the pack's rules declare those options,
 * and allow those values, is `pack-config.ts`'s to check. A published pack without `version` is taken only with
 * `following` (`.rerail/rerail.json`'s lists): `.rerail/packs.json` is read by releases that need one.
 */
export function parseDeclaredPacks(entries: ReadonlyArray<Readonly<Record<string, unknown>>>, label: string, { following = false }: DeclaredPacksOptions = {}): DeclaredPack[] {
  try {
    const packs = entries.map((entry, index) => declaredPack(entry, `packs[${index}]`, following));
    const seen = new Set<string>();
    for (const pack of packs) {
      const key = pack.kind === "published" ? pack.packageName : `path:${pack.path}`;
      if (seen.has(key)) throw new PacksFileError(`lists ${pack.kind === "published" ? pack.packageName : pack.path} twice`);
      seen.add(key);
    }
    return packs;
  } catch (error) {
    if (error instanceof PacksFileError) throw new PacksFileError(`${label} ${error.message}`);
    throw error;
  }
}

/**
 * The packs `text`, a `.rerail/packs.json`, declares, in the file's order. Throws `PacksFileError`, naming `label` and
 * what is wrong, for text that is not JSON or repeats a key, a `schema` other than `rerail.packs/1`, a key the format
 * does not define, or an entry `parseDeclaredPacks` refuses.
 */
export function parsePacksFile(text: string, label: string = PACKS_FILE): DeclaredPack[] {
  let value: unknown;
  try {
    value = parseJsonWithoutDuplicateKeys(text, label);
  } catch (error) {
    const message = error instanceof Error ? error.message : String(error);
    throw new PacksFileError(message.startsWith(`${label}:`) ? message : `${label} is not valid JSON: ${message}`);
  }
  const parsed = packsFileSchema.safeParse(value);
  if (!parsed.success) {
    const issue = parsed.error.issues[0];
    const where = issue === undefined || issue.path.length === 0 ? "" : `${issue.path.map(String).join(".")}: `;
    throw new PacksFileError(`${label} is not a ${PACKS_FILE_SCHEMA} document: ${where}${issue?.message ?? "invalid"}`);
  }
  return parseDeclaredPacks(parsed.data.packs, label);
}

/**
 * The text of the working tree's `.rerail/packs.json` at `root`, or undefined when it has none. A symbolic link is
 * never followed, for `.rerail` or the file: the packs a checkout declares are a file inside it. Throws
 * `PacksFileError` for a file that is not a regular file or is larger than 1 MiB.
 * Its entries are looked at through `reads` (the disk unless a freshness check passes its own).
 */
export function readPacksFileText(root: string, reads: RuleFileReads = diskRuleFileReads()): string | undefined {
  const folder = lstatOrMissing(join(root, ".rerail"), reads);
  if (folder === undefined || !folder.isDirectory()) return undefined;
  const path = join(root, PACKS_FILE);
  const file = lstatOrMissing(path, reads);
  if (file === undefined) return undefined;
  if (!file.isFile()) throw new PacksFileError(`${PACKS_FILE} is not a regular file`);
  if (file.size > MAX_PACKS_FILE_BYTES) throw new PacksFileError(`${PACKS_FILE} is larger than 1 MiB`);
  return readRuleFileText(path);
}

/**
 * The packs the working tree's `.rerail/packs.json` at `root` declares, or undefined when it has none. Throws
 * `PacksFileError` as `readPacksFileText` and `parsePacksFile` do. Every reader of a tree's packs reads it through
 * `treeConfiguration` (`tree-configuration.ts`), which also reads `.rerail/rerail.json`.
 */
export function readPacksFile(root: string, reads: RuleFileReads = diskRuleFileReads()): DeclaredPack[] | undefined {
  const text = readPacksFileText(root, reads);
  return text === undefined ? undefined : parsePacksFile(text);
}

/**
 * `relative` (a folder inside the repository, `/`-separated) in the working tree at `root`. Throws `PacksFileError`,
 * naming the file and folder in `listing`, when it is missing, a part of its path is a symbolic link, or it is not a
 * folder. Check each part through `reads` so a session sees the folder appear or a link replaced.
 */
function checkoutFolder(root: string, relative: string, listing: string, reads: RuleFileReads): string {
  let at = root;
  for (const segment of relative.split("/")) {
    at = join(at, segment);
    const info = lstatOrMissing(at, reads);
    if (info === undefined) throw new PacksFileError(`${listing}, which is not in the repository`);
    if (info.isSymbolicLink()) throw new PacksFileError(`${listing}, whose path goes through a symbolic link`);
  }
  if (!reads.lstat(at).isDirectory()) throw new PacksFileError(`${listing}, which is not a folder`);
  return at;
}

/**
 * Checks that every folder `pack` names (`folders`) is a folder in the working tree at `root`, reached through no
 * symbolic link, as a pack's `path` must be: a typo must not pass as a pack that judges nothing. `label` names the
 * file that lists it.
 */
export function checkPackFolders(root: string, pack: DeclaredPack, label: string): void {
  for (const folder of pack.folders ?? []) checkoutFolder(root, folder, `${label} lists the folder ${folder} for ${declaredPackLabel(pack)}`, diskRuleFileReads());
}

/**
 * How a repository pack's folder `directory` holds its rules: `pack`, a `pack.json` (and maybe `package.json`) beside
 * `rules/`; else `rules`, the rule documents in `rules` (its `rules/`, or the folder itself when it has none).
 */
export type RepositoryPackLayout = { readonly kind: "pack" } | { readonly kind: "rules"; readonly rules: string };

/**
 * {@link RepositoryPackLayout} of the folder `directory`. A symbolic link counts as nothing there. Looked at through
 * `reads` (the disk unless a freshness check passes its own).
 */
export function repositoryPackLayout(directory: string, reads: RuleFileReads = diskRuleFileReads()): RepositoryPackLayout {
  if (lstatOrMissing(join(directory, "pack.json"), reads)?.isFile() === true) return { kind: "pack" };
  const rules = join(directory, "rules");
  return { kind: "rules", rules: lstatOrMissing(rules, reads)?.isDirectory() === true ? rules : directory };
}

/** Whether the folder `directory` holds its rule documents itself: no `pack.json`, and no `rules/`. */
function holdsItsRules(directory: string, reads: RuleFileReads): boolean {
  const layout = repositoryPackLayout(directory, reads);
  return layout.kind === "rules" && layout.rules === directory;
}

/**
 * The first entry among the rule documents directly in `directory` (`.json`, `.rerail`) and its `lib/` that a pack is
 * never read from ({@link unreadableEntryAt}).
 */
function unreadableDocumentAt(directory: string, reads: RuleFileReads): UnreadableEntry | undefined {
  const budget = entryBudget();
  const names = (listRulesFolderThrough(reads, directory, budget) ?? []).map(entry => entry.name).filter(name => name.endsWith(".json") || name.endsWith(".rerail") || name === "lib");
  for (const name of names) {
    const found = unreadableEntryAt(directory, name, budget, reads);
    if (found !== undefined) return found;
  }
  return undefined;
}

/**
 * The folder of the repository pack `pack` in the working tree at `root`, which the file `label` lists. Throws
 * `PacksFileError` when a part of its
 * path, or what a pack is read from inside it (`pack.json`, `package.json`, `rules/`, or, in a folder with neither
 * `pack.json` nor `rules/`, the rule documents directly in it), is a symbolic link, so a pack is always files inside the checkout, as a scan of the
 * same commit with `--rules-ref` reads it; when one of those is neither a folder nor a regular file (a pipe, whose read
 * would wait forever); when the folder holds more entries than a read of rules lists; or when it is not a folder.
 * Every entry it looks at, the parts of its path among them, is looked at through `reads`: a freshness check that
 * passes its own is told when any of them changes, a folder made after the check among them.
 */
export function repositoryPackDirectory(root: string, pack: RepositoryPack, label: string, reads: RuleFileReads = diskRuleFileReads()): string {
  const at = checkoutFolder(root, pack.path, `${label} lists ${pack.path}`, reads);
  let found: UnreadableEntry | undefined;
  try {
    found = unreadablePackEntry(at, reads) ?? (holdsItsRules(at, reads) ? unreadableDocumentAt(at, reads) : undefined);
  } catch (error) {
    if (error instanceof TooManyRuleEntriesError) throw new PacksFileError(`${label} lists ${pack.path}, which ${error.message}`);
    throw error;
  }
  if (found?.problem === "is a symbolic link") throw new PacksFileError(`${label} lists ${pack.path}, which holds a symbolic link at ${found.entry}`);
  if (found !== undefined) throw new PacksFileError(`${label} lists ${pack.path}, which holds ${found.entry}, which ${found.problem}`);
  return at;
}

/** One declared pack and the folder it was read into. */
export interface DeclaredPackDirectory {
  readonly pack: DeclaredPack;
  readonly directory: string;
  /** For a repository pack: where it is in the checkout, which the catalog shows as the folder it came from. */
  readonly checkoutPath?: string;
}

/** The publisher of a folder of rules a repository lists as a pack: no npm package can have it (`rulePackPublisher`). */
export const FOLDER_PACK_PUBLISHER = "folder";

/** The fields of a `pack.json` that say what it brings in; the rest is the loader's to check. */
const packJsonIdentitySchema = z.object({
  id: z.string().optional(),
  rules: z.array(z.object({ id: z.string() }).loose()).optional(),
}).loose();

/** The id a declared pack will load as, and the ids of the rules it brings in, as its files say before it loads. */
export interface DeclaredPackIdentity {
  /** Undefined when its `pack.json` does not name one; loading the pack then says why. */
  readonly id: string | undefined;
  readonly ruleIds: readonly string[];
}

/**
 * What the declared pack in `entry` brings in, read from its files without loading it: a published pack's id and its
 * `pack.json`'s rules; a repository pack's `pack.json`, or, for a folder of rules, `folderPackId(path)` and the id each
 * rule document names (`ruleIdOfText`). A file that cannot be read or parsed gives nothing: loading the pack says why.
 * Without `readRules`, a folder of rules' documents are not read, and its `ruleIds` are empty.
 */
export function declaredPackIdentity(entry: DeclaredPackDirectory, readRules = true): DeclaredPackIdentity {
  const { pack, directory } = entry;
  const layout = pack.kind === "repository" ? repositoryPackLayout(directory) : { kind: "pack" as const };
  if (pack.kind === "repository" && layout.kind === "rules") {
    const id = folderPackId(pack.path);
    if (!readRules) return { id, ruleIds: [] };
    const files = (ruleFilesIn(layout.rules) ?? []).filter(file => file.regular && (layout.rules !== directory || !FOLDER_FILES_NOT_RULES.includes(file.name)));
    const ruleIds = files.flatMap(file => {
      try {
        const id = ruleIdOfText(file.name, readRuleFileText(file.path));
        return typeof id === "string" ? [id] : [];
      } catch {
        return [];
      }
    });
    return { id, ruleIds };
  }
  let text: string;
  try {
    text = readRuleFileText(join(directory, "pack.json"));
  } catch {
    return { id: pack.kind === "published" ? pack.id : undefined, ruleIds: [] };
  }
  let parsed: z.infer<typeof packJsonIdentitySchema> = {};
  try {
    parsed = packJsonIdentitySchema.safeParse(JSON.parse(text)).data ?? {};
  } catch {
    // Not JSON: loading the pack says so.
  }
  return { id: pack.kind === "published" ? pack.id : parsed.id, ruleIds: (parsed.rules ?? []).map(rule => rule.id) };
}

/**
 * What a listed folder of rules can hold beside its rule documents, never read as rules: Rerail's and npm's files, and
 * a `.rerail` folder of its own, which only the top level's configuration can list.
 */
const FOLDER_FILES_NOT_RULES: readonly string[] = ["packs.json", "rerail.json", "package.json", ".rerail"];

/** What the repository pack `pack`, a folder of rules without `pack.json` the file `label` lists, is called as a pack. */
export function folderPackIdentity(pack: RepositoryPack, checkoutPath: string, label: string): FolderPackIdentity {
  return {
    id: folderPackId(pack.path),
    name: pack.path,
    publisher: FOLDER_PACK_PUBLISHER,
    group: pack.path,
    covers: `The rules in ${pack.path}, which ${label} lists.`,
    reason: `listed in ${label}`,
    folder: pack.path,
    localSource: { kind: "folder", path: checkoutPath },
  };
}

/**
 * The catalog of the declared packs in `directories`, read and checked as installed packs are (`readRuleCatalog`). A
 * repository pack counts as installed from a folder, whatever its `package.json` names, so it never passes as
 * Rerail's own; its core range is read as semver reads it, and its rules are judged one by one
 * (`RuleCatalogOptions.repositoryPacks`): a rule the engine refuses is in `skipped` with its document's path, and the
 * pack loads with the others. A pack that fails a check is in `skipped`, with its folder as `path`. A repository pack without
 * `pack.json` is its rule documents (`repositoryPackLayout`), read as a checkout's own rules are, as the pack
 * `folderPackId(path)`: a document that fails is in `skipped` with its own path. `labelOf` names the file that lists each.
 */
export function declaredPackCatalog(directories: readonly DeclaredPackDirectory[], labelOf: (pack: DeclaredPack) => string, options: { coreVersion?: string; compile?: boolean } = {}): RuleCatalog {
  const layouts = directories.map(entry => ({ entry, layout: entry.pack.kind === "repository" ? repositoryPackLayout(entry.directory) : { kind: "pack" as const } }));
  const packs = layouts.filter(({ layout }) => layout.kind === "pack").map(({ entry }) => entry);
  const localSources = new Map<string, RulePackLocalSource>(packs.flatMap(({ pack, directory, checkoutPath }) =>
    pack.kind === "repository" ? [[directory, { kind: "folder", path: checkoutPath ?? directory }] as const] : []));
  const repositoryPacks = new Set(packs.flatMap(({ pack, directory }) => pack.kind === "repository" ? [directory] : []));
  // A published pack two files list is one install, read once.
  let catalog = readRuleCatalog([...new Set(packs.map(({ directory }) => directory))], { ...options, localSources, repositoryPacks });
  for (const { entry, layout } of layouts) {
    if (layout.kind !== "rules" || entry.pack.kind !== "repository") continue;
    const identity = folderPackIdentity(entry.pack, entry.checkoutPath ?? entry.directory, labelOf(entry.pack));
    // A folder that holds its rule documents itself also holds the files that configure it, which are not rules.
    catalog = folderPackCatalog(catalog, layout.rules, layout.rules === entry.directory ? { ...identity, notRules: FOLDER_FILES_NOT_RULES } : identity);
  }
  return catalog;
}
