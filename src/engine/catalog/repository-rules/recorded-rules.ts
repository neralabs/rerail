/**
 * A repository's own rules (`.rerail/rules/`) in every checkout of it on this machine, committed or not (#1568). Rerail
 * records each rule file a main checkout holds (`repository_rule_files`): a clone's own checkout, not a linked worktree.
 * Every other checkout of the repository runs it as recorded, unless its own folder names that id (`worktreeRuleCatalog`).
 * A linked worktree's own files run in it alone, as a branch's do, until they reach a main checkout (merged and pulled):
 * a coding agent's worktree never spreads a rule to the other sessions.
 *
 * The main checkouts' files are what counts, and the recorded copy follows them. Each rule id is recorded from the main
 * checkouts that hold a file of it which loads, the one recorded first first, so two clones with different copies of a
 * rule never take turns. A row goes when no main checkout holds a file of it any more, and when the checkout it came
 * from is gone from disk. It stays while its file is there but does not load: the last copy that loaded keeps running
 * in the other checkouts while the file is fixed.
 */
import { createHash } from "node:crypto";
import { existsSync, lstatSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, relative, sep } from "node:path";
import { and, asc, eq } from "drizzle-orm";
import { withoutBusyWait, type RerailDatabase } from "../../storage/database.js";
import { isBusy } from "../../storage/sqlite-wal.js";
import { checkouts, repositoryRuleFiles } from "../../storage/schema.js";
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

/** One rule a repository's checkouts hold, as recorded: its file's name, the checkout it came from and its document. */
export interface RecordedRepositoryRule {
  readonly ruleId: string;
  readonly fileName: string;
  readonly checkoutPath: string;
  readonly document: RecordedRuleDocument;
}

/** A main checkout of the repository whose folder is on disk, in the order its files are recorded from. */
interface Holder {
  readonly checkoutPath: string;
  readonly catalog: RuleCatalog;
}

/** Per database file and repository: the checkouts and their catalogs as last recorded, so an unchanged read writes nothing. */
const lastRecorded = new Map<string, readonly Holder[]>();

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
function isMainCheckout(checkoutPath: string): boolean {
  try {
    return !lstatSync(join(checkoutPath, ".git")).isFile();
  } catch {
    return true;
  }
}

/**
 * The accepted main checkouts of `repositoryKey` whose folders are on disk, by when they were recorded: the ones whose
 * rule files are recorded, in that order, and the first is where a rules dump's import writes them (`rule-bootstrap.ts`).
 */
export function mainCheckoutsOnDisk(db: Pick<RerailDatabase, "select">, repositoryKey: RepositoryKey): string[] {
  return db.select({ checkoutPath: checkouts.checkoutPath }).from(checkouts)
    .where(and(eq(checkouts.repositoryKey, repositoryKey), eq(checkouts.accepted, true)))
    .orderBy(asc(checkouts.createdAt), asc(checkouts.checkoutPath)).all()
    .map(row => row.checkoutPath)
    .filter(checkoutPath => isDirectory(checkoutPath) && isMainCheckout(checkoutPath));
}

function holdersOf(db: RerailDatabase, installed: RuleCatalog, repositoryKey: RepositoryKey): Holder[] {
  return mainCheckoutsOnDisk(db, repositoryKey).map(checkoutPath => ({ checkoutPath, catalog: worktreeRuleCatalog(installed, checkoutPath) }));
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
 * as not read and the rows it gave stand.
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

/** What the checkout's own rules give to record, by rule id: each that loaded, from the file of `held` it loaded from. */
function recordable(holder: Holder, held: readonly HeldFile[]): Map<string, Omit<RecordedRepositoryRule, "ruleId">> {
  const pack = holder.catalog.packs.get(WORKTREE_PACK_ID);
  const found = new Map<string, Omit<RecordedRepositoryRule, "ruleId">>();
  if (!isWorktreePack(pack)) return found;
  const loaded = new Set(pack!.rules.map(rule => rule.id));
  // The first file by name that names an id is the one the catalog read it from (`readDocuments`).
  for (const { file, text, id } of held) {
    if (!loaded.has(id) || found.has(id)) continue;
    const document = holder.catalog.documents.get(id);
    if (document === undefined) continue;
    const recorded: RecordedRuleDocument = document.kind === "rerail"
      ? { kind: "rerail", stored: storedRerailRuleOf(document.rule) }
      : { kind: "json", text };
    found.set(id, { fileName: file.name, checkoutPath: holder.checkoutPath, document: recorded });
  }
  return found;
}

function payloadHashOf(rule: Omit<RecordedRepositoryRule, "ruleId" | "checkoutPath">): string {
  return `sha256:${createHash("sha256").update(stableJsonText({ fileName: rule.fileName, document: rule.document })!).digest("hex")}`;
}

/**
 * Whether the row stands after its checkout's folder was read as `folder`: its file is still there and names its id,
 * or cannot be told now (broken mid-edit: the last copy that loaded keeps running in the other checkouts). A file that
 * now names another id, or none, or is gone, takes its row with it.
 */
function rowStands(row: Pick<RecordedRepositoryRule, "ruleId" | "fileName">, folder: FolderRead): boolean {
  if (!folder.ids.has(row.fileName)) return false;
  const id = folder.ids.get(row.fileName);
  return id === undefined || id === row.ruleId;
}

/** What a recording did: changed rows, found nothing to change, or found the database's write lock held and wrote nothing. */
export type Recording = "wrote" | "unchanged" | "busy";

/**
 * Records what the main checkouts `read` (all of the repository's when undefined) hold now, against the rows of
 * `repositoryKey` (see the module's comment): a checkout not read keeps what it gave, except where a checkout read
 * before it in order gives the id. Only a read of every main checkout removes a row, since one not read may hold its id
 * too; it removes the rows of a checkout no longer a main checkout on disk. Writes only where a row changes. It runs on
 * reads (an event's checks, the dashboard), so it never waits for the write lock another process holds: it writes
 * nothing then (`busy`), and the rows already recorded serve until a later call records.
 */
function reconcile(db: RerailDatabase, installed: RuleCatalog, repositoryKey: RepositoryKey, read: ReadonlySet<string> | undefined, now: number): Recording {
  const ranked = mainCheckoutsOnDisk(db, repositoryKey);
  const rank = (checkoutPath: string): number => {
    const at = ranked.indexOf(checkoutPath);
    return at < 0 ? ranked.length : at;
  };
  const desired = new Map<string, Omit<RecordedRepositoryRule, "ruleId">>();
  const held = new Set<string>();
  // Each checkout read, by its path; a checkout whose folder could not be listed is not among them.
  const folders = new Map<string, FolderRead>();
  for (const checkoutPath of ranked.filter(path => read === undefined || read.has(path))) {
    const folder = readFolder(checkoutPath);
    if (folder === undefined) continue;
    folders.set(checkoutPath, folder);
    const holder = { checkoutPath, catalog: worktreeRuleCatalog(installed, checkoutPath) };
    for (const [id, rule] of recordable(holder, folder.held)) if (!desired.has(id)) desired.set(id, rule);
    for (const { id } of folder.held) held.add(id);
  }
  const rows = db.select({
    ruleId: repositoryRuleFiles.ruleId,
    fileName: repositoryRuleFiles.fileName,
    checkoutPath: repositoryRuleFiles.checkoutPath,
    payloadHash: repositoryRuleFiles.payloadHash,
  }).from(repositoryRuleFiles).where(eq(repositoryRuleFiles.repositoryKey, repositoryKey)).all();
  const stored = new Map(rows.map(row => [row.ruleId, row]));
  const writes = [...desired].flatMap(([ruleId, rule]) => {
    const payloadHash = payloadHashOf(rule);
    const row = stored.get(ruleId);
    if (row !== undefined && row.payloadHash === payloadHash && row.checkoutPath === rule.checkoutPath) return [];
    // A row another checkout gave that comes first, and that was not read now, stands.
    if (row !== undefined && !folders.has(row.checkoutPath) && rank(row.checkoutPath) < rank(rule.checkoutPath)) return [];
    return [{ ruleId, ...rule, payloadHash }];
  });
  const mains = new Set(ranked);
  // A row stands while its file still names its id, or its main checkout's folder cannot be listed now; it goes with
  // its checkout once that is gone from disk (a removed clone takes its rules with it).
  const removals = read !== undefined ? [] : rows.filter(row => {
    if (desired.has(row.ruleId) || held.has(row.ruleId)) return false;
    if (!mains.has(row.checkoutPath)) return true;
    const folder = folders.get(row.checkoutPath);
    return folder !== undefined && !rowStands(row, folder);
  }).map(row => row.ruleId);
  if (writes.length === 0 && removals.length === 0) return "unchanged";
  try {
    withoutBusyWait(db, () => db.transaction(tx => {
      for (const ruleId of removals) {
        tx.delete(repositoryRuleFiles).where(and(eq(repositoryRuleFiles.repositoryKey, repositoryKey), eq(repositoryRuleFiles.ruleId, ruleId))).run();
      }
      for (const write of writes) {
        const values = { fileName: write.fileName, checkoutPath: write.checkoutPath, document: write.document, payloadHash: write.payloadHash, recordedAt: now };
        tx.insert(repositoryRuleFiles).values({ repositoryKey, ruleId: write.ruleId, ...values })
          .onConflictDoUpdate({ target: [repositoryRuleFiles.repositoryKey, repositoryRuleFiles.ruleId], set: values }).run();
      }
    }, { behavior: "immediate" }));
  } catch (error) {
    if (isBusy(error)) return "busy";
    throw error;
  }
  return "wrote";
}

/**
 * Records the rule files every checkout of `repositoryKey` holds now (see the module's comment), reading every
 * checkout's folder as its catalog does; nothing in a database opened read-only. A recording the write lock kept out
 * (`busy`) is tried again at the next call.
 */
export function recordRepositoryRules(db: RerailDatabase, installed: RuleCatalog, repositoryKey: RepositoryKey, now: number = Date.now()): Recording {
  if (db.$client.readonly) return "unchanged";
  const holders = holdersOf(db, installed, repositoryKey);
  const memoKey = `${db.$client.name}\0${repositoryKey}`;
  const last = lastRecorded.get(memoKey);
  if (last !== undefined && last.length === holders.length
    && last.every((holder, at) => holder.checkoutPath === holders[at]!.checkoutPath && holder.catalog === holders[at]!.catalog)) return "unchanged";
  const recording = reconcile(db, installed, repositoryKey, undefined, now);
  if (recording !== "busy") lastRecorded.set(memoKey, holders);
  return recording;
}

/** The rules recorded for `repositoryKey`, by file name. */
export function recordedRepositoryRules(db: RerailDatabase, repositoryKey: RepositoryKey): RecordedRepositoryRule[] {
  return db.select({
    ruleId: repositoryRuleFiles.ruleId,
    fileName: repositoryRuleFiles.fileName,
    checkoutPath: repositoryRuleFiles.checkoutPath,
    document: repositoryRuleFiles.document,
  }).from(repositoryRuleFiles).where(eq(repositoryRuleFiles.repositoryKey, repositoryKey))
    .orderBy(asc(repositoryRuleFiles.fileName), asc(repositoryRuleFiles.ruleId)).all();
}

/**
 * Each `.rerail` rule's file written out under `created-rules/`, by that folder and the row's payload, so an event
 * stats the file instead of reading it back.
 */
const writtenPaths = new Map<string, string>();

/** A recorded rule as a file of the worktree pack (`RuleFile.recorded`); a `.rerail` rule is written out under `created-rules/`. */
function ruleFileOf(db: RerailDatabase, rule: RecordedRepositoryRule & { readonly payloadHash: string }): RuleFile {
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
 * The rules recorded for `repositoryKey` as files of the worktree pack, read in one statement and nothing else: what a
 * read of the whole repository with no checkout runs on (`recordedRuleCatalog`), at one cost however many checkouts it
 * has. A file edited since the last recording shows once a checkout's read records it (an event's checks, at most
 * {@link SIBLING_READ_INTERVAL_MS} later).
 */
export function ruleFilesRecordedFor(db: RerailDatabase, repositoryKey: RepositoryKey): RuleFile[] {
  return db.select({
    ruleId: repositoryRuleFiles.ruleId,
    fileName: repositoryRuleFiles.fileName,
    checkoutPath: repositoryRuleFiles.checkoutPath,
    document: repositoryRuleFiles.document,
    payloadHash: repositoryRuleFiles.payloadHash,
  }).from(repositoryRuleFiles).where(eq(repositoryRuleFiles.repositoryKey, repositoryKey))
    .orderBy(asc(repositoryRuleFiles.fileName), asc(repositoryRuleFiles.ruleId)).all()
    .map(rule => ruleFileOf(db, rule));
}

/**
 * The files `checkout` runs from its repository's other checkouts: the rules recorded for its repository, after
 * recording what every checkout of it holds now (`recordRepositoryRules`). `worktreeRuleCatalog` passes over each its
 * own folder holds a rule of. A read that a person or the dashboard asks for; a session's checks ask
 * {@link RecordedRuleCache}.
 */
export function recordedRuleFiles(db: RerailDatabase, installed: RuleCatalog, checkout: Pick<CheckoutContext, "repositoryKey">): RuleFile[] {
  recordRepositoryRules(db, installed, checkout.repositoryKey);
  return ruleFilesRecordedFor(db, checkout.repositoryKey);
}

/** How long the checks of one connection go without reading every checkout of a repository for its rule files. */
export const SIBLING_READ_INTERVAL_MS = 10_000;

/**
 * {@link recordedRuleFiles} for the checks a session's every event asks (`CheckoutCatalogs`), at one cost however many
 * checkouts the repository has: each call records what the checkout asked about holds, when its folder changed; every
 * checkout of the repository is read at the first call and then at most once per {@link SIBLING_READ_INTERVAL_MS}. A
 * read of the one checkout adds and changes rows, never removes one, since another checkout not read may hold its id:
 * a rule file deleted there stops running in that checkout at once, and in the others at the next read of them all. The
 * recorded files are kept until this connection records a change or {@link forget} is called, which a change of the
 * repository's rule configuration signature (it hashes the recorded rows, `ruleConfigurationSignature`) asks for.
 */
export class RecordedRuleCache {
  readonly #db: RerailDatabase;
  readonly #now: () => number;
  readonly #files = new Map<RepositoryKey, RuleFile[]>();
  readonly #siblingsReadAt = new Map<RepositoryKey, number>();
  /** Each checkout's own catalog as last recorded, so a call whose folder did not change writes and reads nothing. */
  readonly #recorded = new Map<string, RuleCatalog>();

  constructor(db: RerailDatabase, now: () => number = Date.now) {
    this.#db = db;
    this.#now = now;
  }

  files(installed: RuleCatalog, checkout: Pick<CheckoutContext, "repositoryKey" | "checkoutPath" | "main">): RuleFile[] {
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
   * Records what the checkout holds, when it is a main checkout, or every main checkout of its repository when they are
   * due; whether it wrote. One the write lock kept out is tried again at the next call.
   */
  #record(installed: RuleCatalog, checkout: Pick<CheckoutContext, "repositoryKey" | "checkoutPath" | "main">): boolean {
    const now = this.#now();
    const own = worktreeRuleCatalog(installed, checkout.checkoutPath);
    const siblingsReadAt = this.#siblingsReadAt.get(checkout.repositoryKey);
    const everyCheckout = siblingsReadAt === undefined || now - siblingsReadAt >= SIBLING_READ_INTERVAL_MS;
    // A linked worktree's own rules are recorded from nowhere: it has nothing to record between the reads of them all.
    if (!everyCheckout && (!checkout.main || this.#recorded.get(checkout.checkoutPath) === own)) return false;
    const recording = everyCheckout
      ? recordRepositoryRules(this.#db, installed, checkout.repositoryKey, now)
      : reconcile(this.#db, installed, checkout.repositoryKey, new Set([checkout.checkoutPath]), now);
    // Every checkout is read at most once per interval even while the lock is held; the checkout's own retries each call.
    if (everyCheckout) this.#siblingsReadAt.set(checkout.repositoryKey, now);
    if (recording === "busy") return false;
    this.#recorded.set(checkout.checkoutPath, own);
    return recording === "wrote";
  }
}

/** A rule file in a checkout's `.rerail/rules/` that does not load, so no copy of it as it is now is recorded. */
export interface LeftOutRuleFile {
  readonly repositoryKey: RepositoryKey;
  readonly path: string;
  readonly reason: string;
}

/**
 * Records the rule files of every repository with an accepted checkout on disk (`recordRepositoryRules`), as a rules
 * dump's export reads them, and returns each file in those checkouts that does not load, with why.
 */
export function recordEveryRepositoryRules(db: RerailDatabase, installed: RuleCatalog): LeftOutRuleFile[] {
  const keys = db.selectDistinct({ repositoryKey: checkouts.repositoryKey }).from(checkouts).where(eq(checkouts.accepted, true))
    .orderBy(asc(checkouts.repositoryKey)).all().map(row => row.repositoryKey);
  return keys.flatMap(repositoryKey => {
    recordRepositoryRules(db, installed, repositoryKey);
    return holdersOf(db, installed, repositoryKey).flatMap(holder => holder.catalog.skipped.slice(installed.skipped.length)
      .map(skipped => ({ repositoryKey, path: skipped.path, reason: skipped.reason })));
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
