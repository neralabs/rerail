/**
 * A repository's own rules (`.rerail/rules/`) in every checkout of it on this machine, committed or not (#1568). Rerail
 * keeps a copy of each checkout's rule files (`checkout_rule_files`, one row per checkout and file); the files, and the
 * branches and file operations that change them, are what counts, and the rows only follow them. Recording one checkout
 * never decides anything about another.
 *
 * What runs where is read from the rows: every checkout runs its own files from disk, and the main checkouts' rows
 * (a clone's own checkout, not a linked worktree), the one recorded first first where two hold a rule id
 * (`worktreeRuleCatalog` passes over any id its own folder names, and every row of its own). A linked worktree's rows run
 * nowhere else: they say what that checkout holds, for the dashboard, until its files reach a main checkout.
 *
 * A row follows its file (matched by its name and the rule id in it): written when the file loads; kept with the last
 * copy that loaded while the file is there but broken, so the other checkouts keep running it while it is fixed; gone
 * when the file is gone or names another id or none. A checkout whose folder cannot be listed keeps its rows. A
 * checkout gone from disk runs nowhere, and its rows go with it once Rerail forgets the checkout (`checkouts` cascade).
 */
import { createHash } from "node:crypto";
import { existsSync, lstatSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, relative, sep } from "node:path";
import { and, asc, eq } from "drizzle-orm";
import { withoutBusyWait, type RerailDatabase } from "../../storage/database.js";
import { isBusy } from "../../storage/sqlite-wal.js";
import { checkoutRuleFiles, checkouts } from "../../storage/schema.js";
import { compareDeterministicStrings, stableJsonText } from "../../stable-json.js";
import type { CheckoutContext, RepositoryKey, RuleCatalog } from "../repository-model.js";
import { readRuleFileText } from "../rule-documents.js";
import {
  createdRulesDirectory,
  storedRerailRuleOf,
  writtenRerailRule,
  type StoredRerailRule,
} from "../rerail-rules/created-rerail-rule.js";
import {
  isWorktreePack,
  ruleFilesIn,
  ruleIdOfText,
  WORKTREE_PACK_ID,
  WORKTREE_RULES_FOLDER,
  worktreeRuleCatalog,
  worktreeRulesDirectory,
  type RuleFile,
} from "../worktree-pack.js";

/** A recorded rule file: a JSON rule document's text, or a `.rerail` rule with the files it includes from beside it. */
export type RecordedRuleDocument =
  | { readonly kind: "json"; readonly text: string }
  | { readonly kind: "rerail"; readonly stored: StoredRerailRule };

/** One rule a checkout holds, as recorded: its file's name, the checkout and its document. */
export interface RecordedRepositoryRule {
  readonly ruleId: string;
  readonly fileName: string;
  readonly checkoutPath: string;
  readonly document: RecordedRuleDocument;
}

/** Per database file and checkout: the checkout's own catalog as last recorded, so an unchanged folder writes nothing. */
const lastRecorded = new Map<string, RuleCatalog>();

/** Whether `path` is a directory, without following a link at it. */
function isDirectory(path: string): boolean {
  try {
    return lstatSync(path).isDirectory();
  } catch {
    return false;
  }
}

/**
 * Whether the checkout at `checkoutPath` is a clone's own checkout: its `.git` is a folder, or it has none (a folder
 * outside Git). A linked worktree's (or a submodule's) `.git` is a file naming the clone's.
 */
export function isMainCheckout(checkoutPath: string): boolean {
  try {
    return !lstatSync(join(checkoutPath, ".git")).isFile();
  } catch {
    return true;
  }
}

/** An accepted checkout of a repository whose folder is on disk. */
export interface CheckoutOnDisk {
  readonly checkoutPath: string;
  readonly main: boolean;
}

/** The accepted checkouts of `repositoryKey` whose folders are on disk, main checkouts first, each by when it was recorded. */
export function checkoutsOnDisk(db: Pick<RerailDatabase, "select">, repositoryKey: RepositoryKey): CheckoutOnDisk[] {
  const found = db.select({ checkoutPath: checkouts.checkoutPath }).from(checkouts)
    .where(and(eq(checkouts.repositoryKey, repositoryKey), eq(checkouts.accepted, true)))
    .orderBy(asc(checkouts.createdAt), asc(checkouts.checkoutPath)).all()
    .filter(row => isDirectory(row.checkoutPath))
    .map(row => ({ checkoutPath: row.checkoutPath, main: isMainCheckout(row.checkoutPath) }));
  return [...found.filter(each => each.main), ...found.filter(each => !each.main)];
}

/**
 * The accepted main checkouts of `repositoryKey` whose folders are on disk, by when they were recorded: the ones whose
 * rows run elsewhere, in that order, and the first is where a rules dump's import writes them (`rule-bootstrap.ts`).
 */
export function mainCheckoutsOnDisk(db: Pick<RerailDatabase, "select">, repositoryKey: RepositoryKey): string[] {
  return checkoutsOnDisk(db, repositoryKey).filter(each => each.main).map(each => each.checkoutPath);
}

/** A rule file a checkout's folder holds that can be read, with its text and the id it names. */
interface HeldFile {
  readonly file: RuleFile;
  readonly text: string;
  readonly id: string;
}

/**
 * A checkout's rules folder as one read found it: each file that names an id (`held`), and what each file name names
 * (`ruleIdOfText`): an id, `null` for none, `undefined` where it cannot be told now (unreadable, or broken mid-edit).
 */
interface FolderRead {
  readonly held: readonly HeldFile[];
  readonly ids: ReadonlyMap<string, string | null | undefined>;
}

/**
 * The rules folder of the checkout at `checkoutPath` (`FolderRead`): empty where there is none, undefined where it is
 * there but cannot be listed now (no access, or a file removed between listing and reading it), so the checkout counts
 * as not read and its rows stand.
 */
function readFolder(checkoutPath: string): FolderRead | undefined {
  const directory = worktreeRulesDirectory(checkoutPath);
  const files = ruleFilesIn(directory);
  if (files === undefined) return isDirectory(directory) ? undefined : { held: [], ids: new Map() };
  const held: HeldFile[] = [];
  const ids = new Map<string, string | null | undefined>();
  for (const file of files) {
    let text: string | undefined;
    try {
      text = file.regular ? readRuleFileText(file.path) : undefined;
    } catch {
      text = undefined;
    }
    const id = text === undefined ? undefined : ruleIdOfText(file.name, text);
    ids.set(file.name, id);
    if (typeof id === "string") held.push({ file, text: text!, id });
  }
  return { held, ids };
}

/** A file the checkout's catalog loaded: its rule's id and its document as recorded. */
interface LoadedFile {
  readonly ruleId: string;
  readonly document: RecordedRuleDocument;
}

/** What the checkout's own catalog loaded, by file name: each rule from the file of `held` it loaded from. */
function loadedFiles(catalog: RuleCatalog, held: readonly HeldFile[]): Map<string, LoadedFile> {
  const pack = catalog.packs.get(WORKTREE_PACK_ID);
  const found = new Map<string, LoadedFile>();
  if (!isWorktreePack(pack)) return found;
  const loaded = new Set(pack!.rules.map(rule => rule.id));
  const taken = new Set<string>();
  // The first file by name that names an id is the one the catalog read it from (`readDocuments`).
  for (const { file, text, id } of held) {
    if (!loaded.has(id) || taken.has(id)) continue;
    const document = catalog.documents.get(id);
    if (document === undefined) continue;
    taken.add(id);
    found.set(file.name, {
      ruleId: id,
      document: document.kind === "rerail" ? { kind: "rerail", stored: storedRerailRuleOf(document.rule) } : { kind: "json", text },
    });
  }
  return found;
}

function payloadHashOf(rule: { readonly fileName: string; readonly document: RecordedRuleDocument }): string {
  return `sha256:${createHash("sha256").update(stableJsonText({ fileName: rule.fileName, document: rule.document })!).digest("hex")}`;
}

/**
 * Whether a row whose file did not load now stands: its file is still there and names its id, or cannot be told now
 * (broken mid-edit: the last copy that loaded keeps running in the other checkouts). A file that now names another id,
 * or none, or is gone, takes its row with it.
 */
function rowStands(row: { readonly ruleId: string; readonly fileName: string }, folder: FolderRead): boolean {
  if (!folder.ids.has(row.fileName)) return false;
  const id = folder.ids.get(row.fileName);
  return id === undefined || id === row.ruleId;
}

/** What a recording did: changed rows, found nothing to change, or found the database's write lock held and wrote nothing. */
export type Recording = "wrote" | "unchanged" | "busy";

/**
 * Records what the checkout at `checkoutPath` of `repositoryKey` holds now against its own rows, file by file (see the
 * module's comment). Writes only where a row changes, and never waits for the write lock another process holds: it runs
 * on reads (an event's checks, the dashboard), so it writes nothing then (`busy`) and is tried again.
 */
function recordCheckout(db: RerailDatabase, installed: RuleCatalog, repositoryKey: RepositoryKey, checkoutPath: string, now: number): Recording {
  const memoKey = `${db.$client.name}\0${checkoutPath}`;
  const catalog = worktreeRuleCatalog(installed, checkoutPath);
  if (lastRecorded.get(memoKey) === catalog) return "unchanged";
  const folder = readFolder(checkoutPath);
  if (folder === undefined) return "unchanged";
  const main = isMainCheckout(checkoutPath);
  const loaded = loadedFiles(catalog, folder.held);
  const rows = db.select({
    fileName: checkoutRuleFiles.fileName, ruleId: checkoutRuleFiles.ruleId, payloadHash: checkoutRuleFiles.payloadHash,
    repositoryKey: checkoutRuleFiles.repositoryKey, main: checkoutRuleFiles.main,
  }).from(checkoutRuleFiles).where(eq(checkoutRuleFiles.checkoutPath, checkoutPath)).all();
  const stored = new Map(rows.map(row => [row.fileName, row]));
  const writes = [...loaded].flatMap(([fileName, rule]) => {
    const payloadHash = payloadHashOf({ fileName, document: rule.document });
    const row = stored.get(fileName);
    const same = row !== undefined && row.payloadHash === payloadHash && row.ruleId === rule.ruleId && row.repositoryKey === repositoryKey && row.main === main;
    return same ? [] : [{ fileName, ...rule, payloadHash }];
  });
  const removals = rows.filter(row => !loaded.has(row.fileName) && !rowStands(row, folder)).map(row => row.fileName);
  if (writes.length > 0 || removals.length > 0) {
    try {
      withoutBusyWait(db, () => db.transaction(tx => {
        for (const fileName of removals) {
          tx.delete(checkoutRuleFiles).where(and(eq(checkoutRuleFiles.checkoutPath, checkoutPath), eq(checkoutRuleFiles.fileName, fileName))).run();
        }
        for (const write of writes) {
          const values = { repositoryKey, main, ruleId: write.ruleId, document: write.document, payloadHash: write.payloadHash, recordedAt: now };
          tx.insert(checkoutRuleFiles).values({ checkoutPath, fileName: write.fileName, ...values })
            .onConflictDoUpdate({ target: [checkoutRuleFiles.checkoutPath, checkoutRuleFiles.fileName], set: values }).run();
        }
      }, { behavior: "immediate" }));
    } catch (error) {
      if (isBusy(error)) return "busy";
      throw error;
    }
  }
  lastRecorded.set(memoKey, catalog);
  return writes.length > 0 || removals.length > 0 ? "wrote" : "unchanged";
}

/** The recordings of several checkouts as one: busy where any was, else wrote where any did. */
function combined(recordings: readonly Recording[]): Recording {
  return recordings.includes("busy") ? "busy" : recordings.includes("wrote") ? "wrote" : "unchanged";
}

/**
 * Records the rule files every main checkout of `repositoryKey` holds now (see the module's comment), reading each one's
 * folder as its catalog does; nothing in a database opened read-only. A linked worktree is recorded when it is read
 * itself ({@link recordCheckoutRules}).
 */
export function recordRepositoryRules(db: RerailDatabase, installed: RuleCatalog, repositoryKey: RepositoryKey, now: number = Date.now()): Recording {
  if (db.$client.readonly) return "unchanged";
  return combined(mainCheckoutsOnDisk(db, repositoryKey).map(checkoutPath => recordCheckout(db, installed, repositoryKey, checkoutPath, now)));
}

/** Records the rule files `checkout` itself holds now, a main checkout or a linked worktree. */
export function recordCheckoutRules(db: RerailDatabase, installed: RuleCatalog, checkout: Pick<CheckoutContext, "repositoryKey" | "checkoutPath">, now: number = Date.now()): Recording {
  if (db.$client.readonly) return "unchanged";
  return recordCheckout(db, installed, checkout.repositoryKey, checkout.checkoutPath, now);
}

/** A recorded rule with the hash of its file, which names its `.rerail` rule's folder under `created-rules/`. */
type RecordedRow = RecordedRepositoryRule & { readonly payloadHash: string };

/**
 * The rows that run in the checkouts of `repositoryKey`: its main checkouts' on disk, the one recorded first first where
 * two hold a rule id, by file name.
 */
function runningRows(db: RerailDatabase, repositoryKey: RepositoryKey): RecordedRow[] {
  const rows = db.select({
    ruleId: checkoutRuleFiles.ruleId,
    fileName: checkoutRuleFiles.fileName,
    checkoutPath: checkoutRuleFiles.checkoutPath,
    document: checkoutRuleFiles.document,
    payloadHash: checkoutRuleFiles.payloadHash,
  }).from(checkoutRuleFiles).innerJoin(checkouts, eq(checkouts.checkoutPath, checkoutRuleFiles.checkoutPath))
    .where(and(eq(checkoutRuleFiles.repositoryKey, repositoryKey), eq(checkoutRuleFiles.main, true), eq(checkouts.accepted, true)))
    .orderBy(asc(checkouts.createdAt), asc(checkoutRuleFiles.checkoutPath), asc(checkoutRuleFiles.fileName)).all();
  const onDisk = new Map<string, boolean>();
  const taken = new Set<string>();
  const running = rows.filter(row => {
    let present = onDisk.get(row.checkoutPath);
    if (present === undefined) {
      present = isDirectory(row.checkoutPath);
      onDisk.set(row.checkoutPath, present);
    }
    if (!present || taken.has(row.ruleId)) return false;
    taken.add(row.ruleId);
    return true;
  });
  return running.sort((left, right) => compareDeterministicStrings(left.fileName, right.fileName) || compareDeterministicStrings(left.ruleId, right.ruleId));
}

/** The rules that run in the checkouts of `repositoryKey` from its main checkouts, as recorded, by file name. */
export function recordedRepositoryRules(db: RerailDatabase, repositoryKey: RepositoryKey): RecordedRepositoryRule[] {
  return runningRows(db, repositoryKey).map(({ payloadHash: _, ...rule }) => rule);
}

/** The rules recorded from the checkout at `checkoutPath` itself, a main checkout or a linked worktree, by file name. */
export function checkoutRecordedRules(db: RerailDatabase, checkoutPath: string): RecordedRepositoryRule[] {
  return db.select({
    ruleId: checkoutRuleFiles.ruleId,
    fileName: checkoutRuleFiles.fileName,
    checkoutPath: checkoutRuleFiles.checkoutPath,
    document: checkoutRuleFiles.document,
  }).from(checkoutRuleFiles).where(eq(checkoutRuleFiles.checkoutPath, checkoutPath)).orderBy(asc(checkoutRuleFiles.fileName)).all();
}

/**
 * Each `.rerail` rule's file written out under `created-rules/`, by that folder and the row's payload, so an event
 * stats the file instead of reading it back.
 */
const writtenPaths = new Map<string, string>();

/** A recorded rule as a file of the worktree pack (`RuleFile.recorded`); a `.rerail` rule is written out under `created-rules/`. */
function ruleFileOf(db: RerailDatabase, rule: RecordedRow): RuleFile {
  const from = join(rule.checkoutPath, WORKTREE_RULES_FOLDER, rule.fileName);
  if (rule.document.kind === "json") {
    return { name: rule.fileName, path: from, regular: true, size: Buffer.byteLength(rule.document.text), text: rule.document.text, recorded: { from } };
  }
  const directory = createdRulesDirectory(db.$client.name);
  const key = `${directory}\0${rule.payloadHash}`;
  let path = writtenPaths.get(key);
  if (path === undefined || !existsSync(path)) {
    path = writtenRerailRule(directory, rule.document.stored);
    writtenPaths.set(key, path);
  }
  return { name: rule.fileName, path, regular: true, size: Buffer.byteLength(rule.document.stored.source), recorded: { from } };
}

/**
 * The main checkouts' rules of `repositoryKey` as files of the worktree pack, from the rows alone:
 * {@link recordedRuleFiles} after it records, and {@link RecordedRuleCache} between its recordings.
 */
export function ruleFilesRecordedFor(db: RerailDatabase, repositoryKey: RepositoryKey): RuleFile[] {
  return runningRows(db, repositoryKey).map(rule => ruleFileOf(db, rule));
}

/**
 * The files a checkout of `target`'s repository runs from its main checkouts, after recording what they hold now and,
 * where `target` names a checkout, what it holds itself. `worktreeRuleCatalog` passes over each its own folder names and
 * each from its own folder. A read a person or the dashboard asks for; a session's checks ask {@link RecordedRuleCache}.
 */
export function recordedRuleFiles(db: RerailDatabase, installed: RuleCatalog, target: { readonly repositoryKey: RepositoryKey; readonly checkoutPath?: string }): RuleFile[] {
  recordRepositoryRules(db, installed, target.repositoryKey);
  if (target.checkoutPath !== undefined) recordCheckoutRules(db, installed, { repositoryKey: target.repositoryKey, checkoutPath: target.checkoutPath });
  return ruleFilesRecordedFor(db, target.repositoryKey);
}

/** How long the checks of one connection go without reading every main checkout of a repository for its rule files. */
export const SIBLING_READ_INTERVAL_MS = 10_000;

/**
 * {@link recordedRuleFiles} for the checks a session's every event asks (`CheckoutCatalogs`), at one cost however many
 * checkouts the repository has: each call records what the checkout asked about holds, when its folder changed; every
 * main checkout of the repository is read at the first call and then at most once per {@link SIBLING_READ_INTERVAL_MS}.
 * The files are kept until this connection records a change or {@link forget} is called, which a change of the
 * repository's rule configuration signature (it hashes the recorded rows, `ruleConfigurationSignature`) asks for.
 */
export class RecordedRuleCache {
  readonly #db: RerailDatabase;
  readonly #now: () => number;
  readonly #files = new Map<RepositoryKey, RuleFile[]>();
  readonly #siblingsReadAt = new Map<RepositoryKey, number>();

  constructor(db: RerailDatabase, now: () => number = Date.now) {
    this.#db = db;
    this.#now = now;
  }

  files(installed: RuleCatalog, checkout: Pick<CheckoutContext, "repositoryKey" | "checkoutPath">): RuleFile[] {
    const key = checkout.repositoryKey;
    if (!this.#db.$client.readonly && this.#record(installed, checkout)) this.#files.delete(key);
    let files = this.#files.get(key);
    if (files === undefined) {
      files = ruleFilesRecordedFor(this.#db, key);
      this.#files.set(key, files);
    }
    return files;
  }

  forget(repositoryKey: RepositoryKey): void {
    this.#files.delete(repositoryKey);
  }

  /**
   * Records what the checkout holds, and every main checkout of its repository when they are due; whether it wrote.
   * A recording the write lock kept out keeps no memo (`recordCheckout`), so the next call tries it again.
   */
  #record(installed: RuleCatalog, checkout: Pick<CheckoutContext, "repositoryKey" | "checkoutPath">): boolean {
    const now = this.#now();
    const recordings = [recordCheckoutRules(this.#db, installed, checkout, now)];
    const siblingsReadAt = this.#siblingsReadAt.get(checkout.repositoryKey);
    if (siblingsReadAt === undefined || now - siblingsReadAt >= SIBLING_READ_INTERVAL_MS) {
      this.#siblingsReadAt.set(checkout.repositoryKey, now);
      recordings.push(recordRepositoryRules(this.#db, installed, checkout.repositoryKey, now));
    }
    return recordings.includes("wrote");
  }
}

/** A rule file in a checkout's `.rerail/rules/` that does not load, so no copy of it as it is now is recorded. */
export interface LeftOutRuleFile {
  readonly repositoryKey: RepositoryKey;
  readonly path: string;
  readonly reason: string;
}

/**
 * Records the rule files of every repository's main checkouts on disk (`recordRepositoryRules`), as a rules dump's export
 * reads them, and returns each file in those checkouts that does not load, with why.
 */
export function recordEveryRepositoryRules(db: RerailDatabase, installed: RuleCatalog): LeftOutRuleFile[] {
  const keys = db.selectDistinct({ repositoryKey: checkouts.repositoryKey }).from(checkouts).where(eq(checkouts.accepted, true))
    .orderBy(asc(checkouts.repositoryKey)).all().map(row => row.repositoryKey);
  return keys.flatMap(repositoryKey => {
    recordRepositoryRules(db, installed, repositoryKey);
    return mainCheckoutsOnDisk(db, repositoryKey).flatMap(checkoutPath => worktreeRuleCatalog(installed, checkoutPath).skipped
      .slice(installed.skipped.length).map(skipped => ({ repositoryKey, path: skipped.path, reason: skipped.reason })));
  });
}

/** What writing a rule into a checkout's `.rerail/rules/` did: the files it wrote, or why it wrote none. */
export type CheckoutRuleWrite = { readonly written: readonly string[] } | { readonly refused: string };

/** Why `path` cannot take a file of ours: it, or a folder between `root` and it, is a link or not a folder; undefined where it can. */
function pathRefusal(root: string, path: string): string | undefined {
  const parts = relative(root, path).split(sep);
  for (let at = 1; at <= parts.length; at += 1) {
    const step = join(root, ...parts.slice(0, at));
    let info;
    try {
      info = lstatSync(step);
    } catch {
      return undefined;
    }
    if (info.isSymbolicLink()) return `${step} is a symbolic link, which Rerail does not follow`;
    if (at < parts.length && !info.isDirectory()) return `${step} is not a folder`;
    if (at === parts.length && !info.isFile()) return `${step} is not a regular file`;
  }
  return undefined;
}

/**
 * Writes `rule` into `checkoutPath`'s `.rerail/rules/` as its file, with the files a `.rerail` rule includes from beside
 * it, without replacing a file: one already there with the same text is left as it is, and a rule is refused whole where
 * a file of another text is at one of its paths, the folder already holds a file with its id or cannot be listed, or a
 * folder on the way or a file is a link or not what it should be (a link is never followed). The included files are
 * written before the rule's own, and a write that fails takes back what this call wrote, so no rule is left half there.
 */
export function writeRuleIntoCheckout(checkoutPath: string, rule: Pick<RecordedRepositoryRule, "ruleId" | "fileName" | "document">): CheckoutRuleWrite {
  const directory = worktreeRulesDirectory(checkoutPath);
  const texts: Array<readonly [string, string]> = rule.document.kind === "json"
    ? [[rule.fileName, rule.document.text]]
    : [...Object.entries(rule.document.stored.files), [rule.fileName, rule.document.stored.source]];
  const targets = texts.map(([path, text]) => ({ path: join(directory, ...path.split("/")), text }));
  for (const target of targets) {
    const refusal = pathRefusal(checkoutPath, target.path);
    if (refusal !== undefined) return { refused: refusal };
  }
  const folder = readFolder(checkoutPath);
  if (folder === undefined) return { refused: `${directory} cannot be listed now` };
  const holder = folder.held.find(held => held.id === rule.ruleId && held.file.name !== rule.fileName);
  if (holder !== undefined) return { refused: `${holder.file.path} already holds rule ${rule.ruleId}` };
  for (const target of targets) {
    if (!existsSync(target.path)) continue;
    let same = false;
    try {
      same = readRuleFileText(target.path) === target.text;
    } catch {
      same = false;
    }
    if (!same) return { refused: `${target.path} is already there with other content` };
  }
  const written: string[] = [];
  try {
    for (const target of targets.filter(target => !existsSync(target.path))) {
      mkdirSync(dirname(target.path), { recursive: true });
      writeFileSync(target.path, target.text, { flag: "wx" });
      written.push(target.path);
    }
  } catch (error) {
    for (const path of written) rmSync(path, { force: true });
    return { refused: `could not write it: ${error instanceof Error ? error.message : String(error)}` };
  }
  return { written };
}
