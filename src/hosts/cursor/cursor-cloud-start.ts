import { existsSync } from "node:fs";
import { appendFile, mkdir, readFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { gitText, runGit } from "../../engine/git.js";
import { cursorCloudMarkerPath, markCursorCloud } from "./cursor-cloud.js";
import { defaultRerailHome } from "../../engine/storage/rerail-home.js";
import { DAEMON_LOG_FILE, daemonEngineEndpoint, lookupDaemon, type DaemonState } from "../../runtime/daemon-control.js";
import {
  CURSOR_HOOK_EVENTS,
  registerCursorProjectCommands,
  registerCursorProjectHooks,
  type CursorProjectCommandResult,
  type RegistrationChange,
} from "../../setup/harness-registration.js";

/** The flag of `rerail start` that prepares a Cursor cloud agent's VM. */
export const CURSOR_CLOUD_FLAG = "--cursor-cloud";

/** The project hooks file a Cursor cloud agent loads, relative to the checkout's top folder, as Git names it. */
const PROJECT_HOOKS_FILE = ".cursor/hooks.json";

/** The project commands folder a Cursor cloud agent loads, relative to the checkout's top folder. */
const PROJECT_COMMANDS_DIR = ".cursor/commands";

/** The daemon this VM's hooks send their events to, once it answers: where it serves, and its process. */
export type CloudDaemon = Pick<DaemonState, "url" | "pid">;

/** What this needs of the report of the `rerail start` it runs first (the CLI's `RepositoryStartReport`). */
export interface CloudStartReport {
  status: string;
  repositoryName: string;
}

export interface CursorCloudStartOptions {
  /** The folder `rerail start` acts on: `--repo`, or the current folder. */
  workspace: string;
  /** The database `--database` names; the Rerail home's by default. The cloud marker goes beside it. */
  databasePath?: string;
  /** This install's package root, whose hook script the hook entries run (`registrationRoot`). */
  root: string;
  /** The node the hook entries run; the one set-up recorded by default. */
  nodePath?: string;
  platform?: NodeJS.Platform;
  say: (text: string) => void;
  /** Starts Rerail in the checkout, as a plain `rerail start` does (`startRerail`). */
  start: () => Promise<CloudStartReport>;
  /** Brings the daemon up, or finds it, and waits until it answers; tests pass their own. */
  daemon?: () => Promise<CloudDaemon>;
}

/** How the project hooks file is kept out of Git: listed in the exclude file, or tracked and skipped in this worktree. */
type KeptOutOfGit = { how: "excluded"; excludeFile: string; added: boolean } | { how: "skip-worktree" };

/** How Rerail's project hooks and managed command files in the checkout were kept out of Git. */
interface KeptFiles {
  readonly hooks: KeptOutOfGit;
  readonly commandsExcluded: number;
  readonly commandsSkipped: number;
  readonly excludeFile?: string;
}

/**
 * `rerail start --cursor-cloud`: prepares a Cursor cloud agent's VM so the agent's hooks reach a running daemon and its
 * `/rerail-*` commands are available in the checkout (docs/cursor-cloud-agents-prd.md, R1). Cursor's environment script
 * runs it from the checkout, in `install` and again in `start`, since a Build keeps the disk but no process. In order:
 * it starts Rerail in the checkout as `rerail start` does; writes Rerail's Cursor hooks into `<checkout>/.cursor/hooks.json`
 * and `/rerail-*` command files into `<checkout>/.cursor/commands/`; keeps every file Rerail manages out of Git, so the
 * agent's commits and pull requests never carry this machine's paths (leaving any non-Rerail command file untouched);
 * marks the machine as a cloud VM, which every Cursor hook reads; and waits for the daemon as a session's start does.
 * It opens no session: the agent starts its own, and Rerail records it from the agent's first event. Run again, it
 * changes nothing.
 *
 * Where Rerail does not end up on in the checkout (a repository not set up, whose set-up stops at a question), it
 * throws, having written nothing for Cursor, so the environment script fails instead of booting an agent nothing checks.
 */
export async function startForCursorCloud(options: CursorCloudStartOptions): Promise<void> {
  const { say } = options;
  // Cloud VMs run Linux; the hook command written here is the POSIX one.
  if ((options.platform ?? process.platform) === "win32") {
    throw new Error(`${CURSOR_CLOUD_FLAG} is for Cursor cloud agents, whose VMs run Linux, and does not run on Windows. On this computer, run rerail start.`);
  }
  const report = await options.start();
  // Rerail is not on: in a cloud VM, set-up has not run, and the set-up this start ran stopped at a question.
  if (report.status !== "started") {
    throw new Error(`Rerail is not on in ${report.repositoryName}: the repository is not set up, and set-up stopped before it started Rerail, `
      + `so ${CURSOR_CLOUD_FLAG} wrote nothing for Cursor. Set the repository up first, in the install step of .cursor/environment.json: `
      + `rerail setup --agents cursor --repo "$PWD" --allow-sessions --answer pick-myself --packs <pack@version,...>. `
      + `Then run rerail start ${CURSOR_CLOUD_FLAG} again.`);
  }
  const checkout = checkoutTop(options.workspace);
  const projectOptions = { root: options.root, checkout, ...(options.nodePath === undefined ? {} : { nodePath: options.nodePath }) };
  const hooks = await registerCursorProjectHooks(projectOptions);
  const commands = await registerCursorProjectCommands(projectOptions);
  const managedCommands = commands.filter(command => command.managed).map(command => command.relativePath);
  const removedCommands = commands.filter(command => command.removed === true).map(command => command.relativePath);
  const kept = await keepProjectFilesOutOfGit(checkout, managedCommands, removedCommands);
  await markCursorCloud(options.databasePath);
  const daemon = await (options.daemon ?? answeringDaemon)();
  say(`● Cursor cloud agents in ${report.repositoryName} reach Rerail now.`);
  say(`  Hooks: ${hooks.path}, for ${CURSOR_HOOK_EVENTS.length} Cursor events (${hooksAction(hooks)}).`);
  say(`  Commands: ${join(checkout, PROJECT_COMMANDS_DIR)} (${commandsSummary(commands)}).`);
  say(`  Kept out of Git: ${keptText(kept)}.`);
  say(`  Cloud marker: ${cursorCloudMarkerPath(options.databasePath)}.`);
  say(`  Daemon: running at ${daemon.url} (pid ${daemon.pid}). The agent starts its own session; Rerail records it from the agent's hooks.`);
}

/** The top folder of the checkout `workspace` is in: Cursor runs project hooks from there and reads its `.cursor/`. */
function checkoutTop(workspace: string): string {
  const top = gitText(workspace, ["rev-parse", "--show-toplevel"], { question: "locate-checkout" });
  if (top === undefined || top === "") throw new Error(`${workspace} is not inside a Git checkout, so there is no project for Cursor's hooks.`);
  return resolve(top);
}

/** Marks a tracked file skip-worktree in `checkout`'s index; returns true when tracked, false when untracked. */
function skipIfTracked(checkout: string, relativePath: string): boolean {
  if (runGit(checkout, ["ls-files", "--error-unmatch", "--", relativePath], { question: "list-changed-files" }).status !== 0) return false;
  const marked = runGit(checkout, ["update-index", "--skip-worktree", "--", relativePath], { question: "update-index" });
  if (marked.status !== 0) throw new Error(`Git could not skip ${relativePath} in ${checkout}: ${marked.stderr.trim() || marked.error?.message}`);
  return true;
}

/**
 * Keeps the project hooks file and Rerail's managed command files out of Git, so the agent never commits this machine's
 * paths. Each untracked file is listed once in the clone's `info/exclude` (never the whole `.cursor/commands/` folder,
 * so a repository's own commands stay tracked). Each tracked file is marked skip-worktree in this checkout's index, so
 * Rerail's changes show in no diff; marking it again changes nothing.
 */
async function keepProjectFilesOutOfGit(
  checkout: string,
  managedCommandFiles: readonly string[],
  removedCommandFiles: readonly string[],
): Promise<KeptFiles> {
  const hooksTracked = skipIfTracked(checkout, PROJECT_HOOKS_FILE);
  const untrackedCommands: string[] = [];
  let commandsSkipped = 0;
  for (const file of managedCommandFiles) {
    if (skipIfTracked(checkout, file)) commandsSkipped += 1;
    else untrackedCommands.push(file);
  }
  // A retired Rerail command the repository committed was unlinked above; skip-worktree hides that deletion from Git too.
  for (const file of removedCommandFiles) {
    if (skipIfTracked(checkout, file)) commandsSkipped += 1;
  }
  const untracked = [...(hooksTracked ? [] : [PROJECT_HOOKS_FILE]), ...untrackedCommands];
  if (untracked.length === 0) {
    return { hooks: { how: "skip-worktree" }, commandsExcluded: 0, commandsSkipped };
  }
  const listed = gitText(checkout, ["rev-parse", "--git-path", "info/exclude"], { question: "read-ignore-files" });
  if (listed === undefined || listed === "") throw new Error(`Git did not name the exclude file of ${checkout}.`);
  const excludeFile = resolve(checkout, listed);
  const text = existsSync(excludeFile) ? await readFile(excludeFile, "utf8") : "";
  const existing = new Set(text.split(/\r?\n/u).map(line => line.trim()));
  const missing = untracked.filter(file => !existing.has(file) && !existing.has(`/${file}`));
  if (missing.length > 0) {
    await mkdir(dirname(excludeFile), { recursive: true });
    const prefix = text === "" || text.endsWith("\n") ? "" : "\n";
    await appendFile(excludeFile, `${prefix}${missing.join("\n")}\n`);
  }
  const hooks: KeptOutOfGit = hooksTracked
    ? { how: "skip-worktree" }
    : { how: "excluded", excludeFile, added: missing.includes(PROJECT_HOOKS_FILE) };
  return { hooks, commandsExcluded: untrackedCommands.length, commandsSkipped, excludeFile };
}

/**
 * The daemon, started or found as the hook of a session's start finds it (`daemonEngineEndpoint`): this package's in
 * place of another package's, a busy or starting one waited for, and none started under `RERAIL_AUTOSTART=0`, which
 * then throws. It opens no session. Then where it serves, for the summary.
 */
async function answeringDaemon(): Promise<CloudDaemon> {
  await daemonEngineEndpoint(true);
  const lookup = await lookupDaemon(defaultRerailHome());
  if (!("state" in lookup)) throw new Error(`The Rerail daemon answered, then stopped. Run rerail start ${CURSOR_CLOUD_FLAG} again, or see ${join(defaultRerailHome(), DAEMON_LOG_FILE)}.`);
  return lookup.state;
}

function hooksAction(change: RegistrationChange): string {
  if (change.action === "created") return "written";
  return change.action === "updated" ? "Rerail's entries added" : "already in place";
}

function commandsSummary(commands: readonly CursorProjectCommandResult[]): string {
  const managed = commands.filter(command => command.managed);
  const wrote = managed.filter(command => command.change.action === "created" || command.change.action === "updated").length;
  const untouched = commands.filter(command => !command.managed && command.change.action === "unchanged").length;
  const status = wrote === 0 ? "already in place" : wrote === managed.length ? "written" : `${wrote} updated`;
  const base = `${managed.length} /rerail commands ${status}`;
  return untouched === 0 ? base : `${base}; ${untouched} existing non-Rerail file${untouched === 1 ? "" : "s"} left in place`;
}

function keptText(kept: KeptFiles): string {
  const hooks = kept.hooks.how === "skip-worktree"
    ? `the repository tracks ${PROJECT_HOOKS_FILE}, so this checkout skips it (git update-index --skip-worktree)`
    : `${PROJECT_HOOKS_FILE} is listed in ${kept.hooks.excludeFile}${kept.hooks.added ? "" : " already"}`;
  const parts = [hooks];
  if (kept.commandsExcluded > 0) {
    const where = kept.hooks.how === "excluded" ? "listed there too" : `listed in ${kept.excludeFile}`;
    parts.push(`${kept.commandsExcluded} command file${kept.commandsExcluded === 1 ? "" : "s"} in ${PROJECT_COMMANDS_DIR}/ ${where}`);
  }
  if (kept.commandsSkipped > 0) {
    parts.push(`${kept.commandsSkipped} tracked command file${kept.commandsSkipped === 1 ? "" : "s"} skipped (git update-index --skip-worktree)`);
  }
  return parts.join("; ");
}
