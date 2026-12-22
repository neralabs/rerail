import { randomUUID } from "node:crypto";
import { constants, existsSync } from "node:fs";
import {
  chmod,
  copyFile,
  lstat,
  mkdir,
  readdir,
  readFile,
  readlink,
  realpath,
  rmdir,
  stat,
  symlink,
  unlink,
} from "node:fs/promises";
import { homedir } from "node:os";
import { basename, dirname, isAbsolute, join, posix, relative, resolve, sep, win32 } from "node:path";
import {
  isClaudeStatusLine,
  readClaudeStatusRegistration,
  readClaudeStatusSettingsPaths,
  writeClaudeStatusRegistration,
  type ClaudeStatusRegistration,
  type ClaudeStatusLine,
} from "./claude-status-store.js";
import { readAddedSettingsEntries, writeAddedSettingsEntries, type AddedSettingsEntries } from "./settings-entries-store.js";
import { commandFileText, MANAGED_SKILL_MARKER, type CommandFileContext } from "../harness/rerail-command-files.js";
import { RERAIL_COMMANDS, type RerailCommandName } from "../harness/rerail-commands.js";
import { andList } from "../harness/setup-screens.js";
import { commandLine, POWERSHELL_SAFE, powershellLiteral, shellWord } from "../engine/command-line.js";
import { stableJsonText } from "../engine/stable-json.js";
import { ENTRY_POINTS, RERAIL_PACKAGE_NAME } from "../engine/package-root.js";
import { CURRENT_LINK, DAEMON_ACCESS_TOKEN_FILE, defaultRerailHome, STATUS_LINES_FOLDER, VERSIONS_DIR } from "../engine/storage/rerail-home.js";
import { mainContentStoreDirectory } from "../engine/native/rerail-build.js";
import { GitUnavailableError, runGit, type GitQuestion, type GitResult } from "../engine/git.js";
import { locateAnswer } from "../engine/catalog/checkouts/git-locate.js";
import { spawn } from "../engine/child-process.js";
import { replaceFile } from "../engine/file-replace.js";
import { pinnedNodePath } from "../engine/node/node-path.js";
import { windowsSystemProgram } from "../engine/system-programs.js";
import { ACTIVE_PROFILE_FILE, PROFILES_DIR } from "../activation/customer-profile.js";
import { DEVICE_SECRETS_DIR } from "../activation/device-keystore.js";
import { RERAIL_HOSTS, type RerailHost } from "../engine/adapter-contract.js";
import { z } from "zod";

export type Harness = RerailHost;

export const HARNESSES: readonly Harness[] = RERAIL_HOSTS;

export interface RegistrationOptions {
  /** Installed package root containing package.json, dist/ and hooks/. */
  root: string;
  home?: string;
  nodePath?: string;
  harnesses?: readonly Harness[];
  /** Native project settings context; omitted for global-only programmatic registration. */
  workspaceDir?: string | undefined;
  dryRun?: boolean;
  /** Test seam for platform-specific command quoting and directory links. */
  platform?: NodeJS.Platform;
  /**
   * Keep a Claude Code hook entry on Windows that already runs the same launcher, recorded Node and hook, in either form
   * a registration writes or wrote: cmd.exe, or `node` from PATH (`hookExecEntry`). Versions 0.2.1 and earlier wrote
   * `node` where the PATH of the process that planned it found the recorded node, so a check of whether Rerail is
   * connected would otherwise read such a registration as out of date. That check is a dry run and starts no cmd.exe
   * (`hookExecEntry`). Set-up and `rerail update` leave it off and write the entry this version writes.
   */
  keepHookCommand?: boolean;
  /**
   * Test seam: whether cmd.exe at a path runs a command. Registration asks it of cmd.exe's System32 path before it writes
   * a Windows hook entry that starts cmd.exe (`hookExecEntry`); a check of whether Rerail is connected
   * (`keepHookCommand`) never asks it. By default it starts that cmd.exe once (`cmdRunsCommands`).
   */
  cmdRuns?: ((path: string) => boolean | Promise<boolean>) | undefined;
  /**
   * Removal only: whether `root` is the managed install, whose removal takes Pi's gallery entry (`npm:@neralabs/rerail`)
   * out too. `rerail install --remove` sets it when it removes the install itself, which before any set-up is the running
   * package rather than `<Rerail home>/current`. Defaults to whether `root` is `<Rerail home>/current`.
   */
  managed?: boolean;
}

export interface RegistrationChange {
  harness: Harness;
  path: string;
  action: "created" | "updated" | "unchanged" | "skipped";
  detail: string;
}

export interface RegistrationReport {
  changes: RegistrationChange[];
  notes: string[];
}

type JsonObject = Record<string, unknown>;
type Mode = "register" | "unregister";

interface Context {
  mode: Mode;
  root: string;
  /** Removal takes Pi's gallery entry out too: `root` is the managed install (`RegistrationOptions.managed`). */
  managed: boolean;
  packageRoots: Map<string, Promise<boolean>>;
  home: string;
  nodePath: string;
  dryRun: boolean;
  platform: NodeJS.Platform;
  /** `RegistrationOptions.keepHookCommand`. */
  keepHookCommand: boolean;
  /** `RegistrationOptions.cmdRuns`. */
  cmdRuns: (path: string) => boolean | Promise<boolean>;
  /** cmd.exe ran no command, so Claude Code's hooks start with `node` (`hookExecEntry`): the notes say so. */
  nodeHookFallback: boolean;
}

interface TextFile {
  exists: boolean;
  text: string;
  mode: number;
}

interface JsonFile {
  exists: boolean;
  value: JsonObject;
  mode: number;
}

/** One harness mutation: what would change, plus the write that performs it (undefined when nothing to do or dry run). */
interface Plan {
  change: RegistrationChange;
  apply?: (() => Promise<void>) | undefined;
}

const CONFIG_DIRS: Record<Harness, string> = {
  omp: join(".omp", "agent"),
  pi: join(".pi", "agent"),
  "claude-code": ".claude",
  codex: ".codex",
  cursor: ".cursor",
};

export const CLAUDE_HOOK_EVENTS: readonly string[] = [
  "SessionStart",
  "SessionEnd",
  "UserPromptSubmit",
  "MessageDisplay",
  "PreToolUse",
  "PostToolUse",
  "PostToolUseFailure",
  "Stop",
  "StopFailure",
  "SubagentStart",
  "SubagentStop",
];
const CLAUDE_TOOL_EVENTS: readonly string[] = ["PreToolUse", "PostToolUse", "PostToolUseFailure"];

export const CODEX_HOOK_EVENTS: readonly string[] = [
  "SessionStart",
  "UserPromptSubmit",
  "PreToolUse",
  "PostToolUse",
  "Stop",
];
const CODEX_TOOL_EVENTS: readonly string[] = ["PostToolUse"];

/** Mirrors the events wired in hooks/cursor.json. */
export const CURSOR_HOOK_EVENTS: readonly string[] = [
  "sessionStart",
  "sessionEnd",
  "beforeSubmitPrompt",
  "afterAgentResponse",
  "preToolUse",
  "postToolUse",
  "postToolUseFailure",
  "stop",
];



function isObject(value: unknown): value is JsonObject {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function isMissing(error: unknown): boolean {
  return error instanceof Error && "code" in error && error.code === "ENOENT";
}

/**
 * A coding agent's config file that is not plain JSON (a comment, a trailing comma). Registration never rewrites such
 * a file: what it would write back is JSON, so whatever made it unreadable would be lost.
 */
export class UnreadableConfigError extends Error {
  constructor(readonly path: string, readonly reason: string) {
    super(`Cannot parse JSON in ${path}: ${reason}`);
  }
}

/** Removes `directory` if it is empty: a folder registration made for files it has since taken out again. */
async function removeIfEmpty(directory: string): Promise<void> {
  try {
    await rmdir(directory);
  } catch (error) {
    if (error instanceof Error && "code" in error && ["ENOENT", "ENOTEMPTY", "EEXIST"].includes(String(error.code))) return;
    throw error;
  }
}

/** The path cannot exist: it, or a directory on the way to it, is missing or is not a directory. */
export function isAbsent(error: unknown): boolean {
  return isMissing(error) || (error instanceof Error && "code" in error && error.code === "ENOTDIR");
}

function assertInside(path: string, container: string, label: string): void {
  const rel = relative(container, path);
  if (rel === "" || rel === ".." || rel.startsWith(`..${sep}`) || isAbsolute(rel)) {
    throw new Error(`Refusing to write ${path}: outside ${label} ${container}`);
  }
}

/**
 * How a word of a generated hook command is quoted, part of the stored format registration recognises by its exact
 * text. `posix` leaves a plain word bare and puts any other in double quotes, with `"`, `\`, `$` and backticks escaped.
 * `cmd` always uses double quotes, which cmd.exe reads for a Windows path; `%` stays single, since only a batch file
 * turns `%%` back into `%`, and none of the shells these words reach is one. No line for Git Bash takes `cmd` quoting:
 * Git Bash expands a `$` or backtick inside double quotes.
 */
type HookQuoting = "posix" | "cmd";

/** The quoting of the hook commands written for `platform`: `cmd` on Windows. */
const hookQuoting = (platform: NodeJS.Platform): HookQuoting => (platform === "win32" ? "cmd" : "posix");

/** `value` as one word of a generated hook command ({@link HookQuoting}). */
function hookWord(value: string, quoting: HookQuoting): string {
  if (quoting === "cmd") return `"${value}"`;
  return /^[\w./:@+=-]+$/.test(value) ? value : `"${value.replace(/(["\\$`])/g, "\\$1")}"`;
}

/**
 * The path rules of `platform`, whatever the host runs: Windows' on win32, POSIX's elsewhere. Hook commands are built
 * and read with them, so a test on one host covers the commands written for another.
 */
function pathsOf(platform: NodeJS.Platform): typeof win32 {
  return platform === "win32" ? win32 : posix;
}

/** `<root>/<executable>` by the path rules of the platform the hook is for. */
function hookScript(context: HookCommandContext, executable: string): string {
  return pathsOf(context.platform).join(context.root, executable);
}

/** `<recorded node> <root>/<executable>`, both quoted for the platform's hooks; `executable` is an `ENTRY_POINTS` path. */
function directCommand(context: HookCommandContext, executable: string): string {
  const quoting = hookQuoting(context.platform);
  return `${hookWord(context.nodePath, quoting)} ${hookWord(hookScript(context, executable), quoting)}`;
}

/**
 * The package root of a registered `script` when it is that package's `executable`, by `platform`'s path rules;
 * undefined for any other script.
 */
function registeredRoot(script: string, executable: string, platform: NodeJS.Platform): string | undefined {
  const paths = pathsOf(platform);
  const tail = `${paths.sep}${paths.normalize(executable)}`;
  return script.endsWith(tail) ? script.slice(0, -tail.length) : undefined;
}

/** Whether `a` and `b` name the same path by `platform`'s rules, such as `C:/x` and `C:\x` on Windows. */
function samePath(a: string, b: string, platform: NodeJS.Platform): boolean {
  const paths = pathsOf(platform);
  return paths.normalize(a) === paths.normalize(b);
}

async function isRerailPackageRoot(context: Context, root: string): Promise<boolean> {
  if ([context.root, join(context.home, ".rerail", CURRENT_LINK)].some(own => samePath(root, own, context.platform))) return true;
  let verified = context.packageRoots.get(root);
  if (verified === undefined) {
    verified = readFile(join(root, "package.json"), "utf8").then(text => {
      const value: unknown = JSON.parse(text);
      return isObject(value) && value.name === "@neralabs/rerail";
    }).catch(() => false);
    context.packageRoots.set(root, verified);
  }
  return verified;
}

/** False only when the path cannot exist; any other failure to look counts as present. */
async function pathExists(path: string): Promise<boolean> {
  try {
    await lstat(path);
    return true;
  } catch (error) {
    return !isAbsent(error);
  }
}

/**
 * Whether registration replaces a generated entry that runs `script` (`<root>/<executable>`, an `ENTRY_POINTS` path): the
 * root is an install of this package, or the install is gone, with neither the script nor a package.json beside it on
 * disk, as after its home was deleted. A gone install's entry can never run again; a root that holds another package's
 * package.json is that package's, whether or not its script is there. A script of any other shape is never replaced.
 */
async function isReplaceableScript(context: Context, script: string, executable: string): Promise<boolean> {
  const root = registeredRoot(script, executable, context.platform);
  if (root === undefined) return false;
  if (await isRerailPackageRoot(context, root)) return true;
  return !(await pathExists(script)) && !(await pathExists(pathsOf(context.platform).join(root, "package.json")));
}

/** Whether `path` resolves to something on disk, following symlinks: a dangling link does not. */
async function resolves(path: string): Promise<boolean> {
  try {
    await stat(path);
    return true;
  } catch (error) {
    return !isAbsent(error);
  }
}

/**
 * Whether an extension link or Pi package names an install of this package that is gone. Nothing is left on disk to
 * identify it, so only the path does: a root of the shape setup registers (a Rerail home's `current`, under `~/.rerail`
 * or any `$RERAIL_HOME`, or an npm install at `node_modules/@neralabs/rerail`) that no longer resolves, as after its
 * home was deleted or its `current` link outlived its versions. A root that still resolves stays whatever it holds,
 * since Pi also loads a folder of only extensions/ or a single file; so does a gone root of any other shape, such as a
 * tool on an unmounted volume or a gone checkout.
 */
async function isGoneInstallRoot(root: string): Promise<boolean> {
  const segments = root.split(/[\\/]/u);
  if (segments.at(-1) !== "current" && segments.slice(-3).join("/") !== "node_modules/@neralabs/rerail") return false;
  return !(await resolves(root));
}

function unquoteShellWord(word: string, windows = false): string {
  const value = word.replace(/^"|"$/gu, "");
  return windows ? value : value.replace(/\\(["\\$`])/gu, "$1");
}

/** The words of `text` as `hookWord` writes them, still quoted: double-quoted or bare, and always quoted on Windows. */
function shellWords(text: string, windows: boolean): string[] {
  return text.match(windows ? /"[^"]+"/gu : /"(?:\\["\\$`]|[^"\\$`])*"|[\w./:@+=-]+/gu) ?? [];
}

interface HookTarget {
  nodePath: string;
  script: string;
}

/** What the generated hook commands are written from: the recorded node, the package root, and the platform. */
type HookCommandContext = Pick<Context, "platform" | "nodePath" | "root">;

/** The Windows `cmd` fallback releases before this one wrote: a bare `node`, which cmd looks for in the current folder first. */
function legacyWindowsCmdHookCommand(node: string, hook: string): string {
  return `cmd /d /c "if exist ${node} (${node} ${hook}) else (node ${hook})"`;
}

/**
 * A pattern for every command `template` writes, capturing its two double-quoted words as `node` and `hook`. It is
 * built from the template itself, so what registration recognises is what it writes.
 */
function cmdFallbackPattern(template: (node: string, hook: string) => string): RegExp {
  const seen = new Set<string>();
  const source = template("\u0000node\u0000", "\u0000hook\u0000")
    .replace(/[.*+?^${}()|[\]\\]/gu, "\\$&")
    .replace(/\u0000(node|hook)\u0000/gu, (_slot, name: string) => {
      if (seen.has(name)) return `\\k<${name}>`;
      seen.add(name);
      return `(?<${name}>"[^"]+")`;
    });
  return new RegExp(`^${source}$`, "u");
}

/** The Windows `cmd` fallbacks Rerail has written: this release's, then the earlier bare `node` form. */
const WINDOWS_FALLBACKS: readonly RegExp[] = [cmdFallbackPattern(windowsCmdHookCommand), cmdFallbackPattern(legacyWindowsCmdHookCommand)];

/** `command` as the two words `"<node>" "<hook>"` a Windows `cmd` fallback runs, or undefined when it is none. */
function windowsFallbackWords(command: string): string | undefined {
  const words = WINDOWS_FALLBACKS.map(pattern => pattern.exec(command)?.groups).find(groups => groups !== undefined);
  return words === undefined ? undefined : `${words.node} ${words.hook}`;
}

/** The POSIX `sh` fallback `hookCommand` writes before the two words. */
const SH_FALLBACK_PREFIX = `sh -c 'if [ -x "$0" ]; then exec "$0" "$1"; fi; exec node "$1"' `;

/** A PowerShell single-quoted literal, as `powershellLiteral` writes it. */
const POWERSHELL_LITERAL = String.raw`('(?:[^'\u2018-\u201B]|['\u2018-\u201B]{2})*')`;

/** Codex's and Cursor's PowerShell fallbacks (`powershellHookCommand`, `cursorPowershellHookCommand`): node (1), hook (2). */
const POWERSHELL_FALLBACKS = [
  String.raw`^\$LASTEXITCODE = 1; if \(Test-Path -LiteralPath ${POWERSHELL_LITERAL}\) \{ & \1 ${POWERSHELL_LITERAL} \} else \{ node \2 \}; exit \$LASTEXITCODE$`,
  String.raw`^Invoke-Command -ScriptBlock \{ if \(Test-Path -LiteralPath ${POWERSHELL_LITERAL}\) \{ \$input \| & \1 ${POWERSHELL_LITERAL} \} else \{ \$input \| node \2 \} \}$`,
].map(source => new RegExp(source, "u"));

/** `command` as the two words a PowerShell fallback runs, quoted as `hookWord` writes them for cmd, or undefined when it is none. */
function powershellFallbackWords(command: string): string | undefined {
  const fallback = POWERSHELL_FALLBACKS.map(pattern => pattern.exec(command)).find(match => match !== null);
  return fallback?.slice(1, 3)
    .map(word => hookWord(word.slice(1, -1).replace(/(['\u2018-\u201B])\1/gu, "$1"), "cmd"))
    .join(" ");
}

/**
 * The two words a generated shell-form `command` runs, without the fallback around them: the POSIX `sh` fallback, the
 * Windows `cmd` fallback or, on Windows, Codex's or Cursor's PowerShell fallback. `command` itself when it has none.
 */
function directHookWords(command: string, windows: boolean): string {
  if (command.startsWith(SH_FALLBACK_PREFIX)) return command.slice(SH_FALLBACK_PREFIX.length);
  return (windows ? powershellFallbackWords(command) : undefined) ?? windowsFallbackWords(command) ?? command;
}

/**
 * Every command an entry for `recorded` may hold as Rerail's: the forms this release writes and, on Windows, the forms
 * earlier releases wrote, which doubled each `%` in a path and fell back to a bare `node`. Registering replaces those.
 */
function generatedHookCommands(recorded: HookCommandContext, executable: string): string[] {
  const commands = [
    hookCommand(recorded, executable), directCommand(recorded, executable),
    powershellHookCommand(recorded, executable), cursorPowershellHookCommand(recorded, executable),
  ];
  if (recorded.platform !== "win32") return commands;
  for (const word of [(value: string) => `"${value}"`, (value: string) => `"${value.replaceAll("%", "%%")}"`]) {
    const node = word(recorded.nodePath);
    const hook = word(hookScript(recorded, executable));
    commands.push(legacyWindowsCmdHookCommand(node, hook), `${node} ${hook}`);
  }
  return commands;
}

/**
 * Node and hook script of a generated shell-form entry: direct, the POSIX `sh` fallback, the Windows `cmd` fallback, or
 * Codex's or Cursor's PowerShell fallback.
 */
function shellHookTarget(context: Pick<Context, "platform">, command: string, executable: string): HookTarget | undefined {
  const windows = context.platform === "win32";
  const direct = directHookWords(command, windows);
  const words = shellWords(direct, windows);
  if (words.length !== 2 || words.join(" ") !== direct) return undefined;
  const written = { nodePath: unquoteShellWord(words[0]!, windows), script: unquoteShellWord(words[1]!, windows) };
  // Earlier Windows releases doubled each `%` in a path; the path they meant has it once.
  const targets = windows && direct.includes("%%")
    ? [{ nodePath: written.nodePath.replaceAll("%%", "%"), script: written.script.replaceAll("%%", "%") }, written]
    : [written];
  return targets.find(target => {
    const root = registeredRoot(target.script, executable, context.platform);
    return root !== undefined
      && generatedHookCommands({ platform: context.platform, root, nodePath: target.nodePath }, executable).includes(command);
  });
}

/** The node and hook script of `command` when it is a hook command Rerail generated, or undefined. */
export function generatedHookTarget(command: string, executable: string, platform: NodeJS.Platform): HookTarget | undefined {
  return shellHookTarget({ platform }, command, executable);
}

/** A node binary as setup records it: `node` or `node.exe`, bare or at any path. */
function isNodeExecutable(path: string): boolean {
  return /^node(?:\.exe)?$/iu.test(path.split(/[\\/]/u).at(-1)!);
}

/** The arguments of a generated `node` exec-form entry: the hook launcher, the recorded node and the hook. */
const execHookArgs = z.tuple([z.string(), z.string(), z.string()]);

/** The words of a generated cmd.exe exec-form entry (`cmdHookArgs`), which end with the launcher's arguments and `)`. */
const cmdHookWords = z.array(z.string()).min(4);

/**
 * Node and hook script of a generated exec-form entry: `node <root>/<hook launcher> <recorded node> <root>/<hook>`, or
 * the same launcher run through cmd.exe (`cmdHookArgs`).
 */
function execHookTarget(context: Pick<Context, "platform">, command: string, args: unknown, executable: string): HookTarget | undefined {
  const launched = launcherArgs(command, args);
  if (launched === undefined) return undefined;
  const [launcher, nodePath, script] = launched;
  const root = registeredRoot(script, executable, context.platform);
  return root !== undefined && launcher === pathsOf(context.platform).join(root, ENTRY_POINTS.hookLauncher) ? { nodePath, script } : undefined;
}

/** The hook launcher and its two arguments, the recorded node and the hook, as an exec-form entry runs them. */
type LauncherArgs = readonly [launcher: string, nodePath: string, script: string];

/** The launcher's arguments of an entry in either form `hookExecEntry` writes; undefined for any other entry. */
function launcherArgs(command: string, args: unknown): LauncherArgs | undefined {
  if (command === "node") return execHookArgs.safeParse(args).data;
  const words = cmdHookWords.safeParse(args).data;
  return words !== undefined && isWindowsCmd(command) ? cmdLauncherArgs(words) : undefined;
}

/**
 * The launcher's arguments of a cmd.exe entry's words: the last command's, before the `)` that closes the line, when
 * the words are one of the lines registration reads as its own (`CMD_HOOK_FORMS`).
 */
function cmdLauncherArgs(words: readonly string[]): LauncherArgs | undefined {
  const launched = words.slice(-4, -1) as [string, string, string];
  const text = JSON.stringify(words);
  return CMD_HOOK_FORMS.some(form => JSON.stringify(form(launched)) === text) ? launched : undefined;
}

/**
 * cmd.exe in a folder named System32, in any letter case: the path `windowsSystemProgram` gives it from any SystemRoot.
 * Registration reads such an entry as its own even where that path is not full, which it never writes
 * (`isFullWindowsPath`), so that a refresh or removal takes out an entry written under such a SystemRoot. It never asks
 * whether a file is at that path, so an entry whose cmd.exe has gone since set-up wrote it is still Rerail's to replace
 * and remove.
 */
function isWindowsCmd(command: string): boolean {
  const name = (path: string) => win32.basename(path).toLowerCase();
  return name(command) === "cmd.exe" && name(win32.dirname(command)) === "system32";
}

/**
 * Node and hook script of `entry` when Rerail generated it: the exec-form hook launcher or a direct or fallback shell
 * launcher, running a node binary on an absolute script. Never an arbitrary compound shell command.
 */
function generatedEntryTarget(context: Context, { command, args }: JsonObject, executable: string): HookTarget | undefined {
  if (typeof command !== "string") return undefined;
  const target = args === undefined ? shellHookTarget(context, command, executable) : execHookTarget(context, command, args, executable);
  return target !== undefined && isNodeExecutable(target.nodePath) && pathsOf(context.platform).isAbsolute(target.script) ? target : undefined;
}

/** Whether `entry` is a generated entry (`generatedEntryTarget`) that registration replaces or removal takes out. */
async function isRerailHookEntry(context: Context, entry: JsonObject, executable: string): Promise<boolean> {
  const target = generatedEntryTarget(context, entry, executable);
  if (target === undefined) return false;
  const root = registeredRoot(target.script, executable, context.platform);
  if (root === undefined) return false;
  return context.mode === "unregister" ? samePath(root, context.root, context.platform) : isReplaceableScript(context, target.script, executable);
}

/**
 * Runs the node recorded at registration, falling back to node from PATH once that binary is gone —
 * an nvm upgrade removes it and would otherwise break every hook silently. Recorded first (the order
 * the launcher shim uses) keeps the version deterministic when a project `.nvmrc` puts an older node
 * on PATH. The POSIX form execs only inside the test, so a non-zero hook exit never re-runs the hook
 * through the fallback; `exec` also leaves stdio alone, so hook input still arrives on stdin.
 */
export function hookCommand(context: HookCommandContext, executable: string): string {
  const quoting = hookQuoting(context.platform);
  const node = hookWord(context.nodePath, quoting);
  const hook = hookWord(hookScript(context, executable), quoting);
  if (context.platform === "win32") return windowsCmdHookCommand(node, hook);
  return `${SH_FALLBACK_PREFIX}${node} ${hook}`;
}

/**
 * The Windows form of {@link hookCommand}, from `node` and `hook` as quoted words, for a host that runs a hook's command
 * in cmd.exe. No host gets it now; registration recognizes it to replace what earlier set-ups wrote for Cursor. The
 * fallback finds `node.exe` with `%~$PATH:I`, which searches PATH alone: a bare `node` would make cmd look in the
 * current folder first, where a repository's own node.exe, node.bat or node.cmd would run on every hook. `@` keeps cmd
 * from echoing the command onto the hook's output. cmd stays node's parent, as it has no `exec`, so a host that kills
 * it on a timeout leaves node running; the hook then ends itself (`exitWhenParentGone`).
 */
export function windowsCmdHookCommand(node: string, hook: string): string {
  return `cmd /d /c "if exist ${node} (${node} ${hook}) else (for %I in (node.exe) do @"%~$PATH:I" ${hook})"`;
}

/**
 * The same order for Codex on Windows, which hands a hook's command to PowerShell (`-Command`): there the `cmd` form's
 * nested double quotes split at a space in the profile path. A single-quoted literal (`powershellLiteral`) keeps spaces,
 * `$`, backticks and `%` as they are. `$LASTEXITCODE` starts at 1 so the hook still fails when neither node runs, and
 * `exit` passes on the hook's own exit code.
 */
function powershellHookCommand(context: HookCommandContext, executable: string): string {
  const node = powershellLiteral(context.nodePath);
  const hook = powershellLiteral(hookScript(context, executable));
  return `$LASTEXITCODE = 1; if (Test-Path -LiteralPath ${node}) { & ${node} ${hook} } else { node ${hook} }; exit $LASTEXITCODE`;
}

/**
 * The same order for Cursor on Windows, which runs a hook's command in PowerShell with the event piped in:
 * `Get-Content <event> | & { $input | <command> }`. The command is a pipeline element there, so the Codex form, which
 * starts with an assignment, cannot parse, and the `cmd` form breaks at its nested quotes and `$PATH`. `Invoke-Command`
 * hands its input to the script block as `$input`, which goes on to node's stdin. PowerShell looks a bare `node` up on
 * PATH, never in the current folder.
 */
function cursorPowershellHookCommand(context: HookCommandContext, executable: string): string {
  const node = powershellLiteral(context.nodePath);
  const hook = powershellLiteral(hookScript(context, executable));
  return `Invoke-Command -ScriptBlock { if (Test-Path -LiteralPath ${node}) { $input | & ${node} ${hook} } else { $input | node ${hook} } }`;
}

/**
 * The same recorded-first order without a shell, for hosts that spawn exec-form hooks directly: the hook starts through
 * cmd.exe (`cmdHookEntry`), which starts the recorded node itself while it exists and `node.exe` from PATH once it is
 * gone, so a hook event starts one node whatever PATH the host runs with. A `node` entry would start the hook launcher
 * on the node the host's PATH finds first, and where that is another node than the recorded one the launcher starts the
 * recorded one as a second process on every hook event; the PATH set-up runs with tells nothing of the host's, which a
 * version manager's shell, an editor started from another shell or an installer run since can make differ. The `node`
 * entry stays only where cmd.exe cannot start the paths (`cmdHookEntry`) or, started once (`RegistrationOptions.cmdRuns`),
 * runs no command; the notes then say so (`NODE_HOOK_FALLBACK_NOTE`). Registration reads no PATH. With
 * `keepHookCommand`, a check of whether Rerail is connected, an entry in either form that the settings already hold
 * stays as it is (`keptHookEntry`), and nothing is started: the check runs each time `rerail status` runs and the
 * dashboard's Settings opens. A removal writes no entry (`updateGroupedHooks`), so it does not start cmd.exe either.
 */
async function hookExecEntry(context: Context, executable: string): Promise<JsonObject> {
  const launched: LauncherArgs = [hookScript(context, ENTRY_POINTS.hookLauncher), context.nodePath, hookScript(context, executable)];
  const viaCmd = context.mode === "register" ? cmdHookEntry(launched) : undefined;
  if (viaCmd === undefined) return nodeHookEntry(launched);
  if (context.keepHookCommand || await context.cmdRuns(viaCmd.command)) return viaCmd;
  context.nodeHookFallback = true;
  return nodeHookEntry(launched);
}

/** The `node` exec-form entry: `node` from PATH starts the hook launcher with `launched`. */
function nodeHookEntry(launched: LauncherArgs): JsonObject {
  return { type: "command", command: "node", args: [...launched] };
}

/**
 * The cmd.exe exec-form entry that runs the hook launcher with `launched` (`cmdHookArgs`), or undefined where cmd.exe
 * would not read each path back as one word (`cmdReadsAsOneWord`) or where SystemRoot does not give cmd.exe a full path
 * (`isFullWindowsPath`): that hook starts with `node`, in two processes when PATH finds another node. Windows completes
 * any other path from a current folder or drive, and a hook's current folder is the repository it runs in. Set-up starts
 * the cmd.exe this entry names once before it writes it (`hookExecEntry`), since a full path with nothing at it, from a
 * SystemRoot that names no Windows, or a cmd.exe that a policy keeps from running commands, would fail every hook event;
 * a path that is not full would be started from this process's current folder, so it is never started.
 */
function cmdHookEntry(launched: LauncherArgs): { type: "command"; command: string; args: string[] } | undefined {
  const cmd = windowsSystemProgram("cmd.exe");
  if (!isFullWindowsPath(cmd) || !launched.every(path => cmdReadsAsOneWord(path))) return undefined;
  return { type: "command", command: cmd, args: cmdHookArgs(launched) };
}

/**
 * Whether a Windows path is full: a drive and its root folder (`C:\`), or a UNC path (`\\server\share\`). Windows
 * completes any other from a current folder or drive: `Windows\System32` from the current folder, `\Windows\System32`
 * on the current drive, `C:Windows\System32` from the current folder of drive C.
 */
function isFullWindowsPath(path: string): boolean {
  return /^(?:[a-z]:[\\/]|[\\/]{2}[^\\/])/iu.test(path);
}

/**
 * The words of a cmd.exe line that runs the hook launcher under the recorded node while that file exists, and otherwise
 * under `node.exe` from PATH: the order `hookCommand` gives a shell. Each path is a word of its own, which a spawn
 * quotes when it holds a space and cmd reads back whole; put inside one long argument, a quoted path reaches cmd with
 * its quotes escaped and is never found. `/d` skips the AutoRun commands a computer may give cmd, which could write
 * onto the hook's answer. `NoDefaultCurrentDirectoryInExePath` keeps cmd from taking a `node.exe` in the hook's working
 * folder, a repository, before PATH's. cmd stays node's parent, so a host that kills it on a timeout leaves node
 * running; the hook then ends itself (`exitWhenParentGone`).
 *
 * `|| if exist <launcher> ( exit /b 0 ) else ( exit /b 1 )` after the recorded node fails open as the launcher does
 * (`quiet` in `hook-launcher.ts`): a recorded node that is there but cannot start (a file an upgrade cut short, a build
 * for another processor), or a launcher that ends in a native crash, would otherwise show Claude Code a hook error on
 * every event, where a `node` entry's launcher answers for it. Claude Code goes on after an empty answer with exit 0 as
 * after `{}`, and an `echo {}` there would follow any answer the hook wrote before such a crash and make that answer
 * unreadable. Once the launcher's file is gone, with the Rerail install it came in, the hook ends with exit 1 and node's
 * "Cannot find module", as a `node` entry does, which tells the person an entry is left over; the `else` says so, since
 * cmd ends with exit 0 after an `if` whose test fails. The fallback has no such ending: a `node.exe` missing from PATH
 * shows as a hook error, as it does when a `node` entry finds no node.
 */
function cmdHookArgs(launched: LauncherArgs): string[] {
  return cmdHookLine(launched, ["||", "if", "exist", launched[0], "(", "exit", "/b", "0", ")", "else", "(", "exit", "/b", "1", ")"]);
}

/** The words of a cmd.exe hook line, with `afterRecorded` after the recorded node's command inside its parentheses. */
function cmdHookLine([launcher, node, hook]: LauncherArgs, afterRecorded: readonly string[]): string[] {
  const fallback = ["set", "NoDefaultCurrentDirectoryInExePath=1", "&", "node.exe", launcher, node, hook];
  return ["/d", "/c", "if", "exist", node, "(", node, launcher, node, hook, ...afterRecorded, ")", "else", "(", ...fallback, ")"];
}

/**
 * The cmd.exe lines registration reads as its own, so a refresh replaces and a removal takes out each of them: the one
 * it writes (`cmdHookArgs`), and the same line with nothing after the recorded node's command, which a build of Rerail
 * has written.
 */
const CMD_HOOK_FORMS: readonly ((launched: LauncherArgs) => string[])[] = [cmdHookArgs, launched => cmdHookLine(launched, [])];

/**
 * Whether cmd.exe reads `path` back as one word when a spawn without a shell passes it alone. The spawn puts a word that
 * holds a space or tab in double quotes, inside which cmd takes every character as it is but `%`; it passes any other
 * word bare, where cmd's operators and separators split it. `!` is out too, since a computer can turn on delayed
 * expansion for every cmd.exe.
 */
function cmdReadsAsOneWord(path: string): boolean {
  if (/[%!"]/u.test(path)) return false;
  return /[ \t]/u.test(path) || !/[&()^|<>,;=]/u.test(path);
}

/**
 * `entry`, or with `keepHookCommand` the entry of either form for the same hook (`nodeHookEntry`, `cmdHookEntry`) that
 * `settings` already hold: versions 0.2.1 and earlier wrote the `node` form where their PATH found the recorded node,
 * and such a hook still runs, so a check of whether Rerail is connected reads it as current. That check starts no cmd.exe
 * (`hookExecEntry`), so it reads a cmd.exe entry as current even where a policy set since keeps cmd.exe from running
 * commands: Claude Code then shows a hook error on each event, and set-up run again writes the `node` entry.
 */
function keptHookEntry(context: Context, settings: JsonObject, entry: JsonObject): JsonObject {
  const launched = context.keepHookCommand && typeof entry.command === "string" ? launcherArgs(entry.command, entry.args) : undefined;
  if (launched === undefined) return entry;
  return [nodeHookEntry(launched), entry].find(form => holdsHookEntry(settings, form)) ?? entry;
}

/** Whether `settings` hold `entry` among their hooks: the same command with the same arguments. */
function holdsHookEntry(settings: JsonObject, entry: JsonObject): boolean {
  const events = Object.values(isObject(settings.hooks) ? settings.hooks : {});
  const groups = events.flatMap(event => (Array.isArray(event) ? event : []));
  const entries = groups.flatMap(group => (isObject(group) && Array.isArray(group.hooks) ? group.hooks : []));
  const wanted = JSON.stringify([entry.command, entry.args]);
  return entries.some(found => isObject(found) && JSON.stringify([found.command, found.args]) === wanted);
}

type PromptCommandHarness = "claude-code" | "cursor";

/**
 * Command files and Codex skills earlier versions installed and this one no longer does; removed when they are ours.
 * The earlier `$rerail` skill sits where the `$rerail` command skill goes, so registering replaces it. `rerail-ui` and
 * `rerail-rage-quit` were renamed `rerail-manage` and `rerail-uninstall`.
 */
const RENAMED_COMMANDS: readonly string[] = ["rerail-ui", "rerail-rage-quit"];
const RETIRED_PROMPT_COMMANDS: readonly string[] = ["rerail-session", "rerail-disable", "rerail-enable", ...RENAMED_COMMANDS];
const RETIRED_CODEX_SKILLS: readonly string[] = RENAMED_COMMANDS;

/**
 * The launcher for command files. On Windows an agent whose profile names PowerShell (`windowsCommandShell`) gets the
 * call operator form (`powershellCli`), since PowerShell takes a line that starts with a quoted path for a string; one
 * that runs Git Bash gets the plain form, since `&` there would put the command in the background. That form is POSIX
 * words there (`commandLine`): the `cmd` quoting of a hook command would let Git Bash expand a `$` or backtick in a path
 * and fold a UNC path's `\\` into one `\`.
 */
function commandContext(context: Context): CommandFileContext {
  const words = [context.nodePath, hookScript(context, ENTRY_POINTS.cli)];
  return {
    cli: context.platform === "win32" ? commandLine("posix", words) : directCommand(context, ENTRY_POINTS.cli),
    packageRoot: context.root,
    setupLauncher: setupLauncher(context),
    ...(context.platform === "win32" ? { powershellCli: commandLine("powershell", words) } : {}),
  };
}

/** The Rerail home set-up uses: `RERAIL_HOME`, else `.rerail` in the registered home (`defaultRerailHome`). */
function rerailHomeDirectory(context: Context): string {
  return process.env.RERAIL_HOME === undefined ? join(context.home, ".rerail") : resolve(process.env.RERAIL_HOME);
}

/**
 * The launcher set-up's answer commands start with in a POSIX shell (`setupAnswerCommand`), quoted as set-up prints it:
 * the sh launcher, on Windows too, where Git Bash runs it in place of `rerail.cmd`. Only Claude Code's command files
 * grant it, and Claude Code runs Git Bash on Windows.
 */
function setupLauncher(context: Context): string {
  return shellWord("posix", join(rerailHomeDirectory(context), "bin", "rerail"));
}

function describe(context: Context, detail: string): string {
  return context.dryRun ? `${detail} (dry run)` : detail;
}

async function readTextFile(path: string): Promise<TextFile> {
  try {
    return { exists: true, text: await readFile(path, "utf8"), mode: (await stat(path)).mode & 0o777 };
  } catch (error) {
    if (isMissing(error)) return { exists: false, text: "", mode: 0o644 };
    throw error;
  }
}

async function readJsonFile(path: string): Promise<JsonFile> {
  const { exists, text, mode } = await readTextFile(path);
  if (!exists || text.trim() === "") return { exists, value: {}, mode };
  let parsed: unknown;
  try {
    parsed = JSON.parse(text);
  } catch (error) {
    throw new UnreadableConfigError(path, error instanceof Error ? error.message : String(error));
  }
  if (!isObject(parsed)) throw new Error(`Expected a JSON object at the top level of ${path}`);
  return { exists: true, value: parsed, mode };
}

/**
 * The file a write to `path` must land in: the end of any symlink chain, so a user-managed link
 * (dotfiles) survives and its target receives the content. A dangling chain resolves to the file
 * the last link names, which the write then creates.
 */
async function resolveWriteTarget(path: string): Promise<string> {
  try {
    return await realpath(path);
  } catch (error) {
    if (!isMissing(error)) throw error;
  }
  let target = path;
  for (let hops = 0; hops < 40; hops += 1) {
    const link = await symlinkText(target);
    if (link === undefined) return target;
    target = resolve(dirname(target), link);
  }
  throw new Error(`Too many levels of symbolic links resolving ${path}`);
}

/** The path the symlink at `path` names; undefined when `path` is missing or not a symlink. */
async function symlinkText(path: string): Promise<string | undefined> {
  try {
    return (await lstat(path)).isSymbolicLink() ? await readlink(path) : undefined;
  } catch (error) {
    if (isMissing(error)) return undefined;
    throw error;
  }
}

/**
 * Replaces the file behind `path` whole with `text` in `existing.mode`, first backing it up when it exists and
 * `backup`: a file Rerail generated whole (a command file or skill) is not backed up, since registration writes it again.
 */
export async function writeTextFile(path: string, text: string, existing: { exists: boolean; mode: number }, backup = true): Promise<void> {
  const target = await resolveWriteTarget(path);
  await mkdir(dirname(target), { recursive: true });
  if (existing.exists && backup) {
    const backupPath = `${target}.${new Date().toISOString().replace(/[:.]/g, "-")}.${randomUUID()}.bak`;
    await copyFile(target, backupPath, constants.COPYFILE_EXCL);
    await chmod(backupPath, 0o600);
  }
  await replaceFile(target, text, { mode: existing.mode });
}

/** What a write of a file is: an update of one that exists, or the creation of one that does not. */
function writeAction(file: { exists: boolean }): RegistrationChange["action"] {
  return file.exists ? "updated" : "created";
}

function planMutation(
  context: Context, harness: Harness, path: string, action: RegistrationChange["action"], detail: string, apply: () => Promise<void>,
): Plan {
  return {
    change: { harness, path, action, detail: describe(context, detail) },
    apply: context.dryRun ? undefined : apply,
  };
}

/**
 * Where a JSON config file registration writes lives: the folder it must stay inside (`label` names it in the refusal),
 * and whether a change backs the file up first. A coding agent's file in the home is backed up; a file in a checkout is
 * not, since a backup beside it would show in `git status`, and Git keeps the file's committed text.
 */
interface JsonFilePlace {
  container: string;
  label: string;
  backup: boolean;
}

/** `detail` may be a function, read after `transform`, for what the transform found. */
async function planJsonFile(
  harness: Harness,
  path: string,
  context: Context,
  detail: string | (() => string),
  transform: (value: JsonObject) => JsonObject | Promise<JsonObject>,
  place: JsonFilePlace = { container: context.home, label: "home", backup: true },
): Promise<Plan> {
  assertInside(path, place.container, place.label);
  const existing = await readJsonFile(path);
  const next = await transform(structuredClone(existing.value));
  const text = typeof detail === "string" ? detail : detail();
  if (stableJsonText(existing.value) === stableJsonText(next)) {
    const reason = context.mode === "register" ? "already in place" : "nothing to remove";
    return { change: { harness, path, action: "unchanged", detail: `${text}: ${reason}` } };
  }
  return planMutation(context, harness, path, writeAction(existing), text,
    () => writeTextFile(path, `${JSON.stringify(next, null, 2)}\n`, existing, place.backup));
}

function hooksObject(value: JsonObject, path: string): JsonObject {
  if (value.hooks === undefined) return {};
  if (!isObject(value.hooks)) throw new Error(`Cannot register rerail hooks: "hooks" in ${path} is not an object`);
  return value.hooks;
}

async function stripHookCommands(entries: unknown[], context: Context, executable: string): Promise<unknown[]> {
  const kept: unknown[] = [];
  for (const entry of entries) {
    if (!(isObject(entry) && await isRerailHookEntry(context, entry, executable))) kept.push(entry);
  }
  return kept;
}

async function stripHookGroups(groups: unknown[], context: Context, executable: string): Promise<unknown[]> {
  const kept: unknown[] = [];
  for (const group of groups) {
    if (!isObject(group) || !Array.isArray(group.hooks)) {
      kept.push(group);
      continue;
    }
    const commands = await stripHookCommands(group.hooks, context, executable);
    if (commands.length === group.hooks.length) kept.push(group);
    else if (commands.length > 0) kept.push({ ...group, hooks: commands });
  }
  return kept;
}

/** Preserve malformed and originally empty events; drop only events emptied by removing Rerail. */
async function stripHookEvents(hooks: JsonObject, context: Context, executable: string, grouped = true): Promise<JsonObject> {
  const next: JsonObject = {};
  for (const [event, entries] of Object.entries(hooks)) {
    if (!Array.isArray(entries)) {
      next[event] = entries;
      continue;
    }
    const kept = await (grouped ? stripHookGroups(entries, context, executable) : stripHookCommands(entries, context, executable));
    if (kept.length > 0 || kept.length === entries.length) next[event] = kept;
  }
  return next;
}

function addHookGroups(
  hooks: JsonObject,
  events: readonly string[],
  toolEvents: readonly string[],
  entry: JsonObject,
  path: string,
): JsonObject {
  for (const event of events) {
    const groups = hooks[event] ?? [];
    if (!Array.isArray(groups))
      throw new Error(`Cannot register rerail hooks: hooks.${event} in ${path} is not an array`);
    hooks[event] = [...groups, toolEvents.includes(event) ? { matcher: "", hooks: [entry] } : { hooks: [entry] }];
  }
  return hooks;
}

function withHooks(value: JsonObject, hooks: JsonObject): JsonObject {
  const next = { ...value };
  const keepEmpty = isObject(value.hooks) && Object.keys(value.hooks).length === 0;
  if (Object.keys(hooks).length > 0 || keepEmpty) next.hooks = hooks;
  else delete next.hooks;
  return next;
}

async function updateGroupedHooks(
  value: JsonObject, path: string, context: Context, events: readonly string[], toolEvents: readonly string[], executable: string,
  entry: JsonObject,
): Promise<JsonObject> {
  const hooks = await stripHookEvents(hooksObject(value, path), context, executable);
  if (context.mode === "register") addHookGroups(hooks, events, toolEvents, keptHookEntry(context, value, entry), path);
  return withHooks(value, hooks);
}

function planGroupedHooks(
  harness: Harness,
  path: string,
  context: Context,
  events: readonly string[],
  toolEvents: readonly string[],
  executable: string,
  label: string,
): Promise<Plan> {
  const detail =
    context.mode === "register"
      ? `register rerail hooks for ${events.length} ${label} events`
      : `remove rerail hooks from ${label} settings`;
  // Only Codex registers through here; on Windows it runs a hook's command through PowerShell.
  const command = context.platform === "win32" ? powershellHookCommand(context, executable) : hookCommand(context, executable);
  const entry = { type: "command", command };
  return planJsonFile(harness, path, context, detail, value => updateGroupedHooks(value, path, context, events, toolEvents, executable, entry));
}

/**
 * The hooks' recorded-first, PATH-fallback order for the status line that starts node: without it, once the recorded
 * node is gone the status line shows the shell's "No such file or directory" in its place. `"$@"` carries the script
 * and, for a project's settings, the settings path after it. Registration writes it on Windows only, where Claude Code
 * runs the status line through Git Bash, so every word after it is quoted for a POSIX shell there as well
 * (`claudeStatusCommand`). There the `sh` is a second Git Bash process: 14 to 23 ms and about 6 MB a run. On macOS
 * and Linux earlier versions wrote it too, and registration still recognises it (`generatedClaudeStatus`).
 */
const CLAUDE_STATUS_FALLBACK = `sh -c 'if [ -x "$0" ]; then exec "$0" "$@"; fi; exec node "$@"' `;

/** A POSIX word on every platform: Git Bash reads it on Windows, and keeps each backslash it escapes. */
const claudeStatusWord = (value: string): string => hookWord(value, "posix");

/**
 * The status line command for the settings at `path`.
 *
 * On macOS and Linux Claude Code runs it as `/bin/sh -c <command>`, and the command has that shell read Rerail's status
 * script (`. <claude-status.sh>`), which prints the line the daemon keeps for the session with shell built-ins: a
 * refresh starts no process but the shell Claude Code starts anyway. With a status line of the person's own to run
 * first (`composed`), the command hands the script node, the Node status script and, for a project's settings, the
 * settings path (`set -- …`), and the script starts node in the shell's place.
 *
 * On Windows every status line still starts node behind the fallback (`CLAUDE_STATUS_FALLBACK`): the status script has
 * not been run under Git Bash, where `.` takes a Windows path and the home is not always `$HOME`.
 */
function claudeStatusCommand(context: Context, path: string, composed: boolean): string {
  const settings = path === join(context.home, ".claude", "settings.json") ? "" : ` ${claudeStatusWord(path)}`;
  const node = `${claudeStatusWord(context.nodePath)} ${claudeStatusWord(hookScript(context, ENTRY_POINTS.claudeStatus))}${settings}`;
  if (context.platform === "win32") return `${CLAUDE_STATUS_FALLBACK}${node}`;
  const script = `. ${claudeStatusWord(hookScript(context, ENTRY_POINTS.claudeStatusShell))}`;
  return composed ? `set -- ${node}; ${script}` : script;
}

/**
 * The refresh interval earlier versions set on a status line that had none, so Claude Code ran it every five seconds
 * in every session, idle ones included. Registration sets none now: Claude Code runs the status line on its own events.
 */
const LEGACY_REFRESH_INTERVAL = 5;

/**
 * Whether the interval on `generated`, a status line Rerail composed over `previous`, is the default an earlier version
 * wrote, not the person's: 5, on a command of the shape those versions wrote, where `previous` set none of its own. On
 * Windows every command still has that shape, so an interval of exactly 5 a person sets there later reads the same.
 */
function isLegacyRefreshInterval(generated: ClaudeStatusLine, previous: ClaudeStatusLine | null, platform: NodeJS.Platform): boolean {
  return generated.refreshInterval === LEGACY_REFRESH_INTERVAL && previous?.refreshInterval === undefined
    && generatedClaudeStatus(generated.command, platform)?.legacy === true;
}

/** `base`'s display settings around Rerail's `command`, less the interval an earlier version set on it (`isLegacyRefreshInterval`). */
function composedStatusLine(
  base: ClaudeStatusLine | undefined, command: string, previous: ClaudeStatusLine | null, platform: NodeJS.Platform,
): ClaudeStatusLine {
  const composed: ClaudeStatusLine = { ...base, type: "command", command };
  if (base !== undefined && isLegacyRefreshInterval(base, previous, platform)) delete composed.refreshInterval;
  return composed;
}

/**
 * `replaceable`: the predecessor is a status line of this package, or of an install that is gone, whose composition
 * this home has no record of.
 * It keeps its display settings but is not recorded, so removal never brings back a status line of another install.
 * The interval an earlier version set on it goes (`isLegacyRefreshInterval`); any other is the person's and stays.
 */
function registerClaudeStatus(
  context: Context, path: string, next: JsonObject, statusLine: ClaudeStatusLine | undefined,
  inherited: ClaudeStatusLine | undefined, registration: ClaudeStatusRegistration | undefined, replaceable: boolean,
): ClaudeStatusRegistration {
  const ownsStatus = registration !== undefined && statusLine?.command === registration.installedCommand;
  const { previous, previousInherited } = ownsStatus ? registration : unownedClaudeStatus(context, path, { statusLine, inherited, replaceable });
  const command = claudeStatusCommand(context, path, previous !== null || previousInherited === true);
  next.statusLine = composedStatusLine(statusLine ?? inherited, command, previous, context.platform);
  return {
    settingsPath: path, installedRoot: context.root, installedCommand: command, previous,
    ...(previousInherited === true ? { previousInherited: true } : {}),
  };
}

/** Whether `command` is a status line of Rerail's own: of a shape it writes or wrote, or the one it would write at `path`. */
function isOwnStatusCommand(context: Context, path: string, command: string): boolean {
  return generatedClaudeStatus(command, context.platform) !== undefined
    || [false, true].some(composed => command === claudeStatusCommand(context, path, composed));
}

/**
 * What a status line Rerail has no record of owning leaves for removal to bring back: nothing when it is `replaceable`,
 * else itself or the one it inherits, which must not be a status line of Rerail's own (`isOwnStatusCommand`).
 */
function unownedClaudeStatus(
  context: Context, path: string,
  { statusLine, inherited, replaceable }: { statusLine: ClaudeStatusLine | undefined; inherited: ClaudeStatusLine | undefined; replaceable: boolean },
): Pick<ClaudeStatusRegistration, "previous" | "previousInherited"> {
  if (replaceable) return { previous: null };
  const previous = statusLine ?? inherited;
  if (previous === undefined) return { previous: null };
  if (isOwnStatusCommand(context, path, previous.command)) {
    throw new Error(`Cannot preserve the existing rerail status line in ${path}: registration ownership is missing`);
  }
  // With no status line of its own here, the settings inherit `previous`.
  return { previous, previousInherited: statusLine === undefined };
}

/**
 * The status lines registration may have left for `registration`: its predecessor's display settings around the
 * installed command, and that with the interval an earlier version set (`isLegacyRefreshInterval`).
 */
function installedClaudeStatuses(registration: ClaudeStatusRegistration, platform: NodeJS.Platform): ClaudeStatusLine[] {
  const installed: ClaudeStatusLine = { ...registration.previous, type: "command", command: registration.installedCommand };
  const legacy = { ...installed, refreshInterval: LEGACY_REFRESH_INTERVAL };
  return isLegacyRefreshInterval(legacy, registration.previous, platform) ? [installed, legacy] : [installed];
}

function restoreClaudeStatus(
  next: JsonObject, statusLine: ClaudeStatusLine | undefined, registration: ClaudeStatusRegistration, platform: NodeJS.Platform,
): void {
  if (statusLine?.command !== registration.installedCommand) return;
  const installed = installedClaudeStatuses(registration, platform);
  const untouched = installed.some(status => stableJsonText(statusLine) === stableJsonText(status));
  if (registration.previous === null || (registration.previousInherited && untouched)) {
    delete next.statusLine;
    return;
  }
  next.statusLine = restoredClaudeStatus(statusLine, registration.previous, installed);
}

/**
 * `previous` back in place of the installed status line, keeping the display settings the person changed since: an
 * interval none of the `installed` status lines has is theirs.
 */
function restoredClaudeStatus(current: ClaudeStatusLine, previous: ClaudeStatusLine, installed: readonly ClaudeStatusLine[]): ClaudeStatusLine {
  const restored: ClaudeStatusLine = { ...current, type: previous.type, command: previous.command };
  if (!installed.some(status => status.refreshInterval === current.refreshInterval)) return restored;
  if (previous.refreshInterval === undefined) delete restored.refreshInterval;
  else restored.refreshInterval = previous.refreshInterval;
  return restored;
}

/** Whether `path` is `container` or lies inside it. */
function contains(container: string, path: string): boolean {
  const rel = relative(container, path);
  return rel === "" || (rel !== ".." && !rel.startsWith(`..${sep}`) && !isAbsolute(rel));
}

/** The container at the dotted `keys` below `value`, or undefined when one on the way is missing or not an object. */
function objectAt(value: JsonObject, keys: readonly string[]): JsonObject | undefined {
  let container = value;
  for (const key of keys) {
    const next = container[key];
    if (!isObject(next)) return undefined;
    container = next;
  }
  return container;
}

/**
 * Takes out what an earlier registration added (`previous`), then adds the `wanted` entries each list lacks, creating
 * the objects and lists that hold them. Returns what it added, for removal to take out again; undefined when nothing.
 * Only Rerail's own entries move: the person's entries keep their place, and one they had already is not recorded.
 * Removal takes out only what a registration of the same root added, as it does with the status line.
 */
function replaceAddedEntries(
  context: Context, value: JsonObject, previous: AddedSettingsEntries | undefined,
  wanted: Readonly<Record<string, readonly string[]>>, path: string,
): AddedSettingsEntries | undefined {
  if (context.mode === "unregister" && previous !== undefined && previous.root !== context.root) return previous;
  removeAddedLists(value, previous);
  removeCreatedContainers(value, previous);
  const added: AddedSettingsEntries = { root: context.root, entries: {}, created: [] };
  for (const [key, entries] of Object.entries(wanted)) addWantedEntries(value, key, entries, { previous, added, path });
  return isNothingAdded(added) ? undefined : added;
}

const isNothingAdded = (added: AddedSettingsEntries): boolean => Object.keys(added.entries).length === 0 && added.created.length === 0;

/** The object that holds a dotted key's last name, and that name. */
function lastKeyOf(value: JsonObject, key: string): [JsonObject | undefined, string] {
  const keys = key.split(".");
  return [objectAt(value, keys.slice(0, -1)), keys.at(-1)!];
}

const isEmptyContainer = (held: unknown): boolean => (Array.isArray(held) && held.length === 0) || (isObject(held) && Object.keys(held).length === 0);

/** Takes out the entries `previous` added. */
function removeAddedLists(value: JsonObject, previous: AddedSettingsEntries | undefined): void {
  for (const [key, entries] of Object.entries(previous?.entries ?? {})) {
    const [parent, name] = lastKeyOf(value, key);
    const list = parent?.[name];
    if (parent !== undefined && Array.isArray(list)) parent[name] = list.filter(entry => typeof entry !== "string" || !entries.includes(entry));
  }
}

/** Takes out what `previous` created that its entries' removal left empty. */
function removeCreatedContainers(value: JsonObject, previous: AddedSettingsEntries | undefined): void {
  // Deepest first, so an object left empty by removing a list registration created goes too.
  for (const key of [...previous?.created ?? []].sort((a, b) => b.split(".").length - a.split(".").length)) {
    const [parent, name] = lastKeyOf(value, key);
    if (parent !== undefined && isEmptyContainer(parent[name])) delete parent[name];
  }
}

/**
 * The value at `dotted`, created empty when missing; one an earlier registration created stays Rerail's even once the
 * person has added to it.
 */
function claimSetting(
  container: JsonObject, name: string, dotted: string, empty: unknown[] | JsonObject,
  { previous, added }: { previous: AddedSettingsEntries | undefined; added: AddedSettingsEntries },
): unknown {
  if (container[name] === undefined || previous?.created.includes(dotted)) {
    container[name] ??= empty;
    if (!added.created.includes(dotted)) added.created.push(dotted);
  }
  return container[name];
}

function misshapenSetting(path: string, dotted: string, shape: string): Error {
  return new Error(`Cannot keep Rerail's data from the coding agent: "${dotted}" in ${path} is not ${shape}`);
}

/** Adds the `entries` the list at `key` lacks, creating the objects and the list that hold them. */
function addWantedEntries(
  value: JsonObject, key: string, entries: readonly string[],
  run: { previous: AddedSettingsEntries | undefined; added: AddedSettingsEntries; path: string },
): void {
  const keys = key.split(".");
  let container = value;
  for (const [depth, name] of keys.slice(0, -1).entries()) {
    const dotted = keys.slice(0, depth + 1).join(".");
    const held = claimSetting(container, name, dotted, {}, run);
    if (!isObject(held)) throw misshapenSetting(run.path, dotted, "an object");
    container = held;
  }
  const list = claimSetting(container, keys.at(-1)!, key, [], run);
  if (!Array.isArray(list)) throw misshapenSetting(run.path, key, "an array");
  const missing = [...new Set(entries)].filter(entry => !list.includes(entry));
  list.push(...missing);
  if (missing.length > 0) run.added.entries[key] = missing;
}

/**
 * The Rerail home's entries that hold the person's data, as Read rule patterns below the home. The installed package
 * (`current`, `versions`), the launcher (`bin`) and the installed rule packs (`packs`, public npm packages) stay
 * readable, since an allow rule cannot reopen part of a denied folder and `/rerail-create` reads its skill in the
 * package. A new data file or folder in the Rerail home must be added here, or the agent's file tools can read it.
 */
const RERAIL_HOME_DATA_ENTRIES: readonly string[] = [
  "*.json*", "*.sqlite*", "*.log*", "*.lock",
  ...[DAEMON_ACCESS_TOKEN_FILE, ACTIVE_PROFILE_FILE].map(file => `${file}*`),
  ...[DEVICE_SECRETS_DIR, PROFILES_DIR, STATUS_LINES_FOLDER].map(folder => `${folder}/**`),
];

/** `path` as the absolute path of a Read or Edit rule (`//path`), its gitignore pattern characters escaped. */
function claudeRulePath(path: string, platform: NodeJS.Platform): string {
  // Claude Code matches Windows paths in POSIX form: `C:\Users\me` is `/c/Users/me`.
  const posix = platform === "win32"
    ? path.replaceAll("\\", "/").replace(/^([A-Za-z]):/u, (_drive, letter: string) => `/${letter.toLowerCase()}`)
    : path;
  return `/${posix.replace(/[\\*?[\]]/gu, "\\$&")}`;
}

interface RerailDataDirectories {
  rerailHome: string;
  /** The machine-wide content cache, `mainContentStoreDirectory` for the registered home. */
  cache: string;
  /** False when the Rerail home is the home directory or holds it: denying it would deny every project. */
  isolateHome: boolean;
}

function rerailDataDirectories(context: Context): RerailDataDirectories {
  const rerailHome = rerailHomeDirectory(context);
  return { rerailHome, cache: mainContentStoreDirectory(context.home, context.platform), isolateHome: !contains(rerailHome, context.home) };
}

/**
 * The deny rules that keep a coding agent's file tools out of Rerail's data: no `write` (the host's name for its write
 * tools) into the Rerail home or the content cache, no read of the cache or of the home's data
 * (`RERAIL_HOME_DATA_ENTRIES`). `rulePath` writes a folder as the host matches it.
 */
function rerailDataDenyRules(
  { rerailHome, cache, isolateHome }: RerailDataDirectories, write: "Edit" | "Write", rulePath: (path: string) => string,
): string[] {
  return [
    ...(isolateHome ? [rerailHome, cache] : [cache]).map(directory => `${write}(${rulePath(directory)}/**)`),
    ...isolateHome ? RERAIL_HOME_DATA_ENTRIES.map(entry => `Read(${rulePath(rerailHome)}/${entry})`) : [],
    `Read(${rulePath(cache)}/**)`,
  ];
}

/**
 * What keeps the Rerail home and the content cache out of the agent's reach in Claude Code's user settings. Sandboxed
 * commands may neither read nor write either; within the home they may read the installed package, which
 * `/rerail-create` reads. The file tools follow `permissions.deny`: no edit of either, no read of the cache or of the
 * home's data (`RERAIL_HOME_DATA_ENTRIES`). Rerail's own CLI, which reads and writes both, runs outside the sandbox
 * (`excludedCommands`) and goes through the person's permission rules there.
 */
async function claudeIsolationEntries(context: Context): Promise<Record<string, string[]>> {
  const directories = rerailDataDirectories(context);
  const { rerailHome, cache, isolateHome } = directories;
  const protectedDirectories = isolateHome ? [rerailHome, cache] : [cache];
  const deny = rerailDataDenyRules(directories, "Edit", path => claudeRulePath(path, context.platform));
  // Native Windows runs commands unsandboxed: only the file tools' rules apply there.
  if (context.platform === "win32") return { "permissions.deny": deny };
  const packageCode = [join(rerailHome, CURRENT_LINK), join(rerailHome, VERSIONS_DIR), context.root, await realRoot(context.root)];
  return {
    "permissions.deny": deny,
    "sandbox.filesystem.denyRead": protectedDirectories,
    "sandbox.filesystem.denyWrite": protectedDirectories,
    ...isolateHome ? { "sandbox.filesystem.allowRead": [...new Set(packageCode.filter(path => path !== rerailHome && contains(rerailHome, path)))] } : {},
    "sandbox.excludedCommands": [`${directCommand(context, ENTRY_POINTS.cli)} *`, `${setupLauncher(context)} *`, "rerail *"],
  };
}

/**
 * The real path of `root`; for a link whose target is gone, as `<home>/current` once its version folders were deleted,
 * the real path that target had (`realGoneTarget`), so a check of whether Rerail is connected to it reads the entry the
 * registration wrote while the target was there; else `root`.
 */
async function realRoot(root: string): Promise<string> {
  try {
    return await realpath(root);
  } catch {
    return await realGoneTarget(root) ?? root;
  }
}

/**
 * The real path the target of the link at `link` had: the real path of its nearest folder still there, with the rest of
 * the target's names after it. Undefined when `link` is no link.
 */
async function realGoneTarget(link: string): Promise<string | undefined> {
  const target = await readlink(link).then(text => resolve(dirname(link), text), () => undefined);
  if (target === undefined) return undefined;
  const gone: string[] = [];
  for (let at = target; dirname(at) !== at; at = dirname(at)) {
    const real = await realpath(at).catch(() => undefined);
    if (real !== undefined) return join(real, ...gone);
    gone.unshift(basename(at));
  }
  return undefined;
}

/** The `statusLine` of the settings `value` read from `path`; one that is not a command specification throws. */
function settingsStatusLine(value: JsonObject, path: string): ClaudeStatusLine | undefined {
  const { statusLine } = value;
  if (statusLine !== undefined && !isClaudeStatusLine(statusLine)) {
    throw new Error(`Cannot register rerail status line: "statusLine" in ${path} is not a command specification`);
  }
  return statusLine;
}

/**
 * This home's record of the status line Rerail composed in `path`. On registration the install it names counts as one
 * of this package (`isRerailPackageRoot`), so its hooks and status line are replaced.
 */
function claudeStatusRecord(context: Context, path: string): ClaudeStatusRegistration | undefined {
  const registration = readClaudeStatusRegistration(context.home, path);
  if (context.mode === "register" && registration !== undefined) {
    context.packageRoots.set(registration.installedRoot, Promise.resolve(true));
  }
  return registration;
}

/**
 * The user settings `value` at `path` with Rerail's hooks, and the isolation entries (`claudeIsolationEntries`) that an
 * earlier registration added (`added`) and that this one adds (`nextAdded`). A project's settings get neither.
 */
async function claudeUserSettings(
  context: Context, path: string, value: JsonObject,
): Promise<{ next: JsonObject; added: AddedSettingsEntries | undefined; nextAdded: AddedSettingsEntries | undefined }> {
  // Claude Code runs shell-form hooks through Git Bash on Windows, which rewrites `cmd /d /c` into drive paths;
  // cmd then reads the hook's JSON from stdin as commands. Exec form (`args`) spawns node with no shell.
  const hookEntry = context.platform === "win32"
    ? await hookExecEntry(context, ENTRY_POINTS.claudeHook)
    : { type: "command", command: hookCommand(context, ENTRY_POINTS.claudeHook) };
  const next = structuredClone(await updateGroupedHooks(value, path, context, CLAUDE_HOOK_EVENTS, CLAUDE_TOOL_EVENTS, ENTRY_POINTS.claudeHook, hookEntry));
  const added = readAddedSettingsEntries(context.home, path);
  const nextAdded = replaceAddedEntries(context, next, added, context.mode === "register" ? await claudeIsolationEntries(context) : {}, path);
  return { next, added, nextAdded };
}

/** The status line's record once this registration composes it in `next`, or this removal restores what it replaced. */
async function nextClaudeStatusRecord(
  context: Context, path: string, next: JsonObject,
  { statusLine, inherited, registration }: { statusLine: ClaudeStatusLine | undefined; inherited: ClaudeStatusLine | undefined; registration: ClaudeStatusRegistration | undefined },
): Promise<ClaudeStatusRegistration | undefined> {
  if (context.mode === "register") {
    const replaceable = await isPackageClaudeStatus(context, statusLine ?? inherited);
    return registerClaudeStatus(context, path, next, statusLine, inherited, registration, replaceable);
  }
  if (registration?.installedRoot !== context.root) return registration;
  restoreClaudeStatus(next, statusLine, registration, context.platform);
  return undefined;
}

/** What a plan of Claude Code's settings says it does, for the user settings and for a project's. */
const CLAUDE_SETTINGS_DETAILS: Readonly<Record<"user" | "project", Readonly<Record<Mode, string>>>> = {
  user: {
    register: `register rerail hooks for ${CLAUDE_HOOK_EVENTS.length} Claude Code events, compose the status line and keep Rerail's data from the agent`,
    unregister: "remove rerail hooks and data denies and restore the Claude Code status line",
  },
  project: {
    register: "compose the project Claude Code status line",
    unregister: "restore the project Claude Code status line",
  },
};

/** Global hooks and statusLine share one preflight and atomic settings replacement. */
async function planClaudeSettings(
  context: Context,
  path = join(context.home, ".claude", "settings.json"),
  inherited?: ClaudeStatusLine,
): Promise<Plan> {
  const global = path === join(context.home, ".claude", "settings.json");
  const existing = await readJsonFile(path);
  const registration = claudeStatusRecord(context, path);
  const statusLine = settingsStatusLine(existing.value, path);
  // Only the user settings carry the isolation entries; a project's settings never get them.
  const { next, added, nextAdded } = global
    ? await claudeUserSettings(context, path, existing.value)
    : { next: { ...existing.value }, added: undefined, nextAdded: undefined };
  const nextRegistration = await nextClaudeStatusRecord(context, path, next, { statusLine, inherited, registration });
  const settingsChanged = stableJsonText(existing.value) !== stableJsonText(next);
  const ownershipChanged = stableJsonText(registration ?? {}) !== stableJsonText(nextRegistration ?? {});
  const addedChanged = stableJsonText(added ?? {}) !== stableJsonText(nextAdded ?? {});
  const detail = CLAUDE_SETTINGS_DETAILS[global ? "user" : "project"][context.mode];
  if (!settingsChanged && !ownershipChanged && !addedChanged) {
    return { change: { harness: "claude-code", path, action: "unchanged", detail: `${detail}: already in place` } };
  }
  return planMutation(context, "claude-code", path, writeAction(existing), detail, async () => {
    const writeSettings = async (): Promise<void> => {
      if (settingsChanged) await writeTextFile(path, `${JSON.stringify(next, null, 2)}\n`, existing);
    };
    const writeWithStatus = async (): Promise<void> => {
      if (ownershipChanged) await writeClaudeStatusRegistration(context.home, nextRegistration, writeSettings, path);
      else await writeSettings();
    };
    if (addedChanged) await writeAddedSettingsEntries(context.home, path, nextAdded, writeWithStatus);
    else await writeWithStatus();
  });
}

/** What a plan of the Cursor CLI's config says it does. */
const CURSOR_CLI_DETAILS: Readonly<Record<Mode, string>> = {
  register: "deny the Cursor CLI's file tools Rerail's data",
  unregister: "remove Rerail's data denies from the Cursor CLI",
};

/**
 * The Cursor CLI's file tools follow `permissions.deny` in `~/.cursor/cli-config.json`: no write to the Rerail home or
 * the content cache, no read of the cache or of the home's data (`RERAIL_HOME_DATA_ENTRIES`). Only a file the CLI has
 * written is changed, so a Cursor without the CLI gets none. Nothing else in Cursor reads such a list: `sandbox.json`
 * only adds paths, and the editor's agent has no path deny. The CLI matches a rule literally but for `*`, against the
 * path as the platform writes it, so on Windows each rule is written with backslashes (`C:\Users\me\.rerail\**`).
 */
async function planCursorCli(context: Context): Promise<Plan[]> {
  const path = join(context.home, ".cursor", "cli-config.json");
  assertInside(path, context.home, "home");
  const existing = await readJsonFile(path);
  const previous = readAddedSettingsEntries(context.home, path);
  if (!existing.exists && previous === undefined) return [];
  const deny = rerailDataDenyRules(rerailDataDirectories(context), "Write", directory => directory)
    .map(rule => (context.platform === "win32" ? rule.replaceAll("/", "\\") : rule));
  const wanted = context.mode === "register" && existing.exists ? { "permissions.deny": deny } : {};
  const next = structuredClone(existing.value);
  const added = replaceAddedEntries(context, next, previous, wanted, path);
  const detail = CURSOR_CLI_DETAILS[context.mode];
  // Unchanged when neither the settings nor the record of what Rerail added in them changes.
  if (stableJsonText([existing.value, previous ?? {}]) === stableJsonText([next, added ?? {}])) {
    return [{ change: { harness: "cursor", path, action: "unchanged", detail: `${detail}: already in place` } }];
  }
  return [planMutation(context, "cursor", path, "updated", detail, () => writeAddedSettingsEntries(context.home, path, added, async () => {
    if (stableJsonText(existing.value) !== stableJsonText(next)) await writeTextFile(path, `${JSON.stringify(next, null, 2)}\n`, existing);
  }))];
}

/** One word of a generated status line command, as `claudeStatusWord` writes it. */
const STATUS_WORD = String.raw`"(?:\\.|[^"\\])*"|[\w./:@+=-]+`;
const STATUS_WORDS = new RegExp(STATUS_WORD, "gu");
/** `. <claude-status.sh>`, after `set -- <node> <claude-status.js> [<settings>]; ` where a status line of the person's own runs first. */
const STATUS_SCRIPT_COMMAND = new RegExp(String.raw`^(?:set -- ((?:${STATUS_WORD})(?: (?:${STATUS_WORD})){1,2}); )?\. (${STATUS_WORD})$`, "u");

/** A status line command of a shape registration writes or wrote, recognized even when its package or ownership record is gone. */
interface GeneratedClaudeStatus {
  /** The package file the command names, `<root>/<executable>`, which identifies its install. */
  script: string;
  /** The `ENTRY_POINTS` path `script` ends in. */
  executable: string;
  /**
   * The command starts node itself, direct or behind the fallback: the shape every version wrote before the status
   * script, with a refresh interval of its own (`LEGACY_REFRESH_INTERVAL`), and the one Windows still gets.
   */
  legacy: boolean;
}

/** The Node status script that `text` starts (`<node> <claude-status.js> [<settings>]`), unquoted; undefined for any other words. */
function nodeStatusScript(text: string, windows: boolean): string | undefined {
  const words = text.match(STATUS_WORDS) ?? [];
  if (![2, 3].includes(words.length) || words.join(" ") !== text) return undefined;
  const script = unquoteShellWord(words[1]!, windows);
  return isNodeExecutable(unquoteShellWord(words[0]!, windows)) && script.split(/[\\/]/u).at(-1) === basename(ENTRY_POINTS.claudeStatus) ? script : undefined;
}

/** What `command` is when it has a generated shape (`claudeStatusCommand`, and the direct form earlier versions wrote). */
function generatedClaudeStatus(command: string, platform: NodeJS.Platform): GeneratedClaudeStatus | undefined {
  const sourced = STATUS_SCRIPT_COMMAND.exec(command);
  return sourced === null ? nodeClaudeStatus(command, platform) : sourcedClaudeStatus(sourced);
}

/**
 * The script a Claude Code status line `command` registration writes or wrote for an install of this package runs
 * (`packageClaudeStatus`), its words unquoted as the shell Claude Code hands it to reads them; undefined for any other
 * command.
 */
export function claudeStatusScript(command: string, platform: NodeJS.Platform = process.platform): string | undefined {
  return packageClaudeStatus(command, platform)?.script;
}

/**
 * `command` when it has a generated shape and its script is absolute and is this package's own (`registeredRoot`), as
 * registration's rule for a package script asks: a person's own `claude-status.sh`, or one by a relative path, is not.
 */
function packageClaudeStatus(command: string, platform: NodeJS.Platform): GeneratedClaudeStatus | undefined {
  const generated = generatedClaudeStatus(command, platform);
  if (generated === undefined || !pathsOf(platform).isAbsolute(generated.script)) return undefined;
  return registeredRoot(generated.script, generated.executable, platform) === undefined ? undefined : generated;
}

/** `. <claude-status.sh>`, after `set -- <node> <claude-status.js> [<settings>]; ` or not (`STATUS_SCRIPT_COMMAND`). */
function sourcedClaudeStatus([, node, word]: RegExpExecArray): GeneratedClaudeStatus | undefined {
  const script = unquoteShellWord(word!);
  const generated = script.split(/[\\/]/u).at(-1) === basename(ENTRY_POINTS.claudeStatusShell)
    && (node === undefined || nodeStatusScript(node, false) !== undefined);
  return generated ? { script, executable: ENTRY_POINTS.claudeStatusShell, legacy: false } : undefined;
}

/** Node started on the Node status script: direct, as earlier versions wrote it, or behind the fallback. */
function nodeClaudeStatus(command: string, platform: NodeJS.Platform): GeneratedClaudeStatus | undefined {
  const fallback = command.startsWith(CLAUDE_STATUS_FALLBACK);
  // Words behind the fallback are POSIX-quoted on every platform; only the direct form earlier Windows set-ups wrote is not.
  const script = nodeStatusScript(fallback ? command.slice(CLAUDE_STATUS_FALLBACK.length) : command, platform === "win32" && !fallback);
  return script === undefined ? undefined : { script, executable: ENTRY_POINTS.claudeStatus, legacy: true };
}

/** A status line generated by any install of this package, or by one that is gone, identified as hooks are (`isReplaceableScript`). */
async function isPackageClaudeStatus(context: Context, statusLine: ClaudeStatusLine | undefined): Promise<boolean> {
  const generated = statusLine === undefined ? undefined : packageClaudeStatus(statusLine.command, context.platform);
  return generated !== undefined && await isReplaceableScript(context, generated.script, generated.executable);
}

/** Claude uses the safe main-checkout root for local settings, but shared settings stay at cwd. */
async function claudeLocalDirectory(workspaceDir: string, context: Context): Promise<string> {
  if (context.platform === "win32" || process.getuid === undefined) return workspaceDir;
  const root = await mainCheckoutRoot(workspaceDir);
  if (root === undefined || root === await realpath(context.home).catch(() => context.home)) return workspaceDir;
  return await ownedBy([root, join(root, ".git"), join(root, ".claude")], process.getuid()) ? root : workspaceDir;
}

/**
 * The main checkout of the repository at `directory`, the first worktree Git lists, with its symlinks resolved;
 * undefined when Git names none. rev-parse rejects non-repositories and bare repositories; Git also enforces
 * safe.directory.
 */
async function mainCheckoutRoot(directory: string): Promise<string | undefined> {
  if (checkoutOutput(directory, ["rev-parse", "--show-toplevel"], "locate-checkout") === undefined) return undefined;
  const listed = checkoutOutput(directory, ["worktree", "list", "--porcelain", "-z"], "list-worktrees", GIT_UNKNOWN_OPTION);
  const first = listed?.split("\0", 1)[0];
  return first?.startsWith("worktree ") ? realpath(first.slice("worktree ".length)).catch(() => undefined) : undefined;
}

/**
 * Git's exit for a command line it does not accept. Git before 2.36 knows no `-z` for `worktree list` and exits so: it
 * answered, and setup keeps the workspace there as it did before, rather than stopping on a Git it cannot ask that way.
 */
const GIT_UNKNOWN_OPTION = 129;

/**
 * Only Git's own refusal (or `refused`, an exit by which Git declined this question), or no Git program to ask, lets
 * setup choose the workspace instead of the main checkout.
 */
function checkoutOutput(directory: string, args: readonly string[], question: GitQuestion, refused?: number): string | undefined {
  const result = installedGitResult(directory, args, question);
  if (result === undefined || (refused !== undefined && result.status === refused)) return undefined;
  const answer = locateAnswer(directory, result);
  if (answer.kind === "no-answer") throw new Error(`git ${args.join(" ")}: ${answer.error.ending}`, { cause: answer.error });
  return answer.kind === "placed" ? answer.printed : undefined;
}

/** Git's result for `args`; undefined when no Git program is installed where Rerail looks, so none can name a checkout. */
function installedGitResult(directory: string, args: readonly string[], question: GitQuestion): GitResult | undefined {
  try {
    return runGit(directory, args, { question });
  } catch (error) {
    if (error instanceof GitUnavailableError) return undefined;
    throw error;
  }
}

/** Whether each of `paths` that exists belongs to `uid`, and so does what it links to. */
async function ownedBy(paths: readonly string[], uid: number): Promise<boolean> {
  for (const path of paths) {
    try {
      if ((await lstat(path)).uid !== uid || (await stat(path)).uid !== uid) return false;
    } catch (error) {
      if (!isMissing(error)) throw error;
    }
  }
  return true;
}

async function planClaudeProjectSettings(workspace: string, context: Context): Promise<Plan[]> {
  // Removal already visits every recorded path in addClaudeSettingsPlans and needs no Git lookup.
  if (context.mode === "unregister") return [];
  const workspaceDir = await realpath(resolve(workspace));
  const localDir = await claudeLocalDirectory(workspaceDir, context);
  const localPaths = [...new Set([
    join(localDir, ".claude", "settings.local.json"),
    join(workspaceDir, ".claude", "settings.local.json"),
  ])];
  // Install at the destination first. Including the old path in the plan also keeps the inventory
  // pass from installing there again before the move has run.
  const misplaced = localPaths[1] === undefined ? undefined : await misplacedClaudeStatus(context, localPaths[1], localPaths[0]!);
  const install = await projectStatusLine(context, workspaceDir, misplaced ? [localPaths[0]!] : localPaths);
  if (!misplaced) return install;
  // A shared predecessor may have gone away since the first install.
  const main = install[0] ?? await planClaudeSettings(context, localPaths[0]!);
  return [main, misplaced];
}

/** Move only a recorded, unchanged wrapper. A local predecessor belongs to this worktree. */
async function misplacedClaudeStatus(context: Context, path: string, destination: string): Promise<Plan | undefined> {
  const record = claudeStatusRecord(context, path);
  if (record === undefined || (record.previous !== null && !record.previousInherited)) return undefined;
  const existing = await readJsonFile(path);
  const { statusLine, ...rest } = existing.value;
  if (!installedClaudeStatuses(record, context.platform).some(line => stableJsonText(line) === stableJsonText(statusLine))) return undefined;
  if (await realpath(path) === await resolveWriteTarget(destination)) return undefined;
  return planMutation(context, "claude-code", path, "updated", "remove the misplaced Claude Code status line", () =>
    writeClaudeStatusRegistration(context.home, undefined, async () => {
      if (stableJsonText((await readJsonFile(path)).value) !== stableJsonText(existing.value)) throw new Error(`Settings changed during setup: ${path}`);
      if (Object.keys(rest).length === 0 && (await lstat(path)).isFile()) await unlink(path);
      else await writeTextFile(path, `${JSON.stringify(rest, null, 2)}\n`, existing, false);
    }, path));
}

async function projectStatusLine(context: Context, workspaceDir: string, localPaths: readonly string[]): Promise<Plan[]> {
  // User-local predecessors win; generated inherited wrappers resolve cwd inheritance on every invocation.
  for (const path of localPaths) {
    const existing = await readJsonFile(path);
    if (existing.value.statusLine !== undefined) return [await planClaudeSettings(context, path)];
  }
  if (workspaceDir === await realpath(context.home).catch(() => context.home)) return [];
  const sharedPath = join(workspaceDir, ".claude", "settings.json");
  const shared = settingsStatusLine((await readJsonFile(sharedPath)).value, sharedPath);
  return shared === undefined ? [] : [await planClaudeSettings(context, localPaths[0]!, shared)];
}

/**
 * Rerail's hook for every Cursor event ({@link CURSOR_HOOK_EVENTS}) in the Cursor hooks file at `path`, once Rerail's
 * own older entries are taken out; every other entry, and `version`, stays. Local Cursor reads `~/.cursor/hooks.json`,
 * the default; a Cursor cloud agent reads only its checkout's `.cursor/hooks.json` ({@link registerCursorProjectHooks}),
 * which `place` says how to write.
 */
function planCursor(context: Context, path = join(context.home, ".cursor", "hooks.json"), place?: JsonFilePlace): Promise<Plan> {
  const command = context.platform === "win32"
    ? cursorPowershellHookCommand(context, ENTRY_POINTS.cursorHook)
    : hookCommand(context, ENTRY_POINTS.cursorHook);
  const detail =
    context.mode === "register"
      ? `register rerail hooks for ${CURSOR_HOOK_EVENTS.length} Cursor events`
      : "remove rerail hooks from Cursor hooks.json";
  return planJsonFile("cursor", path, context, detail, async (value) => {
    const hooks = await stripHookEvents(hooksObject(value, path), context, ENTRY_POINTS.cursorHook, false);
    // Removal changes only what it removes: a file without Rerail's hooks stays as it is, or absent.
    if (context.mode === "unregister") return withHooks(value, hooks);
    for (const event of CURSOR_HOOK_EVENTS) {
      const entries = hooks[event] ?? [];
      if (!Array.isArray(entries))
        throw new Error(`Cannot register rerail hooks: hooks.${event} in ${path} is not an array`);
      hooks[event] = [...entries, { command }];
    }
    return { ...value, version: typeof value.version === "number" ? value.version : 1, hooks };
  }, place);
}

/** What {@link registerCursorProjectHooks} writes from: this install's package root and recorded node, and the checkout. */
export interface CursorProjectHooksOptions {
  /** Installed package root containing package.json, dist/ and hooks/. */
  root: string;
  /** The checkout's top folder: Cursor runs project hooks from there, and reads `.cursor/hooks.json` there. */
  checkout: string;
  nodePath?: string;
}

/**
 * Writes Rerail's Cursor hooks into the checkout's own `.cursor/hooks.json`, for a Cursor cloud agent: it loads project
 * hooks only, never `~/.cursor/hooks.json` (docs/cursor-cloud-agents-prd.md, R1). The entries and how they merge are
 * local Cursor's ({@link planCursor}): this install's absolute node and hook script, Rerail's older entries replaced,
 * every other entry kept. The file is meant for the VM alone and kept out of Git there, so the absolute paths are this
 * machine's. A file that already holds them is not written, so a second run leaves it byte for byte as it was.
 */
export async function registerCursorProjectHooks(options: CursorProjectHooksOptions): Promise<RegistrationChange> {
  const checkout = resolve(options.checkout);
  const context = newContext({ root: options.root, ...(options.nodePath === undefined ? {} : { nodePath: options.nodePath }) }, "register");
  const plan = await planCursor(context, join(checkout, ".cursor", "hooks.json"), { container: checkout, label: "checkout", backup: false });
  await plan.apply?.();
  return plan.change;
}

/** One project command file {@link registerCursorProjectCommands} inspected: its change, and whether Rerail owns it. */
export interface CursorProjectCommandResult {
  readonly name: string;
  /** Relative path from the checkout root, using POSIX slashes as Git expects (`.cursor/commands/<name>.md`). */
  readonly relativePath: string;
  readonly change: RegistrationChange;
  /** True when the file on disk belongs to Rerail (created, updated, or already in place); false when user-owned or removed. */
  readonly managed: boolean;
  /** True when an earlier version's retired Rerail command file was deleted and may need skip-worktree if tracked. */
  readonly removed?: true;
}

/**
 * Writes Rerail's Cursor `/rerail-*` command files into the checkout's own `.cursor/commands/`, for a Cursor cloud
 * agent: it loads project commands from the checkout rather than `~/.cursor/commands/` (docs/cursor-cloud-agents-prd.md,
 * R1). The command set and content match local Cursor ({@link planPromptCommand}), with this VM's node and Rerail
 * install. A command file not written by Rerail is left untouched with no backup file, so a repository's own command
 * stays as it is and `git status` stays clean. Any retired Rerail command file written by an earlier version is removed
 * through {@link planPromptCommandRemoval}.
 */
export async function registerCursorProjectCommands(options: CursorProjectHooksOptions): Promise<CursorProjectCommandResult[]> {
  const checkout = resolve(options.checkout);
  const context = newContext({ root: options.root, ...(options.nodePath === undefined ? {} : { nodePath: options.nodePath }) }, "register");
  const results: CursorProjectCommandResult[] = [];
  for (const { name } of RERAIL_COMMANDS) {
    const relativePath = `.cursor/commands/${name}.md`;
    const path = join(checkout, ".cursor", "commands", `${name}.md`);
    assertInside(path, checkout, "checkout");
    const existing = await readTextFile(path);
    if (existing.exists && !(await runsPackageCli(context, existing.text))) {
      results.push({
        name, relativePath, managed: false,
        change: { harness: "cursor", path, action: "unchanged", detail: `/${name} command is not Rerail's: left in place` },
      });
      continue;
    }
    const text = commandFileText("cursor", name, commandContext(context));
    if (existing.exists && existing.text === text) {
      results.push({
        name, relativePath, managed: true,
        change: { harness: "cursor", path, action: "unchanged", detail: `/${name} command: already in place` },
      });
      continue;
    }
    await writeTextFile(path, text, existing, false);
    results.push({
      name, relativePath, managed: true,
      change: { harness: "cursor", path, action: writeAction(existing), detail: `register the /${name} command` },
    });
  }
  for (const name of RETIRED_PROMPT_COMMANDS) {
    const relativePath = `.cursor/commands/${name}.md`;
    const path = join(checkout, ".cursor", "commands", `${name}.md`);
    assertInside(path, checkout, "checkout");
    const existing = await readTextFile(path);
    if (!existing.exists) continue;
    const plan = await planPromptCommandRemoval(context, "cursor", name, path, existing);
    if (plan.change.action === "unchanged") continue;
    await plan.apply?.();
    await removeIfEmpty(dirname(path));
    results.push({ name, relativePath, managed: false, removed: true, change: plan.change });
  }
  return results;
}

/**
 * Rerail's own package as a Pi npm source, as Pi's package gallery installs it (`pi install npm:@neralabs/rerail`), at
 * any version, range or tag. Only the core package: a rule pack's `npm:@neralabs/rerail-pack-…` is another package.
 */
function isRerailNpmSource(source: string): boolean {
  const npm = `npm:${RERAIL_PACKAGE_NAME}`;
  return source === npm || source.startsWith(`${npm}@`);
}

/** A Pi `packages` entry's source: the entry itself, or the object form's `source`, which filters what loads. */
function piPackageSource(entry: unknown): string | undefined {
  if (typeof entry === "string") return entry;
  return isObject(entry) && typeof entry.source === "string" ? entry.source : undefined;
}

/**
 * What a Pi package source is to this registration: this install (`own`), Rerail's npm source (`npm`), on registration
 * another install of this package or one that is gone (`other`, `isGoneInstallRoot`: only an absolute path, the shape
 * set-up writes, can be gone), or not Rerail's (undefined).
 */
type PiSourceKind = "own" | "npm" | "other" | undefined;

async function piSourceKind(context: Context, agentDir: string, source: string): Promise<PiSourceKind> {
  if (isRerailNpmSource(source)) return "npm";
  const root = resolve(agentDir, source);
  if (root === context.root) return "own";
  return context.mode === "register" && await isOtherInstall(context, source, root) ? "other" : undefined;
}

/** Whether a Pi package `source` at `root` is another install of this package, or one that is gone (`isGoneInstallRoot`). */
async function isOtherInstall(context: Context, source: string, root: string): Promise<boolean> {
  return await isRerailPackageRoot(context, root) || (isAbsolute(source) && await isGoneInstallRoot(root));
}

/**
 * Whether Pi's settings hold both an entry for `root` and Rerail's npm source, as Pi's package gallery writes it: Pi was
 * connected to `root` and a gallery install came since. Throws when they cannot be read.
 */
export async function piHoldsGalleryBeside(root: string, home: string): Promise<boolean> {
  const agentDir = join(resolve(home), ".pi", "agent");
  const { packages } = (await readJsonFile(join(agentDir, "settings.json"))).value;
  if (!Array.isArray(packages)) return false;
  const sources = packages.map(piPackageSource).filter(source => source !== undefined);
  return sources.some(isRerailNpmSource) && sources.some(source => !isRerailNpmSource(source) && resolve(agentDir, source) === resolve(root));
}

/**
 * Pi loads a package once per identity, and an npm source and a path are two, so registration keeps one Rerail entry,
 * with an object's filters: this install's own, else the first other Rerail entry (Rerail's npm source, another install
 * or one that is gone) with this install as its source, else this install appended. Removal takes out this install's
 * entries, and Rerail's npm source only when this is the managed install (`managed`): the npm source is what Pi's gallery
 * wrote, which set-up swaps for the managed install, so removing a checkout registered with `--root` leaves it alone.
 */
function planPi(context: Context): Promise<Plan> {
  const agentDir = join(context.home, ".pi", "agent");
  const path = join(agentDir, "settings.json");
  let replaced: string | undefined;
  let removed: string[] = [];
  const detail = (): string => {
    if (context.mode === "unregister") return "remove rerail from Pi packages";
    return [
      `register ${context.root} in Pi packages`,
      ...(replaced === undefined ? [] : [`replacing ${replaced}`]),
      ...(removed.length === 0 ? [] : [`removing ${andList(removed)}`]),
    ].join(", ");
  };
  return planJsonFile("pi", path, context, detail, async (value) => {
    const packages = value.packages ?? [];
    if (!Array.isArray(packages))
      throw new Error(`Cannot register rerail package: "packages" in ${path} is not an array`);
    const entries = await piPackageEntries(context, agentDir, packages);
    if (context.mode === "unregister") {
      const kept = entries.filter(({ kind }) => kind === undefined || (kind === "npm" && !context.managed));
      return withPiPackages(value, kept.map(({ entry }) => entry));
    }
    const registered = registeredPiPackages(context.root, entries);
    ({ replaced, removed } = registered);
    return withPiPackages(value, registered.kept);
  });
}

/** A Pi `packages` entry, its source, and what that source is to this registration (`piSourceKind`). */
interface PiPackageEntry {
  entry: unknown;
  source: string | undefined;
  kind: PiSourceKind;
}

async function piPackageEntries(context: Context, agentDir: string, packages: readonly unknown[]): Promise<PiPackageEntry[]> {
  const entries: PiPackageEntry[] = [];
  for (const entry of packages) {
    const source = piPackageSource(entry);
    entries.push({ entry, source, kind: source === undefined ? undefined : await piSourceKind(context, agentDir, source) });
  }
  return entries;
}

/**
 * Pi's packages with `root` in Rerail's one slot: its own entry, else the first other Rerail entry with `root` as its
 * source, else `root` appended. The other Rerail entries go (`removed`); `replaced` is the source the slot held when it
 * was not this install's.
 */
function registeredPiPackages(
  root: string, entries: readonly PiPackageEntry[],
): { kept: unknown[]; replaced: string | undefined; removed: string[] } {
  const ownSlot = entries.findIndex(({ kind }) => kind === "own");
  const slot = ownSlot === -1 ? entries.findIndex(({ kind }) => kind !== undefined) : ownSlot;
  const kept: unknown[] = [];
  const removed: string[] = [];
  entries.forEach(({ entry, source, kind }, index) => {
    if (kind === undefined) kept.push(entry);
    else if (index === slot) kept.push(isObject(entry) ? { ...entry, source: root } : root);
    else if (kind !== "own" && source !== undefined) removed.push(source);
  });
  if (slot === -1) return { kept: [...kept, root], replaced: undefined, removed };
  const { kind, source } = entries[slot]!;
  return { kept, replaced: kind === "own" ? undefined : source, removed };
}

/** `value` with `packages` set to `kept`, or without it once Rerail's entries were all it held; an empty list stays. */
function withPiPackages(value: JsonObject, kept: unknown[]): JsonObject {
  const next = { ...value };
  if (kept.length > 0 || (Array.isArray(value.packages) && value.packages.length === 0)) next.packages = kept;
  else delete next.packages;
  return next;
}

const OMP_EXTENSION_NAME = "rerail";

/**
 * Registration replaces another install of this package (identified as hooks are, by its package.json) under any
 * extension name, so one OMP session never loads two copies, and a dangling link to an install that is gone
 * (`isGoneInstallRoot`).
 */
async function planOmpPackageDuplicates(context: Context): Promise<Plan[]> {
  if (context.mode !== "register") return [];
  const directory = join(context.home, ".omp", "agent", "extensions");
  const names = await readdir(directory).catch((error: unknown) => {
    if (isMissing(error)) return [];
    throw error;
  });
  const plans: Plan[] = [];
  for (const name of names) {
    if (name === OMP_EXTENSION_NAME) continue;
    const path = join(directory, name);
    const detail = await otherInstallLink(context, path);
    if (detail !== undefined) plans.push(planMutation(context, "omp", path, "updated", detail, () => unlink(path)));
  }
  return plans;
}

/**
 * Why the extension at `path` goes, when it is a symlink to another install of this package or to an install that is
 * gone (`isGoneInstallRoot`); undefined for anything else, which stays.
 */
async function otherInstallLink(context: Context, path: string): Promise<string | undefined> {
  if (!(await lstat(path)).isSymbolicLink()) return undefined;
  let target: string;
  try {
    target = await realpath(path);
  } catch (error) {
    if (!isAbsent(error)) return undefined;
    const gone = resolve(dirname(path), await readlink(path));
    return await isGoneInstallRoot(gone) ? `remove symlink to an install that is gone at ${gone}` : undefined;
  }
  return await isRerailPackageRoot(context, target) ? `remove symlink to another install at ${target}` : undefined;
}

/** The part of OMP's plugin lockfile that says whether Rerail's plugin install is turned off. */
const ompPluginLock = z.object({ plugins: z.object({ [RERAIL_PACKAGE_NAME]: z.object({ enabled: z.unknown() }) }) });

/**
 * Whether OMP loads its own plugin install of this package (`omp plugin install @neralabs/rerail`, in
 * `~/.omp/plugins/node_modules`) beside the extension link. OMP keys extensions on their real file, so a copy that is not
 * this install loads too and runs Rerail's hooks a second time. Registration tells the person (`OMP_PLUGIN_NOTE`) and
 * removes nothing: OMP uninstalls a plugin through bun, which keeps the plugin folder's package.json, bun's lockfile and
 * OMP's plugin lockfile in step, and those are not set-up's to edit. A copy `omp plugin disable` turned off goes unmentioned.
 */
async function hasOmpPluginCopy(context: Context): Promise<boolean> {
  const plugins = join(context.home, ".omp", "plugins");
  const copy = join(plugins, "node_modules", RERAIL_PACKAGE_NAME);
  if (!(await isRerailPackageRoot(context, copy))) return false;
  if (await realpath(copy) === await realpath(context.root).catch(() => context.root)) return false;
  let lock: unknown;
  try {
    lock = JSON.parse(await readFile(join(plugins, "omp-plugins.lock.json"), "utf8"));
  } catch {
    return true;
  }
  return ompPluginLock.safeParse(lock).data?.plugins[RERAIL_PACKAGE_NAME].enabled !== false;
}

/** The note a registration of OMP carries while OMP's plugin install of Rerail loads too (`hasOmpPluginCopy`). */
export const OMP_PLUGIN_NOTE =
  `OMP also loads Rerail from its plugin install, so two copies run: remove that one with omp plugin uninstall ${RERAIL_PACKAGE_NAME}.`;

/** What is at the path of OMP's extension link: nothing, something that is no symlink, or a symlink and where it leads. */
type OmpExtension = { kind: "missing" } | { kind: "other" } | { kind: "symlink"; target: string };

async function ompExtension(path: string): Promise<OmpExtension> {
  let link: boolean;
  try {
    link = (await lstat(path)).isSymbolicLink();
  } catch (error) {
    if (!isMissing(error)) throw error;
    return { kind: "missing" };
  }
  if (!link) return { kind: "other" };
  return { kind: "symlink", target: await realpath(path).catch(async () => resolve(dirname(path), await readlink(path))) };
}

function unchangedOmp(path: string, detail: string): Plan {
  return { change: { harness: "omp", path, action: "unchanged", detail } };
}

async function planOmp(context: Context): Promise<Plan> {
  const path = join(context.home, ".omp", "agent", "extensions", OMP_EXTENSION_NAME);
  assertInside(path, context.home, "home");
  const extension = await ompExtension(path);
  const canonicalRoot = await realpath(context.root).catch(() => context.root);
  return context.mode === "register"
    ? linkOmpExtension(context, path, extension, canonicalRoot)
    : unlinkOmpExtension(context, path, extension, canonicalRoot);
}

/** Links the extension to this install: a new link, or one repointed from where it leads; anything else is refused. */
function linkOmpExtension(context: Context, path: string, extension: OmpExtension, canonicalRoot: string): Plan {
  if (extension.kind === "other") throw new Error(`Refusing to replace ${path}: it exists and is not a symlink`);
  const repoint = extension.kind === "symlink";
  if (repoint && extension.target === canonicalRoot) return unchangedOmp(path, `symlink to ${context.root}: already in place`);
  const detail = repoint ? `repoint symlink from ${extension.target} to ${context.root}` : `symlink to ${context.root}`;
  return planMutation(context, "omp", path, repoint ? "updated" : "created", detail, async () => {
    await mkdir(dirname(path), { recursive: true });
    if (repoint) await unlink(path);
    await symlink(context.root, path, context.platform === "win32" ? "junction" : undefined);
  });
}

/** Removes the extension link when it leads to this install; anything else stays. */
function unlinkOmpExtension(context: Context, path: string, extension: OmpExtension, canonicalRoot: string): Plan {
  if (extension.kind === "missing") return unchangedOmp(path, "no symlink: nothing to remove");
  if (extension.kind === "other") return unchangedOmp(path, "not a symlink: left in place");
  if (extension.target !== canonicalRoot) return unchangedOmp(path, `symlink points at ${extension.target}: left in place`);
  // The extensions folder goes too once it is empty: registration made it for the link when OMP had none.
  return planMutation(context, "omp", path, "updated", `remove symlink to ${context.root}`, async () => {
    await unlink(path);
    await removeIfEmpty(dirname(path));
  });
}

/** The immutable stdio bridge selects the checkout-local MCP endpoint from its launch cwd. */
export const RERAIL_MCP_SERVER_NAME = "rerail";

/**
 * A bridge entry another install of this package wrote, or one that is gone (`isReplaceableScript`), under any server
 * name. Only the shape setup writes counts, `<node> <root>/dist/cli/cli.js mcp-bridge` (`ENTRY_POINTS.cli`), so a gone
 * entry of another tool (an `npx` command, or a script outside `dist/cli/`) stays.
 */
/** The bridge entry set-up writes: `<node> <root>/dist/cli/cli.js mcp-bridge`. */
const mcpBridgeEntry = z.object({ command: z.string(), args: z.tuple([z.string(), z.literal("mcp-bridge")]) });
/** An MCP server entry with a list of arguments, the first of which names a bridge's script. */
const mcpServerArgs = z.object({ args: z.array(z.unknown()) });

async function isPackageMcpBridge(context: Context, server: unknown): Promise<boolean> {
  const bridge = mcpBridgeEntry.safeParse(server);
  if (!bridge.success) return false;
  const [script] = bridge.data.args;
  return isAbsolute(script) && isNodeExecutable(bridge.data.command) && await isReplaceableScript(context, script, ENTRY_POINTS.cli);
}

/** `servers` without the bridges another install of this package wrote, or one that is gone (`isPackageMcpBridge`). */
async function withoutPackageMcpBridges(context: Context, servers: JsonObject): Promise<JsonObject> {
  const kept: JsonObject = {};
  for (const [name, server] of Object.entries(servers)) {
    if (!(await isPackageMcpBridge(context, server))) kept[name] = server;
  }
  return kept;
}

function planOmpMcp(context: Context): Promise<Plan> {
  const path = join(context.home, ".omp", "agent", "mcp.json");
  const detail =
    context.mode === "register"
      ? `register the ${RERAIL_MCP_SERVER_NAME} MCP bridge`
      : `remove the ${RERAIL_MCP_SERVER_NAME} MCP bridge`;
  return planJsonFile("omp", path, context, detail, async (value) => {
    const servers = value.mcpServers === undefined ? {} : value.mcpServers;
    if (!isObject(servers))
      throw new Error(`Cannot register rerail MCP server: "mcpServers" in ${path} is not an object`);
    const { [RERAIL_MCP_SERVER_NAME]: previous, ...others } = servers;
    if (context.mode === "register") {
      const bridge = { command: context.nodePath, args: [join(context.root, ENTRY_POINTS.cli), "mcp-bridge"] };
      return { ...value, mcpServers: { ...await withoutPackageMcpBridges(context, others), [RERAIL_MCP_SERVER_NAME]: bridge } };
    }
    // Removal takes out only this installation's bridge: a `rerail` entry naming another install or checkout stays.
    const ours = mcpServerArgs.safeParse(previous).data?.args[0] === join(context.root, ENTRY_POINTS.cli);
    return ours ? { ...value, mcpServers: others } : value;
  });
}

function codexSkillPath(context: Context, name: string): string {
  const path = join(context.home, ".codex", "skills", name, "SKILL.md");
  assertInside(path, context.home, "home");
  return path;
}

/** Removes a Codex skill only when Rerail wrote it (`runsPackageCli`); a skill someone else owns stays. */
async function planCodexSkillRemoval(context: Context, name: string, path: string, existing: TextFile): Promise<Plan> {
  if (!existing.text.includes(MANAGED_SKILL_MARKER) || !(await runsPackageCli(context, existing.text))) {
    return { change: { harness: "codex", path, action: "unchanged", detail: `no $${name} skill from this Rerail installation to remove` } };
  }
  // The skill's folder is named for it, so it goes with the skill once nothing else is in it, and so does
  // `skills/` once Rerail's were all it held.
  return planMutation(context, "codex", path, "updated", `remove the $${name} skill`, async () => {
    await unlink(path);
    await removeIfEmpty(dirname(path));
    await removeIfEmpty(dirname(dirname(path)));
  });
}

async function planCodexSkill(context: Context, name: RerailCommandName): Promise<Plan> {
  const path = codexSkillPath(context, name);
  const existing = await readTextFile(path);
  if (existing.exists && !existing.text.includes(MANAGED_SKILL_MARKER)) {
    return { change: { harness: "codex", path, action: "unchanged", detail: `user-owned $${name} skill: left in place` } };
  }
  if (context.mode === "unregister") return planCodexSkillRemoval(context, name, path, existing);
  const text = commandFileText("codex", name, commandContext(context));
  if (existing.text === text) return { change: { harness: "codex", path, action: "unchanged", detail: `$${name} skill: already in place` } };
  // Only a skill carrying Rerail's marker gets here: Rerail generated it, so it is not backed up.
  return planMutation(context, "codex", path, writeAction(existing), `register the $${name} skill`,
    () => writeTextFile(path, text, existing, false));
}

function promptCommandPath(context: Context, harness: PromptCommandHarness, name: string): string {
  const path = join(context.home, CONFIG_DIRS[harness], "commands", `${name}.md`);
  assertInside(path, context.home, "home");
  return path;
}

/** The end of a path to `executable` on `platform`, escaped for a RegExp. */
function scriptTail(executable: string, platform: NodeJS.Platform): string {
  const paths = pathsOf(platform);
  return `${paths.sep}${paths.normalize(executable)}`.replace(/[.*+?^${}()|[\]\\]/gu, "\\$&");
}

/**
 * The paths ending in `executable` that `text` names in POSIX single quotes (`shellWord("posix", …)`), unquoted: the
 * form Claude Code's command files take on Windows. A match ends at `executable` and its closing quote, so an apostrophe
 * in the instructions' prose never pairs with the quote around a path.
 */
function posixQuotedScripts(text: string, executable: string, platform: NodeJS.Platform): string[] {
  return [...text.matchAll(new RegExp(String.raw`'((?:[^']|'\\'')*${scriptTail(executable, platform)})'`, "gu"))]
    .map(match => match[1]!.replaceAll(String.raw`'\''`, "'"));
}

/**
 * The paths ending in `executable` that `text` names as PowerShell literals (`powershellLiteral`), unquoted: the form
 * Codex's and Cursor's command files take on Windows, each quote in the path written twice. A literal starts a word, so
 * the quotes of a POSIX-quoted `'` never open one, and it ends at `executable` as in `posixQuotedScripts`.
 */
function powershellQuotedScripts(text: string, executable: string, platform: NodeJS.Platform): string[] {
  const literal = String.raw`(?<![^\s(])'((?:[^'\u2018-\u201B]|(['\u2018-\u201B])\2)*${scriptTail(executable, platform)})'`;
  return [...text.matchAll(new RegExp(literal, "gu"))].map(match => match[1]!.replace(/(['\u2018-\u201B])\1/gu, "$1"));
}

/** Whether `text` names `script` as it is, in POSIX single quotes or as a PowerShell literal: each form a file takes. */
function namesScript(text: string, script: string): boolean {
  return [script, shellWord("posix", script), powershellLiteral(script)].some(form => text.includes(form));
}

/** The `words` that are this package's CLI under an install root registration knows (`registeredRoot`). */
function registeredScripts(words: readonly string[], platform: NodeJS.Platform): Set<string> {
  return new Set(words.filter(word => pathsOf(platform).isAbsolute(word) && registeredRoot(word, ENTRY_POINTS.cli, platform) !== undefined));
}

/**
 * Whether a command file or skill runs this installation's CLI or, on registration, that of another install of this
 * package or of one that is gone, recognized as hooks are (`isReplaceableScript`): an earlier version wrote its files
 * under its own install root. A generated file names exactly one `<root>/dist/cli/cli.js` (`ENTRY_POINTS.cli`), as a
 * hook word (`hookWord`) or, in the command files on Windows, in POSIX single quotes (Claude Code's) or for PowerShell
 * (Codex's and Cursor's): as a literal, or bare where PowerShell reads the path as one word (`shellWord`), as it does
 * `C:\Users\me\.rerail\versions\0.2.0\dist\cli\cli.js`. Without the bare form every update backed up each of those files
 * as someone else's and left the retired ones in place.
 */
async function runsPackageCli(context: Context, text: string): Promise<boolean> {
  if (namesScript(text, hookScript(context, ENTRY_POINTS.cli))) return true;
  if (context.mode === "unregister") return false;
  const windows = context.platform === "win32";
  const words = shellWords(text, windows).map(word => unquoteShellWord(word, windows));
  const quoted = windows
    ? [
      ...posixQuotedScripts(text, ENTRY_POINTS.cli, context.platform),
      ...powershellQuotedScripts(text, ENTRY_POINTS.cli, context.platform),
      // A word ends at a space, or at the backtick around inline code.
      ...text.split(/[\s`]+/u).filter(word => POWERSHELL_SAFE.test(word)),
    ]
    : [];
  const scripts = registeredScripts([...words, ...quoted], context.platform);
  const [script] = scripts;
  return scripts.size === 1 && await isReplaceableScript(context, script!, ENTRY_POINTS.cli);
}

/** Removes a prompt command only when it runs this package's CLI (`runsPackageCli`); anyone else's file is left in place. */
async function planPromptCommandRemoval(
  context: Context, harness: PromptCommandHarness, name: string, path: string, existing: TextFile,
): Promise<Plan> {
  if (!existing.exists) return { change: { harness, path, action: "unchanged", detail: `no /${name} command: nothing to remove` } };
  if (!(await runsPackageCli(context, existing.text)))
    return { change: { harness, path, action: "unchanged", detail: `/${name} command is not Rerail's: left in place` } };
  return planMutation(context, harness, path, "updated", `remove the /${name} command`, () => unlink(path));
}

/** Prompt commands share root ownership checks, atomic installation, and conservative removal. */
async function planPromptCommand(context: Context, harness: PromptCommandHarness, name: RerailCommandName): Promise<Plan> {
  const path = promptCommandPath(context, harness, name);
  const existing = await readTextFile(path);
  if (context.mode === "unregister") return planPromptCommandRemoval(context, harness, name, path, existing);
  const text = commandFileText(harness, name, commandContext(context));
  if (existing.exists && existing.text === text) return { change: { harness, path, action: "unchanged", detail: `/${name} command: already in place` } };
  // A command file of this package (`runsPackageCli`) is generated whole; anyone else's is backed up before it goes.
  const backup = existing.exists && !(await runsPackageCli(context, existing.text));
  return planMutation(context, harness, path, writeAction(existing), `register the /${name} command`,
    () => writeTextFile(path, text, existing, backup));
}

/** How one coding agent takes Rerail's commands: Codex as skills, Claude Code and Cursor as prompt command files. */
interface AgentCommandFiles {
  plan: (context: Context, name: RerailCommandName) => Promise<Plan>;
  /** The names earlier versions installed and this one no longer does. */
  retired: readonly string[];
  path: (context: Context, name: string) => string;
  planRemoval: (context: Context, name: string, path: string, existing: TextFile) => Promise<Plan>;
}

function agentCommandFiles(harness: PromptCommandHarness | "codex"): AgentCommandFiles {
  if (harness === "codex") {
    return { plan: planCodexSkill, retired: RETIRED_CODEX_SKILLS, path: codexSkillPath, planRemoval: planCodexSkillRemoval };
  }
  return {
    plan: (context, name) => planPromptCommand(context, harness, name),
    retired: RETIRED_PROMPT_COMMANDS,
    path: (context, name) => promptCommandPath(context, harness, name),
    planRemoval: (context, name, path, existing) => planPromptCommandRemoval(context, harness, name, path, existing),
  };
}

/** The Rerail commands of one coding agent, plus removal of the ones earlier versions installed. */
async function planAgentCommands(context: Context, harness: PromptCommandHarness | "codex"): Promise<Plan[]> {
  const files = agentCommandFiles(harness);
  const plans: Plan[] = [];
  for (const { name } of RERAIL_COMMANDS) plans.push(await files.plan(context, name));
  // A retired file of this installation goes in either mode, and on registration one of another install of this package
  // or of one that is gone; absent or foreign files produce no plan at all.
  for (const name of files.retired) {
    const path = files.path(context, name);
    const existing = await readTextFile(path);
    if (!existing.exists) continue;
    const plan = await files.planRemoval(context, name, path, existing);
    if (plan.change.action !== "unchanged") plans.push(plan);
  }
  return plans;
}

function planHarness(harness: Harness, context: Context): Promise<Plan> {
  switch (harness) {
    case "omp":
      return planOmp(context);
    case "pi":
      return planPi(context);
    case "claude-code":
      return planClaudeSettings(context);
    case "codex":
      return planGroupedHooks(
        harness,
        join(context.home, ".codex", "hooks.json"),
        context,
        CODEX_HOOK_EVENTS,
        CODEX_TOOL_EVENTS,
        ENTRY_POINTS.codexHook,
        "Codex",
      );
    case "cursor":
      return planCursor(context);
  }
}

/** Harnesses whose user config directory exists under `home`. */
export function detectHarnesses(home: string = homedir()): Harness[] {
  const base = resolve(home);
  return HARNESSES.filter((harness) => existsSync(join(base, CONFIG_DIRS[harness])));
}

/**
 * How long set-up waits for `cmd.exe /d /c exit 0` to end before it ends that cmd.exe, which then reads as one that
 * runs no command. It bounds a start that never ends: Windows runs the program an Image File Execution Options
 * `Debugger` value names for cmd.exe in its place, with cmd's command line, and that program may never exit.
 */
const CMD_RUN_LIMIT_MS = 10_000;

/**
 * Whether cmd.exe at `path` runs a command: `cmd.exe /d /c exit 0`, started as Claude Code starts an exec-form hook,
 * ends with exit 0 within `limitMs`. A file there is not enough. The `DisableCMD` policy at 1 leaves it in place, and
 * cmd then writes "The command prompt has been disabled by your administrator." and ends with exit 255 for every
 * command; an AppLocker or WDAC rule refuses to start it. Only set-up asks it, before it writes a hook entry
 * (`hookExecEntry`).
 */
export function cmdRunsCommands(path: string, limitMs = CMD_RUN_LIMIT_MS): Promise<boolean> {
  return new Promise(resolve => {
    try {
      const cmd = spawn(path, ["/d", "/c", "exit", "0"], { stdio: "ignore" });
      // Not spawn's `timeout`, whose timer only 'exit' clears: a start that fails sends 'error' alone, and that timer
      // would hold the process open for its whole length. This one is cleared on both: it runs only while cmd.exe does.
      const limit = setTimeout(() => cmd.kill(), limitMs);
      cmd.once("error", () => {
        clearTimeout(limit);
        resolve(false);
      });
      cmd.once("exit", code => {
        clearTimeout(limit);
        resolve(code === 0);
      });
    } catch {
      // The helper refuses a path that is not full, and spawn throws on arguments it cannot pass: no cmd.exe to start.
      resolve(false);
    }
  });
}

function newContext(options: RegistrationOptions, mode: Mode): Context {
  const root = resolve(options.root);
  return {
    mode,
    root,
    managed: options.managed ?? root === join(defaultRerailHome(), CURRENT_LINK),
    packageRoots: new Map(),
    home: resolve(options.home ?? homedir()),
    nodePath: options.nodePath ?? pinnedNodePath(),
    dryRun: options.dryRun === true,
    platform: options.platform ?? process.platform,
    keepHookCommand: options.keepHookCommand === true,
    cmdRuns: options.cmdRuns ?? cmdRunsCommands,
    nodeHookFallback: false,
  };
}

/** Whether OMP loads its own plugin install of Rerail beside `root` (`hasOmpPluginCopy`). Changes nothing. */
export function loadsOmpPluginCopy(root: string, home: string): Promise<boolean> {
  return hasOmpPluginCopy(newContext({ root, home }, "register"));
}

/** The plan for a harness that was not selected. */
function skippedPlan(harness: Harness, home: string, options: RegistrationOptions): Plan {
  return {
    change: {
      harness,
      path: join(home, CONFIG_DIRS[harness]),
      action: "skipped",
      detail: options.harnesses === undefined ? "config directory not found" : "not selected",
    },
  };
}

/** Whether the status line at `path` is Rerail's to rewrite: removal takes out what a registration added, and a registration only follows itself. */
async function statusLineFollowsRegistration(home: string, path: string, mode: Mode): Promise<boolean> {
  const registration = readClaudeStatusRegistration(home, path);
  const statusLine = (await readJsonFile(path)).value.statusLine;
  return mode === "unregister" || (isClaudeStatusLine(statusLine) && statusLine.command === registration?.installedCommand);
}

async function addClaudeSettingsPlans(context: Context, workspaceDir: string | undefined, plans: Plan[]): Promise<void> {
  if (workspaceDir !== undefined) plans.push(...await planClaudeProjectSettings(workspaceDir, context));
  for (const path of readClaudeStatusSettingsPaths(context.home)) {
    if (plans.some(plan => plan.change.path === path)) continue;
    if (await statusLineFollowsRegistration(context.home, path, context.mode)) plans.push(await planClaudeSettings(context, path));
  }
}

/** Every plan for a selected harness, added to `plans`: the plans so far say which Claude settings files are already handled. */
async function addHarnessPlans(harness: Harness, context: Context, workspaceDir: string | undefined, plans: Plan[]): Promise<void> {
  plans.push(await planHarness(harness, context));
  switch (harness) {
    case "omp":
      plans.push(await planOmpMcp(context), ...await planOmpPackageDuplicates(context));
      break;
    case "claude-code":
      await addClaudeSettingsPlans(context, workspaceDir, plans);
      plans.push(...await planAgentCommands(context, harness));
      break;
    case "cursor":
      plans.push(...await planCursorCli(context));
      plans.push(...await planAgentCommands(context, harness));
      break;
    case "codex":
      plans.push(...await planAgentCommands(context, harness));
      break;
    default:
      break;
  }
}

/** What a registration has to tell the person. */
async function registrationNotes(changes: readonly RegistrationChange[], context: Context, selected: ReadonlySet<Harness>): Promise<string[]> {
  const notes: string[] = [];
  const wrote = (change: RegistrationChange): boolean => change.action === "created" || change.action === "updated";
  if (changes.some(wrote)) {
    notes.push(HARNESS_RESTART_NOTE);
  }
  // Codex asks to trust a hook again only when its command changes.
  const codexHooks = join(context.home, ".codex", "hooks.json");
  if (context.mode === "register" && changes.some(change => change.path === codexHooks && wrote(change))) {
    notes.push(CODEX_TRUST_NOTE);
  }
  if (context.nodeHookFallback) notes.push(NODE_HOOK_FALLBACK_NOTE);
  if (await ompPluginCopyMatters(context, selected)) notes.push(OMP_PLUGIN_NOTE);
  return notes;
}

/** A dry run's caller (a status check) reads no note, so it skips looking in OMP's plugin folder. */
async function ompPluginCopyMatters(context: Context, selected: ReadonlySet<Harness>): Promise<boolean> {
  return context.mode === "register" && !context.dryRun && selected.has("omp") && await hasOmpPluginCopy(context);
}

async function run(options: RegistrationOptions, mode: Mode): Promise<RegistrationReport> {
  const context = newContext(options, mode);
  const { home } = context;
  const selected = new Set(options.harnesses ?? detectHarnesses(home));
  const plans: Plan[] = [];

  // Plan every harness before touching anything so a malformed config aborts with nothing written.
  for (const harness of HARNESSES) {
    if (selected.has(harness)) await addHarnessPlans(harness, context, options.workspaceDir, plans);
    else plans.push(skippedPlan(harness, home, options));
  }
  for (const plan of plans) await plan.apply?.();
  const changes = plans.map((plan) => plan.change);
  return { changes, notes: await registrationNotes(changes, context, selected) };
}

/**
 * The note any registration that changed a coding agent's hooks or commands carries: open sessions do not reload
 * hooks or commands written after they started.
 */
export const HARNESS_RESTART_NOTE = "Harness sessions pick up registration changes when they next start.";

/**
 * The note a registration that wrote Codex's hooks carries: Codex runs no hook the person has not trusted, and the
 * Codex app asks nothing about it in the chat.
 */
export const CODEX_TRUST_NOTE = "Codex only runs trusted hooks: trust the rerail hooks in the Codex app's Settings > Hooks, or with /hooks in the Codex CLI.";

/**
 * The note of a registration that started cmd.exe and saw it run no command, so it wrote Claude Code's hooks to start
 * with `node` (`hookExecEntry`). A later set-up starts cmd.exe again; set-up run again in a set-up repository connects
 * only coding agents found since, so the note names the refresh, which registers every connected one.
 */
export const NODE_HOOK_FALLBACK_NOTE =
  "Claude Code: cmd.exe could not run a test command, so Rerail's hooks start with the node Claude Code's PATH finds. "
  + "Where that is not the Node Rerail recorded, each hook event starts a second Node. "
  + "Run rerail install --refresh to try cmd.exe again.";

export function registerHarnesses(options: RegistrationOptions): Promise<RegistrationReport> {
  return run(options, "register");
}

export function unregisterHarnesses(options: RegistrationOptions): Promise<RegistrationReport> {
  return run(options, "unregister");
}
