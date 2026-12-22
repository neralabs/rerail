import { existsSync, lstatSync, readdirSync, readFileSync, realpathSync } from "node:fs";
import { mkdir, readdir, realpath, rm, rmdir, unlink, writeFile } from "node:fs/promises";
import { removeWithRetry } from "../engine/file-replace.js";
import { homedir } from "node:os";
import { basename, dirname, isAbsolute, join, relative, resolve, sep } from "node:path";
import { createRequire } from "node:module";
import type * as Sqlite from "node:sqlite";
import { rulesDashboardUrl, type RulesDashboardScope } from "../api/session-contracts.js";
import {
  CODING_AGENT_NAMES,
  codingAgentHome,
  connectCodingAgents,
  forgetSeenCodingAgents,
  recordSeenCodingAgents,
  refreshCodingAgents,
  registrationRoot as packageRegistrationRoot,
  SEEN_AGENTS_FILE,
  seenCodingAgents,
} from "../setup/coding-agents.js";
import { RERAIL_DATABASE_FILE } from "../engine/storage/database.js";
import { commandLine, powershellLiteral, type Shell } from "../engine/command-line.js";
import { ENTRY_POINTS } from "../engine/package-root.js";
import { RULES_DUMP_FILE } from "../engine/catalog/rule-bootstrap.js";
import { INSTALLED_PACKS_DIR, installedPacksPrefix, loadRuleCatalog, packsWithRulesNotRun } from "../engine/catalog/rule-catalog.js";
import { PACK_COMPILE_CHECKS_FILE } from "../engine/catalog/pack-compile-checks.js";
import { RR_CHILDREN_FOLDER } from "../engine/rr/rr-child-process.js";
import { BUDGET_STOPS_FILE } from "../engine/rr/rr-over-budget.js";
import { CONFIG_INSTALLS_DIR, CREATED_RULES_FOLDER, MACHINE_ID_FILE, REMOTE_CONFIG_FILE, REMOTE_OUTBOX_FILE, REMOTE_TOKENS_FOLDER, SCAN_PACKS_DIR, STATUS_LINES_FOLDER } from "../engine/storage/rerail-home.js";
import { HOME_RULES_CONFLICTS_FOLDER, HOME_RULES_FOLDER, HOME_RULES_REMOVED_FOLDER } from "../engine/catalog/home-rules/home-rules-file.js";
import { MIGRATE_BACKUPS_FOLDER } from "../engine/migration/upgrade-migration.js";
import { MAIN_INSTANCE_HOLDER_FILE } from "../engine/native/main-instance.js";
import { INSTALLED_KERNELS_DIR, installedKernelsPrefix, KERNELS_ASIDE_DIR, KERNELS_STAGING_DIR } from "../engine/native/gpu-kernels.js";
import { LOCKS_DIR } from "../engine/native/file-lock.js";
import { UNTAKEN_EVENTS_DIR } from "../engine/storage/hook-records/untaken-events.js";
import { contentStoreFiles, contentStoreOverride, legacyWindowsContentStoreDirectory, mainContentStoreDirectory } from "../engine/native/rerail-build.js";
import {
  accessTokenKept,
  AUTOSTART_CLAIM_FILE,
  DAEMON_PATH_FILE,
  autostartOff,
  AutostartOffError,
  autostartOffLine,
  DAEMON_ACCESS_TOKEN_FILE,
  DAEMON_BROWSER_KEYS_FILE,
  DAEMON_LOG_FILE,
  DAEMON_STATE_FILE,
  daemonServesPackage,
  DaemonStillStartingError,
  daemonUpgrading,
  HOOK_EVENTS_KEPT,
  upgradingWords,
  daemonUsesPackageRoot,
  foundRunning,
  lookupDaemon,
  MACHINE_WITHOUT_ENGINE,
  mainInstanceHolderRuns,
  openDashboardThroughDaemon,
  OtherDaemonKeptError,
  processAlive,
  START_LOCK_DIR,
  startDaemon,
  startDaemonForPackage,
  startingDaemonNoticeTo,
  STOP_ANSWERS,
  stopDaemon,
  type CommandOpening,
  type DaemonLookup,
  type DaemonMachine,
  type DaemonState,
  type FoundDaemon,
  type FoundRunning,
  type OlderDaemon,
  type StopDaemonResult,
} from "../runtime/daemon-control.js";
import { DAEMON_PORT_FILE, DEFAULT_DAEMON_PORT, parseArguments, parsePort } from "../daemon/daemon.js";
import { ACTIVE_PROFILE_FILE, PROFILES_DIR } from "../activation/customer-profile.js";
import { DEVICE_SECRETS_DIR, deviceSecretStore } from "../activation/device-keystore.js";
import { isDefaultStorageRoot, resolveSessionPaths } from "../runtime/session-paths.js";
import { CLAUDE_STATUS_DATABASE_FILE, claudeStatusDatabasePath } from "../setup/claude-status-store.js";
import {
  detectHarnesses,
  registerHarnesses,
  unregisterHarnesses,
  type Harness,
  type RegistrationOptions,
  type RegistrationReport,
} from "../setup/harness-registration.js";
import { checkNodeVersion } from "../setup/node-version.js";
import { pinnedNodePath } from "../engine/node/node-path.js";
import { setupPreflight, wslNote } from "../setup/preflight.js";
import { addLauncherToPath, describeLauncherPath, LAUNCHER_PATH_FILE, launcherPathMarker, recordLauncherPath, removeLauncherFromPath, type LauncherPathChange } from "../setup/shell-path.js";
import { TerminalInput } from "./setup-menu.js";
import { terminalUninstallQuestion, type UninstallData, type UninstallQuestion } from "./uninstall-question.js";
import { commandUsage, hasHelpFlag, writeCommandUsage } from "./usage/usage.js";
import { KEEP_DATA, REMOVE_EVERYTHING, UNINSTALL_ANSWERS } from "../harness/rerail-commands.js";
import { checkSetupAnswer, parseCodingAgents, runSetup, runSetupStep, setupAgents, setupPacks, startRerailStep, type DashboardDaemon, type DashboardPage, type SetupEnvironment, type SetupRequest } from "./repository-setup.js";
import { npmPackStore, packsLeftOutByCore, type PackStore, type PackVersion } from "../setup/rule-pack-store.js";
import { PACK_REFRESH_FOLDER } from "../engine/catalog/migration/installed-pack-refresh-state.js";
import { setUpGpuKernels } from "../setup/gpu-kernels.js";
import { startedRepositories, workspaceStartState, type RepositorySetupIo } from "../runtime/repository-start.js";
import { NO_AGENTS, notRunLine, renderBanner, renderInstalled, renderOnPath, SETUP_FLAGS, type DashboardLink, type SetupCommand, type SetupLane } from "../harness/setup-screens.js";
import { colourDepth } from "../presentation/rerail-mark.js";
import { isStatusFileEntry } from "../presentation/claude-status-files.js";
import type { SetupStep } from "../harness/setup-step.js";
import { compareSemver, CURRENT_LINK, LAUNCHER_DIR, LAUNCHER_HEADER, UPDATE_LOCK_DIR, UPDATE_STATE_FILE, VERSIONS_DIR, type ManagedUpdater } from "../setup/updater.js";
import { UPDATE_CHECK_FILE } from "../setup/update-check.js";
import { requireLfsContent } from "../setup/lfs-pointers.js";
import { streamProgress } from "../runtime/progress.js";
import { SCRUB_HINT_FILE, scrubHintOnce } from "./scrub-cli.js";
import { migrateLibraryRulesOnRefresh } from "./migration/rule-migration-cli.js";
import { pendingMigrationLines } from "../engine/migration/pending-migrations.js";
import { HOOK_FAILURES_FILE } from "../engine/storage/hook-records/hook-failures.js";
import { WAITED_START_FAILED_FILE } from "../runtime/daemon/daemon-waits.js";
import { CURSOR_CLOUD_MARKER } from "../hosts/cursor/cursor-cloud.js";
import { runRegisteredClaudeHook } from "../setup/registered-hooks.js";

export interface SetupContext {
  /** Rerail's own state directory (`~/.rerail` unless `RERAIL_HOME`); versions, launcher, daemon live here. */
  home: string;
  /** The package this launcher runs from: an npx cache, a global install, or a checkout. */
  packageRoot: string;
  updater: ManagedUpdater;
  /** Where rule packs come from and go to; npm, into `home`, unless given. */
  packs?: PackStore;
  /**
   * The machine whose main-instance lock, processes and named pipes say whether another Rerail daemon still holds the
   * cache the uninstall would remove (`cacheHolder`); this one unless a test names another.
   */
  machine?: DaemonMachine;
  /**
   * The question `rerail install --remove` asks when no flag answers it: the terminal's unless a test names another;
   * null where nobody can be asked.
   */
  askUninstall?: UninstallQuestion | null;
  /** Installs the GPU kernels package of `version` for this machine's GPU (`setUpGpuKernels`) unless a test names another. */
  gpuKernels?: (home: string, version: string) => Promise<string | undefined>;
}

interface RegistrationArguments {
  hosts: Harness[] | undefined;
  dryRun: boolean;
}

/** `--agents` may repeat; `parseArguments` keeps the last value, so split a comma list instead. */
function registrationArguments(options: ReadonlyMap<string, string>, flags: ReadonlySet<string>): RegistrationArguments {
  const hostList = options.get("--agents");
  return {
    hosts: hostList === undefined ? undefined : parseCodingAgents(hostList),
    dryRun: flags.has("--dry-run"),
  };
}

function registrationOptions(root: string, home: string, parsed: RegistrationArguments): RegistrationOptions {
  return {
    root,
    home,
    workspaceDir: process.cwd(),
    ...(parsed.hosts === undefined ? {} : { harnesses: parsed.hosts }),
    dryRun: parsed.dryRun,
  };
}

function printReport(report: RegistrationReport, dryRun: boolean): void {
  for (const change of report.changes) {
    const verb = dryRun && change.action !== "skipped" && change.action !== "unchanged" ? `would ${change.action.replace(/d$/, "")}` : change.action;
    process.stdout.write(`  ${change.harness.padEnd(11)} ${verb.padEnd(12)} ${change.path}${change.detail === "" ? "" : `  (${change.detail})`}\n`);
  }
  for (const note of report.notes) process.stdout.write(`  note: ${note}\n`);
}

/** Registrations point at `<home>/current` once setup has run, so updates never touch host config again. */
function registrationRoot(context: SetupContext): string {
  return packageRegistrationRoot(context.home, context.packageRoot);
}

/**
 * Put the launcher's directory on PATH and record the result (`shell-path.ts`). The running PATH counts only once a
 * set-up recorded PATH in this home: the uninstall deletes that record with the block, so installing again from the
 * shell that ran it, whose PATH still has the directory, writes the block.
 */
async function putLauncherOnPath(context: SetupContext, dryRun = false): Promise<{ binDir: string; home: string; change: LauncherPathChange }> {
  const binDir = dirname(context.updater.launcherPath);
  const home = codingAgentHome();
  const change = await addLauncherToPath({ binDir, home, dryRun, handledBefore: existsSync(launcherPathMarker(context.home)) });
  await recordLauncherPath(context.home, change, dryRun);
  return { binDir, home, change };
}

/** Set-up's line for the launcher on PATH (`putLauncherOnPath`), or undefined when nothing changed. */
async function launcherOnPath(context: SetupContext, lane: SetupLane): Promise<string | undefined> {
  // A run that wrote no launcher (an install that failed) has nothing to put on PATH yet.
  if (!existsSync(context.updater.launcherPath)) return undefined;
  const { binDir, home, change } = await putLauncherOnPath(context);
  if (change.status === "failed") return renderOnPath({ binDir, locations: [], failure: change.reason, home }, lane).replace(/\n$/u, "");
  if (change.status !== "changed") return undefined;
  return renderOnPath({ binDir, locations: change.locations, home }, lane).replace(/\n$/u, "");
}

/** True when `<home>/current` already resolves to `root`, so hooks written against it name this checkout. */
async function currentPointsAt(context: SetupContext, root: string): Promise<boolean> {
  const current = await realpath(context.updater.currentLink).catch(() => undefined);
  return current !== undefined && current === (await realpath(root).catch(() => root));
}

/**
 * `--root <checkout>`: adopt the checkout the way `setup` adopts a published
 * version, so a source install leaves a `rerail` command behind and its hooks
 * name `<home>/current` rather than the checkout, whose path dies with the
 * workspace. Returns the root registrations should be written against.
 */
async function activateExplicitRoot(context: SetupContext, root: string, remove: boolean, dryRun: boolean): Promise<string> {
  const { updater } = context;
  // Removal has to name whichever path the hooks in place were written with.
  if (remove) return (await currentPointsAt(context, root)) ? updater.currentLink : root;
  // A checkout cloned without Git LFS builds, then fails every session on the model's checksum.
  requireLfsContent(root);
  if (dryRun) {
    process.stdout.write(`Would point ${updater.currentLink} at ${root} and write the launcher ${updater.launcherPath}.\n`);
    return updater.currentLink;
  }
  const result = await updater.activateRoot(root);
  process.stdout.write(`${result.changed ? "Activated" : "Already active:"} ${result.current.version} at ${result.current.packageRoot}\n`);
  process.stdout.write(`Launcher: ${updater.launcherPath}\n`);
  return updater.currentLink;
}

/**
 * What the uninstall says of its stop of the daemon before it keeps or deletes the data: whether it stopped one, else
 * that none was running, unless daemon.json changed under the stop, which then ended nothing and may name a daemon that
 * runs: that gets the stop's own answer ({@link STOP_ANSWERS}).
 */
function stopLine(result: StopDaemonResult): string {
  if (result === "stopped") return "Stopped the Rerail daemon.\n";
  return result === "record-changed" ? STOP_ANSWERS[result] : "The Rerail daemon was not running.\n";
}

/**
 * The uninstall that keeps the data: once the coding agents are disconnected, nothing reopens the database, so the
 * daemon is stopped and the data stays where it is, in the Rerail home. Set-up run again opens it there, so the rules
 * and history are back with no restore step (#732). Closing the daemon's last connection checkpoints the WAL.
 */
async function stopKeepingData(home: string, dryRun: boolean): Promise<void> {
  if (dryRun) {
    process.stdout.write("Would stop the Rerail daemon.\n");
    return;
  }
  // The stop loads no engine: the uninstall deletes the engine's folder after it.
  process.stdout.write(stopLine(await stopDaemon(home, MACHINE_WITHOUT_ENGINE)));
}

/** Rerail's databases in its home, with every file named after them: WAL, shared memory, journal, `.restoring`, copies. */
const HOME_DATABASE = /^(?:rerail|harness)\.sqlite/u;
const RECOVERY_RECORDS = "the coding agents' recovery records";

/** A directory itself, never a link to one. */
function isRealDirectory(path: string): boolean {
  try {
    return lstatSync(path).isDirectory();
  } catch {
    return false;
  }
}

/**
 * Every checkout the database at `path` records, read before the database is deleted, or why they could not be read.
 * The connection is a writer's so that, as the last one, its close removes the `-wal` and `-shm` its open needed: a dry
 * run leaves the files as it found them. Nothing else in this process has the file open. It reads through Node's own
 * `node:sqlite`, which loads no file: better-sqlite3 would load its addon from `versions/<v>/node_modules` into this
 * process, Node never unloads an addon, and Windows refuses to delete a loaded DLL, so the uninstall could never remove
 * the versions folder and told the person to close their coding agents.
 */
export function recordedCheckouts(path: string): { checkouts: string[]; problem?: string } {
  if (!existsSync(path)) return { checkouts: [] };
  let client: Sqlite.DatabaseSync | undefined;
  try {
    const sqlite: typeof Sqlite = createRequire(import.meta.url)("node:sqlite");
    client = new sqlite.DatabaseSync(path, { timeout: 5000 });
    const rows = client.prepare("SELECT checkout_path AS path FROM checkouts ORDER BY checkout_path").all();
    return { checkouts: rows.flatMap(row => (typeof row.path === "string" ? [row.path] : [])) };
  } catch (error) {
    return { checkouts: [], problem: error instanceof Error ? error.message : String(error) };
  } finally {
    client?.close();
  }
}

/**
 * `<checkout>/.rerail/sessions` when the checkout and its `.rerail` are real folders: a link at either is never
 * followed, so a link elsewhere cannot point the deletion at anything outside the checkout. The ledger itself may be a
 * link; deleting it removes the link, never what it points at.
 */
function sessionLedger(checkout: string): string | undefined {
  const folder = join(checkout, ".rerail");
  if (!isAbsolute(checkout) || !isRealDirectory(checkout) || !isRealDirectory(folder)) return undefined;
  const ledger = join(folder, "sessions");
  return pathExists(ledger) ? ledger : undefined;
}

/**
 * What `--delete-data` deletes for good where the uninstall that keeps the data would leave it, decided before anything goes so `--dry-run`
 * says the same as the real run: the session ledgers of every checkout the database records, the Rerail home's
 * databases, the coding agents' recovery records in `~/.rerail` when the home is elsewhere (unless that is another
 * Rerail home), every `~/.rerail-clean-*`
 * backup, and the content store `RERAIL_CONTENT_STORE_PATH` names. The machine-wide cache folder goes with the
 * installation (`removeInstallation`), unless another daemon holds it. It runs after the coding agents are
 * disconnected, which reads the recovery records.
 */
function planDataDeletion(home: string, machine: DaemonMachine | undefined): DataDeletion {
  const ledgers = recordedLedgers(join(home, RERAIL_DATABASE_FILE));
  const store = contentStoreDeletion(machine);
  const backups = earlierBackups().map(path => ({ path, what: "a backup of rules and history" }));
  const databases = (existsSync(home) ? readdirSync(home).filter(name => HOME_DATABASE.test(name)).sort() : []).map(name => ({
    path: join(home, name),
    what: name.startsWith("harness.") ? RECOVERY_RECORDS : "rules and every repository's history",
  }));
  const records = sharedRecoveryRecords(home);
  const remove = [...ledgers.remove, ...store.remove, ...backups, ...databases, ...records.remove];
  return { remove, notes: [...ledgers.notes, ...store.notes, ...records.notes] };
}

/** The recovery records' own files: the database, its WAL, shared memory and journal. */
const RECOVERY_RECORDS_FILE = /^harness\.sqlite(?:-wal|-shm|-journal)?$/u;

/**
 * The coding agents' recovery records in `~/.rerail` (`claudeStatusDatabasePath`) when the Rerail home is elsewhere:
 * set-up keeps them there whatever the home, so set-up with another home still finds them. Only their files go, and
 * `~/.rerail` once they were all it held. A `~/.rerail` that is another Rerail home (it holds `rerail.sqlite` or
 * `current`) keeps them, since its own uninstall reads them, and a `~/.rerail` that is a link is not followed.
 */
function sharedRecoveryRecords(home: string): DataDeletion {
  const folder = dirname(claudeStatusDatabasePath(codingAgentHome()));
  if (!isRealDirectory(folder) || sameFolder(folder, home)) return { remove: [], notes: [] };
  const files = readdirSync(folder).filter(name => RECOVERY_RECORDS_FILE.test(name)).sort().map(name => join(folder, name));
  if (files.length === 0) return { remove: [], notes: [] };
  if (pathExists(join(folder, RERAIL_DATABASE_FILE)) || pathExists(join(folder, CURRENT_LINK))) {
    return { remove: [], notes: [`Kept ${join(folder, CLAUDE_STATUS_DATABASE_FILE)} (${RECOVERY_RECORDS}): ${folder} is another Rerail home, whose uninstall reads them.`] };
  }
  return { remove: files.map(path => ({ path, what: RECOVERY_RECORDS, emptiedFolder: true as const })), notes: [] };
}

/** Whether `a` and `b` are one folder, whatever links or letter case lead to them. */
function sameFolder(a: string, b: string): boolean {
  try {
    return realpathSync.native(a) === realpathSync.native(b);
  } catch {
    return resolve(a) === resolve(b);
  }
}

/** What `--delete-data` deletes, each with what it is, and what it found but leaves, each said as a sentence. */
interface DataDeletion {
  /** `emptiedFolder`: the folder holding `path` goes too once that leaves it empty. */
  remove: Array<{ path: string; what: string; emptiedFolder?: true }>;
  notes: string[];
}

/** The session ledgers of every checkout the database at `database` records. */
function recordedLedgers(database: string): DataDeletion {
  const { checkouts, problem } = recordedCheckouts(database);
  const notes = problem === undefined ? [] : [`Could not read the checkouts recorded in ${database} (${problem}); their .rerail/sessions folders stay.`];
  const remove = checkouts.flatMap(checkout => {
    const ledger = sessionLedger(checkout);
    // Only an empty `.rerail` goes: anything else in it is not the ledgers.
    return ledger === undefined ? [] : [{ path: ledger, what: `the session ledgers of ${checkout}`, emptiedFolder: true as const }];
  });
  return { remove, notes };
}

/** Whether `path` is the machine-wide cache folder or inside it. */
function inMainCache(path: string): boolean {
  const fromMainCache = relative(mainContentStoreDirectory(), path);
  return fromMainCache !== ".." && !fromMainCache.startsWith(`..${sep}`) && !isAbsolute(fromMainCache);
}

/**
 * The content store `RERAIL_CONTENT_STORE_PATH` names, with its sidecars, unless another daemon holds it. A store inside
 * the machine-wide cache folder goes with that folder in `removeInstallation`, under its guard.
 */
function contentStoreDeletion(machine: DaemonMachine | undefined): DataDeletion {
  const store = contentStoreOverride();
  if (store === undefined || inMainCache(store)) return { remove: [], notes: [] };
  const holder = cacheHolder(dirname(store), machine);
  // The store and everything the engine keeps beside it: its segments' folders and its locks too (PR #508's ed1872a09).
  const files = contentStoreFiles(store).filter(pathExists);
  if (holder !== undefined && files.length > 0) {
    return { remove: [], notes: [`Kept ${store} (the content cache): another Rerail daemon, pid ${holder}, still uses it. ${heldCacheCleanup(store)}`] };
  }
  return { remove: files.map(path => ({ path, what: "the content cache" })), notes: [] };
}

/** Every `~/.rerail-clean-*` backup an uninstall made. */
function earlierBackups(): string[] {
  try {
    return readdirSync(codingAgentHome()).filter(entry => entry.startsWith(".rerail-clean-")).sort().map(name => join(codingAgentHome(), name));
  } catch {
    return [];
  }
}

/** The sentence after a cache another Rerail home's daemon holds is kept: the command that deletes it. */
function heldCacheCleanup(path: string): string {
  return `Delete it once no Rerail uses it: ${cleanupCommand(path, false)}`;
}

/**
 * `install --remove --delete-data`: stop the daemon, then delete for good what the uninstall otherwise keeps, with
 * the session ledgers in recorded checkouts and every earlier backup (`planDataDeletion`). The checkouts are read
 * after the stop and before the database goes. A checkout's `.rerail` goes too once the ledgers were all it held.
 * Links are removed, never followed (`fs.rm` does not follow them inside a folder either). Returns every path it set
 * out to delete, so the steps after it neither name nor keep one again.
 */
async function deleteRulesAndHistory(home: string, dryRun: boolean, machine: DaemonMachine | undefined): Promise<ReadonlySet<string>> {
  if (dryRun) process.stdout.write("Would stop the Rerail daemon.\n");
  else process.stdout.write(stopLine(await stopDaemon(home, MACHINE_WITHOUT_ENGINE)));
  const deletion = planDataDeletion(home, machine);
  if (dryRun) {
    for (const { path, what } of deletion.remove) process.stdout.write(`Would delete ${path} (${what}).\n`);
    for (const note of deletion.notes) process.stdout.write(`${note}\n`);
  } else {
    await applyDataDeletion(deletion);
  }
  return new Set(deletion.remove.map(({ path }) => path));
}

async function applyDataDeletion({ remove, notes }: DataDeletion): Promise<void> {
  const failed: FailedRemoval[] = [];
  for (const { path, what, emptiedFolder } of remove) {
    if (!await deleteNaming(path, what, failed)) continue;
    if (emptiedFolder) await rmdir(dirname(path)).catch(() => undefined);
  }
  if (remove.length === 0) process.stdout.write("No rules, history or backups to delete.\n");
  for (const note of notes) process.stdout.write(`${note}\n`);
  printFailedRemovals(failed);
}

/** A path the uninstall could not remove or delete, with why. */
interface FailedRemoval {
  path: string;
  reason: string;
}

/** Deletes `path`, saying so, and whether it went; one that did not is added to `failed`. */
async function deleteNaming(path: string, what: string, failed: FailedRemoval[]): Promise<boolean> {
  try {
    await removeWithRetry(path);
    process.stdout.write(`Deleted ${path} (${what}).\n`);
    return true;
  } catch (error) {
    failed.push({ path, reason: error instanceof Error ? error.message : String(error) });
    return false;
  }
}

/** Each path `--delete-data` could not delete, with the command that finishes the job. */
function printFailedRemovals(failed: readonly FailedRemoval[]): void {
  for (const { path, reason } of failed) {
    process.stdout.write(`Could not delete ${path} (${reason}). Close every coding agent and terminal still running Rerail, then run: ${cleanupCommand(path, false)}\n`);
  }
}

/**
 * What the uninstall deletes from the installation, each with what it is, in the order it goes: the installed
 * package, the packages set-up installed beside it, and what it drew for the coding agents it is now disconnected from.
 * A folder with `ours` goes whole only when everything in it is Rerail's; otherwise only Rerail's entries go and the
 * folder stays, so a Rerail home shared with other files (`RERAIL_HOME=$HOME`) keeps its own `bin`, `versions`,
 * `packs` or `kernels`.
 */
function installedFiles(context: SetupContext): Array<{ path: string; what: string; ours?: (name: string, path: string) => boolean }> {
  const { updater } = context;
  // `rerail.cmd` and, on Windows, Git Bash's `rerail` beside it; each carries the header Rerail writes. A launcher
  // write cut short leaves `<launcher>.<pid>.<uuid>.tmp`, possibly before the header was written.
  const launchers = new Set([basename(updater.launcherPath), "rerail"]);
  const launcherWrite = (name: string) => /^(.+)\.\d+\.[0-9a-f-]+\.tmp$/u.exec(name)?.[1];
  return [
    { path: updater.currentLink, what: "the active version's link" },
    {
      path: dirname(updater.launcherPath),
      what: "the rerail command",
      ours: (name, path) => (launchers.has(name) && isRerailLauncher(path)) || launchers.has(launcherWrite(name) ?? ""),
    },
    {
      path: updater.versionsRoot,
      what: "the installed versions",
      ours: (name, path) => /^\..+\.staging$/u.test(name) || existsSync(join(path, "node_modules", "@neralabs", "rerail")),
    },
    { path: updater.statePath, what: "the record of the installed versions" },
    { path: installedPacksPrefix(context.home), what: "the installed rule packs", ours: name => RULE_PACK_PREFIX_ENTRIES.has(name) },
    { path: join(context.home, SCAN_PACKS_DIR), what: "the scan's pinned rule packs", ours: name => name === LOCKS_DIR || /^[0-9a-f]{64}$/u.test(name) },
    { path: installedKernelsPrefix(context.home), what: "the installed GPU kernels", ours: name => KERNELS_PREFIX_ENTRIES.has(name) },
    // What an install of the GPU kernels that was stopped leaves beside them (`src/setup/gpu-kernels.ts`).
    ...[KERNELS_STAGING_DIR, KERNELS_ASIDE_DIR].map(name => ({
      path: join(context.home, name),
      what: "an unfinished install of the GPU kernels",
      ours: (entry: string) => KERNELS_PREFIX_ENTRIES.has(entry),
    })),
    { path: join(context.home, STATUS_LINES_FOLDER), what: "the Claude Code status lines", ours: isStatusFileEntry },
    // Every Cursor hook of this home reads it, so an uninstall that left it would leave the next install in cloud mode.
    { path: join(context.home, CURSOR_CLOUD_MARKER), what: "the mark rerail start --cursor-cloud left for Cursor's hooks" },
    { path: mainContentStoreDirectory(), what: "the cache" },
    ...(process.platform === "win32" ? [{ path: legacyWindowsContentStoreDirectory(), what: "the cache an earlier release kept" }] : []),
  ];
}

/** Whether `path` is a content cache folder a Rerail daemon of another home may still hold. */
function isContentCache(path: string): boolean {
  return path === mainContentStoreDirectory() || (process.platform === "win32" && path === legacyWindowsContentStoreDirectory());
}

/** What npm and the rule pack store put in the packs prefix, with the lock a pack change holds. */
const RULE_PACK_PREFIX_ENTRIES: ReadonlySet<string> = new Set(["node_modules", "package.json", "package-lock.json", "staging", ".lock"]);

/** What npm puts in the GPU kernels prefix, and in the prefixes an install of them builds and moves aside beside it. */
const KERNELS_PREFIX_ENTRIES: ReadonlySet<string> = new Set(["node_modules", "package.json", "package-lock.json"]);

/** In the Rerail home: the person's one approval that Rerail may read their coding agent sessions (T2b). */
export const CONSENT_FILE = "consent.json";

/** Which update `packsLeftOutAfterOldUpdater` last spoke of, so it speaks of each one once. */
const OLD_UPDATER_PACKS_HINT_FILE = "old-updater-packs-hint.json";

/**
 * What Rerail itself writes in its home, by the name its writer gives it: settings, records, locks, `rerail activate`'s
 * profiles and device secrets, `rules export`'s dump, the pack verdicts a catalog read keeps, the `.rerail` rule sets turned off for their budget, the remote sink's
 * configuration, tokens and machine id, and the installation. A name a writer puts in the home and this list lacks is
 * taken for someone else's file, so `--delete-data` keeps it and the home.
 */
const RERAIL_HOME_ENTRIES: readonly string[] = [
  CONSENT_FILE,
  SEEN_AGENTS_FILE,
  LAUNCHER_PATH_FILE,
  DAEMON_STATE_FILE,
  DAEMON_PORT_FILE,
  DAEMON_ACCESS_TOKEN_FILE,
  DAEMON_BROWSER_KEYS_FILE,
  UNTAKEN_EVENTS_DIR,
  LOCKS_DIR,
  START_LOCK_DIR,
  AUTOSTART_CLAIM_FILE,
  DAEMON_PATH_FILE,
  RULES_DUMP_FILE,
  CREATED_RULES_FOLDER,
  HOME_RULES_FOLDER,
  HOME_RULES_CONFLICTS_FOLDER,
  HOME_RULES_REMOVED_FOLDER,
  MIGRATE_BACKUPS_FOLDER,
  PROFILES_DIR,
  ACTIVE_PROFILE_FILE,
  DEVICE_SECRETS_DIR,
  INSTALLED_PACKS_DIR,
  INSTALLED_KERNELS_DIR,
  KERNELS_STAGING_DIR,
  KERNELS_ASIDE_DIR,
  PACK_COMPILE_CHECKS_FILE,
  PACK_REFRESH_FOLDER,
  REMOTE_CONFIG_FILE,
  REMOTE_TOKENS_FOLDER,
  MACHINE_ID_FILE,
  STATUS_LINES_FOLDER,
  UPDATE_STATE_FILE,
  UPDATE_CHECK_FILE,
  UPDATE_LOCK_DIR,
  VERSIONS_DIR,
  CONFIG_INSTALLS_DIR,
  SCAN_PACKS_DIR,
  CURRENT_LINK,
  LAUNCHER_DIR,
  SCRUB_HINT_FILE,
  OLD_UPDATER_PACKS_HINT_FILE,
  CURSOR_CLOUD_MARKER,
  WAITED_START_FAILED_FILE,
  RR_CHILDREN_FOLDER,
  BUDGET_STOPS_FILE,
];

/** What Rerail writes in its home under these names and longer ones: SQLite's `-wal` and `-shm`, `rerail update`'s `.pre-update` copy. */
const RERAIL_HOME_ENTRY_PREFIXES: readonly string[] = [RERAIL_DATABASE_FILE, CLAUDE_STATUS_DATABASE_FILE, REMOTE_OUTBOX_FILE, DAEMON_LOG_FILE, HOOK_FAILURES_FILE];

/** The `.<pid>[.<uuid>].tmp` or `.old` a write cut short leaves beside what it writes. */
const CUT_SHORT_WRITE = /\.\d+(?:\.[0-9a-f-]+)?\.(?:tmp|old)$/u;

/** Whether `name`, at the top of a Rerail home, is something Rerail wrote there. */
function isRerailHomeEntry(name: string): boolean {
  const written = name.replace(CUT_SHORT_WRITE, "");
  return RERAIL_HOME_ENTRIES.includes(written) || RERAIL_HOME_ENTRY_PREFIXES.some(prefix => written.startsWith(prefix));
}

/**
 * The command that finishes removing `path` by hand. PowerShell: single quotes expand nothing, and `-LiteralPath` reads
 * `[` and `]` as themselves. A link (`current`, a junction on Windows) goes through .NET's non-recursive
 * `Directory.Delete`, which removes the link and never follows it as Windows PowerShell's `Remove-Item -Recurse` does,
 * and, unlike cmd's `rmdir`, expands no `%NAME%` in the path.
 */
export function cleanupCommand(path: string, link: boolean, platform: NodeJS.Platform = process.platform): string {
  if (platform !== "win32") return commandLine("posix", ["rm", "-rf", path]);
  const powershell = powershellLiteral(path);
  return link ? `[System.IO.Directory]::Delete(${powershell})` : `Remove-Item -LiteralPath ${powershell} -Recurse -Force`;
}

function isRerailLauncher(path: string): boolean {
  try {
    return readFileSync(path, "utf8").includes(LAUNCHER_HEADER);
  } catch {
    return false;
  }
}

function pathExists(path: string): boolean {
  try {
    lstatSync(path);
    return true;
  } catch {
    return false;
  }
}

/**
 * Another Rerail daemon (another `RERAIL_HOME`'s) that still holds the machine-wide cache, by the pid its record names.
 * The record outlives a daemon ended without its cleanup (on Windows, at every logoff), so the pid counts only while
 * it may still be a daemon, refined by the cache's main-instance lock everywhere but Windows, where asking the lock
 * would load the engine from the `versions/` this uninstall removes (`mainInstanceHolderRuns`). `machine` is this one
 * unless a test names another.
 */
export function cacheHolder(cache: string, machine?: DaemonMachine): number | undefined {
  try {
    const { pid } = JSON.parse(readFileSync(join(cache, MAIN_INSTANCE_HOLDER_FILE), "utf8")) as { pid?: unknown };
    return typeof pid === "number" && Number.isInteger(pid) && pid !== process.pid && mainInstanceHolderRuns(cache, pid, machine) ? pid : undefined;
  } catch {
    return undefined;
  }
}

/**
 * What the uninstall removes and keeps, decided before anything goes so `--dry-run` says the same as the real run. A
 * kept path with `cleanup` is Rerail's, kept only while something else uses it; the run says how to delete it after.
 */
interface InstallationRemoval {
  remove: Array<{ path: string; what: string }>;
  keep: Array<{ path: string; what: string; why: string; cleanup?: string }>;
}

function planRemoval(context: SetupContext): InstallationRemoval {
  const remove: InstallationRemoval["remove"] = [];
  const keep: InstallationRemoval["keep"] = [];
  for (const { path, what, ours } of installedFiles(context)) {
    if (!pathExists(path)) continue;
    const holder = isContentCache(path) ? cacheHolder(path, context.machine) : undefined;
    if (holder !== undefined) {
      keep.push({ path, what, why: `another Rerail daemon, pid ${holder}, still uses it`, cleanup: heldCacheCleanup(path) });
      continue;
    }
    if (ours === undefined) {
      remove.push({ path, what });
      continue;
    }
    let entries: string[];
    try {
      entries = readdirSync(path);
    } catch {
      keep.push({ path, what, why: "it is not a folder Rerail made" });
      continue;
    }
    const foreign = entries.filter(name => !ours(name, join(path, name)));
    if (foreign.length === 0) {
      remove.push({ path, what });
      continue;
    }
    for (const name of entries) if (!foreign.includes(name)) remove.push({ path: join(path, name), what });
    keep.push({ path, what, why: `it holds files that are not Rerail's: ${foreign.sort().join(", ")}` });
  }
  return { remove, keep };
}

/**
 * The uninstall's last step, once the coding agents are disconnected, the daemon has stopped and the data is kept in
 * the Rerail home or deleted: delete the installation itself (the versions, the launcher, `current`, the rule packs, the GPU kernels and the cache), so
 * "removed from this computer" holds. `current` is unlinked, never followed: `install --root` points it at a checkout.
 * A file Windows keeps locked (a session still running Rerail, an antivirus scan) is named with the command that
 * finishes the job; the uninstall itself has happened, so it still exits 0. Returns what it set out to remove and keep.
 */
async function removeInstallation(context: SetupContext, dryRun: boolean): Promise<InstallationRemoval> {
  const removal = planRemoval(context);
  const { remove, keep } = removal;
  if (dryRun) {
    for (const { path, what } of remove) process.stdout.write(`Would remove ${path} (${what}).\n`);
    for (const { path, what, why } of keep) process.stdout.write(`Would keep ${path} (${what}): ${why}.\n`);
    return removal;
  }
  const failed = await removeEach(context, remove);
  for (const { path, what, why, cleanup } of keep) process.stdout.write(`Kept ${path} (${what}): ${[`${why}.`, cleanup].filter(Boolean).join(" ")}\n`);
  for (const { path, reason } of failed) {
    const command = cleanupCommand(path, path === context.updater.currentLink);
    process.stdout.write(`Could not remove ${path} (${reason}). Close every coding agent and terminal still running Rerail, then run: ${command}\n`);
  }
  return removal;
}

/** Removes each path of the installation, saying so; returns those it could not remove, with why. */
async function removeEach(context: SetupContext, remove: InstallationRemoval["remove"]): Promise<FailedRemoval[]> {
  const failed: FailedRemoval[] = [];
  for (const { path, what } of remove) {
    try {
      if (path === context.updater.currentLink) await unlink(path);
      // Retried while Windows holds a file in it for a moment, as the updater's staging cleanup is.
      else await removeWithRetry(path);
      process.stdout.write(`Removed ${path} (${what}).\n`);
    } catch (error) {
      failed.push({ path, reason: error instanceof Error ? error.message : String(error) });
    }
  }
  return failed;
}

/** What gives the kept data back once the `rerail` command is gone: set-up, which opens the data where it is. */
export const SET_UP_AGAIN = "npx @neralabs/rerail setup";
/** What deletes the kept data once the `rerail` command is gone: the uninstall that removes everything. */
export const DELETE_KEPT_DATA = "npx @neralabs/rerail install --remove --delete-data";

/**
 * After the uninstall that keeps the data: where it is, what brings it back and what deletes it. In a Rerail home
 * shared with other files (`RERAIL_HOME=$HOME`) it names Rerail's files alone, and never a folder kept for the files in
 * it that are not Rerail's (`bin`, `versions`, `packs`, `kernels`). A dry run, before the daemon's stop, names no files.
 */
async function describeKeptData(context: SetupContext, { keep }: InstallationRemoval, dryRun: boolean): Promise<void> {
  const { home } = context;
  const said: string[] = [];
  if (dryRun) {
    said.push(`Would keep your data in ${home}: the rules kept on this computer, every repository's history and Rerail's settings.`);
  } else {
    const entries = (await readdir(home).catch(() => [])).sort();
    const keptForOthers = new Set(keep.map(({ path }) => path));
    const ours = entries.filter(name => isRerailHomeEntry(name) && !keptForOthers.has(join(home, name)));
    const databases = ours.filter(name => name.startsWith(RERAIL_DATABASE_FILE));
    const settings = ours.filter(name => !databases.includes(name));
    said.push(`Kept your data in ${home}${ours.length < entries.length ? ", which also holds files that are not Rerail's" : ""}:`);
    if (databases.length > 0) said.push(`  ${databases.join(", ")}: the rules kept on this computer and every repository's history`);
    if (settings.length > 0) said.push(`  ${settings.join(", ")}: Rerail's settings, logs and records`);
  }
  said.push("Each repository's session ledgers stay in its .rerail/sessions folder.");
  for (const backup of earlierBackups()) said.push(`${dryRun ? "Would also keep" : "Also kept"} ${backup}: rules and history an uninstall before this release moved there.`);
  said.push(`To get your data back, set Rerail up again: ${SET_UP_AGAIN}`, `To delete it instead: ${DELETE_KEPT_DATA}`);
  process.stdout.write(`${said.join("\n")}\n`);
}

/** What the steps of `--delete-data` before its last one dealt with, and the agent configs the removal went through. */
interface HomeDeletionInput {
  installation: InstallationRemoval;
  /** Every path the data step set out to delete. */
  deleted: ReadonlySet<string>;
  /** Each agent config file the removal changed or checked. */
  configs: readonly string[];
}

const HOME_ENTRY = "Rerail's settings, logs and records";

/**
 * `--delete-data`'s last step, after the data and the installation: delete everything else Rerail wrote in its home
 * (`isRerailHomeEntry`), then the home itself once that leaves it empty, so nothing Rerail wrote stays there. What the
 * steps before set out to delete is theirs, failures included, and a folder `planRemoval` kept for the files in it that
 * are not Rerail's stays; a home shared with other files (`RERAIL_HOME=$HOME`) keeps those files. The device secret of
 * each `rerail activate` profile goes from the system credential store too, its name read before `profiles/` goes.
 * Last, it names what it cannot reach, each with the command that deletes it.
 */
async function deleteRerailHome(context: SetupContext, input: HomeDeletionInput, dryRun: boolean): Promise<void> {
  const { home } = context;
  const { keep, remove } = input.installation;
  const handled = new Set([...input.deleted, ...remove.map(({ path }) => path), ...keep.map(({ path }) => path)]);
  const entries = existsSync(home) ? readdirSync(home).sort() : [];
  const sweep = entries.map(name => join(home, name)).filter(path => isRerailHomeEntry(basename(path)) && !handled.has(path));
  const profiles = systemStoreProfiles(home);
  if (dryRun) listHomeDeletion(home, entries, sweep, profiles, keep);
  else await applyHomeDeletion(home, sweep, profiles, keep);
  const notes = [storageRootNote(input.deleted, dryRun), unrecordedLedgersNote(), ...await configCopyNotes(input.configs, dryRun)];
  for (const note of notes) if (note !== undefined) process.stdout.write(`${note}\n`);
}

function listHomeDeletion(home: string, entries: readonly string[], sweep: readonly string[], profiles: readonly string[], keep: InstallationRemoval["keep"]): void {
  for (const profile of profiles) process.stdout.write(`Would delete the device secret of profile ${profile} from the system credential store.\n`);
  for (const path of sweep) process.stdout.write(`Would delete ${path} (${HOME_ENTRY}).\n`);
  if (entries.length === 0) return;
  process.stdout.write(entries.some(name => holdsOthers(home, name, keep)) ? `Would keep ${home}, which also holds files that are not Rerail's.\n` : `Would delete ${home} (the Rerail home).\n`);
}

async function applyHomeDeletion(home: string, sweep: readonly string[], profiles: readonly string[], keep: InstallationRemoval["keep"]): Promise<void> {
  for (const profile of profiles) await deleteDeviceSecret(profile);
  const failed: FailedRemoval[] = [];
  for (const path of sweep) await deleteNaming(path, HOME_ENTRY, failed);
  await deleteHomeFolder(home, keep, failed);
  printFailedRemovals(failed);
}

/** Whether `name` in the Rerail home is, or holds, something that is not Rerail's. */
function holdsOthers(home: string, name: string, keep: InstallationRemoval["keep"]): boolean {
  return !isRerailHomeEntry(name) || keep.some(({ path }) => path === join(home, name));
}

/** The home itself, once nothing is left in it: never deleted recursively, so whatever is still in it stays. */
async function deleteHomeFolder(home: string, keep: InstallationRemoval["keep"], failed: FailedRemoval[]): Promise<void> {
  const left = await readdir(home).catch(() => undefined);
  if (left === undefined) return;
  // What Rerail could not delete is named with its own command already.
  if (left.some(name => holdsOthers(home, name, keep))) process.stdout.write(`Kept ${home}, which also holds files that are not Rerail's.\n`);
  if (left.length > 0) return;
  try {
    await rmdir(home);
    process.stdout.write(`Deleted ${home} (the Rerail home).\n`);
  } catch (error) {
    failed.push({ path: home, reason: error instanceof Error ? error.message : String(error) });
  }
}

/** The `rerail activate` profiles whose device secret the system credential store holds: none with the file store. */
function systemStoreProfiles(home: string): string[] {
  if (process.env.RERAIL_DEVICE_SECRET_STORE === "file") return [];
  try {
    return readdirSync(join(home, PROFILES_DIR), { withFileTypes: true }).filter(entry => entry.isDirectory()).map(entry => entry.name).sort();
  } catch {
    return [];
  }
}

async function deleteDeviceSecret(profile: string): Promise<void> {
  try {
    await deviceSecretStore().remove(profile);
    process.stdout.write(`Deleted the device secret of profile ${profile} from the system credential store.\n`);
  } catch (error) {
    process.stdout.write(`Could not delete the device secret of profile ${profile} from the system credential store (${error instanceof Error ? error.message : String(error)}).\n`);
  }
}

/*
 * What `--delete-data` cannot reach, each named with the command that deletes it: the ledgers under the
 * `RERAIL_STORAGE_ROOT` set now, ledgers in checkouts the database never recorded, and the `<file>.<timestamp>.bak`
 * copies of agent configs, which hold the person's own settings.
 */

/** A custom storage root may hold the person's own files (`isDefaultStorageRoot`), so it is named, never deleted. */
function storageRootNote(deleted: ReadonlySet<string>, dryRun: boolean): string | undefined {
  const { storageRoot } = resolveSessionPaths(process.cwd());
  if (isDefaultStorageRoot(storageRoot, process.cwd()) || !pathExists(storageRoot)) return undefined;
  // A recorded checkout's ledgers, which the data step deletes, by the path the database gives it.
  const real = realPath(storageRoot);
  if ([...deleted].some(path => realPath(path) === real)) return undefined;
  return `${dryRun ? "Would keep" : "Kept"} ${storageRoot} (the session ledgers RERAIL_STORAGE_ROOT names): it may hold files that are not Rerail's. If it holds only Rerail's, delete it with: ${cleanupCommand(storageRoot, false)}`;
}

/** `path` with every link resolved, or as given when it does not exist. */
function realPath(path: string): string {
  try {
    return realpathSync(path);
  } catch {
    return path;
  }
}

function unrecordedLedgersNote(): string {
  // A placeholder, not a checkout: `defaultStorageRoot` would resolve it against this folder.
  const ledgers = join("<checkout>", ".rerail", "sessions");
  return `Session ledgers in a checkout Rerail never recorded are not found. Delete each checkout's with: ${cleanupCommand(ledgers, false)}`;
}

async function configCopyNotes(configs: readonly string[], dryRun: boolean): Promise<string[]> {
  if (dryRun) {
    return configs.length === 0 ? [] : ["Would keep the <file>.<timestamp>.bak copy it writes beside each agent config file it changes, and earlier ones; the removal names each with the command that deletes it."];
  }
  return (await configCopies(configs)).map(({ copy, config }) =>
    `Kept ${copy} (a copy of ${config} from before Rerail changed it). Delete it with: ${cleanupCommand(copy, false)}`);
}

/** The `.<timestamp>[.<uuid>].bak` a registration write leaves beside the file it replaces (`writeTextFile`). */
const CONFIG_COPY = /^\.\d{4}-\d{2}-\d{2}T\d{2}-\d{2}-\d{2}-\d{3}Z(?:\.[0-9a-f-]+)?\.bak$/u;

/**
 * Every copy registration left beside each of `configs`: beside the file a config that is a link leads to, and named
 * by the path the person knows otherwise.
 */
async function configCopies(configs: readonly string[]): Promise<Array<{ copy: string; config: string }>> {
  const copies: Array<{ copy: string; config: string }> = [];
  for (const config of new Set(configs)) {
    const link = lstatSync(config, { throwIfNoEntry: false })?.isSymbolicLink() === true;
    const target = link ? await realpath(config).catch(() => config) : config;
    const name = basename(target);
    const siblings = await readdir(dirname(target)).catch(() => [] as string[]);
    for (const sibling of siblings.sort()) {
      if (sibling.startsWith(name) && CONFIG_COPY.test(sibling.slice(name.length))) copies.push({ copy: join(dirname(target), sibling), config });
    }
  }
  return copies;
}

/**
 * {@link notRunLine} for the packs installed in `home`; undefined when every rule runs, or when the catalog cannot be
 * read, which `rerail packs list` reports.
 */
function installedRulesNotRun(home: string): string | undefined {
  try {
    return notRunLine(packsWithRulesNotRun(loadRuleCatalog(home)));
  } catch {
    return undefined;
  }
}

/**
 * `rerail install --refresh`: register this version again with every coding agent already connected to the managed
 * install, so commands it added arrive and ones it retired go, and write the launcher again; `rerail update` runs it
 * from the version it activated. Both then name the node it runs on. Coding agents never connected stay untouched, and
 * one whose configuration cannot be read to tell is named and left alone. A daemon running from another package is
 * replaced by this one's ({@link replaceOtherPackageDaemon}). Exits 1 only when a connected coding agent could not be
 * refreshed.
 */
async function runRefresh(context: SetupContext): Promise<number> {
  const root = registrationRoot(context);
  const result = await refreshCodingAgents(root, codingAgentHome());
  printRefreshedAgents(root, result);
  await refreshActiveVersion(context);
  for (const { agent, message } of result.failures) {
    process.stderr.write(`rerail: could not refresh ${CODING_AGENT_NAMES[agent]}: ${message}\n`);
  }
  if (result.failures.length === 0) return 0;
  process.stderr.write("rerail: fix that, then run rerail install --refresh\n");
  return 1;
}

/** What the refresh did in each coding agent connected to `root`, and which it could not read; failures are said last. */
function printRefreshedAgents(root: string, result: Awaited<ReturnType<typeof refreshCodingAgents>>): void {
  if (result.agents.length === 0 && result.failures.length === 0 && result.unchecked.length === 0) {
    process.stdout.write(`No coding agents are connected to ${root}; nothing to refresh.\n`);
  }
  printAgentChanges(result);
  for (const { agent, message } of result.unchecked) {
    process.stdout.write(`  note: left ${CODING_AGENT_NAMES[agent]} alone: its configuration could not be read to tell whether Rerail is connected (${message})\n`);
  }
}

/** The coding agents the refresh registered again, and what it created or updated in them; nothing when there are none. */
function printAgentChanges(result: Awaited<ReturnType<typeof refreshCodingAgents>>): void {
  if (result.agents.length === 0) return;
  const changed = result.changes.filter(change => change.action === "created" || change.action === "updated");
  const names = result.agents.map(id => CODING_AGENT_NAMES[id]).join(", ");
  process.stdout.write(changed.length === 0 ? `Coding agents up to date: ${names}\n` : `Refreshed Rerail in ${names}:\n`);
  // Notes about a change come only with one; a note about the agent's state (OMP's plugin install loading Rerail
  // too) holds whether or not this refresh changed anything, so every note is printed.
  printReport({ changes: changed, notes: result.notes }, false);
}

/** The rest of what the refresh brings over to this version, beside the coding agents' hooks, each said as it changes. */
async function refreshActiveVersion(context: SetupContext): Promise<void> {
  // The hooks now name the node this runs on; the launcher names it too, or it would keep the one an earlier
  // set-up recorded and, once that is upgraded or removed, fall back to whichever `node` PATH has.
  if (await context.updater.refreshLauncher()) {
    process.stdout.write(`Launcher: ${context.updater.launcherPath} now runs ${pinnedNodePath()}\n`);
  }
  // An install made by a version whose set-up never wrote PATH keeps the launcher off it until something puts it
  // on: the refresh every update ends with is that something, once. A set-up that handled PATH leaves a record, and
  // from then on PATH is the person's: a block they took out stays out.
  printLine(await repairLauncherPath(context));
  // Every update ends with this refresh, run by the version it activated: the one place an update hears what that
  // version's engine says of the packs it keeps at their installed versions.
  printLine(installedRulesNotRun(context.home));
  printLine(await packsLeftOutAfterOldUpdater(context));
  // The GPU kernels package of this version, for the GPU this machine has now (decision 0651). Before the daemon is
  // replaced: the engine names the package's directory as it loads, so a daemon started first would compile instead.
  printLine(await activeGpuKernels(context));
  // The version it activated takes over the daemon too, so the dashboard and engine are that version's from now on,
  // not from a coding agent's next hook. The daemon is not the refresh's to fail on: an update goes on to the packs.
  printLine(await replaceOtherPackageDaemon(context).catch(daemonCheckFailed));
  // Auto-retire merged local copies and print a short non-blocking notice if any custom rules remain on this computer.
  // Migration is never allowed to fail the refresh or block `rerail packs update`.
  await migrateLibraryRulesOnRefresh(context.home).catch(() => undefined);
  // `rerail update` writes no repository's files (Decision 0797 §3): what `rerail migrate` would move is only said.
  for (const line of pendingMigrationLines(context.home, process.cwd())) process.stdout.write(`${line}\n`);
  // After an update to a version that scrubs what it stores: once, the hint to scrub what earlier versions stored. It
  // asks the person to run a command, so it comes last, where the update's other lines cannot bury it.
  const scrubHint = scrubHintOnce(context.home);
  if (scrubHint !== undefined) process.stdout.write(`\n${scrubHint}`);
}

/** The first release whose `rerail update` moves the installed rule packs itself, with `rerail packs update`, once this refresh is done. */
const FIRST_UPDATER_MOVING_PACKS = "0.2.1";

/**
 * Once after an update run by a release before {@link FIRST_UPDATER_MOVING_PACKS}: the installed rule packs this
 * version leaves out that the version it replaced loaded, and the command that moves them. Such an updater only names
 * those packs, and 0.1.0 to 0.1.4 suggest `rerail packs add <id>`, which keeps the version installed; this refresh is the
 * one step of that update the new version runs. The update state keeps `previous` past later refreshes and updates that
 * find nothing new, so `OLD_UPDATER_PACKS_HINT_FILE` records the update spoken of. Undefined after an update from a
 * later release, which runs `rerail packs update` next, when nothing is left out, once said, or when the update state
 * or the packs cannot be read.
 */
async function packsLeftOutAfterOldUpdater(context: SetupContext): Promise<string | undefined> {
  try {
    const { current, previous } = await context.updater.readState();
    if (previous === undefined || compareSemver(previous.version, FIRST_UPDATER_MOVING_PACKS) >= 0) return undefined;
    const update = `${previous.version} -> ${current.version}`;
    const marker = join(context.home, OLD_UPDATER_PACKS_HINT_FILE);
    if (recordedUpdate(marker) === update) return undefined;
    const leftOut = packsLeftOutByCore(context.home, current.version, previous.version);
    if (leftOut.length === 0) return undefined;
    // Not being able to record it only means the lines show again on the next refresh.
    await writeFile(marker, `${JSON.stringify({ update })}\n`, { mode: 0o600 }).catch(() => undefined);
    const one = leftOut.length === 1;
    return [
      `Rerail ${current.version} leaves out ${one ? "this rule pack" : `these ${leftOut.length} rule packs`}, so repositories that add ${one ? "it run none of its" : "them run none of their"} rules:`,
      ...leftOut.map(line => `  ${line}`),
      `Rerail ${previous.version}'s update does not move rule packs: run \`rerail packs update\` to move each one to the newest version that fits; one with no such version stays left out. \`rerail packs add <id>\` keeps the version installed.`,
    ].join("\n");
  } catch {
    return undefined;
  }
}

/** The update `marker` records, or undefined when there is none or it cannot be read: such a marker counts as missing. */
function recordedUpdate(marker: string): unknown {
  try {
    return (JSON.parse(readFileSync(marker, "utf8")) as { update?: unknown } | null)?.update;
  } catch {
    return undefined;
  }
}

/** The GPU kernels package of the active version ({@link setUpGpuKernels}): its line, or undefined. */
async function activeGpuKernels(context: SetupContext): Promise<string | undefined> {
  const version = await context.updater.readState().then(({ current }) => current.version, () => undefined);
  return version === undefined ? undefined : await (context.gpuKernels ?? setUpGpuKernels)(context.home, version);
}

/** Prints `line` on stdout, when there is one. */
function printLine(line: string | undefined): void {
  writeLine(process.stdout, line);
}

/** Writes `line` to `stream`, when there is one. */
function writeLine(stream: NodeJS.WritableStream, line: string | undefined): void {
  if (line !== undefined) stream.write(`${line}\n`);
}

/**
 * Put the launcher on PATH where no set-up ever handled it; the line to print when that changed or failed, else
 * undefined. A run that wrote no launcher (an install that failed) has nothing to put on PATH yet.
 */
async function repairLauncherPath(context: SetupContext): Promise<string | undefined> {
  const { launcherPath } = context.updater;
  if (existsSync(launcherPathMarker(context.home)) || !existsSync(launcherPath)) return undefined;
  const { binDir, change } = await putLauncherOnPath(context);
  return describeLauncherPath(change, binDir, "add");
}

/** What one `rerail install` is to do, checked before anything changes. */
interface InstallPlan {
  readonly parsed: ReturnType<typeof registrationArguments>;
  /** The root `--root` names. */
  readonly explicitRoot: string | undefined;
  readonly root: string;
  readonly remove: boolean;
  /** What `--keep-data` or `--delete-data` says to do with the data; undefined when neither is given. */
  readonly data: UninstallData | undefined;
  /** The managed install: `current`, or before any set-up the running package, which is what Pi's gallery entry stands in for. A checkout registered with `--root` never wrote it. */
  readonly managed: boolean;
  /** Removing every coding agent from the managed install is the uninstall. Removing one coding agent, or a checkout registered with `--root`, leaves the shared rules and history in place. */
  readonly uninstall: boolean;
}

async function installRoot(options: ReadonlyMap<string, string>, context: SetupContext, remove: boolean, dryRun: boolean): Promise<Pick<InstallPlan, "explicitRoot" | "root" | "managed">> {
  const rootArgument = options.get("--root");
  const explicitRoot = rootArgument === undefined ? undefined : resolve(rootArgument);
  const root = explicitRoot === undefined
    ? registrationRoot(context)
    : await activateExplicitRoot(context, explicitRoot, remove, dryRun);
  return { explicitRoot, root, managed: explicitRoot === undefined || root === context.updater.currentLink };
}

async function planInstall(flags: ReadonlySet<string>, options: ReadonlyMap<string, string>, context: SetupContext): Promise<InstallPlan> {
  const parsed = registrationArguments(options, flags);
  const remove = flags.has("--remove");
  const data = dataFlag(flags, remove);
  const located = await installRoot(options, context, remove, parsed.dryRun);
  const uninstall = isUninstall(remove, parsed.hosts, located.managed);
  // Checked before anything changes: the data is everyone's, so only the whole uninstall deletes it, or keeps it.
  if (data === "delete" && !uninstall) throw new Error("install --delete-data deletes every repository's history, so it only goes with removing Rerail from every coding agent: drop --agents, and --root unless it names the active install");
  if (data === "keep" && !uninstall) throw new Error("install --keep-data answers the uninstall's question, and removing Rerail from only some coding agents touches no data: drop --keep-data, or --agents and --root unless it names the active install");
  return { parsed, remove, data, uninstall, ...located };
}

/** The answer `--keep-data` or `--delete-data` gives the uninstall's question; each goes with `--remove`, and only one. */
function dataFlag(flags: ReadonlySet<string>, remove: boolean): UninstallData | undefined {
  const given = UNINSTALL_ANSWERS.filter(answer => flags.has(answer.flag));
  for (const { flag } of given) if (!remove) throw new Error(`install ${flag} goes with --remove`);
  if (given.length > 1) throw new Error("install --keep-data and --delete-data answer one question: give one of them");
  return given[0] === undefined ? undefined : given[0] === KEEP_DATA ? "keep" : "delete";
}

/** The whole uninstall: the managed install removed from every coding agent, with no `--agents` list narrowing it. */
const isUninstall = (remove: boolean, hosts: readonly Harness[] | undefined, managed: boolean): boolean => remove && hosts === undefined && managed;

/** Registers with or unregisters from the coding agents, records the agents it saw, and returns what it changed. */
async function applyInstallPlan({ parsed, root, remove, managed }: InstallPlan, context: SetupContext): Promise<RegistrationReport> {
  process.stdout.write(`${remove ? "Removing Rerail from" : "Connecting Rerail to"} coding agents for ${root}${parsed.dryRun ? " (dry run)" : ""}\n`);
  // Pi's gallery entry goes with the managed install, so its removal takes that entry out too.
  const report = remove
    ? await unregisterHarnesses({ ...registrationOptions(root, codingAgentHome(), parsed), managed })
    : await registerHarnesses(registrationOptions(root, codingAgentHome(), parsed));
  printReport(report, parsed.dryRun);
  // What `rerail install` found or was named is seen, so set-up run again connects no agent behind this choice.
  if (!parsed.dryRun) await recordSeenCodingAgents(context.home, [...detectHarnesses(codingAgentHome()), ...(parsed.hosts ?? [])]);
  return report;
}

/**
 * The uninstall's answer to what to do with the data: the flag's, else the person's at a terminal. Where nobody can be
 * asked (a coding agent's shell, CI, a script, or a dry run, which changes nothing to ask about), the data is kept:
 * the answer that can be taken back, and what `--remove` alone did before the question. Undefined when the person
 * cancels the question.
 */
async function uninstallData({ data, parsed }: InstallPlan, context: SetupContext): Promise<UninstallData | undefined> {
  if (data !== undefined) return data;
  const ask = parsed.dryRun || context.askUninstall === null ? undefined : context.askUninstall ?? terminalUninstallQuestion();
  if (ask !== undefined) return await ask(context.home, () => removedEverything(context));
  process.stdout.write(parsed.dryRun
    ? `A dry run asks nothing, so this one shows the uninstall that keeps your data; add ${REMOVE_EVERYTHING.flag} to see what removing everything deletes.\n`
    : `Nobody to ask at a terminal, and neither ${KEEP_DATA.flag} nor ${REMOVE_EVERYTHING.flag} given: the uninstall keeps your data. Run it with ${REMOVE_EVERYTHING.flag} to remove everything.\n`);
  return "keep";
}

/**
 * What removing everything deletes, as its confirmation at a terminal lists it: the data, then the Rerail home, or only
 * Rerail's files in it when it also holds others (`RERAIL_HOME=$HOME`), which the removal keeps, as its dry run says.
 */
function removedEverything(context: SetupContext): string[] {
  const { home } = context;
  const data = planDataDeletion(home, context.machine).remove.map(({ path, what }) => `${path} (${what})`);
  const { keep } = planRemoval(context);
  const shared = (existsSync(home) ? readdirSync(home) : []).some(name => holdsOthers(home, name, keep));
  return [...data, shared ? `Rerail's settings, logs and records in ${home}, which also holds files that are not Rerail's: those stay` : `${home} (the Rerail home, with Rerail's settings, logs and records)`];
}

/** What only the uninstall takes out: the data, unless it is kept, the launcher on PATH and the installation. */
async function finishUninstall({ parsed }: InstallPlan, data: UninstallData, report: RegistrationReport, context: SetupContext): Promise<void> {
  const deleted = data === "delete" ? await deleteRulesAndHistory(context.home, parsed.dryRun, context.machine) : undefined;
  if (data === "keep") await stopKeepingData(context.home, parsed.dryRun);
  const binDir = dirname(context.updater.launcherPath);
  const removed = describeLauncherPath(await removeLauncherFromPath({ binDir, home: codingAgentHome(), dryRun: parsed.dryRun }), binDir, "remove", parsed.dryRun);
  if (removed !== undefined) process.stdout.write(`${removed}\n`);
  if (!parsed.dryRun) await rm(launcherPathMarker(context.home), { force: true });
  const installation = await removeInstallation(context, parsed.dryRun);
  const configs = report.changes.map(({ path }) => path);
  if (deleted !== undefined) await deleteRerailHome(context, { installation, deleted, configs }, parsed.dryRun);
  else await describeKeptData(context, installation, parsed.dryRun);
}

/** A checkout registered with `--root` gets the launcher on PATH too, and says what to do next. */
async function finishExplicitRoot({ parsed }: InstallPlan, context: SetupContext): Promise<void> {
  const { binDir, change } = await putLauncherOnPath(context, parsed.dryRun);
  const pathLine = describeLauncherPath(change, binDir, "add", parsed.dryRun);
  process.stdout.write(["", ...(pathLine === undefined ? [] : [pathLine]), "Next:", "  restart Cursor, Claude Code, Codex, OMP, or Pi so they load the new hooks", ""].join("\n"));
}

async function runRefreshAlone(flags: ReadonlySet<string>, options: ReadonlyMap<string, string>, context: SetupContext): Promise<number> {
  if (flags.size > 1 || options.size > 0) throw new Error("install --refresh takes no other options");
  return await runRefresh(context);
}

export async function runInstallCommand(args: readonly string[], context: SetupContext): Promise<number> {
  if (hasHelpFlag(args)) return writeCommandUsage("install");
  const { flags, options } = parseArguments(
    args,
    { flags: ["--dry-run", "--remove", "--refresh", ...UNINSTALL_ANSWERS.map(answer => answer.flag)], options: ["--root", "--agents"] },
    argument => `Unknown install option: ${argument}`,
  );
  if (flags.has("--refresh")) return await runRefreshAlone(flags, options, context);
  const plan = await planInstall(flags, options, context);
  // Asked before anything changes, so a cancelled question leaves Rerail as it was.
  const data = plan.uninstall ? await uninstallData(plan, context) : undefined;
  if (plan.uninstall && data === undefined) {
    process.stdout.write("Nothing changed: Rerail is still installed.\n");
    return 1;
  }
  const report = await applyInstallPlan(plan, context);
  if (data !== undefined) await finishUninstall(plan, data, report, context);
  if (plan.explicitRoot !== undefined && !plan.remove) await finishExplicitRoot(plan, context);
  return 0;
}

/** Where set-up talks: a terminal it can ask, or a coding agent that relays each question. */
export interface SetupIo extends RepositorySetupIo {
  close(): void;
}

/**
 * The terminal lane needs a TTY on both stdin and stdout, and no `--relay`: set-up never waits on input that a coding
 * agent, or a pipe, will not type. `/rerail-start` and every answer printed for a coding agent pass `--relay`. A command
 * that never `asks` (`rerail stop`, `--json`) gets the terminal lane without a reader, so what is typed ahead stays for
 * the shell.
 */
export function setupIo(args: readonly string[] = [], asks: boolean = !args.includes(JSON_FLAG)): SetupIo {
  const say = (text: string): void => {
    process.stdout.write(`${text}\n`);
  };
  if (args.includes(SETUP_FLAGS.relay) || !process.stdin.isTTY || !process.stdout.isTTY) {
    return { lane: "agent", relayed: args.includes(SETUP_FLAGS.relay), say, close: () => {} };
  }
  if (!asks) return { lane: "terminal", say, close: () => {} };
  // One reader for the run, from its start: lines for the folder and pack prompts, keys for each question's menu. What
  // is typed while no question is on screen is dropped.
  const input = new TerminalInput(process.stdin, text => process.stdout.write(text), undefined, () => process.stdout.columns);
  return {
    lane: "terminal",
    say,
    ask: async (prompt, signal) => await input.line(prompt, signal),
    choose: async (menu, signal) => await input.choose(menu, signal),
    close: () => input.close(),
  };
}

/**
 * Why no browser of the person's can open from here, as far as this process can tell for the daemon too (E6): over SSH
 * the daemon runs on the remote machine as this does. Whether that machine has a display or an opener, and what
 * `BROWSER` its opener keeps to, the daemon decides (`openDashboardThroughDaemon`).
 */
export function remoteSessionReason(env: NodeJS.ProcessEnv): string | undefined {
  return env.SSH_CONNECTION || env.SSH_CLIENT || env.SSH_TTY ? "this looks like a remote session" : undefined;
}

/** The dashboard's hash route for each page set-up links to. */
const DASHBOARD_ROUTES: Record<DashboardPage, string> = { rules: "rules" };

/**
 * The daemon a dashboard link is of; it serves every repository. A running daemon `daemon` does not keep
 * ({@link KEPT_DAEMON}) is replaced by the active install's, on the port it had unless `port` names one, and where none
 * runs the active install's starts. A daemon that does not answer is never killed here; its pid may belong to another
 * process by now, so `startDaemon`'s refusal (with how to stop it) is the answer. `RERAIL_AUTOSTART=0` or `false`
 * ({@link autostartOff}; the updater's health check sets `0`) uses only a daemon it keeps, and starts or replaces none.
 */
async function dashboardDaemon(context: SetupContext, port: number | undefined, daemon: DashboardDaemon): Promise<DaemonState> {
  const packageRoot = await activePackageRoot(context);
  const lookup = await lookupDaemon(context.home);
  const kept = await KEPT_DAEMON[daemon](lookup, packageRoot, port);
  if (kept !== undefined) return kept;
  if (autostartOff()) throw keptByAutostart(lookup);
  const stopped = await stoppedPort(context.home, lookup);
  return await startActiveDaemon(context.home, packageRoot, port ?? stopped);
}

/**
 * Why `RERAIL_AUTOSTART` left a dashboard link with no daemon to keep, by what `lookup` found: none runs
 * (`AutostartOffError`), or one runs the link may not keep (`OtherDaemonKeptError`), each of which a session's start
 * says in its own line (`autostartOffLine`); a daemon that does not answer gets a plain error, as a start would refuse it.
 */
function keptByAutostart(lookup: DaemonLookup): Error {
  const why = `RERAIL_AUTOSTART=${process.env.RERAIL_AUTOSTART} keeps set-up from starting it`;
  if (lookup.status === "absent") return new AutostartOffError(why);
  return foundRunning(lookup) ? new OtherDaemonKeptError(why) : new Error(why);
}

/**
 * The running daemon a dashboard link keeps, of what `lookup` found ({@link DashboardDaemon}). `active`: one running
 * from `packageRoot`, of a release with the engine's proof, on `port` when one is named ({@link keptDaemon}). `running`:
 * any that answers, whatever its package or port, but one of a release before the engine's proof ({@link OlderDaemon}),
 * which Rerail sends nothing and `rerail daemon start` replaces.
 */
const KEPT_DAEMON: Readonly<Record<DashboardDaemon, (lookup: DaemonLookup, packageRoot: string, port: number | undefined) => Promise<DaemonState | undefined>>> = {
  active: keptDaemon,
  running: async lookup => (lookup.status === "running" ? lookup.state : undefined),
};

/** The version directory of the active install, not the current link: the daemon and its SQLite binding belong to it. */
async function activePackageRoot(context: SetupContext): Promise<string> {
  return await realpath(registrationRoot(context));
}

/** What to run to replace a daemon by hand: a stop, then a start from the active install. */
const RESTART_DAEMON = "run rerail daemon stop, then rerail daemon start";

/** Why a daemon from another package keeps running, and what replaces it by hand. */
interface KeptDaemonReason {
  why: string;
  restart: string;
}

/**
 * After `rerail update`, the daemon still running from the version it replaced serves that version's dashboard and
 * engine until a coding agent's hook replaces it. The refresh every update ends with replaces it now, as a hook would,
 * on the port it had ({@link restartOnActivePackage}); the line to print says so. It starts no daemon where none runs,
 * and leaves alone, saying why and how to restart it, one {@link keptReason} names. Undefined when no daemon runs, it
 * runs from the active install, or replacing it failed, which is said on stderr. Throws when the daemon cannot be
 * looked up, as when daemon.json cannot be read ({@link daemonCheckFailed}).
 */
async function replaceOtherPackageDaemon(context: SetupContext): Promise<string | undefined> {
  const packageRoot = await activePackageRoot(context);
  const lookup = await lookupDaemon(context.home);
  if (lookup.status === "absent" || (lookup.status !== "older" && await daemonUsesPackageRoot(lookup.state, packageRoot))) return undefined;
  const kept = keptReason(context.home, lookup);
  if (kept !== undefined) return stillRunsLine(lookup.state, kept);
  return await restartOnActivePackage(context.home, packageRoot, lookup.state);
}

/** Says on stderr that the refresh could not tell which version the daemon runs, and how to restart it; undefined. */
function daemonCheckFailed(error: unknown): undefined {
  process.stderr.write(`rerail: Rerail could not check which version the daemon runs (${errorText(error)}); to restart it, ${RESTART_DAEMON}.\n`);
  return undefined;
}

/** An error's message, or what was thrown as text. */
function errorText(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

/** Why a start leaves alone a daemon that is alive but not running as it should ({@link DaemonLookup}). */
const NOT_ANSWERING: Readonly<Record<Exclude<FoundDaemon["status"], FoundRunning["status"]>, string>> = {
  unresponsive: "it does not answer",
  refused: "it refuses the access capability daemon.json records",
};

/**
 * Why the refresh leaves running the daemon `found`, from another package: `RERAIL_AUTOSTART=0` or `false`, under which
 * nothing replaces it; it does not answer, or refuses the capability, so a start would only refuse it too; it runs a
 * release before the engine's proof ({@link OlderDaemon}), whose record cannot say whether it was started with a
 * `--public-host`, which a start would drop; or a start on its address and port alone would not bring it back as it was
 * ({@link startedWithDefaults}). Undefined when the refresh replaces it.
 */
function keptReason(home: string, found: FoundDaemon): KeptDaemonReason | undefined {
  if (autostartOff()) return { why: `RERAIL_AUTOSTART=${process.env.RERAIL_AUTOSTART} keeps Rerail from replacing it`, restart: RESTART_DAEMON };
  if (!foundRunning(found)) return { why: NOT_ANSWERING[found.status], restart: RESTART_DAEMON };
  if (found.status === "older") return { why: "it is a release before 0.1.5, whose record does not say which options it was started with", restart: `run rerail daemon start with the options you gave it, which ends it first` };
  if (startedWithDefaults(home, found.state)) return undefined;
  return { why: "it was started with options a restart here would drop", restart: `${RESTART_DAEMON} with the options you gave it` };
}

/** The line saying the daemon `old` still runs its version, why, and how to restart it. */
function stillRunsLine(old: DaemonState, { why, restart }: KeptDaemonReason): string {
  return `The Rerail daemon still runs Rerail ${old.version}: ${why}; ${restart}.`;
}

/**
 * Replaces the daemon `old`, from another package, with one from `packageRoot` on the address and port it had, as a hook
 * does (`startDaemonForPackage`, under the start lock), and returns the line saying so; a hook that replaced it first
 * leaves the start nothing to do. The address is a loopback one ({@link startedWithDefaults}), which needs no other
 * option. A replacement that fails is said on stderr ({@link failedRestartLine}) and fails nothing: the coding agents
 * are refreshed all the same.
 */
async function restartOnActivePackage(home: string, packageRoot: string, old: DaemonState): Promise<string | undefined> {
  try {
    const { started, daemon } = await startDaemonForPackage(
      { home, packageRoot, onWaiting: startingDaemonNoticeTo(home) },
      { dev: false, host: old.host, port: old.port },
    );
    const now = started ? `Restarted the Rerail daemon on Rerail ${daemon.state.version} (it ran ${old.version})` : `The Rerail daemon already runs Rerail ${daemon.state.version}`;
    return `${now}; reload an open dashboard to see it.`;
  } catch (error) {
    process.stderr.write(`rerail: ${await failedRestartLine(home, packageRoot, old, error)}\n`);
    return undefined;
  }
}

/**
 * What a failed replacement of the daemon `old` left. While the daemon a start left running (`DaemonStillStartingError`)
 * runs, the replacement is under way, though daemon.json names none yet. Otherwise, by a second look: the stop may have
 * ended the old daemon before the start failed, and then none runs, which a coding agent's hook does not start again;
 * the start may have left the daemon it launched from `packageRoot` running, still coming up; the old daemon may still
 * run; or the look failed too.
 */
async function failedRestartLine(home: string, packageRoot: string, old: DaemonState, error: unknown): Promise<string> {
  if (leftStarting(error)) {
    const upgrade = daemonUpgrading(home);
    if (upgrade === undefined || upgrade.pid !== error.pid) return `Rerail is replacing the daemon of Rerail ${old.version}. ${error.message}`;
    return `Replacing the Rerail ${old.version} daemon. The new one (pid ${error.pid}) is ${upgradingWords(upgrade)}. `
      + `${HOOK_EVENTS_KEPT}. See ${join(home, DAEMON_LOG_FILE)}`;
  }
  const failed = `Rerail could not replace the daemon (${errorText(error)})`;
  const after = await lookupDaemon(home).catch(() => undefined);
  if (after === undefined) return `${failed}; ${RESTART_DAEMON}.`;
  if (after.status === "absent") return `${failed}, and none is running now; run rerail daemon start.`;
  if (after.status !== "older" && await daemonUsesPackageRoot(after.state, packageRoot)) return `${failed}, but one of Rerail ${after.state.version} is coming up or running now; rerail status shows which.`;
  return `${failed}, which still runs Rerail ${after.state.version}; ${RESTART_DAEMON}.`;
}

/** Whether `error` is a `DaemonStillStartingError` whose daemon still runs. */
function leftStarting(error: unknown): error is DaemonStillStartingError {
  return error instanceof DaemonStillStartingError && error.pid !== undefined && processAlive(error.pid);
}

/**
 * Whether the daemon `state` records serves what a start with only its address and port would: the packaged dashboard,
 * over http, on loopback with its capability kept in `home`. A daemon started with `--dev`, TLS, `--allow-remote` or a
 * `--public-host` is none of these, and its record keeps too little of those options to start it with them again.
 */
function startedWithDefaults(home: string, state: DaemonState): boolean {
  return state.ui === "bundled" && state.tlsFingerprint256 === undefined && state.remoteRefused === undefined && accessTokenKept(home, state);
}

/**
 * The daemon `lookup` found, when set-up keeps it: running from `packageRoot` and of a release with the engine's proof
 * ({@link daemonServesPackage}), and on `port` when one is named.
 */
async function keptDaemon(lookup: DaemonLookup, packageRoot: string, port: number | undefined): Promise<DaemonState | undefined> {
  if (lookup.status !== "running" || (port !== undefined && lookup.state.port !== port)) return undefined;
  return await daemonServesPackage(lookup, packageRoot) ? lookup.state : undefined;
}

/**
 * Starts the daemon of `packageRoot` in `home`, on `port` when one is named, saying so while it waits for one another
 * process launched, still in its start.
 */
async function startActiveDaemon(home: string, packageRoot: string, port: number | undefined): Promise<DaemonState> {
  return (await startDaemon({ home, packageRoot, onWaiting: startingDaemonNoticeTo(home) }, { dev: false, ...(port === undefined ? {} : { port }) })).daemon.state;
}

/**
 * Stops the daemon `lookup` found running, one of a release before the proof included, set-up's start taking its place,
 * and gives the port it had.
 */
async function stoppedPort(home: string, lookup: DaemonLookup): Promise<number | undefined> {
  if (!foundRunning(lookup)) return undefined;
  await stopDaemon(home);
  return lookup.state.port;
}

/** `<origin>/?repository=<key>&checkout=<path>#<page>`: the page, scoped to the repository and checkout set-up ran for. */
function pageUrl(origin: string, scope: RulesDashboardScope, page: DashboardPage): string {
  const url = new URL(rulesDashboardUrl(origin, scope));
  url.hash = DASHBOARD_ROUTES[page];
  return url.href;
}

/** What set-up needs from this machine: the coding agents, their registration, the dashboard, and npm for rule packs. */
export function setupEnvironment(context: SetupContext, port?: number): SetupEnvironment {
  return {
    packs: context.packs ?? npmPackStore(context.home),
    progress: streamProgress(process.stderr),
    agentsFound: () => detectHarnesses(codingAgentHome()),
    agentsSeen: () => seenCodingAgents(context.home),
    async connect(agents, repoRoot, options) {
      const home = codingAgentHome();
      // Claude Code's project status line lives in the repository: only one the person said yes to.
      const result = await connectCodingAgents(registrationRoot(context), home, agents, repoRoot, options);
      // A registration Claude Code cannot run records nothing and says nothing: set-up runs the hook as Claude Code
      // will, and one that fails is a failed connection.
      if (agents.includes("claude-code") && !result.failures.some(({ agent }) => agent === "claude-code")) {
        const problem = await runRegisteredClaudeHook(home);
        if (problem !== undefined) result.failures.push({ agent: "claude-code", message: problem, registered: true });
      }
      // One that could not be connected stays unseen, even if `rerail install` recorded it before, so set-up run again
      // connects it once its config is fixed.
      const failed = result.failures.map(({ agent }) => agent);
      await recordSeenCodingAgents(context.home, [...detectHarnesses(home), ...agents].filter(id => !failed.includes(id)));
      await forgetSeenCodingAgents(context.home, failed);
      return result;
    },
    sessionsApproved() {
      try {
        const consent = JSON.parse(readFileSync(join(context.home, CONSENT_FILE), "utf8")) as { sessions?: { approvedAt?: unknown } };
        return typeof consent.sessions?.approvedAt === "string";
      } catch {
        return false;
      }
    },
    async setSessionsApproved(approved) {
      const path = join(context.home, CONSENT_FILE);
      if (!approved) {
        await rm(path, { force: true });
        return;
      }
      await mkdir(context.home, { recursive: true, mode: 0o700 });
      const consent = { sessions: { approvedAt: new Date().toISOString() } };
      await writeFile(path, `${JSON.stringify(consent, null, 2)}\n`, { mode: 0o600 });
    },
    async dashboard(scope, page, open, daemon): Promise<DashboardLink> {
      let origin: string;
      try {
        origin = (await dashboardDaemon(context, port, daemon)).url;
      } catch (error) {
        // Rerail may be on already; the link works once a session brings the daemon up.
        return linkWithoutDaemon(pageUrl(`http://127.0.0.1:${port ?? DEFAULT_DAEMON_PORT}/`, scope, page), error);
      }
      const url = pageUrl(origin, scope, page);
      if (open === "link") return { url, browserOpened: false, linkOnly: true };
      const remote = remoteSessionReason(process.env);
      if (remote !== undefined) return { url, browserOpened: false, noBrowserReason: remote };
      return daemonOpenedLink(url, await openDashboardThroughDaemon(url, context.home));
    },
  };
}

/**
 * The link set-up shows once it asked the daemon to open `url`: opened, or why not. The daemon answers where the page
 * went and never the link it opened, so `url` stays the plain one.
 */
function daemonOpenedLink(url: string, { opening, reason }: CommandOpening): DashboardLink {
  if (opening === "orca-tab" || opening === "system-browser") return { url, browserOpened: true };
  if (opening === "not-opened") return { url, browserOpened: false, noBrowserReason: "BROWSER is set to none" };
  if (opening === "none") return { url, browserOpened: false, noBrowserReason: `the Rerail daemon could not open a browser${reason === undefined ? "" : ` (${reason})`}` };
  return { url, browserOpened: false, noBrowserReason: "the Rerail daemon did not open the dashboard" };
}

/**
 * The link set-up shows where no daemon could be had (`error` says why), `url` on the port one started for it would
 * take, and when `RERAIL_AUTOSTART` kept it from a daemon, the line a session's start says then ({@link DashboardLink}).
 */
function linkWithoutDaemon(url: string, error: unknown): DashboardLink {
  const reason = `The dashboard did not start: ${error instanceof Error ? error.message : String(error)}`;
  const notRunning = autostartOffLine(error);
  return { url, browserOpened: false, noBrowserReason: reason, ...(notRunning === undefined ? {} : { notRunning }) };
}

/** What a set-up run carries into every answer it prints, so the next run acts on the same database, port, scope, coding agents and lane. */
export interface SetupCarry {
  readonly port?: number;
  readonly databasePath?: string;
  /** `rerail start --repository`: set-up starts every checkout of the repository. */
  readonly repository?: boolean;
  /** `--agents`: connect only these coding agents, not every one found. */
  readonly agents?: readonly Harness[];
  /** `--relay`: the agent lane's answers say so, so a coding agent that runs them in a terminal still gets the agent lane. */
  readonly relay?: boolean;
  /** `--powershell`: the coding agent runs the answers in PowerShell, so they are written for it. */
  readonly powershell?: boolean;
}

/**
 * The on-off flags a set-up run carries into every answer it prints, each with its `SetupCarry` field: one row per flag.
 * Every parser of `rerail setup` and `rerail start` takes them (`CARRIED_FLAG_NAMES`), `carriedFlags` reads them, and
 * `carriedArgs` writes them back. `--relay` is not a row: it picks the agent lane (`setupIo`), whose answers carry it.
 */
const CARRIED_FLAGS = [
  { field: "powershell", flag: SETUP_FLAGS.powershell },
  { field: "repository", flag: "--repository" },
] as const satisfies readonly { field: keyof SetupCarry; flag: string }[];

type CarriedFlag = (typeof CARRIED_FLAGS)[number];

/** The carried on-off flags that are on, as their `SetupCarry` fields. */
export type CarriedFlags = { [Field in CarriedFlag["field"]]?: true };

/** The flags `CARRIED_FLAGS` names, for a parser's list of the flags it takes. */
export const CARRIED_FLAG_NAMES: readonly string[] = CARRIED_FLAGS.map(({ flag }) => flag);

/** The carried flags `isOn` says are on, read from a parsed command line (by `flag`) or from a carry (by `field`). */
export function carriedFlags(isOn: (row: CarriedFlag) => boolean): CarriedFlags {
  const on: CarriedFlags = {};
  for (const row of CARRIED_FLAGS) if (isOn(row)) on[row.field] = true;
  return on;
}

/** The carried on-off flags `carry` has on, as arguments. */
function carriedFlagArgs(carry: SetupCarry): string[] {
  return CARRIED_FLAGS.filter(({ field }) => carry[field] === true).map(({ flag }) => flag);
}

function carriedArgs(carry: SetupCarry): string[] {
  return [
    ...(carry.relay === true ? [SETUP_FLAGS.relay] : []),
    ...(carry.port === undefined ? [] : ["--port", String(carry.port)]),
    ...(carry.databasePath === undefined ? [] : ["--database", carry.databasePath]),
    ...carriedFlagArgs(carry),
    // Ids, or `none`, as `setupAgents` reads them; an answer's own `--agents` comes later and wins.
    ...(carry.agents === undefined ? [] : ["--agents", carry.agents.length === 0 ? NO_AGENTS : carry.agents.join(",")]),
  ];
}

/**
 * What starts an answer in `shell`, from what set-up wrote, which stays put between answers (an `npx` copy may not).
 * Never `rerail.cmd`: cmd.exe reads a batch file's arguments again, so the `&` in a folder named `C:\code\R&D` would end
 * the command and run the rest, and a `%NAME%` would expand. A POSIX shell gets the sh launcher, which Git Bash runs on
 * Windows; undefined until it is there. PowerShell, there for Codex and Cursor on Windows, gets node and the installed
 * CLI, or this run's CLI until set-up has installed one, since a bare `rerail` there is `rerail.cmd`.
 */
function answerLauncher(context: SetupContext, shell: Shell): string[] | undefined {
  const { updater } = context;
  if (shell === "posix") {
    const script = join(dirname(updater.launcherPath), "rerail");
    return existsSync(script) ? [script] : undefined;
  }
  const installed = join(updater.currentLink, ENTRY_POINTS.cli);
  return [pinnedNodePath(), existsSync(installed) ? installed : join(context.packageRoot, ENTRY_POINTS.cli)];
}

/**
 * What the coding agent runs to answer a set-up question: the launcher (`answerLauncher`) with what this run carries,
 * for the shell the agent runs it in: PowerShell when the run carries `--powershell`, else a POSIX shell, Git Bash on
 * Windows (`windowsCommandShell`). In a POSIX shell, `rerail setup` until the launcher exists.
 */
export function setupAnswerCommand(context: SetupContext, carry: SetupCarry = {}): SetupCommand | undefined {
  const args = carriedArgs(carry);
  const shell = carry.powershell === true ? "powershell" : "posix";
  const launcher = answerLauncher(context, shell);
  if (launcher === undefined && args.length === 0) return undefined;
  return { words: [...(launcher ?? ["rerail"]), "setup", ...args], shell };
}

/** `--json` on `rerail setup` and `rerail start`: one `SetupStep` on stdout instead of text. */
export const JSON_FLAG = "--json";

/** A failure as `--json` reports it, so stdout stays one JSON object. */
export function errorStep(message: string): SetupStep {
  return { step: "error", screen: message, question: null };
}

const messageOf = (error: unknown): string => (error instanceof Error ? error.message : String(error));

/** Where a set-up run happens: the folder it ran in, and the machine it changes (coding agents, daemon, browser). */
export interface SetupPlace {
  readonly cwd: string;
  /** A database configured in place of the Rerail home's, as an extension's start gate reads it. */
  readonly databasePath?: string;
  environment(port?: number): SetupEnvironment;
}

/** This machine, from `cwd`. */
export function machinePlace(context: SetupContext, cwd: string = process.cwd()): SetupPlace {
  return { cwd, environment: port => setupEnvironment(context, port) };
}

/**
 * `rerail setup` (`npx @neralabs/rerail setup`): the six steps of set-up. Install first (T2), which
 * makes this version the managed install and turns nothing on, then ask, recommend, confirm, start
 * in this repository only, and the summary. Without a TTY, or with `--relay`, each run stops at the next question for
 * the coding agent, which runs set-up again with `--answer`, `--repo` and `--agents`. With `--json` the
 * same run prints one `SetupStep` and nothing else, failures included.
 */
export async function runSetupCommand(
  args: readonly string[],
  context: SetupContext,
  io?: SetupIo,
  nodeVersion: string = process.versions.node,
): Promise<number> {
  if (hasHelpFlag(args)) {
    try {
      const text = commandUsage("setup");
      if (io !== undefined) io.say(text);
      else process.stdout.write(`${text}\n`);
      return 0;
    } finally {
      io?.close();
    }
  }
  const activeIo = io ?? setupIo(args);
  try {
    if (args.includes(JSON_FLAG)) {
      const step = await setupStep(args, context, machinePlace(context), nodeVersion);
      activeIo.say(JSON.stringify(step));
      return step.step === "error" || (step.question !== null && args.includes(SETUP_FLAGS.allowSessions)) ? 1 : 0;
    }
    return await setupText(args, context, activeIo, nodeVersion);
  } finally {
    activeIo.close();
  }
}

interface SetupArguments extends SetupCarry {
  answer?: string;
  repo?: string;
  agentsError?: string;
  packs?: readonly PackVersion[];
  packsError?: string;
  /** `--allow-sessions`: a script's run, never carried into an answer (`SetupRequest.allowSessions`). */
  allowSessions?: boolean;
}

/** Checked before the install, so a typo changes nothing. */
function setupArguments(args: readonly string[]): SetupArguments {
  const { flags, options } = parseArguments(
    args,
    { flags: [JSON_FLAG, SETUP_FLAGS.relay, SETUP_FLAGS.allowSessions, ...CARRIED_FLAG_NAMES], options: ["--answer", "--repo", "--agents", SETUP_FLAGS.packs, "--port", "--database"] },
    argument => `Unknown setup option: ${argument}`,
  );
  const port = options.get("--port");
  const allowSessions = flags.has(SETUP_FLAGS.allowSessions);
  const answer = checkSetupAnswer(options.get("--answer"), allowSessions);
  const repo = options.get("--repo");
  const agents = options.get("--agents");
  const database = options.get("--database");
  return {
    ...(port === undefined ? {} : { port: parsePort(port) }),
    ...(database === undefined ? {} : { databasePath: resolve(database) }),
    ...carriedFlags(({ flag }) => flags.has(flag)),
    ...(answer === undefined ? {} : { answer }),
    ...(allowSessions ? { allowSessions } : {}),
    ...(repo === undefined ? {} : { repo }),
    ...setupAgents(agents, answer),
    ...setupPacks(options.get(SETUP_FLAGS.packs), answer),
  };
}

/** The command a set-up run came from: `rerail setup` itself, or `rerail start --json` handing over to it. */
type SetupOrigin = "setup" | "start";

/**
 * Make this package the active install (T2) when it is not. Only a fresh `rerail setup` installs over another
 * version. An answer (`--answer`, `--repo`), or a step `rerail start --json` began, installs only while nothing is
 * installed yet: OMP's and Pi's `/rerail-start` runs those steps from the session's own package, fixed when the
 * session loaded it, and adopting that one after a `/rerail-update` would undo the update. The coding agent's answer
 * commands run the launcher, which is the active version already. T2's line belongs to a run that installed
 * something, in a repo not on already; it names the repos Rerail is on in already, so an install over an earlier
 * version run from the home folder does not say nothing is on.
 */
async function install(context: SetupContext, parsed: SetupArguments, cwd: string, lane: SetupLane, origin: SetupOrigin): Promise<string | undefined> {
  // `active` is undefined before the first install.
  const [active, running] = await Promise.all([
    realpath(context.updater.currentLink).catch(() => undefined),
    realpath(context.packageRoot).catch(() => context.packageRoot),
  ]);
  const answering = parsed.answer !== undefined || parsed.repo !== undefined;
  if (active === running) return await gpuKernelsOnRerun(context, answering, origin);
  if (keepsActiveInstall(active, answering, origin)) return undefined;
  // A line per install step, never redrawn in place: set-up's questions share the terminal.
  await context.updater.install(undefined, streamProgress({ write: text => process.stderr.write(text) }));
  writeLine(process.stderr, await activeGpuKernels(context));
  if (answering || workspaceStartState(cwd, parsed.databasePath) === "started") return undefined;
  return renderInstalled(lane, startedRepositories(parsed.databasePath)).replace(/\n$/u, "");
}

/**
 * `rerail setup` run again from the active version: the GPU may have changed since the install, so its kernels package
 * is installed again where it differs. An answer run, one per question, or a step `rerail start --json` began leaves it
 * to the run that asked. Says nothing on the set-up's own output: undefined.
 */
async function gpuKernelsOnRerun(context: SetupContext, answering: boolean, origin: SetupOrigin): Promise<undefined> {
  if (!answering && origin === "setup") writeLine(process.stderr, await activeGpuKernels(context));
  return undefined;
}

/** Whether a run leaves the active install as it is: an answer, or a step `rerail start --json` began, once one is in. */
function keepsActiveInstall(active: string | undefined, answering: boolean, origin: SetupOrigin): boolean {
  return active !== undefined && (answering || origin === "start");
}

/** The run's carry: its own arguments, with the place's configured database when it names none. */
function carryOf(parsed: SetupArguments, place: SetupPlace): SetupCarry {
  const databasePath = parsed.databasePath ?? place.databasePath;
  return {
    ...(parsed.port === undefined ? {} : { port: parsed.port }),
    ...(databasePath === undefined ? {} : { databasePath }),
    ...carriedFlags(({ field }) => parsed[field] === true),
    ...(parsed.agents === undefined ? {} : { agents: parsed.agents }),
  };
}

/** The agent lane's request carries `--relay` into every answer it prints. */
function setupRequest(context: SetupContext, parsed: SetupArguments, place: SetupPlace, lane: SetupLane): SetupRequest {
  const carry = { ...carryOf(parsed, place), ...(lane === "agent" ? { relay: true } : {}) };
  const setupCommand = setupAnswerCommand(context, carry);
  return {
    cwd: place.cwd,
    ...(carry.databasePath === undefined ? {} : { databasePath: carry.databasePath }),
    ...(carry.repository === true ? { repository: true } : {}),
    ...(parsed.repo === undefined ? {} : { repo: parsed.repo }),
    ...(parsed.allowSessions === true ? { allowSessions: true } : {}),
    ...(parsed.answer === undefined ? {} : { answer: parsed.answer }),
    ...(parsed.agents === undefined ? {} : { agents: parsed.agents }),
    ...(parsed.agentsError === undefined ? {} : { agentsError: parsed.agentsError }),
    ...(parsed.packs === undefined ? {} : { packs: parsed.packs }),
    ...(parsed.packsError === undefined ? {} : { packsError: parsed.packsError }),
    ...(setupCommand === undefined ? {} : { setupCommand }),
    environment: place.environment(parsed.port),
  };
}

/** T2w for the folder this run is for, once: on the first run and when a folder is named, not on every answer. */
function setupWslNote(place: SetupPlace, parsed: SetupArguments, lane: SetupLane): string | undefined {
  if (parsed.answer !== undefined) return undefined;
  return wslNote(resolve(place.cwd, parsed.repo ?? "."), lane)?.replace(/\n$/u, "");
}

async function setupText(args: readonly string[], context: SetupContext, io: SetupIo, nodeVersion: string): Promise<number> {
  // E2 before anything else: an older Node changes nothing on this machine.
  const node = checkNodeVersion(nodeVersion, io.lane);
  if (!node.ok) {
    io.say(node.message.replace(/\n$/u, ""));
    return 1;
  }
  // E7 and E8: an engine that cannot load here, or no Git, stop set-up before it installs anything.
  const stop = setupPreflight(io.lane);
  if (stop !== undefined) {
    io.say(stop.replace(/\n$/u, ""));
    return 1;
  }
  const parsed = setupArguments(args);
  const banner = renderBanner({ version: context.updater.packageVersionLabel, depth: colourDepth() }, io.lane);
  if (banner !== "") io.say(banner.replace(/\n$/u, ""));
  const place = machinePlace(context);
  const wsl = setupWslNote(place, parsed, io.lane);
  if (wsl !== undefined) io.say(wsl);
  const installedLine = await install(context, parsed, place.cwd, io.lane, "setup");
  if (installedLine !== undefined) io.say(installedLine);
  const pathLine = await launcherOnPath(context, io.lane);
  if (pathLine !== undefined) io.say(pathLine);
  const outcome = await runSetup(io, setupRequest(context, parsed, place, io.lane));
  if (outcome.status === "cancelled") return 1;
  if (parsed.allowSessions !== true || outcome.status !== "waiting") return 0;
  io.say(SCRIPT_STOPPED_AT_QUESTION);
  return 1;
}

/**
 * A script's run (`--allow-sessions`) that stopped at a question: no one is there to answer it, so the run fails and
 * says how the same command answers it. The question above it names its `--answer` values.
 */
const SCRIPT_STOPPED_AT_QUESTION =
  `Set-up stopped at the question above, so Rerail is not on yet. Answer it in the same command: add the ${SETUP_FLAGS.answer} it names, and ${SETUP_FLAGS.packs} for the rule packs.`;

/** `rerail setup --json` as one step: what the CLI prints, and what an extension running Node calls in-process. */
export function setupStep(args: readonly string[], context: SetupContext, place: SetupPlace, nodeVersion: string = process.versions.node): Promise<SetupStep> {
  return jsonSetupStep(args, context, place, nodeVersion, "setup");
}

async function jsonSetupStep(args: readonly string[], context: SetupContext, place: SetupPlace, nodeVersion: string, origin: SetupOrigin): Promise<SetupStep> {
  try {
    const node = checkNodeVersion(nodeVersion, "json");
    if (!node.ok) return errorStep(node.message.replace(/\n$/u, ""));
    const stop = setupPreflight("json");
    if (stop !== undefined) return errorStep(stop.replace(/\n$/u, ""));
    const parsed = setupArguments(args);
    const wsl = setupWslNote(place, parsed, "json");
    const installedLine = await install(context, parsed, place.cwd, "json", origin);
    const pathLine = await launcherOnPath(context, "json");
    const step = await runSetupStep({ ...setupRequest(context, parsed, place, "json"), nextArgs: jsonNextArgs(carryOf(parsed, place)) });
    const stopped = parsed.allowSessions === true && step.question !== null ? [SCRIPT_STOPPED_AT_QUESTION] : [];
    const opening = [wsl, installedLine, pathLine].filter(line => line !== undefined);
    return opening.length + stopped.length === 0 ? step : { ...step, screen: [...opening, step.screen, ...stopped].join("\n") };
  } catch (error) {
    return errorStep(messageOf(error));
  }
}

/**
 * `rerail start --json` as one step: the set-up's first question where the repository is not set up, `done` otherwise.
 * `--relay`, which `/rerail-start` passes, is accepted and `--json` wins: the step is JSON either way.
 */
export async function startStep(args: readonly string[], context: SetupContext, place: SetupPlace): Promise<SetupStep> {
  try {
    const { flags, options } = parseArguments(
      args,
      { flags: [JSON_FLAG, SETUP_FLAGS.relay, ...CARRIED_FLAG_NAMES], options: ["--repo", "--agents", SETUP_FLAGS.packs, "--answer", "--database"] },
      argument => `Unknown start option: ${argument}`,
    );
    const agents = options.get("--agents");
    const database = options.get("--database");
    const databasePath = database === undefined ? place.databasePath : resolve(database);
    const carried = carriedFlags(({ flag }) => flags.has(flag));
    const answer = checkSetupAnswer(options.get("--answer"));
    const workspace = resolve(place.cwd, options.get("--repo") ?? ".");
    // A session opened in the home folder has no repository to start: the set-up asks which project (E3).
    if (workspace === resolve(homedir())) {
      const passed = [
        ...(answer === undefined ? [] : ["--answer", answer]),
        ...(agents === undefined ? [] : ["--agents", agents]),
        ...(options.has(SETUP_FLAGS.packs) ? [SETUP_FLAGS.packs, options.get(SETUP_FLAGS.packs)!] : []),
        ...(databasePath === undefined ? [] : ["--database", databasePath]),
        ...carriedFlagArgs(carried),
      ];
      return await jsonSetupStep([JSON_FLAG, ...passed], context, { ...place, cwd: workspace }, process.versions.node, "start");
    }
    const { agentsError, ...chosen } = setupAgents(agents, answer);
    const carry: SetupCarry = {
      ...(databasePath === undefined ? {} : { databasePath }),
      ...carried,
      ...chosen,
    };
    const setupCommand = setupAnswerCommand(context, carry);
    return await startRerailStep(workspace, {
      ...carry,
      ...(agentsError === undefined ? {} : { agentsError }),
      ...setupPacks(options.get(SETUP_FLAGS.packs), answer),
      ...(answer === undefined ? {} : { answer }),
      ...(setupCommand === undefined ? {} : { setupCommand }),
      nextArgs: jsonNextArgs(carry),
      environment: place.environment(),
    });
  } catch (error) {
    return errorStep(messageOf(error));
  }
}

/** One `--json` run, `setup …` or `start …`, answered in-process as the launcher answers it (the picker's tests). */
export function runSetupStepArgs(args: readonly string[], context: SetupContext, place: SetupPlace): Promise<SetupStep> {
  const [command, ...rest] = args;
  if (command === "setup") return setupStep(rest, context, place);
  if (command === "start") return startStep(rest, context, place);
  return Promise.resolve(errorStep(`Unknown set-up command: ${command ?? ""}`));
}

/** What every `--json` answer's `next.args` start with: set-up again, with what this run carries, as JSON. */
function jsonNextArgs(carry: SetupCarry): string[] {
  return ["setup", ...carriedArgs(carry), JSON_FLAG];
}
