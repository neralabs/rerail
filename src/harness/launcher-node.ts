import { accessSync, constants, existsSync, readFileSync, realpathSync } from "node:fs";
import { join } from "node:path";
import { powershellLiteral, shellWord } from "../engine/command-line.js";
import { ENTRY_POINTS, REQUIRED_NODE_MAJOR } from "../engine/package-root.js";
import { CURRENT_LINK, defaultRerailHome, LAUNCHER_DIR } from "../engine/storage/rerail-home.js";

/** The line of `<home>/bin/rerail` naming the node set-up recorded (`shLauncher`): `NODE='<path>'`, each `'` as `'\''`. */
const SH_NODE = /^NODE='(.*)'$/mu;
/**
 * The line of `<home>/bin/rerail.cmd` naming it (`launcherShim`): `set "RERAIL_NODE=<path>"`, each `%` as `%%`, a
 * non-ASCII path inside the Rerail home spelled from the launcher's own folder, and nothing for one it cannot spell.
 */
const BATCH_NODE = /^set "RERAIL_NODE=(.*)"\r?$/mu;
const FROM_LAUNCHER_FOLDER = "%~dp0..\\";
const PUT_NEWER_NODE_FIRST = `Put Node ${REQUIRED_NODE_MAJOR} or newer first on PATH, then`;

/**
 * The node the `rerail` launcher in `home` starts whatever PATH holds: the one set-up recorded in it, while the
 * launcher's own test finds that file (`[ -x ]` in `bin/rerail`; `if exist` in `bin/rerail.cmd`, which cmd and
 * PowerShell run on Windows). Undefined where the launcher runs `node` from PATH instead, since that file is gone or it
 * records none it could spell, and where there is no launcher to read.
 */
export function launcherRecordedNode(home: string): string | undefined {
  const recorded = process.platform === "win32" ? batchRecordedNode(home) : shRecordedNode(home);
  return recorded !== undefined && launcherFinds(recorded) ? recorded : undefined;
}

/**
 * What a hook on a Node older than Rerail runs on tells the person to do. The `rerail` launcher runs the node set-up
 * recorded while that file is there, whatever PATH holds, and `node` from PATH once it is gone. Gone, `rerail install
 * --refresh` runs on the Node the person puts first on PATH and records it. Still there, the line is
 * {@link recordedNodeStep}'s.
 */
export function olderNodeStep(home: string = defaultRerailHome()): string {
  const recorded = launcherRecordedNode(home);
  return recorded === undefined ? `${PUT_NEWER_NODE_FIRST} run rerail install --refresh.` : stepPastLauncher(home, recorded);
}

/**
 * The step past a Node older than Rerail runs on, running as `execPath`, where it is the node the launcher in `home`
 * records ({@link stepPastLauncher}); undefined where that launcher runs another node, `node` from PATH, or nothing, and
 * the same command run again with a newer Node first on PATH gets past it. Undefined too once the install the launcher
 * runs is gone (its version folders deleted): the step's own command runs from there and would fail, and this Node then
 * runs Rerail from another package, as npx does, which the same command run again takes from PATH. Both paths are
 * compared once resolved, since set-up records Homebrew's link (`pinnedNodePath`) where the running node names its keg,
 * and Windows may spell either with a short name or in another case.
 */
export function recordedNodeStep(home: string, execPath: string): string | undefined {
  const recorded = launcherRecordedNode(home);
  if (recorded === undefined || !existsSync(launcherCli(home))) return undefined;
  const running = resolvedPath(execPath);
  return running !== undefined && running === resolvedPath(recorded) ? stepPastLauncher(home, recorded) : undefined;
}

/**
 * The step past the launcher in `home` while the node it records (`recorded`) is older than Rerail runs on, as an older
 * Node replacing it at the same path leaves it (a package downgraded, Homebrew's link moved to an older formula): the
 * launcher would start that Node again, so the step is the launcher's own command with `node` from PATH in its place,
 * which records the Node first on PATH. The hooks' line, the command line and the daemon all say it.
 */
function stepPastLauncher(home: string, recorded: string): string {
  const step = refreshStep(launcherCli(home));
  return `${PUT_NEWER_NODE_FIRST} ${step}: the rerail command runs ${recorded} while that file is there, whatever PATH holds.`;
}

/** The CLI the `rerail` launcher in `home` runs (`launcherShim`): the install `<home>/current` points at. */
function launcherCli(home: string): string {
  return join(home, CURRENT_LINK, ENTRY_POINTS.cli);
}

/**
 * What cmd.exe or PowerShell reads as more than text inside double quotes, in a path: cmd's `%` and `!` (its variables;
 * `!` once delayed expansion is on), PowerShell's `$` and backtick, and the typographic double quotes PowerShell ends a
 * string at. A Windows path holds no `"`.
 */
const NOT_TEXT_IN_DOUBLE_QUOTES = /[%!$`“”„]/u;

/**
 * `run node <cli> install --refresh`, the path quoted for the shell a person types it in: a POSIX shell's quoting on
 * macOS and Linux; on Windows double quotes, which cmd.exe and PowerShell both take, or for a path that double quotes
 * cannot carry in both ({@link NOT_TEXT_IN_DOUBLE_QUOTES}), PowerShell's literal, and the step then names PowerShell.
 */
function refreshStep(cli: string): string {
  const command = (path: string): string => `node ${path} install --refresh`;
  if (process.platform !== "win32") return `run ${command(shellWord("posix", cli))}`;
  return NOT_TEXT_IN_DOUBLE_QUOTES.test(cli) ? `in PowerShell run ${command(powershellLiteral(cli))}` : `run ${command(`"${cli}"`)}`;
}

/**
 * `path` with every link resolved, and on Windows every short name and each name's case as the file system keeps it;
 * undefined where it cannot be read.
 */
function resolvedPath(path: string): string | undefined {
  try {
    return realpathSync.native(path);
  } catch {
    return undefined;
  }
}

function launcherText(home: string, name: string): string {
  try {
    return readFileSync(join(home, LAUNCHER_DIR, name), "utf8");
  } catch {
    return "";
  }
}

function shRecordedNode(home: string): string | undefined {
  return SH_NODE.exec(launcherText(home, "rerail"))?.[1]?.replaceAll(String.raw`'\''`, "'");
}

function batchRecordedNode(home: string): string | undefined {
  const spelled = BATCH_NODE.exec(launcherText(home, "rerail.cmd"))?.[1];
  if (spelled === undefined || spelled === "") return undefined;
  const unescaped = (text: string): string => text.replaceAll("%%", "%");
  return spelled.startsWith(FROM_LAUNCHER_FOLDER) ? join(home, unescaped(spelled.slice(FROM_LAUNCHER_FOLDER.length))) : unescaped(spelled);
}

function launcherFinds(path: string): boolean {
  if (process.platform === "win32") return existsSync(path);
  try {
    accessSync(path, constants.X_OK);
    return true;
  } catch {
    return false;
  }
}
