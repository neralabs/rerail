/**
 * A repository's own rules: the rule documents in `<checkout>/.rerail/rules/`, JSON or `.rerail`, read as one rule pack,
 * `worktree`, that each checkout's catalog holds for its own folder and that runs there for the whole checkout without
 * being added (docs/rule-packs.md, "A repository's own rules"). The files another checkout of the repository holds reach
 * it as Rerail recorded them (`recorded-rules.ts`): a rule the checkout's own folder holds is read from there.
 * The folder is read again whenever a file in it is added, removed or changed, so an edit applies on the next event.
 */
import { createHash } from "node:crypto";
import { lstatSync, readdirSync, type Dirent, type Stats } from "node:fs";
import { lstat, opendir } from "node:fs/promises";
import { dirname, join } from "node:path";
import { ZodError } from "zod";
import { CodeRuleCompileError, EngineUnavailableError, storableCodeRule } from "../code-rule/code-rule-compile.js";
import { compareDeterministicStrings } from "../stable-json.js";
import type { RrDescription } from "../rr/rr-runner.js";
import type { RuleCatalog, SkippedRulePack } from "./repository-model.js";
import { catalogDigest } from "./rule-catalog.js";
import {
  entryBudget,
  listRulesFolder,
  MAX_RULE_FILE_BYTES,
  parseRuleDocument,
  readJsonDocument,
  readRuleFileText,
  TooManyRuleEntriesError,
  type EntryBudget,
} from "./rule-documents.js";
import { compareRulePacks, type LoadedRulePack, type RulePack, type RulePackLocalSource, type RulePackRule } from "./rule-packs.js";
import { createdRerailRuleOf, describeKept, policyIdOf } from "./rerail-rules/created-rerail-rule.js";
import { RERAIL_DOCUMENT_EXTENSION, type RerailDescriber } from "./rerail-rules/rerail-rule.js";
import { ruleKindOf, type RuleDocument } from "./rule-store.js";

/** Where a checkout keeps its own rules, relative to its top level. */
export const WORKTREE_RULES_FOLDER = ".rerail/rules";
/** The id of the pack a checkout's own rules form; settings name it as they name any pack. */
export const WORKTREE_PACK_ID = "worktree";
/**
 * The publisher of a checkout's own rules. No npm package can have it: a package's publisher is `rerail`, an `@scope`
 * or a name starting `rerail-pack-` (`rulePackPublisher`).
 */
export const WORKTREE_PUBLISHER = "worktree";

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
  /**
   * Set for a file another checkout of the repository holds, as Rerail recorded it (`recorded-rules.ts`): `from` is
   * that file's path, which a reason it is left out names. A rule the checkout's own folder holds is not read from it.
   */
  readonly recorded?: { readonly from: string };
}

/** A file's stamp: it changes when the file is edited, replaced or becomes something other than a regular file. */
export const fileStamp = (info: Stats): string => `${info.mtimeMs}:${info.size}:${info.mode}`;

/** The names in the rules folder that the catalog reads, the `.json` and `.rerail` entries, in the order it reads them. */
const ruleNames = (names: readonly string[]): string[] =>
  names.filter(name => name.endsWith(".json") || name.endsWith(RERAIL_DOCUMENT_EXTENSION)).sort(compareDeterministicStrings);

/**
 * The checkout's rules folder, or undefined when there is none. A symbolic link is never followed, for `.rerail` or the
 * folder, so the rules a checkout runs are files inside it.
 */
function rulesFolder(checkoutRoot: string): string | undefined {
  const directory = worktreeRulesDirectory(checkoutRoot);
  try {
    return lstatSync(join(checkoutRoot, ".rerail")).isDirectory() && lstatSync(directory).isDirectory() ? directory : undefined;
  } catch {
    return undefined;
  }
}

/**
 * The `.json` and `.rerail` entries directly in `directory`, by name; undefined when it is not a folder. A symbolic
 * link is never followed, for the folder or a file.
 */
export function ruleFilesIn(directory: string): readonly RuleFile[] | undefined {
  try {
    if (!lstatSync(directory).isDirectory()) return undefined;
    return ruleNames(readdirSync(directory)).map(name => {
      const path = join(directory, name);
      const info = lstatSync(path);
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
 * thread however large the folder is.
 */
export function folderStamps(directory: string, folder = "", budget: EntryBudget = entryBudget()): string[] {
  return (listRulesFolder(join(directory, folder), budget) ?? []).flatMap(entry => {
    const path = folder === "" ? entry.name : `${folder}/${entry.name}`;
    if (entry.isDirectory()) return folderStamps(directory, path, budget);
    try {
      return [`${path}\0${fileStamp(lstatSync(join(directory, path)))}`];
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
 * Each entry in the checkout's rules folder and below it by path and stamp ({@link folderStamps}), as
 * {@link worktreeRuleCatalog} reads them, read without blocking: it changes when that catalog would read the rules
 * again, but for an edit of core's library, which only a Rerail update makes. Empty when there is no rules folder; one
 * stamp, whatever is in it, for a folder past the entries a read lists, which that catalog refuses.
 */
export async function worktreeRulesStamp(checkoutRoot: string): Promise<string> {
  const directory = worktreeRulesDirectory(checkoutRoot);
  try {
    if (!(await lstat(join(checkoutRoot, ".rerail"))).isDirectory() || !(await lstat(directory)).isDirectory()) return "";
    return (await folderStampsAsync(directory)).join("\n");
  } catch (error) {
    return error instanceof TooManyRuleEntriesError ? TOO_MANY_ENTRIES_STAMP : "";
  }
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
  return { id: document.rule.id, kind: ruleKindOf(document), title, group, mode: document.rule.mode, on: true };
}

/** Whether `file` is written in `.rerail`. */
const isRerailFile = (file: RuleFile): boolean => file.name.endsWith(RERAIL_DOCUMENT_EXTENSION);

/**
 * A rule file's document as read, with its document as written for a JSON code rule; or why it is left out, and
 * whether only while the daemon reads it (`beingRead`).
 */
type ReadFile = { readonly document: RuleDocument; readonly source: unknown } | { readonly problem: string; readonly beingRead?: boolean };

/**
 * The rule file `file`: a JSON rule document, or a `.rerail` rule as the engine read it (`described`, by path), with
 * the limits a pack's `.rerail` rule has (`createdRerailRuleOf`).
 */
function readRuleFile(file: RuleFile, described: ReadonlyMap<string, RrDescription>): ReadFile {
  try {
    if (!isRerailFile(file)) {
      const source = readJsonDocument(file.path, file.text);
      return { document: parseRuleDocument(source, file.recorded?.from ?? file.path), source };
    }
    const read = createdRerailRuleOf(described.get(file.path)!, readRuleFileText(file.path));
    return read.ok ? { document: { kind: "rerail", rule: read.rule }, source: undefined } : { problem: read.reason, beingRead: read.beingRead === true };
  } catch (error) {
    return { problem: documentProblem(error) };
  }
}

/** The engine's reading of each `.rerail` file among `files`, by path, in one call. */
function describedRerailFiles(files: readonly RuleFile[], describe: RerailDescriber): ReadonlyMap<string, RrDescription> {
  const paths = files.filter(isRerailFile).map(file => file.path);
  const rows = describe(paths);
  return new Map(paths.map((path, at) => [path, rows[at]!] as const));
}

/** Why a file in the rules folder is left out unread: it is not a regular file, or it is larger than 1 MiB. */
function fileProblem(file: RuleFile): string | undefined {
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

/** The id the folder's own file `file` names, read again for one that did not load; undefined where it names none. */
function namedId(file: RuleFile): string | undefined {
  try {
    const id = ruleIdOfText(file.name, file.text ?? readRuleFileText(file.path));
    return typeof id === "string" ? id : undefined;
  } catch {
    return undefined;
  }
}

/**
 * The documents of `files`, each read and checked on its own (`readFolderPack`), in file name order, with a JSON code
 * rule's document as written by its id; each that fails is given to `leaveOut` with why. `described`: the engine's
 * reading of each `.rerail` file among them that is read. A recorded file (`RuleFile.recorded`) comes after the folder's
 * own and is passed over where one of them names its id, whether that one loaded or not: a file broken mid-edit leaves
 * its rule out of its own checkout, as before, instead of running the copy recorded elsewhere.
 */
function readDocuments(
  installed: RuleCatalog,
  files: readonly RuleFile[],
  described: ReadonlyMap<string, RrDescription>,
  leaveOut: (path: string, reason: string, beingRead: boolean) => void,
): { documents: RuleDocument[]; sources: Map<string, unknown> } {
  const documents: RuleDocument[] = [];
  const sources = new Map<string, unknown>();
  const fileOf = new Map<string, string>();
  // The ids the folder's own files name, those that did not load included.
  const ownIds = new Set<string>();
  let compile = true;
  for (const file of files) {
    const unread = fileProblem(file);
    const read = unread === undefined ? readRuleFile(file, described) : { problem: unread };
    if (file.recorded !== undefined) {
      if ("document" in read && ownIds.has(read.document.rule.id)) continue;
    } else {
      const id = "document" in read ? read.document.rule.id : namedId(file);
      if (id !== undefined) ownIds.add(id);
    }
    const problem = readProblem(read, installed, fileOf, compile);
    if (problem === ENGINE_UNAVAILABLE) compile = false;
    else if (problem !== undefined) {
      leaveOut(file.recorded?.from ?? file.path, problem, "problem" in read && read.beingRead === true);
      continue;
    }
    const { document, source } = read as Extract<ReadFile, { document: RuleDocument }>;
    fileOf.set(document.rule.id, file.name);
    documents.push(document);
    if (document.kind === "code") sources.set(document.rule.id, source);
  }
  return { documents, sources };
}

/**
 * What a folder of rule documents is called as a pack, and where it came from: the checkout's own rules
 * (`WORKTREE_IDENTITY`), or a folder `.rerail/packs.json` lists that has no `pack.json` (`packs-file.ts`).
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
function readFolderPack(installed: RuleCatalog, directory: string, files: readonly RuleFile[], describe: RerailDescriber, identity: FolderPackIdentity): { loaded: LoadedRulePack | undefined; skipped: SkippedRulePack[] } {
  const skipped: SkippedRulePack[] = [];
  const leaveOut = (path: string, reason: string, beingRead = false): void => {
    skipped.push({ path, packageName: null, version: null, reason, ...(beingRead ? { beingRead: true } : {}) });
  };
  if (files.length === 0) return { loaded: undefined, skipped };
  const holder = installed.packs.get(identity.id);
  if (holder !== undefined) {
    leaveOut(directory, `pack id ${identity.id} is taken by ${holder.packageName ?? holder.localSource?.path ?? holder.id}`);
    return { loaded: undefined, skipped };
  }
  const described = describedRerailFiles(files.filter(file => fileProblem(file) === undefined), describe);
  const { documents, sources } = readDocuments(installed, files, described, leaveOut);
  if (documents.length === 0) return { loaded: undefined, skipped };
  const pack: RulePack = {
    id: identity.id,
    name: identity.name,
    version: null,
    packageName: null,
    publisher: identity.publisher,
    ...(identity.localSource === undefined ? {} : { localSource: identity.localSource }),
    category: "repository",
    covers: identity.covers,
    reason: identity.reason,
    match: { any: [{ files: [`${identity.folder}/*.json`, `${identity.folder}/*${RERAIL_DOCUMENT_EXTENSION}`], label: identity.folder }] },
    honourSuppressionComments: true,
    rules: documents.map(document => packRuleOf(document, identity.group)),
  };
  const { localSource: _, ...packJson } = pack;
  return { loaded: { pack, packageJson: undefined, documents, sources, packJson: { ...packJson, rules: [...pack.rules] } }, skipped };
}

/** `installed` with the folder's pack added and the rule documents it left out reported in `skipped`. */
function withFolderPack(installed: RuleCatalog, loaded: LoadedRulePack | undefined, skipped: readonly SkippedRulePack[]): RuleCatalog {
  if (loaded === undefined) return skipped.length === 0 ? installed : { ...installed, skipped: [...installed.skipped, ...skipped] };
  const ids = loaded.documents.map(document => document.rule.id);
  return {
    documents: new Map([...installed.documents, ...loaded.documents.map(document => [document.rule.id, document] as const)]),
    packs: new Map([...installed.packs.values(), loaded.pack].sort(compareRulePacks).map(pack => [pack.id, pack] as const)),
    packOf: new Map([...installed.packOf, ...ids.map(id => [id, loaded.pack.id] as const)]),
    sources: new Map([...installed.sources, ...loaded.sources]),
    digest: `sha256:${createHash("sha256").update(`${installed.digest}\0${catalogDigest([loaded])}`).digest("hex")}`,
    skipped: [...installed.skipped, ...skipped],
    notRun: installed.notRun,
  };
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
 * folder alone), with the installed catalog and the stamp it was built from.
 */
const worktreeCatalogs = new Map<string, { readonly installed: RuleCatalog; readonly stamp: string; readonly catalog: RuleCatalog }>();

/**
 * A stamp of the files the checkout's loaded `.rerail` rules include (its own `lib/` beside them, and core's library):
 * the `.rerail` runner reads them from disk, so an edit to one reads the rules again. The folder's stamp sees every file
 * in the folder and below it ({@link folderStamps}), not core's library.
 */
function includesStamp(catalog: RuleCatalog): string {
  const pack = catalog.packs.get(WORKTREE_PACK_ID);
  if (!isWorktreePack(pack)) return "";
  return pack!.rules.flatMap(rule => {
    const document = catalog.documents.get(rule.id);
    return document?.kind === "rerail" ? document.rule.includes.map(file => file.path) : [];
  }).map(path => {
    try {
      return `${path}\0${fileStamp(lstatSync(path))}`;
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
 * `skipped`, with why.
 */
export function worktreeRuleCatalog(
  installed: RuleCatalog, checkoutRoot: string, describe: RerailDescriber = describeKept, recorded: readonly RuleFile[] = [],
): RuleCatalog {
  const key = recorded.length === 0 ? checkoutRoot : `${checkoutRoot}\0recorded`;
  const directory = rulesFolder(checkoutRoot);
  if (directory === undefined && recorded.length === 0) {
    worktreeCatalogs.delete(key);
    return installed;
  }
  let folderStamp = "";
  let tooMany: string | undefined;
  if (directory !== undefined) {
    try {
      folderStamp = folderStamps(directory).join("\n");
    } catch (error) {
      if (!(error instanceof TooManyRuleEntriesError)) throw error;
      folderStamp = TOO_MANY_ENTRIES_STAMP;
      tooMany = `it ${error.message}`;
    }
  }
  const recordedStamp = recorded.map(file => `${file.name}\0${file.path}\0${file.text ?? ""}`).join("\n");
  const stampOf = (catalog: RuleCatalog): string => `${folderStamp}\n${recordedStamp}\n${includesStamp(catalog)}`;
  const cached = worktreeCatalogs.get(key);
  if (cached !== undefined && cached.installed === installed && cached.stamp === stampOf(cached.catalog)) return cached.catalog;
  const ownDirectory = worktreeRulesDirectory(checkoutRoot);
  const own = directory === undefined || tooMany !== undefined ? [] : ruleFilesIn(directory) ?? [];
  // A row the checkout itself gave stays recorded while its file is broken, for the other checkouts; never for its own.
  const fromElsewhere = recorded.filter(file => file.recorded === undefined || dirname(file.recorded.from) !== ownDirectory);
  const read = readFolderPack(installed, directory ?? ownDirectory, [...own, ...fromElsewhere], describe, WORKTREE_IDENTITY);
  const skipped = tooMany === undefined ? read.skipped : [{ path: directory!, packageName: null, version: null, reason: tooMany }, ...read.skipped];
  const catalog = withFolderPack(installed, read.loaded, skipped);
  worktreeCatalogs.set(key, { installed, stamp: stampOf(catalog), catalog });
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
  const stamp = recorded.map(file => `${file.name}\0${file.path}\0${file.text ?? ""}`).join("\n");
  const cached = recordedCatalogs.get(repositoryKey);
  if (cached !== undefined && cached.installed === installed && cached.stamp === stamp) return cached.catalog;
  const read = readFolderPack(installed, WORKTREE_RULES_FOLDER, recorded, describe, WORKTREE_IDENTITY);
  const catalog = withFolderPack(installed, read.loaded, read.skipped);
  recordedCatalogs.set(repositoryKey, { installed, stamp, catalog });
  return catalog;
}
