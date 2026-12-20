import { closeSync, existsSync, mkdirSync, openSync, readFileSync, rmSync } from "node:fs";
import { placeFileSync, replaceFileSync } from "../engine/file-replace.js";
import { dirname, join, resolve } from "node:path";
import { DATABASE_RECOVERY_ADVICE, sqliteCorruption } from "../engine/storage/damage/database-damage.js";
import { openObservedSqlite } from "../engine/storage/damage/observed-sqlite.js";
import { loadRuleCatalog } from "../engine/catalog/rule-catalog.js";
import { BLOCK_STEERS_NOTE } from "../engine/catalog/rule-mode.js";
import type { UpdateResult } from "../setup/updater.js";
import { NO_PROGRESS, type Progress } from "../runtime/progress.js";
import { parseArguments } from "../daemon/daemon.js";
import { defaultRerailDatabasePath, eraseFreedPages, openRerailDatabase, resetRepositoryHistoryIn, type RerailDatabase } from "../engine/storage/database.js";
import { defaultRerailHome, STATUS_LINES_FOLDER } from "../engine/storage/rerail-home.js";
import { removeUnrecordedStatusFiles } from "../presentation/claude-status-files.js";
import { SqliteSessionReader } from "../runtime/session-store.js";
import { parseJsonWithoutDuplicateKeys } from "../engine/json-duplicate-keys.js";
import { listRepositories, lookupCheckout, readableRepositoryRows, repositoryHistoryIds } from "../engine/catalog/repository-registry.js";
import { defaultRulesDumpPath, exportRulesDump, importRulesDump, type RulesDump } from "../engine/catalog/rule-bootstrap.js";
import { checkoutsOnDisk, recordEveryRepositoryRules } from "../engine/catalog/repository-rules/recorded-rules.js";
import { prepareCheckoutPrograms } from "../engine/rr/programs/rr-checkout-programs.js";
import { agentRunsText, agentSession } from "../engine/agent-session.js";
import { hasHelpFlag, isHelpAction, writeCommandUsage } from "./usage/usage.js";

/** Where `rerail update` leaves a consistent copy of the Rerail database before it switches versions. */
export function preUpdateSnapshotPath(databasePath: string): string {
  return `${databasePath}.pre-update`;
}

/** What `rerail update` asks of the managed updater. */
export interface SnapshotUpdater {
  update(channel?: string, progress?: Progress): Promise<UpdateResult>;
}

/**
 * A consistent copy of the whole database (every project's rules and every repository's history) beside the
 * current copy, readable only by its owner, or undefined when there is no database or the copy failed. A copy that
 * fails is reported, never fatal; the update must not be blocked by a database the new version may be the fix for.
 */
function stageSnapshot(databasePath: string): string | undefined {
  if (!existsSync(databasePath)) return undefined;
  const staging = `${preUpdateSnapshotPath(databasePath)}.${process.pid}.tmp`;
  try {
    rmSync(staging, { force: true });
    // VACUUM INTO fills an empty file, keeping the mode it was created with.
    closeSync(openSync(staging, "wx", 0o600));
    const source = openObservedSqlite(databasePath, { readonly: true, fileMustExist: true });
    try {
      source.pragma("busy_timeout = 5000");
      source.prepare("VACUUM INTO ?").run(staging);
    } finally {
      source.close();
    }
    return staging;
  } catch (error) {
    removeQuietly(staging);
    process.stderr.write(`rerail: could not copy ${databasePath} before the update: ${(error as Error).message}\n`);
    return undefined;
  }
}

/** Best-effort cleanup on a path already failing: a file left behind must not hide the failure being reported. */
function removeQuietly(path: string): void {
  try {
    rmSync(path, { force: true });
  } catch {
    // The failure being reported is the one that matters.
  }
}

/**
 * Removes the pre-update copy of an earlier change. Runs after a version change that kept no copy of its own, which
 * has succeeded: a removal that fails is reported with what to remove by hand, never fatal.
 */
function discardSnapshot(databasePath: string): void {
  const target = preUpdateSnapshotPath(databasePath);
  try {
    rmSync(target, { force: true });
  } catch (error) {
    process.stderr.write(`rerail: ${target} is from an earlier update; remove it yourself: ${(error as Error).message}\n`);
  }
}

/**
 * `rerail update`: copy the database, then update. Only an update that changes the version replaces
 * `rerail.sqlite.pre-update`; an update that finds nothing newer, or fails, leaves the copy of the last real change in
 * place. A version change without a copy (the copy, or keeping it, failed) removes the last one: it is not the
 * database as it was before the change that is now active.
 */
export async function updateWithSnapshot(
  updater: SnapshotUpdater,
  databasePath: string,
  channel: string | undefined,
  progress: Progress = NO_PROGRESS,
): Promise<UpdateResult> {
  const staged = stageSnapshot(databasePath);
  let result: UpdateResult;
  try {
    result = await updater.update(channel, progress);
  } catch (error) {
    if (staged !== undefined) removeQuietly(staged);
    throw error;
  }
  if (!result.changed || result.current.version === result.previous?.version) {
    if (staged !== undefined) removeQuietly(staged);
    return result;
  }
  keepSnapshot(staged, databasePath);
  return result;
}

/**
 * After a version change, the copy `staged` before it becomes `rerail.sqlite.pre-update`. SQLite has synced it already:
 * `VACUUM INTO` commits its copy at the source's sync level, and the read-only source `stageSnapshot` opens keeps
 * SQLite's default, which syncs. It goes in through {@link placeFileSync} all the same, the one function that puts a
 * file another writer made in place, so the check's `file-place` row holds here too; that costs one more sync of the
 * copy, and a sync that fails there leaves the copy to go in as SQLite synced it. With no copy, or one that cannot be
 * kept, the last one is removed: it is not the database as it was before this change.
 */
function keepSnapshot(staged: string | undefined, databasePath: string): void {
  if (staged === undefined) {
    discardSnapshot(databasePath);
    return;
  }
  const target = preUpdateSnapshotPath(databasePath);
  try {
    placeFileSync(staged, target);
  } catch (error) {
    process.stderr.write(`rerail: could not keep the copy of ${databasePath} taken before the update: ${(error as Error).message}\n`);
    discardSnapshot(databasePath);
    return;
  }
  process.stdout.write(`Copied ${databasePath} to ${target}\n`);
}

/**
 * Read a UTF-8 file passed on the command line, turning common filesystem failures into messages in Rerail's own
 * words (naming `file` and `expected`, what to pass) instead of Node's raw `ENOENT` / `EISDIR` / `EACCES` text.
 */
export function readCliFile(file: string, expected: string): string {
  try {
    return readFileSync(resolve(file), "utf8");
  } catch (error) {
    throw new Error(cliFileReadError(file, error, expected));
  }
}

function cliFileReadError(file: string, error: unknown, expected: string): string {
  const code = typeof error === "object" && error !== null && "code" in error ? error.code : undefined;
  if (code === "ENOENT" || code === "ENOTDIR") return `${file} does not exist; pass ${expected}`;
  if (code === "EISDIR") return `${file} is a directory, not a file; pass ${expected}`;
  if (code === "EACCES" || code === "EPERM") return `${file} cannot be read: permission denied`;
  return `${file} cannot be read: ${error instanceof Error ? error.message : String(error)}`;
}

/**
 * `rerail rules export|import`: the library and every repository's configuration, as a rules dump. Importing is a
 * person's: it replaces rules created by you, so a coding agent's session (`agent-session.ts`) is refused.
 */
export function runRulesCommand(
  args: readonly string[],
  usage: () => string,
  io: { stdout?: { write(text: string): unknown } } = {},
  env: NodeJS.ProcessEnv = process.env,
): number | Promise<number> {
  const stdout = io.stdout ?? process.stdout;
  const action = args[0];
  if (isHelpAction(action)) return writeCommandUsage("rules", undefined, stdout);
  const database = defaultRerailDatabasePath();
  if (action === "export") {
    if (hasHelpFlag(args.slice(1))) return writeCommandUsage("rules", "export", stdout);
    const { options } = parseArguments(
      args.slice(1),
      { flags: [], options: ["--output"] },
      argument => `Unknown rules export option: ${argument}\n\n${usage()}`,
    );
    const rawOutput = options.get("--output");
    const output = rawOutput === undefined ? defaultRulesDumpPath(database) : resolve(rawOutput);
    const db = openRerailDatabase(database);
    let dump;
    let leftOut;
    try {
      // The rules in each accepted main checkout's `.rerail/rules/` as they are now, committed or not, go in the dump.
      leftOut = recordEveryRepositoryRules(db, loadRuleCatalog());
      dump = exportRulesDump(db);
    } finally {
      db.$client.close();
    }
    mkdirSync(dirname(output), { recursive: true, mode: 0o700 });
    replaceFileSync(output, `${JSON.stringify(dump, null, 2)}\n`, { mode: 0o600 });
    stdout.write(`Exported ${dump.library.length} rules created by you and ${dump.repositories.length} repositories from ${database} to ${output}\n`);
    const own = dump.repositories.reduce((count, repository) => count + (repository.rules?.length ?? 0), 0);
    if (own > 0) stdout.write(`Exported ${own} ${plural(own, "rule")} from repositories' .rerail/rules\n`);
    for (const file of leftOut) stdout.write(`Left out ${file.path}: ${file.reason}\n`);
    return 0;
  }
  if (action === "import") {
    if (hasHelpFlag(args.slice(1))) return writeCommandUsage("rules", "import", stdout);
    const session = agentSession(env);
    if (session !== undefined) throw new Error(`${agentRunsText("rules import", session)}: it replaces your rules. Run it in a terminal of your own.`);
    const file = args[1];
    if (file === undefined || file.startsWith("--")) throw new Error(`rules import needs a dump file\n\n${usage()}`);
    const parsed = parseArguments(args.slice(2), { flags: ["--replace"], options: [] }, argument => `Unknown rules import option: ${argument}\n\n${usage()}`);
    const replace = parsed.flags.has("--replace");
    const source = resolve(file);
    const value = parseJsonWithoutDuplicateKeys(readCliFile(file, "a rules dump file from rerail rules export"), source);
    const db = openRerailDatabase(database);
    let refusedCount = 0;
    let folders: Set<string>;
    try {
      const known = readableRepositoryRows(db);
      const report = importRulesDump(db, loadRuleCatalog(), value, { replace });
      // importRulesDump has validated the dump. Match against the names before it added aliases, as the import did.
      folders = importedCheckouts(db, known, value as RulesDump);
      stdout.write(`Imported ${report.library} rules created by you and ${report.repositories} repositories from ${source} into ${database}\n`);
      for (const rule of report.repositoryRules.written) {
        stdout.write(rule.files.length === 0
          ? `${rule.ruleId}: already in ${rule.repositoryKey}'s .rerail/rules\n`
          : `${rule.ruleId}: wrote ${rule.files.join(", ")}\n`);
      }
      for (const rule of report.repositoryRules.keptExisting) {
        stdout.write(`${rule.ruleId}: kept existing ${rule.files.join(", ")} (pass --replace to overwrite)\n`);
      }
      for (const rule of report.repositoryRules.onThisComputer) {
        stdout.write(`${rule.ruleId}: kept on this computer for ${rule.repositoryKey}, which has no main checkout here; \`rerail rules move\` there moves it into .rerail/rules\n`);
      }
      for (const rule of report.repositoryRules.refused) stdout.write(`${rule.ruleId}: not written for ${rule.repositoryKey}: ${rule.reason}\n`);
      refusedCount = report.repositoryRules.refused.length;
      if (report.onBlock.length > 0) stdout.write(`On Block: ${report.onBlock.join(", ")}. ${BLOCK_STEERS_NOTE}\n`);
    } finally {
      db.$client.close();
    }
    return prepareImported(database, folders, refusedCount);
  }
  throw new Error(`Unknown rules action: ${action ?? "(none)"}\n\n${usage()}`);
}

/** A dump can name the same local repository through more than one remote. Only accepted checkouts here can use it. */
function importedCheckouts(db: RerailDatabase, known: ReturnType<typeof readableRepositoryRows>, dump: RulesDump): Set<string> {
  const keys = new Set(dump.repositories.map(repository => {
    const names = new Set([repository.repositoryKey, ...repository.aliases]);
    const existing = known.find(row => names.has(row.repositoryKey) || row.aliases.some(alias => names.has(alias)));
    return existing?.repositoryKey ?? repository.repositoryKey;
  }));
  return new Set([...keys].flatMap(key => checkoutsOnDisk(db, key).map(row => row.checkoutPath)));
}

/** Finish the writes and close the import's database before preparing any checkout, including after a file refusal. */
async function prepareImported(database: string, folders: Set<string>, refusedCount: number): Promise<number> {
  for (const folder of folders) await prepareCheckoutPrograms(database, folder, defaultRerailHome());
  return refusedCount > 0 ? 1 : 0;
}

function plural(count: number, noun: string): string {
  return count === 1 ? noun : `${noun}s`;
}

/** Removes the Claude Code status file of each session a reset of the database at `database` deleted, from the folder beside it. */
function removeDeletedStatusFiles(database: string): void {
  const folder = join(dirname(database), STATUS_LINES_FOLDER);
  const reader = new SqliteSessionReader(database);
  try {
    removeUnrecordedStatusFiles(folder, reader);
  } catch (error) {
    process.stdout.write(`Could not remove the deleted sessions' status lines from ${folder} (${error instanceof Error ? error.message : String(error)}).\n`);
  } finally {
    reader.close();
  }
}

/** A reader can keep the WAL open even when the rewrite itself succeeded. */
export interface EraseResult {
  erased: boolean;
  eraseFailure: { reason: string; advice: string } | undefined;
}

/** What a reset of one repository's history did. */
interface HistoryReset extends EraseResult {
  repositoryKey: string;
  /** Ended sessions deleted. */
  sessions: number;
  /** Running sessions kept, their history dropped. */
  openSessions: number;
}

/** Deletes the history of the repository `cwd` is in from the database at `database`; undefined when Rerail has not seen it. */
function resetHistoryOf(database: string, cwd: string): HistoryReset | undefined {
  const db = openRerailDatabase(database);
  try {
    const checkout = lookupCheckout(db, cwd);
    if (checkout === undefined) return undefined;
    const { repositoryKey } = checkout;
    const repository = listRepositories(db).find(candidate => candidate.repositoryKey === repositoryKey);
    const { sessions, openSessions } = resetRepositoryHistoryIn(db, repository === undefined ? [repositoryKey] : repositoryHistoryIds(repository));
    return { repositoryKey, sessions, openSessions, ...eraseFreedHistory(db, "reset") };
  } finally {
    db.$client.close();
  }
}

/** The row changes have committed. Retrying can free old pages after a busy or full disk, not repair damage. */
export function eraseFreedHistory(db: RerailDatabase, command: "reset" | "scrub"): EraseResult {
  try {
    return { erased: eraseFreedPages(db), eraseFailure: undefined };
  } catch (error) {
    const reason = error instanceof Error ? error.message : String(error);
    const advice = sqliteCorruption(error) === undefined
      ? `Run rerail ${command} again when Rerail is idle, with free disk space for a second copy of the database.`
      : DATABASE_RECOVERY_ADVICE;
    return { erased: false, eraseFailure: { reason, advice } };
  }
}

/** What a reset says it deleted and kept. */
function reportRemovedHistory(database: string, { repositoryKey, sessions, openSessions }: HistoryReset): void {
  const kept = openSessions > 0 ? `, ${openSessions} running ${plural(openSessions, "session")} kept (history dropped)` : "";
  process.stdout.write(
    `Removed the history of this repository (${repositoryKey}, across all its checkouts) from ${database}: `
    + `${sessions} ended ${plural(sessions, "session")} deleted`
    + kept
    + ". Rules and other repositories are unchanged.\n",
  );
}

/** What may remain of the deleted history in the file; the reset's exit code, 1 when anything may. */
function reportErase(database: string, { erased, eraseFailure }: HistoryReset): number {
  if (eraseFailure !== undefined) {
    process.stdout.write(
      `Could not rewrite ${database} to erase the deleted history (${eraseFailure.reason}). The history is deleted, but its `
      + `text may remain in ${database}-wal or the file's free pages. ${eraseFailure.advice}\n`,
    );
    return 1;
  }
  if (!erased) {
    process.stdout.write(`Another Rerail process was reading the database, so the deleted history may remain in ${database}-wal until it stops; run rerail reset again then.\n`);
    return 1;
  }
  return 0;
}

/**
 * Delete this repository's execution history, across all its checkouts, from the Rerail database: sessions recorded
 * under its key or aliases, and older ones under its checkouts' clone ids, and with each deleted session the Claude
 * Code status line the daemon drew for it. Rules, other repositories, and settings stay; live sessions never observe a
 * rule reset. The file is then rewritten (`eraseFreedPages`) so the deleted history cannot be read back from its bytes
 * or its WAL. When that rewrite fails or another reader keeps the WAL, the history is still deleted; the command says
 * what may remain and exits 1. SQLite damage needs recovery rather than another reset.
 */
export function runResetCommand(args: readonly string[], usage: () => string): number {
  if (hasHelpFlag(args)) return writeCommandUsage("reset");
  parseArguments(args, { flags: [], options: [] }, argument => `Unknown reset option: ${argument}\n\n${usage()}`);
  const database = defaultRerailDatabasePath();
  if (!existsSync(database)) {
    process.stdout.write(`No Rerail database at ${database}; nothing to reset.\n`);
    return 0;
  }
  const reset = resetHistoryOf(database, process.cwd());
  if (reset === undefined) {
    process.stdout.write("Rerail has not seen this repository; nothing to reset.\n");
    return 0;
  }
  reportRemovedHistory(database, reset);
  removeDeletedStatusFiles(database);
  return reportErase(database, reset);
}
