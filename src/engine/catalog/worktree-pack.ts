/**
 * A repository's own rules: the rule documents in `<checkout>/.rerail/rules/`, JSON or `.rerail`, read as one rule pack,
 * `worktree`, that each checkout's catalog holds for its own folder and that runs there for the whole checkout without
 * being added (docs/rule-packs.md, "A repository's own rules"). The files another checkout of the repository holds reach
 * it as Rerail recorded them (`recorded-rules.ts`): a rule the checkout's own folder holds is read from there.
 * The folder is read again whenever a file in it is added, removed or changed, so an edit applies on the next event.
 */
import { createHash } from "node:crypto";
import type { Dirent, Stats } from "node:fs";
import { lstat, opendir } from "node:fs/promises";
import { join } from "node:path";
import { ZodError } from "zod";
import { checkoutRecords } from "./checkouts/checkout-removal.js";
import { CodeRuleCompileError, EngineUnavailableError, storableCodeRule } from "../code-rule/code-rule-compile.js";
import { compareDeterministicStrings, stableJsonText } from "../stable-json.js";
import type { RrDescription } from "../rr/rr-runner.js";
import type { RrPolicySource, RuleCatalog, SkippedRulePack } from "./repository-model.js";
import { loadNativeBinding } from "../native/native.js";
import { runningCoreVersion, catalogDigest } from "./rule-catalog.js";
import {
  checkRepositoryManifest,
  repositoryManifestStamp,
  repositoryManifestStampAsync,
} from "./repository-rules/repository-manifest.js";
import {
  entryBudget,
  listRulesFolder,
  listRulesFolderThrough,
  MAX_RULE_FILE_BYTES,
  parseRuleDocument,
  readJsonDocument,
  readRuleFileText,
  TooManyRuleEntriesError,
  type EntryBudget,
} from "./rule-documents.js";
import { compareRulePacks, documentTags, withTags, type LoadedRulePack, type RulePack, type RulePackLocalSource, type RulePackRule } from "./rule-packs.js";
import { createdRerailRuleOf, describeKept, policyIdOf } from "./rerail-rules/created-rerail-rule.js";
import { RERAIL_DOCUMENT_EXTENSION, type RerailDescriber } from "./rerail-rules/rerail-rule.js";
import { ruleKindOf, type RuleDocument } from "./rule-store.js";
import { diskRuleFileReads, ruleFileReads, type RuleFileReads } from "./watch/rule-file-reads.js";

/** Where a checkout keeps its own rules, relative to its top level. */
export const WORKTREE_RULES_FOLDER = ".rerail/rules";
/** The id of the pack a checkout's own rules form; settings name it as they name any pack. */
export const WORKTREE_PACK_ID = "worktree";
/**
 * The publisher of a checkout's own rules. No npm package can have it: a package's publisher is `rerail`, an `@scope`
 * or a name starting `rerail-pack-` (`rulePackPublisher`).
 */
export const WORKTREE_PUBLISHER = "worktree";
/** A rule document larger than this is left out unread, as a dependency manifest that large is when matching packs. */
export const MAX_RULE_DOCUMENT_BYTES = MAX_RULE_FILE_BYTES;

/** Whether `pack` is a checkout's own rules rather than an installed pack. */
export function isWorktreePack(pack: Pick<RulePack, "publisher"> | undefined): boolean {
  return pack?.publisher === WORKTREE_PUBLISHER;
}

/** The folder holding the checkout's own rules. */
export function worktreeRulesDirectory(checkoutRoot: string): string {
  return join(checkoutRoot, WORKTREE_RULES_FOLDER);
}

export interface RuleFile {
  readonly name: string;
  readonly path: string;
  readonly regular: boolean;
  readonly size: number;
  /** A JSON rule file's text as Rerail recorded it, read instead of `path`. */
  readonly text?: string;
  /** Pre-detected problem (e.g. a recorded row written by a newer Rerail that this build cannot load). */
  readonly problem?: string;
  /**
   * Set when this entry stands for a main checkout's `.rerail/rerail.json` manifest gate (unsatisfied `core` range or
   * invalid/unreadable manifest) rather than a single rule file: it reports one skipped entry under the manifest's path
   * and is never suppressed by the checkout's own rule filenames.
   */
  readonly manifestGate?: true;
  /**
   * Set for a file another checkout of the repository holds, as Rerail recorded it (`recorded-rules.ts`): `from` is
   * that file's path (which a reason it is left out names), `checkoutPath` is the origin checkout root, `ruleId` is
   * its recorded rule id, and `payloadHash` is its stored content digest for cheap catalog stamping.
   */
  readonly recorded?: { readonly from: string; readonly checkoutPath: string; readonly payloadHash?: string; readonly ruleId?: string };
}

/** One own rule file that loaded cleanly during a single-pass folder read. */
export interface LoadedOwnRuleFile {
  readonly ruleId: string;
  readonly document: RuleDocument;
  /** Exact validated JSON file text read once from disk (undefined for `.rerail` rules). */
  readonly text?: string;
}

/** Where a loaded `worktree`-pack rule came from in a given checkout or repository catalog. */
export interface WorktreeRuleOrigin {
  readonly kind: "own" | "main";
  readonly checkoutPath: string;
}

/** Single-pass bounded read snapshot of a checkout's own `.rerail/rules/` folder for recording. */
export interface CheckoutRuleSnapshot {
  readonly catalog: RuleCatalog;
  readonly loadedOwnFiles: ReadonlyMap<string, LoadedOwnRuleFile>;
  readonly ownFileIds: ReadonlyMap<string, string | null | undefined>;
  readonly unreadableFolder: boolean;
}

/** A file's stamp: it changes when the file is edited, replaced or becomes something other than a regular file. */
export const fileStamp = (info: Stats): string => `${info.mtimeMs}:${info.size}:${info.mode}`;

/** The names in the rules folder that the catalog reads, the `.json` and `.rerail` entries, in the order it reads them. */
const ruleNames = (names: readonly string[]): string[] =>
  names.filter(name => name.endsWith(".json") || name.endsWith(RERAIL_DOCUMENT_EXTENSION)).sort(compareDeterministicStrings);

/**
 * The checkout's rules folder, or undefined when there is none. A symbolic link is never followed, for `.rerail` or the
 * folder, so the rules a checkout runs are files inside it. Read through the rule file reads (`ruleFileReads`).
 */
function rulesFolder(checkoutRoot: string, reads: RuleFileReads = ruleFileReads()): string | undefined {
  const directory = worktreeRulesDirectory(checkoutRoot);
  try {
    return reads.lstat(join(checkoutRoot, ".rerail")).isDirectory() && reads.lstat(directory).isDirectory() ? directory : undefined;
  } catch {
    return undefined;
  }
}

/**
 * The `.json` and `.rerail` entries directly in `directory`, by name, bounded by `entryBudget()` (5,000 entries);
 * undefined when it is not a folder, cannot be listed, or exceeds the entry budget. A symbolic link is never followed.
 * Read from the disk (`diskRuleFileReads`): the files a catalog is built from, after its stamps moved.
 */
export function ruleFilesIn(directory: string): readonly RuleFile[] | undefined {
  const disk = diskRuleFileReads();
  try {
    if (!disk.lstat(directory).isDirectory()) return undefined;
    const entries = listRulesFolder(directory, entryBudget());
    if (entries === undefined) return undefined;
    return ruleNames(entries.map(entry => entry.name)).map(name => {
      const path = join(directory, name);
      const info = disk.lstat(path);
      return { name, path, regular: info.isFile(), size: info.size };
    });
  } catch {
    return undefined;
  }
}

/**
 * Each entry in the rules folder `directory` and below it, by its path relative to `directory` in `/` form, with its
 * stamp; `folder` is the subfolder walked. A `.rerail` rule includes files from beside it (`lib/`), and one it includes
 * that is missing leaves it out without naming the file, so every entry is stamped, not only the rule files: adding,
 * changing or removing any of them reads the rules again. A symbolic link is stamped, never followed. The walk lists at
 * most `budget`'s entries and throws {@link TooManyRuleEntriesError} past them, so it costs at most that on the daemon's
 * thread however large the folder is. Each listing and stamp is read through `reads` (`ruleFileReads`).
 */
export function folderStamps(directory: string, folder = "", budget: EntryBudget = entryBudget(), reads: RuleFileReads = ruleFileReads()): string[] {
  return (listRulesFolderThrough(reads, join(directory, folder), budget) ?? []).flatMap(entry => {
    const path = folder === "" ? entry.name : `${folder}/${entry.name}`;
    if (entry.isDirectory()) return folderStamps(directory, path, budget, reads);
    try {
      return [`${path}\0${fileStamp(reads.lstat(join(directory, path)))}`];
    } catch {
      return [];
    }
  });
}

/** {@link folderStamps}, read without blocking: past `budget`'s entries it throws {@link TooManyRuleEntriesError}. */
async function folderStampsAsync(directory: string, folder = "", budget: EntryBudget = entryBudget()): Promise<string[]> {
  const entries: Dirent[] = [];
  try {
    for await (const entry of await opendir(join(directory, folder))) {
      budget.left -= 1;
      if (budget.left < 0) throw new TooManyRuleEntriesError();
      entries.push(entry);
    }
  } catch (error) {
    if (error instanceof TooManyRuleEntriesError) throw error;
    return [];
  }
  const stamps = await Promise.all(entries.sort((a, b) => compareDeterministicStrings(a.name, b.name)).map(async entry => {
    const path = folder === "" ? entry.name : `${folder}/${entry.name}`;
    if (entry.isDirectory()) return folderStampsAsync(directory, path, budget);
    try {
      return [`${path}\0${fileStamp(await lstat(join(directory, path)))}`];
    } catch {
      return [];
    }
  }));
  return stamps.flat();
}

/** The stamp of a rules folder past the entries a read lists: it is refused, whatever else changes in it. */
const TOO_MANY_ENTRIES_STAMP = "\0too many entries";

/**
 * Each entry in the checkout's rules folder and below it by path and stamp ({@link folderStamps}), plus
 * `.rerail/rerail.json` when present, as {@link worktreeRuleCatalog} reads them, read without blocking: it changes when
 * that catalog would read the rules or repository version manifest again, but for an edit of core's library, which only
 * a Rerail update makes. Empty when there is neither a rules folder nor a manifest; one stamp, whatever is in it, for a
 * folder past the entries a read lists, which that catalog refuses.
 */
export async function worktreeRulesStamp(checkoutRoot: string): Promise<string> {
  const manifestStamp = await repositoryManifestStampAsync(checkoutRoot);
  const directory = worktreeRulesDirectory(checkoutRoot);
  let rulesStamp = "";
  try {
    if ((await lstat(join(checkoutRoot, ".rerail"))).isDirectory() && (await lstat(directory)).isDirectory()) {
      rulesStamp = (await folderStampsAsync(directory)).join("\n");
    }
  } catch (error) {
    if (error instanceof TooManyRuleEntriesError) rulesStamp = TOO_MANY_ENTRIES_STAMP;
  }
  if (manifestStamp === "") return rulesStamp;
  return rulesStamp === "" ? `\0manifest\0${manifestStamp}` : `\0manifest\0${manifestStamp}\n${rulesStamp}`;
}

/** Why a document could not be read or parsed, in one line. */
function documentProblem(error: unknown): string {
  if (error instanceof ZodError) {
    const issue = error.issues[0];
    return `${issue?.path.join(".") ?? ""} ${issue?.message ?? "is not a rule document"}`.replace(/\s+/gu, " ").trim();
  }
  return error instanceof Error ? error.message : String(error);
}

/** The pack's entry for one of its rules: titled by its title, else its description, else its id; on, in its document's mode. */
function packRuleOf(document: RuleDocument, group: string): RulePackRule {
  const described = document.kind === "conversation" ? undefined : document.rule.description?.trim();
  const titled = document.kind === "rerail" ? undefined : document.rule.title?.trim();
  const title = titled || described || document.rule.id;
  return { id: document.rule.id, kind: ruleKindOf(document), title, group, mode: document.rule.mode, on: true, ...withTags(documentTags(document)) };
}

/** Whether `file` is written in `.rerail`. */
const isRerailFile = (file: RuleFile): boolean => file.name.endsWith(RERAIL_DOCUMENT_EXTENSION);

/**
 * A rule file's document as read, with its document as written for a JSON code rule; or why it is left out, and
 * whether only while the daemon reads it (`beingRead`).
 */
type ReadFile =
  | { readonly document: RuleDocument; readonly source: unknown; readonly text?: string }
  | { readonly problem: string; readonly beingRead?: boolean; readonly text?: string };

/**
 * The rule file `file`: a JSON rule document, or a `.rerail` rule as the engine read it (`described`, by path), with
 * the limits a pack's `.rerail` rule has (`createdRerailRuleOf`). Reads file text at most once and carries it back so
 * recording persists the exact validated bytes without a second filesystem pass.
 */
function readRuleFile(file: RuleFile, described: ReadonlyMap<string, RrDescription>): ReadFile {
  let rawText: string | undefined;
  try {
    rawText = file.text ?? readRuleFileText(file.path);
  } catch (error) {
    return { problem: documentProblem(error) };
  }
  try {
    if (!isRerailFile(file)) {
      const source = readJsonDocument(file.path, rawText);
      return { document: parseRuleDocument(source, file.recorded?.from ?? file.path), source, text: rawText };
    }
    const read = createdRerailRuleOf(described.get(file.path)!, rawText);
    return read.ok
      ? { document: { kind: "rerail", rule: read.rule }, source: undefined, text: rawText }
      : { problem: read.reason, beingRead: read.beingRead === true, text: rawText };
  } catch (error) {
    return { problem: documentProblem(error), text: rawText };
  }
}

/** The engine's reading of each `.rerail` file among `files`, by path, in one call. */
function describedRerailFiles(files: readonly RuleFile[], describe: RerailDescriber): ReadonlyMap<string, RrDescription> {
  const paths = files.filter(file => isRerailFile(file) && file.problem === undefined).map(file => file.path);
  const rows = describe(paths);
  return new Map(paths.map((path, at) => [path, rows[at]!] as const));
}

/** Why a file in the rules folder is left out unread: a pre-detected problem, not a regular file, or larger than 1 MiB. */
function fileProblem(file: RuleFile): string | undefined {
  if (file.problem !== undefined) return file.problem;
  if (!file.regular) return "it is not a regular file";
  return file.size > MAX_RULE_FILE_BYTES ? "it is larger than 1 MiB" : undefined;
}

/** Why `id` cannot be one of the worktree's rules: a file read before it in the folder (`fileOf`) has it, or an installed pack does. */
function idTaken(id: string, installed: RuleCatalog, fileOf: ReadonlyMap<string, string>): string | undefined {
  const earlier = fileOf.get(id);
  if (earlier !== undefined) return `rule ${id} is already in ${earlier}`;
  if (!installed.documents.has(id)) return undefined;
  const packId = installed.packOf.get(id);
  const pack = packId === undefined ? undefined : installed.packs.get(packId);
  return `rule ${id} is already in the installed pack ${pack?.packageName ?? packId ?? "of another rule"}`;
}

/** {@link compileProblem}'s answer when there is no engine to compile with: the rules load, unchecked. */
const ENGINE_UNAVAILABLE = Symbol("engine unavailable");

/** Why the engine cannot run a JSON code rule; undefined for one it runs and for any other document. */
function compileProblem(document: RuleDocument): string | typeof ENGINE_UNAVAILABLE | undefined {
  if (document.kind !== "code") return undefined;
  try {
    storableCodeRule(document.rule);
    return undefined;
  } catch (error) {
    if (error instanceof EngineUnavailableError) return ENGINE_UNAVAILABLE;
    if (error instanceof CodeRuleCompileError) return `this Rerail cannot run rule ${document.rule.id}: ${error.reason}`;
    throw error;
  }
}

/** Why a file read as `read` is left out (the engine's compile asked only while `compile`); undefined when it loads. */
function readProblem(read: ReadFile, installed: RuleCatalog, fileOf: ReadonlyMap<string, string>, compile: boolean): string | typeof ENGINE_UNAVAILABLE | undefined {
  if ("problem" in read) return read.problem;
  return idTaken(read.document.rule.id, installed, fileOf) ?? (compile ? compileProblem(read.document) : undefined);
}

/**
 * The id the rule file `name` names in `text`: its id, `null` where it parses and names none, `undefined` where it does
 * not parse (a JSON file mid-edit) or a `.rerail` file names no `.policy` id.
 */
export function ruleIdOfText(name: string, text: string): string | null | undefined {
  if (name.endsWith(RERAIL_DOCUMENT_EXTENSION)) return policyIdOf(text);
  let parsed: unknown;
  try {
    parsed = JSON.parse(text);
  } catch {
    return undefined;
  }
  const id = typeof parsed === "object" && parsed !== null && "id" in parsed ? parsed.id : undefined;
  return typeof id === "string" && id.trim() !== "" ? id : null;
}

/**
 * The documents of `files`, each read and checked on its own (`readFolderPack`), in file name order, with a JSON code
 * rule's document as written by its id; each that fails is given to `leaveOut` with why. `described`: the engine's
 * reading of each `.rerail` file among them that is read. A recorded file (`RuleFile.recorded`) comes after the folder's
 * own and is passed over where one of them names its id or shares its file name while failing to load: a file broken
 * mid-edit (even unparseable JSON) leaves its rule out of its own checkout instead of running the main checkout's copy.
 */
function readDocuments(
  installed: RuleCatalog,
  files: readonly RuleFile[],
  described: ReadonlyMap<string, RrDescription>,
  leaveOut: (path: string, reason: string, beingRead: boolean) => void,
  ownCheckoutRoot?: string,
): {
  documents: RuleDocument[];
  sources: Map<string, unknown>;
  loadedOwnFiles: Map<string, LoadedOwnRuleFile>;
  ownFileIds: Map<string, string | null | undefined>;
  ruleOrigins: Map<string, WorktreeRuleOrigin>;
} {
  const documents: RuleDocument[] = [];
  const sources = new Map<string, unknown>();
  const loadedOwnFiles = new Map<string, LoadedOwnRuleFile>();
  const ownFileIds = new Map<string, string | null | undefined>();
  const ruleOrigins = new Map<string, WorktreeRuleOrigin>();
  const fileOf = new Map<string, string>();
  // The ids the folder's own files name, plus own file names that failed to load (e.g. unparseable JSON mid-edit).
  const ownIds = new Set<string>();
  const ownFailedFileNames = new Set<string>();
  let compile = true;
  for (const file of files) {
    if (file.manifestGate === true) {
      if (file.problem !== undefined) {
        leaveOut(file.recorded?.from ?? file.path, file.problem, false);
      }
      continue;
    }
    const unread = fileProblem(file);
    const read = unread === undefined ? readRuleFile(file, described) : { problem: unread };
    if (file.recorded !== undefined) {
      if (ownFailedFileNames.has(file.name)) continue;
      if (file.recorded.ruleId !== undefined && ownIds.has(file.recorded.ruleId)) continue;
      if ("document" in read && ownIds.has(read.document.rule.id)) continue;
    } else {
      const id = "document" in read
        ? read.document.rule.id
        : (read.text === undefined ? undefined : ruleIdOfText(file.name, read.text));
      ownFileIds.set(file.name, id);
      if (typeof id === "string") ownIds.add(id);
      if (!("document" in read)) ownFailedFileNames.add(file.name);
    }
    const problem = readProblem(read, installed, fileOf, compile);
    if (problem === ENGINE_UNAVAILABLE) compile = false;
    else if (problem !== undefined) {
      if (file.recorded === undefined) ownFailedFileNames.add(file.name);
      leaveOut(file.recorded?.from ?? file.path, problem, "problem" in read && read.beingRead === true);
      continue;
    }
    const { document, source, text } = read as Extract<ReadFile, { document: RuleDocument }>;
    fileOf.set(document.rule.id, file.name);
    documents.push(document);
    if (document.kind === "code") sources.set(document.rule.id, source);
    if (file.recorded === undefined) {
      loadedOwnFiles.set(file.name, { ruleId: document.rule.id, document, ...(document.kind === "rerail" ? {} : { text }) });
      if (ownCheckoutRoot !== undefined) ruleOrigins.set(document.rule.id, { kind: "own", checkoutPath: ownCheckoutRoot });
    } else {
      ruleOrigins.set(document.rule.id, { kind: "main", checkoutPath: file.recorded.checkoutPath });
    }
  }
  return { documents, sources, loadedOwnFiles, ownFileIds, ruleOrigins };
}

/**
 * What a folder of rule documents is called as a pack, and where it came from: the checkout's own rules
 * (`WORKTREE_IDENTITY`), or a folder the `.rerail` configuration lists that has no `pack.json` (`packs-file.ts`).
 */
export interface FolderPackIdentity {
  readonly id: string;
  readonly name: string;
  readonly publisher: string;
  /** The group each of its rules is listed in. */
  readonly group: string;
  readonly covers: string;
  readonly reason: string;
  /** The folder, relative to the checkout, that the pack's match names. */
  readonly folder: string;
  readonly localSource?: RulePackLocalSource;
  /** Names in the folder that are not rule documents, such as `packs.json` in a listed folder that holds its rules itself. */
  readonly notRules?: readonly string[];
}

/** The checkout's own rules, as a pack. */
const WORKTREE_IDENTITY: FolderPackIdentity = {
  id: WORKTREE_PACK_ID,
  name: "This repository's own rules",
  publisher: WORKTREE_PUBLISHER,
  group: "This repository's own rules",
  covers: `The rules in this repository's ${WORKTREE_RULES_FOLDER}.`,
  reason: `has rules in ${WORKTREE_RULES_FOLDER}`,
  folder: WORKTREE_RULES_FOLDER,
};

/**
 * The rule documents `files` of the folder `directory` read as a pack, `identity`, beside the packs of `installed`.
 * Each document is checked on its own and one that fails is left out with why, while the others load: it must be a
 * regular file of at most 1 MiB holding a code or conversation rule, or a `.rerail` rule the engine reads and checks
 * (`describe`) and that does nothing a pack's `.rerail` rule cannot do yet; its id no other document in the folder
 * (the first by file name keeps it) and no installed pack has, and a JSON code rule must compile, unless the engine
 * refuses it only as `language-not-supported`. No pack when no rule loads, or when an installed pack holds its id.
 */
function readFolderPack(
  installed: RuleCatalog,
  directory: string,
  files: readonly RuleFile[],
  describe: RerailDescriber,
  identity: FolderPackIdentity,
  ownCheckoutRoot?: string,
): {
  loaded: LoadedRulePack | undefined;
  skipped: SkippedRulePack[];
  loadedOwnFiles: Map<string, LoadedOwnRuleFile>;
  ownFileIds: Map<string, string | null | undefined>;
  ruleOrigins: Map<string, WorktreeRuleOrigin>;
} {
  const skipped: SkippedRulePack[] = [];
  const leaveOut = (path: string, reason: string, beingRead = false): void => {
    skipped.push({ path, packageName: null, version: null, reason, ...(beingRead ? { beingRead: true } : {}) });
  };
  const empty = { loadedOwnFiles: new Map<string, LoadedOwnRuleFile>(), ownFileIds: new Map<string, string | null | undefined>(), ruleOrigins: new Map<string, WorktreeRuleOrigin>() };
  if (files.length === 0) return { loaded: undefined, skipped, ...empty };
  const holder = installed.packs.get(identity.id);
  if (holder !== undefined) {
    for (const file of files) {
      if (file.manifestGate === true && file.problem !== undefined) {
        leaveOut(file.recorded?.from ?? file.path, file.problem);
      }
    }
    if (files.some(file => file.manifestGate !== true)) {
      leaveOut(directory, `pack id ${identity.id} is taken by ${holder.packageName ?? holder.localSource?.path ?? holder.id}`);
    }
    return { loaded: undefined, skipped, ...empty };
  }
  const described = describedRerailFiles(files.filter(file => file.manifestGate !== true && fileProblem(file) === undefined), describe);
  const { documents, sources, loadedOwnFiles, ownFileIds, ruleOrigins } = readDocuments(installed, files, described, leaveOut, ownCheckoutRoot);
  if (documents.length === 0) return { loaded: undefined, skipped, loadedOwnFiles, ownFileIds, ruleOrigins };
  const pack: RulePack = {
    id: identity.id,
    name: identity.name,
    version: null,
    packageName: null,
    publisher: identity.publisher,
    ...(identity.localSource === undefined ? {} : { localSource: identity.localSource }),
    category: "repository",
    // A folder of rules has no pack.json to say: the dashboard reads its rules' languages.
    languages: [],
    covers: identity.covers,
    reason: identity.reason,
    match: { any: [{ files: [`${identity.folder}/*.json`, `${identity.folder}/*${RERAIL_DOCUMENT_EXTENSION}`], label: identity.folder }] },
    honourSuppressionComments: true,
    rules: documents.map(document => packRuleOf(document, identity.group)),
  };
  const { localSource: _, ...packJson } = pack;
  return { loaded: { pack, packageJson: undefined, documents, sources, packJson: { ...packJson, rules: [...pack.rules] } }, skipped, loadedOwnFiles, ownFileIds, ruleOrigins };
}

/** Maximum per-checkout/per-repository entries retained in `worktreeCatalogs` and `recordedCatalogs` (LRU evicted). */
export const MAX_CACHED_CATALOGS = 64;

/** Touch `key` in an LRU `Map` (moving it to most-recently-used) and return its value. */
export function lruGet<K, V>(map: Map<K, V>, key: K): V | undefined {
  const value = map.get(key);
  if (value !== undefined) {
    map.delete(key);
    map.set(key, value);
  }
  return value;
}

/** Store `key` in a bounded LRU `Map`, evicting the least-recently-used entry past `MAX_CACHED_CATALOGS`. */
export function lruSet<K, V>(map: Map<K, V>, key: K, value: V): void {
  map.delete(key);
  map.set(key, value);
  while (map.size > MAX_CACHED_CATALOGS) {
    const oldest = map.keys().next().value;
    if (oldest === undefined) break;
    map.delete(oldest);
  }
}

/** Heavy, immutable map bundle of a folder-extended `RuleCatalog` shared across checkouts with identical rules. */
type SharedFolderCore = Pick<RuleCatalog, "documents" | "packs" | "packOf" | "sources" | "digest" | "notRun">;

/** Per-`installed` pool of shared map bundles, keyed by content + path identity; weakly held so unused sets GC. */
const sharedFolderCores = new WeakMap<RuleCatalog, Map<string, WeakRef<SharedFolderCore>>>();
/** Per-`installed` pool of full `RuleCatalog` objects matching core, skipped entries, and `ruleOrigins`. */
const sharedFolderCatalogs = new WeakMap<RuleCatalog, Map<string, WeakRef<RuleCatalog>>>();

function poolFor<T extends object>(pools: WeakMap<RuleCatalog, Map<string, WeakRef<T>>>, installed: RuleCatalog): Map<string, WeakRef<T>> {
  let pool = pools.get(installed);
  if (pool === undefined) {
    pool = new Map();
    pools.set(installed, pool);
  } else if (pool.size > MAX_CACHED_CATALOGS) {
    for (const [entryKey, ref] of pool) {
      if (ref.deref() === undefined) pool.delete(entryKey);
    }
  }
  return pool;
}

/**
 * Deduplication key for the four maps (`documents`, `packs`, `packOf`, `sources`) of `withFolderPack`:
 * includes `digest` (covering `installed.digest`, `packJson`, and every rule's `ruleDocumentDigest`), `.rerail`
 * file/include paths (so recorded `.rerail` rules under `created-rules/` share while distinct local `.rerail` files
 * keep their own checkout paths), and raw JSON code-rule `sources`.
 */
function folderCoreKey(digest: string, loaded: LoadedRulePack): string {
  const parts: string[] = [digest];
  for (const document of loaded.documents) {
    if (document.kind === "rerail") {
      parts.push(`rr\0${document.rule.id}\0${document.rule.path}\0${document.rule.includes.map(inc => inc.path).join("\0")}`);
    } else if (document.kind === "code" && loaded.sources.has(document.rule.id)) {
      parts.push(`src\0${document.rule.id}\0${stableJsonText(loaded.sources.get(document.rule.id)) ?? ""}`);
    }
  }
  return parts.join("\n");
}

function skippedSignature(skipped: readonly SkippedRulePack[]): string {
  return skipped.map(entry => `${entry.path}\0${entry.packageName ?? ""}\0${entry.version ?? ""}\0${entry.reason}`).join("\n");
}

function originsSignature(origins: ReadonlyMap<string, WorktreeRuleOrigin> | undefined): string {
  if (origins === undefined || origins.size === 0) return "";
  return [...origins.entries()]
    .sort(([left], [right]) => compareDeterministicStrings(left, right))
    .map(([id, origin]) => `${id}\0${origin.kind}\0${origin.checkoutPath}`)
    .join("\n");
}

/**
 * `installed` with the folder's pack added and the rule documents it left out reported in `skipped`, deduplicated
 * across checkouts with identical rule sets: identical rule sets with matching `skipped` and `ruleOrigins` return
 * the exact same `RuleCatalog` reference, and identical rule sets whose `ruleOrigins` or `skipped` differ still share
 * the exact same `documents`, `packs`, `packOf`, and `sources` Maps in memory.
 */
function withFolderPack(
  installed: RuleCatalog,
  loaded: LoadedRulePack | undefined,
  skipped: readonly SkippedRulePack[],
  ruleOrigins?: ReadonlyMap<string, WorktreeRuleOrigin>,
): RuleCatalog {
  if (loaded === undefined) {
    if (skipped.length === 0) return installed;
    const catalogPool = poolFor(sharedFolderCatalogs, installed);
    const fullKey = `empty\0${skippedSignature(skipped)}`;
    const existing = catalogPool.get(fullKey)?.deref();
    if (existing !== undefined) return existing;
    const created: RuleCatalog = { ...installed, skipped: [...installed.skipped, ...skipped] };
    catalogPool.set(fullKey, new WeakRef(created));
    return created;
  }
  const digest = `sha256:${createHash("sha256").update(`${installed.digest}\0${catalogDigest([loaded])}`).digest("hex")}`;
  const coreKey = folderCoreKey(digest, loaded);
  const fullKey = `${coreKey}\0${skippedSignature(skipped)}\0${originsSignature(ruleOrigins)}`;
  const catalogPool = poolFor(sharedFolderCatalogs, installed);
  const existingCatalog = catalogPool.get(fullKey)?.deref();
  if (existingCatalog !== undefined) return existingCatalog;

  const corePool = poolFor(sharedFolderCores, installed);
  let core = corePool.get(coreKey)?.deref();
  if (core === undefined) {
    const ids = loaded.documents.map(document => document.rule.id);
    core = {
      documents: new Map([...installed.documents, ...loaded.documents.map(document => [document.rule.id, document] as const)]),
      packs: new Map([...installed.packs.values(), loaded.pack].sort(compareRulePacks).map(pack => [pack.id, pack] as const)),
      packOf: new Map([...installed.packOf, ...ids.map(id => [id, loaded.pack.id] as const)]),
      sources: new Map([...installed.sources, ...loaded.sources]),
      digest,
      notRun: installed.notRun,
    };
    corePool.set(coreKey, new WeakRef(core));
  }
  const catalog: RuleCatalog = { ...core, skipped: [...installed.skipped, ...skipped] };
  if (ruleOrigins !== undefined && ruleOrigins.size > 0) catalogRuleOrigins.set(catalog, ruleOrigins);
  catalogPool.set(fullKey, new WeakRef(catalog));
  return catalog;
}

/**
 * `installed` with the rule documents directly in `directory` added as the pack `identity` (`readFolderPack`); a file
 * left out, or the whole pack, is in `skipped` with why. `installed` itself when the folder holds no rule document.
 */
export function folderPackCatalog(installed: RuleCatalog, directory: string, identity: FolderPackIdentity, describe: RerailDescriber = describeKept): RuleCatalog {
  const files = (ruleFilesIn(directory) ?? []).filter(file => !(identity.notRules ?? []).includes(file.name));
  const { loaded, skipped } = readFolderPack(installed, directory, files, describe, identity);
  return withFolderPack(installed, loaded, skipped);
}

/**
 * Each checkout's catalog as last built, by its top level and whether recorded files were given (two callers read the
 * folder alone), with the installed catalog, stamp, and single-pass recording snapshot it was built from.
 */
const worktreeCatalogs = new Map<string, {
  readonly installed: RuleCatalog;
  readonly stamp: string;
  readonly catalog: RuleCatalog;
  readonly snapshot: CheckoutRuleSnapshot;
}>();
checkoutRecords(worktreeCatalogs, key => key.split("\0", 1)[0]!);

/** Origin of every `worktree`-pack rule in a catalog built by {@link worktreeRuleCatalog} or {@link recordedRuleCatalog}. */
const catalogRuleOrigins = new WeakMap<RuleCatalog, ReadonlyMap<string, WorktreeRuleOrigin>>();

/** Where `ruleId` in `catalog`'s `worktree` pack came from (`own` checkout vs `main` recorded copy); undefined otherwise. */
export function worktreeRuleOrigin(catalog: RuleCatalog, ruleId: string): WorktreeRuleOrigin | undefined {
  return catalogRuleOrigins.get(catalog)?.get(ruleId);
}

/** Cheap stamp of recorded files: uses stored `payloadHash` when available instead of joining full rule texts. */
export function recordedFilesStamp(recorded: readonly RuleFile[]): string {
  return recorded.map(file => `${file.name}\0${file.recorded?.checkoutPath ?? ""}\0${file.recorded?.payloadHash ?? file.path}\0${file.problem ?? ""}\0${file.recorded?.payloadHash === undefined ? (file.text ?? "") : ""}`).join("\n");
}

/**
 * Whether `directory` exists on disk as a directory (even if unreadable/unlistable). Read from the disk
 * (`diskRuleFileReads`): only a snapshot no catalog is kept for asks it.
 */
function directoryExists(directory: string): boolean {
  try {
    return diskRuleFileReads().lstat(directory).isDirectory();
  } catch (error) {
    const code = (error as NodeJS.ErrnoException).code;
    return code === "EACCES" || code === "EPERM";
  }
}

function recordedCatalogKey(checkoutRoot: string): string {
  return `${checkoutRoot}\0recorded`;
}

/** Which views of this checkout's rules the cache holds, without reading or refreshing either one. */
export function heldWorktreeCatalogs(checkoutRoot: string): { own: boolean; recorded: boolean } {
  return { own: worktreeCatalogs.has(checkoutRoot), recorded: worktreeCatalogs.has(recordedCatalogKey(checkoutRoot)) };
}

/** Drops cached worktree catalog entries for `checkoutRoot` (e.g. when a removed worktree is pruned). */
export function forgetCheckoutCatalog(checkoutRoot: string): void {
  worktreeCatalogs.delete(checkoutRoot);
  worktreeCatalogs.delete(recordedCatalogKey(checkoutRoot));
}

/** Number of checkout entries currently held in `worktreeCatalogs` (exposed for cache-bound testing). */
export function worktreeCatalogCacheSize(): number {
  return worktreeCatalogs.size;
}

/**
 * Single-pass bounded read of `checkoutRoot`'s own `.rerail/rules/` folder, returning its catalog alongside the exact
 * validated loaded files, own file ids, and whether the folder could not be listed (permission error or >5,000 entries).
 */
export function readCheckoutRuleSnapshot(
  installed: RuleCatalog,
  checkoutRoot: string,
  describe: RerailDescriber = describeKept,
  coreVersion?: string,
): CheckoutRuleSnapshot {
  worktreeRuleCatalog(installed, checkoutRoot, describe, [], coreVersion);
  const cached = lruGet(worktreeCatalogs, checkoutRoot);
  if (cached !== undefined && cached.installed === installed) return cached.snapshot;
  return {
    catalog: installed,
    loadedOwnFiles: new Map(),
    ownFileIds: new Map(),
    unreadableFolder: directoryExists(worktreeRulesDirectory(checkoutRoot)),
  };
}

/**
 * A stamp of the files the checkout's loaded `.rerail` rules include (its own `lib/` beside them, and core's library):
 * the `.rerail` runner reads them from disk, so an edit to one reads the rules again. The folder's stamp sees every file
 * in the folder and below it ({@link folderStamps}), not core's library.
 */
function includesStamp(catalog: RuleCatalog, reads: RuleFileReads): string {
  const pack = catalog.packs.get(WORKTREE_PACK_ID);
  if (!isWorktreePack(pack)) return "";
  return pack!.rules.flatMap(rule => {
    const document = catalog.documents.get(rule.id);
    return document?.kind === "rerail" ? document.rule.includes.map(file => file.path) : [];
  }).map(path => {
    try {
      return `${path}\0${fileStamp(reads.lstat(path))}`;
    } catch {
      return `${path}\0`;
    }
  }).join("\n");
}

/**
 * The catalog of the checkout whose top level is `checkoutRoot`: `installed` plus the checkout's own rules
 * (`.rerail/rules`) and the `recorded` files other checkouts of its repository hold (`recorded-rules.ts`), each one
 * its own folder holds no rule of; `installed` itself when there is neither. The same object is returned until
 * `installed`, `recorded` or a file in the folder or below it changes, so what is derived from a catalog (configured
 * rules) is reused. A folder holding more entries than a read lists is stamped no further and read not at all: it is in
 * `skipped`, with why. Callers verifying their own writes pass `currentRuleFileReads()` for current folder and include
 * stamps even before asynchronous watch notices arrive.
 */
export function worktreeRuleCatalog(
  installed: RuleCatalog,
  checkoutRoot: string,
  describe: RerailDescriber = describeKept,
  recorded: readonly RuleFile[] = [],
  coreVersion?: string,
  reads: RuleFileReads = ruleFileReads(),
): RuleCatalog {
  const key = recorded.length === 0 ? checkoutRoot : `${checkoutRoot}\0recorded`;
  const directory = rulesFolder(checkoutRoot, reads);
  const manifestStamp = repositoryManifestStamp(checkoutRoot);
  if (directory === undefined && recorded.length === 0 && manifestStamp === "-") {
    worktreeCatalogs.delete(key);
    return installed;
  }
  const resolvedCore = manifestStamp === "-" ? "" : (coreVersion ?? runningCoreVersion());
  let folderStamp = "";
  let tooMany: string | undefined;
  if (directory !== undefined) {
    try {
      folderStamp = folderStamps(directory, "", entryBudget(), reads).join("\n");
    } catch (error) {
      if (!(error instanceof TooManyRuleEntriesError)) throw error;
      folderStamp = TOO_MANY_ENTRIES_STAMP;
      tooMany = `it ${error.message}`;
    }
  }
  const recordedStamp = recordedFilesStamp(recorded);
  const stampOf = (catalog: RuleCatalog): string => `${resolvedCore}\0${manifestStamp}\n${folderStamp}\n${recordedStamp}\n${includesStamp(catalog, reads)}`;
  const cached = lruGet(worktreeCatalogs, key);
  if (cached !== undefined && cached.installed === installed && cached.stamp === stampOf(cached.catalog)) return cached.catalog;
  if (manifestStamp !== "-") {
    const manifest = checkRepositoryManifest(checkoutRoot, resolvedCore);
    if (!manifest.ok) {
      const alreadyReported = installed.skipped.some(entry => entry.path === manifest.path && entry.reason === manifest.reason);
      const manifestSkipped: SkippedRulePack[] = alreadyReported
        ? []
        : [{ path: manifest.path, packageName: null, version: null, reason: manifest.reason }];
      const catalog = withFolderPack(installed, undefined, manifestSkipped);
      // Treat the folder as unreadable for recording so `recordCheckout` preserves existing `checkout_rule_files` rows.
      const snapshot: CheckoutRuleSnapshot = {
        catalog,
        loadedOwnFiles: new Map(),
        ownFileIds: new Map(),
        unreadableFolder: true,
      };
      lruSet(worktreeCatalogs, key, { installed, stamp: stampOf(catalog), catalog, snapshot });
      return catalog;
    }
  }
  const ownDirectory = worktreeRulesDirectory(checkoutRoot);
  let unreadableFolder = tooMany !== undefined;
  let own: readonly RuleFile[] = [];
  if (directory !== undefined && tooMany === undefined) {
    const listed = ruleFilesIn(directory);
    if (listed === undefined) unreadableFolder = true;
    else own = listed;
  }
  // A row the checkout itself gave stays recorded while its file is broken, for the other checkouts; never for its own.
  const fromElsewhere = recorded.filter(file => file.recorded === undefined || file.recorded.checkoutPath !== checkoutRoot);
  const read = readFolderPack(installed, directory ?? ownDirectory, [...own, ...fromElsewhere], describe, WORKTREE_IDENTITY, checkoutRoot);
  const skipped = tooMany === undefined ? read.skipped : [{ path: directory!, packageName: null, version: null, reason: tooMany }, ...read.skipped];
  const catalog = withFolderPack(installed, read.loaded, skipped, read.ruleOrigins);
  const snapshot: CheckoutRuleSnapshot = {
    catalog,
    loadedOwnFiles: read.loadedOwnFiles,
    ownFileIds: read.ownFileIds,
    unreadableFolder,
  };
  lruSet(worktreeCatalogs, key, { installed, stamp: stampOf(catalog), catalog, snapshot });
  return catalog;
}

/** Each repository's catalog of its recorded rules alone, as last built (`recordedRuleCatalog`). */
const recordedCatalogs = new Map<string, { readonly installed: RuleCatalog; readonly stamp: string; readonly catalog: RuleCatalog }>();

/**
 * The catalog of the repository `repositoryKey` read with no checkout (the dashboard's repository view, the repository
 * list's counts): `installed` plus the rules recorded from its checkouts (`recorded`, `recorded-rules.ts`) as the pack
 * `worktree`; `installed` itself when none is recorded. The same object is returned until `installed` or `recorded`
 * changes.
 */
export function recordedRuleCatalog(installed: RuleCatalog, repositoryKey: string, recorded: readonly RuleFile[], describe: RerailDescriber = describeKept): RuleCatalog {
  if (recorded.length === 0) {
    recordedCatalogs.delete(repositoryKey);
    return installed;
  }
  const stamp = recordedFilesStamp(recorded);
  const cached = lruGet(recordedCatalogs, repositoryKey);
  if (cached !== undefined && cached.installed === installed && cached.stamp === stamp) return cached.catalog;
  const read = readFolderPack(installed, WORKTREE_RULES_FOLDER, recorded, describe, WORKTREE_IDENTITY);
  const catalog = withFolderPack(installed, read.loaded, read.skipped, read.ruleOrigins);
  lruSet(recordedCatalogs, repositoryKey, { installed, stamp, catalog });
  return catalog;
}

export function rrPayloadHash(inputs: RrPolicySource["inputs"]): string {
  return `sha256:${createHash("sha256").update(JSON.stringify(inputs.map(input => input.sha256))).digest("hex")}`;
}

/** The worktree catalog including its relational policies for headless scans. */
export function worktreeScanCatalog(installed: RuleCatalog, root: string, fromRef?: {
  json: readonly RuleFile[];
  rr: readonly RuleFile[];
  readJson(path: string): unknown;
}, inspect = (path: string) => loadNativeBinding().inspectRrPolicy(path)): RuleCatalog {
  const base = (() => {
    if (fromRef === undefined) return worktreeRuleCatalog(installed, root);
    const skipped: SkippedRulePack[] = [];
    const leaveOut = (path: string, reason: string): void => {
      skipped.push({ path, packageName: null, version: null, reason });
    };
    if (fromRef.json.length === 0) return withFolderPack(installed, undefined, skipped);
    const holder = installed.packs.get(WORKTREE_PACK_ID);
    if (holder !== undefined) {
      leaveOut(WORKTREE_RULES_FOLDER, `pack id ${WORKTREE_PACK_ID} is taken by ${holder.packageName ?? holder.id}`);
      return withFolderPack(installed, undefined, skipped);
    }
    const documents: RuleDocument[] = [];
    const sources = new Map<string, unknown>();
    const fileOf = new Map<string, string>();
    let compile = true;
    for (const file of fromRef.json) {
      const unread = fileProblem(file);
      if (unread !== undefined) {
        leaveOut(file.path, unread);
        continue;
      }
      let source: unknown;
      let document: RuleDocument;
      try {
        source = fromRef.readJson(file.path);
        document = parseRuleDocument(source, file.path);
      } catch (error) {
        leaveOut(file.path, documentProblem(error));
        continue;
      }
      const problem = readProblem({ document, source }, installed, fileOf, compile);
      if (problem === ENGINE_UNAVAILABLE) compile = false;
      else if (problem !== undefined) {
        leaveOut(file.path, problem);
        continue;
      }
      fileOf.set(document.rule.id, file.name);
      documents.push(document);
      if (document.kind === "code") sources.set(document.rule.id, source);
    }
    if (documents.length === 0) return withFolderPack(installed, undefined, skipped);
    const pack: RulePack = {
      id: WORKTREE_IDENTITY.id,
      name: WORKTREE_IDENTITY.name,
      version: null,
      packageName: null,
      publisher: WORKTREE_IDENTITY.publisher,
      category: "repository",
      // As a folder of rules: no pack.json says, so the dashboard reads its rules' languages.
      languages: [],
      covers: WORKTREE_IDENTITY.covers,
      reason: WORKTREE_IDENTITY.reason,
      match: { any: [{ files: [`${WORKTREE_IDENTITY.folder}/*.json`, `${WORKTREE_IDENTITY.folder}/*${RERAIL_DOCUMENT_EXTENSION}`], label: WORKTREE_IDENTITY.folder }] },
      honourSuppressionComments: true,
      rules: documents.map(document => packRuleOf(document, WORKTREE_IDENTITY.group)),
    };
    const loaded: LoadedRulePack = { pack, packageJson: undefined, documents, sources, packJson: { ...pack, rules: [...pack.rules] } };
    return withFolderPack(installed, loaded, skipped);
  })();
  if (fromRef === undefined && repositoryManifestStamp(root) !== "-" && !checkRepositoryManifest(root).ok) return base;
  const dir = rulesFolder(root);
  const loadedRerailPaths = new Set(
    [...base.documents.values()].flatMap(document => document.kind === "rerail" ? [document.rule.path] : []),
  );
  const files = (fromRef?.rr ?? (dir === undefined ? undefined : ruleFilesIn(dir)?.filter(file => file.name.endsWith(RERAIL_DOCUMENT_EXTENSION))))
    ?.filter(file => !loadedRerailPaths.has(file.path));
  if (!files?.length) return base;
  const rrPolicies: RrPolicySource[] = [];
  // The checkout's catalog leaves its `.rerail` files out (`leftOutRerailFiles`); a scan runs them, so each is
  // skipped only for why it could not be read here.
  const running = new Set(files.map(file => file.path));
  const skipped = base.skipped.filter(entry => !running.has(entry.path));
  for (const file of files) {
    try {
      if (!file.regular || file.size > MAX_RULE_DOCUMENT_BYTES) throw new Error("expected a regular policy file of at most 1 MiB");
      const { metadata, programInputs } = JSON.parse(inspect(file.path)) as {
        metadata: { policies: { id: string }[]; settings: [string, string][] };
        programInputs: RrPolicySource["inputs"];
      };
      const policy = metadata.policies[0];
      if (metadata.policies.length !== 1 || policy === undefined) throw new Error("expected one .policy declaration");
      if (base.documents.has(policy.id) || rrPolicies.some(rule => rule.id === policy.id)) throw new Error(`duplicate policy ID ${policy.id}`);
      const configured = metadata.settings.find(([key]) => key === "mode")?.[1];
      const mode = configured === "steer" || configured === "block" ? configured : "log";
      rrPolicies.push({ id: policy.id, path: file.path, payloadHash: rrPayloadHash(programInputs), mode, inputs: programInputs });
    } catch (error) {
      skipped.push({ path: file.path, packageName: null, version: null, reason: error instanceof Error ? error.message : String(error) });
    }
  }
  return { ...base, rrPolicies, skipped };
}
