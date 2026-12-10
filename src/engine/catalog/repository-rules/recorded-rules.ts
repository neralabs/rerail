/**
 * A repository's own rules (`.rerail/rules/`) in every checkout of it on this machine, committed or not (#1568). Rerail
 * records each rule file a checkout holds (`repository_rule_files`), and every other checkout of the repository runs it
 * as recorded, unless its own folder holds a rule with that id (`worktreeRuleCatalog`).
 *
 * The checkouts' files are what counts, and the recorded copy follows them. Each rule id is recorded from the checkouts
 * that hold a file of it which loads: the main checkout first, then the checkout recorded first, so two worktrees with
 * different copies of a rule never take turns. A row goes when no checkout holds a file of it any more. It stays while
 * its file is there but does not load (the last copy that loaded keeps running elsewhere while the file is fixed), and
 * while the checkout it came from is gone from disk (a removed worktree takes no rule with it).
 */
import { createHash } from "node:crypto";
import { existsSync, lstatSync, mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { and, asc, eq } from "drizzle-orm";
import type { RerailDatabase } from "../../storage/database.js";
import { checkouts, repositoryRuleFiles } from "../../storage/schema.js";
import { compareDeterministicStrings, stableJsonText } from "../../stable-json.js";
import type { CheckoutContext, RepositoryKey, RuleCatalog } from "../repository-model.js";
import { readRuleFileText } from "../rule-documents.js";
import {
  createdRulesDirectory,
  policyIdOf,
  storedRerailRuleOf,
  writtenRerailRule,
  type StoredRerailRule,
} from "../rerail-rules/created-rerail-rule.js";
import { RERAIL_DOCUMENT_EXTENSION } from "../rerail-rules/rerail-rule.js";
import {
  isWorktreePack,
  ruleFilesIn,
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

/** A recorded checkout of the repository whose folder is on disk, in the order its files are recorded from. */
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
 * The accepted checkouts of `repositoryKey` whose folders are on disk, main checkouts (a `.git` folder, not a file)
 * first, then by when they were recorded: the order their rule files are recorded from, and the first is where a rules
 * dump's import writes them (`rule-bootstrap.ts`).
 */
export function repositoryCheckoutsOnDisk(db: Pick<RerailDatabase, "select">, repositoryKey: RepositoryKey): string[] {
  const rows = db.select({ checkoutPath: checkouts.checkoutPath, createdAt: checkouts.createdAt }).from(checkouts)
    .where(and(eq(checkouts.repositoryKey, repositoryKey), eq(checkouts.accepted, true))).all()
    .filter(row => isDirectory(row.checkoutPath))
    .map(row => ({ ...row, main: isDirectory(join(row.checkoutPath, ".git")) }));
  rows.sort((left, right) => Number(right.main) - Number(left.main) || left.createdAt - right.createdAt
    || compareDeterministicStrings(left.checkoutPath, right.checkoutPath));
  return rows.map(row => row.checkoutPath);
}

function holdersOf(db: RerailDatabase, installed: RuleCatalog, repositoryKey: RepositoryKey): Holder[] {
  return repositoryCheckoutsOnDisk(db, repositoryKey).map(checkoutPath => ({ checkoutPath, catalog: worktreeRuleCatalog(installed, checkoutPath) }));
}

/** The id a rule file's text names, or undefined where it names none that can be read. */
function idOfText(name: string, text: string): string | undefined {
  if (name.endsWith(RERAIL_DOCUMENT_EXTENSION)) return policyIdOf(text);
  try {
    const parsed: unknown = JSON.parse(text);
    const id = typeof parsed === "object" && parsed !== null && "id" in parsed ? parsed.id : undefined;
    return typeof id === "string" && id.trim() !== "" ? id : undefined;
  } catch {
    return undefined;
  }
}

/** A rule file a checkout's folder holds that can be read, with its text and the id it names. */
interface HeldFile {
  readonly file: RuleFile;
  readonly text: string;
  readonly id: string;
}

function filesHeld(checkoutPath: string): HeldFile[] {
  return (ruleFilesIn(worktreeRulesDirectory(checkoutPath)) ?? []).flatMap(file => {
    if (!file.regular) return [];
    try {
      const text = readRuleFileText(file.path);
      const id = idOfText(file.name, text);
      return id === undefined ? [] : [{ file, text, id }];
    } catch {
      return [];
    }
  });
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
 * Records what the checkouts `read` (all of the repository's when undefined) hold now, against the rows of
 * `repositoryKey` (see the module's comment): a checkout not read keeps what it gave, except where a checkout read
 * before it in order gives the id. Writes only where a row changes; returns whether it wrote.
 */
function reconcile(db: RerailDatabase, installed: RuleCatalog, repositoryKey: RepositoryKey, read: ReadonlySet<string> | undefined, now: number): boolean {
  const ranked = repositoryCheckoutsOnDisk(db, repositoryKey);
  const rank = (checkoutPath: string): number => {
    const at = ranked.indexOf(checkoutPath);
    return at < 0 ? ranked.length : at;
  };
  const holders = ranked.filter(checkoutPath => read === undefined || read.has(checkoutPath))
    .map(checkoutPath => ({ checkoutPath, catalog: worktreeRuleCatalog(installed, checkoutPath) }));
  const desired = new Map<string, Omit<RecordedRepositoryRule, "ruleId">>();
  const held = new Set<string>();
  // Each checkout's rule file names, so a row whose own file no longer reads (no id can be read from it) stays too.
  const names = new Map<string, ReadonlySet<string>>();
  for (const holder of holders) {
    const files = filesHeld(holder.checkoutPath);
    for (const [id, rule] of recordable(holder, files)) if (!desired.has(id)) desired.set(id, rule);
    for (const { id } of files) held.add(id);
    names.set(holder.checkoutPath, new Set((ruleFilesIn(worktreeRulesDirectory(holder.checkoutPath)) ?? []).map(file => file.name)));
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
    if (row !== undefined && !names.has(row.checkoutPath) && rank(row.checkoutPath) < rank(rule.checkoutPath)) return [];
    return [{ ruleId, ...rule, payloadHash }];
  });
  // A row whose checkout was not read or is gone from disk (no `names`) stays; so does one whose file is still there.
  const removals = rows.filter(row => !desired.has(row.ruleId) && !held.has(row.ruleId)
    && names.get(row.checkoutPath)?.has(row.fileName) === false).map(row => row.ruleId);
  if (writes.length === 0 && removals.length === 0) return false;
  db.transaction(tx => {
    for (const ruleId of removals) {
      tx.delete(repositoryRuleFiles).where(and(eq(repositoryRuleFiles.repositoryKey, repositoryKey), eq(repositoryRuleFiles.ruleId, ruleId))).run();
    }
    for (const write of writes) {
      const values = { fileName: write.fileName, checkoutPath: write.checkoutPath, document: write.document, payloadHash: write.payloadHash, recordedAt: now };
      tx.insert(repositoryRuleFiles).values({ repositoryKey, ruleId: write.ruleId, ...values })
        .onConflictDoUpdate({ target: [repositoryRuleFiles.repositoryKey, repositoryRuleFiles.ruleId], set: values }).run();
    }
  }, { behavior: "immediate" });
  return true;
}

/**
 * Records the rule files every checkout of `repositoryKey` holds now (see the module's comment), reading every
 * checkout's folder as its catalog does; nothing in a database opened read-only. Returns whether it wrote.
 */
export function recordRepositoryRules(db: RerailDatabase, installed: RuleCatalog, repositoryKey: RepositoryKey, now: number = Date.now()): boolean {
  if (db.$client.readonly) return false;
  const holders = holdersOf(db, installed, repositoryKey);
  const memoKey = `${db.$client.name}\0${repositoryKey}`;
  const last = lastRecorded.get(memoKey);
  if (last !== undefined && last.length === holders.length
    && last.every((holder, at) => holder.checkoutPath === holders[at]!.checkoutPath && holder.catalog === holders[at]!.catalog)) return false;
  const wrote = reconcile(db, installed, repositoryKey, undefined, now);
  lastRecorded.set(memoKey, holders);
  return wrote;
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

/** The rules recorded for `repositoryKey` as files of the worktree pack, read in one statement. */
function readRuleFiles(db: RerailDatabase, repositoryKey: RepositoryKey): RuleFile[] {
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
  return readRuleFiles(db, checkout.repositoryKey);
}

/** How long the checks of one connection go without reading every checkout of a repository for its rule files. */
export const SIBLING_READ_INTERVAL_MS = 10_000;

/**
 * {@link recordedRuleFiles} for the checks a session's every event asks (`CheckoutCatalogs`), at one cost however many
 * checkouts the repository has: each call records what the checkout asked about holds, when its folder changed; every
 * checkout of the repository is read at the first call and then at most once per {@link SIBLING_READ_INTERVAL_MS}. The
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

  files(installed: RuleCatalog, checkout: Pick<CheckoutContext, "repositoryKey" | "checkoutPath">): RuleFile[] {
    const key = checkout.repositoryKey;
    if (!this.#db.$client.readonly && this.#record(installed, checkout)) this.#files.delete(key);
    let files = this.#files.get(key);
    if (files === undefined) {
      files = readRuleFiles(this.#db, key);
      this.#files.set(key, files);
    }
    return files;
  }

  forget(repositoryKey: RepositoryKey): void {
    this.#files.delete(repositoryKey);
  }

  /** Records what the checkout holds, or every checkout of its repository when they are due; whether it wrote. */
  #record(installed: RuleCatalog, checkout: Pick<CheckoutContext, "repositoryKey" | "checkoutPath">): boolean {
    const now = this.#now();
    const own = worktreeRuleCatalog(installed, checkout.checkoutPath);
    const siblingsReadAt = this.#siblingsReadAt.get(checkout.repositoryKey);
    if (siblingsReadAt === undefined || now - siblingsReadAt >= SIBLING_READ_INTERVAL_MS) {
      this.#siblingsReadAt.set(checkout.repositoryKey, now);
      this.#recorded.set(checkout.checkoutPath, own);
      return recordRepositoryRules(this.#db, installed, checkout.repositoryKey, now);
    }
    if (this.#recorded.get(checkout.checkoutPath) === own) return false;
    this.#recorded.set(checkout.checkoutPath, own);
    return reconcile(this.#db, installed, checkout.repositoryKey, new Set([checkout.checkoutPath]), now);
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

/**
 * Writes `rule` into `checkoutPath`'s `.rerail/rules/` as its file, with the files a `.rerail` rule includes from beside
 * it, without replacing a file: one already there with the same text is left as it is, and a rule is refused whole where
 * a file of another text is at one of its paths, the folder already holds a file with its id, or `.rerail` or the folder
 * is not a folder (a link is never followed).
 */
export function writeRuleIntoCheckout(checkoutPath: string, rule: Pick<RecordedRepositoryRule, "ruleId" | "fileName" | "document">): CheckoutRuleWrite {
  const directory = worktreeRulesDirectory(checkoutPath);
  for (const folder of [join(checkoutPath, ".rerail"), directory]) {
    if (existsSync(folder) && !isDirectory(folder)) return { refused: `${folder} is not a folder` };
  }
  const holder = filesHeld(checkoutPath).find(held => held.id === rule.ruleId && held.file.name !== rule.fileName);
  if (holder !== undefined) return { refused: `${holder.file.path} already holds rule ${rule.ruleId}` };
  const texts: Array<readonly [string, string]> = rule.document.kind === "json"
    ? [[rule.fileName, rule.document.text]]
    : [[rule.fileName, rule.document.stored.source], ...Object.entries(rule.document.stored.files)];
  const targets = texts.map(([path, text]) => ({ path: join(directory, ...path.split("/")), text }));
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
  for (const target of targets.filter(target => !existsSync(target.path))) {
    mkdirSync(dirname(target.path), { recursive: true });
    writeFileSync(target.path, target.text, { flag: "wx" });
    written.push(target.path);
  }
  return { written };
}
