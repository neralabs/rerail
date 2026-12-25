import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
const daemonStop = vi.hoisted(() => ({
  beforeStopped: undefined as undefined | ((home: string) => Promise<void>),
  result: "stopped" as "stopped" | "not-running" | "not-daemon" | "record-changed",
  /** The machine each stop was asked on. */
  machines: [] as unknown[],
  /** What a lookup finds, where a case stands in for the home's daemon; undefined looks up the real one. */
  lookup: undefined as undefined | FoundDaemon,
  /** The port each start asked for, where a case stands in for the start; undefined starts a real daemon. */
  starts: undefined as undefined | Array<number | undefined>,
}));
/** The daemon a lookup finds, when a test names one, and the start that replaces a daemon from another package. */
const daemonRun = vi.hoisted(() => ({
  found: undefined as undefined | DaemonLookup | Error,
  replace: undefined as undefined | ((control: { packageRoot: string }, options: DaemonLaunchOptions) => Promise<{ started: boolean; daemon: { state: DaemonState; health: DaemonHealth } }>),
}));
/** Every page set-up asked the daemon to open, with the home it named, and what the daemon answers. */
const daemonOpen = vi.hoisted(() => ({
  asked: [] as Array<{ page: string; home: string }>,
  answer: { opening: "system-browser" } as { opening: "system-browser" | "none" | "unanswered"; reason?: string },
}));
vi.mock("../../src/runtime/daemon-control.js", async () => {
  const actual = await vi.importActual<typeof import("../../src/runtime/daemon-control.js")>("../../src/runtime/daemon-control.js");
  return {
    ...actual,
    // A running daemon's exit closes its last connection; the test stands in for that close, and for what the stop says.
    stopDaemon: async (home: string, machine?: import("../../src/runtime/index.js").DaemonMachine) => {
      daemonStop.machines.push(machine);
      if (daemonStop.beforeStopped === undefined) return await actual.stopDaemon(home, machine);
      await daemonStop.beforeStopped(home);
      return daemonStop.result;
    },
    lookupDaemon: async (...args: Parameters<typeof actual.lookupDaemon>) => {
      if (daemonRun.found instanceof Error) throw daemonRun.found;
      return daemonRun.found ?? daemonStop.lookup ?? await actual.lookupDaemon(...args);
    },
    startDaemonForPackage: async (...args: Parameters<typeof actual.startDaemonForPackage>) =>
      daemonRun.replace === undefined ? await actual.startDaemonForPackage(...args) : await daemonRun.replace(args[0], args[1]),
    // A started daemon of the start's package, on the port it asked for, else the found daemon's.
    startDaemon: async (...args: Parameters<typeof actual.startDaemon>) => {
      if (daemonStop.starts === undefined) return await actual.startDaemon(...args);
      daemonStop.starts.push(args[1].port);
      const found = daemonStop.lookup!;
      const port = args[1].port ?? found.state.port;
      const state = { ...found.state, pid: found.state.pid + 1, port, url: `http://127.0.0.1:${port}/`, packageRoot: args[0].packageRoot };
      // Set-up reads the started daemon's state alone and passes its health on unread.
      return { started: true, daemon: { state, health: found.status === "running" ? found.health : undefined } };
    },
    openDashboardThroughDaemon: async (page: string, home: string) => {
      daemonOpen.asked.push({ page, home });
      return daemonOpen.answer;
    },
  };
});
import { existsSync, writeFileSync } from "node:fs";
import { lstat, mkdir, mkdtemp, readdir, readFile, readlink, realpath, rm, stat, symlink, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { basename, dirname, join } from "node:path";
import { CONSENT_FILE, cleanupCommand, runInstallCommand, setupEnvironment, type SetupContext } from "../../src/cli/setup-cli.js";
import { fakeMachine } from "../support/platform/daemon-machine.js";
import { holdHomeAsDaemon } from "../support/processes/home-lock.js";
import {
  CLAUDE_STATUS_DATABASE_FILE,
  CURRENT_LINK,
  LAUNCHER_DIR,
  LAUNCHER_PATH_FILE,
  launcherPathMarker,
  ManagedUpdater,
  registrationRoot as packageRegistrationRoot,
  SEEN_AGENTS_FILE,
  UPDATE_CHECK_FILE,
  UPDATE_LOCK_DIR,
  UPDATE_STATE_FILE,
  VERSIONS_DIR,
} from "../../src/setup/index.js";
import { ACTIVE_PROFILE_FILE, DEVICE_SECRETS_DIR, PROFILES_DIR } from "../../src/activation/index.js";
import { DAEMON_PORT_FILE } from "../../src/daemon/index.js";
import { INSTALLED_PACKS_DIR, installedKernelsPrefix, KERNELS_STAGING_DIR, LOCKS_DIR, openRerailDatabase, PACK_REFRESH_FOLDER, RERAIL_DATABASE_FILE, RR_CHILDREN_FOLDER, RULES_DUMP_FILE, STATUS_LINES_FOLDER, UNTAKEN_EVENTS_DIR } from "../../src/engine/index.js";
import { CURSOR_CLOUD_MARKER } from "../../src/hosts/cursor/index.js";
import {
  AUTOSTART_CLAIM_FILE,
  DAEMON_ACCESS_TOKEN_FILE,
  DAEMON_LOG_FILE,
  DAEMON_STATE_FILE,
  DaemonStillStartingError,
  START_LOCK_DIR,
  WAITED_START_FAILED_FILE,
  type DaemonHealth,
  type DaemonLaunchOptions,
  type DaemonLookup,
  type DaemonState,
} from "../../src/runtime/index.js";
import { POSIX_MODES } from "../support/platform/file-mode.js";
import { stubUserHome } from "../support/user-home.js";
import { removeFolder } from "../support/platform/remove-folder.js";
import { installPackDirectory, thirdPartyPack, withOlderTokenRule } from "../support/installed-packs.js";
import { fixturesPath } from "../support/oracles.js";

const temporaryDirectories: string[] = [];

/** A running daemon a lookup finds: status `older`, with no health, for one of a release before the engine's proof, as a lookup on Windows finds it. */
type FoundDaemon = { status: "running"; state: DaemonState; health: DaemonHealth } | { status: "older"; state: DaemonState };

/** The content cache in the user home `home`: `AppData\Local\rerail` on Windows, out of a roaming profile; `.cache/rerail` elsewhere. */
const contentCache = (home: string): string =>
  process.platform === "win32" ? join(home, "AppData", "Local", "rerail") : join(home, ".cache", "rerail");

afterEach(async () => {
  daemonStop.beforeStopped = undefined;
  daemonStop.result = "stopped";
  daemonRun.found = undefined;
  daemonRun.replace = undefined;
  daemonStop.machines.length = 0;
  daemonStop.lookup = undefined;
  daemonStop.starts = undefined;
  vi.restoreAllMocks();
  vi.unstubAllEnvs();
  await Promise.all(temporaryDirectories.splice(0).map((path) => removeFolder(path)));
});

interface Fixture {
  context: SetupContext;
  /** The host config home `install` writes into; the user home (HOME and USERPROFILE) points here for the test. */
  hostConfigHome: string;
  packageRoot: string;
}

/** A checkout-shaped package root plus an empty Rerail home, with Claude Code the only detected host. */
async function fixture(): Promise<Fixture> {
  const base = await mkdtemp(join(tmpdir(), "rerail-setup-cli-"));
  temporaryDirectories.push(base);
  const packageRoot = join(base, "checkout", "rerail");
  await mkdir(join(packageRoot, "dist"), { recursive: true });
  await writeFile(join(packageRoot, "package.json"), JSON.stringify({ name: "@neralabs/rerail", version: "1.0.0", rerailCapabilities: { personalRuleFiles: 1 } }));
  const hostConfigHome = join(base, "home");
  await mkdir(join(hostConfigHome, ".claude"), { recursive: true });
  stubUserHome(hostConfigHome);
  vi.spyOn(process, "cwd").mockReturnValue(base);
  const home = join(base, "rerail-home");
  return {
    context: { home, packageRoot, updater: new ManagedUpdater({ home, packageRoot, packageVersion: "1.0.0" }) },
    hostConfigHome,
    packageRoot,
  };
}

/**
 * A Windows machine where every pid is a live process and `pipes` are the named pipes that exist: whether the cache's
 * holder counts is the machine's answer, never whether this one runs a Rerail daemon.
 */
function windows(pipes: readonly string[]) {
  return fakeMachine("win32", { kill: () => true, pipes: () => pipes });
}

/** The database a stopped daemon leaves, recording one repository's `checkouts`. */
function recordCheckouts(home: string, checkouts: readonly string[]): void {
  const database = openRerailDatabase(join(home, "rerail.sqlite"));
  try {
    database.$client.exec("INSERT INTO repositories (repository_key, display_name, created_at, updated_at) VALUES ('repo', 'repo', 0, 0)");
    const insert = database.$client.prepare("INSERT INTO checkouts (checkout_path, repository_key, clone_id, created_at, last_seen_at, accepted) VALUES (?, 'repo', ?, 0, 0, 1)");
    checkouts.forEach((path, index) => insert.run(path, `clone-${index}`));
  } finally {
    database.$client.close();
  }
}

describe("rerail install --root", () => {
  it("points current at the checkout and writes the launcher shim", async () => {
    const { context, packageRoot } = await fixture();
    const { updater } = context;

    expect(await runInstallCommand(["--root", packageRoot, "--agents", "claude-code"], context)).toBe(0);

    expect(await readlink(updater.currentLink)).toBe(packageRoot);
    if (POSIX_MODES) expect((await stat(updater.launcherPath)).mode & 0o111).toBe(0o111);

    // The checkout is recorded as current, but stays unmanaged: no rollback target is invented for it.
    const status = await updater.status();
    expect(status.current).toEqual({ version: "1.0.0", packageRoot });
    expect(status.previous).toBeUndefined();
  });

  it("registers hooks through current, and --remove finds them there", async () => {
    const { context, hostConfigHome, packageRoot } = await fixture();
    const settingsPath = join(hostConfigHome, ".claude", "settings.json");
    const hookPath = join(context.updater.currentLink, "dist", "hosts", "claude", "claude-hook.js");

    await runInstallCommand(["--root", packageRoot, "--agents", "claude-code"], context);

    const settings = JSON.parse(await readFile(settingsPath, "utf8")) as {
      hooks: Record<string, Array<{ hooks: Array<{ command: string; args?: string[] }> }>>;
    };
    // One stable path, not the checkout's: retiring the workspace cannot orphan the hooks. On Windows the hook is in exec
    // form, its path among its arguments.
    for (const groups of Object.values(settings.hooks)) {
      for (const group of groups) for (const hook of group.hooks) expect([hook.command, ...hook.args ?? []].join(" ")).toContain(hookPath);
    }
    expect(await readFile(join(hostConfigHome, ".claude", "commands", "rerail.md"), "utf8")).toContain(
      join(context.updater.currentLink, "dist", "cli", "cli.js"),
    );

    await runInstallCommand(["--root", packageRoot, "--agents", "claude-code", "--remove"], context);

    expect(JSON.parse(await readFile(settingsPath, "utf8"))).toEqual({});
    expect(existsSync(join(hostConfigHome, ".claude", "commands", "rerail.md"))).toBe(false);
  });

  it("writes nothing under the Rerail home for a dry run", async () => {
    const { context, packageRoot } = await fixture();
    const { updater } = context;

    expect(await runInstallCommand(["--root", packageRoot, "--dry-run"], context)).toBe(0);

    expect(existsSync(updater.currentLink)).toBe(false);
    expect(existsSync(updater.launcherPath)).toBe(false);
    expect(existsSync(context.home)).toBe(false);
  });

  it("keeps rules and history in the Rerail home on the uninstall that keeps the data, and when only one coding agent is removed", async () => {
    const { context, hostConfigHome, packageRoot } = await fixture();
    await runInstallCommand(["--root", packageRoot, "--agents", "claude-code"], context);
    const files = { "rerail.sqlite": "rules and history", "rerail.sqlite-wal": "wal" };
    for (const [name, text] of Object.entries(files)) await writeFile(join(context.home, name), text);

    await runInstallCommand(["--root", packageRoot, "--agents", "claude-code", "--remove"], context);
    for (const name of Object.keys(files)) expect(existsSync(join(context.home, name))).toBe(true);

    vi.spyOn(process.stdout, "write").mockReturnValue(true);
    expect(await runInstallCommand(["--root", packageRoot, "--remove", "--keep-data"], context)).toBe(0);
    for (const [name, text] of Object.entries(files)) expect(await readFile(join(context.home, name), "utf8")).toBe(text);
    // Nothing is moved aside: set-up run again opens the data where it is.
    expect((await readdir(hostConfigHome)).filter(name => name.startsWith(".rerail-clean-"))).toEqual([]);
  });

  it("says where the kept data is, what brings it back and what deletes it, as the daemon's stop left the home", async () => {
    const { context, packageRoot } = await fixture();
    await runInstallCommand(["--root", packageRoot, "--agents", "claude-code"], context);
    for (const name of ["rerail.sqlite", "rerail.sqlite-wal", "rerail.sqlite-shm", "consent.json"]) await writeFile(join(context.home, name), name);
    // SQLite deletes the sidecars when the daemon's last connection closes.
    daemonStop.beforeStopped = async home => {
      await rm(join(home, "rerail.sqlite-wal"));
      await rm(join(home, "rerail.sqlite-shm"));
    };
    const output = vi.spyOn(process.stdout, "write").mockReturnValue(true);

    expect(await runInstallCommand(["--root", packageRoot, "--remove", "--keep-data"], context)).toBe(0);

    const text = output.mock.calls.join("");
    expect(text.slice(text.indexOf(`Kept your data in ${context.home}`))).toBe([
      `Kept your data in ${context.home}:`,
      "  rerail.sqlite: the rules kept on this computer and every repository's history",
      "  coding-agents.json, consent.json, locks: Rerail's settings, logs and records",
      "Each repository's session ledgers stay in its .rerail/sessions folder.",
      "To get your data back, set Rerail up again: npx @neralabs/rerail setup",
      "To delete it instead: npx @neralabs/rerail install --remove --delete-data",
      "",
    ].join("\n"));
    expect(text).not.toContain("Nobody to ask");
  });

  it("asks at a terminal, before anything changes, and does what the person answers", async () => {
    const { context, hostConfigHome, packageRoot } = await fixture();
    const settingsPath = join(hostConfigHome, ".claude", "settings.json");
    vi.spyOn(process.stdout, "write").mockReturnValue(true);
    const asked: string[] = [];
    const listed: Array<readonly string[]> = [];
    const answering = (answer: "keep" | "delete" | undefined): SetupContext => ({
      ...context,
      askUninstall: async (home, deletes) => {
        asked.push(home);
        // Asked before the coding agents are disconnected, with what removing everything would delete.
        expect(await readFile(settingsPath, "utf8")).toContain("rerail");
        listed.push(deletes());
        return answer;
      },
    });

    await runInstallCommand(["--root", packageRoot, "--agents", "claude-code"], context);
    await writeFile(join(context.home, "rerail.sqlite"), "rules and history");
    expect(await runInstallCommand(["--root", packageRoot, "--remove"], answering("keep"))).toBe(0);
    expect(await readFile(join(context.home, "rerail.sqlite"), "utf8")).toBe("rules and history");
    expect(existsSync(context.updater.currentLink)).toBe(false);

    await runInstallCommand(["--root", packageRoot, "--agents", "claude-code"], context);
    expect(await runInstallCommand(["--root", packageRoot, "--remove"], answering("delete"))).toBe(0);
    expect(existsSync(context.home)).toBe(false);
    expect(asked).toEqual([context.home, context.home]);
    for (const deletes of listed) {
      expect(deletes).toContain(`${join(context.home, "rerail.sqlite")} (rules and every repository's history)`);
      expect(deletes.at(-1)).toBe(`${context.home} (the Rerail home, with Rerail's settings, logs and records)`);
    }
  });

  it("changes nothing when the person cancels the question", async () => {
    const { context, hostConfigHome, packageRoot } = await fixture();
    await runInstallCommand(["--root", packageRoot, "--agents", "claude-code"], context);
    await writeFile(join(context.home, "rerail.sqlite"), "rules and history");
    const settingsPath = join(hostConfigHome, ".claude", "settings.json");
    const settings = await readFile(settingsPath, "utf8");
    const output = vi.spyOn(process.stdout, "write").mockReturnValue(true);

    expect(await runInstallCommand(["--root", packageRoot, "--remove"], { ...context, askUninstall: async () => undefined })).toBe(1);

    expect(output.mock.calls.join("")).toBe("Nothing changed: Rerail is still installed.\n");
    expect(await readFile(settingsPath, "utf8")).toBe(settings);
    expect(existsSync(context.updater.currentLink)).toBe(true);
    expect(await readFile(join(context.home, "rerail.sqlite"), "utf8")).toBe("rules and history");
  });

  it.each([
    [["--remove", "--keep-data"], true],
    [["--remove", "--delete-data"], false],
    [["--remove", "--dry-run"], true],
  ] as const)("asks nothing when %j gives the answer or changes nothing", async (args, kept) => {
    const { context, packageRoot } = await fixture();
    await runInstallCommand(["--root", packageRoot, "--agents", "claude-code"], context);
    await writeFile(join(context.home, "rerail.sqlite"), "rules and history");
    const askUninstall = vi.fn(async () => "delete" as const);
    const output = vi.spyOn(process.stdout, "write").mockReturnValue(true);

    expect(await runInstallCommand(["--root", packageRoot, ...args], { ...context, askUninstall })).toBe(0);

    expect(askUninstall).not.toHaveBeenCalled();
    expect(existsSync(join(context.home, "rerail.sqlite"))).toBe(kept);
    const dryRun = "A dry run asks nothing, so this one shows the uninstall that keeps your data; add --delete-data to see what removing everything deletes.\n";
    expect(output.mock.calls.join("").includes(dryRun)).toBe((args as readonly string[]).includes("--dry-run"));
  });

  it("keeps the data, and says so first, where nobody can be asked and no flag answers", async () => {
    const { context, packageRoot } = await fixture();
    await runInstallCommand(["--root", packageRoot, "--agents", "claude-code"], context);
    await writeFile(join(context.home, "rerail.sqlite"), "rules and history");
    const output = vi.spyOn(process.stdout, "write").mockReturnValue(true);

    expect(await runInstallCommand(["--root", packageRoot, "--remove"], { ...context, askUninstall: null })).toBe(0);

    expect(await readFile(join(context.home, "rerail.sqlite"), "utf8")).toBe("rules and history");
    expect(output.mock.calls[0]?.[0]).toBe("Nobody to ask at a terminal, and neither --keep-data nor --delete-data given: the uninstall keeps your data. Run it with --delete-data to remove everything.\n");
    expect(output.mock.calls.join("")).toContain(`Kept your data in ${context.home}:\n`);
  });

  it("refuses --keep-data with --delete-data, and either without --remove, before changing anything", async () => {
    const { context, hostConfigHome, packageRoot } = await fixture();
    await runInstallCommand(["--root", packageRoot, "--agents", "claude-code"], context);
    const settingsPath = join(hostConfigHome, ".claude", "settings.json");
    const settings = await readFile(settingsPath, "utf8");

    await expect(runInstallCommand(["--root", packageRoot, "--remove", "--keep-data", "--delete-data"], context)).rejects.toThrow("install --keep-data and --delete-data answer one question: give one of them");
    await expect(runInstallCommand(["--root", packageRoot, "--keep-data"], context)).rejects.toThrow("install --keep-data goes with --remove");

    expect(await readFile(settingsPath, "utf8")).toBe(settings);
  });

  // The kept data's own line says to delete it with npx once the `rerail` command is gone: that uninstall runs from a
  // package outside the Rerail home, finds no installation, and deletes what the first one kept.
  it("deletes the kept data with the command its line names, run from another package once Rerail is uninstalled", async () => {
    const { context, hostConfigHome, packageRoot } = await fixture();
    await runInstallCommand(["--root", packageRoot, "--agents", "claude-code"], context);
    await writeFile(join(context.home, "rerail.sqlite"), "rules and history");
    await writeFile(join(context.home, "consent.json"), "{}");
    vi.spyOn(process.stdout, "write").mockReturnValue(true);
    expect(await runInstallCommand(["--root", packageRoot, "--remove", "--keep-data"], context)).toBe(0);
    expect(existsSync(join(context.home, "rerail.sqlite"))).toBe(true);

    const npxPackage = join(dirname(hostConfigHome), "npx", "node_modules", "@neralabs", "rerail");
    await mkdir(npxPackage, { recursive: true });
    const npx: SetupContext = { home: context.home, packageRoot: npxPackage, updater: new ManagedUpdater({ home: context.home, packageRoot: npxPackage, packageVersion: "1.0.0" }) };
    expect(await runInstallCommand(["--remove", "--delete-data"], npx)).toBe(0);

    expect(existsSync(context.home)).toBe(false);
  });

  // A record naming a live process that is not the home's daemon was removed, and nothing ran: no daemon was running.
  // daemon.json named another daemon, or none, when the stop would signal the one it named: nothing was stopped, and the
  // daemon it names now may run, which the stop's own answer says.
  it.each([
    ["stopped", "Stopped the Rerail daemon.\n"],
    ["not-running", "The Rerail daemon was not running.\n"],
    ["not-daemon", "The Rerail daemon was not running.\n"],
    ["record-changed", undefined],
  ] as const)("says what its stop came to before it keeps or deletes the data (%s)", async (result, line) => {
    const { context, packageRoot } = await fixture();
    const { STOP_ANSWERS } = await vi.importActual<typeof import("../../src/runtime/daemon-control.js")>("../../src/runtime/daemon-control.js");
    daemonStop.beforeStopped = async () => undefined;
    daemonStop.result = result;
    const lines = ["Stopped the Rerail daemon.\n", "The Rerail daemon was not running.\n", STOP_ANSWERS["record-changed"]];
    const output = vi.spyOn(process.stdout, "write").mockReturnValue(true);
    for (const remove of [["--remove", "--keep-data"], ["--remove", "--delete-data"]]) {
      await runInstallCommand(["--root", packageRoot, "--agents", "claude-code"], context);
      output.mockClear();
      expect(await runInstallCommand(["--root", packageRoot, ...remove], context)).toBe(0);
      const text = output.mock.calls.join("");
      for (const each of lines) expect(text.includes(each), `${remove.join(" ")}: ${each}`).toBe(each === (line ?? STOP_ANSWERS["record-changed"]));
    }
  });

  // The uninstall deletes the folder the engine loads from once the daemon is stopped, and Windows keeps a loaded DLL
  // from being deleted, so its stop reads what it needs as a process that loads no engine.
  it("stops the daemon as a process that loads no engine before it removes the installation", async () => {
    const { context, packageRoot } = await fixture();
    const { MACHINE_WITHOUT_ENGINE } = await vi.importActual<typeof import("../../src/runtime/daemon-control.js")>("../../src/runtime/daemon-control.js");
    daemonStop.beforeStopped = async () => undefined;
    vi.spyOn(process.stdout, "write").mockReturnValue(true);
    for (const remove of [["--remove", "--keep-data"], ["--remove", "--delete-data"]]) {
      await runInstallCommand(["--root", packageRoot, "--agents", "claude-code"], context);
      daemonStop.machines.length = 0;
      expect(await runInstallCommand(["--root", packageRoot, ...remove], context)).toBe(0);
      expect(daemonStop.machines, remove.join(" ")).toHaveLength(1);
      expect(daemonStop.machines[0], remove.join(" ")).toBeDefined();
      expect(daemonStop.machines[0], remove.join(" ")).toBe(MACHINE_WITHOUT_ENGINE);
    }
  });

  it.skipIf(process.platform === "win32")("deletes the database, every backup, the cache and recorded checkouts' session ledgers with --delete-data, following no link", async () => {
    const { context, hostConfigHome, packageRoot } = await fixture();
    await runInstallCommand(["--root", packageRoot, "--agents", "claude-code"], context);
    const base = dirname(hostConfigHome);
    // `plain` holds only ledgers; `linked`'s ledgers are a link out of the checkout; `linkedFolder`'s `.rerail` is one.
    const plain = join(base, "plain");
    const linked = join(base, "linked");
    const linkedFolder = join(base, "linked-folder");
    const unrecorded = join(base, "unrecorded");
    const elsewhere = join(base, "elsewhere");
    await mkdir(join(plain, ".rerail", "sessions", "omp"), { recursive: true });
    await writeFile(join(plain, ".rerail", "sessions", "omp", "s1.jsonl"), "a prompt");
    await mkdir(join(elsewhere, "sessions"), { recursive: true });
    await writeFile(join(elsewhere, "sessions", "keep.jsonl"), "not Rerail's to delete");
    await mkdir(join(linked, ".rerail"), { recursive: true });
    await writeFile(join(linked, ".rerail", "content-v1.sqlite"), "a dev build's store");
    await symlink(join(elsewhere, "sessions"), join(linked, ".rerail", "sessions"));
    await mkdir(linkedFolder, { recursive: true });
    await symlink(elsewhere, join(linkedFolder, ".rerail"));
    await mkdir(join(unrecorded, ".rerail", "sessions"), { recursive: true });
    recordCheckouts(context.home, [plain, linked, linkedFolder, join(base, "gone")]);
    await writeFile(join(context.home, "harness.sqlite"), "recovery records");
    const backup = join(hostConfigHome, ".rerail-clean-20260101");
    await mkdir(join(backup, "rerail-home"), { recursive: true });
    await writeFile(join(backup, "rerail-home", "rerail.sqlite"), "older history");
    const cache = join(hostConfigHome, ".cache", "rerail");
    await mkdir(cache, { recursive: true });
    await writeFile(join(cache, "content-v1.sqlite"), "cached");
    const store = join(base, "store", "content.sqlite");
    await mkdir(dirname(store));
    await writeFile(store, "cached");
    await writeFile(`${store}-wal`, "cached");
    await writeFile(`${store}.collection.lock`, "");
    // The engine's segments, in folders beside the store.
    const segments = [".frames", ".memo", ".objects", ".atoms", ".facts", ".scopes", ".files.cookies"].map(suffix => `${store}${suffix}`);
    for (const folder of segments) {
      await mkdir(folder);
      await writeFile(join(folder, "1.seg"), "cached");
    }
    // The file observer's own store.
    await writeFile(`${store}.files`, "observed");
    await writeFile(join(dirname(store), "beside.txt"), "not Rerail's to delete");
    vi.stubEnv("RERAIL_CONTENT_STORE_PATH", store);
    const output = vi.spyOn(process.stdout, "write").mockReturnValue(true);
    const deleted = [join(plain, ".rerail"), join(linked, ".rerail", "sessions"), backup, cache, store, `${store}-wal`, `${store}.collection.lock`, `${store}.files`, ...segments];

    expect(await runInstallCommand(["--root", packageRoot, "--remove", "--delete-data", "--dry-run"], context)).toBe(0);
    expect(output.mock.calls.join("")).toContain(`Would delete ${join(plain, ".rerail", "sessions")}`);
    // lstat: a dangling link counts as there.
    for (const path of deleted) expect(await lstat(path).then(() => true, () => false), path).toBe(true);
    expect((await readdir(context.home)).filter(name => name.includes(".sqlite")).sort()).toEqual(["harness.sqlite", "rerail.sqlite"]);
    output.mockClear();

    expect(await runInstallCommand(["--root", packageRoot, "--remove", "--delete-data"], context)).toBe(0);

    for (const path of deleted) expect(await lstat(path).then(() => true, () => false), path).toBe(false);
    expect(existsSync(context.home)).toBe(false);
    expect((await readdir(hostConfigHome)).filter(name => name.startsWith(".rerail-clean-"))).toEqual([]);
    expect(await readFile(join(elsewhere, "sessions", "keep.jsonl"), "utf8")).toBe("not Rerail's to delete");
    expect(await readFile(join(dirname(store), "beside.txt"), "utf8")).toBe("not Rerail's to delete");
    expect(await readlink(join(linkedFolder, ".rerail"))).toBe(elsewhere);
    // A `.rerail` that holds more than the ledgers stays, and an unrecorded checkout is not Rerail's to know.
    expect(existsSync(join(linked, ".rerail", "content-v1.sqlite"))).toBe(true);
    expect(existsSync(join(unrecorded, ".rerail", "sessions"))).toBe(true);
    expect(output.mock.calls.join("")).toContain(`Deleted ${backup} (`);
  });

  it("deletes every file Rerail wrote in its home with --delete-data, then the home, and the dry run only lists them", async () => {
    const { context, packageRoot } = await fixture();
    await runInstallCommand(["--root", packageRoot, "--agents", "claude-code"], context);
    vi.stubEnv("RERAIL_DEVICE_SECRET_STORE", "file");
    // What `rerail activate`, the daemon (its update check's record too), the device secret store and a write cut short
    // leave in the home.
    await mkdir(join(context.home, PROFILES_DIR, "acme"), { recursive: true });
    await mkdir(join(context.home, DEVICE_SECRETS_DIR), { recursive: true });
    await writeFile(join(context.home, DEVICE_SECRETS_DIR, "acme"), "secret");
    // The daemon's folder for the events hooks leave while it does not read, with its mark of the newest one it took.
    await mkdir(join(context.home, UNTAKEN_EVENTS_DIR));
    await writeFile(join(context.home, UNTAKEN_EVENTS_DIR, "taken"), "");
    await mkdir(join(context.home, PACK_REFRESH_FOLDER));
    await writeFile(join(context.home, PACK_REFRESH_FOLDER, "0.3.4.json"), "{}\n");
    const written = [CONSENT_FILE, ACTIVE_PROFILE_FILE, DAEMON_ACCESS_TOKEN_FILE, DAEMON_PORT_FILE, DAEMON_LOG_FILE, `${DAEMON_LOG_FILE}.1`, "daemon.json.4242.tmp", RULES_DUMP_FILE, UPDATE_CHECK_FILE];
    for (const name of written) await writeFile(join(context.home, name), "");
    await writeFile(join(context.home, RERAIL_DATABASE_FILE), "rules and history");
    const before = (await readdir(context.home)).sort();
    const output = vi.spyOn(process.stdout, "write").mockReturnValue(true);

    expect(await runInstallCommand(["--root", packageRoot, "--remove", "--delete-data", "--dry-run"], context)).toBe(0);
    const planned = output.mock.calls.join("");
    for (const name of [...written, PROFILES_DIR, DEVICE_SECRETS_DIR, UNTAKEN_EVENTS_DIR, LOCKS_DIR, SEEN_AGENTS_FILE, PACK_REFRESH_FOLDER]) {
      expect(planned).toContain(`Would delete ${join(context.home, name)} (Rerail's settings, logs and records).`);
    }
    expect(planned).toContain(`Would delete ${context.home} (the Rerail home).`);
    // Nothing is listed twice: the installation and the database each have their own line.
    expect(planned.split(`Would delete ${join(context.home, RERAIL_DATABASE_FILE)} `)).toHaveLength(2);
    expect(planned).not.toContain(`Would delete ${context.updater.currentLink}`);
    expect((await readdir(context.home)).sort()).toEqual(before);
    output.mockClear();

    expect(await runInstallCommand(["--root", packageRoot, "--remove", "--delete-data"], context)).toBe(0);

    expect(existsSync(context.home)).toBe(false);
    const text = output.mock.calls.join("");
    expect(text).toContain(`Deleted ${join(context.home, CONSENT_FILE)} (Rerail's settings, logs and records).`);
    expect(text).toContain(`Deleted ${context.home} (the Rerail home).`);
    expect(text).not.toContain("delete it if you will not install Rerail again");
  });

  it("deletes the coding agents' recovery records in ~/.rerail with --delete-data when the Rerail home is elsewhere, then ~/.rerail", async () => {
    const { context, hostConfigHome, packageRoot } = await fixture();
    await runInstallCommand(["--root", packageRoot, "--agents", "claude-code"], context);
    const shared = join(hostConfigHome, ".rerail");
    const records = join(shared, CLAUDE_STATUS_DATABASE_FILE);
    // Set-up keeps them in `~/.rerail` whatever the Rerail home, so set-up with another home still finds them.
    expect(existsSync(records)).toBe(true);
    const output = vi.spyOn(process.stdout, "write").mockReturnValue(true);

    expect(await runInstallCommand(["--root", packageRoot, "--remove", "--delete-data", "--dry-run"], context)).toBe(0);
    expect(output.mock.calls.join("")).toContain(`Would delete ${records} (the coding agents' recovery records).`);
    expect(existsSync(records)).toBe(true);
    output.mockClear();

    expect(await runInstallCommand(["--root", packageRoot, "--remove", "--delete-data"], context)).toBe(0);

    expect(output.mock.calls.join("")).toContain(`Deleted ${records} (the coding agents' recovery records).`);
    expect(existsSync(shared)).toBe(false);
    expect(existsSync(context.home)).toBe(false);
  });

  it("keeps another Rerail home's recovery records in ~/.rerail with --delete-data, and says so", async () => {
    const { context, hostConfigHome, packageRoot } = await fixture();
    await runInstallCommand(["--root", packageRoot, "--agents", "claude-code"], context);
    // `~/.rerail` is another Rerail home: its own uninstall reads the records, and its history is not this one's.
    const shared = join(hostConfigHome, ".rerail");
    const records = join(shared, CLAUDE_STATUS_DATABASE_FILE);
    await writeFile(join(shared, RERAIL_DATABASE_FILE), "another home's history");
    const output = vi.spyOn(process.stdout, "write").mockReturnValue(true);
    const kept = `Kept ${records} (the coding agents' recovery records): ${shared} is another Rerail home, whose uninstall reads them.`;

    expect(await runInstallCommand(["--root", packageRoot, "--remove", "--delete-data", "--dry-run"], context)).toBe(0);
    expect(output.mock.calls.join("")).toContain(kept);
    output.mockClear();

    expect(await runInstallCommand(["--root", packageRoot, "--remove", "--delete-data"], context)).toBe(0);

    expect(output.mock.calls.join("")).toContain(kept);
    expect((await readdir(shared)).sort()).toEqual([CLAUDE_STATUS_DATABASE_FILE, RERAIL_DATABASE_FILE]);
    expect(await readFile(join(shared, RERAIL_DATABASE_FILE), "utf8")).toBe("another home's history");
  });

  it("deletes only the recovery records' own files in ~/.rerail with --delete-data when the Rerail home is elsewhere", async () => {
    const { context, hostConfigHome, packageRoot } = await fixture();
    await runInstallCommand(["--root", packageRoot, "--agents", "claude-code"], context);
    const shared = join(hostConfigHome, ".rerail");
    await writeFile(join(shared, `${CLAUDE_STATUS_DATABASE_FILE}.bak`), "the person's copy");
    vi.spyOn(process.stdout, "write").mockReturnValue(true);

    expect(await runInstallCommand(["--root", packageRoot, "--remove", "--delete-data"], context)).toBe(0);

    expect(await readdir(shared)).toEqual([`${CLAUDE_STATUS_DATABASE_FILE}.bak`]);
  });

  it.skipIf(process.platform === "win32")("names the recovery records once with --delete-data when RERAIL_HOME is a link to ~/.rerail", async () => {
    const { hostConfigHome, packageRoot } = await fixture();
    const shared = join(hostConfigHome, ".rerail");
    await mkdir(shared);
    const home = join(dirname(hostConfigHome), "home-link");
    await symlink(shared, home);
    const context: SetupContext = { home, packageRoot, updater: new ManagedUpdater({ home, packageRoot, packageVersion: "1.0.0" }) };
    await runInstallCommand(["--root", packageRoot, "--agents", "claude-code"], context);
    const output = vi.spyOn(process.stdout, "write").mockReturnValue(true);

    expect(await runInstallCommand(["--root", packageRoot, "--remove", "--delete-data", "--dry-run"], context)).toBe(0);

    // Each file once, by the home's own path: none again by the path the link leads to.
    const planned = output.mock.calls.join("");
    expect(planned.split(`Would delete ${join(home, CLAUDE_STATUS_DATABASE_FILE)} `)).toHaveLength(2);
    expect(planned).not.toContain(`Would delete ${join(shared, CLAUDE_STATUS_DATABASE_FILE)}`);
  });

  it.skipIf(process.platform === "win32")("follows no ~/.rerail link with --delete-data when the Rerail home is elsewhere", async () => {
    const { context, hostConfigHome, packageRoot } = await fixture();
    const target = join(dirname(hostConfigHome), "linked-rerail");
    await mkdir(target);
    await symlink(target, join(hostConfigHome, ".rerail"));
    await runInstallCommand(["--root", packageRoot, "--agents", "claude-code"], context);
    expect(existsSync(join(target, CLAUDE_STATUS_DATABASE_FILE))).toBe(true);
    vi.spyOn(process.stdout, "write").mockReturnValue(true);

    expect(await runInstallCommand(["--root", packageRoot, "--remove", "--delete-data"], context)).toBe(0);

    expect(await readlink(join(hostConfigHome, ".rerail"))).toBe(target);
    expect(existsSync(join(target, CLAUDE_STATUS_DATABASE_FILE))).toBe(true);
  });

  it("names the recovery records once with --delete-data when the Rerail home is ~/.rerail", async () => {
    const { hostConfigHome, packageRoot } = await fixture();
    const home = join(hostConfigHome, ".rerail");
    const context: SetupContext = { home, packageRoot, updater: new ManagedUpdater({ home, packageRoot, packageVersion: "1.0.0" }) };
    await runInstallCommand(["--root", packageRoot, "--agents", "claude-code"], context);
    const records = join(home, CLAUDE_STATUS_DATABASE_FILE);
    expect(existsSync(records)).toBe(true);
    const output = vi.spyOn(process.stdout, "write").mockReturnValue(true);

    expect(await runInstallCommand(["--root", packageRoot, "--remove", "--delete-data", "--dry-run"], context)).toBe(0);
    expect(output.mock.calls.join("").split(`Would delete ${records} `)).toHaveLength(2);
    output.mockClear();

    expect(await runInstallCommand(["--root", packageRoot, "--remove", "--delete-data"], context)).toBe(0);

    expect(output.mock.calls.join("").split(`Deleted ${records} `)).toHaveLength(2);
    expect(existsSync(home)).toBe(false);
  });

  it("deletes the pack verdicts a catalog read keeps, the .rerail rule sets turned off for their budget and the remote sink's files with --delete-data, then the home", async () => {
    const { context, packageRoot } = await fixture();
    await runInstallCommand(["--root", packageRoot, "--agents", "claude-code"], context);
    // By the names on disk: what every command that reads the rule packs writes, and what `rerail remote add` and the
    // daemon's sender write, a token included.
    const written = ["pack-compile-checks.json", "rr-budget-stops.json", "remote.json", "machine-id", "remote-outbox.sqlite", "remote-outbox.sqlite-wal"];
    for (const name of written) await writeFile(join(context.home, name), "");
    await mkdir(join(context.home, "remote-tokens"));
    await writeFile(join(context.home, "remote-tokens", "acme"), "token");
    const output = vi.spyOn(process.stdout, "write").mockReturnValue(true);

    expect(await runInstallCommand(["--root", packageRoot, "--remove", "--delete-data", "--dry-run"], context)).toBe(0);
    const planned = output.mock.calls.join("");
    for (const name of [...written, "remote-tokens"]) {
      expect(planned).toContain(`Would delete ${join(context.home, name)} (Rerail's settings, logs and records).`);
    }
    expect(planned).toContain(`Would delete ${context.home} (the Rerail home).`);
    output.mockClear();

    expect(await runInstallCommand(["--root", packageRoot, "--remove", "--delete-data"], context)).toBe(0);

    expect(existsSync(context.home)).toBe(false);
    expect(output.mock.calls.join("")).toContain(`Deleted ${context.home} (the Rerail home).`);
  });

  it("keeps the files that are not Rerail's in a shared Rerail home with --delete-data, and the folders holding them", async () => {
    const { context, packageRoot } = await fixture();
    await runInstallCommand(["--root", packageRoot, "--agents", "claude-code"], context);
    // As with RERAIL_HOME=$HOME: the person's own files sit beside Rerail's.
    const bin = dirname(context.updater.launcherPath);
    await writeFile(join(bin, "deploy"), "#!/bin/sh\n");
    await writeFile(join(context.home, ".bashrc"), "mine");
    await writeFile(join(context.home, CONSENT_FILE), "{}");
    const output = vi.spyOn(process.stdout, "write").mockReturnValue(true);

    expect(await runInstallCommand(["--root", packageRoot, "--remove", "--delete-data", "--dry-run"], context)).toBe(0);
    expect(output.mock.calls.join("")).toContain(`Would keep ${context.home}, which also holds files that are not Rerail's.`);
    expect(output.mock.calls.join("")).not.toContain(`Would delete ${bin} `);
    // The terminal's confirmation of removing everything says the same: Rerail's files go, the home stays.
    let listed: readonly string[] = [];
    const cancelling: SetupContext = { ...context, askUninstall: async (_home, deletes) => { listed = deletes(); return undefined; } };
    expect(await runInstallCommand(["--root", packageRoot, "--remove"], cancelling)).toBe(1);
    expect(listed.at(-1)).toBe(`Rerail's settings, logs and records in ${context.home}, which also holds files that are not Rerail's: those stay`);
    expect(listed.some(each => each.startsWith(`${context.home} (`))).toBe(false);
    output.mockClear();

    expect(await runInstallCommand(["--root", packageRoot, "--remove", "--delete-data"], context)).toBe(0);

    expect(await readFile(join(context.home, ".bashrc"), "utf8")).toBe("mine");
    expect(existsSync(join(bin, "deploy"))).toBe(true);
    for (const name of [CONSENT_FILE, SEEN_AGENTS_FILE, LOCKS_DIR]) expect(existsSync(join(context.home, name)), name).toBe(false);
    const text = output.mock.calls.join("");
    expect(text).toContain(`Kept ${context.home}, which also holds files that are not Rerail's.`);
    expect(text).not.toContain("delete those if you will not install Rerail again");
  });

  it.skipIf(process.platform === "win32")("names what --delete-data cannot reach, each with the command that deletes it", async () => {
    const { context, hostConfigHome, packageRoot } = await fixture();
    // A settings file the person had before: connecting backs it up, and so does the removal.
    const settings = join(hostConfigHome, ".claude", "settings.json");
    await writeFile(settings, JSON.stringify({ theme: "dark" }));
    await runInstallCommand(["--root", packageRoot, "--agents", "claude-code"], context);
    const ledgers = join(dirname(hostConfigHome), "ledgers");
    await mkdir(ledgers);
    vi.stubEnv("RERAIL_STORAGE_ROOT", ledgers);
    // Another Rerail home's daemon (alive: this test's parent process) holds the cache.
    const cache = contentCache(hostConfigHome);
    await mkdir(cache, { recursive: true });
    await writeFile(join(cache, "main-instance.json"), JSON.stringify({ pid: process.ppid }));
    const removal = { ...context, machine: windows(["rerail-0123456789abcdef01234567"]) };
    const output = vi.spyOn(process.stdout, "write").mockReturnValue(true);

    expect(await runInstallCommand(["--root", packageRoot, "--remove", "--delete-data", "--dry-run"], removal)).toBe(0);
    expect(output.mock.calls.join("")).toContain(`Would keep ${ledgers} (the session ledgers RERAIL_STORAGE_ROOT names)`);
    expect(output.mock.calls.join("")).toContain("Would keep the <file>.<timestamp>.bak copy");
    output.mockClear();

    expect(await runInstallCommand(["--root", packageRoot, "--remove", "--delete-data"], removal)).toBe(0);

    const text = output.mock.calls.join("");
    const copies = (await readdir(dirname(settings))).filter(name => name.startsWith("settings.json.") && name.endsWith(".bak"));
    expect(copies).toHaveLength(2);
    for (const name of copies) {
      const copy = join(dirname(settings), name);
      expect(text).toContain(`Kept ${copy} (a copy of ${settings} from before Rerail changed it). Delete it with: ${cleanupCommand(copy, false)}`);
    }
    expect(text).toContain(`Kept ${ledgers} (the session ledgers RERAIL_STORAGE_ROOT names): it may hold files that are not Rerail's. If it holds only Rerail's, delete it with: ${cleanupCommand(ledgers, false)}`);
    expect(text).toContain(`Session ledgers in a checkout Rerail never recorded are not found. Delete each checkout's with: ${cleanupCommand(join("<checkout>", ".rerail", "sessions"), false)}`);
    expect(text).toContain(`Kept ${cache} (the cache): another Rerail daemon, pid ${process.ppid}, still uses it. Delete it once no Rerail uses it: ${cleanupCommand(cache, false)}`);
    expect(existsSync(ledgers)).toBe(true);
  });

  it("keeps the data with --keep-data, the checkouts' session ledgers and the backups an earlier release's uninstall made, naming those", async () => {
    const { context, hostConfigHome, packageRoot } = await fixture();
    await runInstallCommand(["--root", packageRoot, "--agents", "claude-code"], context);
    const checkout = join(dirname(hostConfigHome), "repo");
    await mkdir(join(checkout, ".rerail", "sessions"), { recursive: true });
    recordCheckouts(context.home, [checkout]);
    const earlier = join(hostConfigHome, ".rerail-clean-20260101");
    await mkdir(join(earlier, "rerail-home"), { recursive: true });
    const output = vi.spyOn(process.stdout, "write").mockReturnValue(true);

    expect(await runInstallCommand(["--root", packageRoot, "--remove", "--keep-data"], context)).toBe(0);

    expect(existsSync(join(checkout, ".rerail", "sessions"))).toBe(true);
    expect(existsSync(earlier)).toBe(true);
    expect((await readdir(hostConfigHome)).filter(name => name.startsWith(".rerail-clean-"))).toEqual([basename(earlier)]);
    expect(existsSync(join(context.home, "rerail.sqlite"))).toBe(true);
    expect(output.mock.calls.join("")).toContain(`Also kept ${earlier}: rules and history an uninstall before this release moved there.\n`);
  });

  it.each(["--delete-data", "--keep-data"])("refuses %s short of the whole uninstall, before changing anything", async (flag) => {
    const { context, hostConfigHome, packageRoot } = await fixture();
    await runInstallCommand(["--root", packageRoot, "--agents", "claude-code"], context);
    await writeFile(join(context.home, "rerail.sqlite"), "rules and history");
    const settingsPath = join(hostConfigHome, ".claude", "settings.json");
    const settings = await readFile(settingsPath, "utf8");

    await expect(runInstallCommand(["--root", packageRoot, flag], context)).rejects.toThrow(`install ${flag} goes with --remove`);
    await expect(runInstallCommand(["--root", packageRoot, "--remove", "--agents", "claude-code", flag], context)).rejects.toThrow(`install ${flag} `);

    expect(await readFile(settingsPath, "utf8")).toBe(settings);
    expect(await readFile(join(context.home, "rerail.sqlite"), "utf8")).toBe("rules and history");
  });

  it("deletes the installation on uninstall, never the checkout current points at, and names what it removed and kept", async () => {
    const { context, hostConfigHome, packageRoot } = await fixture();
    await runInstallCommand(["--root", packageRoot, "--agents", "claude-code"], context);
    const { updater } = context;
    const cache = contentCache(hostConfigHome);
    const installed = [join(updater.versionsRoot, "1.0.0", "node_modules", "@neralabs", "rerail"), join(context.home, "packs", "node_modules"), join(context.home, "rerail-scan-packs", "a".repeat(64), "packs", "node_modules"), cache];
    for (const path of installed) await mkdir(path, { recursive: true });
    await writeFile(join(context.home, "consent.json"), "{}");
    // What `rerail activate`, the device secret store, `rules export` and a daemon write cut short leave in the home.
    await mkdir(join(context.home, "profiles", "acme"), { recursive: true });
    for (const name of ["active-profile", "device-secrets", "rules.json", "daemon.json.4242.tmp"]) await writeFile(join(context.home, name), "");
    const output = vi.spyOn(process.stdout, "write").mockReturnValue(true);

    expect(await runInstallCommand(["--root", packageRoot, "--remove", "--dry-run"], context)).toBe(0);
    expect(output.mock.calls.join("")).toContain(`Would remove ${updater.versionsRoot} (the installed versions).`);
    expect(output.mock.calls.join("")).toContain(`Would remove ${updater.statePath} (the record of the installed versions).`);
    expect(existsSync(updater.versionsRoot)).toBe(true);

    expect(await runInstallCommand(["--root", packageRoot, "--remove"], context)).toBe(0);

    for (const path of [updater.currentLink, updater.launcherPath, updater.versionsRoot, updater.statePath, join(context.home, "packs"), join(context.home, "rerail-scan-packs"), cache]) {
      expect(existsSync(path), path).toBe(false);
    }
    expect(existsSync(join(packageRoot, "package.json"))).toBe(true);
    const text = output.mock.calls.join("");
    expect(text).toContain(`Removed ${dirname(updater.launcherPath)} (the rerail command).`);
    expect(text).toContain(`Removed ${cache} (the cache).`);
    // A home only Rerail uses, activated or not, may go as a whole.
    expect(text).toContain(`Kept your data in ${context.home}:\n  active-profile, coding-agents.json, consent.json, daemon.json.4242.tmp, device-secrets, locks, profiles, rules.json: Rerail's settings, logs and records\n`);
  });

  it("deletes only Rerail's own files from a Rerail home shared with other files, and says what it kept", async () => {
    const { context, hostConfigHome, packageRoot } = await fixture();
    await runInstallCommand(["--root", packageRoot, "--agents", "claude-code"], context);
    const { updater } = context;
    const bin = dirname(updater.launcherPath);
    // As with RERAIL_HOME=$HOME: the person's own ~/bin script, ~/versions notes, ~/packs file and home files sit
    // beside Rerail's, which include what a launcher write and a pack change cut short leave behind.
    await writeFile(join(bin, "deploy"), "#!/bin/sh\n");
    const launcherWrite = join(bin, `${basename(updater.launcherPath)}.4242.0b8f6a3e-6d1c-4c55-9a2e-2f1f0c6b7d10.tmp`);
    await writeFile(launcherWrite, "");
    await mkdir(join(updater.versionsRoot, "1.0.0", "node_modules", "@neralabs", "rerail"), { recursive: true });
    await mkdir(join(updater.versionsRoot, "notes"), { recursive: true });
    await mkdir(join(context.home, "packs", "node_modules"), { recursive: true });
    await mkdir(join(context.home, "packs", ".lock"), { recursive: true });
    await writeFile(join(context.home, "packs", "list.txt"), "mine");
    await mkdir(join(context.home, "rerail-scan-packs", "a".repeat(64), "packs"), { recursive: true });
    await writeFile(join(context.home, "rerail-scan-packs", "notes.txt"), "mine");
    await mkdir(join(context.home, "kernels", "node_modules"), { recursive: true });
    await writeFile(join(context.home, "kernels", "notes.txt"), "mine");
    await writeFile(join(context.home, ".bashrc"), "");
    // Another Rerail home's daemon (alive: this test's parent process) holds the cache.
    const cache = contentCache(hostConfigHome);
    await mkdir(cache, { recursive: true });
    await writeFile(join(cache, "main-instance.json"), JSON.stringify({ pid: process.ppid }));
    // On Windows that daemon's engine pipe exists too.
    const removal = { ...context, machine: windows(["rerail-0123456789abcdef01234567"]) };
    const output = vi.spyOn(process.stdout, "write").mockReturnValue(true);

    expect(await runInstallCommand(["--root", packageRoot, "--remove", "--dry-run"], removal)).toBe(0);
    expect(output.mock.calls.join("")).toContain(`Would keep ${cache} (the cache): another Rerail daemon, pid ${process.ppid}, still uses it.`);
    expect(output.mock.calls.join("")).not.toContain(`Would remove ${cache}`);
    output.mockClear();

    expect(await runInstallCommand(["--root", packageRoot, "--remove"], removal)).toBe(0);

    for (const path of [join(bin, "deploy"), join(updater.versionsRoot, "notes"), join(context.home, "packs", "list.txt"), join(context.home, "rerail-scan-packs", "notes.txt"), join(context.home, "kernels", "notes.txt"), cache]) {
      expect(existsSync(path), path).toBe(true);
    }
    for (const path of [updater.launcherPath, launcherWrite, join(updater.versionsRoot, "1.0.0"), join(context.home, "packs", "node_modules"), join(context.home, "packs", ".lock"), join(context.home, "rerail-scan-packs", "a".repeat(64)), join(context.home, "kernels", "node_modules")]) {
      expect(existsSync(path), path).toBe(false);
    }
    const text = output.mock.calls.join("");
    expect(text).toContain(`Removed ${updater.launcherPath} (the rerail command).`);
    expect(text).toContain(`Kept ${bin} (the rerail command): it holds files that are not Rerail's: deploy.`);
    expect(text).toContain(`Kept ${updater.versionsRoot} (the installed versions): it holds files that are not Rerail's: notes.`);
    expect(text).toContain(`Kept ${join(context.home, "kernels")} (the installed GPU kernels): it holds files that are not Rerail's: notes.txt.`);
    // Never "delete it" for a home that holds the person's own files.
    // Rerail's files alone, never the folder that holds the person's own.
    expect(text).toContain(`Kept your data in ${context.home}, which also holds files that are not Rerail's:\n  coding-agents.json, locks: Rerail's settings, logs and records\n`);
  });

  it("removes the cache a daemon Windows ended still names, once no Rerail engine pipe is left on the machine", async () => {
    const { context, hostConfigHome, packageRoot } = await fixture();
    await runInstallCommand(["--root", packageRoot, "--agents", "claude-code"], context);
    // Windows ended the daemon without its cleanup (logoff, reboot) and gave its pid to a process that is alive.
    const cache = join(hostConfigHome, ".cache", "rerail");
    await mkdir(cache, { recursive: true });
    await writeFile(join(cache, "main-instance.json"), JSON.stringify({ pid: process.ppid }));
    const output = vi.spyOn(process.stdout, "write").mockReturnValue(true);

    expect(await runInstallCommand(["--root", packageRoot, "--remove", "--dry-run"], { ...context, machine: windows(["other-pipe"]) })).toBe(0);
    // On Windows this folder is where an earlier release kept the cache, which the uninstall removes all the same.
    expect(output.mock.calls.join("")).toContain(`Would remove ${cache} (the cache`);
    expect(output.mock.calls.join("")).not.toContain(`Would keep ${cache}`);
  });

  it("counts the access token a loopback daemon keeps as Rerail's, so a home only Rerail uses may still go as a whole", async () => {
    const { context, packageRoot } = await fixture();
    await runInstallCommand(["--root", packageRoot, "--agents", "claude-code"], context);
    for (const name of ["access-token", "daemon.log"]) await writeFile(join(context.home, name), "");
    const output = vi.spyOn(process.stdout, "write").mockReturnValue(true);

    expect(await runInstallCommand(["--root", packageRoot, "--remove"], context)).toBe(0);

    const text = output.mock.calls.join("");
    expect(text).toContain(`Kept your data in ${context.home}:\n  access-token, coding-agents.json, daemon.log, locks: Rerail's settings, logs and records\n`);
    expect(text).not.toContain("not Rerail's");
  });

  it.each([
    ["keeping the data", [], "Kept your data in"],
    ["removing everything", ["--delete-data"], "Deleted"],
  ])("counts personal-rule, migration-backup, created-rule and pack-refresh folders as Rerail's, %s", async (_, flags, said) => {
    const { context, packageRoot } = await fixture();
    await runInstallCommand(["--root", packageRoot, "--agents", "claude-code"], context);
    const folders = ["backups", "created-rules", "pack-refresh", "rules", "rules-conflicts", "rules-removed"];
    for (const folder of folders) {
      await mkdir(join(context.home, folder), { recursive: true });
      await writeFile(join(context.home, folder, "entry.json"), "{}\n");
    }
    const output = vi.spyOn(process.stdout, "write").mockReturnValue(true);

    expect(await runInstallCommand(["--root", packageRoot, "--remove", ...flags], context)).toBe(0);

    const text = output.mock.calls.join("");
    expect(text).toContain(`${said} ${context.home}`);
    expect(text).not.toContain("not Rerail's");
    if (flags.length > 0) {
      expect(existsSync(context.home)).toBe(false);
    } else {
      for (const folder of folders) {
        expect(existsSync(join(context.home, folder)), folder).toBe(true);
        expect(text).toContain(folder);
      }
    }
  });

  // Set-up installs the GPU kernels package into the home's own npm prefix (decision 0651); a stopped install leaves its staging prefix beside it.
  it.each([
    ["keeping the data", [], "Kept your data in"],
    ["removing everything", ["--delete-data"], "Deleted"],
  ])("removes the GPU kernels set-up installed and what a stopped install of them left, %s", async (_, flags, said) => {
    const { context, packageRoot } = await fixture();
    await runInstallCommand(["--root", packageRoot, "--agents", "claude-code"], context);
    const kernels = installedKernelsPrefix(context.home);
    const staging = join(context.home, KERNELS_STAGING_DIR);
    for (const prefix of [kernels, staging]) {
      await mkdir(join(prefix, "node_modules", "@neralabs", "rerail-kernels-apple-m", "gpu"), { recursive: true });
      for (const name of ["package.json", "package-lock.json"]) await writeFile(join(prefix, name), "{}");
    }
    await writeFile(join(context.home, RERAIL_DATABASE_FILE), "rules and history");
    const output = vi.spyOn(process.stdout, "write").mockReturnValue(true);

    expect(await runInstallCommand(["--root", packageRoot, "--remove", ...flags], context)).toBe(0);

    for (const path of [kernels, staging]) expect(existsSync(path), path).toBe(false);
    const text = output.mock.calls.join("");
    expect(text).toContain(`Removed ${kernels} (the installed GPU kernels).`);
    expect(text).toContain(`Removed ${staging} (an unfinished install of the GPU kernels).`);
    expect(text).toContain(`${said} ${context.home}`);
    expect(text).not.toContain("not Rerail's");
    if (flags.length > 0) expect(existsSync(context.home)).toBe(false);
    else expect((await readdir(context.home)).sort()).toEqual([LOCKS_DIR, SEEN_AGENTS_FILE, RERAIL_DATABASE_FILE].sort());
  });

  it("removes the Claude Code status lines the daemon kept, which nothing reads once the status line is gone", async () => {
    const { context, packageRoot } = await fixture();
    await runInstallCommand(["--root", packageRoot, "--agents", "claude-code"], context);
    const status = join(context.home, STATUS_LINES_FOLDER);
    await mkdir(status);
    await writeFile(join(status, "a-session"), "R E R A I L ✕ not running\n");
    const output = vi.spyOn(process.stdout, "write").mockReturnValue(true);

    expect(await runInstallCommand(["--root", packageRoot, "--remove"], context)).toBe(0);

    expect(existsSync(status)).toBe(false);
    expect(output.mock.calls.join("")).toContain(`Removed ${status} (the Claude Code status lines).`);
  });

  // Every Cursor hook of the home reads the mark: left behind, it would put the next install's Cursor hooks in cloud mode.
  it("removes the mark rerail start --cursor-cloud left, so Cursor's hooks no longer run in cloud mode", async () => {
    const { context, packageRoot } = await fixture();
    await runInstallCommand(["--root", packageRoot, "--agents", "cursor"], context);
    const marker = join(context.home, CURSOR_CLOUD_MARKER);
    await writeFile(marker, "{}\n");
    const output = vi.spyOn(process.stdout, "write").mockReturnValue(true);

    expect(await runInstallCommand(["--root", packageRoot, "--remove"], context)).toBe(0);

    expect(existsSync(marker)).toBe(false);
    expect(output.mock.calls.join("")).toContain(`Removed ${marker} (the mark rerail start --cursor-cloud left for Cursor's hooks).`);
  });

  it("removes only the status lines from a status lines folder that holds files that are not Rerail's", async () => {
    const { context, packageRoot } = await fixture();
    await runInstallCommand(["--root", packageRoot, "--agents", "claude-code"], context);
    const status = join(context.home, STATUS_LINES_FOLDER);
    await mkdir(join(status, "drafts"), { recursive: true });
    for (const name of ["a-session", "a-session.4242.2f0e9b7a-0000-4000-8000-000000000000.tmp"]) await writeFile(join(status, name), "Rerail's\n");
    for (const name of ["notes.txt", "draft.tmp"]) await writeFile(join(status, name), "not Rerail's\n");
    const output = vi.spyOn(process.stdout, "write").mockReturnValue(true);

    expect(await runInstallCommand(["--root", packageRoot, "--remove"], context)).toBe(0);

    expect((await readdir(status)).sort()).toEqual(["draft.tmp", "drafts", "notes.txt"]);
    expect(output.mock.calls.join("")).toContain(`Kept ${status} (the Claude Code status lines): it holds files that are not Rerail's: draft.tmp, drafts, notes.txt.`);
  });

  it("counts every name a Rerail writer gives an entry in its home as Rerail's, and what a write cut short leaves beside it", async () => {
    const { context, packageRoot } = await fixture();
    await runInstallCommand(["--root", packageRoot, "--agents", "claude-code"], context);
    const folders = [PROFILES_DIR, DEVICE_SECRETS_DIR, LOCKS_DIR, START_LOCK_DIR, UPDATE_LOCK_DIR, VERSIONS_DIR, INSTALLED_PACKS_DIR, LAUNCHER_DIR, RR_CHILDREN_FOLDER];
    const files = [
      CONSENT_FILE, SEEN_AGENTS_FILE, LAUNCHER_PATH_FILE, DAEMON_STATE_FILE, DAEMON_PORT_FILE, DAEMON_ACCESS_TOKEN_FILE, DAEMON_LOG_FILE, AUTOSTART_CLAIM_FILE,
      RULES_DUMP_FILE, ACTIVE_PROFILE_FILE, UPDATE_STATE_FILE, RERAIL_DATABASE_FILE, `${RERAIL_DATABASE_FILE}-wal`, `${RERAIL_DATABASE_FILE}.pre-update`,
      CLAUDE_STATUS_DATABASE_FILE, `${CLAUDE_STATUS_DATABASE_FILE}-shm`, `${DAEMON_ACCESS_TOKEN_FILE}.4242.tmp`, `${CURRENT_LINK}.4242.0b8f6a3e-6d1c.old`,
      WAITED_START_FAILED_FILE,
    ];
    for (const name of folders) await mkdir(join(context.home, name), { recursive: true });
    for (const name of files) if (!existsSync(join(context.home, name))) await writeFile(join(context.home, name), "");
    expect(existsSync(join(context.home, CURRENT_LINK))).toBe(true);
    const output = vi.spyOn(process.stdout, "write").mockReturnValue(true);

    expect(await runInstallCommand(["--root", packageRoot, "--remove"], context)).toBe(0);

    const text = output.mock.calls.join("");
    expect(text).toContain(`Kept your data in ${context.home}:\n`);
    expect(text).not.toContain("not Rerail's");
  });

  it("names a cleanup command that removes exactly the path, in PowerShell never expanding it, and never follows the current link", () => {
    const path = String.raw`C:\Users\O'Neil [work] $x & y\.rerail\versions`;
    expect(cleanupCommand(path, false, "win32")).toBe(String.raw`Remove-Item -LiteralPath 'C:\Users\O''Neil [work] $x & y\.rerail\versions' -Recurse -Force`);
    expect(cleanupCommand(String.raw`C:\Users\100%PATH%x\.rerail\current`, true, "win32")).toBe(String.raw`[System.IO.Directory]::Delete('C:\Users\100%PATH%x\.rerail\current')`);
    expect(cleanupCommand("/home/o'neil/.rerail/versions", false, "linux")).toBe(String.raw`rm -rf '/home/o'\''neil/.rerail/versions'`);
  });

  // PowerShell ends a single-quoted string at any of the five; written twice, each stands for itself.
  it.each(["'", "\u2018", "\u2019", "\u201A", "\u201B"])("writes %s in a Windows cleanup path twice, so the path stays one PowerShell string", quote => {
    const path = String.raw`C:\Users\O${quote}Neil\.rerail\versions`;
    expect(cleanupCommand(path, false, "win32")).toBe(String.raw`Remove-Item -LiteralPath 'C:\Users\O${quote}${quote}Neil\.rerail\versions' -Recurse -Force`);
    expect(cleanupCommand(path, true, "win32")).toBe(String.raw`[System.IO.Directory]::Delete('C:\Users\O${quote}${quote}Neil\.rerail\versions')`);
  });

  it("keeps rules and history when another checkout registered with --root is removed", async () => {
    const { context, hostConfigHome, packageRoot } = await fixture();
    await runInstallCommand(["--root", packageRoot, "--agents", "claude-code"], context);
    await writeFile(join(context.home, "rerail.sqlite"), "live database");
    // The undo names that checkout, not the managed install `current` points at.
    const checkoutRoot = join(hostConfigHome, "..", "checkout");
    await mkdir(join(checkoutRoot, "dist"), { recursive: true });

    expect(await runInstallCommand(["--root", checkoutRoot, "--remove"], context)).toBe(0);

    expect(await readFile(join(context.home, "rerail.sqlite"), "utf8")).toBe("live database");
    expect((await readdir(hostConfigHome)).filter(name => name.startsWith(".rerail-clean-"))).toEqual([]);
  });

  // `pi install npm:@neralabs/rerail` with set-up never finished: the running package is the install being removed.
  it("takes Pi's gallery entry out when it removes Rerail with no managed install, and not for a checkout", async () => {
    const { context, hostConfigHome } = await fixture();
    vi.spyOn(process.stdout, "write").mockReturnValue(true);
    const settings = join(hostConfigHome, ".pi", "agent", "settings.json");
    await mkdir(dirname(settings), { recursive: true });
    await writeFile(settings, JSON.stringify({ packages: ["npm:@neralabs/rerail", "npm:@other/pkg"] }));
    const checkoutRoot = join(hostConfigHome, "..", "checkout-elsewhere");
    await mkdir(join(checkoutRoot, "dist"), { recursive: true });

    expect(await runInstallCommand(["--root", checkoutRoot, "--remove", "--agents", "pi"], context)).toBe(0);
    expect(JSON.parse(await readFile(settings, "utf8"))).toEqual({ packages: ["npm:@neralabs/rerail", "npm:@other/pkg"] });

    expect(existsSync(context.updater.currentLink)).toBe(false);
    expect(await runInstallCommand(["--remove"], context)).toBe(0);
    expect(JSON.parse(await readFile(settings, "utf8"))).toEqual({ packages: ["npm:@other/pkg"] });
  });

  it.skipIf(process.platform === "win32")("puts the launcher on the zsh PATH, and the uninstall takes it off again", async () => {
    const { context, hostConfigHome, packageRoot } = await fixture();
    vi.stubEnv("RERAIL_MODIFY_PATH", "");
    vi.stubEnv("SHELL", "/bin/zsh");
    vi.stubEnv("ZDOTDIR", undefined);
    const zshrc = join(hostConfigHome, ".zshrc");
    await writeFile(zshrc, "setopt autocd\n");
    const output = vi.spyOn(process.stdout, "write").mockReturnValue(true);

    await runInstallCommand(["--root", packageRoot, "--agents", "claude-code"], context);
    expect(output.mock.calls.join("")).toContain(`Added ${join(context.home, "bin")} to PATH in ${zshrc}`);
    expect(await readFile(zshrc, "utf8")).toContain(join(context.home, "bin"));

    // Removing one coding agent is not the uninstall: PATH keeps the launcher.
    await runInstallCommand(["--root", packageRoot, "--agents", "claude-code", "--remove"], context);
    expect(await readFile(zshrc, "utf8")).toContain(join(context.home, "bin"));

    await runInstallCommand(["--root", packageRoot, "--remove"], context);
    expect(await readFile(zshrc, "utf8")).toBe("setopt autocd\n");
  });

  it.skipIf(process.platform === "win32")("puts the launcher back on PATH when Rerail is installed again from the shell that removed it", async () => {
    const { context, hostConfigHome, packageRoot } = await fixture();
    vi.stubEnv("RERAIL_MODIFY_PATH", "");
    vi.stubEnv("SHELL", "/bin/zsh");
    vi.stubEnv("ZDOTDIR", undefined);
    const zshrc = join(hostConfigHome, ".zshrc");
    await writeFile(zshrc, "setopt autocd\n");
    await runInstallCommand(["--root", packageRoot, "--agents", "claude-code"], context);
    await runInstallCommand(["--root", packageRoot, "--remove"], context);
    expect(await readFile(zshrc, "utf8")).toBe("setopt autocd\n");
    // The uninstall took the block out of the file, not the directory out of the PATH of the shell it ran in.
    vi.stubEnv("PATH", `${join(context.home, "bin")}:${process.env.PATH}`);
    const output = vi.spyOn(process.stdout, "write").mockReturnValue(true);

    await runInstallCommand(["--root", packageRoot, "--agents", "claude-code"], context);

    expect(output.mock.calls.join("")).toContain(`Added ${join(context.home, "bin")} to PATH in ${zshrc}`);
    expect(await readFile(zshrc, "utf8")).toContain(join(context.home, "bin"));
  });

  it.skipIf(process.platform === "win32")("leaves a block the person took out alone on a later install, while their PATH has the launcher", async () => {
    const { context, hostConfigHome, packageRoot } = await fixture();
    vi.stubEnv("RERAIL_MODIFY_PATH", "");
    vi.stubEnv("SHELL", "/bin/zsh");
    vi.stubEnv("ZDOTDIR", undefined);
    const zshrc = join(hostConfigHome, ".zshrc");
    await writeFile(zshrc, "setopt autocd\n");
    await runInstallCommand(["--root", packageRoot, "--agents", "claude-code"], context);
    await writeFile(zshrc, "setopt autocd\n");
    vi.stubEnv("PATH", `${join(context.home, "bin")}:${process.env.PATH}`);
    const output = vi.spyOn(process.stdout, "write").mockReturnValue(true);

    await runInstallCommand(["--root", packageRoot, "--agents", "claude-code"], context);

    expect(await readFile(zshrc, "utf8")).toBe("setopt autocd\n");
    // " to PATH" is in every launcher line: added, would add, could not add.
    expect(output.mock.calls.join("")).not.toContain(" to PATH");
  });
});

describe("rerail install --refresh", () => {
  function captureOutput(): { stdout: () => string; stderr: () => string } {
    const out: string[] = [];
    const err: string[] = [];
    vi.spyOn(process.stdout, "write").mockImplementation(chunk => (out.push(String(chunk)), true));
    vi.spyOn(process.stderr, "write").mockImplementation(chunk => (err.push(String(chunk)), true));
    return { stdout: () => out.join(""), stderr: () => err.join("") };
  }

  it("brings back a command a connected agent lacks and leaves an agent it never connected alone", async () => {
    const { context, hostConfigHome, packageRoot } = await fixture();
    await runInstallCommand(["--root", packageRoot, "--agents", "claude-code"], context);
    const showMe = join(hostConfigHome, ".claude", "commands", "rerail-show-me.md");
    await rm(showMe);
    await mkdir(join(hostConfigHome, ".cursor"));
    const output = captureOutput();

    expect(await runInstallCommand(["--refresh"], context)).toBe(0);

    expect(await readFile(showMe, "utf8")).toContain(join(context.updater.currentLink, "dist", "cli", "cli.js"));
    expect(await readdir(join(hostConfigHome, ".cursor"))).toEqual([]);
    expect(output.stdout()).toContain("Claude Code");
    expect(output.stdout()).toContain(showMe);
    // Only what changed is listed, not every file already in place.
    expect(output.stdout()).not.toContain(join(hostConfigHome, ".claude", "commands", "rerail.md"));
  });

  it("says OMP loads its own plugin install of Rerail too, even when every coding agent is up to date", async () => {
    const { context, hostConfigHome, packageRoot } = await fixture();
    await runInstallCommand(["--root", packageRoot, "--agents", "omp"], context);
    const copy = join(hostConfigHome, ".omp", "plugins", "node_modules", "@neralabs", "rerail");
    await mkdir(copy, { recursive: true });
    await writeFile(join(copy, "package.json"), JSON.stringify({ name: "@neralabs/rerail", version: "0.1.0" }));
    const output = captureOutput();

    expect(await runInstallCommand(["--refresh"], context)).toBe(0);

    expect(output.stdout()).toContain("Coding agents up to date: OMP");
    expect(output.stdout()).toContain("note: OMP also loads Rerail from its plugin install, so two copies run");
  });

  // Every update ends with this refresh, run by the version it activated, which keeps the installed packs' versions.
  it("names the installed packs whose rules this Rerail does not run", async () => {
    const { context } = await fixture();
    installPackDirectory(withOlderTokenRule(fixturesPath("packs", "valid"), join(context.home, "copy"), "pass-statement"), "valid", context.home);
    const output = captureOutput();

    expect(await runInstallCommand(["--refresh"], context)).toBe(0);

    expect(output.stdout()).toContain("This Rerail does not run 1 rule of Valid 0.1.0 (1): it tests a token parsed files now leave out. The pack's next version runs it again; rerail packs list names it.\n");
  });

  // `rerail update` from 0.1.x runs 0.1.x's updater, which only names the packs the new core leaves out; this refresh is
  // the one step of it the new version runs. From 0.2.1 on, the updater runs `rerail packs update` after it.
  it.each([["0.1.0", true], ["0.1.5", true], ["0.2.1", false]])("after an update from %s, names the packs this version leaves out with rerail packs update: %s", async (previous, named) => {
    const { context, packageRoot } = await fixture();
    installPackDirectory(thirdPartyPack(join(context.home, "copy"), "rerail-pack-acme", "acme", "0.3.0", "<1.0.0"), "rerail-pack-acme", context.home, "0.3.0");
    await writeFile(join(context.home, UPDATE_STATE_FILE), JSON.stringify({
      schemaVersion: 1,
      channel: "latest",
      current: { version: "1.0.0", packageRoot },
      previous: { version: previous, packageRoot: join(dirname(packageRoot), "older") },
    }));
    const output = captureOutput();

    expect(await runInstallCommand(["--refresh"], context)).toBe(0);

    const lines = [
      "Rerail 1.0.0 leaves out this rule pack, so repositories that add it run none of its rules:\n  rerail-pack-acme@0.3.0: ",
      `Rerail ${previous}'s update does not move rule packs: run \`rerail packs update\` to move each one to the newest version that fits; one with no such version stays left out. \`rerail packs add <id>\` keeps the version installed.\n`,
    ];
    for (const line of lines) expect(output.stdout().includes(line)).toBe(named);
    // The update state keeps `previous` past this refresh: the next one, or an update that finds nothing new, says it no more.
    const again = captureOutput();
    expect(await runInstallCommand(["--refresh"], context)).toBe(0);
    expect(again.stdout()).not.toContain("leaves out this rule pack");
  });

  it("names the packs left out after an update from 0.1.x when the record of saying so cannot be read", async () => {
    const { context, packageRoot } = await fixture();
    installPackDirectory(thirdPartyPack(join(context.home, "copy"), "rerail-pack-acme", "acme", "0.3.0", "<1.0.0"), "rerail-pack-acme", context.home, "0.3.0");
    await writeFile(join(context.home, UPDATE_STATE_FILE), JSON.stringify({
      schemaVersion: 1,
      channel: "latest",
      current: { version: "1.0.0", packageRoot },
      previous: { version: "0.1.0", packageRoot: join(dirname(packageRoot), "older") },
    }));
    await writeFile(join(context.home, "old-updater-packs-hint.json"), "");
    const output = captureOutput();

    expect(await runInstallCommand(["--refresh"], context)).toBe(0);

    expect(output.stdout()).toContain("Rerail 1.0.0 leaves out this rule pack, so repositories that add it run none of its rules:\n");
  });

  it("asks to scrub what earlier versions stored last, set apart, so the update's other lines cannot bury it", async () => {
    const { context } = await fixture();
    await mkdir(context.home, { recursive: true });
    await writeFile(join(context.home, RERAIL_DATABASE_FILE), "");
    const output = captureOutput();

    expect(await runInstallCommand(["--refresh"], context)).toBe(0);

    expect(output.stdout()).toMatch(/\n\nRun `rerail scrub` once to redact secrets [^\n]+\n$/u);
  });

  it("says so and writes nothing when no coding agent is connected", async () => {
    const { context, hostConfigHome } = await fixture();
    const output = captureOutput();
    expect(await runInstallCommand(["--refresh"], context)).toBe(0);
    expect(output.stdout()).toContain("No coding agents are connected");
    expect(await readdir(join(hostConfigHome, ".claude"))).toEqual([]);
  });

  it("does not claim nothing is connected when an agent's configuration could not be read to tell", async () => {
    const { context, hostConfigHome } = await fixture();
    await mkdir(join(hostConfigHome, ".cursor"));
    await writeFile(join(hostConfigHome, ".cursor", "hooks.json"), "{ not json");
    const output = captureOutput();
    expect(await runInstallCommand(["--refresh"], context)).toBe(0);
    expect(output.stdout()).not.toContain("No coding agents are connected");
    expect(output.stdout()).toContain("left Cursor alone");
  });

  it("fails naming a connected agent it cannot register again, after refreshing the others", async () => {
    const { context, hostConfigHome, packageRoot } = await fixture();
    await mkdir(join(hostConfigHome, ".codex"));
    await runInstallCommand(["--root", packageRoot, "--agents", "claude-code,codex"], context);
    await rm(join(hostConfigHome, ".claude", "commands", "rerail-show-me.md"));
    const codexHooks = join(hostConfigHome, ".codex", "hooks.json");
    const config = JSON.parse(await readFile(codexHooks, "utf8")) as { hooks: Record<string, unknown> };
    config.hooks.SessionStart = "not a list";
    await writeFile(codexHooks, JSON.stringify(config));
    const output = captureOutput();

    expect(await runInstallCommand(["--refresh"], context)).toBe(1);

    expect(existsSync(join(hostConfigHome, ".claude", "commands", "rerail-show-me.md"))).toBe(true);
    expect(output.stderr()).toContain("Codex");
    expect(output.stderr()).toContain(codexHooks);
    expect(output.stderr()).toContain("rerail install --refresh");
  });

  it("succeeds, naming it, when an agent's configuration cannot be read to tell whether it is connected", async () => {
    const { context, hostConfigHome, packageRoot } = await fixture();
    await runInstallCommand(["--root", packageRoot, "--agents", "claude-code"], context);
    await mkdir(join(hostConfigHome, ".cursor"));
    const cursorHooks = join(hostConfigHome, ".cursor", "hooks.json");
    await writeFile(cursorHooks, "{ not json");
    const output = captureOutput();

    expect(await runInstallCommand(["--refresh"], context)).toBe(0);

    expect(output.stdout()).toContain("left Cursor alone");
    expect(output.stdout()).toContain(cursorHooks);
    expect(output.stderr()).toBe("");
    expect(await readFile(cursorHooks, "utf8")).toBe("{ not json");
  });

  it.skipIf(process.platform === "win32")("puts the launcher back on PATH when an earlier set-up never added it", async () => {
    const { context, hostConfigHome, packageRoot } = await fixture();
    vi.stubEnv("RERAIL_MODIFY_PATH", "");
    vi.stubEnv("SHELL", "/bin/zsh");
    vi.stubEnv("ZDOTDIR", undefined);
    const zshrc = join(hostConfigHome, ".zshrc");
    await writeFile(zshrc, "setopt autocd\n");
    await runInstallCommand(["--root", packageRoot, "--agents", "claude-code"], context);
    // A version from before set-up wrote PATH left the launcher in place, the startup file alone, and no record of it.
    await writeFile(zshrc, "setopt autocd\n");
    await rm(launcherPathMarker(context.home));
    const output = captureOutput();

    expect(await runInstallCommand(["--refresh"], context)).toBe(0);

    expect(await readFile(zshrc, "utf8")).toContain(join(context.home, "bin"));
    expect(output.stdout()).toContain(`Added ${join(context.home, "bin")} to PATH in ${zshrc}`);
    // Once, not every update: the next refresh finds the record and leaves PATH to the person.
    expect(existsSync(launcherPathMarker(context.home))).toBe(true);
  });

  it.skipIf(process.platform === "win32")("puts the launcher on PATH when an earlier set-up never added it, from a shell whose PATH has it", async () => {
    const { context, hostConfigHome, packageRoot } = await fixture();
    vi.stubEnv("RERAIL_MODIFY_PATH", "");
    vi.stubEnv("SHELL", "/bin/zsh");
    vi.stubEnv("ZDOTDIR", undefined);
    const zshrc = join(hostConfigHome, ".zshrc");
    await writeFile(zshrc, "setopt autocd\n");
    await runInstallCommand(["--root", packageRoot, "--agents", "claude-code"], context);
    await writeFile(zshrc, "setopt autocd\n");
    await rm(launcherPathMarker(context.home));
    // The running PATH is no record of a new terminal's: with no record, the block is still written.
    vi.stubEnv("PATH", `${join(context.home, "bin")}:${process.env.PATH}`);
    const output = captureOutput();

    expect(await runInstallCommand(["--refresh"], context)).toBe(0);

    expect(await readFile(zshrc, "utf8")).toContain(join(context.home, "bin"));
    expect(output.stdout()).toContain(`Added ${join(context.home, "bin")} to PATH in ${zshrc}`);
  });

  it.skipIf(process.platform === "win32")("leaves a block the person took out alone once a set-up has written it", async () => {
    const { context, hostConfigHome, packageRoot } = await fixture();
    vi.stubEnv("RERAIL_MODIFY_PATH", "");
    vi.stubEnv("SHELL", "/bin/zsh");
    vi.stubEnv("ZDOTDIR", undefined);
    const zshrc = join(hostConfigHome, ".zshrc");
    await writeFile(zshrc, "setopt autocd\n");
    await runInstallCommand(["--root", packageRoot, "--agents", "claude-code"], context);
    expect(await readFile(zshrc, "utf8")).toContain(join(context.home, "bin"));
    await writeFile(zshrc, "setopt autocd\n");
    const output = captureOutput();

    expect(await runInstallCommand(["--refresh"], context)).toBe(0);

    expect(await readFile(zshrc, "utf8")).toBe("setopt autocd\n");
    expect(output.stdout()).not.toContain("PATH");
  });

  it.skipIf(process.platform === "win32")("leaves PATH alone, and says nothing about it, when the launcher is on it already", async () => {
    const { context, hostConfigHome, packageRoot } = await fixture();
    vi.stubEnv("RERAIL_MODIFY_PATH", "");
    vi.stubEnv("SHELL", "/bin/zsh");
    vi.stubEnv("ZDOTDIR", undefined);
    const zshrc = join(hostConfigHome, ".zshrc");
    await writeFile(zshrc, "setopt autocd\n");
    await runInstallCommand(["--root", packageRoot, "--agents", "claude-code"], context);
    const written = await readFile(zshrc, "utf8");
    const output = captureOutput();

    expect(await runInstallCommand(["--refresh"], context)).toBe(0);

    expect(await readFile(zshrc, "utf8")).toBe(written);
    expect(output.stdout()).not.toContain("PATH");
  });

  it.each([[["--agents", "claude-code"]], [["--root", "."]], [["--remove"]], [["--dry-run"]]])("refuses --refresh with %j", async flag => {
    const { context } = await fixture();
    await expect(runInstallCommand(["--refresh", ...flag], context)).rejects.toThrow("--refresh");
  });

  describe("the daemon", () => {
    const ACCESS_TOKEN = "kept-access-token";
    // The suite keeps hooks and set-up from starting daemons (`RERAIL_AUTOSTART=0`); a refresh replaces one only with
    // autostart on, as it is for everyone else.
    beforeEach(() => {
      vi.stubEnv("RERAIL_AUTOSTART", "1");
    });

    /**
     * A daemon `version` started as hooks and set-up start it, from `packageRoot`: the packaged dashboard over http on
     * loopback, its capability kept in the home.
     */
    function daemonOf(packageRoot: string, version: string, overrides: Partial<DaemonState> = {}): DaemonState {
      return {
        pid: 4242, host: "127.0.0.1", port: 4799, url: "http://127.0.0.1:4799/", version, databasePath: "/nowhere/rerail.sqlite",
        kernelSocketPath: "/nowhere/engine.sock", ui: "bundled", startedAt: 0, packageRoot, accessToken: ACCESS_TOKEN, ...overrides,
      };
    }

    /** Keeps {@link ACCESS_TOKEN} in `home`, as a loopback daemon keeps its capability across restarts. */
    async function keepAccessToken(home: string): Promise<void> {
      await mkdir(home, { recursive: true });
      await writeFile(join(home, DAEMON_ACCESS_TOKEN_FILE), `${ACCESS_TOKEN}\n`);
    }

    /** `state` running and answering, its capability kept in `home` as a loopback daemon keeps it. */
    async function running(home: string, state: DaemonState): Promise<DaemonLookup> {
      await keepAccessToken(home);
      return { status: "running", state, health: { version: state.version, pid: state.pid, ui: state.ui } as DaemonHealth };
    }

    /** Records each replacing start, answering with a daemon of `version` from the package it was given. */
    function recordReplacements(version: string): Array<{ packageRoot: string; options: DaemonLaunchOptions }> {
      const starts: Array<{ packageRoot: string; options: DaemonLaunchOptions }> = [];
      daemonRun.replace = async (control, options) => {
        starts.push({ packageRoot: control.packageRoot, options });
        const state = daemonOf(control.packageRoot, version, { pid: 4343 });
        return { started: true, daemon: { state, health: { version, pid: state.pid, ui: state.ui } as DaemonHealth } };
      };
      return starts;
    }

    // `rerail update` ends with this refresh, run by the version it activated: the daemon of the version it replaced
    // would otherwise serve that version's dashboard and engine until a coding agent's hook replaced it.
    // A daemon started with `--host ::1` or `--host localhost` records the loopback address it bound, which needs no
    // other option, so its dashboard link stays the same.
    it.each(["127.0.0.1", "::1"])("replaces a daemon running from another package with this one's, on the address (%s) and port it had", async host => {
      const { context, packageRoot } = await fixture();
      daemonRun.found = await running(context.home, daemonOf(join(context.home, "versions", "0.9.0"), "0.9.0", { host }));
      const starts = recordReplacements("1.0.0");
      const output = captureOutput();

      expect(await runInstallCommand(["--refresh"], context)).toBe(0);

      expect(starts).toEqual([{ packageRoot: await realpath(packageRoot), options: { dev: false, host, port: 4799 } }]);
      expect(output.stdout()).toContain("Restarted the Rerail daemon on Rerail 1.0.0 (it ran 0.9.0); reload an open dashboard to see it.\n");
    });

    // Under the start lock, the start finds the daemon a coding agent's hook launched since the refresh looked.
    it("says the daemon already runs this version when a hook replaced it first", async () => {
      const { context, packageRoot } = await fixture();
      daemonRun.found = await running(context.home, daemonOf(join(context.home, "versions", "0.9.0"), "0.9.0"));
      daemonRun.replace = async () => {
        const state = daemonOf(await realpath(packageRoot), "1.0.0", { pid: 4343 });
        return { started: false, daemon: { state, health: { version: "1.0.0", pid: state.pid, ui: state.ui } as DaemonHealth } };
      };
      const output = captureOutput();

      expect(await runInstallCommand(["--refresh"], context)).toBe(0);

      expect(output.stdout()).toContain("The Rerail daemon already runs Rerail 1.0.0; reload an open dashboard to see it.\n");
      expect(output.stdout()).not.toContain("Restarted");
    });

    // Before this refresh replaced daemons it never read daemon.json; one it cannot read must not cost the update its
    // pack step, which runs only after a refresh that exited 0.
    it("says on stderr that it could not check the daemon, and still succeeds", async () => {
      const { context } = await fixture();
      daemonRun.found = Object.assign(new Error("EACCES: permission denied, open 'daemon.json'"), { code: "EACCES" });
      const starts = recordReplacements("1.0.0");
      const output = captureOutput();

      expect(await runInstallCommand(["--refresh"], context)).toBe(0);

      expect(starts).toEqual([]);
      expect(output.stderr()).toContain("rerail: Rerail could not check which version the daemon runs (EACCES: permission denied, open 'daemon.json'); to restart it, run rerail daemon stop, then rerail daemon start.\n");
    });

    it("leaves a daemon running from this package alone, and starts none where none runs", async () => {
      const { context, packageRoot } = await fixture();
      const starts = recordReplacements("1.0.0");
      const output = captureOutput();

      daemonRun.found = await running(context.home, daemonOf(packageRoot, "1.0.0"));
      expect(await runInstallCommand(["--refresh"], context)).toBe(0);
      daemonRun.found = { status: "absent" };
      expect(await runInstallCommand(["--refresh"], context)).toBe(0);

      expect(starts).toEqual([]);
      expect(output.stdout()).not.toContain("daemon");
    });

    it.each([
      ["it does not answer", (state: DaemonState): DaemonLookup => ({ status: "unresponsive", state }), "it does not answer; run rerail daemon stop, then rerail daemon start."],
      ["it refuses the capability", (state: DaemonState): DaemonLookup => ({ status: "refused", state }), "it refuses the access capability daemon.json records; run rerail daemon stop"],
      ["it serves the dev dashboard", (state: DaemonState): DaemonLookup => ({ status: "running", state: { ...state, ui: "dev" }, health: {} as DaemonHealth }), "with the options you gave it."],
      ["it serves https", (state: DaemonState): DaemonLookup => ({ status: "running", state: { ...state, tlsFingerprint256: "AA:BB" }, health: {} as DaemonHealth }), "with the options you gave it."],
      // Started with a TLS key other accounts can read, it serves loopback over http and says why.
      ["it refused to serve off loopback", (state: DaemonState): DaemonLookup => ({ status: "running", state: { ...state, remoteRefused: "the key is readable by others" }, health: {} as DaemonHealth }), "with the options you gave it."],
      // Off loopback, or behind a --public-host, a daemon mints its capability on every start instead of keeping it.
      ["it serves off loopback", (state: DaemonState): DaemonLookup => ({ status: "running", state: { ...state, accessToken: "minted" }, health: {} as DaemonHealth }), "with the options you gave it."],
      // Rerail 0.1.4 or earlier, which a lookup tells on Windows: its record keeps no capability, so whether it was started
      // with a --public-host cannot be told.
      ["it is a release before the engine's proof", ({ accessToken: _token, ...state }: DaemonState): DaemonLookup => ({ status: "older", state }), "it is a release before 0.1.5, whose record does not say which options it was started with; run rerail daemon start with the options you gave it, which ends it first.\n"],
    ])("leaves a daemon from another package running, saying how to restart it, when %s", async (_case, found, restart) => {
      const { context } = await fixture();
      await keepAccessToken(context.home);
      daemonRun.found = found(daemonOf(join(context.home, "versions", "0.9.0"), "0.9.0"));
      const starts = recordReplacements("1.0.0");
      const output = captureOutput();

      expect(await runInstallCommand(["--refresh"], context)).toBe(0);

      expect(starts).toEqual([]);
      expect(output.stdout()).toContain("The Rerail daemon still runs Rerail 0.9.0: ");
      expect(output.stdout()).toContain(restart);
    });

    // An upgrade in place leaves the daemon's record naming this package's folder.
    it("names a daemon of a release before the engine's proof that ran from this package's folder", async () => {
      const { context, packageRoot } = await fixture();
      const { accessToken: _token, ...state } = daemonOf(await realpath(packageRoot), "0.1.4");
      daemonRun.found = { status: "older", state };
      const starts = recordReplacements("1.0.0");
      const output = captureOutput();

      expect(await runInstallCommand(["--refresh"], context)).toBe(0);

      expect(starts).toEqual([]);
      expect(output.stdout()).toContain("The Rerail daemon still runs Rerail 0.1.4: it is a release before 0.1.5");
    });

    it("leaves a daemon from another package running under RERAIL_AUTOSTART=0, naming the setting", async () => {
      const { context } = await fixture();
      daemonRun.found = await running(context.home, daemonOf(join(context.home, "versions", "0.9.0"), "0.9.0"));
      vi.stubEnv("RERAIL_AUTOSTART", "0");
      const starts = recordReplacements("1.0.0");
      const output = captureOutput();

      expect(await runInstallCommand(["--refresh"], context)).toBe(0);

      expect(starts).toEqual([]);
      expect(output.stdout()).toContain("The Rerail daemon still runs Rerail 0.9.0: RERAIL_AUTOSTART=0 keeps Rerail from replacing it; run rerail daemon stop, then rerail daemon start.\n");
    });

    // The coding agents are refreshed either way, and an update goes on to the rule packs. The replacing start stops the
    // old daemon before it launches the new one, so a second look says which the failure left.
    it.each([
      ["the old daemon still runs", "still", "rerail: Rerail could not replace the daemon (Rerail daemon exited with code 3 before it was ready), which still runs Rerail 0.9.0; run rerail daemon stop, then rerail daemon start.\n"],
      ["no daemon runs", "gone", "rerail: Rerail could not replace the daemon (Rerail daemon exited with code 3 before it was ready), and none is running now; run rerail daemon start.\n"],
      // A launch that has not answered within the start's wait is left running, and may still come up.
      ["this version's daemon is coming up", "new", "rerail: Rerail could not replace the daemon (Rerail daemon exited with code 3 before it was ready), but one of Rerail 1.0.0 is coming up or running now; rerail status shows which.\n"],
    ] as const)("says on stderr why a replacement failed, and that %s, and still succeeds", async (_case, left, said) => {
      const { context, packageRoot } = await fixture();
      daemonRun.found = await running(context.home, daemonOf(join(context.home, "versions", "0.9.0"), "0.9.0"));
      daemonRun.replace = async () => {
        if (left === "gone") daemonRun.found = { status: "absent" };
        if (left === "new") daemonRun.found = { status: "unresponsive", state: daemonOf(await realpath(packageRoot), "1.0.0", { pid: 4343 }) };
        throw new Error("Rerail daemon exited with code 3 before it was ready");
      };
      const output = captureOutput();

      expect(await runInstallCommand(["--refresh"], context)).toBe(0);

      expect(output.stderr()).toContain(said);
    });

    // #1392: the new daemon is upgrading and has no daemon.json yet. While its pid runs, the replacement is under way.
    it("says the replacement is under way while the daemon the start left running still runs, never to start one", async () => {
      const { context } = await fixture();
      daemonRun.found = await running(context.home, daemonOf(join(context.home, "versions", "0.9.0"), "0.9.0"));
      const starting = "Rerail daemon (pid 4343) has not answered within 15s and may still be starting; this start leaves it running. "
        + "Once it answers, rerail status shows it running. See ~/.rerail/daemon.log";
      daemonRun.replace = async () => {
        daemonRun.found = { status: "absent" };
        throw new DaemonStillStartingError(starting, process.pid);
      };
      const output = captureOutput();

      expect(await runInstallCommand(["--refresh"], context)).toBe(0);

      expect(output.stderr()).toContain(`rerail: Rerail is replacing the daemon of Rerail 0.9.0. ${starting}\n`);
      expect(output.stderr()).not.toContain("run rerail daemon start");
    });

    it("says the new daemon is upgrading the database, and for how long, when it is", async () => {
      const { context } = await fixture();
      daemonRun.found = await running(context.home, daemonOf(join(context.home, "versions", "0.9.0"), "0.9.0"));
      // The test's parent process stands in for the new daemon, upgrading in its start; this process holds the home for it.
      const upgrader = process.ppid;
      const releaseHome = holdHomeAsDaemon(context.home);
      writeFileSync(join(context.home, LOCKS_DIR, "daemon.json"), JSON.stringify({ pid: upgrader, starting: true }));
      const recorded = Date.now();
      writeFileSync(join(context.home, "rerail.sqlite.upgrading"), JSON.stringify({ pid: upgrader, since: recorded - 15_000, what: "this Rerail's schema steps (audit-attribution)" }));
      daemonRun.replace = async () => {
        daemonRun.found = { status: "absent" };
        throw new DaemonStillStartingError("unused", upgrader);
      };
      const output = captureOutput();
      try {
        expect(await runInstallCommand(["--refresh"], context)).toBe(0);
      } finally {
        releaseHome();
      }
      const waited = Math.ceil((Date.now() - recorded) / 1_000);

      // The 15 s the record had, and however long a busy runner took to read it.
      const seconds = Number(/is upgrading the database \((\d+) s so far/u.exec(output.stderr())?.[1]);
      expect(seconds).toBeGreaterThanOrEqual(15);
      expect(seconds).toBeLessThanOrEqual(15 + waited);
      expect(output.stderr()).toContain(
        `rerail: Replacing the Rerail 0.9.0 daemon. The new one (pid ${upgrader}) is upgrading the database (${seconds} s so far; this can take minutes). `
          + `Hook events are kept until it's ready. See ${join(context.home, DAEMON_LOG_FILE)}\n`,
      );
    });

    it("says none runs once the daemon the start left running has exited too", async () => {
      const { context } = await fixture();
      daemonRun.found = await running(context.home, daemonOf(join(context.home, "versions", "0.9.0"), "0.9.0"));
      daemonRun.replace = async () => {
        daemonRun.found = { status: "absent" };
        // No process holds a pid this high.
        throw new DaemonStillStartingError("Rerail daemon (pid 2147483646) has not answered within 15s", 2_147_483_646);
      };
      const output = captureOutput();

      expect(await runInstallCommand(["--refresh"], context)).toBe(0);

      expect(output.stderr()).toContain("rerail: Rerail could not replace the daemon (Rerail daemon (pid 2147483646) has not answered within 15s), and none is running now; run rerail daemon start.\n");
    });
  });
});

describe("set-up's connection of coding agents", () => {
  // `--agents none`: Pi holding both set-up's entry and Rerail's npm source is the one agent a run naming no agent
  // still writes to, so it is the one that shows nothing is written.
  it("changes no coding agent's config with --agents none, and records every one found as seen", async () => {
    const { context, hostConfigHome } = await fixture();
    const pi = join(hostConfigHome, ".pi", "agent", "settings.json");
    await mkdir(dirname(pi), { recursive: true });
    const settings = JSON.stringify({ packages: [packageRegistrationRoot(context.home, context.packageRoot), "npm:@neralabs/rerail@0.1.0"] });
    await writeFile(pi, settings);
    const claude = await readdir(join(hostConfigHome, ".claude"));

    const result = await setupEnvironment(context).connect([], undefined, { onlyNamed: true });
    expect(result).toMatchObject({ changed: [], failures: [] });
    expect(await readFile(pi, "utf8")).toBe(settings);
    expect(await readdir(join(hostConfigHome, ".claude"))).toEqual(claude);
    expect(JSON.parse(await readFile(join(context.home, SEEN_AGENTS_FILE), "utf8"))).toEqual({ seen: ["pi", "claude-code"] });

    // A run that names no agent without --agents none swaps Pi's npm source, as set-up run again does.
    await setupEnvironment(context).connect([], undefined);
    expect(await readFile(pi, "utf8")).not.toBe(settings);
  });
});

describe("the daemon set-up links the dashboard to", () => {
  /**
   * The running daemon a lookup finds, recorded with `packageRoot`, as an upgrade in place leaves a daemon's record:
   * status `older` where its engine has no proof, Rerail 0.1.4 or earlier, which a lookup tells on Windows.
   */
  function foundDaemon(packageRoot: string, older: boolean): FoundDaemon {
    const state: DaemonState = {
      pid: 4242, host: "127.0.0.1", port: 4737, url: "http://127.0.0.1:4737/", version: "0.1.4", databasePath: "/nowhere/rerail.sqlite",
      kernelSocketPath: "/nowhere/engine.sock", ui: "bundled", startedAt: 0, packageRoot,
    };
    // Set-up reads the state alone; the health the lookup brings is the probe's, and set-up passes it on unread.
    const health: Partial<DaemonHealth> = { status: "ok", pid: 4242, version: "0.1.4", ui: "bundled" };
    const found: FoundDaemon = { status: "running", state, health: health as DaemonHealth };
    return older ? { status: "older", state } : found;
  }

  // A daemon of a release before the engine's proof predates what set-up's package sends it wherever it ran from, so
  // set-up stops it and starts its own on the same port, as a hook's start replaces it. One of set-up's own package
  // stays, unless set-up names another port, where it starts its own.
  it.each([
    ["Rerail 0.1.4 or earlier", true, undefined, [4737]],
    ["this package", false, undefined, []],
    ["this package on another port than set-up names", false, 4800, [4800]],
  ] as const)("keeps a daemon of %s recorded with set-up's own package root only where it serves set-up's package and port", async (_what, older, port, starts) => {
    const { context, packageRoot } = await fixture();
    vi.stubEnv("RERAIL_AUTOSTART", "1");
    daemonStop.lookup = foundDaemon(await realpath(packageRoot), older);
    daemonStop.beforeStopped = async () => undefined;
    daemonStop.starts = [];
    const link = await setupEnvironment(context, port).dashboard({ repositoryKey: "repo", checkoutPath: null }, "rules", "link", "active");
    expect(daemonStop.machines).toHaveLength(starts.length);
    expect(daemonStop.starts).toEqual(starts);
    expect(link).toMatchObject({ url: expect.stringMatching(new RegExp(`^http://127\\.0\\.0\\.1:${port ?? 4737}/.*#rules$`, "u")), linkOnly: true });
  });

  // Set-up's output can be a coding agent's to read, and its environment the agent's: the daemon opens the page with a
  // code it mints and hands its own opener, and set-up shows the plain link, opened or not. Whether a display or an
  // opener is there is the daemon's to say, not this process's environment; over SSH the daemon is remote too.
  it("has the daemon open the page, shows the link without a code, and asks nothing over SSH", async () => {
    const { context, packageRoot } = await fixture();
    vi.stubEnv("RERAIL_AUTOSTART", "1");
    for (const [name, value] of Object.entries({ BROWSER: "", DISPLAY: "", WAYLAND_DISPLAY: "", SSH_CONNECTION: "", SSH_CLIENT: "", SSH_TTY: "" })) vi.stubEnv(name, value);
    daemonStop.lookup = foundDaemon(await realpath(packageRoot), false);
    daemonStop.beforeStopped = async () => undefined;
    daemonStop.starts = [];
    daemonOpen.asked = [];
    const scope = { repositoryKey: "repo", checkoutPath: null };
    const plain = expect.stringMatching(/^http:\/\/127\.0\.0\.1:4737\/(?:(?!rerail-access)[^#])*#rules$/u);
    const open = async () => await setupEnvironment(context).dashboard(scope, "rules", "open", "active");

    daemonOpen.answer = { opening: "system-browser" };
    expect(await open()).toEqual({ url: plain, browserOpened: true });
    daemonOpen.answer = { opening: "none", reason: "no opener could start" };
    expect(await open()).toEqual({ url: plain, browserOpened: false, noBrowserReason: "the Rerail daemon could not open a browser (no opener could start)" });
    daemonOpen.answer = { opening: "unanswered" };
    expect(await open()).toEqual({ url: plain, browserOpened: false, noBrowserReason: "the Rerail daemon did not open the dashboard" });
    expect(daemonOpen.asked).toEqual(Array.from({ length: 3 }, () => ({ page: plain, home: context.home })));

    vi.stubEnv("SSH_CONNECTION", "10.0.0.1 22 10.0.0.2 22");
    expect(await open()).toEqual({ url: plain, browserOpened: false, noBrowserReason: "this looks like a remote session" });
    expect(daemonOpen.asked).toHaveLength(3);
    expect(daemonStop.starts).toEqual([]);
  });

  // `rerail start` in a repository set up before keeps the daemon that answers, one of another package too, which a
  // coding agent's next hook replaces; set-up replaces that one. Both replace one of a release before the engine's
  // proof, which Rerail sends nothing, on the port it had.
  it.each([
    ["a start keeps one of another package", "running", false, []],
    ["set-up replaces one of another package", "active", false, [4737]],
    ["a start replaces one of Rerail 0.1.4 or earlier", "running", true, [4737]],
  ] as const)("%s", async (_what, daemon, older, starts) => {
    const { context } = await fixture();
    vi.stubEnv("RERAIL_AUTOSTART", "1");
    daemonStop.lookup = foundDaemon("/nowhere/rerail", older);
    daemonStop.beforeStopped = async () => undefined;
    daemonStop.starts = [];
    const link = await setupEnvironment(context).dashboard({ repositoryKey: "repo", checkoutPath: null }, "rules", "link", daemon);
    expect(daemonStop.machines).toHaveLength(starts.length);
    expect(daemonStop.starts).toEqual(starts);
    expect(link).toMatchObject({ url: expect.stringMatching(/^http:\/\/127\.0\.0\.1:4737\/.*#rules$/u), linkOnly: true });
  });

  // A person who runs the daemon themselves: a link starts and replaces none, and where it has no daemon to keep, it
  // carries the line a session's start says then, which `rerail start` shows in place of a link no daemon serves.
  const notRunning = "The Rerail daemon is not running, and RERAIL_AUTOSTART=0 keeps hooks from starting it, so nothing is recorded until it runs. Start it with rerail daemon start.";
  const otherKept = "The running Rerail daemon is from another Rerail package or an earlier release, and RERAIL_AUTOSTART=0 keeps hooks from replacing it, so nothing is recorded until a daemon from the active package runs. Run rerail daemon stop, then rerail daemon start.";
  it.each([
    ["a start with none running says none runs", "running", undefined, notRunning],
    ["a start beside one of Rerail 0.1.4 or earlier says it is kept", "running", true, otherKept],
    ["set-up beside one of another package says it is kept", "active", false, otherKept],
    ["a start beside one of another package keeps its link", "running", false, undefined],
  ] as const)("under RERAIL_AUTOSTART=0, %s", async (_what, daemon, older, line) => {
    const { context } = await fixture();
    vi.stubEnv("RERAIL_AUTOSTART", "0");
    // None stands in where none runs: the fixture's home has no daemon.
    daemonStop.lookup = older === undefined ? undefined : foundDaemon("/nowhere/rerail", older);
    daemonStop.beforeStopped = async () => undefined;
    daemonStop.starts = [];
    const link = await setupEnvironment(context).dashboard({ repositoryKey: "repo", checkoutPath: null }, "rules", "link", daemon);
    expect(daemonStop.starts).toEqual([]);
    expect(link.notRunning).toBe(line);
  });

  // A daemon that runs but does not answer is no state a session's start names, so the link keeps set-up's reason,
  // which `rerail start` shows after it, and no line.
  it("under RERAIL_AUTOSTART=0, a start beside a daemon that does not answer carries the reason and no line", async () => {
    const { context } = await fixture();
    vi.stubEnv("RERAIL_AUTOSTART", "0");
    daemonRun.found = { status: "unresponsive", state: foundDaemon("/nowhere/rerail", false).state };
    daemonStop.starts = [];
    const link = await setupEnvironment(context).dashboard({ repositoryKey: "repo", checkoutPath: null }, "rules", "link", "running");
    expect(daemonStop.starts).toEqual([]);
    expect(link).toEqual({
      url: expect.stringMatching(/^http:\/\/127\.0\.0\.1:4737\/.*#rules$/u),
      browserOpened: false,
      noBrowserReason: "The dashboard did not start: RERAIL_AUTOSTART=0 keeps set-up from starting it",
    });
  });
});
