import { afterEach, describe, expect, it, vi } from "vitest";
import { chmod, lstat, mkdir, mkdtemp, readdir, readFile, rm, symlink, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join, win32 } from "node:path";
import {
  codingAgentStates, connectCodingAgents, forgetSeenCodingAgents, managedInstall, recordSeenCodingAgents, refreshCodingAgents, registrationRoot,
  seenCodingAgents, type DataAccessOptions,
} from "../../src/setup/coding-agents.js";
import { pinnedNodePath } from "../../src/engine/index.js";
import { CODEX_HOOK_EVENTS, NODE_HOOK_FALLBACK_NOTE, registerHarnesses, unregisterHarnesses, type Harness } from "../../src/setup/harness-registration.js";
import { NO_POSIX_MODES, POSIX_MODES } from "../support/platform/file-mode.js";
import { removeFolder } from "../support/platform/remove-folder.js";

// Each look for a program on PATH, passed through and watched: it checks a file in each PATH entry.
const looksOnPath = vi.hoisted(() => vi.fn<(name: string) => void>());
vi.mock("../../src/engine/system-programs.js", async importOriginal => {
  const actual = await importOriginal<{ programOnPath: (name: string, search?: object) => string | undefined }>();
  return { ...actual, programOnPath: (name: string, search?: object) => (looksOnPath(name), actual.programOnPath(name, search)) };
});

/** `text` as it stands inside a JSON string: a Windows path's backslashes are written twice there. */
const inJson = (text: string): string => JSON.stringify(text).slice(1, -1);

/**
 * Why a check of a registration made for Linux skips on Windows: set-up writes that registration's paths by POSIX rules
 * (`pathsOf`), and on a Windows computer a dry run for Linux plans its Claude Code and Cursor hooks again, so it never
 * reads as connected there. test/setup/harness-registration.test.ts skips its checks of the Linux forms there too. The
 * checks that register for `win32` run everywhere.
 */
const POSIX_SETUP = "checks a registration made off Windows; the checks that register for win32 run everywhere";
const WINDOWS = process.platform === "win32";

const temporaryDirectories: string[] = [];
afterEach(async () => {
  vi.unstubAllEnvs();
  await Promise.all(temporaryDirectories.splice(0).map(path => removeFolder(path)));
});

/** Pi's settings, after writing `{ packages }` when given, as Pi's gallery or set-up wrote them. */
async function piSettings(home: string, packages?: unknown[]): Promise<unknown> {
  const settings = join(home, ".pi", "agent", "settings.json");
  if (packages !== undefined) {
    await mkdir(dirname(settings), { recursive: true });
    await writeFile(settings, JSON.stringify({ packages }));
  }
  return JSON.parse(await readFile(settings, "utf8"));
}

/** A Rerail package root and a coding-agent home with Claude Code registered against it, `/rerail-show-me` since deleted. */
async function fixture() {
  const base = await mkdtemp(join(tmpdir(), "rerail-coding-agents-"));
  temporaryDirectories.push(base);
  const packageRoot = async (name: string): Promise<string> => {
    const root = join(base, name, "current");
    await mkdir(join(root, "dist"), { recursive: true });
    await writeFile(join(root, "package.json"), JSON.stringify({ name: "@neralabs/rerail", version: "1.0.0" }));
    return root;
  };
  const root = await packageRoot("rerail-home");
  const home = join(base, "home");
  await registerHarnesses({ root, home, harnesses: ["claude-code"] });
  const commands = join(home, ".claude", "commands");
  await rm(join(commands, "rerail-show-me.md"));
  return { base, root, home, commands, packageRoot };
}

describe("refreshCodingAgents", () => {
  it("installs new commands and removes retired ones in registered agents only, then has nothing left to do", async () => {
    const { root, home, commands, packageRoot } = await fixture();
    const retired = join(commands, "rerail-ui.md");
    await writeFile(retired, `Run:\n${process.execPath} ${join(root, "dist", "cli", "cli.js")} ui\n`);
    await mkdir(join(home, ".cursor"));
    const elsewhere = await packageRoot("elsewhere");
    await registerHarnesses({ root: elsewhere, home, harnesses: ["codex"] });
    const codexHooks = await readFile(join(home, ".codex", "hooks.json"), "utf8");

    const first = await refreshCodingAgents(root, home);
    expect(first.agents).toEqual(["claude-code"]);
    expect(first.failures).toEqual([]);
    expect(first.changes.filter(change => change.action !== "unchanged").map(change => change.path).sort())
      .toEqual([join(commands, "rerail-show-me.md"), retired].sort());
    expect(await readFile(join(commands, "rerail-show-me.md"), "utf8")).toContain(join(root, "dist", "cli", "cli.js"));
    expect((await readdir(commands)).filter(name => name.endsWith(".md"))).not.toContain("rerail-ui.md");
    expect(await readdir(join(home, ".cursor"))).toEqual([]);
    expect(await readFile(join(home, ".codex", "hooks.json"), "utf8")).toBe(codexHooks);

    const second = await refreshCodingAgents(root, home);
    expect(second.agents).toEqual(["claude-code"]);
    expect(second.changes.every(change => change.action === "unchanged")).toBe(true);
  });

  it("refreshes the other agents when a connected agent's registration cannot be written, and names that one", async () => {
    const { root, home, commands } = await fixture();
    await registerHarnesses({ root, home, harnesses: ["codex"] });
    const path = join(home, ".codex", "hooks.json");
    const config = JSON.parse(await readFile(path, "utf8")) as { hooks: Record<string, unknown> };
    // Rerail's other hooks still name the root, so Codex is connected; registering cannot add to an event that is not a list.
    config.hooks[CODEX_HOOK_EVENTS[0]!] = "not a list";
    await writeFile(path, JSON.stringify(config));

    const result = await refreshCodingAgents(root, home);
    expect(result.agents).toEqual(["claude-code"]);
    expect(result.failures).toEqual([{ agent: "codex", message: expect.stringContaining(path) }]);
    expect(result.unchecked).toEqual([]);
    expect(await readdir(commands)).toContain("rerail-show-me.md");
  });

  it("leaves an agent alone, without failing, when its configuration cannot be read to tell whether it is connected", async () => {
    const { root, home, commands } = await fixture();
    const cursorHooks = join(home, ".cursor", "hooks.json");
    await mkdir(join(home, ".cursor"));
    await writeFile(cursorHooks, "{ not json");

    const result = await refreshCodingAgents(root, home);
    expect(result.agents).toEqual(["claude-code"]);
    expect(result.failures).toEqual([]);
    expect(result.unchecked).toEqual([{ agent: "cursor", message: expect.stringContaining(cursorHooks) }]);
    expect(await readdir(join(home, ".cursor"))).toEqual(["hooks.json"]);
    expect(await readFile(cursorHooks, "utf8")).toBe("{ not json");
    expect(await readdir(commands)).toContain("rerail-show-me.md");
  });

  it("leaves OMP alone when its rerail MCP bridge names another install", async () => {
    const { root, home, packageRoot } = await fixture();
    await registerHarnesses({ root: await packageRoot("elsewhere"), home, harnesses: ["omp"] });
    const mcp = await readFile(join(home, ".omp", "agent", "mcp.json"), "utf8");

    const result = await refreshCodingAgents(root, home);
    expect(result.agents).toEqual(["claude-code"]);
    expect(await readFile(join(home, ".omp", "agent", "mcp.json"), "utf8")).toBe(mcp);
  });

  // `pi install npm:@neralabs/rerail` from Pi's gallery stands in for the managed install, so `rerail update` swaps it.
  it("swaps Pi's gallery entry for the managed install, and leaves it for any other root", async () => {
    const { base, root, home, packageRoot } = await fixture();
    vi.stubEnv("RERAIL_HOME", join(base, "rerail-home"));
    await piSettings(home, ["npm:@other/pkg", "npm:@neralabs/rerail"]);

    const checkout = await refreshCodingAgents(await packageRoot("checkout"), home);
    expect(checkout.agents).toEqual([]);
    expect(await piSettings(home)).toEqual({ packages: ["npm:@other/pkg", "npm:@neralabs/rerail"] });

    const managed = await refreshCodingAgents(root, home);
    expect(managed.agents).toEqual(["pi", "claude-code"]);
    expect(await piSettings(home)).toEqual({ packages: ["npm:@other/pkg", root] });
  });

  it("does nothing when no agent is registered", async () => {
    const base = await mkdtemp(join(tmpdir(), "rerail-coding-agents-"));
    temporaryDirectories.push(base);
    const home = join(base, "home");
    await mkdir(join(home, ".claude"), { recursive: true });
    await mkdir(join(home, ".cursor"));
    const result = await refreshCodingAgents(join(base, "root"), home);
    expect(result).toEqual({ agents: [], changes: [], notes: [], failures: [], unchecked: [] });
    expect((await readdir(home)).sort()).toEqual([".claude", ".cursor"]);
    expect(await readdir(join(home, ".cursor"))).toEqual([]);
  });
});

describe("connectCodingAgents", () => {
  it("connects the other agents when one's config is not plain JSON, and leaves that file as it is", async () => {
    const { root, home } = await fixture();
    const settings = join(home, ".claude", "settings.json");
    const commented = "{\n  // mine\n  \"theme\": \"dark\",\n}\n";
    await writeFile(settings, commented);
    await mkdir(join(home, ".cursor"));
    const result = await connectCodingAgents(root, home, ["claude-code", "cursor"]);
    expect(result.failures).toEqual([{ agent: "claude-code", file: settings, message: expect.stringContaining("JSON") }]);
    expect(result.changed).toEqual(["cursor"]);
    expect(result.all).toEqual(["cursor"]);
    expect(result.restartRequired).toBe(true);
    expect(await readFile(settings, "utf8")).toBe(commented);
    expect(await readdir(join(home, ".claude"))).toEqual(expect.not.arrayContaining([expect.stringMatching(/\.bak$/u)]));
    expect(await readFile(join(home, ".cursor", "hooks.json"), "utf8")).toContain(inJson(join(root, "dist", "hosts", "cursor", "cursor-hook.js")));
  });

  it("counts an agent as connected when its registration is out of date, as after Node moved, without touching it", async () => {
    const { root, home } = await fixture();
    // Registered by a Node that has moved since (nvm switched, or Homebrew's versioned keg is gone).
    const settings = join(home, ".claude", "settings.json");
    const registered = await readFile(settings, "utf8");
    const stale = registered.replaceAll(inJson(pinnedNodePath()), "/old/node-v24.0.0/bin/node");
    expect(stale).not.toBe(registered);
    await writeFile(settings, stale);

    const result = await connectCodingAgents(root, home, []);
    expect(result.all).toEqual(["claude-code"]);
    expect(result.changed).toEqual([]);
    expect(result.restartRequired).toBe(false);
    expect(await readFile(settings, "utf8")).toBe(stale);
  });

  it("swaps a Pi gallery entry added since Pi was connected, though Pi is not named, and does not count Pi as newly connected", async () => {
    const { base, root, home } = await fixture();
    vi.stubEnv("RERAIL_HOME", join(base, "rerail-home"));
    await piSettings(home, [root, "npm:@neralabs/rerail@0.1.0"]);

    const result = await connectCodingAgents(root, home, []);
    expect(result.changed).toEqual([]);
    expect(result.all).toEqual(["pi", "claude-code"]);
    expect(await piSettings(home)).toEqual({ packages: [root] });
  });

  it("leaves Pi's gallery entry beside its own with onlyNamed, as --agents none asks, and still counts Pi as connected", async () => {
    const { base, root, home } = await fixture();
    vi.stubEnv("RERAIL_HOME", join(base, "rerail-home"));
    await piSettings(home, [root, "npm:@neralabs/rerail@0.1.0"]);

    const result = await connectCodingAgents(root, home, [], undefined, { onlyNamed: true });
    expect(result.changed).toEqual([]);
    expect(result.all).toEqual(["pi", "claude-code"]);
    expect(await piSettings(home)).toEqual({ packages: [root, "npm:@neralabs/rerail@0.1.0"] });
  });

  // The gallery entry alone counts as registered for the managed install, but set-up never connected that Pi.
  it("leaves a Pi holding only the gallery entry alone when the agents named leave Pi out", async () => {
    const { base, root, home } = await fixture();
    vi.stubEnv("RERAIL_HOME", join(base, "rerail-home"));
    await mkdir(join(home, ".codex"));
    await piSettings(home, ["npm:@neralabs/rerail@0.1.0"]);

    const result = await connectCodingAgents(root, home, ["codex"]);
    expect(result.changed).toEqual(["codex"]);
    expect(await piSettings(home)).toEqual({ packages: ["npm:@neralabs/rerail@0.1.0"] });
  });

  it("says OMP loads its own plugin install of Rerail too whenever OMP is connected, named or not", async () => {
    const { root, home } = await fixture();
    await registerHarnesses({ root, home, harnesses: ["omp"] });
    const copy = join(home, ".omp", "plugins", "node_modules", "@neralabs", "rerail");
    await mkdir(copy, { recursive: true });
    await writeFile(join(copy, "package.json"), JSON.stringify({ name: "@neralabs/rerail", version: "0.1.0" }));

    expect((await connectCodingAgents(root, home, [])).ompPlugin).toBe(true);
    expect((await connectCodingAgents(root, home, ["omp"])).ompPlugin).toBe(true);
  });
});

describe("whether a coding agent can read Rerail's data", () => {
  /**
   * A package root and a coding-agent home with `agents` connected to it as set-up connects them on `platform`, the
   * platform a check of it then names; `before` runs ahead of connecting.
   */
  async function connected(agents: Harness[], before: (home: string) => Promise<void> = async () => {}, platform: NodeJS.Platform = "linux") {
    const base = await mkdtemp(join(tmpdir(), "rerail-data-access-"));
    temporaryDirectories.push(base);
    const root = join(base, "rerail-home", "current");
    await mkdir(join(root, "dist"), { recursive: true });
    await writeFile(join(root, "package.json"), JSON.stringify({ name: "@neralabs/rerail", version: "1.0.0" }));
    const home = join(base, "home");
    await mkdir(home);
    await before(home);
    await registerHarnesses({ root, home, harnesses: agents, platform });
    return { root, home, managed: join(base, "managed-settings.json") };
  }

  /**
   * A folder of `base` whose `node.exe` is the node running this test, the recorded node of a registration that names
   * none: that node itself on Windows, a link to it elsewhere.
   */
  async function folderOfThisNode(base: string): Promise<string> {
    if (process.platform === "win32") return dirname(process.execPath);
    const folder = join(base, "this-node");
    await mkdir(folder);
    await symlink(process.execPath, join(folder, "node.exe"));
    return folder;
  }

  async function stateOf(root: string, home: string, id: Harness, options: DataAccessOptions) {
    const state = (await codingAgentStates(root, home, options)).find(agent => agent.id === id)!;
    return { connected: state.connected, access: state.rerailData.access };
  }

  /** A `.cursor/cli-config.json` in `home`, which the Cursor CLI reads and set-up adds its denies to. */
  async function cursorCliConfig(home: string): Promise<void> {
    await mkdir(join(home, ".cursor"));
    await writeFile(join(home, ".cursor", "cli-config.json"), "{}\n");
  }

  it("counts Claude Code as kept out only while its sandbox is on, in its user or managed settings", async ({ skip }) => {
    skip(WINDOWS, POSIX_SETUP);
    const { root, home, managed } = await connected(["claude-code"]);
    const settings = join(home, ".claude", "settings.json");
    const registered = JSON.parse(await readFile(settings, "utf8")) as { sandbox?: Record<string, unknown> };
    const withSandbox = (enabled: boolean) => JSON.stringify({ ...registered, sandbox: { ...registered.sandbox, enabled } });
    const claude = () => stateOf(root, home, "claude-code", { platform: "linux", claudeManagedSettings: managed });

    expect(await claude()).toEqual({ connected: true, access: "file-tools" });

    await writeFile(settings, withSandbox(true));
    expect(await claude()).toEqual({ connected: true, access: "kept-out" });
    // Managed settings win over the user's.
    await writeFile(managed, JSON.stringify({ sandbox: { enabled: false } }));
    expect(await claude()).toEqual({ connected: true, access: "file-tools" });

    await writeFile(settings, JSON.stringify(registered));
    await writeFile(managed, JSON.stringify({ sandbox: { enabled: true } }));
    expect(await claude()).toEqual({ connected: true, access: "kept-out" });

    await writeFile(managed, "{ \"sandbox\": { \"enabled\": true }, }");
    expect(await claude()).toEqual({ connected: true, access: "file-tools" });

    // A user settings file that is not valid JSON: the connection cannot be checked, so nothing is known to keep it out.
    await writeFile(settings, "{ \"sandbox\": { \"enabled\": true }, }");
    await rm(managed);
    expect(await claude()).toEqual({ connected: false, access: "open" });
  });

  it("counts Claude Code on native Windows as keeping only its file tools out, whatever its sandbox setting says", async () => {
    const { root, home, managed } = await connected(["claude-code"], async () => {}, "win32");
    const settings = join(home, ".claude", "settings.json");
    await writeFile(settings, JSON.stringify({ ...JSON.parse(await readFile(settings, "utf8")), sandbox: { enabled: true } }));
    expect(await stateOf(root, home, "claude-code", { platform: "win32", claudeManagedSettings: managed })).toEqual({ connected: true, access: "file-tools" });
  });

  it("offers turning Claude Code's sandbox on as the fix only where it is off and Claude Code has one", async ({ skip }) => {
    skip(WINDOWS, POSIX_SETUP);
    const { root, home, managed } = await connected(["claude-code"]);
    const settings = join(home, ".claude", "settings.json");
    const fixOn = async (platform: NodeJS.Platform) =>
      (await codingAgentStates(root, home, { platform, claudeManagedSettings: managed })).find(agent => agent.id === "claude-code")!.rerailData.fix;

    expect(await fixOn("linux")).toBe("Turn it on to keep them out too: run /sandbox in Claude Code.");
    await writeFile(settings, JSON.stringify({ ...JSON.parse(await readFile(settings, "utf8")), sandbox: { enabled: true } }));
    expect(await fixOn("linux")).toBeNull();
  });

  it("offers no fix for Claude Code on native Windows, where it has no sandbox", async () => {
    const { root, home, managed } = await connected(["claude-code"], async () => {}, "win32");
    const state = (await codingAgentStates(root, home, { platform: "win32", claudeManagedSettings: managed })).find(agent => agent.id === "claude-code")!;
    expect(state.rerailData).toMatchObject({ access: "file-tools", fix: null });
    expect(state.rerailData.why).toContain("no sandbox on Windows");
  });

  it("counts the Cursor CLI's file tools as kept out only where its cli-config.json held Rerail's denies", async ({ skip }) => {
    skip(WINDOWS, POSIX_SETUP);
    const withConfig = await connected(["cursor"], cursorCliConfig);
    expect(await stateOf(withConfig.root, withConfig.home, "cursor", { platform: "linux" })).toEqual({ connected: true, access: "file-tools" });

    const without = await connected(["cursor"]);
    expect(await stateOf(without.root, without.home, "cursor", { platform: "linux" })).toEqual({ connected: true, access: "open" });
  });

  it("counts the Cursor CLI's file tools as kept out on Windows too where its cli-config.json held Rerail's denies", async () => {
    const { root, home } = await connected(["cursor"], cursorCliConfig, "win32");
    expect(await stateOf(root, home, "cursor", { platform: "win32" })).toEqual({ connected: true, access: "file-tools" });
  });

  it("counts Claude Code on Windows as connected whatever node PATH finds first for whoever asks", async () => {
    // Versions 0.1.4 and earlier wrote Claude Code's Windows hooks with `node` always; 0.1.5 to 0.2.1 with `node` where
    // set-up's PATH found the recorded node, here the one running this test, and with cmd.exe where it found another;
    // this one writes cmd.exe. The dashboard and `rerail status` ask from the daemon and the shell, each with a PATH of
    // its own.
    let recorded = "";
    const { root, home } = await connected(["claude-code"], async home => {
      recorded = await folderOfThisNode(dirname(home));
      vi.stubEnv("PATHEXT", ".exe");
      vi.stubEnv("PATH", recorded);
    }, "win32");
    const other = join(dirname(home), "other-node");
    await mkdir(other);
    await writeFile(join(other, "node.exe"), "");
    // A cmd.exe that runs commands at the path set-up names, on Linux too: set-up writes a cmd.exe entry only there.
    const cmd = win32.join(process.env.SystemRoot || String.raw`C:\Windows`, "System32", "cmd.exe");
    const cmdRuns = (path: string) => path === cmd;
    const askedWith = async (path: string) => {
      vi.stubEnv("PATH", path);
      return stateOf(root, home, "claude-code", { platform: "win32", claudeManagedSettings: null, cmdRuns });
    };

    expect(await askedWith(other)).toEqual({ connected: true, access: "file-tools" });
    await registerHarnesses({ root, home, harnesses: ["claude-code"], platform: "win32", cmdRuns });
    expect(await readFile(join(home, ".claude", "settings.json"), "utf8")).toContain(inJson(cmd));
    expect(await askedWith(recorded)).toEqual({ connected: true, access: "file-tools" });
  });

  it("reads Claude Code on Windows as connected and registered, and takes it out, without looking for node on PATH", async () => {
    // The daemon reads whether Rerail is connected on its event loop each time the dashboard's Settings opens, and
    // `rerail update` reads whether an agent is registered before it registers it again. A look for node on PATH checks
    // a file in each PATH entry, which a share that does not answer holds for about 21 s: no registration looks.
    const { root, home } = await connected(["claude-code"], async () => {}, "win32");
    const settings = join(home, ".claude", "settings.json");
    const other = join(dirname(home), "other-node");
    await mkdir(other);
    await writeFile(join(other, "node.exe"), "");
    vi.stubEnv("PATHEXT", ".exe");
    vi.stubEnv("PATH", other);
    const cmd = win32.join(process.env.SystemRoot || String.raw`C:\Windows`, "System32", "cmd.exe");
    const cmdRuns = (path: string) => path === cmd;
    const windows = { root, home, harnesses: ["claude-code"] as const, platform: "win32" as const, cmdRuns };
    looksOnPath.mockClear();
    await registerHarnesses(windows);
    expect(await readFile(settings, "utf8")).toContain(inJson(cmd));
    expect(looksOnPath).not.toHaveBeenCalled();

    expect(await stateOf(root, home, "claude-code", { platform: "win32", claudeManagedSettings: null, cmdRuns })).toEqual({ connected: true, access: "file-tools" });
    // The question `rerail update` and set-up ask of each coding agent (`isRegistered`): would a removal change anything.
    const removal = await unregisterHarnesses({ ...windows, dryRun: true });
    expect(removal.changes.some(change => change.harness === "claude-code" && change.action !== "unchanged" && change.action !== "skipped")).toBe(true);
    await unregisterHarnesses(windows);
    expect(await readFile(settings, "utf8")).not.toContain("hook-launcher");
    expect(looksOnPath).not.toHaveBeenCalled();
  });

  it("counts Claude Code on Windows as connected from the cmd.exe entry set-up wrote, and starts no cmd.exe to check", async () => {
    // `rerail status` and the dashboard's Settings ask each time. A start of cmd.exe that fails once (an antivirus scan,
    // a loaded computer) must not show hooks that run as not connected, nor a dashboard request wait on cmd.exe.
    const { root, home } = await connected(["claude-code"], async () => {}, "win32");
    const cmd = win32.join(process.env.SystemRoot || String.raw`C:\Windows`, "System32", "cmd.exe");
    await registerHarnesses({ root, home, harnesses: ["claude-code"], platform: "win32", cmdRuns: path => path === cmd });
    expect(await readFile(join(home, ".claude", "settings.json"), "utf8")).toContain(inJson(cmd));
    const started: string[] = [];
    const failsThisTime = (path: string) => {
      started.push(path);
      return false;
    };

    expect(await stateOf(root, home, "claude-code", { platform: "win32", claudeManagedSettings: null, cmdRuns: failsThisTime })).toEqual({ connected: true, access: "file-tools" });
    expect(started).toEqual([]);
  });

  it.runIf(process.platform === "win32")("tells set-up and the refresh when cmd.exe ran no command and Claude Code's hooks start with node", async () => {
    const { root, home } = await connected(["claude-code"], async () => {}, "win32");
    // A full path that names no folder on any computer that runs this test: the start of cmd.exe fails.
    vi.stubEnv("SystemRoot", String.raw`Z:\rerail-test-no-windows`);

    expect((await connectCodingAgents(root, home, ["claude-code"])).nodeHookFallback).toBe(true);
    expect((await refreshCodingAgents(root, home)).notes).toContain(NODE_HOOK_FALLBACK_NOTE);
    vi.unstubAllEnvs();
    expect((await connectCodingAgents(root, home, ["claude-code"])).nodeHookFallback).toBe(false);
  });
});

describe("seen coding agents", () => {
  it("has no record until one is written, keeps every agent recorded since, and forgets one it could not connect", async () => {
    const home = await mkdtemp(join(tmpdir(), "rerail-seen-"));
    temporaryDirectories.push(home);
    expect(seenCodingAgents(home)).toBeUndefined();
    await recordSeenCodingAgents(home, []);
    expect(seenCodingAgents(home)).toEqual([]);
    await recordSeenCodingAgents(home, ["cursor"]);
    await recordSeenCodingAgents(home, ["codex", "cursor"]);
    expect(seenCodingAgents(home)).toEqual(["codex", "cursor"]);
    await forgetSeenCodingAgents(home, ["codex"]);
    expect(seenCodingAgents(home)).toEqual(["cursor"]);
  });

  it("treats a record it cannot read as no record", async () => {
    const home = await mkdtemp(join(tmpdir(), "rerail-seen-"));
    temporaryDirectories.push(home);
    await writeFile(join(home, "coding-agents.json"), "{ not json");
    expect(seenCodingAgents(home)).toBeUndefined();
    await recordSeenCodingAgents(home, ["claude-code"]);
    expect(seenCodingAgents(home)).toEqual(["claude-code"]);
  });
});

describe("the managed install at <rerail home>/current", () => {
  it("reads a current this account cannot look at as gone, not absent, and registers the running package for it", async ({ skip }) => {
    skip(!POSIX_MODES, NO_POSIX_MODES);
    const home = await mkdtemp(join(tmpdir(), "rerail-managed-"));
    temporaryDirectories.push(home);
    await symlink(join("versions", "0.2.2"), join(home, "current"));
    // No search permission, as in a Rerail home another account made private: the lstat of `current` fails with EACCES.
    await chmod(home, 0o600);
    try {
      skip(await lstat(join(home, "current")).then(() => true, () => false), "this process reads past mode 600");
      expect([managedInstall(home), registrationRoot(home, "/package")]).toEqual(["gone", "/package"]);
    } finally {
      await chmod(home, 0o700);
    }
  });
});
