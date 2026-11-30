import { spawnSync, type SpawnSyncReturns } from "node:child_process";
import { chmod, mkdir, symlink, writeFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { dirname, join } from "node:path";
import { pathToFileURL } from "node:url";
import { describe, expect, it } from "vitest";
import { runSetupCommand } from "../../src/cli/index.js";
import { checkNodeVersion, nodeUpgradeCommand } from "../../src/setup/node-version.js";
import { ENTRY_POINTS, PACKAGE_ROOT, REQUIRED_NODE_MAJOR } from "../../src/engine/index.js";
import { olderNodeStep, type SetupStep } from "../../src/harness/index.js";
import { ManagedUpdater } from "../../src/setup/index.js";
import { launcherShim } from "../../src/setup/updater.js";
import { temporaryDirectories } from "../support/hook-events.js";
import { OLDER_NODE_VERSION, olderNodeArguments } from "../support/platform/older-node.js";
import { removeFolder } from "../support/platform/remove-folder.js";

const NVM = { execPath: "/home/me/.nvm/versions/node/v20.11.1/bin/node", env: { NVM_DIR: "/home/me/.nvm" } };

const ANSI = /\u001b\[/;

describe("checkNodeVersion", () => {
  it("requires Node 24, matching engines.node", () => {
    expect(REQUIRED_NODE_MAJOR).toBe(24);
  });

  it.each(["24.0.0", "v24.0.0", "24", "v24.17.0", "25.2.1", "100.0.0", "24.0.0-nightly20250101abcdef", "v24.0.0-rc.1", " 24.1.0\n"])(
    "passes %j",
    found => {
      expect(checkNodeVersion(found, "terminal").ok).toBe(true);
    },
  );

  it.each(["23.99.99", "v23.11.0", "20.11.1", "v8.17.0", "9.0.0", "0.24.0"])("stops on %j", found => {
    expect(checkNodeVersion(found, "terminal").ok).toBe(false);
  });

  it("stops on a version it cannot read rather than guessing", () => {
    for (const found of ["", "node", "24.x", "v", "twenty-four", "24..0"]) expect(checkNodeVersion(found, "agent").ok).toBe(false);
  });

  it("names both versions, says nothing changed, gives an upgrade hint, and says to run the same command again", () => {
    const check = checkNodeVersion("v20.11.1", "agent", REQUIRED_NODE_MAJOR, NVM);
    if (check.ok) throw new Error("expected Node 20 to fail");
    expect(check.found).toBe("20.11.1");
    expect(check.requiredMajor).toBe(24);
    expect(check.message).toContain("Rerail needs Node 24 or newer. You have Node 20.11.1.");
    expect(check.message).toContain("Nothing was changed on this machine.");
    expect(check.message).toContain("Upgrade Node:  nvm install 24");
    expect(check.message).toContain("Then run the same command again.");
  });

  it("uses the required major it is given", () => {
    const check = checkNodeVersion("25.9.0", "agent", 26, NVM);
    if (check.ok) throw new Error("expected Node 25 to fail a Node 26 requirement");
    expect(check.message).toContain("Rerail needs Node 26 or newer. You have Node 25.9.0.");
    expect(check.message).toContain("nvm install 26");
    expect(checkNodeVersion("26.0.0", "agent", 26).ok).toBe(true);
  });

  it("upgrades Node the way it was installed, and points to nodejs.org when nothing says how", () => {
    const upgrade = (execPath: string, env: NodeJS.ProcessEnv = {}) => nodeUpgradeCommand({ execPath, env }, 24);
    expect(upgrade("/opt/homebrew/Cellar/node/22.1.0/bin/node")).toBe("brew upgrade node");
    expect(upgrade("/usr/local/Cellar/node@22/22.9.0/bin/node")).toBe("brew install node");
    expect(upgrade("/home/me/.volta/tools/image/node/20.0.0/bin/node")).toBe("volta install node@24");
    // One command each, as Windows PowerShell 5.1 refuses `&&`, and nvm-windows installs without switching to it.
    expect(upgrade("/home/me/.local/share/fnm/node-versions/v20.0.0/installation/bin/node")).toBe("fnm use --install-if-missing 24");
    expect(upgrade(String.raw`C:\Users\me\AppData\Local\nvm\v20.0.0\node.exe`, { NVM_HOME: String.raw`C:\Users\me\AppData\Local\nvm` })).toBe("nvm install 24, then nvm use 24");
    expect(upgrade(String.raw`C:\nvm4w\nodejs\node.exe`, { NVM_HOME: String.raw`C:\Users\me\AppData\Local\nvm`, NVM_SYMLINK: String.raw`C:\nvm4w\nodejs` }))
      .toBe("nvm install 24, then nvm use 24");
    // A system Node first on PATH while nvm is installed: nvm still upgrades it for this shell.
    expect(upgrade("/usr/bin/node", { NVM_DIR: "/home/me/.nvm" })).toBe("nvm install 24");
    expect(upgrade("/usr/bin/node")).toBeUndefined();
    const check = checkNodeVersion("18.19.1", "agent", 24, { execPath: "/usr/bin/node", env: {} });
    if (check.ok) throw new Error("expected Node 18 to fail");
    expect(check.message).toContain("Install Node 24 or newer from https://nodejs.org or your package manager.");
  });

  it("says unknown when no version was found", () => {
    const check = checkNodeVersion("  ", "agent");
    if (check.ok) throw new Error("expected an empty version to fail");
    expect(check.message).toContain("You have Node unknown.");
  });

  it("colours only the terminal lane", () => {
    const terminal = checkNodeVersion("20.0.0", "terminal");
    const agent = checkNodeVersion("20.0.0", "agent");
    if (terminal.ok || agent.ok) throw new Error("expected Node 20 to fail");
    expect(terminal.message).toMatch(ANSI);
    expect(agent.message).not.toMatch(ANSI);
  });
});

const WINDOWS = process.platform === "win32";
const NODE = WINDOWS ? "node.exe" : "node";
const temporaryDirectory = temporaryDirectories("rerail-node-version-");
/** The message's last lines where the same command, run again with a newer Node first on PATH, gets past it. */
const SAME_COMMAND_ENDING = [
  "  Nothing was changed on this machine.",
  "  Install Node 24 or newer from https://nodejs.org or your package manager.",
  "  Then run the same command again.",
  "",
].join("\n");
const ending = (message: string): string => message.slice(-SAME_COMMAND_ENDING.length);

/** A Rerail home whose launcher, as set-up writes it, records `<folder>/system/<node>`; that file is made unless `gone`. */
async function launcherRecording(made: "runs" | "gone" = "runs"): Promise<{ home: string; recorded: string; folder: string }> {
  const folder = await temporaryDirectory({ started: false });
  const [home, recorded] = [join(folder, "home"), join(folder, "system", NODE)];
  await writeLauncher(home, recorded);
  if (made === "runs") await madeNode(recorded);
  return { home, recorded, folder };
}

/** The `rerail` launcher set-up writes in `home`, recording the node `recorded`, and the CLI of the install it runs. */
async function writeLauncher(home: string, recorded: string): Promise<void> {
  const cli = join(home, "current", ENTRY_POINTS.cli);
  await Promise.all([join(home, "bin"), dirname(cli)].map(folder => mkdir(folder, { recursive: true })));
  await writeFile(join(home, "bin", WINDOWS ? "rerail.cmd" : "rerail"), launcherShim(join(home, "current"), recorded));
  await writeFile(cli, "");
}

async function madeNode(path: string): Promise<void> {
  await mkdir(dirname(path), { recursive: true });
  await writeFile(path, "#!/bin/sh\n");
  await chmod(path, 0o755);
}

/** The message the command line and the daemon print on Node 22 running as `execPath`, with the launcher of `home`. */
function messageFrom(execPath: string, home: string): string {
  const check = checkNodeVersion("22.20.0", "agent", 24, { execPath, env: {}, launcherHome: home });
  if (check.ok) throw new Error("expected Node 22 to fail");
  return check.message;
}

/**
 * The `rerail` launcher runs the node set-up recorded while that file is there, whatever PATH holds. Where that node is
 * the one running, the same command run again starts it again, so the message names the step past the launcher, in the
 * hooks' own words; anywhere else the same command run again with a newer Node first on PATH gets past it.
 */
describe("checkNodeVersion with the launcher that may have started this Node", () => {
  it("names the step past the launcher, in the hooks' words, where this Node is the one the launcher records", async () => {
    const { home, recorded } = await launcherRecording();
    const message = messageFrom(recorded, home);
    expect(message).toContain(`  ${olderNodeStep(home)}\n  Then run the same command again.\n`);
    expect(message).toContain(` install --refresh: the rerail command runs ${recorded} while that file is there, whatever PATH holds.`);
  });

  it.runIf(!WINDOWS)("knows the recorded node by the file it names, as Homebrew's link to the keg running", async () => {
    const { home, folder } = await launcherRecording("gone");
    const keg = join(folder, "Cellar", "node", "22.20.0", "bin", "node");
    await madeNode(keg);
    await mkdir(join(folder, "system"));
    await symlink(keg, join(folder, "system", NODE));
    expect(messageFrom(keg, home)).toContain(olderNodeStep(home));
  });

  it.runIf(WINDOWS)("knows the recorded node however Windows spells its path", async () => {
    const { home, recorded } = await launcherRecording();
    expect(messageFrom(recorded.toUpperCase(), home)).toContain(olderNodeStep(home));
  });

  it("keeps the same command where another Node runs than the one the launcher records", async () => {
    const { home, folder } = await launcherRecording();
    const other = join(folder, "other", NODE);
    await madeNode(other);
    expect(ending(messageFrom(other, home))).toBe(SAME_COMMAND_ENDING);
  });

  it("keeps the same command once the recorded node is gone, since the launcher then runs node from PATH", async () => {
    const { home, recorded } = await launcherRecording("gone");
    expect(ending(messageFrom(recorded, home))).toBe(SAME_COMMAND_ENDING);
  });

  it("keeps the same command once the install the launcher runs is gone, since the step runs its CLI", async () => {
    const { home, recorded } = await launcherRecording();
    await removeFolder(join(home, "current"));
    expect(ending(messageFrom(recorded, home))).toBe(SAME_COMMAND_ENDING);
  });

  it("keeps the same command where there is no launcher", async () => {
    const folder = await temporaryDirectory({ started: false });
    expect(ending(messageFrom(join(folder, "system", NODE), join(folder, "home")))).toBe(SAME_COMMAND_ENDING);
  });

  it("keeps the same command where it is given no launcher home, whatever node runs", async () => {
    const { recorded } = await launcherRecording();
    const check = checkNodeVersion("22.20.0", "agent", 24, { execPath: recorded, env: {} });
    if (check.ok) throw new Error("expected Node 22 to fail");
    expect(ending(check.message)).toBe(SAME_COMMAND_ENDING);
  });
});

/**
 * What `rerail setup <args>` prints on Node 22, run as this process's own node, from a Rerail home of its own whose
 * launcher records `recorded`, with the install that launcher runs, or that install deleted where `install` is gone; and
 * that home.
 */
async function setupOnNode22(args: readonly string[], recorded: string, install: "there" | "gone" = "there"): Promise<{ home: string; said: string }> {
  const folder = await temporaryDirectory({ started: false });
  const [home, packageRoot] = [join(folder, "home"), join(folder, "package")];
  await writeLauncher(home, recorded);
  if (install === "gone") await removeFolder(join(home, "current"));
  const said: string[] = [];
  const io: NonNullable<Parameters<typeof runSetupCommand>[2]> = { lane: "agent", say: text => { said.push(text); }, close: () => {} };
  const updater = new ManagedUpdater({ home, packageRoot, packageVersion: "1.0.0" });
  expect(await runSetupCommand(args, { home, packageRoot, updater }, io, "22.20.0")).toBe(1);
  return { home, said: said.join("\n") };
}

/** The message set-up printed before it read the launcher, for this process's own node: its words, byte for byte. */
const setupWordsOnNode22 = (lane: "agent" | "json"): string => {
  const check = checkNodeVersion("22.20.0", lane);
  if (check.ok) throw new Error("expected Node 22 to fail");
  return check.message.replace(/\n$/u, "");
};

/**
 * `rerail setup` makes the check in its own output. Run through the launcher by the node it records, `rerail setup` run
 * again would start that Node again, so set-up names the step past the launcher too; run by npx or by hand with another
 * Node, the same command run again takes the Node first on PATH, and set-up keeps its words.
 */
describe("rerail setup on a Node older than Rerail runs on", () => {
  it("names the step past the launcher where the node the launcher records runs it", async () => {
    const { home, said } = await setupOnNode22([], process.execPath);
    expect(said).toContain(`  ${olderNodeStep(home)}\n  Then run the same command again.`);
    expect(said).toContain(` install --refresh: the rerail command runs ${process.execPath} while that file is there, whatever PATH holds.`);
  });

  it("names the same step in its one --json step", async () => {
    const { home, said } = await setupOnNode22(["--json"], process.execPath);
    const step = JSON.parse(said) as SetupStep;
    expect(step.step).toBe("error");
    expect(step.screen).toContain(`  ${olderNodeStep(home)}\n  Then run the same command again.`);
  });

  it("keeps its words, byte for byte, where another Node runs it, as npx does with the Node first on PATH", async () => {
    const other = join(await temporaryDirectory({ started: false }), "system", NODE);
    await madeNode(other);
    const text = await setupOnNode22([], other);
    expect(text.said).toBe(setupWordsOnNode22("agent"));
    expect(text.said).not.toContain("install --refresh");
    const json = JSON.parse((await setupOnNode22(["--json"], other)).said) as SetupStep;
    expect(json.step).toBe("error");
    expect(json.screen).toBe(setupWordsOnNode22("json"));
  });

  it("keeps its words, byte for byte, where the node the launcher records runs it once that launcher's install is gone, as npx then runs it", async () => {
    expect((await setupOnNode22([], process.execPath, "gone")).said).toBe(setupWordsOnNode22("agent"));
  });
});

// By its file URL: the run starts outside the package, where a bare `tsx` does not resolve.
const TSX = pathToFileURL(createRequire(import.meta.url).resolve("tsx")).href;

/**
 * `rerail status` from the source, run by this process's node as npx runs it, from `user`, whose Rerail home is `home`;
 * on {@link OLDER_NODE_VERSION} where `older`. No daemon is started.
 */
function statusFrom(user: string, home: string, older: boolean): SpawnSyncReturns<string> {
  return spawnSync(process.execPath, [...(older ? olderNodeArguments() : []), "--import", TSX, join(PACKAGE_ROOT, "src", "cli", "cli.ts"), "status"], {
    cwd: user,
    encoding: "utf8",
    env: { ...process.env, RERAIL_HOME: home, HOME: user, USERPROFILE: user, RERAIL_AUTOSTART: "0" },
    // The test's own timeout cannot end a synchronous spawn, so a hung child is ended here, before it.
    timeout: 50_000,
  });
}

/**
 * The launcher records the Node that runs, now older, and the version folders its install ran from were deleted: the
 * launcher's own command fails (`Cannot find module`), so a person runs Rerail through npx. The refusal comes before
 * any command and names no step that runs from the install that is gone; with Node 24 first on PATH, the same command
 * says first that the install is gone, and names set-up through npx.
 */
describe("rerail status on an older Node the launcher records, once the launcher's install is gone", () => {
  it("names the same command again, then says first that the install is gone and names set-up through npx", async () => {
    const user = await temporaryDirectory({ started: false });
    const home = join(user, ".rerail");
    const version = join(home, "versions", "0.2.2");
    await mkdir(version, { recursive: true });
    // A folder link a test account can make on every system: a junction on Windows.
    await symlink(version, join(home, "current"), WINDOWS ? "junction" : "dir");
    await writeLauncher(home, process.execPath);
    await removeFolder(join(home, "versions"));

    const older = statusFrom(user, home, true);
    expect(older.status, older.stderr).toBe(1);
    expect(older.stderr).toContain(`Rerail needs Node 24 or newer. You have Node ${OLDER_NODE_VERSION}.`);
    expect(older.stderr).toContain("  Then run the same command again.");
    expect(older.stderr).not.toContain("install --refresh");
    expect(older.stdout).toBe("");

    const newer = statusFrom(user, home, false);
    const first = newer.stdout.split("\n")[0];
    expect(first, `${newer.stdout}\n${newer.stderr}`).toContain(`${join(home, "current")} is gone`);
    expect(first).toMatch(/ Run npx @neralabs\/rerail setup first\.$/u);
  }, 120_000);
});
