/**
 * A repository's own rules: the rule documents in `<checkout>/.rerail/rules/`, JSON or `.rerail`, read as one rule pack,
 * `worktree`, that each checkout's catalog holds for its own folder and that runs there for the whole checkout without
 * being added (docs/rule-packs.md, "A repository's own rules"). Another checkout sees a file only once it is committed
 * and reaches that checkout.
 * The folder is read again whenever a file in it is added, removed or changed, so an edit applies on the next event.
 */
import { createHash } from "node:crypto";
import { lstatSync, readdirSync, type Dirent, type Stats } from "node:fs";
import { lstat, opendir } from "node:fs/promises";
import { join } from "node:path";
import { ZodError } from "zod";
import { CodeRuleCompileError, EngineUnavailableError, storableCodeRule } from "../code-rule/code-rule-compile.js";
import { compareDeterministicStrings } from "../stable-json.js";
import type { RrDescription } from "../rr/rr-runner.js";
import type { RrPolicySource, RuleCatalog, SkippedRulePack } from "./repository-model.js";
import { loadNativeBinding } from "../native/native.js";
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
import { createdRerailRuleOf, describeKept } from "./rerail-rules/created-rerail-rule.js";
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
      const source = readJsonDocument(file.path);
      return { document: parseRuleDocument(source, file.path), source };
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
 * The documents of `files`, each read and checked on its own (`readFolderPack`), in file name order, with a JSON code
 * rule's document as written by its id; each that fails is given to `leaveOut` with why. `described`: the engine's
 * reading of each `.rerail` file among them that is read.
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
  let compile = true;
  for (const file of files) {
    const unread = fileProblem(file);
    const read = unread === undefined ? readRuleFile(file, described) : { problem: unread };
    const problem = readProblem(read, installed, fileOf, compile);
    if (problem === ENGINE_UNAVAILABLE) compile = false;
    else if (problem !== undefined) {
      leaveOut(file.path, problem, "problem" in read && read.beingRead === true);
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

/** Each checkout's catalog as last built, with the installed catalog and the folder stamp it was built from. */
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
 * (`.rerail/rules`), or `installed` itself when the checkout has no such folder. The same object is returned until
 * `installed` or a file in the folder or below it changes, so what is derived from a catalog (configured rules) is reused.
 * A folder holding more entries than a read lists is stamped no further and read not at all: it is in `skipped`, with why.
 */
export function worktreeRuleCatalog(installed: RuleCatalog, checkoutRoot: string, describe: RerailDescriber = describeKept): RuleCatalog {
  const directory = rulesFolder(checkoutRoot);
  if (directory === undefined) {
    worktreeCatalogs.delete(checkoutRoot);
    return installed;
  }
  let folderStamp: string;
  let tooMany: string | undefined;
  try {
    folderStamp = folderStamps(directory).join("\n");
  } catch (error) {
    if (!(error instanceof TooManyRuleEntriesError)) throw error;
    folderStamp = TOO_MANY_ENTRIES_STAMP;
    tooMany = `it ${error.message}`;
  }
  const cached = worktreeCatalogs.get(checkoutRoot);
  if (cached !== undefined && cached.installed === installed && cached.stamp === `${folderStamp}\n${includesStamp(cached.catalog)}`) return cached.catalog;
  const { loaded, skipped } = tooMany === undefined
    ? readFolderPack(installed, directory, ruleFilesIn(directory) ?? [], describe, WORKTREE_IDENTITY)
    : { loaded: undefined, skipped: [{ path: directory, packageName: null, version: null, reason: tooMany }] };
  const catalog = withFolderPack(installed, loaded, skipped);
  worktreeCatalogs.set(checkoutRoot, { installed, stamp: `${folderStamp}\n${includesStamp(catalog)}`, catalog });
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
      covers: WORKTREE_IDENTITY.covers,
      reason: WORKTREE_IDENTITY.reason,
      match: { any: [{ files: [`${WORKTREE_IDENTITY.folder}/*.json`, `${WORKTREE_IDENTITY.folder}/*${RERAIL_DOCUMENT_EXTENSION}`], label: WORKTREE_IDENTITY.folder }] },
      honourSuppressionComments: true,
      rules: documents.map(document => packRuleOf(document, WORKTREE_IDENTITY.group)),
    };
    const loaded: LoadedRulePack = { pack, packageJson: undefined, documents, sources, packJson: { ...pack, rules: [...pack.rules] } };
    return withFolderPack(installed, loaded, skipped);
  })();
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
