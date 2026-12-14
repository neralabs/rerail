/**
 * Puts the launcher directory (`~/.rerail/bin`) on the person's PATH, so `rerail` runs from a new terminal.
 *
 * POSIX: a marked block in the startup file the login shell (`$SHELL`, else the account's) reads. The block prepends the directory only
 * when PATH lacks it, so a file sourced twice (`.bash_profile` sourcing `.bashrc`) adds it once. Windows: the user
 * `Path` in `HKCU\Environment`, the directory first as on POSIX, keeping its registry value kind so `%VAR%` entries
 * stay unexpanded.
 *
 * Set-up records in the Rerail home that it handled PATH (`launcherPathMarker`). `rerail update` adds the entry only
 * where no set-up ever did, so a block the person took out by hand stays out; `rerail setup` run again adds it back.
 *
 * Once that record exists, nothing is written when the running PATH has the directory already: the person manages it.
 * Before it does, the running PATH says nothing about a new terminal: the shell an uninstall ran in keeps the
 * directory after the block is gone. `RERAIL_MODIFY_PATH=0` turns the whole step off (dotfile managers; the test
 * suite).
 */
import { existsSync } from "node:fs";
import { chmod, copyFile, readFile, realpath, rm, stat, writeFile } from "node:fs/promises";
import { userInfo } from "node:os";
import { delimiter, join, resolve } from "node:path";
import { spawnSync } from "../engine/child-process.js";
import { makeRerailHome } from "../engine/storage/private-files.js";
import { windowsPowerShell } from "../engine/system-programs.js";
import { shellWord } from "../engine/command-line.js";
import { writeTextFile } from "./harness-registration.js";

const BLOCK_START = "# >>> rerail >>>";
const BLOCK_END = "# <<< rerail <<<";
/**
 * The block as whole lines, start marker to the first end marker after it, with no other start marker between: a start
 * marker left on its own never reaches into a later block. CRLF files match too. A line starts at the start of the text
 * or after an LF (`(?<![^\n])`), never after a lone CR, which `^` with the `m` flag would also accept.
 */
const BLOCK = /(?<![^\n])# >>> rerail >>>\r?\n(?:(?!# >>> rerail >>>).*\r?\n)*?# <<< rerail <<<(?:\r?\n|$)/u;
/** The block with the blank line `addBlock` puts before it, when that line is still blank. */
const BLOCK_AND_GAP = /(?:(?<![^\n])\r?\n)?(?<![^\n])# >>> rerail >>>\r?\n(?:(?!# >>> rerail >>>).*\r?\n)*?# <<< rerail <<<(?:\r?\n|$)/u;
/** In the Rerail home: the record that a set-up handled PATH: written, found in place, or left to the person. */
export const LAUNCHER_PATH_FILE = "launcher-path.json";

/** Where `LAUNCHER_PATH_FILE` is in `rerailHome`. */
export function launcherPathMarker(rerailHome: string): string {
  return join(rerailHome, LAUNCHER_PATH_FILE);
}

/** Record `change` as PATH handled, unless it failed (the next run tries again) or the run was dry. */
export async function recordLauncherPath(rerailHome: string, change: LauncherPathChange, dryRun = false): Promise<void> {
  if (dryRun || change.status === "failed") return;
  makeRerailHome(rerailHome);
  await writeFile(launcherPathMarker(rerailHome), `${JSON.stringify({ handledAt: new Date().toISOString() })}\n`);
}

/** Where `Path` lives on Windows, as reports name it. */
export const WINDOWS_USER_PATH = String.raw`HKCU\Environment Path`;

export interface LauncherPathOptions {
  /** The launcher's directory, `<rerail home>/bin`. */
  binDir: string;
  /** The person's home directory, where shell startup files live. */
  home: string;
  env?: NodeJS.ProcessEnv;
  /**
   * The account's login shell, read when `SHELL` is unset (a coding agent's host need not pass it); the account
   * record's by default, null where that is unknown.
   */
  loginShell?: string | null;
  platform?: NodeJS.Platform;
  dryRun?: boolean;
  /**
   * A set-up recorded PATH as handled in this Rerail home (`launcherPathMarker`). Only then does a running PATH that
   * has the directory mean the person manages it.
   */
  handledBefore?: boolean;
  /**
   * The key under `HKCU` whose `Path` is the Windows user Path: `Environment`. Tests name a scratch key, so they never
   * change the person's.
   */
  windowsKey?: string;
}

export type LauncherPathChange =
  /** `RERAIL_MODIFY_PATH=0`, or PATH was handled before and the running PATH has the directory already. */
  | { status: "skipped" }
  /** Every startup file (or the Windows user Path) names the directory already. */
  | { status: "unchanged"; locations: string[] }
  /** Written now, or planned for a dry run. */
  | { status: "changed"; locations: string[] }
  | { status: "failed"; reason: string };

/** What setup prints for `action`'s change, or undefined when there is nothing to say. */
export function describeLauncherPath(change: LauncherPathChange, binDir: string, action: "add" | "remove", dryRun = false): string | undefined {
  if (change.status === "failed") {
    return action === "add"
      ? `Could not add ${binDir} to PATH (${change.reason}); add it yourself to run \`rerail\` directly.`
      : `Could not remove ${binDir} from PATH (${change.reason}); remove it yourself.`;
  }
  if (change.status !== "changed") return undefined;
  const where = change.locations.join(" and ");
  if (action === "remove") return `${dryRun ? "Would remove" : "Removed"} ${binDir} from PATH in ${where}.`;
  if (dryRun) return `Would add ${binDir} to PATH in ${where}.`;
  return `Added ${binDir} to PATH in ${where}; open a new terminal to run \`rerail\` directly.`;
}

function onRunningPath(binDir: string, env: NodeJS.ProcessEnv, platform: NodeJS.Platform): boolean {
  const windows = platform === "win32";
  const key = Object.keys(env).find(name => name.toUpperCase() === "PATH") ?? "PATH";
  const normal = (path: string) => {
    const resolved = resolve(path).replace(/[\\/]+$/u, "");
    return windows ? resolved.toLowerCase() : resolved;
  };
  const target = normal(binDir);
  return (env[key] ?? "").split(windows ? ";" : delimiter).some(entry => entry.trim() !== "" && normal(entry.trim()) === target);
}

/** Add the launcher directory to PATH where the person's shell will find it. Never throws: setup goes on either way. */
export async function addLauncherToPath(options: LauncherPathOptions): Promise<LauncherPathChange> {
  const env = options.env ?? process.env;
  const platform = options.platform ?? process.platform;
  if (leftToPerson(options, env, platform)) return { status: "skipped" };
  try {
    if (platform === "win32") return windowsUserPath(options, options.dryRun === true ? "check" : "add", env);
    return await addToStartupFiles(options, env);
  } catch (error) {
    return { status: "failed", reason: error instanceof Error ? error.message : String(error) };
  }
}

/** `RERAIL_MODIFY_PATH=0`, or a set-up recorded PATH and the running PATH has the directory already. */
function leftToPerson(options: LauncherPathOptions, env: NodeJS.ProcessEnv, platform: NodeJS.Platform): boolean {
  return env.RERAIL_MODIFY_PATH === "0" || (options.handledBefore === true && onRunningPath(options.binDir, env, platform));
}

/** Put the block in each startup file the login shell reads. Throws on a file it cannot read or write. */
async function addToStartupFiles(options: LauncherPathOptions, env: NodeJS.ProcessEnv): Promise<LauncherPathChange> {
  const files = startupFiles(options.home, env, options.loginShell === undefined ? accountLoginShell() : options.loginShell);
  const changed: string[] = [];
  for (const file of files) {
    if (await addBlockToFile(file.path, file.block(options.binDir), options.dryRun === true)) changed.push(file.path);
  }
  return changed.length === 0 ? { status: "unchanged", locations: files.map(file => file.path) } : { status: "changed", locations: changed };
}

/** Whether `path` needs `block`; writes it, backing up the file first, unless `dryRun`. */
async function addBlockToFile(path: string, block: string, dryRun: boolean): Promise<boolean> {
  const existing = await readText(path);
  const text = addBlock(existing?.text ?? "", block);
  if (text === (existing?.text ?? "")) return false;
  if (!dryRun) {
    if (existing !== undefined) await backUp(path);
    await writeTextFile(path, text, existing ?? { exists: false, mode: 0o644 }, false);
  }
  return true;
}

/** Take out what `addLauncherToPath` wrote, from every startup file it may have used. Never throws. */
export async function removeLauncherFromPath(options: LauncherPathOptions): Promise<LauncherPathChange> {
  const env = options.env ?? process.env;
  const platform = options.platform ?? process.platform;
  if (env.RERAIL_MODIFY_PATH === "0") return { status: "skipped" };
  try {
    if (platform === "win32") return windowsUserPath(options, options.dryRun === true ? "check-remove" : "remove", env);
    const changed: string[] = [];
    for (const path of allStartupFiles(options.home, env)) {
      const existing = await readText(path);
      if (existing === undefined || !BLOCK.test(existing.text)) continue;
      changed.push(path);
      if (options.dryRun === true) continue;
      // Only a line that is still blank goes with the block, so the lines around it stay as they are.
      const text = existing.text.replace(BLOCK_AND_GAP, "");
      const backup = await backupPath(path);
      // The fish file is Rerail's own; a shared startup file stays, however little is left in it.
      if (path.endsWith("rerail.fish") && text.trim() === "") await rm(path, { force: true });
      else await writeTextFile(path, text, existing, false);
      await rm(backup, { force: true });
    }
    return changed.length === 0 ? { status: "unchanged", locations: [] } : { status: "changed", locations: changed };
  } catch (error) {
    return { status: "failed", reason: error instanceof Error ? error.message : String(error) };
  }
}

/** `text` with exactly one Rerail block, set to `block`, after a blank line. */
function addBlock(text: string, block: string): string {
  // A function, so a `$` in the launcher's path is never read as a replacement pattern.
  if (BLOCK.test(text)) return text.replace(BLOCK, () => `${block}\n`);
  if (text === "") return `${block}\n`;
  return `${text}${text.endsWith("\n") ? "" : "\n"}\n${block}\n`;
}

/**
 * A startup file's one backup, `<file>.rerail.bak` beside the file a symlink leads to: the file as it was before
 * Rerail last changed it. Each change replaces it, so backups never pile up in the home folder, and taking the block
 * out deletes it, since the file is then as the person left it.
 */
async function backupPath(path: string): Promise<string> {
  return `${await realpath(path)}.rerail.bak`;
}

async function backUp(path: string): Promise<void> {
  const backup = await backupPath(path);
  await copyFile(path, backup);
  await chmod(backup, 0o600);
}

interface StartupFile {
  path: string;
  block(binDir: string): string;
}

function posixBlock(binDir: string): string {
  const quoted = shellWord("posix", binDir);
  return [
    BLOCK_START,
    "# The `rerail` launcher, added by `rerail setup`; `rerail install --remove` takes it out.",
    `case ":\${PATH}:" in`,
    `  *:${quoted}:*) ;;`,
    `  *) PATH=${quoted}":\${PATH}"; export PATH ;;`,
    "esac",
    BLOCK_END,
  ].join("\n");
}

function fishBlock(binDir: string): string {
  const quoted = `'${binDir.replaceAll("\\", "\\\\").replaceAll("'", "\\'")}'`;
  return [
    BLOCK_START,
    "# The `rerail` launcher, added by `rerail setup`; `rerail install --remove` takes it out.",
    `if not contains -- ${quoted} $PATH`,
    `    set -gx PATH ${quoted} $PATH`,
    "end",
    BLOCK_END,
  ].join("\n");
}

function zshrc(home: string, env: NodeJS.ProcessEnv): string {
  // An empty value is unset (as zsh and the XDG spec read it), never a path relative to the current folder.
  return join(env.ZDOTDIR || home, ".zshrc");
}

function fishConfig(home: string, env: NodeJS.ProcessEnv): string {
  return join(env.XDG_CONFIG_HOME || join(home, ".config"), "fish", "conf.d", "rerail.fish");
}

/** The login shell in the account record, or null where there is none to read (a container without a passwd entry). */
function accountLoginShell(): string | null {
  try {
    return userInfo().shell;
  } catch {
    return null;
  }
}

/**
 * The files the login shell (`$SHELL`, else `loginShell`) reads for a new terminal. Bash: `.bashrc` (interactive
 * shells) and the login file bash reads first of `.bash_profile`, `.bash_login`, `.profile`; creating `.bash_profile`
 * would hide an existing `.profile`. Zsh never reads `.profile`, so with no shell known at all the block goes there
 * for every other login shell.
 */
function startupFiles(home: string, env: NodeJS.ProcessEnv, loginShell: string | null): StartupFile[] {
  const shell = (env.SHELL || loginShell || "").split("/").pop() ?? "";
  if (shell === "zsh") return [{ path: zshrc(home, env), block: posixBlock }];
  if (shell === "fish") return [{ path: fishConfig(home, env), block: fishBlock }];
  if (shell === "bash") {
    const login = [".bash_profile", ".bash_login", ".profile"].map(name => join(home, name)).find(path => existsSync(path)) ?? join(home, ".profile");
    return [{ path: join(home, ".bashrc"), block: posixBlock }, { path: login, block: posixBlock }];
  }
  return [{ path: join(home, ".profile"), block: posixBlock }];
}

/** Every file `startupFiles` can name, whatever the shell is now. */
function allStartupFiles(home: string, env: NodeJS.ProcessEnv): string[] {
  return [
    zshrc(home, env),
    ...[".bashrc", ".bash_profile", ".bash_login", ".profile"].map(name => join(home, name)),
    fishConfig(home, env),
  ];
}

async function readText(path: string): Promise<{ text: string; exists: true; mode: number } | undefined> {
  try {
    const [text, info] = await Promise.all([readFile(path, "utf8"), stat(path)]);
    return { text, exists: true, mode: info.mode & 0o777 };
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code === "ENOENT") return undefined;
    throw error;
  }
}

/**
 * Reads and writes the raw (unexpanded) user `Path`, keeping its value kind. Setting a throwaway user variable through
 * `SetEnvironmentVariable` broadcasts WM_SETTINGCHANGE, so Explorer hands new terminals the new `Path`.
 */
const WINDOWS_SCRIPT = String.raw`
$ErrorActionPreference = 'Stop'
$entry = $env:RERAIL_PATH_ENTRY
$mode = $env:RERAIL_PATH_MODE
$key = [Microsoft.Win32.Registry]::CurrentUser.CreateSubKey($env:RERAIL_PATH_KEY)
$hasPath = $key.GetValueNames() -contains 'Path'
$raw = if ($hasPath) { [string]$key.GetValue('Path', '', [Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames) } else { '' }
$kind = if ($hasPath) { $key.GetValueKind('Path') } else { [Microsoft.Win32.RegistryValueKind]::ExpandString }
function Normal([string]$path) { [Environment]::ExpandEnvironmentVariables($path).Trim().TrimEnd('\').ToLowerInvariant() }
$parts = @($raw -split ';' | Where-Object { $_ -ne '' })
$target = Normal $entry
$kept = @($parts | Where-Object { (Normal $_) -ne $target })
$present = $kept.Count -ne $parts.Count
if ($mode -eq 'check') { if ($present) { 'unchanged' } else { 'changed' }; exit 0 }
if ($mode -eq 'check-remove') { if ($present) { 'changed' } else { 'unchanged' }; exit 0 }
if ($mode -eq 'add') {
  if ($present) { 'unchanged'; exit 0 }
  $next = @(@($entry) + $parts) -join ';'
} else {
  if (-not $present) { 'unchanged'; exit 0 }
  $next = $kept -join ';'
}
$key.SetValue('Path', $next, $kind)
[Environment]::SetEnvironmentVariable('RERAIL_PATH_REFRESH', '1', 'User')
[Environment]::SetEnvironmentVariable('RERAIL_PATH_REFRESH', $null, 'User')
'changed'
`;

/**
 * A new entry goes first, as POSIX set-up prepends: PowerShell runs the first `rerail` on Path, and npm's global
 * `rerail.ps1` in `%APPDATA%\npm`, which the default execution policy refuses to load, must not come before Rerail's
 * `rerail.cmd`. An entry already there stays where the person has it.
 */
function windowsUserPath(options: LauncherPathOptions, mode: "check" | "add" | "check-remove" | "remove", env: NodeJS.ProcessEnv): LauncherPathChange {
  // By absolute path, from the home folder: Windows looks in the current folder (the repository) before PATH.
  const result = spawnSync(
    windowsPowerShell(env),
    ["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-EncodedCommand", Buffer.from(WINDOWS_SCRIPT, "utf16le").toString("base64")],
    {
      cwd: options.home,
      env: { ...env, RERAIL_PATH_ENTRY: options.binDir, RERAIL_PATH_MODE: mode, RERAIL_PATH_KEY: options.windowsKey ?? "Environment" },
      encoding: "utf8",
      timeout: 30_000,
    },
  );
  const answer = (result.stdout ?? "").trim().split(/\r?\n/u).pop();
  if (result.status !== 0 || (answer !== "changed" && answer !== "unchanged")) {
    const detail = (result.error?.message ?? result.stderr ?? "").trim();
    return { status: "failed", reason: `powershell.exe ${detail === "" ? `exited ${result.status ?? "early"}` : detail}` };
  }
  return { status: answer, locations: [WINDOWS_USER_PATH] };
}
