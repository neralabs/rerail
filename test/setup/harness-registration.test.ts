import { execFile, spawnSync } from "node:child_process";
import { afterEach, describe, expect, it, vi } from "vitest";
import { copyFile, lstat, mkdir, mkdtemp, readdir, readFile, readlink, realpath, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join, win32 } from "node:path";
import { promisify } from "node:util";
import { build } from "esbuild";
import ignore from "ignore";
import { sql } from "drizzle-orm";
import { commandLine, ENTRY_POINTS, openSqliteDatabase, shellWord, STATUS_LINES_FOLDER } from "../../src/engine/index.js";
import {
  CURSOR_HOOK_EVENTS,
  HARNESSES,
  NODE_HOOK_FALLBACK_NOTE,
  cmdRunsCommands,
  detectHarnesses,
  registerHarnesses,
  unregisterHarnesses,
  type Harness,
  type RegistrationChange,
  type RegistrationOptions,
} from "../../src/setup/harness-registration.js";
import {
  claudeStatusDatabasePath,
  readClaudeStatusCommand,
  readClaudeStatusRegistration,
  writeClaudeStatusRegistration,
  type ClaudeStatusLine,
} from "../../src/setup/claude-status-store.js";
import { MANAGED_SKILL_MARKER, RERAIL_COMMANDS, readRepoQuestion, renderQuestion } from "../../src/harness/index.js";
import { runInstallCommand, setupAnswerCommand } from "../../src/cli/index.js";
import { ManagedUpdater } from "../../src/setup/updater.js";
import { pinnedNodePath } from "../../src/engine/index.js";
import { stubUserHome } from "../support/user-home.js";
import { linkFolder, symlinkOrSkip } from "../support/platform/links.js";
import { removeFolder } from "../support/platform/remove-folder.js";

const temporaryDirectories: string[] = [];
afterEach(async () => {
  vi.useRealTimers();
  vi.restoreAllMocks();
  vi.unstubAllEnvs();
  await Promise.all(temporaryDirectories.splice(0).map((path) => removeFolder(path)));
});

interface Fixture {
  home: string;
  root: string;
  nodePath: string;
}

async function fixture(): Promise<Fixture> {
  const base = await mkdtemp(join(tmpdir(), "rerail-registration-"));
  temporaryDirectories.push(base);
  const root = join(base, "node_modules", "@neralabs", "rerail");
  await mkdir(join(root, "dist"), { recursive: true });
  await writeFile(join(root, "package.json"), JSON.stringify({ name: "@neralabs/rerail", version: "1.0.0" }));
  const home = join(base, "home");
  await mkdir(home);
  return { home, root, nodePath: "/opt/node/bin/node" };
}

/** Another install's package root beside `home`: `dist/` and a package.json named `name`, this package's own by default. */
async function packageInstall(options: Fixture, directory: string, name?: string): Promise<string> {
  const root = join(dirname(options.home), directory, "current");
  await mkdir(join(root, "dist"), { recursive: true });
  const own = JSON.parse(await readFile(join(options.root, "package.json"), "utf8")) as { name: string };
  await writeFile(join(root, "package.json"), JSON.stringify({ name: name ?? own.name, version: "0.1.0" }));
  return root;
}

async function seed(path: string, value: unknown): Promise<string> {
  const text = `${JSON.stringify(value, null, 2)}\n`;
  await mkdir(dirname(path), { recursive: true });
  await writeFile(path, text);
  return text;
}

async function readJson(path: string): Promise<Record<string, unknown>> {
  return JSON.parse(await readFile(path, "utf8")) as Record<string, unknown>;
}

/**
 * Why a test of what set-up writes off Windows skips there: it checks the sh command forms, Claude Code's sandbox, the
 * Cursor CLI's denies or the main checkout's local settings. On Windows set-up writes PowerShell and cmd forms, no
 * sandbox and no Cursor CLI denies, and keeps local settings in the session folder; the tests that pass
 * `platform: "win32"` check what it writes there.
 */
const POSIX_SETUP = "checks what set-up writes off Windows; the tests passing platform win32 check the Windows forms";
const WINDOWS = process.platform === "win32";

/** The registered hook line: the recorded node, with node from PATH as the fallback once it is gone. */
function hookLine(nodePath: string, root: string, executable: string): string {
  return `sh -c 'if [ -x "$0" ]; then exec "$0" "$1"; fi; exec node "$1"' ${nodePath} ${join(root, "dist", executable)}`;
}

/** The registered status line where the person had none: the shell Claude Code starts reads Rerail's status script. */
function statusCommand(root: string): string {
  return `. ${join(root, "dist", "hosts", "claude", "claude-status.sh")}`;
}

/** Where a status line of the person's own runs first: node, the Node status script and a project's settings path, handed to the status script. */
function composedStatusCommand(nodePath: string, root: string, settingsPath?: string): string {
  const words = [nodePath, join(root, "dist", "hosts", "claude", "claude-status.js"), ...settingsPath === undefined ? [] : [settingsPath]];
  return `set -- ${words.join(" ")}; ${statusCommand(root)}`;
}

/** The status line versions before the status script registered, which Windows still gets: node behind the fallback. */
function legacyStatusCommand(nodePath: string, root: string, settingsPath?: string): string {
  const command = `sh -c 'if [ -x "$0" ]; then exec "$0" "$@"; fi; exec node "$@"' ${nodePath} ${join(root, "dist", "hosts", "claude", "claude-status.js")}`;
  return settingsPath === undefined ? command : `${command} ${settingsPath}`;
}

async function backups(path: string): Promise<string[]> {
  const name = path.slice(dirname(path).length + 1);
  return (await readdir(dirname(path))).filter((entry) => entry.startsWith(`${name}.`) && entry.endsWith(".bak"));
}

async function claudeFixture(settings?: unknown) {
  const options = { ...await fixture(), harnesses: ["claude-code"] as const };
  const path = join(options.home, ".claude", "settings.json");
  const original = settings === undefined ? undefined : await seed(path, settings);
  return { options, path, original };
}

const git = promisify(execFile);

async function worktreeFixture() {
  const { options, path: globalPath } = await claudeFixture();
  const base = await realpath(dirname(options.home));
  const main = join(base, "main");
  const workspaceDir = join(base, "worktree");
  await mkdir(main);
  await git("git", ["init", "-q", main]);
  await git("git", ["-c", "user.name=Rerail Test", "-c", "user.email=rerail@example.invalid", "commit", "--allow-empty", "-qm", "initial"], { cwd: main });
  await git("git", ["worktree", "add", "--detach", workspaceDir], { cwd: main });
  return {
    options: { ...options, main, workspaceDir },
    globalPath,
    rootPath: join(main, ".claude", "settings.local.json"),
    cwdPath: join(workspaceDir, ".claude", "settings.local.json"),
    sharedPath: join(workspaceDir, ".claude", "settings.json"),
    mainSharedPath: join(main, ".claude", "settings.json"),
  };
}

function change(changes: readonly RegistrationChange[], harness: Harness, suffix: string): RegistrationChange {
  const found = changes.find((entry) => entry.harness === harness && entry.path.endsWith(suffix));
  if (found === undefined) throw new Error(`no change for ${harness} ${suffix}`);
  return found;
}

describe("detectHarnesses", () => {
  it("reports harnesses whose config directory exists, in canonical order", async () => {
    const { home } = await fixture();
    expect(detectHarnesses(home)).toEqual([]);
    await mkdir(join(home, ".cursor"));
    await mkdir(join(home, ".claude"));
    await mkdir(join(home, ".pi", "agent"), { recursive: true });
    await mkdir(join(home, ".omp"));
    expect(detectHarnesses(home)).toEqual(["pi", "claude-code", "cursor"]);
  });

  it("registers only detected harnesses and reports the rest as skipped", async ({ skip }) => {
    skip(WINDOWS, POSIX_SETUP);
    const { home, root, nodePath } = await fixture();
    await mkdir(join(home, ".codex"));
    const report = await registerHarnesses({ root, home, nodePath });
    expect(report.changes.map((entry) => [entry.harness, entry.action])).toEqual([
      ["omp", "skipped"],
      ["pi", "skipped"],
      ["claude-code", "skipped"],
      ["codex", "created"],
      ...RERAIL_COMMANDS.map(() => ["codex", "created"]),
      ["cursor", "skipped"],
    ]);
    expect(report.notes.some((note) => note.includes("/hooks"))).toBe(true);
    const hooks = (await readJson(join(home, ".codex", "hooks.json"))).hooks as Record<string, unknown[]>;
    expect(Object.keys(hooks)).toEqual(["SessionStart", "UserPromptSubmit", "PreToolUse", "PostToolUse", "Stop"]);
    expect(hooks.PreToolUse).toEqual([
      { hooks: [{ type: "command", command: hookLine(nodePath, root, "hosts/codex/codex-hook.js") }] },
    ]);
    expect(hooks.PostToolUse).toEqual([
      { matcher: "", hooks: [{ type: "command", command: hookLine(nodePath, root, "hosts/codex/codex-hook.js") }] },
    ]);
  });

  it("runs the recorded node first and falls back to node on PATH when it is gone", async ({ skip }) => {
    skip(WINDOWS, POSIX_SETUP);
    const { home, root, nodePath } = await fixture();
    await mkdir(join(home, ".codex"));
    await registerHarnesses({ root, home, nodePath, harnesses: ["codex"] });
    const hooks = (await readJson(join(home, ".codex", "hooks.json"))).hooks as Record<
      string,
      Array<{ hooks: Array<{ command: string }> }>
    >;
    const command = hooks.SessionStart?.[0]?.hooks[0]?.command;
    const hookPath = join(root, "dist", "hosts", "codex", "codex-hook.js");
    // The test guards the first exec, so a hook that exits non-zero is never run twice.
    expect(command).toBe(`sh -c 'if [ -x "$0" ]; then exec "$0" "$1"; fi; exec node "$1"' ${nodePath} ${hookPath}`);
    // Unregister still finds the line: it carries the <root>/dist/ marker.
    expect(command).toContain(`${join(root, "dist")}/`);
  });

  it("registers Codex's Windows hook as a PowerShell command with spaces, quotes and accents kept literal", async () => {
    const { home } = await fixture();
    // A profile folder with a space, an apostrophe, a typographic quote PowerShell also ends a string at, and accents.
    const profile = join(dirname(home), "José O'Brien ‘García’ $x %y%");
    const root = join(profile, ".rerail", "current");
    await mkdir(join(root, "dist"), { recursive: true });
    await writeFile(join(root, "package.json"), JSON.stringify({ name: "@neralabs/rerail", version: "1.0.0" }));
    const nodePath = String.raw`C:\Users\José O'Brien\AppData\Local\nvm\v24.9.0\node.exe`;
    const path = join(home, ".codex", "hooks.json");
    const hookPath = win32.join(root, "dist", "hosts", "codex", "codex-hook.js");
    // The `cmd` form earlier set-ups wrote, `%` doubled for cmd; registering replaces it.
    const [cmdNode, cmdHook] = [nodePath, hookPath].map(value => `"${value.replaceAll("%", "%%")}"`);
    const cmdForm = `cmd /d /c "if exist ${cmdNode} (${cmdNode} ${cmdHook}) else (node ${cmdHook})"`;
    await seed(path, { hooks: { SessionStart: [{ hooks: [{ type: "command", command: cmdForm }] }] } });
    const windows = { root, home, nodePath, platform: "win32" as const, harnesses: ["codex"] as const };

    await registerHarnesses(windows);
    const commands = () => readJson(path).then(value => Object.values(value.hooks as Record<string, Array<{ hooks: Array<{ command: string }> }>>)
      .flatMap(groups => groups.flatMap(group => group.hooks.map(hook => hook.command))));
    // Codex hands the command to PowerShell, which would split the `cmd` form's nested double quotes at the space. In
    // single quotes only a quote is special: doubled, it stands for itself.
    const node = String.raw`'C:\Users\José O''Brien\AppData\Local\nvm\v24.9.0\node.exe'`;
    const hook = `'${hookPath.replace("O'Brien ‘García’", "O''Brien ‘‘García’’")}'`;
    const command = `$LASTEXITCODE = 1; if (Test-Path -LiteralPath ${node}) { & ${node} ${hook} } else { node ${hook} }; exit $LASTEXITCODE`;
    expect(await commands()).toEqual(Array(5).fill(command));
    expect(change((await registerHarnesses(windows)).changes, "codex", "hooks.json").action).toBe("unchanged");

    const upgradedNode = String.raw`C:\Program Files\nodejs\node.exe`;
    await registerHarnesses({ ...windows, nodePath: upgradedNode });
    expect(await commands()).toEqual(Array(5).fill(command.replaceAll(node, String.raw`'C:\Program Files\nodejs\node.exe'`)));

    await unregisterHarnesses(windows);
    expect(await readJson(path)).toEqual({});
  });
});

describe("Claude Code settings.json", () => {
  const foreign = {
    permissions: { allow: ["Bash(git:*)"] },
    theme: "dark",
    hooks: {
      PreToolUse: [
        { matcher: "", hooks: [{ type: "command", command: "/usr/bin/node /opt/other-tool/dist/hooks/main.js" }] },
        { matcher: "*", hooks: [{ type: "command", command: "/opt/orca/hook.sh", timeout: 10 }] },
      ],
      Stop: [{ hooks: [{ type: "command", command: "/opt/orca/hook.sh", timeout: 10 }] }],
    },
  };

  it("merges rerail groups, is idempotent, and unregister restores the original bytes", async ({ skip }) => {
    skip(WINDOWS, POSIX_SETUP);
    const { home, root, nodePath } = await fixture();
    const path = join(home, ".claude", "settings.json");
    const original = await seed(path, foreign);
    const command = hookLine(nodePath, root, "hosts/claude/claude-hook.js");

    const first = await registerHarnesses({ root, home, nodePath, harnesses: ["claude-code"] });
    expect(change(first.changes, "claude-code", "settings.json").action).toBe("updated");
    expect(await backups(path)).toHaveLength(1);

    const settings = await readJson(path);
    expect(settings.permissions).toMatchObject(foreign.permissions);
    expect(settings.theme).toBe("dark");
    const hooks = settings.hooks as Record<string, unknown[]>;
    expect(Object.keys(hooks).sort()).toEqual(
      [
        "MessageDisplay",
        "PostToolUse",
        "PostToolUseFailure",
        "PreToolUse",
        "SessionEnd",
        "SessionStart",
        "Stop",
        "StopFailure",
        "SubagentStart",
        "SubagentStop",
        "UserPromptSubmit",
      ].sort(),
    );
    expect(hooks.PreToolUse).toEqual([
      ...foreign.hooks.PreToolUse,
      { matcher: "", hooks: [{ type: "command", command }] },
    ]);
    expect(hooks.Stop).toEqual([...foreign.hooks.Stop, { hooks: [{ type: "command", command }] }]);
    expect(hooks.SessionStart).toEqual([{ hooks: [{ type: "command", command }] }]);
    expect(hooks.PostToolUseFailure).toEqual([{ matcher: "", hooks: [{ type: "command", command }] }]);

    const second = await registerHarnesses({ root, home, nodePath, harnesses: ["claude-code"] });
    expect(change(second.changes, "claude-code", "settings.json").action).toBe("unchanged");
    expect(await backups(path)).toHaveLength(1);

    const removed = await unregisterHarnesses({ root, home, nodePath, harnesses: ["claude-code"] });
    expect(change(removed.changes, "claude-code", "settings.json").action).toBe("updated");
    expect(await readFile(path, "utf8")).toBe(original);

    const again = await unregisterHarnesses({ root, home, nodePath, harnesses: ["claude-code"] });
    expect(change(again.changes, "claude-code", "settings.json").action).toBe("unchanged");
  });

  it("creates settings.json when absent and unregister leaves an empty object", async () => {
    const { home, root, nodePath } = await fixture();
    const path = join(home, ".claude", "settings.json");
    const report = await registerHarnesses({ root, home, nodePath, harnesses: ["claude-code"] });
    expect(change(report.changes, "claude-code", "settings.json").action).toBe("created");
    expect(await backups(path)).toHaveLength(0);
    await unregisterHarnesses({ root, home, nodePath, harnesses: ["claude-code"] });
    expect(await readJson(path)).toEqual({});
  });

  it("replaces a stale registration that points at an older root", async ({ skip }) => {
    skip(WINDOWS, POSIX_SETUP);
    const { home, root, nodePath } = await fixture();
    const path = join(home, ".claude", "settings.json");
    // The pre-fallback command shape an older rerail wrote; the marker still identifies it as ours.
    const stale = `${nodePath} ${join(root, "dist", "hosts", "claude", "claude-hook.js")}`;
    await seed(path, {
      hooks: {
        SessionEnd: [{ hooks: [{ type: "command", command: stale }] }],
        Interrupt: [{ hooks: [{ type: "command", command: stale }] }],
      },
    });
    const newNode = "/opt/node-22/bin/node";
    await registerHarnesses({ root, home, nodePath: newNode, harnesses: ["claude-code"] });
    const hooks = (await readJson(path)).hooks as Record<string, unknown>;
    expect(hooks.Interrupt).toBeUndefined();
    expect(hooks.SessionEnd).toEqual([
      { hooks: [{ type: "command", command: hookLine(newNode, root, "hosts/claude/claude-hook.js") }] },
    ]);
  });

  /** A node at `<home>/../<folder>/node.exe` that `node` on PATH finds, as Windows looks a program up there. */
  async function windowsPathNode(home: string, folder: string): Promise<string> {
    const directory = join(dirname(home), folder);
    await mkdir(directory, { recursive: true });
    const node = join(directory, "node.exe");
    await writeFile(node, "");
    vi.stubEnv("PATH", directory);
    vi.stubEnv("PATHEXT", ".exe");
    return node;
  }

  /** A file standing in for a node at `<home>/../<folder>/node.exe`, which PATH does not find. */
  async function windowsNode(home: string, folder: string): Promise<string> {
    const node = join(dirname(home), folder, "node.exe");
    await mkdir(dirname(node), { recursive: true });
    await writeFile(node, "");
    return node;
  }

  /** cmd.exe's System32 path under this process's `SystemRoot`, as set-up names it. */
  function systemCmd(): string {
    return win32.join(process.env.SystemRoot || String.raw`C:\Windows`, "System32", "cmd.exe");
  }

  /**
   * A computer whose cmd.exe at `systemCmd()` runs commands, the one program set-up starts before it writes a cmd.exe
   * entry (`RegistrationOptions.cmdRuns`): these tests run on Linux too, and give `SystemRoot` values no Windows has.
   */
  const cmdThere = (path: string): boolean => path === systemCmd();

  /**
   * The entry of a Windows hook that cmd.exe starts: under the recorded node while it exists, ending with exit 0 where
   * that node fails and the launcher is there, and `node.exe` from PATH after. `afterRecorded` stands in for what
   * follows the recorded node.
   */
  function cmdEntry(launcher: string, node: string, hook: string, afterRecorded = ["||", "if", "exist", launcher, "(", "exit", "/b", "0", ")", "else", "(", "exit", "/b", "1", ")"]) {
    const fallback = ["set", "NoDefaultCurrentDirectoryInExePath=1", "&", "node.exe", launcher, node, hook];
    return {
      type: "command",
      command: systemCmd(),
      args: ["/d", "/c", "if", "exist", node, "(", node, launcher, node, hook, ...afterRecorded, ")", "else", "(", ...fallback, ")"],
    };
  }

  it("writes the Windows hooks through cmd.exe, one node a hook event, whatever node set-up's PATH finds", async () => {
    const { home, root } = await fixture();
    const hookPath = win32.join(root, "dist", "hosts", "claude", "claude-hook.js");
    const launcherPath = win32.join(root, "dist", "harness", "hook-launcher.js");
    const path = join(home, ".claude", "settings.json");
    await seed(path, foreign);
    const nodePath = await windowsNode(home, "recorded-node");
    const other = await windowsNode(home, "other-node");
    const link = join(dirname(home), "nodejs");
    linkFolder(dirname(nodePath), link);
    const windows = { root, home, nodePath, platform: "win32" as const, harnesses: ["claude-code"] as const, cmdRuns: cmdThere };
    const viaCmd = cmdEntry(launcherPath, nodePath, hookPath);
    // Claude Code starts a hook with its own PATH, which need not be set-up's: a version manager's shell, an editor
    // started from another shell, an installer run since. A `node` entry would start the launcher on whichever node that
    // PATH finds first, and the launcher would start the recorded node as a second process on every hook event.
    const setupPaths = [
      dirname(nodePath),
      link,
      `${dirname(other)};${dirname(nodePath)}`,
      `${String.raw`\\server\share\bin`};${dirname(nodePath)}`,
      "",
    ];
    vi.stubEnv("PATHEXT", ".exe");
    for (const setupPath of setupPaths) {
      vi.stubEnv("PATH", setupPath);
      await registerHarnesses(windows);
      const hooks = (await readJson(path)).hooks as Record<string, unknown[]>;
      expect(hooks.SessionStart, setupPath).toEqual([{ hooks: [viaCmd] }]);
      expect(hooks.PreToolUse, setupPath).toEqual([...foreign.hooks.PreToolUse, { matcher: "", hooks: [viaCmd] }]);
      expect(change((await registerHarnesses(windows)).changes, "claude-code", "settings.json").action, setupPath).toBe("unchanged");
    }

    await unregisterHarnesses(windows);
    expect((await readJson(path)).hooks).toEqual(foreign.hooks);
  });

  it.each([
    ["node", "R&D"],
    ["node", "100% node"],
    ["cmd.exe", "R&D node"],
  ])("starts a Windows hook with %s when the recorded node is in %j, by how cmd.exe would read that path", async (form, folder) => {
    const { home, root } = await fixture();
    const hookPath = win32.join(root, "dist", "hosts", "claude", "claude-hook.js");
    const launcherPath = win32.join(root, "dist", "harness", "hook-launcher.js");
    const path = join(home, ".claude", "settings.json");
    const nodePath = await windowsNode(home, folder);
    const windows = { root, home, nodePath, platform: "win32" as const, harnesses: ["claude-code"] as const, cmdRuns: cmdThere };

    await registerHarnesses(windows);
    // A word with no space reaches cmd.exe bare, where `&` splits it, and cmd expands `%` even inside quotes: that hook
    // starts with `node`, in two processes, rather than not at all.
    const viaPath = { type: "command", command: "node", args: [launcherPath, nodePath, hookPath] };
    const expected = form === "node" ? viaPath : cmdEntry(launcherPath, nodePath, hookPath);
    expect(((await readJson(path)).hooks as Record<string, unknown[]>).SessionStart).toEqual([{ hooks: [expected] }]);
    await unregisterHarnesses(windows);
    expect(JSON.stringify(await readJson(path))).not.toContain("hook-launcher");
  });

  it.each([
    ["Windows", "node"],
    [String.raw`\Windows`, "node"],
    ["/Windows", "node"],
    ["C:Windows", "node"],
    [String.raw`D:\Windows`, "cmd.exe"],
    [String.raw`\\server\share\Windows`, "cmd.exe"],
  ])("writes the Windows hooks with SystemRoot %j as %s: cmd.exe only by a full path, which no current folder completes", async (systemRoot, form) => {
    const { home, root } = await fixture();
    const hookPath = win32.join(root, "dist", "hosts", "claude", "claude-hook.js");
    const launcherPath = win32.join(root, "dist", "harness", "hook-launcher.js");
    const path = join(home, ".claude", "settings.json");
    const nodePath = await windowsNode(home, "newer-node");
    // cmd.exe runs commands at its path under each `SystemRoot` here, so the path's form alone decides.
    const windows = { root, home, nodePath, platform: "win32" as const, harnesses: ["claude-code"] as const, cmdRuns: cmdThere };
    // Claude Code starts the command from the hook's working folder, a repository. Windows completes a path without a
    // drive or without a root folder from there or from its drive: a `Windows\System32\cmd.exe` committed to the
    // repository, or one on its drive, would run on every hook event.
    vi.stubEnv("SystemRoot", systemRoot);

    await registerHarnesses(windows);
    const viaPath = { type: "command", command: "node", args: [launcherPath, nodePath, hookPath] };
    const expected = form === "node" ? viaPath : cmdEntry(launcherPath, nodePath, hookPath);
    expect(((await readJson(path)).hooks as Record<string, unknown[]>).SessionStart).toEqual([{ hooks: [expected] }]);
    await unregisterHarnesses(windows);
    expect(JSON.stringify(await readJson(path))).not.toContain("hook-launcher");
  });

  it.each(["Windows", String.raw`\Windows`, "C:Windows"])("replaces and removes a cmd.exe hook entry that SystemRoot %j named, a path set-up does not write", async systemRoot => {
    const { home, root } = await fixture();
    const hookPath = win32.join(root, "dist", "hosts", "claude", "claude-hook.js");
    const launcherPath = win32.join(root, "dist", "harness", "hook-launcher.js");
    const path = join(home, ".claude", "settings.json");
    const nodePath = await windowsNode(home, "newer-node");
    const windows = { root, home, nodePath, platform: "win32" as const, harnesses: ["claude-code"] as const };
    vi.stubEnv("SystemRoot", systemRoot);
    // Rerail's words through cmd.exe at `<SystemRoot>\System32\cmd.exe`: Rerail's entry, which runs whatever cmd.exe
    // the hook's folder or drive holds there.
    const named = cmdEntry(launcherPath, nodePath, hookPath);
    const viaPath = { type: "command", command: "node", args: [launcherPath, nodePath, hookPath] };

    await seed(path, { hooks: { SessionStart: [{ hooks: [named] }] } });
    await registerHarnesses(windows);
    expect(((await readJson(path)).hooks as Record<string, unknown[]>).SessionStart).toEqual([{ hooks: [viaPath] }]);
    await seed(path, { hooks: { SessionStart: [{ hooks: [named] }] } });
    await unregisterHarnesses(windows);
    expect(JSON.stringify(await readJson(path))).not.toContain("hook-launcher");
  });

  it.each([
    // The bare drive, which makes `C:\System32\cmd.exe`.
    ["C:", String.raw`C:\Windows`],
    // A drive with no Windows on it.
    [String.raw`D:\Windows`, String.raw`C:\Windows`],
    // Unset or empty, read as `C:\Windows`, on a computer whose Windows is on another drive.
    ["", String.raw`D:\Windows`],
  ])("writes main's node hook entry where SystemRoot %j makes a full path with no cmd.exe at it, Windows being at %j", async (systemRoot, windowsAt) => {
    const { home, root } = await fixture();
    const hookPath = win32.join(root, "dist", "hosts", "claude", "claude-hook.js");
    const launcherPath = win32.join(root, "dist", "harness", "hook-launcher.js");
    const path = join(home, ".claude", "settings.json");
    const nodePath = await windowsNode(home, "newer-node");
    // cmd.exe only where Windows is: an entry naming any other path would start nothing on every hook event.
    const cmdRuns = (file: string) => file === win32.join(windowsAt, "System32", "cmd.exe");
    const windows = { root, home, nodePath, platform: "win32" as const, harnesses: ["claude-code"] as const, cmdRuns };
    vi.stubEnv("SystemRoot", systemRoot);

    await registerHarnesses(windows);
    const viaPath = { type: "command", command: "node", args: [launcherPath, nodePath, hookPath] };
    expect(((await readJson(path)).hooks as Record<string, unknown[]>).SessionStart).toEqual([{ hooks: [viaPath] }]);
    await unregisterHarnesses(windows);
    expect(JSON.stringify(await readJson(path))).not.toContain("hook-launcher");
  });

  it("starts cmd.exe on this computer to learn whether it runs commands unless told otherwise", async () => {
    const { home, root } = await fixture();
    const hookPath = win32.join(root, "dist", "hosts", "claude", "claude-hook.js");
    const launcherPath = win32.join(root, "dist", "harness", "hook-launcher.js");
    const path = join(home, ".claude", "settings.json");
    const nodePath = await windowsNode(home, "newer-node");
    // A full path that names no folder on any computer that runs this test.
    vi.stubEnv("SystemRoot", String.raw`Z:\rerail-test-no-windows`);

    // The start fails, and set-up says what it wrote instead, what that costs and how to try again.
    const report = await registerHarnesses({ root, home, nodePath, platform: "win32", harnesses: ["claude-code"] });
    const viaPath = { type: "command", command: "node", args: [launcherPath, nodePath, hookPath] };
    expect(((await readJson(path)).hooks as Record<string, unknown[]>).SessionStart).toEqual([{ hooks: [viaPath] }]);
    expect(report.notes).toContain(NODE_HOOK_FALLBACK_NOTE);
  });

  it("ends a start of cmd.exe that never ends at the limit it is given, as one that runs no command, leaving nothing running", async () => {
    const { home } = await fixture();
    // A node standing in for a cmd.exe that never exits, as the program an Image File Execution Options `Debugger` value
    // names may not: it waits 60 s before it loads anything, far past the limit, then exits. Started from a node of its
    // own, which says what the start check answered, when, and what still holds its event loop.
    const wait = join(dirname(home), "wait.cjs");
    await writeFile(wait, "Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 60_000);\n");
    const script = join(dirname(home), "limit.mts");
    const registration = new URL("../../src/setup/harness-registration.ts", import.meta.url).href;
    await writeFile(script, [
      `import { cmdRunsCommands } from ${JSON.stringify(registration)};`,
      `process.env.NODE_OPTIONS = ${JSON.stringify(`--require ${JSON.stringify(wait)}`)};`,
      "const started = performance.now();",
      "const runs = await cmdRunsCommands(process.execPath, 1_000);",
      "const ms = performance.now() - started;",
      // A handle closes after the callback that ended it: one turn of the event loop later.
      "await new Promise(resolve => setTimeout(resolve, 100));",
      "console.log(JSON.stringify({ runs, ms, held: process.getActiveResourcesInfo() }));",
    ].join("\n"));
    const run = spawnSync(process.execPath, ["--import", "tsx", script], { encoding: "utf8", timeout: 40_000 });
    expect(run.status, run.stderr).toBe(0);
    const { runs, ms, held } = JSON.parse(run.stdout) as { runs: boolean; ms: number; held: string[] };
    expect(runs).toBe(false);
    // Ended at the limit given, not at the 10 s set-up waits, nor by an exit of its own.
    expect(ms).toBeGreaterThanOrEqual(900);
    expect(ms).toBeLessThan(10_000);
    expect(held).not.toContain("Timeout");
    expect(held).not.toContain("ProcessWrap");
  }, 60_000);

  /**
   * What holds the event loop of a node that ran `registerHarnesses(options)` with `SystemRoot` at `systemRoot`, once
   * the call settled (`process.getActiveResourcesInfo()`): `rerail setup` ends when nothing does. The node sets
   * `SystemRoot` once started, since Node fails to start on Windows without the real one.
   */
  async function heldAfterRegistration(options: RegistrationOptions, systemRoot: string): Promise<string[]> {
    const script = join(dirname(options.root), "register.mts");
    const registration = new URL("../../src/setup/harness-registration.ts", import.meta.url).href;
    await writeFile(script, [
      `import { registerHarnesses } from ${JSON.stringify(registration)};`,
      `process.env.SystemRoot = ${JSON.stringify(systemRoot)};`,
      `await registerHarnesses(${JSON.stringify(options)});`,
      "console.log(JSON.stringify(process.getActiveResourcesInfo()));",
    ].join("\n"));
    const run = spawnSync(process.execPath, ["--import", "tsx", script], { encoding: "utf8" });
    expect(run.status, run.stderr).toBe(0);
    return JSON.parse(run.stdout) as string[];
  }

  it("leaves no timer of its cmd.exe start running where cmd.exe cannot start", async () => {
    const { home, root } = await fixture();
    const options = { root, home, nodePath: await windowsNode(home, "newer-node"), platform: "win32", harnesses: ["claude-code"] } as const;

    // A full path that names no folder on any computer that runs this test: spawn sends 'error' and no 'exit'.
    expect(await heldAfterRegistration(options, String.raw`Z:\rerail-test-no-windows`)).not.toContain("Timeout");
  }, 60_000);

  it.runIf(process.platform === "win32")("leaves no timer of its cmd.exe start running once cmd.exe ends", async () => {
    const { home, root } = await fixture();
    // A node at cmd.exe's System32 path, which takes `/d` for a script it cannot find and exits 1.
    const systemRoot = join(dirname(home), "Windows");
    await mkdir(join(systemRoot, "System32"), { recursive: true });
    await copyFile(process.execPath, join(systemRoot, "System32", "cmd.exe"));
    const options = { root, home, nodePath: await windowsNode(home, "newer-node"), platform: "win32", harnesses: ["claude-code"] } as const;

    expect(await heldAfterRegistration(options, systemRoot)).not.toContain("Timeout");
  }, 60_000);

  it.runIf(process.platform === "win32")("writes main's node hook entry where cmd.exe is there but runs no command, as under the DisableCMD policy", async () => {
    const { home, root } = await fixture();
    const hookPath = win32.join(root, "dist", "hosts", "claude", "claude-hook.js");
    const launcherPath = win32.join(root, "dist", "harness", "hook-launcher.js");
    const path = join(home, ".claude", "settings.json");
    const nodePath = await windowsNode(home, "newer-node");
    // A program at cmd.exe's System32 path that ends `exit 0` with another exit code, as cmd.exe ends every command under
    // the DisableCMD policy at 1, with exit 255 after "The command prompt has been disabled by your administrator.": here
    // a node, which takes `/d` for a script it cannot find and exits 1. A cmd.exe entry would fail every hook event.
    const systemRoot = join(dirname(home), "Windows");
    await mkdir(join(systemRoot, "System32"), { recursive: true });
    await copyFile(process.execPath, join(systemRoot, "System32", "cmd.exe"));
    vi.stubEnv("SystemRoot", systemRoot);

    const report = await registerHarnesses({ root, home, nodePath, platform: "win32", harnesses: ["claude-code"] });
    const viaPath = { type: "command", command: "node", args: [launcherPath, nodePath, hookPath] };
    expect(((await readJson(path)).hooks as Record<string, unknown[]>).SessionStart).toEqual([{ hooks: [viaPath] }]);
    expect(report.notes).toContain(NODE_HOOK_FALLBACK_NOTE);
  }, 60_000);

  it.each([
    // Set-up starts it once before it writes the cmd.exe entry.
    ["set-up", 1, (options: RegistrationOptions) => registerHarnesses(options)],
    // A removal writes no hook entry, so it needs no cmd.exe.
    ["a removal", 0, (options: RegistrationOptions) => unregisterHarnesses(options)],
    // A check of whether Rerail is connected reads the settings alone, whichever form they hold: `rerail status` and the
    // dashboard's Settings run it each time, and neither waits on cmd.exe.
    ["a check of whether Rerail is connected", 0, (options: RegistrationOptions) => registerHarnesses({ ...options, dryRun: true, keepHookCommand: true })],
  ])("%s starts cmd.exe %i times on Windows", async (_case, starts, run) => {
    const { home, root } = await fixture();
    const asked: string[] = [];
    const cmdRuns = (file: string) => {
      asked.push(file);
      return cmdThere(file);
    };
    const windows = { root, home, nodePath: await windowsNode(home, "recorded-node"), platform: "win32" as const, harnesses: ["claude-code"] as const, cmdRuns };
    await registerHarnesses(windows);
    asked.length = 0;

    await run(windows);
    expect(asked).toEqual(Array.from({ length: starts }, systemCmd));
  });

  it("replaces and removes a cmd.exe hook entry set-up wrote once that cmd.exe runs no command, and keeps a person's bare cmd.exe hook", async () => {
    const { home, root } = await fixture();
    const hookPath = win32.join(root, "dist", "hosts", "claude", "claude-hook.js");
    const launcherPath = win32.join(root, "dist", "harness", "hook-launcher.js");
    const path = join(home, ".claude", "settings.json");
    const nodePath = await windowsNode(home, "newer-node");
    const ours = cmdEntry(launcherPath, nodePath, hookPath);
    const theirs = { ...ours, command: "cmd.exe" };
    const windows = { root, home, nodePath, platform: "win32" as const, harnesses: ["claude-code"] as const };
    const sessionStart = async () => ((await readJson(path)).hooks as Record<string, unknown[]>).SessionStart;
    const written = async () => {
      await seed(path, { hooks: { SessionStart: [{ hooks: [theirs] }] } });
      expect((await registerHarnesses({ ...windows, cmdRuns: cmdThere })).notes).not.toContain(NODE_HOOK_FALLBACK_NOTE);
      expect(await sessionStart()).toEqual([{ hooks: [theirs] }, { hooks: [ours] }]);
    };
    // cmd.exe is gone, or a policy set since keeps it from running commands: the entry set-up wrote fails every hook
    // event, and it is still Rerail's. A check of whether Rerail is connected starts no cmd.exe, so it reads that entry
    // as current; set-up run again starts cmd.exe, writes the `node` entry and says so.
    const gone = { ...windows, cmdRuns: () => false };

    await written();
    const plan = await registerHarnesses({ ...gone, dryRun: true, keepHookCommand: true });
    expect(change(plan.changes, "claude-code", "settings.json").action).toBe("unchanged");
    expect((await registerHarnesses(gone)).notes).toContain(NODE_HOOK_FALLBACK_NOTE);
    const viaPath = { type: "command", command: "node", args: [launcherPath, nodePath, hookPath] };
    expect(await sessionStart()).toEqual([{ hooks: [theirs] }, { hooks: [viaPath] }]);
    expect(JSON.stringify(await readJson(path))).not.toContain(JSON.stringify(ours));

    await written();
    await unregisterHarnesses(gone);
    expect((await readJson(path)).hooks).toEqual({ SessionStart: [{ hooks: [theirs] }] });
  });

  /** What an install holds before its hook first starts (`windowsHookEntry`); each field's first value is its default. */
  interface WindowsInstall {
    /** The node set-up's PATH finds first. Claude Code's PATH finds another. */
    setUpWith?: "another node first" | "the recorded node first";
    /** What is at the recorded node's path: nothing, for a node gone since set-up ran. */
    recordedNode?: "a copy of this node" | "a file that is no program" | "nothing";
    /** Whether the launcher this package ships is in the install. */
    launcher?: "there" | "gone";
  }

  /**
   * Set-up on Windows with the launcher this package ships and `hookSource` as Claude Code's hook: the recorded node in a
   * folder cmd.exe reads whole only inside quotes, another node first on PATH, and a repository that holds a node.exe of
   * its own, which the fallback must not run. Gives the recorded node and a start of the entry set-up wrote
   * as Claude Code starts an exec-form hook: no shell, no window, the event on stdin, from the repository.
   * A case that needs the recorded node or the launcher gone sets up an install without it rather than renaming or
   * removing a file once a hook has started: Windows may keep a program a process ran from open for a while after that
   * process ends, and then refuses the rename (EBUSY).
   */
  async function windowsHookEntry(hookSource: string, install: WindowsInstall = {}) {
    const { setUpWith = "another node first", recordedNode = "a copy of this node", launcher = "there" } = install;
    const { home, root } = await fixture();
    const launcherPath = join(root, "dist", "harness", "hook-launcher.js");
    const hookPath = join(root, "dist", "hosts", "claude", "claude-hook.js");
    await mkdir(dirname(hookPath), { recursive: true });
    await writeFile(join(root, "package.json"), JSON.stringify({ name: "@neralabs/rerail", version: "1.0.0", type: "module" }));
    // The launcher this package ships, in one file.
    if (launcher === "there") await build({ entryPoints: ["src/harness/hook-launcher.ts"], bundle: true, platform: "node", format: "esm", outfile: launcherPath, logLevel: "silent" });
    await writeFile(hookPath, hookSource);
    const nodePath = join(dirname(home), "node (24) & é", "node.exe");
    await mkdir(dirname(nodePath));
    if (recordedNode === "a copy of this node") await copyFile(process.execPath, nodePath);
    // A file that is no program: an upgrade cut short, a build for another processor.
    if (recordedNode === "a file that is no program") await writeFile(nodePath, Buffer.alloc(4096, 0x41));
    const repository = join(dirname(home), "repository");
    await mkdir(repository);
    await copyFile(process.execPath, join(repository, "node.exe"));
    // Set-up's PATH; Claude Code then starts every hook with another node first on its PATH.
    vi.stubEnv("PATH", setUpWith === "another node first" ? dirname(process.execPath) : dirname(nodePath));
    await registerHarnesses({ root, home, nodePath, platform: "win32", harnesses: ["claude-code"] });
    vi.stubEnv("PATH", dirname(process.execPath));
    const settings = await readJson(join(home, ".claude", "settings.json"));
    const [{ hooks: [entry] }] = (settings.hooks as { SessionStart: [{ hooks: [{ command: string; args: string[] }] }] }).SessionStart;
    // Every install these cases start is set up here, so each one checks that set-up wrote the cmd.exe entry whatever
    // the install holds: a `node` entry gives the same results in several of them.
    expect(entry).toEqual(cmdEntry(launcherPath, nodePath, hookPath));
    const start = () => spawnSync(entry.command, entry.args, { cwd: repository, input: "{}", encoding: "utf8", windowsHide: true });
    return { nodePath, start };
  }

  /** Stands in for the hook: answers with the node that runs it, the program its parent process runs and the event. */
  function parentReportingHook(): string {
    const tasklist = win32.join(process.env.SystemRoot || String.raw`C:\Windows`, "System32", "tasklist.exe");
    return [
      'import { execFileSync } from "node:child_process";',
      'import { readFileSync } from "node:fs";',
      'const event = readFileSync(0, "utf8");',
      `const row = execFileSync(${JSON.stringify(tasklist)}, ["/fi", "PID eq " + process.ppid, "/fo", "csv", "/nh"], { encoding: "utf8", windowsHide: true });`,
      'process.stdout.write(JSON.stringify({ node: process.execPath, parent: row.split(",")[0].replaceAll(\'"\', ""), event }));',
    ].join("\n");
  }

  it.runIf(process.platform === "win32")("starts a Windows hook in one node where set-up's PATH found the recorded node and Claude Code's finds another", async () => {
    const { nodePath, start } = await windowsHookEntry(parentReportingHook(), { setUpWith: "the recorded node first" });
    // The hook's parent is the cmd.exe Claude Code started. A `node` entry would start the launcher on the node Claude
    // Code's PATH finds first, and the launcher would start the recorded node: the hook's parent would be node.exe.
    const run = start();
    expect(JSON.parse(run.stdout), run.stderr).toEqual({ node: nodePath, parent: "cmd.exe", event: "{}" });
  }, 60_000);

  it.runIf(process.platform === "win32")("starts a Windows hook as Claude Code does, in one node: the recorded one, and once it is gone node.exe from PATH", async () => {
    const { nodePath, start } = await windowsHookEntry(parentReportingHook());
    // The hook's parent is the cmd.exe Claude Code started, so the event ran one node. A launcher on another node would
    // be the parent, a second node.
    const answer = (node: string) => ({ node, parent: "cmd.exe", event: "{}" });

    const recorded = start();
    expect(JSON.parse(recorded.stdout), recorded.stderr).toEqual(answer(nodePath));
    // The recorded node gone: an install of its own whose recorded node was never there, so no file is renamed after a
    // start.
    const gone = await windowsHookEntry(parentReportingHook(), { recordedNode: "nothing" });
    const fallback = gone.start();
    expect(fallback.error).toBeUndefined();
    expect(JSON.parse(fallback.stdout), fallback.stderr).toEqual(answer(process.execPath));
  }, 60_000);

  it.runIf(process.platform === "win32")("fails a Windows hook open where the recorded node cannot start or ends in a native crash, and shows a missing node.exe or launcher", async () => {
    // A hook that ends in a native crash once it has read the event, as an out-of-memory abort does.
    const crash = 'import { readFileSync } from "node:fs";\nreadFileSync(0);\nprocess.abort();\n';
    const { start } = await windowsHookEntry(crash);
    // A `node` entry's launcher, on another node, starts the recorded node as a child and answers each failure below
    // with exit 0: no hook error under every tool call. Claude Code goes on after an empty answer as after `{}`.
    const failedOpen = (run: ReturnType<typeof start>) => expect({ status: run.status, stdout: run.stdout }, run.stderr).toEqual({ status: 0, stdout: "" });
    // Each state below is an install of its own, set up so before its hook first starts.
    // The recorded node's file is there but is no program: an upgrade cut short, a build for another processor.
    failedOpen((await windowsHookEntry(crash, { recordedNode: "a file that is no program" })).start());
    // Once it is gone, with no node.exe on PATH, the hook fails as a `node` entry's does where PATH has no node.
    const gone = await windowsHookEntry(crash, { recordedNode: "nothing" });
    vi.stubEnv("PATH", "");
    const missing = gone.start();
    expect(missing.status, missing.stderr).not.toBe(0);
    vi.stubEnv("PATH", dirname(process.execPath));
    // The launcher gone with the install it came in: an entry left over shows a hook error, as a `node` entry's does.
    const leftOver = (await windowsHookEntry(crash, { launcher: "gone" })).start();
    expect(leftOver.status, leftOver.stderr).toBe(1);
    expect(leftOver.stderr).toContain("Cannot find module");
    // The recorded node and the launcher there: the hook itself ends in a native crash.
    failedOpen(start());
  }, 60_000);

  it("reads a Windows hook entry in either form as current when asked to keep it, whatever PATH finds", async () => {
    const { home, root } = await fixture();
    const path = join(home, ".claude", "settings.json");
    const nodePath = await windowsPathNode(home, "recorded-node");
    const windows = { root, home, nodePath, platform: "win32" as const, harnesses: ["claude-code"] as const, cmdRuns: cmdThere };
    const plan = async (options: { keepHookCommand?: boolean }) =>
      change((await registerHarnesses({ ...windows, ...options, dryRun: true })).changes, "claude-code", "settings.json").action;
    const hookPath = win32.join(root, "dist", "hosts", "claude", "claude-hook.js");
    const launcherPath = win32.join(root, "dist", "harness", "hook-launcher.js");
    const viaCmd = cmdEntry(launcherPath, nodePath, hookPath);
    await registerHarnesses(windows);
    expect(((await readJson(path)).hooks as Record<string, unknown[]>).SessionStart).toEqual([{ hooks: [viaCmd] }]);
    expect(await plan({})).toBe("unchanged");

    // The `node` entry versions 0.2.1 and earlier wrote where set-up's PATH found the recorded node: still connected,
    // and set-up and `rerail update` write the cmd.exe entry over it.
    await rewriteEntries(path, viaCmd, { type: "command", command: "node", args: [launcherPath, nodePath, hookPath] });
    await windowsPathNode(home, "other-node");
    expect(await plan({})).toBe("updated");
    expect(await plan({ keepHookCommand: true })).toBe("unchanged");
    vi.stubEnv("PATH", dirname(nodePath));
    expect(await plan({})).toBe("updated");
    expect(await plan({ keepHookCommand: true })).toBe("unchanged");
  });

  it("keeps a person's own cmd.exe hook that runs Rerail's launcher among words of its own, on registration and removal", async () => {
    const { home, root } = await fixture();
    const hookPath = win32.join(root, "dist", "hosts", "claude", "claude-hook.js");
    const launcherPath = win32.join(root, "dist", "harness", "hook-launcher.js");
    const path = join(home, ".claude", "settings.json");
    const nodePath = await windowsNode(home, "newer-node");
    const ours = cmdEntry(launcherPath, nodePath, hookPath);
    // It ends as Rerail's entry does, with the launcher, the recorded node, the hook and `)`, but sets a variable first:
    // it is the person's, and only an entry Rerail wrote word for word is Rerail's to replace or remove.
    const theirs = { type: "command", command: ours.command, args: ["/d", "/c", "(", "set", "MY_HOOK_FLAG=1", "&", nodePath, launcherPath, nodePath, hookPath, ")"] };
    await seed(path, { hooks: { PreToolUse: [{ matcher: "", hooks: [theirs] }] } });
    const windows = { root, home, nodePath, platform: "win32" as const, harnesses: ["claude-code"] as const, cmdRuns: cmdThere };

    await registerHarnesses(windows);
    expect(((await readJson(path)).hooks as Record<string, unknown[]>).PreToolUse).toEqual([
      { matcher: "", hooks: [theirs] },
      { matcher: "", hooks: [ours] },
    ]);
    await unregisterHarnesses(windows);
    expect((await readJson(path)).hooks).toEqual({ PreToolUse: [{ matcher: "", hooks: [theirs] }] });
  });

  it("replaces and removes a cmd.exe hook entry in the words without exit 0 after the recorded node", async () => {
    const { home, root } = await fixture();
    const hookPath = win32.join(root, "dist", "hosts", "claude", "claude-hook.js");
    const launcherPath = win32.join(root, "dist", "harness", "hook-launcher.js");
    const path = join(home, ".claude", "settings.json");
    const nodePath = await windowsNode(home, "newer-node");
    const windows = { root, home, nodePath, platform: "win32" as const, harnesses: ["claude-code"] as const, cmdRuns: cmdThere };
    // A build of Rerail wrote these words: a recorded node that could not start showed a hook error on every event.
    const earlier = cmdEntry(launcherPath, nodePath, hookPath, []);
    const sessionStart = async () => ((await readJson(path)).hooks as Record<string, unknown[]>).SessionStart;

    await seed(path, { hooks: { SessionStart: [{ hooks: [earlier] }] } });
    const plan = await registerHarnesses({ ...windows, dryRun: true, keepHookCommand: true });
    expect(change(plan.changes, "claude-code", "settings.json").action).toBe("updated");
    await registerHarnesses(windows);
    expect(await sessionStart()).toEqual([{ hooks: [cmdEntry(launcherPath, nodePath, hookPath)] }]);
    await seed(path, { hooks: { SessionStart: [{ hooks: [earlier] }] } });
    await unregisterHarnesses(windows);
    expect(JSON.stringify(await readJson(path))).not.toContain("hook-launcher");
  });

  it.each([
    ["a bare cmd.exe, which a spawn looks for in the hook's working folder first", "cmd.exe"],
    ["another program", String.raw`C:\Tools\hook-runner.exe`],
  ])("keeps a hook of %s that carries the words of Rerail's cmd.exe entry", async (_case, command) => {
    const { home, root } = await fixture();
    const hookPath = win32.join(root, "dist", "hosts", "claude", "claude-hook.js");
    const launcherPath = win32.join(root, "dist", "harness", "hook-launcher.js");
    const path = join(home, ".claude", "settings.json");
    const nodePath = await windowsNode(home, "newer-node");
    const ours = cmdEntry(launcherPath, nodePath, hookPath);
    // Rerail writes cmd.exe by its System32 path: the same words after any other command are the person's.
    const theirs = { ...ours, command };
    await seed(path, { hooks: { SessionStart: [{ hooks: [theirs] }] } });
    const windows = { root, home, nodePath, platform: "win32" as const, harnesses: ["claude-code"] as const, cmdRuns: cmdThere };

    await registerHarnesses(windows);
    expect(((await readJson(path)).hooks as Record<string, unknown[]>).SessionStart).toEqual([{ hooks: [theirs] }, { hooks: [ours] }]);
    await unregisterHarnesses(windows);
    expect((await readJson(path)).hooks).toEqual({ SessionStart: [{ hooks: [theirs] }] });
  });

  it("registers Windows hooks through the exec-form launcher and replaces the cmd wrapper Git Bash mangles", async () => {
    const { home, root } = await fixture();
    const nodePath = await windowsNode(home, "nodejs");
    const hookPath = win32.join(root, "dist", "hosts", "claude", "claude-hook.js");
    const launcherPath = win32.join(root, "dist", "harness", "hook-launcher.js");
    const path = join(home, ".claude", "settings.json");
    // Claude Code passes shell-form hooks to Git Bash, which turns `/d /c` into drive paths so cmd reads the event JSON as commands.
    const cmdWrapper = `cmd /d /c "if exist "${nodePath}" ("${nodePath}" "${hookPath}") else (node "${hookPath}")"`;
    await seed(path, { hooks: { ...foreign.hooks, SessionStart: [{ hooks: [{ type: "command", command: cmdWrapper }] }] } });
    const windows = { root, home, nodePath, platform: "win32" as const, harnesses: ["claude-code"] as const, cmdRuns: cmdThere };

    await registerHarnesses(windows);
    // `node.exe` from PATH keeps the hook alive after a version manager removes the recorded node.
    const execEntry = cmdEntry(launcherPath, nodePath, hookPath);
    const hooks = (await readJson(path)).hooks as Record<string, unknown[]>;
    expect(hooks.SessionStart).toEqual([{ hooks: [execEntry] }]);
    expect(hooks.PreToolUse).toEqual([...foreign.hooks.PreToolUse, { matcher: "", hooks: [execEntry] }]);
    expect(JSON.stringify(hooks)).not.toContain("cmd /d /c");
    expect(change((await registerHarnesses(windows)).changes, "claude-code", "settings.json").action).toBe("unchanged");

    // `rerail install --refresh` records the new node.
    const upgradedNode = await windowsNode(home, "v24.9.0");
    await registerHarnesses({ ...windows, nodePath: upgradedNode });
    const upgraded = (await readJson(path)).hooks as Record<string, unknown[]>;
    expect(upgraded.SessionStart).toEqual([{ hooks: [cmdEntry(launcherPath, upgradedNode, hookPath)] }]);

    await unregisterHarnesses(windows);
    expect((await readJson(path)).hooks).toEqual(foreign.hooks);
  });

  /** `foreign`'s hooks, then one group per Claude Code event that runs `entry`, laid out as 0.1.3 and later write them. */
  function hooksWith(entry: unknown): Record<string, unknown[]> {
    const tools = ["PreToolUse", "PostToolUse", "PostToolUseFailure"];
    const events = ["SessionStart", "SessionEnd", "UserPromptSubmit", "MessageDisplay", ...tools, "Stop", "StopFailure", "SubagentStart", "SubagentStop"];
    const theirs: Record<string, unknown[]> = foreign.hooks;
    const ours = (event: string) => (tools.includes(event) ? { matcher: "", hooks: [entry] } : { hooks: [entry] });
    return Object.fromEntries(events.map(event => [event, [...(theirs[event] ?? []), ours(event)]]));
  }

  /** Writes every hook entry `from` in the settings at `path` as `to`. */
  async function rewriteEntries(path: string, from: unknown, to: unknown): Promise<void> {
    await writeFile(path, JSON.stringify(await readJson(path)).replaceAll(JSON.stringify(from), JSON.stringify(to)));
  }

  interface ReleasedEntries {
    options: RegistrationOptions & { home: string; nodePath: string };
    /** The entry 0.1.3 and 0.1.4 wrote for a recorded node. */
    released: (node: string) => unknown;
    /** The entry this version writes for it. */
    current: (node: string) => unknown;
    /** Records a newer node, as a Node upgrade does before `rerail install --refresh`. */
    upgrade: () => Promise<string>;
  }

  /** Set-up's three paths over the hooks an earlier version wrote: registration, removal, and a refresh. */
  async function checkReleasedEntries({ options, released, current, upgrade }: ReleasedEntries): Promise<void> {
    const path = join(options.home, ".claude", "settings.json");
    const fromRelease = async () => {
      await seed(path, foreign);
      await registerHarnesses(options);
      await rewriteEntries(path, current(options.nodePath), released(options.nodePath));
    };
    // Connected, as `rerail status` and the dashboard ask; set-up then writes one current entry per event.
    await fromRelease();
    const plan = await registerHarnesses({ ...options, dryRun: true, keepHookCommand: true });
    expect(change(plan.changes, "claude-code", "settings.json").action).toBe("unchanged");
    await registerHarnesses(options);
    expect((await readJson(path)).hooks).toEqual(hooksWith(current(options.nodePath)));

    // Removal leaves only the person's own hooks.
    await fromRelease();
    await unregisterHarnesses(options);
    expect((await readJson(path)).hooks).toEqual(foreign.hooks);

    await fromRelease();
    const upgraded = await upgrade();
    await registerHarnesses({ ...options, nodePath: upgraded });
    expect((await readJson(path)).hooks).toEqual(hooksWith(current(upgraded)));
  }

  it("replaces, refreshes and removes the Windows hook entries 0.1.3 and 0.1.4 wrote", async () => {
    const { home, root } = await fixture();
    const hookPath = win32.join(root, "dist", "hosts", "claude", "claude-hook.js");
    const launcherPath = win32.join(root, "dist", "harness", "hook-launcher.js");
    // 0.1.3 and 0.1.4 start the launcher with `node` from PATH, whichever node PATH finds first.
    const released = (node: string) => ({ type: "command", command: "node", args: [launcherPath, node, hookPath] });
    await checkReleasedEntries({
      options: { root, home, nodePath: await windowsNode(home, "recorded-node"), platform: "win32", harnesses: ["claude-code"], cmdRuns: cmdThere },
      released,
      current: node => cmdEntry(launcherPath, node, hookPath),
      upgrade: () => windowsNode(home, "v24.9.0"),
    });
  });

  it("replaces, refreshes and removes the hook entries 0.1.3 and 0.1.4 wrote off Windows", async ({ skip }) => {
    skip(WINDOWS, POSIX_SETUP);
    const { home, root, nodePath } = await fixture();
    const hookPath = join(root, "dist", "hosts", "claude", "claude-hook.js");
    await checkReleasedEntries({
      options: { root, home, nodePath, harnesses: ["claude-code"] },
      // The sh launcher 0.1.3 and 0.1.4 wrote, for paths that hold no character the shell reads.
      released: node => ({ type: "command", command: `sh -c 'if [ -x "$0" ]; then exec "$0" "$1"; fi; exec node "$1"' ${node} ${hookPath}` }),
      current: node => ({ type: "command", command: hookLine(node, root, "hosts/claude/claude-hook.js") }),
      upgrade: async () => "/opt/node-24.9.0/bin/node",
    });
  });

  it("aborts on invalid JSON without writing or backing up", async () => {
    const { home, root, nodePath } = await fixture();
    const path = join(home, ".claude", "settings.json");
    await mkdir(dirname(path), { recursive: true });
    await writeFile(path, "{ not json");
    await expect(registerHarnesses({ root, home, nodePath, harnesses: ["claude-code"] })).rejects.toThrow(path);
    expect(await readFile(path, "utf8")).toBe("{ not json");
    expect(await readdir(dirname(path))).toEqual(["settings.json"]);
  });

  it("refuses a hooks event that is not an array", async () => {
    const { home, root, nodePath } = await fixture();
    const path = join(home, ".claude", "settings.json");
    const original = await seed(path, { hooks: { Stop: { command: "x" } } });
    await expect(registerHarnesses({ root, home, nodePath, harnesses: ["claude-code"] })).rejects.toThrow("hooks.Stop");
    expect(await readFile(path, "utf8")).toBe(original);
  });
});

interface IsolationSettings {
  permissions?: { allow?: string[]; deny?: string[] };
  sandbox?: {
    enabled?: boolean;
    excludedCommands?: string[];
    filesystem?: { denyRead?: string[]; denyWrite?: string[]; allowRead?: string[] };
  };
}

async function readIsolation(path: string): Promise<IsolationSettings> {
  return await readJson(path) as IsolationSettings;
}

/**
 * Whether the absolute Read rules (`Read(//path)`) in `deny` keep the agent's file tools from `relativePath` below
 * `directory`, matched as gitignore patterns from the filesystem root.
 */
function readDenied(deny: readonly string[], directory: string, relativePath: string): boolean {
  const patterns = deny.filter(rule => rule.startsWith("Read(//")).map(rule => rule.slice("Read(//".length, -1));
  return ignore().add(patterns).ignores(join(directory, relativePath).slice(1));
}

describe("Claude Code data isolation", () => {
  async function isolationFixture(settings: unknown) {
    const { options, path, original } = await claudeFixture(settings);
    const rerailHome = join(dirname(options.home), "rerail-home");
    vi.stubEnv("RERAIL_HOME", rerailHome);
    return { options, path, original: original!, rerailHome, cache: join(options.home, ".cache", "rerail") };
  }

  const userSettings = {
    permissions: { allow: ["Bash(git:*)"], deny: ["Read(./.env)"] },
    sandbox: { enabled: true, filesystem: { denyRead: ["~/.aws"] }, excludedCommands: ["docker *"] },
  };

  it("denies the agent the Rerail home and the cache, lets Rerail's CLI out of the sandbox, and removal restores the file", async ({ skip }) => {
    skip(WINDOWS, POSIX_SETUP);
    const { options, path, original, rerailHome, cache } = await isolationFixture(userSettings);
    await registerHarnesses(options);
    const settings = await readIsolation(path);

    expect(settings.sandbox?.enabled).toBe(true);
    expect(settings.sandbox?.filesystem?.denyRead).toEqual(["~/.aws", rerailHome, cache]);
    expect(settings.sandbox?.filesystem?.denyWrite).toEqual([rerailHome, cache]);
    // Sandboxed commands may still read the installed package inside the denied home, and nothing else there.
    expect(settings.sandbox?.filesystem?.allowRead).toEqual([join(rerailHome, "current"), join(rerailHome, "versions")]);
    expect(settings.sandbox?.excludedCommands).toEqual([
      "docker *", `${options.nodePath} ${join(options.root, "dist", "cli", "cli.js")} *`, `${join(rerailHome, "bin", "rerail")} *`, "rerail *",
    ]);
    const deny = settings.permissions?.deny ?? [];
    expect(deny).toEqual(expect.arrayContaining(["Read(./.env)", `Edit(/${rerailHome}/**)`, `Edit(/${cache}/**)`, `Read(/${cache}/**)`]));
    expect(settings.permissions?.allow).toEqual(userSettings.permissions.allow);
    for (const data of ["access-token", "daemon.json", "rerail.sqlite", "rerail.sqlite-wal", "rerail.sqlite.pre-update", "daemon.log", "device-secrets/key", "profiles/work/rerail.sqlite"]) {
      expect(readDenied(deny, rerailHome, data)).toBe(true);
    }
    // `/rerail-create` has the agent read its skill, and files its references name, in the installed package.
    for (const code of ["current/skills/rerail-create/SKILL.md", "current/package.json", "versions/1.0.0/native/src/code_rule_dsl/capabilities.json"]) {
      expect(readDenied(deny, rerailHome, code)).toBe(false);
    }
    expect(readDenied(deny, cache, "content-v1.sqlite")).toBe(true);

    expect(change((await registerHarnesses(options)).changes, "claude-code", "settings.json").action).toBe("unchanged");
    expect(await readIsolation(path)).toEqual(settings);

    await unregisterHarnesses(options);
    expect(await readFile(path, "utf8")).toBe(original);
  });

  it("keeps an entry the person already had when Rerail's go, and removes the objects it created", async () => {
    const cacheRule = (home: string) => `Read(/${join(home, ".cache", "rerail")}/**)`;
    const { options, path } = await claudeFixture();
    const own = { theme: "dark", permissions: { deny: [cacheRule(options.home)] } };
    const original = await seed(path, own);
    vi.stubEnv("RERAIL_HOME", join(dirname(options.home), "rerail-home"));
    await registerHarnesses(options);
    expect((await readIsolation(path)).permissions?.deny?.filter(rule => rule === cacheRule(options.home))).toHaveLength(1);
    await unregisterHarnesses(options);
    expect(await readFile(path, "utf8")).toBe(original);
  });

  it("moves the denies to a new RERAIL_HOME when set-up runs again", async ({ skip }) => {
    skip(WINDOWS, POSIX_SETUP);
    const { options, path, original, rerailHome } = await isolationFixture(userSettings);
    await registerHarnesses(options);
    const moved = join(dirname(options.home), "moved-home");
    vi.stubEnv("RERAIL_HOME", moved);
    await registerHarnesses(options);
    const text = await readFile(path, "utf8");
    expect(text).not.toContain(rerailHome);
    const settings = await readIsolation(path);
    expect(settings.sandbox?.filesystem?.denyRead).toContain(moved);
    expect(settings.permissions?.deny).toContain(`Edit(/${moved}/**)`);
    await unregisterHarnesses(options);
    expect(await readFile(path, "utf8")).toBe(original);
  });

  it("leaves a Rerail home that holds the home directory open, and still denies the cache", async ({ skip }) => {
    skip(WINDOWS, POSIX_SETUP);
    const { options, path } = await claudeFixture();
    vi.stubEnv("RERAIL_HOME", options.home);
    await registerHarnesses(options);
    const settings = await readIsolation(path);
    const cache = join(options.home, ".cache", "rerail");
    expect(settings.sandbox?.filesystem?.denyRead).toEqual([cache]);
    expect(settings.sandbox?.filesystem?.denyWrite).toEqual([cache]);
    expect(settings.sandbox?.filesystem?.allowRead).toBeUndefined();
    expect(settings.permissions?.deny).toEqual([`Edit(/${cache}/**)`, `Read(/${cache}/**)`]);
  });

  it("writes only the file tools' rules on native Windows, where commands run unsandboxed", async () => {
    const { options, path, rerailHome } = await isolationFixture(undefined);
    await registerHarnesses({ ...options, platform: "win32" });
    const settings = await readIsolation(path);
    expect(settings.sandbox).toBeUndefined();
    // Claude Code matches a Windows path in POSIX form, its drive as a folder: `C:\Users\me` is `/c/Users/me`.
    const claudePath = rerailHome.replaceAll("\\", "/").replace(/^([A-Za-z]):/u, (_drive, letter: string) => `/${letter.toLowerCase()}`);
    expect(settings.permissions?.deny).toContain(`Edit(/${claudePath}/**)`);
  });

  it("keeps entries another root registered when removing this one", async () => {
    const { options, path } = await isolationFixture(userSettings);
    await registerHarnesses(options);
    const registered = await readFile(path, "utf8");
    const other = await packageInstall(options, "other");
    await unregisterHarnesses({ ...options, root: other });
    expect(await readIsolation(path)).toMatchObject(JSON.parse(registered) as object);
  });

  it("refuses a sandbox setting that is not an object without writing", async ({ skip }) => {
    skip(WINDOWS, POSIX_SETUP);
    const { options, path, original } = await isolationFixture({ sandbox: true });
    await expect(registerHarnesses(options)).rejects.toThrow(`"sandbox" in ${path}`);
    expect(await readFile(path, "utf8")).toBe(original);
  });
});

describe("Claude Code status-line ownership", () => {
  it("composes a command without copying it into settings, and restores all metadata", async ({ skip }) => {
    skip(WINDOWS, POSIX_SETUP);
    const statusLine = { type: "command", command: "sh ~/my-status.sh --compact", padding: 2, refreshInterval: 1000 };
    const { options, path, original } = await claudeFixture({ permissions: { allow: ["Read"] }, statusLine });
    const installedCommand = composedStatusCommand(options.nodePath, options.root);
    await registerHarnesses(options);
    expect((await readJson(path)).statusLine).toEqual({ ...statusLine, command: installedCommand });
    expect(readClaudeStatusCommand(options.home)).toEqual(statusLine);
    expect(await backups(path)).toHaveLength(1);

    await registerHarnesses(options);
    expect(readClaudeStatusCommand(options.home)).toEqual(statusLine);
    expect(await backups(path)).toHaveLength(1);
    await unregisterHarnesses(options);
    expect(await readFile(path, "utf8")).toBe(original);
    expect(readClaudeStatusRegistration(options.home)).toBeUndefined();
  });

  it("moves from a development root to a stable managed root without nesting or duplicate hooks", async ({ skip }) => {
    skip(WINDOWS, POSIX_SETUP);
    const statusLine = { type: "command", command: "printf user-status", padding: 0 };
    const { options, path } = await claudeFixture({ statusLine });
    await registerHarnesses(options);
    const managed = { ...options, root: join(options.home, ".rerail", "current"), nodePath: "/new/node" };
    await registerHarnesses(managed);
    const settings = await readJson(path);
    expect(settings.statusLine).toMatchObject({
      ...statusLine, command: composedStatusCommand(managed.nodePath, managed.root),
    });
    expect(readClaudeStatusCommand(options.home)).toEqual(statusLine);
    for (const groups of Object.values(settings.hooks as Record<string, { hooks: { command: string }[] }[]>)) {
      expect(groups).toHaveLength(1);
      expect(groups[0]?.hooks).toEqual([{ type: "command", command: hookLine(managed.nodePath, managed.root, "hosts/claude/claude-hook.js") }]);
    }
    await unregisterHarnesses(options);
    expect(await readJson(path)).toEqual(settings);
    await unregisterHarnesses(managed);
    expect(await readJson(path)).toEqual({ statusLine });
  });

  it("keeps a user's replacement command when unregistering", async () => {
    const { options, path } = await claudeFixture({ statusLine: { type: "command", command: "printf old" } });
    await registerHarnesses(options);
    const replacement = { type: "command", command: "printf new", padding: 3 };
    await seed(path, { ...await readJson(path), statusLine: replacement });
    await unregisterHarnesses(options);
    expect(await readJson(path)).toEqual({ statusLine: replacement });
    expect(readClaudeStatusCommand(options.home)).toBeUndefined();
  });

  it("composes a user's replacement on reinstall and keeps later metadata edits on removal", async () => {
    const { options, path } = await claudeFixture({ statusLine: { type: "command", command: "printf old" } });
    await registerHarnesses(options);
    const replacement = { type: "command", command: "printf new", padding: 3 };
    await seed(path, { ...await readJson(path), statusLine: replacement });
    await registerHarnesses(options);
    expect(readClaudeStatusCommand(options.home)).toEqual(replacement);
    const installed = await readJson(path);
    await seed(path, { ...installed, statusLine: { ...installed.statusLine as object, padding: 9 } });
    await unregisterHarnesses(options);
    expect(await readJson(path)).toEqual({ statusLine: { ...replacement, padding: 9 } });
  });

  it("does not resurrect a status line the user deleted after installation", async () => {
    const { options, path } = await claudeFixture({ statusLine: { type: "command", command: "printf old" } });
    await registerHarnesses(options);
    const installed = await readJson(path);
    delete installed.statusLine;
    await seed(path, installed);
    await unregisterHarnesses(options);
    expect(await readJson(path)).toEqual({});
    expect(readClaudeStatusCommand(options.home)).toBeUndefined();
  });

  it("rejects malformed status specifications before any harness or database write", async () => {
    const { options, path, original } = await claudeFixture({ statusLine: { type: "command", command: ["invalid"] } });
    await expect(registerHarnesses({ ...options, harnesses: ["omp", "claude-code"] })).rejects.toThrow("statusLine");
    expect(await readFile(path, "utf8")).toBe(original);
    expect(await backups(path)).toEqual([]);
    await expect(lstat(join(options.home, ".omp"))).rejects.toMatchObject({ code: "ENOENT" });
    await expect(lstat(claudeStatusDatabasePath(options.home))).rejects.toMatchObject({ code: "ENOENT" });
  });

  it("makes fresh readers and dry-run installs filesystem read-only", async () => {
    const { options, path } = await claudeFixture();
    expect(readClaudeStatusCommand(options.home)).toBeUndefined();
    await registerHarnesses({ ...options, dryRun: true });
    await expect(lstat(join(options.home, ".rerail"))).rejects.toMatchObject({ code: "ENOENT" });
    await expect(lstat(join(options.home, ".claude"))).rejects.toMatchObject({ code: "ENOENT" });
    await registerHarnesses(options);
    const registration = readClaudeStatusRegistration(options.home);
    const installed = await readFile(path, "utf8");
    await registerHarnesses({ ...options, root: join(options.home, ".rerail", "current"), dryRun: true });
    await unregisterHarnesses({ ...options, dryRun: true });
    expect(readClaudeStatusRegistration(options.home)).toEqual(registration);
    expect(await readFile(path, "utf8")).toBe(installed);
  });

  it.skipIf(WINDOWS).each(["rev-parse --show-toplevel", "worktree list --porcelain -z"])("stops before writing local settings when git %s gives no answer", async call => {
    const { options, cwdPath, rootPath, sharedPath } = await worktreeFixture();
    await seed(sharedPath, { statusLine: { type: "command", command: "printf shared" } });
    const engine = await vi.importActual<typeof import("../../src/engine/git.js")>("../../src/engine/git.js");
    const { runGit } = engine;
    vi.spyOn(engine, "runGit").mockImplementation((cwd, args) => args.join(" ") === call
      ? { status: 127, stdout: "", stderr: "loader failed" } : runGit(cwd, args));
    await expect(registerHarnesses(options)).rejects.toThrow(new Error(`git ${call}: exit status 127 (0x0000007F), signal none, stderr: loader failed`));
    await expect(lstat(cwdPath)).rejects.toMatchObject({ code: "ENOENT" });
    await expect(lstat(rootPath)).rejects.toMatchObject({ code: "ENOENT" });
  });

  it.skipIf(WINDOWS)("installs the local status line in the workspace when no Git program is found", async () => {
    const { options, cwdPath, rootPath, sharedPath } = await worktreeFixture();
    const shared = { type: "command", command: "printf shared" };
    await seed(sharedPath, { statusLine: shared });
    const engine = await vi.importActual<typeof import("../../src/engine/git.js")>("../../src/engine/git.js");
    vi.spyOn(engine, "runGit").mockImplementation(() => {
      throw new engine.GitUnavailableError(["/usr/bin/git"]);
    });
    await registerHarnesses(options);
    expect(readClaudeStatusCommand(options.home, cwdPath, options.workspaceDir)).toEqual(shared);
    await expect(lstat(rootPath)).rejects.toMatchObject({ code: "ENOENT" });
  });

  it.skipIf(WINDOWS)("installs the local status line in the workspace when Git is too old to list worktrees with -z", async () => {
    const { options, cwdPath, rootPath, sharedPath } = await worktreeFixture();
    const shared = { type: "command", command: "printf shared" };
    await seed(sharedPath, { statusLine: shared });
    const engine = await vi.importActual<typeof import("../../src/engine/git.js")>("../../src/engine/git.js");
    const { runGit } = engine;
    // Git 2.31 to 2.35 exit 129 for an unknown switch.
    vi.spyOn(engine, "runGit").mockImplementation((cwd, args) => args.join(" ") === "worktree list --porcelain -z"
      ? { status: 129, stdout: "", stderr: "error: unknown switch `z'" } : runGit(cwd, args));
    await registerHarnesses(options);
    expect(readClaudeStatusCommand(options.home, cwdPath, options.workspaceDir)).toEqual(shared);
    await expect(lstat(rootPath)).rejects.toMatchObject({ code: "ENOENT" });
  });

  it.skipIf(WINDOWS).each(["alone", "alongside other settings", "after the shared command goes"])("moves a generated local status line to the main checkout %s", async kind => {
    const { options, cwdPath, rootPath, sharedPath } = await worktreeFixture();
    const shared = { type: "command", command: "printf shared", padding: 2 };
    const other = { permissions: { allow: ["Read"] } };
    const mixed = kind === "alongside other settings";
    const removed = kind === "after the shared command goes";
    if (mixed) await seed(cwdPath, other);
    await seed(sharedPath, { statusLine: shared });
    // An earlier install used the workspace as if it were outside Git.
    const engine = await vi.importActual<typeof import("../../src/engine/git.js")>("../../src/engine/git.js");
    vi.spyOn(engine, "runGit").mockReturnValueOnce({ status: 128, stdout: "", stderr: "" });
    await registerHarnesses(options);
    expect(readClaudeStatusCommand(options.home, cwdPath, options.workspaceDir)).toEqual(shared);
    if (removed) await seed(sharedPath, {});
    await registerHarnesses(options);
    if (mixed) expect(await readJson(cwdPath)).toEqual(other);
    else await expect(lstat(cwdPath)).rejects.toMatchObject({ code: "ENOENT" });
    const statusLine = removed ? { type: "command", command: statusCommand(options.root) }
      : { ...shared, command: composedStatusCommand(options.nodePath, options.root, rootPath) };
    await expect(readJson(rootPath)).resolves.toEqual({ statusLine });
    expect(readClaudeStatusRegistration(options.home, cwdPath)).toBeUndefined();
  });

  it("uses the main checkout local command above worktree-local and shared commands", async ({ skip }) => {
    skip(WINDOWS, POSIX_SETUP);
    const { options, globalPath, rootPath, cwdPath, sharedPath } = await worktreeFixture();
    const globalStatus = { type: "command", command: "printf global", padding: 1 };
    const rootStatus = { type: "command", command: "printf root", padding: 4, refreshInterval: 700 };
    const rootSettings = { statusLine: rootStatus, permissions: { allow: ["Read"] }, hooks: { Stop: [] }, custom: "kept" };
    await seed(globalPath, { statusLine: globalStatus });
    await seed(rootPath, rootSettings);
    const cwdOriginal = await seed(cwdPath, { statusLine: { type: "command", command: "printf cwd" } });
    const sharedOriginal = await seed(sharedPath, { statusLine: { type: "command", command: "printf shared" } });
    await registerHarnesses(options);
    expect(await readJson(rootPath)).toEqual({
      ...rootSettings,
      statusLine: { ...rootStatus, command: composedStatusCommand(options.nodePath, options.root, rootPath) },
    });
    expect(readClaudeStatusCommand(options.home, rootPath)).toEqual(rootStatus);
    expect(readClaudeStatusCommand(options.home)).toEqual(globalStatus);
    expect(await readFile(cwdPath, "utf8")).toBe(cwdOriginal);
    expect(await readFile(sharedPath, "utf8")).toBe(sharedOriginal);
    const upgraded = { ...options, root: join(options.home, ".rerail", "current"), nodePath: "/new/node", workspaceDir: options.home };
    await registerHarnesses(upgraded);
    const installed = await readJson(rootPath);
    expect(installed.statusLine).toEqual({
      ...rootStatus, command: composedStatusCommand(upgraded.nodePath, upgraded.root, rootPath),
    });
    await registerHarnesses(upgraded);
    expect(await readJson(rootPath)).toEqual(installed);
    expect(readClaudeStatusCommand(options.home, rootPath)).toEqual(rootStatus);
    await unregisterHarnesses(options);
    expect(await readJson(rootPath)).toEqual(installed);
    await unregisterHarnesses(upgraded);
    expect(await readJson(rootPath)).toEqual(rootSettings);
    expect(await readJson(globalPath)).toEqual({ statusLine: globalStatus });
    expect(readClaudeStatusRegistration(options.home, rootPath)).toBeUndefined();
    expect(readClaudeStatusRegistration(options.home)).toBeUndefined();
  });

  it("locally composes shared settings without modifying them and restores inheritance", async () => {
    const { options, sharedPath, rootPath: localPath, mainSharedPath } = await worktreeFixture();
    const statusLine = { type: "command", command: "printf shared", padding: 2 };
    const sharedOriginal = await seed(sharedPath, { statusLine, permissions: { deny: ["Write"] } });
    await seed(localPath, { permissions: { allow: ["Read"] } });
    await seed(mainSharedPath, { statusLine: { type: "command", command: "printf from-A" } });
    await registerHarnesses({ ...options, workspaceDir: options.main });
    await registerHarnesses(options);
    expect(readClaudeStatusCommand(options.home, localPath, options.workspaceDir)).toEqual(statusLine);
    const changed = { ...statusLine, command: "printf changed-A" };
    await seed(mainSharedPath, { statusLine: changed });
    expect(readClaudeStatusCommand(options.home, localPath, options.main)).toEqual(changed);
    await registerHarnesses({ ...options, workspaceDir: options.main });
    expect(readClaudeStatusCommand(options.home, localPath, options.main)).toEqual(changed);
    await registerHarnesses(options);
    await unregisterHarnesses(options);
    expect(await readJson(localPath)).toEqual({ permissions: { allow: ["Read"] } });
    expect(await readFile(sharedPath, "utf8")).toBe(sharedOriginal);
  });

  it("keeps later project replacements independent from global restoration", async () => {
    const { options, rootPath: path, globalPath } = await worktreeFixture();
    const globalStatus = { type: "command", command: "printf global" };
    await seed(globalPath, { statusLine: globalStatus });
    await seed(path, { statusLine: { type: "command", command: "printf original" } });
    await registerHarnesses(options);
    const replacement = { statusLine: { type: "command", command: "printf replacement", padding: 8 }, custom: true };
    await seed(path, replacement);
    await unregisterHarnesses({ ...options, workspaceDir: options.home });
    expect(await readJson(path)).toEqual(replacement);
    expect(await readJson(globalPath)).toEqual({ statusLine: globalStatus });
    expect(readClaudeStatusRegistration(options.home, path)).toBeUndefined();
  });

  it("uses cwd-local settings on Windows and when the Git root is home", async () => {
    const { options, rootPath, cwdPath: localPath } = await worktreeFixture();
    const rootOriginal = await seed(rootPath, { statusLine: { type: "command", command: "printf root" } });
    const localStatus = { type: "command", command: "printf cwd" };
    await seed(localPath, { statusLine: localStatus });
    const windows = { ...options, platform: "win32" as const };
    await registerHarnesses(windows);
    expect(readClaudeStatusCommand(options.home, localPath)).toEqual(localStatus);
    expect(await readFile(rootPath, "utf8")).toBe(rootOriginal);
    await unregisterHarnesses(windows);
    await registerHarnesses({ ...options, home: options.main });
    expect(readClaudeStatusCommand(options.main, localPath)).toEqual(localStatus);
    expect(await readFile(rootPath, "utf8")).toBe(rootOriginal);
  });

  it("preflights project status before global writes and refuses another package's wrapper", async ({ skip }) => {
    skip(WINDOWS, POSIX_SETUP);
    const { options, rootPath: path } = await worktreeFixture();
    const foreign = await packageInstall(options, "foreign", "another-package");
    const original = await seed(path, { statusLine: { type: "command", command: `/old/node ${join(foreign, "dist", "hosts", "claude", "claude-status.js")} ${path}` } });
    await expect(registerHarnesses(options)).rejects.toThrow("registration ownership is missing");
    expect(await readFile(path, "utf8")).toBe(original);
    await expect(lstat(join(options.home, ".claude"))).rejects.toMatchObject({ code: "ENOENT" });
    await expect(lstat(claudeStatusDatabasePath(options.home))).rejects.toMatchObject({ code: "ENOENT" });
  });

  // Deleting an install's home leaves its generated entries behind with nothing to run; setup replaces them.
  it("replaces the status line, hooks and MCP bridge of an install that is gone, and keeps a foreign package's", async ({ skip }) => {
    skip(WINDOWS, POSIX_SETUP);
    const options = { ...await fixture(), harnesses: ["claude-code", "codex", "cursor", "omp"] as const };
    const gone = join(dirname(options.home), "deleted-home", "current");
    const foreign = await packageInstall(options, "foreign", "another-package");
    const settingsPath = join(options.home, ".claude", "settings.json");
    const statusLine = { type: "command", command: `/old/node ${join(gone, "dist", "hosts", "claude", "claude-status.js")}`, padding: 2 };
    await seed(settingsPath, {
      statusLine,
      hooks: { Stop: [{ hooks: [{ type: "command", command: hookLine("/old/node", gone, "hosts/claude/claude-hook.js") }] }] },
    });
    const foreignCodexHook = { type: "command", command: hookLine("/old/node", foreign, "hosts/codex/codex-hook.js") };
    await seed(join(options.home, ".codex", "hooks.json"), {
      hooks: { Stop: [{ hooks: [{ type: "command", command: hookLine("/old/node", gone, "hosts/codex/codex-hook.js") }, foreignCodexHook] }] },
    });
    await seed(join(options.home, ".cursor", "hooks.json"), {
      version: 1, hooks: { stop: [{ command: hookLine("/old/node", gone, "hosts/cursor/cursor-hook.js") }] },
    });
    const foreignBridge = { command: "/old/node", args: [join(foreign, "dist", "cli", "cli.js"), "mcp-bridge"] };
    const mcpPath = join(options.home, ".omp", "agent", "mcp.json");
    await seed(mcpPath, { mcpServers: { previous: { command: "/old/node", args: [join(gone, "dist", "cli", "cli.js"), "mcp-bridge"] }, foreign: foreignBridge } });

    await registerHarnesses(options);
    const settings = await readJson(settingsPath);
    expect(settings.statusLine).toEqual({ ...statusLine, command: statusCommand(options.root) });
    expect(readClaudeStatusRegistration(options.home)).toMatchObject({ previous: null });
    expect((settings.hooks as Record<string, unknown>).Stop)
      .toEqual([{ hooks: [{ type: "command", command: hookLine(options.nodePath, options.root, "hosts/claude/claude-hook.js") }] }]);
    expect(((await readJson(join(options.home, ".codex", "hooks.json"))).hooks as Record<string, unknown>).Stop).toEqual([
      { hooks: [foreignCodexHook] },
      { hooks: [{ type: "command", command: hookLine(options.nodePath, options.root, "hosts/codex/codex-hook.js") }] },
    ]);
    expect(((await readJson(join(options.home, ".cursor", "hooks.json"))).hooks as Record<string, unknown>).stop)
      .toEqual([{ command: hookLine(options.nodePath, options.root, "hosts/cursor/cursor-hook.js") }]);
    expect(await readJson(mcpPath)).toEqual({
      mcpServers: { foreign: foreignBridge, rerail: { command: options.nodePath, args: [join(options.root, "dist", "cli", "cli.js"), "mcp-bridge"] } },
    });
  });

  it("replaces the status line and hooks of another install of this package that this home has no record of", async ({ skip }) => {
    skip(WINDOWS, POSIX_SETUP);
    const { options, path } = await claudeFixture();
    const other = await packageInstall(options, "elsewhere");
    const replaced = { type: "command", command: `/old/node ${join(other, "dist", "hosts", "claude", "claude-status.js")}`, padding: 2, refreshInterval: 3 };
    await seed(path, {
      statusLine: replaced,
      hooks: { Stop: [{ hooks: [{ type: "command", command: hookLine("/old/node", other, "hosts/claude/claude-hook.js") }] }] },
    });
    await registerHarnesses(options);
    const installed = await readJson(path);
    expect(installed.statusLine).toEqual({ ...replaced, command: statusCommand(options.root) });
    expect(readClaudeStatusRegistration(options.home)).toMatchObject({ previous: null });
    expect(readClaudeStatusRegistration(options.home)?.previousInherited).toBeUndefined();
    expect(readClaudeStatusCommand(options.home)).toBeUndefined();
    for (const groups of Object.values(installed.hooks as Record<string, { hooks: { command: string }[] }[]>)) {
      expect(groups).toHaveLength(1);
      expect(groups[0]?.hooks).toEqual([{ type: "command", command: hookLine(options.nodePath, options.root, "hosts/claude/claude-hook.js") }]);
    }
    await registerHarnesses(options);
    expect(await readJson(path)).toEqual(installed);
    await unregisterHarnesses(options);
    expect((await readJson(path)).statusLine).toBeUndefined();
    expect(readClaudeStatusRegistration(options.home)).toBeUndefined();
  });

  it("replaces its own status line when this home has no record of it", async ({ skip }) => {
    skip(WINDOWS, POSIX_SETUP);
    const { options, path } = await claudeFixture();
    const installedCommand = statusCommand(options.root);
    await seed(path, { statusLine: { type: "command", command: installedCommand } });
    await registerHarnesses(options);
    expect((await readJson(path)).statusLine).toEqual({ type: "command", command: installedCommand });
    expect(readClaudeStatusRegistration(options.home)).toMatchObject({ installedCommand, previous: null });
    await unregisterHarnesses(options);
    expect((await readJson(path)).statusLine).toBeUndefined();
  });

  it("sets no refresh interval, so Claude Code runs the status line on its own events only", async ({ skip }) => {
    skip(WINDOWS, POSIX_SETUP);
    const { options, path } = await claudeFixture();
    await registerHarnesses(options);
    expect((await readJson(path)).statusLine).toEqual({ type: "command", command: statusCommand(options.root) });
    // Windows still starts node, and gets no interval either.
    const windows = await claudeFixture();
    await registerHarnesses({ ...windows.options, platform: "win32" });
    expect((await readJson(windows.path)).statusLine).not.toHaveProperty("refreshInterval");
  });

  it("takes out the 5 second interval an earlier version set, once, and keeps an interval that is the person's", async ({ skip }) => {
    skip(WINDOWS, POSIX_SETUP);
    const legacy = async (previous: ClaudeStatusLine | null, installed: Record<string, unknown>) => {
      const { options, path } = await claudeFixture();
      const installedCommand = legacyStatusCommand(options.nodePath, options.root);
      await writeClaudeStatusRegistration(options.home, { settingsPath: path, installedRoot: options.root, installedCommand, previous },
        async () => { await seed(path, { statusLine: { ...previous, type: "command", command: installedCommand, ...installed } }); }, path);
      await registerHarnesses(options);
      return { options, path, statusLine: (await readJson(path)).statusLine };
    };
    // Rerail's own: no status line before it, or one with no interval.
    const alone = await legacy(null, { refreshInterval: 5 });
    expect(alone.statusLine).toEqual({ type: "command", command: statusCommand(alone.options.root) });
    const mine = { type: "command" as const, command: "printf mine", padding: 1 };
    const composed = await legacy(mine, { refreshInterval: 5 });
    expect(composed.statusLine).toEqual({ ...mine, command: composedStatusCommand(composed.options.nodePath, composed.options.root) });
    // The person's: the interval their own status line had, and one they set on Rerail's since.
    expect((await legacy({ ...mine, refreshInterval: 5 }, {})).statusLine).toMatchObject({ refreshInterval: 5 });
    expect((await legacy(mine, { refreshInterval: 9 })).statusLine).toMatchObject({ refreshInterval: 9 });
    // Once: five seconds set after the move to the status script are the person's too.
    await seed(alone.path, { statusLine: { ...alone.statusLine as object, refreshInterval: 5 } });
    await registerHarnesses(alone.options);
    expect((await readJson(alone.path)).statusLine).toMatchObject({ refreshInterval: 5 });
    await unregisterHarnesses(composed.options);
    expect(await readJson(composed.path)).toEqual({ statusLine: mine });
  });

  it("restores a status line without the interval an earlier version set on it, when that version's registration is removed", async ({ skip }) => {
    skip(WINDOWS, POSIX_SETUP);
    const { options, path } = await claudeFixture();
    const previous = { type: "command" as const, command: "printf mine" };
    const installedCommand = legacyStatusCommand(options.nodePath, options.root);
    await writeClaudeStatusRegistration(options.home, { settingsPath: path, installedRoot: options.root, installedCommand, previous },
      async () => { await seed(path, { statusLine: { type: "command", command: installedCommand, refreshInterval: 5 } }); }, path);
    await unregisterHarnesses(options);
    expect(await readJson(path)).toEqual({ statusLine: previous });
  });

  it("registers a status line that prints the file the daemon keeps for the session, starting no program", async ({ skip }) => {
    skip(WINDOWS, POSIX_SETUP);
    const { options, path } = await claudeFixture();
    // The package's status script, where the registered command has the shell read it.
    await mkdir(join(options.root, "dist", "hosts", "claude"), { recursive: true });
    await copyFile(join(process.cwd(), "src", "hosts", "claude", "claude-status.sh"), join(options.root, ENTRY_POINTS.claudeStatusShell));
    await registerHarnesses(options);
    const { command } = (await readJson(path)).statusLine as { command: string };
    const status = join(options.home, ".rerail", STATUS_LINES_FOLDER);
    await mkdir(status, { recursive: true });
    await writeFile(join(status, "session-one"), "24-bit colour\n256 colours\nno colour\n");
    // As Claude Code runs it: `/bin/sh -c <command>`, the session as JSON on stdin. The empty PATH holds no node, or
    // anything else, to start.
    const run = spawnSync("/bin/sh", ["-c", command], {
      input: JSON.stringify({ session_id: "session-one", cwd: options.home }), encoding: "utf8",
      env: { PATH: "", HOME: options.home, NO_COLOR: "1" },
    });
    expect({ stdout: run.stdout, stderr: run.stderr, status: run.status }).toEqual({ stdout: "no colour\n", stderr: "", status: 0 });
  });

  it("replaces another install's status line inherited from shared project settings without inheriting it again", async ({ skip }) => {
    skip(WINDOWS, POSIX_SETUP);
    const { options, sharedPath, rootPath: localPath } = await worktreeFixture();
    const other = await packageInstall(options, "elsewhere");
    const sharedOriginal = await seed(sharedPath, {
      statusLine: { type: "command", command: `/old/node ${join(other, "dist", "hosts", "claude", "claude-status.js")} ${sharedPath}` },
    });
    await registerHarnesses(options);
    expect((await readJson(localPath)).statusLine).toEqual({
      type: "command", command: statusCommand(options.root),
    });
    const registration = readClaudeStatusRegistration(options.home, localPath);
    expect(registration).toMatchObject({ previous: null });
    expect(registration?.previousInherited).toBeUndefined();
    expect(readClaudeStatusCommand(options.home, localPath, options.workspaceDir)).toBeUndefined();
    await unregisterHarnesses(options);
    expect((await readJson(localPath)).statusLine).toBeUndefined();
    expect(await readFile(sharedPath, "utf8")).toBe(sharedOriginal);
  });

  it("replaces another install's project status line and refuses one whose script belongs to a different package", async ({ skip }) => {
    skip(WINDOWS, POSIX_SETUP);
    const { options, rootPath: path } = await worktreeFixture();
    const other = await packageInstall(options, "elsewhere");
    await seed(path, { statusLine: { type: "command", command: `/old/node ${join(other, "dist", "hosts", "claude", "claude-status.js")} ${path}` } });
    await registerHarnesses(options);
    expect((await readJson(path)).statusLine).toEqual({
      type: "command", command: statusCommand(options.root),
    });
    expect(readClaudeStatusRegistration(options.home, path)).toMatchObject({ previous: null });
    expect(readClaudeStatusCommand(options.home, path)).toBeUndefined();
    await unregisterHarnesses(options);
    expect(await readJson(path)).toEqual({});

    const foreign = await packageInstall(options, "foreign", "another-package");
    const original = await seed(path, { statusLine: { type: "command", command: `/old/node ${join(foreign, "dist", "hosts", "claude", "claude-status.js")} ${path}` } });
    await expect(registerHarnesses(options)).rejects.toThrow("registration ownership is missing");
    expect(await readFile(path, "utf8")).toBe(original);
    expect(readClaudeStatusRegistration(options.home, path)).toBeUndefined();
  });

  it("keeps scoped recovery isolated on settings write and restore failures", async ({ skip }) => {
    skip(WINDOWS, POSIX_SETUP);
    const { options, rootPath: path } = await worktreeFixture();
    const statusLine = { type: "command", command: "printf project" };
    await seed(path, { statusLine });
    await registerHarnesses(options);
    const global = readClaudeStatusRegistration(options.home);
    const project = readClaudeStatusRegistration(options.home, path)!;
    const database = openSqliteDatabase(claudeStatusDatabasePath(options.home));
    try {
      expect(database.all(sql`SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name`)).toEqual([
        { name: "harness_added_settings_entries" }, { name: "harness_status_lines" },
      ]);
      // Former installations used project-version stamps; recovery must ignore those versions.
      database.run(sql`PRAGMA user_version = 999`);
    } finally { database.$client.close(); }
    await expect(writeClaudeStatusRegistration(options.home, {
      ...project, previous: { type: "command", command: "printf replacement" },
    }, async () => { throw new Error("write failed"); })).rejects.toThrow("write failed");
    expect(readClaudeStatusRegistration(options.home, path)).toEqual(project);
    await expect(writeClaudeStatusRegistration(options.home, undefined, async () => {
      throw new Error("restore failed");
    }, path)).rejects.toThrow("restore failed");
    expect(readClaudeStatusCommand(options.home, path)).toEqual(statusLine);
    expect(readClaudeStatusRegistration(options.home)).toEqual(global);
  });

  it("does not create local settings when no native override exists", async () => {
    const { options } = await worktreeFixture();
    await registerHarnesses(options);
    await expect(lstat(join(options.main, ".claude"))).rejects.toMatchObject({ code: "ENOENT" });
    await expect(lstat(join(options.workspaceDir, ".claude"))).rejects.toMatchObject({ code: "ENOENT" });
  });

  it("automatically installs project status from the standard install command cwd", async ({ skip }) => {
    skip(WINDOWS, POSIX_SETUP);
    const { options, rootPath: path } = await worktreeFixture();
    const statusLine = { type: "command", command: "printf local" };
    await seed(path, { statusLine });
    stubUserHome(options.home);
    vi.spyOn(process, "cwd").mockReturnValue(options.workspaceDir);
    vi.spyOn(process.stdout, "write").mockReturnValue(true);
    const home = join(options.home, ".rerail");
    const updater = new ManagedUpdater({ home, packageRoot: options.root, packageVersion: "1.0.0" });
    await runInstallCommand(["--root", options.root, "--agents", "claude-code"], { home, packageRoot: options.root, updater });
    expect(readClaudeStatusCommand(options.home, path)).toEqual(statusLine);
  });

  it("composes an old cwd-local override when root-local has no status key", async ({ skip }) => {
    skip(WINDOWS, POSIX_SETUP);
    const { options, cwdPath: path, rootPath } = await worktreeFixture();
    const rootOriginal = await seed(rootPath, { permissions: { allow: ["Read"] } });
    const statusLine = { type: "command", command: "printf cwd", padding: 0 };
    await seed(path, { statusLine });
    await registerHarnesses(options);
    expect(readClaudeStatusCommand(options.home, path)).toEqual(statusLine);
    expect((await readJson(path)).statusLine).toMatchObject({
      ...statusLine, command: composedStatusCommand(options.nodePath, options.root, path),
    });
    expect(await readFile(rootPath, "utf8")).toBe(rootOriginal);
    await unregisterHarnesses(options);
    expect(await readJson(path)).toEqual({ statusLine });
  });

  it.skipIf(process.getuid === undefined)("keeps local settings at cwd when the Git root is not owned by the user", async () => {
    const { options, rootPath, cwdPath: path } = await worktreeFixture();
    const rootOriginal = await seed(rootPath, { statusLine: { type: "command", command: "printf root" } });
    const statusLine = { type: "command", command: "printf cwd" };
    await seed(path, { statusLine });
    vi.spyOn(process, "getuid").mockReturnValue((process.getuid?.() ?? 0) + 1);
    await registerHarnesses(options);
    expect(readClaudeStatusCommand(options.home, path)).toEqual(statusLine);
    expect(await readFile(rootPath, "utf8")).toBe(rootOriginal);
  });
});

describe("Claude Code commands", () => {
  const options = ["claude-code"] as const;
  const commandFiles = RERAIL_COMMANDS.map(({ name }) => `${name}.md`).sort();

  it("writes every Rerail command with exact grants, is idempotent, and unregister deletes them", async ({ skip }) => {
    skip(WINDOWS, POSIX_SETUP);
    const { home, root, nodePath } = await fixture();
    const directory = join(home, ".claude", "commands");
    const command = `${nodePath} ${join(root, "dist", "cli", "cli.js")}`;
    const read = (name: string): Promise<string> => readFile(join(directory, `${name}.md`), "utf8");

    const first = await registerHarnesses({ root, home, nodePath, harnesses: options });
    for (const file of commandFiles) expect(change(first.changes, "claude-code", file).action).toBe("created");
    expect((await readdir(directory)).sort()).toEqual(commandFiles);
    for (const file of commandFiles) {
      const text = await readFile(join(directory, file), "utf8");
      // Enumerated per invocation: no command may run `daemon`, `mcp-bridge` or anything else the launcher offers.
      expect(text).not.toContain(`Bash(${command} *)`);
      // `rules import` replaces the person's rules, and is theirs: no grant reaches it.
      const allowed = [...(text.match(/^allowed-tools: (.*)$/mu)?.[1] ?? "").matchAll(/Bash\((.*?)\)(?:, |$)/gu)].map(match => match[1]!);
      for (const line of [`${command} rules import rules.json`]) {
        expect(allowed.filter(pattern => pattern.endsWith(" *") ? line.startsWith(pattern.slice(0, -1)) : line === pattern)).toEqual([]);
      }
    }

    const overview = await read("rerail");
    expect(overview).toContain(`allowed-tools: Bash(${command} session claude-code *)\n`);
    expect(overview).toContain(`\n${command} session claude-code '\${CLAUDE_SESSION_ID}'\n`);
    // `/rerail-help` is `/rerail` under another name: the same run and grant, only its menu description differs.
    const description = /^description: .*\n/mu;
    expect((await read("rerail-help")).replace(description, "")).toBe(overview.replace(description, ""));
    const stop = await read("rerail-stop");
    expect(stop).toContain(`allowed-tools: Bash(${command} stop claude-code *)\n`);
    expect(stop).toContain(`\n${command} stop claude-code '\${CLAUDE_SESSION_ID}'\n`);
    const update = await read("rerail-update");
    expect(update).toContain(`allowed-tools: Bash(${command} update)\n`);
    expect(update).toContain(`\n${command} update\n`);
    const start = await read("rerail-start");
    expect(start).toContain(`\n${command} start --relay\n`);
    expect(start).not.toContain("recommended rule packs");
    const manage = await read("rerail-manage");
    expect(manage).toContain(`allowed-tools: Bash(${command} manage --print), Bash(${command} manage)\n`);
    // One `manage` for every case: the daemon opens the page, as an Orca tab under Orca, else in the desktop browser.
    expect(manage).toContain(`\n${command} manage\n`);
    expect(manage).toContain("Under Orca (`ORCA_TAB_ID` set) the page opens as a tab in the Orca window, else in the desktop browser.");
    // The command's own words, whether the page opened or not; the URL it prints carries no access code.
    expect(manage).toContain("Relay exactly what that command printed, word for word");
    expect(manage).toContain("For another browser, run `rerail manage` in a terminal.");
    const create = await read("rerail-create");
    expect(create).toContain(
      `allowed-tools: Bash(${command} rules evidence *), Bash(${command} rules show *), Bash(${command} rules test *), Bash(${command} rules add *)\n`,
    );
    expect(create).toContain("\"$ARGUMENTS\"");
    expect(create).toContain(`Read ${root}/skills/rerail-create/SKILL.md and follow it.`);
    // The removal is never pre-approved: Claude Code asks the person before it runs.
    const uninstall = await read("rerail-uninstall");
    expect(uninstall).toContain(`allowed-tools: Bash(${command} install --remove --keep-data --dry-run), Bash(${command} install --remove --delete-data --dry-run)\n`);
    // Each answer runs with its own flag, so the removal never falls back on a default the person did not pick.
    expect(uninstall).toContain(`\n${command} install --remove --keep-data\n`);
    expect(uninstall).toContain(`\n${command} install --remove --delete-data\n`);
    expect(uninstall).not.toContain(`\n${command} install --remove\n`);
    expect(uninstall).toContain("Uninstall Rerail from this computer?\n\n  Removes   /rerail commands, hooks and the status line\n");
    expect(uninstall).toContain("Your data is the rules kept on this computer, the history and the settings, in <Rerail home>.\n");
    expect(uninstall).toContain("  1. Uninstall and keep my data\n     it stays in <Rerail home>; set Rerail up again to get it back\n");
    expect(uninstall).toContain("  2. Remove everything\n     deletes it too; this cannot be undone; it deletes:\n");
    expect(uninstall).toContain("Do not choose for them.");
    expect(uninstall).toContain("  Restart your coding agents to finish.\n");
    const showMe = await read("rerail-show-me");
    expect(showMe).toContain(`allowed-tools: Bash(${command} show-me --json), Bash(${command} show-me --cleanup)\n`);
    expect(showMe).toContain("with your file edit or write tool");

    const second = await registerHarnesses({ root, home, nodePath, harnesses: options });
    for (const file of commandFiles) expect(change(second.changes, "claude-code", file).action).toBe("unchanged");

    const removed = await unregisterHarnesses({ root, home, nodePath, harnesses: options });
    for (const file of commandFiles) expect(change(removed.changes, "claude-code", file).action).toBe("updated");
    expect(await readdir(directory)).toEqual([]);

    const again = await unregisterHarnesses({ root, home, nodePath, harnesses: options });
    expect(change(again.changes, "claude-code", "rerail.md").action).toBe("unchanged");
  });

  it("lets /rerail-start relay each set-up question and run the printed answer command without a prompt", async ({ skip }) => {
    skip(WINDOWS, POSIX_SETUP);
    const { home, root, nodePath } = await fixture();
    const rerailHome = join(home, "rerail home");
    vi.stubEnv("RERAIL_HOME", rerailHome);
    await registerHarnesses({ root, home, nodePath, harnesses: options });
    const start = await readFile(join(home, ".claude", "commands", "rerail-start.md"), "utf8");
    const allowed = [...(start.match(/^allowed-tools: (.*)$/mu)?.[1] ?? "").matchAll(/Bash\((.*?)\)(?:, |$)/gu)].map(match => match[1]!);
    // Claude Code's `Bash(<prefix> *)` grants every command that starts with the prefix and a space.
    const granted = (line: string): boolean => allowed.some(pattern =>
      pattern.endsWith(" *") ? line.startsWith(pattern.slice(0, -1)) : line === pattern);
    // What set-up prints in the agent lane: the question, then one numbered command per answer, each run as set-up prints it.
    const context = { home: rerailHome, packageRoot: root, updater: new ManagedUpdater({ home: rerailHome, packageRoot: root, packageVersion: "1.0.0" }) };
    const answers = (): string[] => renderQuestion(readRepoQuestion({
      repoName: "acme-web",
      repoPath: "/code/acme-web",
      setupCommand: setupAnswerCommand(context, { relay: true })!,
    }), "agent").split("\n").filter(line => /^\d+\. .* setup /u.test(line)).map(line => line.replace(/^\d+\. /u, ""));

    const bareAnswers = answers();
    await mkdir(dirname(context.updater.launcherPath), { recursive: true });
    await writeFile(context.updater.launcherPath, "");
    const launcherAnswers = answers();
    expect(launcherAnswers).toHaveLength(3);
    expect(bareAnswers).toHaveLength(3);
    for (const line of [...launcherAnswers, ...bareAnswers]) expect(granted(line), line).toBe(true);
    expect(granted(`${nodePath} ${join(root, "dist", "cli", "cli.js")} start --relay`)).toBe(true);
    expect(granted(`${shellWord("posix", join(rerailHome, "bin", "rerail"))} daemon stop`)).toBe(false);

    expect(start).toContain("relay it to the person as written and wait for their reply");
    expect(start).toContain("run only the one command the output gives for that answer");
  });

  it("starts no Windows answer with rerail.cmd, whose arguments cmd.exe reads again, and grants the Git Bash one", async () => {
    const { home, root, nodePath } = await fixture();
    const rerailHome = join(home, "rerail home");
    vi.stubEnv("RERAIL_HOME", rerailHome);
    await registerHarnesses({ root, home, nodePath, platform: "win32", harnesses: options });
    const start = await readFile(join(home, ".claude", "commands", "rerail-start.md"), "utf8");
    const allowed = [...(start.match(/^allowed-tools: (.*)$/mu)?.[1] ?? "").matchAll(/Bash\((.*?)\)(?:, |$)/gu)].map(match => match[1]!);
    // What set-up writes on Windows: rerail.cmd, the sh launcher Git Bash runs beside it, and the CLI both run.
    const updater = new ManagedUpdater({ home: rerailHome, packageRoot: root, packageVersion: "1.0.0", platform: "win32" });
    const shLauncher = join(rerailHome, "bin", "rerail");
    const cli = join(updater.currentLink, ENTRY_POINTS.cli);
    for (const path of [updater.launcherPath, shLauncher, cli]) {
      await mkdir(dirname(path), { recursive: true });
      await writeFile(path, "");
    }
    const context = { home: rerailHome, packageRoot: root, updater };

    // cmd.exe would end the command at the `&` of a folder named `C:\code\R&D` and run the rest, and expand `%NAME%`.
    const answer = setupAnswerCommand(context, { relay: true })!;
    const command = commandLine(answer.shell, answer.words);
    expect(command).toBe(`${shellWord("posix", shLauncher)} setup --relay`);
    expect(allowed).toContain(`${command} *`);
    // Codex and Cursor run the answers in PowerShell, which refuses a line that starts with a quoted path.
    const powershell = setupAnswerCommand(context, { relay: true, powershell: true })!;
    expect(commandLine(powershell.shell, powershell.words))
      .toBe(`& ${shellWord("powershell", pinnedNodePath())} ${shellWord("powershell", cli)} setup --relay --powershell`);
    for (const { words } of [answer, powershell]) expect(words[0]).not.toMatch(/\.(?:cmd|bat)$/iu);
  });

  it("starts a PowerShell answer with this run's node and CLI until set-up has installed one, never with a bare rerail", async () => {
    const { home, root } = await fixture();
    const rerailHome = join(home, "rerail home");
    // Nothing installed yet: in PowerShell a bare `rerail` is rerail.cmd, whose arguments cmd.exe reads again.
    const updater = new ManagedUpdater({ home: rerailHome, packageRoot: root, packageVersion: "1.0.0", platform: "win32" });
    const powershell = setupAnswerCommand({ home: rerailHome, packageRoot: root, updater }, { relay: true, powershell: true })!;
    expect(commandLine(powershell.shell, powershell.words))
      .toBe(`& ${shellWord("powershell", pinnedNodePath())} ${shellWord("powershell", join(root, ENTRY_POINTS.cli))} setup --relay --powershell`);
  });

  it("writes Codex's and Cursor's commands on Windows for PowerShell, and Claude Code's for Git Bash", async () => {
    const { home, root } = await fixture();
    const nodePath = String.raw`C:\Program Files\nodejs\node.exe`;
    await registerHarnesses({ root, home, nodePath, platform: "win32", harnesses: ["claude-code", "cursor", "codex"] });
    const cli = win32.join(root, "dist", "cli", "cli.js");
    // PowerShell's call operator, then each path quoted where PowerShell would read it: a space, and `@neralabs`.
    const powershell = `& '${nodePath}' '${cli}'`;
    const codexManage = await readFile(join(home, ".codex", "skills", "rerail-manage", "SKILL.md"), "utf8");
    const cursorStart = await readFile(join(home, ".cursor", "commands", "rerail-start.md"), "utf8");
    const claudeStart = await readFile(join(home, ".claude", "commands", "rerail-start.md"), "utf8");
    expect(codexManage).toContain(`${powershell} manage`);
    expect(codexManage).toContain("After its output, add: The URL shows the dashboard only in a browser connected to Rerail since its daemon last started.");
    expect(cursorStart).toContain(`${powershell} start --relay --powershell`);
    expect(claudeStart).toContain(`'${nodePath}' '${cli}' start --relay\n`);
    expect(claudeStart).not.toContain("--powershell");
    const codexShowMe = await readFile(join(home, ".codex", "skills", "rerail-show-me", "SKILL.md"), "utf8");
    expect(codexShowMe).toContain(`${powershell} show-me --json`);
  });

  it("writes Claude Code's Windows commands with words Git Bash reads as they are: a `$`, a backtick, a UNC path", async () => {
    const { home, root } = await fixture();
    const nodePath = "\\\\server\\share\\$work\\`x`\\node.exe";
    await registerHarnesses({ root, home, nodePath, platform: "win32", harnesses: ["claude-code"] });
    const cli = win32.join(root, "dist", "cli", "cli.js");
    const start = await readFile(join(home, ".claude", "commands", "rerail-start.md"), "utf8");
    const line = `${commandLine("posix", [nodePath, cli])} start --relay`;
    expect(start).toContain(`\n${line}\n`);
    expect(start).toContain(`Bash(${line})`);
    // Git Bash is a POSIX shell: sh hands the program the same words. The line goes on stdin, since Git for Windows'
    // runtime reads `\\` in a double-quoted argument as one `\` before sh sees it.
    const read = spawnSync("sh", ["-s"], { input: `printf '%s\\n' ${line}\n`, encoding: "utf8" });
    if (read.error === undefined) expect(read.stdout).toBe(`${[nodePath, cli, "start", "--relay"].join("\n")}\n`);
  });

  it("knows Claude Code's Windows commands as Rerail's, another install's and one whose path holds a `'`", async () => {
    const install = await fixture();
    const { home, root } = install;
    const quoted = await packageInstall(install, "o'neil");
    const windows = { home, nodePath: String.raw`C:\Program Files\nodejs\node.exe`, platform: "win32" as const, harnesses: ["claude-code"] as const };
    const path = join(home, ".claude", "commands", "rerail.md");
    await registerHarnesses({ ...windows, root });
    await registerHarnesses({ ...windows, root: quoted });
    expect(await readFile(path, "utf8")).toContain(shellWord("posix", win32.join(quoted, "dist", "cli", "cli.js")));
    expect(await backups(path)).toEqual([]);
    await unregisterHarnesses({ ...windows, root: quoted });
    expect(await readdir(dirname(path)).catch(() => [])).toEqual([]);
  });

  it("knows Codex's and Cursor's Windows commands as Rerail's, another install's and one whose path holds a `'`", async () => {
    const install = await fixture();
    const { home, root } = install;
    const quoted = await packageInstall(install, "o'neil");
    const windows = { home, nodePath: String.raw`C:\Program Files\nodejs\node.exe`, platform: "win32" as const, harnesses: ["codex", "cursor"] as const };
    const command = join(home, ".cursor", "commands", "rerail.md");
    const skills = join(home, ".codex", "skills");
    await registerHarnesses({ ...windows, root: quoted });
    // PowerShell's literal writes the `'` twice.
    const cli = shellWord("powershell", win32.join(quoted, "dist", "cli", "cli.js"));
    expect(cli).toContain("o''neil");
    expect(await readFile(command, "utf8")).toContain(cli);
    expect(await readFile(join(skills, "rerail", "SKILL.md"), "utf8")).toContain(cli);
    // Another install's files are Rerail's: replaced, not backed up.
    await registerHarnesses({ ...windows, root });
    expect(await backups(command)).toEqual([]);
    await registerHarnesses({ ...windows, root: quoted });
    await unregisterHarnesses({ ...windows, root: quoted });
    expect(await readdir(dirname(command)).catch(() => [])).toEqual([]);
    await expect(lstat(skills)).rejects.toMatchObject({ code: "ENOENT" });
  });

  it("knows Codex's and Cursor's Windows commands of another install whose path PowerShell reads bare", async () => {
    const install = await fixture();
    const [earlier, later] = await Promise.all([packageInstall(install, "v1"), packageInstall(install, "v2")]);
    const windows = { home: install.home, nodePath: String.raw`C:\Program Files\nodejs\node.exe`, platform: "win32" as const, harnesses: ["codex", "cursor"] as const };
    const commands = join(install.home, ".cursor", "commands");
    await registerHarnesses({ ...windows, root: earlier });
    // No space, `@` or `'` in the root: PowerShell reads the CLI's path as one word without quotes, and set-up writes it so.
    const cli = win32.join(earlier, "dist", "cli", "cli.js");
    expect(shellWord("powershell", cli)).toBe(cli);
    expect(await readFile(join(commands, "rerail.md"), "utf8")).toContain(` ${cli} session cursor`);
    // Another install's files are Rerail's: replaced, not backed up, and removed with it.
    await registerHarnesses({ ...windows, root: later });
    expect((await readdir(commands)).filter(entry => entry.endsWith(".bak"))).toEqual([]);
    await unregisterHarnesses({ ...windows, root: later });
    expect(await readdir(commands).catch(() => [])).toEqual([]);
    await expect(lstat(join(install.home, ".codex", "skills"))).rejects.toMatchObject({ code: "ENOENT" });
  });

  it("writes Claude Code's Windows status line for Git Bash, with its node fallback and `%` as it is", async () => {
    const { home, root } = await fixture();
    const nodePath = String.raw`C:\Users\a%b\node.exe`;
    await registerHarnesses({ root, home, nodePath, platform: "win32", harnesses: ["claude-code"] });
    const command = readClaudeStatusRegistration(home, join(home, ".claude", "settings.json"))?.installedCommand;
    expect(command?.startsWith(`sh -c 'if [ -x "$0" ]; then exec "$0" "$@"; fi; exec node "$@"' `)).toBe(true);
    expect(command).toContain(String.raw`"C:\\Users\\a%b\\node.exe"`);
    expect(command).not.toContain("%%");
    expect(change((await registerHarnesses({ root, home, nodePath, platform: "win32", harnesses: ["claude-code"] })).changes, "claude-code", "settings.json").action)
      .toBe("unchanged");
  });

  it("has Claude Code's Windows status line start the status script when Git Bash gets it as an argument, from a profile with a space, a `'` and a `$`", async () => {
    const install = await fixture();
    const root = await packageInstall(install, "Jane O'Brien $work");
    // Stands in for node: prints the words the status line hands it, one a line.
    const nodePath = join(dirname(root), "node bin", "node");
    await mkdir(dirname(nodePath));
    await writeFile(nodePath, "#!/bin/sh\nprintf '%s\\n' \"$@\"\n", { mode: 0o755 });
    await registerHarnesses({ root, home: install.home, nodePath, platform: "win32", harnesses: ["claude-code"] });
    const command = readClaudeStatusRegistration(install.home, join(install.home, ".claude", "settings.json"))!.installedCommand;
    // Claude Code hands the status line to Git Bash as `bash -c <command>`, never on stdin.
    const run = spawnSync("sh", ["-c", command], { encoding: "utf8" });
    if (run.error !== undefined) return;
    expect({ stdout: run.stdout, stderr: run.stderr }).toEqual({ stdout: `${win32.join(root, ENTRY_POINTS.claudeStatus)}\n`, stderr: "" });
  });

  it("has every coding agent's /rerail-start select the agent lane, even from a terminal", async ({ skip }) => {
    skip(WINDOWS, POSIX_SETUP);
    const { home, root, nodePath } = await fixture();
    await registerHarnesses({ root, home, nodePath, harnesses: ["claude-code", "cursor", "codex"] });
    const files = [
      join(home, ".claude", "commands", "rerail-start.md"),
      join(home, ".cursor", "commands", "rerail-start.md"),
      join(home, ".codex", "skills", "rerail-start", "SKILL.md"),
    ];
    for (const file of files) {
      const body = await readFile(file, "utf8");
      const run = body.match(/```sh\n(.*)\n```/u)?.[1];
      expect(run, file).toBe(`${nodePath} ${join(root, "dist", "cli", "cli.js")} start --relay`);
    }
  });

  it("removes this package's retired commands and leaves anyone else's", async () => {
    const { home, root, nodePath } = await fixture();
    const directory = join(home, ".claude", "commands");
    await mkdir(directory, { recursive: true });
    const ours = `Run:\n${nodePath} ${join(root, "dist", "cli", "cli.js")} session\n`;
    const retired = ["rerail-session", "rerail-disable", "rerail-ui", "rerail-rage-quit"];
    for (const name of retired) await writeFile(join(directory, `${name}.md`), ours);
    await writeFile(join(directory, "rerail-enable.md"), "A user's own command.\n");

    const report = await registerHarnesses({ root, home, nodePath, harnesses: options });
    for (const name of retired) {
      expect(change(report.changes, "claude-code", `${name}.md`).action).toBe("updated");
    }
    expect(report.changes.some(entry => entry.path.endsWith("rerail-enable.md"))).toBe(false);
    expect((await readdir(directory)).sort()).toEqual([...commandFiles, "rerail-enable.md"].sort());
  });

  it("on registration also removes the retired commands another install of this package wrote, or one that is gone", async ({ skip }) => {
    skip(WINDOWS, POSIX_SETUP);
    const install = await fixture();
    const { home, root, nodePath } = install;
    const directory = join(home, ".claude", "commands");
    await mkdir(directory, { recursive: true });
    const runs = (cli: string): string =>
      `---\nallowed-tools: Bash(${nodePath} ${cli} disable)\n---\n\n\`\`\`sh\n${nodePath} ${cli} disable\n\`\`\`\n`;
    const cli = (installRoot: string): string => join(installRoot, "dist", "cli", "cli.js");
    const elsewhere = cli(await packageInstall(install, "elsewhere"));
    const foreign = cli(await packageInstall(install, "foreign", "another-package"));
    // Each round writes retired files, then lists the ones registration must keep.
    const rounds: readonly (readonly [Record<string, string>, readonly string[]])[] = [
      [{ "rerail-disable.md": runs(elsewhere), "rerail-enable.md": runs(foreign) }, ["rerail-enable.md"]],
      [{ "rerail-disable.md": runs(`"${cli(await packageInstall(install, "old development"))}"`), "rerail-enable.md": `${runs(elsewhere)}${runs(foreign)}` }, ["rerail-enable.md"]],
      [{ "rerail-disable.md": runs(cli(join(dirname(home), "gone", "current"))), "rerail-session.md": runs(elsewhere) }, []],
    ];
    for (const [written, kept] of rounds) {
      for (const [file, text] of Object.entries(written)) await writeFile(join(directory, file), text);

      await unregisterHarnesses({ root, home, nodePath, harnesses: options });
      expect((await readdir(directory)).sort()).toEqual(Object.keys(written).sort());

      await registerHarnesses({ root, home, nodePath, harnesses: options });
      expect((await readdir(directory)).sort()).toEqual([...commandFiles, ...kept].sort());
      for (const file of kept) await rm(join(directory, file));
    }
  });

  it("rewrites a stale command that names another node without backing up the one it generated", async ({ skip }) => {
    skip(WINDOWS, POSIX_SETUP);
    const { home, root, nodePath } = await fixture();
    const path = join(home, ".claude", "commands", "rerail.md");
    await registerHarnesses({ root, home, nodePath, harnesses: options });
    const newNode = "/opt/node-22/bin/node";
    const report = await registerHarnesses({ root, home, nodePath: newNode, harnesses: options });
    expect(change(report.changes, "claude-code", "rerail.md").action).toBe("updated");
    expect(await readFile(path, "utf8")).toContain(`${newNode} ${join(root, "dist", "cli", "cli.js")} session claude-code`);
    expect(await backups(path)).toEqual([]);
  });

  it("backs up a user's own command file before registration replaces it", async () => {
    const { home, root, nodePath } = await fixture();
    const path = join(home, ".claude", "commands", "rerail.md");
    const own = "---\ndescription: my own rerail command\n---\n\nDo something else.\n";
    await mkdir(dirname(path), { recursive: true });
    await writeFile(path, own);
    await registerHarnesses({ root, home, nodePath, harnesses: options });
    const saved = await backups(path);
    expect(saved).toHaveLength(1);
    expect(await readFile(join(dirname(path), saved[0]!), "utf8")).toBe(own);
  });

  it("leaves a user's own rerail.md alone on unregister", async () => {
    const { home, root, nodePath } = await fixture();
    const path = join(home, ".claude", "commands", "rerail.md");
    await mkdir(dirname(path), { recursive: true });
    await writeFile(path, "---\ndescription: my own rerail command\n---\n\nDo something else.\n");
    const report = await unregisterHarnesses({ root, home, nodePath, harnesses: options });
    expect(change(report.changes, "claude-code", "rerail.md").action).toBe("unchanged");
    expect(await readFile(path, "utf8")).toBe("---\ndescription: my own rerail command\n---\n\nDo something else.\n");
  });
});

describe("Codex hooks.json", () => {
  it("removes stale and current Rerail groups without disturbing foreign hook groups", async ({ skip }) => {
    skip(WINDOWS, POSIX_SETUP);
    vi.useFakeTimers({ toFake: ["Date"] });
    vi.setSystemTime(new Date("2026-09-08T14:52:09.000Z"));
    const { home, root, nodePath } = await fixture();
    const path = join(home, ".codex", "hooks.json");
    const foreign = {
      hooks: {
        PreToolUse: [
          {
            hooks: [
              { type: "command", command: "python3 /opt/other/pre-tool.py" },
              { type: "command", command: `/opt/node/bin/node ${join(root, "dist", "hosts", "codex", "codex-hook.js")}` },
            ],
          },
        ],
        Stop: [{ hooks: [{ type: "command", command: "sh /opt/other/stop.sh" }] }],
      },
    };
    await seed(path, foreign);

    const registered = await registerHarnesses({ root, home, nodePath, harnesses: ["codex"] });
    expect(change(registered.changes, "codex", "hooks.json").action).toBe("updated");
    expect(await backups(path)).toHaveLength(1);
    const installed = await readJson(path);

    const removed = await unregisterHarnesses({ root, home, nodePath, harnesses: ["codex"] });
    expect(change(removed.changes, "codex", "hooks.json").action).toBe("updated");
    expect(await readJson(path)).toEqual({
      hooks: {
        PreToolUse: [{ hooks: [{ type: "command", command: "python3 /opt/other/pre-tool.py" }] }],
        Stop: foreign.hooks.Stop,
      },
    });
    expect(await backups(path)).toHaveLength(2);
    const snapshots = await Promise.all((await backups(path)).map((name) => readJson(join(dirname(path), name))));
    expect(snapshots).toEqual(expect.arrayContaining([foreign, installed]));
  });

  it("asks to trust the hook only when registration changes Codex's hooks", async () => {
    const { home, root, nodePath } = await fixture();
    const trust = expect.stringContaining("trust the rerail hooks in the Codex app's Settings > Hooks");
    expect((await registerHarnesses({ root, home, nodePath, harnesses: ["codex"] })).notes).toContainEqual(trust);
    await removeFolder(join(home, ".codex", "skills", "rerail-show-me"));
    const again = await registerHarnesses({ root, home, nodePath, harnesses: ["codex"] });
    expect(change(again.changes, "codex", join("rerail-show-me", "SKILL.md")).action).toBe("created");
    expect(again.notes).not.toContainEqual(trust);
  });

  it("removes each skill's folder with the skill, unless something else is in it", async () => {
    const { home, root, nodePath } = await fixture();
    const skills = join(home, ".codex", "skills");
    await mkdir(join(skills, "mine"), { recursive: true });
    await registerHarnesses({ root, home, nodePath, harnesses: ["codex"] });
    await writeFile(join(skills, "rerail-help", "notes.md"), "kept");
    await unregisterHarnesses({ root, home, nodePath, harnesses: ["codex"] });
    expect((await readdir(skills)).sort()).toEqual(["mine", "rerail-help"]);
    expect(await readdir(join(skills, "rerail-help"))).toEqual(["notes.md"]);
  });
});

describe("legacy package-root cutover", () => {
  it("replaces verified pre-HUD hooks across hosts without deleting lookalike or compound user commands", async ({ skip }) => {
    skip(WINDOWS, POSIX_SETUP);
    const options = await fixture();
    const legacyRoot = join(options.home, "old development", "rerail");
    const foreignRoot = join(options.home, "another-package");
    await seed(join(legacyRoot, "package.json"), { name: "@neralabs/rerail" });
    await seed(join(foreignRoot, "package.json"), { name: "another-package" });
    for (const [directory, file, executable] of [
      [".claude", "settings.json", "hosts/claude/claude-hook.js"],
      [".codex", "hooks.json", "hosts/codex/codex-hook.js"],
    ] as const) {
      const old = `${options.nodePath} "${join(legacyRoot, "dist", executable)}"`;
      const foreign = `${options.nodePath} ${join(foreignRoot, "dist", executable)}`;
      const compound = `${old} && printf user-owned`;
      await seed(join(options.home, directory, file), {
        hooks: {
          SessionStart: [{ hooks: [{ type: "command", command: old }] }],
          Custom: [{ hooks: [{ command: foreign }, { command: compound }] }],
        },
      });
    }
    await seed(join(options.home, ".cursor", "hooks.json"), {
      version: 1, hooks: { sessionStart: [{ command: `${options.nodePath} "${join(legacyRoot, "dist", "hosts", "cursor", "cursor-hook.js")}"` }] },
    });
    await seed(join(options.home, ".pi", "agent", "settings.json"), { packages: [legacyRoot, foreignRoot] });
    expect(readClaudeStatusRegistration(options.home)).toBeUndefined();
    await registerHarnesses({ ...options, harnesses: ["claude-code", "codex", "cursor", "pi"] });
    for (const [directory, file, executable] of [
      [".claude", "settings.json", "hosts/claude/claude-hook.js"],
      [".codex", "hooks.json", "hosts/codex/codex-hook.js"],
    ] as const) {
      const hooks = (await readJson(join(options.home, directory, file))).hooks as Record<string, unknown>;
      expect(hooks.SessionStart).toEqual([{ hooks: [{ type: "command", command: hookLine(options.nodePath, options.root, executable) }] }]);
      expect(hooks.Custom).toEqual([{ hooks: [
        { command: `${options.nodePath} ${join(foreignRoot, "dist", executable)}` },
        { command: `${options.nodePath} "${join(legacyRoot, "dist", executable)}" && printf user-owned` },
      ] }]);
    }
    expect(((await readJson(join(options.home, ".cursor", "hooks.json"))).hooks as Record<string, unknown>).sessionStart)
      .toEqual([{ command: hookLine(options.nodePath, options.root, "hosts/cursor/cursor-hook.js") }]);
    // The other install's entry gives this install its place.
    expect((await readJson(join(options.home, ".pi", "agent", "settings.json"))).packages).toEqual([options.root, foreignRoot]);
  });

  it("replaces what another install of this package registered: hooks, status line, extension link, MCP entry and Pi package", async ({ skip }) => {
    skip(WINDOWS, POSIX_SETUP);
    const options = { ...await fixture(), harnesses: ["claude-code", "codex", "omp", "pi"] as const };
    const bridge = await packageInstall(options, join("versions", "0.0.9"));
    const settingsPath = join(options.home, ".claude", "settings.json");
    const statusLine = { type: "command", command: `/old/node ${join(bridge, "dist", "hosts", "claude", "claude-status.js")}` };
    await seed(settingsPath, {
      statusLine,
      hooks: { Stop: [{ hooks: [{ type: "command", command: hookLine("/old/node", bridge, "hosts/claude/claude-hook.js") }] }] },
    });
    await seed(join(options.home, ".codex", "hooks.json"), {
      hooks: { Stop: [{ hooks: [{ type: "command", command: hookLine("/old/node", bridge, "hosts/codex/codex-hook.js") }] }] },
    });
    const mcpPath = join(options.home, ".omp", "agent", "mcp.json");
    await seed(mcpPath, { mcpServers: { previous: { command: "/old/node", args: [join(bridge, "dist", "cli", "cli.js"), "mcp-bridge"] } } });
    const extensions = join(options.home, ".omp", "agent", "extensions");
    await mkdir(extensions, { recursive: true });
    linkFolder(bridge, join(extensions, "previous"));
    // Installs that are gone: a deleted default home, a deleted custom RERAIL_HOME (the review's /old/home/current), a
    // custom home whose `current` outlived its versions, and a cleaned npx cache.
    const deleted = join(dirname(options.home), "deleted-home", ".rerail", "current");
    const custom = join(dirname(options.home), "old", "home", "current");
    const stale = join(dirname(options.home), "stale-home", "current");
    await mkdir(dirname(stale), { recursive: true });
    linkFolder(join(dirname(stale), "versions", "0.0.8"), stale);
    const npxCache = join(dirname(options.home), "npx-cache", "node_modules", "@neralabs", "rerail");
    linkFolder(deleted, join(extensions, "deleted"));
    linkFolder(custom, join(extensions, "custom"));
    linkFolder(stale, join(extensions, "stale"));
    await seed(join(options.home, ".pi", "agent", "settings.json"), { packages: [bridge, deleted, custom, stale, npxCache] });

    await registerHarnesses(options);
    const settings = await readJson(settingsPath);
    expect(settings.statusLine).toEqual({ ...statusLine, command: statusCommand(options.root) });
    expect((settings.hooks as Record<string, unknown>).Stop)
      .toEqual([{ hooks: [{ type: "command", command: hookLine(options.nodePath, options.root, "hosts/claude/claude-hook.js") }] }]);
    expect(((await readJson(join(options.home, ".codex", "hooks.json"))).hooks as Record<string, unknown>).Stop)
      .toEqual([{ hooks: [{ type: "command", command: hookLine(options.nodePath, options.root, "hosts/codex/codex-hook.js") }] }]);
    expect(await readJson(mcpPath)).toEqual({
      mcpServers: { rerail: { command: options.nodePath, args: [join(options.root, "dist", "cli", "cli.js"), "mcp-bridge"] } },
    });
    expect(await readdir(extensions)).toEqual(["rerail"]);
    expect((await readJson(join(options.home, ".pi", "agent", "settings.json"))).packages).toEqual([options.root]);
  });

  // A gone root shows nothing on disk, so only the path setup registers marks it as an install of this package.
  it("keeps a dangling extension link and a Pi entry that do not name a Rerail install root", async () => {
    const options = { ...await fixture(), harnesses: ["omp", "pi"] as const };
    const volume = join(dirname(options.home), "unmounted-volume");
    const tool = join(volume, "tool");
    const scoped = join(volume, "node_modules", "@acme", "rerail");
    const extensions = join(options.home, ".omp", "agent", "extensions");
    await mkdir(extensions, { recursive: true });
    linkFolder(tool, join(extensions, "tool"));
    linkFolder(scoped, join(extensions, "scoped"));
    const piPath = join(options.home, ".pi", "agent", "settings.json");
    const packages = ["npm:@acme/current", "git:github.com/acme/dotfiles/.rerail/current", tool, scoped];
    await seed(piPath, { packages });

    await registerHarnesses(options);
    expect((await readdir(extensions)).sort()).toEqual(["rerail", "scoped", "tool"]);
    expect(await readlink(join(extensions, "tool"))).toBe(tool);
    expect(await readlink(join(extensions, "scoped"))).toBe(scoped);
    expect((await readJson(piPath)).packages).toEqual([...packages, options.root]);
  });

  // Pi loads a package folder that holds only extensions/, or a single file, so a `current` path that still exists is
  // someone's package however little it holds.
  it("keeps a Pi package and extension link at a `current` path that still exists without a package.json or dist/", async () => {
    const options = { ...await fixture(), harnesses: ["omp", "pi"] as const };
    const folder = join(dirname(options.home), "pkgs", "mytool", "current");
    await mkdir(join(folder, "extensions"), { recursive: true });
    await writeFile(join(folder, "extensions", "hello.ts"), "export default function hello() {}\n");
    const file = join(dirname(options.home), "pkgs", "single", "current");
    await mkdir(dirname(file), { recursive: true });
    await writeFile(file, "export default function single() {}\n");
    const extensions = join(options.home, ".omp", "agent", "extensions");
    await mkdir(extensions, { recursive: true });
    linkFolder(folder, join(extensions, "mytool"));
    const piPath = join(options.home, ".pi", "agent", "settings.json");
    await seed(piPath, { packages: [folder, file] });

    await registerHarnesses(options);
    expect((await readdir(extensions)).sort()).toEqual(["mytool", "rerail"]);
    expect((await readJson(piPath)).packages).toEqual([folder, file, options.root]);
  });
});

describe("Codex Rerail skills", () => {
  const skillPath = (home: string, name: string): string => join(home, ".codex", "skills", name, "SKILL.md");

  it("installs one skill per command, upgrades its launcher, and removes only the current installation", async ({ skip }) => {
    skip(WINDOWS, POSIX_SETUP);
    const options = await fixture();
    const path = skillPath(options.home, "rerail");
    await registerHarnesses({ ...options, harnesses: ["codex"] });
    for (const { name, description } of RERAIL_COMMANDS) {
      const text = await readFile(skillPath(options.home, name), "utf8");
      expect(text).toContain(`---\nname: ${name}\ndescription: ${description}.\n---\n`);
      expect(text).toContain("require_escalated");
    }
    // Codex's hooks show its apply_patch, so its demo writes the file with it.
    expect(await readFile(skillPath(options.home, "rerail-show-me"), "utf8")).toContain("with your file edit or write tool");
    expect(await readFile(path, "utf8")).toContain(`\n${options.nodePath} ${join(options.root, "dist", "cli", "cli.js")} session\n`);
    await registerHarnesses({ ...options, harnesses: ["codex"] });
    expect(await backups(path)).toEqual([]);
    const replacement = await fixture();
    await registerHarnesses({ ...options, root: replacement.root, harnesses: ["codex"] });
    expect(await readFile(path, "utf8")).toContain(`${options.nodePath} ${join(replacement.root, "dist", "cli", "cli.js")} session`);
    expect(await backups(path)).toEqual([]);
    await unregisterHarnesses({ ...options, harnesses: ["codex"] });
    expect(await readFile(path, "utf8")).toContain(replacement.root);
    await unregisterHarnesses({ ...options, root: replacement.root, harnesses: ["codex"] });
    for (const { name } of RERAIL_COMMANDS) await expect(lstat(skillPath(options.home, name))).rejects.toMatchObject({ code: "ENOENT" });
  });

  it("keeps a user's own same-name skill on installation and removal", async () => {
    const options = await fixture();
    const path = skillPath(options.home, "rerail-manage");
    const original = "---\nname: rerail-manage\ndescription: Personal dashboard\n---\nOpen it.\n";
    await mkdir(dirname(path), { recursive: true });
    await writeFile(path, original);
    await registerHarnesses({ ...options, harnesses: ["codex"] });
    await unregisterHarnesses({ ...options, harnesses: ["codex"] });
    expect(await readFile(path, "utf8")).toBe(original);
  });

  it("replaces the earlier $rerail skill it installed and keeps anyone else's", async ({ skip }) => {
    skip(WINDOWS, POSIX_SETUP);
    const ours = await fixture();
    const path = skillPath(ours.home, "rerail");
    const earlier = `---\nname: rerail\n---\n${ours.nodePath} ${join(ours.root, "dist", "cli", "cli.js")} session\n\n${MANAGED_SKILL_MARKER}\n`;
    await mkdir(dirname(path), { recursive: true });
    await writeFile(path, earlier);
    const report = await registerHarnesses({ ...ours, harnesses: ["codex"] });
    expect(change(report.changes, "codex", "skills/rerail/SKILL.md").action).toBe("updated");
    const replaced = await readFile(path, "utf8");
    expect(replaced).not.toBe(earlier);
    expect(replaced).toContain(MANAGED_SKILL_MARKER);

    const foreign = await fixture();
    const userSkill = skillPath(foreign.home, "rerail");
    await mkdir(dirname(userSkill), { recursive: true });
    await writeFile(userSkill, "---\nname: rerail\ndescription: Personal music workflow\n---\nPlay music.\n");
    await registerHarnesses({ ...foreign, harnesses: ["codex"] });
    expect(await readFile(userSkill, "utf8")).toContain("Play music.");
  });

  it("removes the $rerail-ui and $rerail-rage-quit skills it installed and keeps anyone else's", async ({ skip }) => {
    skip(WINDOWS, POSIX_SETUP);
    const options = await fixture();
    const cli = join(options.root, "dist", "cli", "cli.js");
    const skills = {
      "rerail-ui": `---\nname: rerail-ui\n---\n${options.nodePath} ${cli} ui\n\n${MANAGED_SKILL_MARKER}\n`,
      "rerail-rage-quit": `---\nname: rerail-rage-quit\n---\nUninstall my dotfiles.\n`,
    };
    for (const [name, text] of Object.entries(skills)) {
      await mkdir(dirname(skillPath(options.home, name)), { recursive: true });
      await writeFile(skillPath(options.home, name), text);
    }

    const report = await registerHarnesses({ ...options, harnesses: ["codex"] });
    expect(change(report.changes, "codex", "skills/rerail-ui/SKILL.md").action).toBe("updated");
    await expect(lstat(skillPath(options.home, "rerail-ui"))).rejects.toMatchObject({ code: "ENOENT" });
    expect(report.changes.some(entry => entry.path.endsWith("rerail-rage-quit/SKILL.md"))).toBe(false);
    expect(await readFile(skillPath(options.home, "rerail-rage-quit"), "utf8")).toBe(skills["rerail-rage-quit"]);
  });
});

describe("Cursor hooks.json", () => {
  const foreign = {
    version: 1,
    hooks: {
      sessionStart: [{ command: "sh /opt/orca/hook.sh", timeout: 10 }],
      preToolUse: [
        { command: "python3 /opt/sidekick/hook.py" },
        { command: "/usr/bin/node /opt/other-tool/dist/hooks/main.js" },
      ],
      afterFileEdit: [{ command: "sh /opt/orca/hook.sh" }],
    },
  };


  it("appends rerail entries, is idempotent, and unregister restores the original bytes", async ({ skip }) => {
    skip(WINDOWS, POSIX_SETUP);
    const { home, root, nodePath } = await fixture();
    const path = join(home, ".cursor", "hooks.json");
    const original = await seed(path, foreign);
    const command = hookLine(nodePath, root, "hosts/cursor/cursor-hook.js");

    const first = await registerHarnesses({ root, home, nodePath, harnesses: ["cursor"] });
    expect(change(first.changes, "cursor", "hooks.json").action).toBe("updated");
    const config = await readJson(path);
    expect(config.version).toBe(1);
    const hooks = config.hooks as Record<string, unknown[]>;
    expect(hooks.sessionStart).toEqual([...foreign.hooks.sessionStart, { command }]);
    expect(hooks.preToolUse).toEqual([...foreign.hooks.preToolUse, { command }]);
    expect(hooks.afterFileEdit).toEqual(foreign.hooks.afterFileEdit);
    for (const event of CURSOR_HOOK_EVENTS) expect(hooks[event]?.at(-1)).toEqual({ command });

    const second = await registerHarnesses({ root, home, nodePath, harnesses: ["cursor"] });
    expect(change(second.changes, "cursor", "hooks.json").action).toBe("unchanged");
    expect(await backups(path)).toHaveLength(1);

    await unregisterHarnesses({ root, home, nodePath, harnesses: ["cursor"] });
    expect(await readFile(path, "utf8")).toBe(original);
  });

  it("registers Cursor's hooks on Windows for PowerShell, which Cursor pipes the event into", async () => {
    const { home, root } = await fixture();
    const nodePath = String.raw`C:\Users\José O'Brien\AppData\Local\nvm\v24.9.0\node.exe`;
    const path = join(home, ".cursor", "hooks.json");
    // A Windows set-up writes the hook's path by Windows' path rules, whatever the host the test runs on.
    const hookPath = win32.join(root, "dist", "hosts", "cursor", "cursor-hook.js");
    // The `cmd` form earlier set-ups wrote, which PowerShell breaks at its nested quotes and `$PATH`; registering replaces it.
    const cmdForm = `cmd /d /c "if exist "${nodePath}" ("${nodePath}" "${hookPath}") else (for %I in (node.exe) do @"%~$PATH:I" "${hookPath}")"`;
    await seed(path, { version: 1, hooks: { sessionStart: [{ command: cmdForm }] } });
    const windows = { root, home, nodePath, platform: "win32" as const, harnesses: ["cursor"] as const };
    const commands = async () => Object.values((await readJson(path)).hooks as Record<string, Array<{ command: string }>> | undefined ?? {})
      .flatMap(entries => entries.map(entry => entry.command));

    await registerHarnesses(windows);
    // Cursor runs `<event> | & { $input | <command> }`, so the command must hand its input on: Invoke-Command gives it the
    // script block as `$input`. In single quotes only a quote is special: doubled, it stands for itself.
    const node = String.raw`'C:\Users\José O''Brien\AppData\Local\nvm\v24.9.0\node.exe'`;
    const hook = `'${hookPath.replaceAll("'", "''")}'`;
    const command = `Invoke-Command -ScriptBlock { if (Test-Path -LiteralPath ${node}) { $input | & ${node} ${hook} } else { $input | node ${hook} } }`;
    expect(await commands()).toEqual(Array(CURSOR_HOOK_EVENTS.length).fill(command));
    expect(change((await registerHarnesses(windows)).changes, "cursor", "hooks.json").action).toBe("unchanged");

    await registerHarnesses({ ...windows, nodePath: String.raw`C:\Program Files\nodejs\node.exe` });
    expect(await commands()).toEqual(Array(CURSOR_HOOK_EVENTS.length).fill(command.replaceAll(node, String.raw`'C:\Program Files\nodejs\node.exe'`)));

    await unregisterHarnesses(windows);
    expect(await commands()).toEqual([]);
  });

  it.runIf(process.platform === "win32")("runs a registered Cursor hook as Cursor does on Windows: in PowerShell, the event piped in", async () => {
    const base = await mkdtemp(join(tmpdir(), "rerail cursor powershell "));
    temporaryDirectories.push(base);
    const root = join(base, "rerail home", "current");
    const hook = join(root, "dist", "hosts", "cursor", "cursor-hook.js");
    await mkdir(dirname(hook), { recursive: true });
    await writeFile(join(root, "package.json"), JSON.stringify({ name: "@neralabs/rerail", version: "1.0.0" }));
    // Stands in for the hook: answers with the event it read on stdin and the node that ran it.
    await writeFile(hook, `let s="";process.stdin.on("data",d=>s+=d).on("end",()=>process.stdout.write(JSON.stringify({event:JSON.parse(s).hook_event_name,node:process.execPath})));\n`);
    const event = join(base, "event.json");
    await writeFile(event, JSON.stringify({ hook_event_name: "sessionStart" }));
    const home = join(base, "home");
    await mkdir(home);
    const runInCursor = async (nodePath: string): Promise<{ event: string; node: string }> => {
      await registerHarnesses({ root, home, nodePath, platform: "win32", harnesses: ["cursor"] });
      const hooks = (await readJson(join(home, ".cursor", "hooks.json"))).hooks as Record<string, Array<{ command: string }>>;
      // What Cursor runs for a command hook on Windows: the event file piped into the command.
      const script = `$OutputEncoding = [System.Text.UTF8Encoding]::new($false); `
        + `Get-Content -LiteralPath '${event.replaceAll("'", "''")}' -Raw -Encoding UTF8 | & { $input | ${hooks.sessionStart!.at(-1)!.command} }`;
      const encoded = Buffer.from(script, "utf16le").toString("base64");
      const { stdout } = await promisify(execFile)("powershell.exe", ["-NoLogo", "-NoProfile", "-NonInteractive", "-EncodedCommand", encoded], { windowsHide: true });
      return JSON.parse(stdout) as { event: string; node: string };
    };

    expect(await runInCursor(process.execPath)).toEqual({ event: "sessionStart", node: process.execPath });
    // Once the recorded node is gone, node from PATH runs the hook.
    expect((await runInCursor(join(base, "gone", "node.exe"))).event).toBe("sessionStart");
  }, 60_000);

  it("installs every Rerail command as a plain prompt file", async ({ skip }) => {
    skip(WINDOWS, POSIX_SETUP);
    const { home, root, nodePath } = await fixture();
    const directory = join(home, ".cursor", "commands");
    const command = `${nodePath} ${join(root, "dist", "cli", "cli.js")}`;

    const first = await registerHarnesses({ root, home, nodePath, harnesses: ["cursor"] });
    for (const { name, description } of RERAIL_COMMANDS) {
      expect(change(first.changes, "cursor", `${name}.md`).action).toBe("created");
      const body = await readFile(join(directory, `${name}.md`), "utf8");
      // Cursor shows a command's first line as its description, and has no front matter or grants.
      expect(body.split("\n")[0]).toBe(`${description}.`);
      expect(body).not.toContain("allowed-tools");
    }
    expect(await readFile(join(directory, "rerail.md"), "utf8")).toContain(`\n${command} session cursor\n`);
    const manage = await readFile(join(directory, "rerail-manage.md"), "utf8");
    // The daemon opens the page with the code a browser needs; a built-in browser given the URL alone gets the access page.
    expect(manage).toContain(`\n${command} manage\n`);
    expect(manage).toContain("Do not open the URL in a built-in browser");
    expect(manage).not.toContain("Orca");

    await unregisterHarnesses({ root, home, nodePath, harnesses: ["cursor"] });
    expect(await readdir(directory)).toEqual([]);
  });

  it("creates a versioned file when absent", async () => {
    const { home, root, nodePath } = await fixture();
    await mkdir(join(home, ".cursor"));
    const report = await registerHarnesses({ root, home, nodePath });
    expect(change(report.changes, "cursor", "hooks.json").action).toBe("created");
    const config = await readJson(join(home, ".cursor", "hooks.json"));
    expect(Object.keys(config)).toEqual(["version", "hooks"]);
    expect(Object.keys(config.hooks as object)).toEqual([...CURSOR_HOOK_EVENTS]);
  });

  it("leaves hooks.json absent when removing Rerail from a Cursor it never registered with", async () => {
    const { home, root, nodePath } = await fixture();
    await mkdir(join(home, ".cursor"));
    const report = await unregisterHarnesses({ root, home, nodePath, harnesses: ["cursor"] });
    expect(change(report.changes, "cursor", "hooks.json").action).toBe("unchanged");
    expect(await readdir(join(home, ".cursor"))).toEqual([]);
  });

  it("denies the Cursor CLI's file tools Rerail's data in an existing cli-config.json, and removal restores it", async ({ skip }) => {
    skip(WINDOWS, POSIX_SETUP);
    const { home, root, nodePath } = await fixture();
    const rerailHome = join(dirname(home), "rerail-home");
    vi.stubEnv("RERAIL_HOME", rerailHome);
    const path = join(home, ".cursor", "cli-config.json");
    const original = await seed(path, { version: 1, permissions: { allow: ["Shell(ls)"], deny: ["Read(.env*)"] } });
    const options = { root, home, nodePath, platform: "linux" as const, harnesses: ["cursor"] as const };

    await registerHarnesses(options);
    const cache = join(home, ".cache", "rerail");
    const { permissions } = await readIsolation(path);
    expect(permissions?.allow).toEqual(["Shell(ls)"]);
    expect(permissions?.deny).toEqual(expect.arrayContaining([
      "Read(.env*)", `Write(${rerailHome}/**)`, `Write(${cache}/**)`, `Read(${cache}/**)`, `Read(${rerailHome}/access-token*)`,
    ]));
    expect(permissions?.deny).not.toContain(`Read(${rerailHome}/**)`);
    expect(change((await registerHarnesses(options)).changes, "cursor", "cli-config.json").action).toBe("unchanged");

    await unregisterHarnesses(options);
    expect(await readFile(path, "utf8")).toBe(original);
  });

  it("writes the Cursor CLI's denies on Windows in the form its file tools match: the native path, backslashes and all", async () => {
    const { home, root, nodePath } = await fixture();
    const rerailHome = join(dirname(home), "rerail-home");
    vi.stubEnv("RERAIL_HOME", rerailHome);
    const path = join(home, ".cursor", "cli-config.json");
    await seed(path, { version: 1, permissions: { allow: [], deny: [] } });

    await registerHarnesses({ root, home, nodePath, platform: "win32", harnesses: ["cursor"] });
    // The CLI matches a rule literally but for `*`, against the path as Windows writes it (C:\Users\me\.rerail\...).
    const native = (value: string) => value.replaceAll("/", "\\");
    const cache = native(win32.join(home, "AppData", "Local", "rerail"));
    const deny = (await readIsolation(path)).permissions?.deny ?? [];
    expect(deny).toEqual(expect.arrayContaining([
      `Write(${native(rerailHome)}\\**)`, `Write(${cache}\\**)`, `Read(${cache}\\**)`,
      `Read(${native(rerailHome)}\\access-token*)`, `Read(${native(rerailHome)}\\device-secrets\\**)`,
    ]));
    expect(deny.filter(rule => rule.includes("/"))).toEqual([]);
  });

  it("does not create cli-config.json for a Cursor without the CLI", async () => {
    const { home, root, nodePath } = await fixture();
    await registerHarnesses({ root, home, nodePath, harnesses: ["cursor"] });
    await expect(lstat(join(home, ".cursor", "cli-config.json"))).rejects.toMatchObject({ code: "ENOENT" });
  });
});

describe("Pi settings.json", () => {
  it("adds the root to packages once and unregister restores the original bytes", async () => {
    const { home, root, nodePath } = await fixture();
    const path = join(home, ".pi", "agent", "settings.json");
    const original = await seed(path, { theme: "dark", defaultModel: "x", packages: ["npm:@other/pkg", "/opt/other"] });

    const first = await registerHarnesses({ root, home, nodePath, harnesses: ["pi"] });
    expect(change(first.changes, "pi", "settings.json").action).toBe("updated");
    expect(await readJson(path)).toEqual({
      theme: "dark",
      defaultModel: "x",
      packages: ["npm:@other/pkg", "/opt/other", root],
    });

    const second = await registerHarnesses({ root, home, nodePath, harnesses: ["pi"] });
    expect(change(second.changes, "pi", "settings.json").action).toBe("unchanged");
    expect(await backups(path)).toHaveLength(1);

    await unregisterHarnesses({ root, home, nodePath, harnesses: ["pi"] });
    expect(await readFile(path, "utf8")).toBe(original);
  });

  it("dedupes by resolved path and drops an emptied packages key", async () => {
    const { home, root, nodePath } = await fixture();
    const path = join(home, ".pi", "agent", "settings.json");
    await seed(path, { theme: "dark", packages: [`${root}/`] });
    const report = await registerHarnesses({ root, home, nodePath, harnesses: ["pi"] });
    expect(change(report.changes, "pi", "settings.json").action).toBe("updated");
    expect((await readJson(path)).packages).toEqual([root]);
    await unregisterHarnesses({ root, home, nodePath, harnesses: ["pi"] });
    expect(await readJson(path)).toEqual({ theme: "dark" });
  });

  // Pi's package gallery installs `npm:@neralabs/rerail`; Pi tells a package by its source, so that entry and the path
  // set-up registers are two packages, and the second fails to load on the tools both register.
  it("replaces Rerail's npm source with this install in its place, leaving other npm packages, and says so", async () => {
    const { home, root, nodePath } = await fixture();
    const path = join(home, ".pi", "agent", "settings.json");
    const others = ["npm:@neralabs/rerail-pack-typescript", "npm:@neralabs/rerailx", "npm:@other/pkg@1.0.0"];
    await seed(path, { theme: "dark", packages: ["npm:@first/pkg", "npm:@neralabs/rerail", ...others] });

    const dryRun = await registerHarnesses({ root, home, nodePath, harnesses: ["pi"], dryRun: true });
    expect(change(dryRun.changes, "pi", "settings.json"))
      .toMatchObject({ action: "updated", detail: `register ${root} in Pi packages, replacing npm:@neralabs/rerail (dry run)` });
    expect((await readJson(path)).packages).toEqual(["npm:@first/pkg", "npm:@neralabs/rerail", ...others]);

    const first = await registerHarnesses({ root, home, nodePath, harnesses: ["pi"] });
    expect(change(first.changes, "pi", "settings.json"))
      .toMatchObject({ action: "updated", detail: `register ${root} in Pi packages, replacing npm:@neralabs/rerail` });
    expect(await readJson(path)).toEqual({ theme: "dark", packages: ["npm:@first/pkg", root, ...others] });

    const second = await registerHarnesses({ root, home, nodePath, harnesses: ["pi"] });
    expect(change(second.changes, "pi", "settings.json"))
      .toMatchObject({ action: "unchanged", detail: `register ${root} in Pi packages: already in place` });
    expect(await backups(path)).toHaveLength(1);

    await unregisterHarnesses({ root, home, nodePath, harnesses: ["pi"] });
    expect(await readJson(path)).toEqual({ theme: "dark", packages: ["npm:@first/pkg", ...others] });
  });

  it("replaces a versioned npm source, and keeps this install's own entry, in its place and with its filters, over it", async () => {
    const { home, root, nodePath } = await fixture();
    const path = join(home, ".pi", "agent", "settings.json");
    await seed(path, { packages: ["npm:@neralabs/rerail@0.1.0", "npm:@other/pkg"] });
    const report = await registerHarnesses({ root, home, nodePath, harnesses: ["pi"] });
    expect(change(report.changes, "pi", "settings.json").detail).toBe(`register ${root} in Pi packages, replacing npm:@neralabs/rerail@0.1.0`);
    expect((await readJson(path)).packages).toEqual([root, "npm:@other/pkg"]);

    const own = { source: root, extensions: [] };
    await seed(path, { packages: ["npm:@neralabs/rerail", "npm:@other/pkg", own, "npm:@neralabs/rerail@latest", { source: "npm:@neralabs/rerail@0.1.0", skills: [] }] });
    const again = await registerHarnesses({ root, home, nodePath, harnesses: ["pi"] });
    expect(change(again.changes, "pi", "settings.json").detail)
      .toBe(`register ${root} in Pi packages, removing npm:@neralabs/rerail, npm:@neralabs/rerail@latest and npm:@neralabs/rerail@0.1.0`);
    expect((await readJson(path)).packages).toEqual(["npm:@other/pkg", own]);
  });

  it("gives this install the place and filters of another install's object entry when it has none of its own", async () => {
    const options = await fixture();
    const path = join(options.home, ".pi", "agent", "settings.json");
    const previous = await packageInstall(options, "previous home");
    await seed(path, { packages: ["npm:@other/pkg", { source: previous, skills: [] }, "npm:@neralabs/rerail"] });
    const report = await registerHarnesses({ ...options, harnesses: ["pi"] });
    expect(change(report.changes, "pi", "settings.json").detail)
      .toBe(`register ${options.root} in Pi packages, replacing ${previous}, removing npm:@neralabs/rerail`);
    expect((await readJson(path)).packages).toEqual(["npm:@other/pkg", { source: options.root, skills: [] }]);
  });

  it("replaces the source of an object entry for Rerail's npm package and keeps its filters", async () => {
    const { home, root, nodePath } = await fixture();
    const path = join(home, ".pi", "agent", "settings.json");
    const other = { source: "npm:@other/pkg", skills: [] };
    await seed(path, { packages: [other, { source: "npm:@neralabs/rerail@^0.1.0", skills: [] }] });

    const first = await registerHarnesses({ root, home, nodePath, harnesses: ["pi"] });
    expect(change(first.changes, "pi", "settings.json").detail).toBe(`register ${root} in Pi packages, replacing npm:@neralabs/rerail@^0.1.0`);
    expect((await readJson(path)).packages).toEqual([other, { source: root, skills: [] }]);

    const second = await registerHarnesses({ root, home, nodePath, harnesses: ["pi"] });
    expect(change(second.changes, "pi", "settings.json").action).toBe("unchanged");

    await unregisterHarnesses({ root, home, nodePath, harnesses: ["pi"] });
    expect((await readJson(path)).packages).toEqual([other]);
  });

  it("removes Rerail's npm source in every form, and no other npm package, when it removes the managed install only", async () => {
    const options = await fixture();
    const path = join(options.home, ".pi", "agent", "settings.json");
    const packages = ["npm:@neralabs/rerail", { source: "npm:@neralabs/rerail@0.1.0", extensions: [] }, "npm:@neralabs/rerail-pack-node", "npm:@other/pkg"];
    await seed(path, { packages });
    const managed = await packageInstall(options, "rerail home");
    vi.stubEnv("RERAIL_HOME", dirname(managed));

    // A checkout registered with `--root` never wrote the npm source, so its removal leaves it.
    const checkout = await unregisterHarnesses({ ...options, harnesses: ["pi"] });
    expect(change(checkout.changes, "pi", "settings.json").action).toBe("unchanged");
    expect((await readJson(path)).packages).toEqual(packages);

    const report = await unregisterHarnesses({ ...options, root: managed, harnesses: ["pi"] });
    expect(change(report.changes, "pi", "settings.json")).toMatchObject({ action: "updated", detail: "remove rerail from Pi packages" });
    expect((await readJson(path)).packages).toEqual(["npm:@neralabs/rerail-pack-node", "npm:@other/pkg"]);
  });
});

describe("OMP plugin install of Rerail", () => {
  const ompPluginNote = "OMP also loads Rerail from its plugin install, so two copies run: remove that one with omp plugin uninstall @neralabs/rerail.";

  /** What `omp plugin install @neralabs/rerail` leaves: the package in OMP's plugin folder, and OMP's plugin lockfile. */
  async function ompPlugin(home: string, lock?: unknown): Promise<string> {
    const plugins = join(home, ".omp", "plugins");
    const copy = join(plugins, "node_modules", "@neralabs", "rerail");
    await mkdir(join(copy, "dist"), { recursive: true });
    await writeFile(join(copy, "package.json"), JSON.stringify({ name: "@neralabs/rerail", version: "0.1.0" }));
    await seed(join(plugins, "package.json"), { dependencies: { "@neralabs/rerail": "0.1.0" } });
    if (lock !== undefined) await seed(join(plugins, "omp-plugins.lock.json"), lock);
    return copy;
  }

  it("tells the person when OMP loads its plugin install of Rerail beside this one, and changes nothing of it", async () => {
    const { home, root, nodePath } = await fixture();
    const copy = await ompPlugin(home, { plugins: { "@neralabs/rerail": { version: "0.1.0", enabledFeatures: null, enabled: true } }, settings: {} });
    const report = await registerHarnesses({ root, home, nodePath, harnesses: ["omp"] });
    expect(report.notes).toContain(ompPluginNote);
    expect(await readJson(join(copy, "package.json"))).toEqual({ name: "@neralabs/rerail", version: "0.1.0" });
    expect(await readlink(join(home, ".omp", "agent", "extensions", "rerail"))).toBe(root);

    expect((await registerHarnesses({ root, home, nodePath, harnesses: ["pi"] })).notes).not.toContain(ompPluginNote);
    expect((await unregisterHarnesses({ root, home, nodePath, harnesses: ["omp"] })).notes).not.toContain(ompPluginNote);
  });

  it("says nothing of a plugin install OMP has disabled, one that links to this install, or none", async () => {
    const { home, root, nodePath } = await fixture();
    expect((await registerHarnesses({ root, home, nodePath, harnesses: ["omp"] })).notes).not.toContain(ompPluginNote);

    await ompPlugin(home, { plugins: { "@neralabs/rerail": { version: "0.1.0", enabledFeatures: null, enabled: false } }, settings: {} });
    expect((await registerHarnesses({ root, home, nodePath, harnesses: ["omp"] })).notes).not.toContain(ompPluginNote);

    const copy = join(home, ".omp", "plugins", "node_modules", "@neralabs", "rerail");
    await removeFolder(copy);
    linkFolder(root, copy);
    await rm(join(home, ".omp", "plugins", "omp-plugins.lock.json"));
    expect((await registerHarnesses({ root, home, nodePath, harnesses: ["omp"] })).notes).not.toContain(ompPluginNote);
  });
});

describe("OMP extensions symlink", () => {
  it("creates the symlink, is idempotent, repoints stale links, and unregisters", async () => {
    const { home, root, nodePath } = await fixture();
    const link = join(home, ".omp", "agent", "extensions", "rerail");

    const first = await registerHarnesses({ root, home, nodePath, harnesses: ["omp"] });
    expect(change(first.changes, "omp", "rerail").action).toBe("created");
    expect(await readlink(link)).toBe(root);

    const second = await registerHarnesses({ root, home, nodePath, harnesses: ["omp"] });
    expect(change(second.changes, "omp", "rerail").action).toBe("unchanged");

    const otherRoot = join(home, "other-root");
    await mkdir(otherRoot);
    const repointed = await registerHarnesses({ root: otherRoot, home, nodePath, harnesses: ["omp"] });
    expect(change(repointed.changes, "omp", "rerail").action).toBe("updated");
    expect(await readlink(link)).toBe(otherRoot);

    const foreign = await unregisterHarnesses({ root, home, nodePath, harnesses: ["omp"] });
    expect(change(foreign.changes, "omp", "rerail").action).toBe("unchanged");
    expect(await readlink(link)).toBe(otherRoot);

    const removed = await unregisterHarnesses({ root: otherRoot, home, nodePath, harnesses: ["omp"] });
    expect(change(removed.changes, "omp", "rerail").action).toBe("updated");
    await expect(lstat(link)).rejects.toMatchObject({ code: "ENOENT" });
    // The extensions folder held only the link, so it goes too.
    await expect(lstat(dirname(link))).rejects.toMatchObject({ code: "ENOENT" });

    const again = await unregisterHarnesses({ root, home, nodePath, harnesses: ["omp"] });
    expect(change(again.changes, "omp", "rerail").action).toBe("unchanged");
  });

  it("keeps Windows junction targets intact while repointing and unregistering", async () => {
    const { home, root, nodePath } = await fixture();
    const link = join(home, ".omp", "agent", "extensions", "rerail");
    const otherRoot = join(home, "other-root");
    await mkdir(otherRoot);
    await writeFile(join(root, "root-marker"), "root");
    await writeFile(join(otherRoot, "other-marker"), "other");

    await registerHarnesses({ root, home, nodePath, platform: "win32", harnesses: ["omp"] });
    await registerHarnesses({ root: otherRoot, home, nodePath, platform: "win32", harnesses: ["omp"] });
    expect(await readFile(join(root, "root-marker"), "utf8")).toBe("root");

    await unregisterHarnesses({ root: otherRoot, home, nodePath, platform: "win32", harnesses: ["omp"] });
    expect(await readFile(join(otherRoot, "other-marker"), "utf8")).toBe("other");
    await expect(lstat(link)).rejects.toMatchObject({ code: "ENOENT" });
  });

  it("refuses to clobber a real directory", async () => {
    const { home, root, nodePath } = await fixture();
    const link = join(home, ".omp", "agent", "extensions", "rerail");
    await mkdir(link, { recursive: true });
    await writeFile(join(link, "index.ts"), "export default () => {};");
    await expect(registerHarnesses({ root, home, nodePath, harnesses: ["omp"] })).rejects.toThrow("not a symlink");
    expect((await lstat(link)).isDirectory()).toBe(true);
    expect(await readFile(join(link, "index.ts"), "utf8")).toBe("export default () => {};");
  });

  it("declares the cwd-selected Rerail MCP bridge in user mcp.json and removes only that entry", async () => {
    const { home, root, nodePath } = await fixture();
    const path = join(home, ".omp", "agent", "mcp.json");
    await seed(path, { mcpServers: { other: { command: "other-mcp" } }, unrelated: true });

    const first = await registerHarnesses({ root, home, nodePath, harnesses: ["omp"] });
    expect(change(first.changes, "omp", "mcp.json").action).toBe("updated");
    expect(await readJson(path)).toEqual({
      mcpServers: { other: { command: "other-mcp" }, rerail: { command: nodePath, args: [join(root, "dist", "cli", "cli.js"), "mcp-bridge"] } },
      unrelated: true,
    });

    const second = await registerHarnesses({ root, home, nodePath, harnesses: ["omp"] });
    expect(change(second.changes, "omp", "mcp.json").action).toBe("unchanged");
    expect(await backups(path)).toHaveLength(1);

    const removed = await unregisterHarnesses({ root, home, nodePath, harnesses: ["omp"] });
    expect(change(removed.changes, "omp", "mcp.json").action).toBe("updated");
    expect(await readJson(path)).toEqual({ mcpServers: { other: { command: "other-mcp" } }, unrelated: true });

    const again = await unregisterHarnesses({ root, home, nodePath, harnesses: ["omp"] });
    expect(change(again.changes, "omp", "mcp.json").action).toBe("unchanged");
  });

  it("keeps a rerail bridge that names another install when removing this one", async () => {
    const { home, root, nodePath } = await fixture();
    const path = join(home, ".omp", "agent", "mcp.json");
    const original = await seed(path, { mcpServers: { rerail: { command: nodePath, args: [join(dirname(home), "checkout", "dist", "cli", "cli.js"), "mcp-bridge"] } } });
    const removed = await unregisterHarnesses({ root, home, nodePath, harnesses: ["omp"] });
    expect(change(removed.changes, "omp", "mcp.json").action).toBe("unchanged");
    expect(await readFile(path, "utf8")).toBe(original);
  });

  it("replaces another install's bridge and extension link under any name, and leaves foreign ones", async () => {
    const { home, root, nodePath } = await fixture();
    const otherInstall = join(home, "other install");
    await seed(join(otherInstall, "package.json"), { name: "@neralabs/rerail" });
    const foreign = join(home, "foreign extension");
    await seed(join(foreign, "package.json"), { name: "foreign" });
    const path = join(home, ".omp", "agent", "mcp.json");
    const otherBridge = { command: "/old/node", args: [join(otherInstall, "dist", "cli", "cli.js"), "mcp-bridge"] };
    const foreignBridge = { command: "/old/node", args: [join(foreign, "dist", "cli", "cli.js"), "mcp-bridge"] };
    await seed(path, { mcpServers: { previous: otherBridge, foreign: foreignBridge } });
    const extensions = join(home, ".omp", "agent", "extensions");
    await mkdir(extensions, { recursive: true });
    linkFolder(otherInstall, join(extensions, "previous"));
    linkFolder(foreign, join(extensions, "foreign"));

    await registerHarnesses({ root, home, nodePath, harnesses: ["omp"] });
    expect(await readJson(path)).toEqual({
      mcpServers: { foreign: foreignBridge, rerail: { command: nodePath, args: [join(root, "dist", "cli", "cli.js"), "mcp-bridge"] } },
    });
    expect((await readdir(extensions)).sort()).toEqual(["foreign", "rerail"]);

    await unregisterHarnesses({ root, home, nodePath, harnesses: ["omp"] });
    expect(await readJson(path)).toEqual({ mcpServers: { foreign: foreignBridge } });
    expect(await readdir(extensions)).toEqual(["foreign"]);
  });

  // An entry whose script is gone, as on an unmounted volume, is replaced only when it has the shape setup writes.
  it("replaces a gone install's bridge and keeps a gone entry that does not run node on a dist/cli/cli.js", async () => {
    const { home, root, nodePath } = await fixture();
    const gone = join(dirname(home), "deleted-home", "current");
    const unmounted = join(dirname(home), "unmounted-volume", "tool");
    const path = join(home, ".omp", "agent", "mcp.json");
    const binTool = { command: "/old/node", args: [join(unmounted, "bin", "cli.js"), "mcp-bridge"] };
    const npxTool = { command: "npx", args: [join(unmounted, "dist", "cli", "cli.js"), "mcp-bridge"] };
    await seed(path, {
      mcpServers: { previous: { command: "/old/node", args: [join(gone, "dist", "cli", "cli.js"), "mcp-bridge"] }, binTool, npxTool },
    });

    await registerHarnesses({ root, home, nodePath, harnesses: ["omp"] });
    expect(await readJson(path)).toEqual({
      mcpServers: { binTool, npxTool, rerail: { command: nodePath, args: [join(root, "dist", "cli", "cli.js"), "mcp-bridge"] } },
    });
  });

  it("creates the user mcp.json when absent and leaves an empty file alone on unregister", async () => {
    const { home, root, nodePath } = await fixture();
    const path = join(home, ".omp", "agent", "mcp.json");

    const created = await registerHarnesses({ root, home, nodePath, harnesses: ["omp"] });
    expect(change(created.changes, "omp", "mcp.json").action).toBe("created");
    expect(await readJson(path)).toEqual({
      mcpServers: { rerail: { command: nodePath, args: [join(root, "dist", "cli", "cli.js"), "mcp-bridge"] } },
    });

    const removed = await unregisterHarnesses({ root, home, nodePath, harnesses: ["omp"] });
    expect(change(removed.changes, "omp", "mcp.json").action).toBe("updated");
    expect(await readJson(path)).toEqual({ mcpServers: {} });
  });
});

describe("symlinked configs", () => {
  it("writes through a symlink to its target and keeps the link intact", async context => {
    const { home, root, nodePath } = await fixture();
    const link = join(home, ".claude", "settings.json");
    const target = join(home, "dotfiles", "claude.json");
    await seed(target, { theme: "dark" });
    await mkdir(dirname(link), { recursive: true });
    symlinkOrSkip(context, target, link);

    const report = await registerHarnesses({ root, home, nodePath, harnesses: ["claude-code"] });
    expect(change(report.changes, "claude-code", "settings.json").action).toBe("updated");
    expect((await lstat(link)).isSymbolicLink()).toBe(true);
    expect(await readlink(link)).toBe(target);
    const settings = await readJson(target);
    expect(settings.theme).toBe("dark");
    expect(Object.keys(settings.hooks as object)).toContain("SessionStart");
    expect(await backups(target)).toHaveLength(1);
    expect(await readdir(dirname(link))).toEqual(["commands", "settings.json"]);
  });

  it("creates the target of a dangling symlink instead of replacing the link", async context => {
    const { home, root, nodePath } = await fixture();
    const link = join(home, ".cursor", "hooks.json");
    const target = join(home, "dotfiles", "cursor-hooks.json");
    await mkdir(dirname(link), { recursive: true });
    symlinkOrSkip(context, target, link);

    const report = await registerHarnesses({ root, home, nodePath, harnesses: ["cursor"] });
    expect(change(report.changes, "cursor", "hooks.json").action).toBe("created");
    expect((await lstat(link)).isSymbolicLink()).toBe(true);
    expect(await readlink(link)).toBe(target);
    const config = await readJson(target);
    expect(Object.keys(config.hooks as object)).toEqual([...CURSOR_HOOK_EVENTS]);
    expect(await readJson(link)).toEqual(config);
    expect(await readdir(dirname(target))).toEqual(["cursor-hooks.json"]);
  });
});

describe("preflight", () => {
  it("writes nothing when a later harness config is malformed", async () => {
    const { home, root, nodePath } = await fixture();
    const claude = join(home, ".claude", "settings.json");
    const original = await seed(claude, { theme: "dark" });
    const cursor = join(home, ".cursor", "hooks.json");
    await mkdir(dirname(cursor), { recursive: true });
    await writeFile(cursor, "{ not json");

    await expect(
      registerHarnesses({ root, home, nodePath, harnesses: ["omp", "claude-code", "cursor"] }),
    ).rejects.toThrow(cursor);
    expect(await readFile(claude, "utf8")).toBe(original);
    expect(await readdir(dirname(claude))).toEqual(["settings.json"]);
    await expect(lstat(join(home, ".omp"))).rejects.toMatchObject({ code: "ENOENT" });
    await expect(lstat(claudeStatusDatabasePath(home))).rejects.toMatchObject({ code: "ENOENT" });
  });
});

describe("dry run", () => {
  it("reports every change without touching the filesystem", async ({ skip }) => {
    skip(WINDOWS, POSIX_SETUP);
    const { home, root, nodePath } = await fixture();
    const claude = join(home, ".claude", "settings.json");
    const original = await seed(claude, { theme: "dark" });
    await mkdir(join(home, ".omp", "agent", "extensions"), { recursive: true });
    linkFolder(join(home, "elsewhere"), join(home, ".omp", "agent", "extensions", "rerail"));
    const project = join(home, "project");

    const report = await registerHarnesses({
      root,
      home,
      nodePath,
      harnesses: HARNESSES,
      dryRun: true,
    });
    const actions = Object.fromEntries(
      report.changes.map((entry) => [`${entry.harness}:${entry.path.slice(home.length)}`, entry.action]),
    );
    const commands = (harness: "claude-code" | "cursor", directory: string) => Object.fromEntries(
      RERAIL_COMMANDS.map(({ name }) => [`${harness}:/${directory}/commands/${name}.md`, "created"]),
    );
    expect(actions).toEqual({
      "omp:/.omp/agent/extensions/rerail": "updated",
      "omp:/.omp/agent/mcp.json": "created",
      "pi:/.pi/agent/settings.json": "created",
      "claude-code:/.claude/settings.json": "updated",
      ...commands("claude-code", ".claude"),
      "codex:/.codex/hooks.json": "created",
      ...Object.fromEntries(RERAIL_COMMANDS.map(({ name }) => [`codex:/.codex/skills/${name}/SKILL.md`, "created"])),
      "cursor:/.cursor/hooks.json": "created",
      ...commands("cursor", ".cursor"),
    });
    expect(report.changes.every((entry) => entry.detail.endsWith("(dry run)"))).toBe(true);

    expect(await readFile(claude, "utf8")).toBe(original);
    expect(await readdir(dirname(claude))).toEqual(["settings.json"]);
    await expect(lstat(join(home, ".claude", "commands"))).rejects.toMatchObject({ code: "ENOENT" });
    expect(await readlink(join(home, ".omp", "agent", "extensions", "rerail"))).toBe(join(home, "elsewhere"));
    await expect(lstat(join(home, ".omp", "agent", "mcp.json"))).rejects.toMatchObject({ code: "ENOENT" });
    await expect(lstat(project)).rejects.toMatchObject({ code: "ENOENT" });
    await expect(lstat(join(home, ".pi"))).rejects.toMatchObject({ code: "ENOENT" });
    await expect(lstat(join(home, ".codex"))).rejects.toMatchObject({ code: "ENOENT" });
    await expect(lstat(join(home, ".cursor"))).rejects.toMatchObject({ code: "ENOENT" });
  });
});
