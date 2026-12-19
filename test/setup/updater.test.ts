import { afterEach, describe, expect, it, vi } from "vitest";
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync } from "node:fs";
import { lstat, mkdir, mkdtemp, readFile, readlink, readdir, realpath, stat, symlink, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join, relative, sep } from "node:path";
import {
  ManagedUpdater,
  NpmPackageRegistry,
  compareSemver,
  isNewerRelease,
  gitBashShim,
  launcherShim,
  machinePackageSpecs,
  stoppedUpdateLine,
  EngineRefusedError,
  validateManagedInstallation,
  type Installation,
  type PackageRegistry,
} from "../../src/setup/updater.js";
import { ENTRY_POINTS, nativePlatformSuffix, pinnedNodePath, RERAIL_DATABASE_FILE, resolveNativeBindingPath } from "../../src/engine/index.js";
import { personalRuleHome } from "../engine/support/personal-rule-home.js";
import { codeRule } from "../support/rule-configuration-builders.js";
import type { NpmRunner, Progress } from "../../src/runtime/index.js";
import { removeFolder } from "../support/platform/remove-folder.js";
import { linkFolder } from "../support/platform/links.js";
import { raceForLock, raceSize, sourceModule } from "../support/processes/lock-race.js";

const temporaryDirectories: string[] = [];
afterEach(async () => {
  await Promise.all(temporaryDirectories.splice(0).map((path) => removeFolder(path)));
});

/** The pid of a process that has already exited. */
function exitedPid(): number {
  const pid = spawnSync(process.execPath, ["-e", ""]).pid;
  if (pid === undefined) throw new Error("no pid for the exited process");
  return pid;
}

class FakeRegistry implements PackageRegistry {
  readonly resolvedChannels: string[] = [];
  readonly installedVersions: string[] = [];
  readonly packageCapabilities = new Map<string, unknown>();

  constructor(public availableVersion: string) {}

  async resolveVersion(channel: string): Promise<string> {
    this.resolvedChannels.push(channel);
    return this.availableVersion;
  }

  async installVersion(version: string, prefix: string): Promise<void> {
    this.installedVersions.push(version);
    const packageRoot = join(prefix, "node_modules", "@neralabs", "rerail");
    await mkdir(packageRoot, { recursive: true });
    await writeFile(join(packageRoot, "package.json"), JSON.stringify({
      name: "@neralabs/rerail", version,
      ...this.packageCapabilities.has(version) ? { rerailCapabilities: this.packageCapabilities.get(version) } : {},
    }));
  }
}

async function fixture(): Promise<{ home: string; packageRoot: string }> {
  const root = await mkdtemp(join(tmpdir(), "rerail-updater-"));
  temporaryDirectories.push(root);
  const packageRoot = join(root, "bundled");
  await mkdir(packageRoot);
  await writeFile(join(packageRoot, "package.json"), JSON.stringify({ name: "@neralabs/rerail", version: "1.0.0", rerailCapabilities: { personalRuleFiles: 1 } }));
  return { home: join(root, "home"), packageRoot };
}

/** The engine as a Rerail whose engine does not load has it. */
const noEngine = (): never => { throw new Error("Rerail's engine for Linux on x64 is not installed"); };

async function assertPackageIdentity(installation: Installation): Promise<void> {
  const manifest = JSON.parse(await readFile(join(installation.packageRoot, "package.json"), "utf8")) as Record<
    string,
    unknown
  >;
  expect(manifest).toMatchObject({ name: "@neralabs/rerail", version: installation.version });
}

describe("semantic version ordering", () => {
  it("orders releases and prereleases without accepting loose versions", () => {
    expect(compareSemver("1.2.0", "1.1.9")).toBe(1);
    expect(compareSemver("1.2.0-beta.2", "1.2.0-beta.11")).toBe(-1);
    expect(compareSemver("1.2.0", "1.2.0-beta.11")).toBe(1);
    expect(() => compareSemver("v1.2.0", "1.2.0")).toThrow("invalid semantic version");
  });

  it("isNewerRelease finds a newer release as the tray's update item asks, as the dashboard's isNewerVersion does", () => {
    // The daemon's tray is handed it as its `isNewer` (cli/daemon-entry.ts).
    expect(isNewerRelease("0.2.3", "0.2.2")).toBe(true);
    expect(isNewerRelease("0.2.3", "0.2.3-next.1")).toBe(true);
    expect(isNewerRelease("0.2.3-next.2", "0.2.3-next.1")).toBe(true);
    expect(isNewerRelease("0.2.3", "0.2.3")).toBe(false);
    expect(isNewerRelease("0.2.3-next.1", "0.2.3")).toBe(false);
  });
});

describe("managed launcher shims", () => {
  it("writes a Windows batch launcher with argument forwarding and percent-safe paths", () => {
    const shim = launcherShim(
      String.raw`C:\Users\100% User\.rerail\current`,
      String.raw`C:\Program Files\nodejs\node.exe`,
      "win32",
    );
    expect(shim).toContain('set "RERAIL_NODE=C:\\Program Files\\nodejs\\node.exe"');
    expect(shim).toContain(String.raw`"C:\Users\100%% User\.rerail\current\dist\cli\cli.js" %*`);
    expect(shim.endsWith("\r\n")).toBe(true);
  });

  it("spells a non-ASCII path in the batch launcher from its own folder, never from the environment, since cmd misreads UTF-8", () => {
    const profile = String.raw`C:\Users\José García`;
    // A repository's environment can set LOCALAPPDATA; the launcher must not run whichever node.exe it points at.
    vi.stubEnv("LOCALAPPDATA", String.raw`${profile}\AppData\Local`);
    try {
      const shim = launcherShim(String.raw`${profile}\.rerail\current`, String.raw`${profile}\AppData\Local\Volta\100%\node.exe`, "win32");
      // Unspellable, so node.exe from PATH alone: a bare `node` would let cmd run one from the current folder first.
      expect(shim).toContain(String.raw`set "RERAIL_NODE="`);
      expect(shim).toContain(String.raw`for %%I in (node.exe) do set "RERAIL_NODE=%%~$PATH:I"`);
      expect(shim).not.toMatch(/RERAIL_NODE=node"/u);
      expect(shim).toContain(String.raw`"%RERAIL_NODE%" "%~dp0..\current\dist\cli\cli.js" %*`);
      expect(shim).not.toContain("%LOCALAPPDATA%");
      expect(/^[\x20-\x7e\r\n]*$/u.test(shim)).toBe(true);
      // A node inside the Rerail home is spelled from the launcher's folder.
      expect(launcherShim(String.raw`${profile}\.rerail\current`, String.raw`${profile}\.rerail\node\100%\node.exe`, "win32"))
        .toContain(String.raw`set "RERAIL_NODE=%~dp0..\node\100%%\node.exe"`);
    } finally {
      vi.unstubAllEnvs();
    }
  });

  it("gives Git Bash an sh launcher with the Windows paths, beside the batch one", () => {
    const shim = gitBashShim(String.raw`C:\Users\O'Neil\.rerail\current`, String.raw`C:\Program Files\nodejs\node.exe`);
    expect(shim).toContain(String.raw`NODE='C:\Program Files\nodejs\node.exe'`);
    expect(shim).toContain(String.raw`exec "$NODE" 'C:\Users\O'\''Neil\.rerail\current\dist\cli\cli.js' "$@"`);
    expect(shim.includes("\r")).toBe(false);
  });
});

describe("ManagedUpdater", () => {
  it("installs, validates, atomically activates, and rolls back a newer version", async () => {
    const { home, packageRoot } = await fixture();
    const registry = new FakeRegistry("1.1.0");
    const updater = new ManagedUpdater({
      home,
      packageRoot,
      packageVersion: "1.0.0",
      registry,
      now: () => new Date("2026-09-01T12:00:00.000Z"),
      validateInstallation: assertPackageIdentity,
    });

    const updated = await updater.update("beta");
    expect(updated).toMatchObject({
      changed: true,
      channel: "beta",
      current: { version: "1.1.0" },
      previous: { version: "1.0.0", packageRoot },
      lastCheckAt: "2026-09-01T12:00:00.000Z",
    });
    expect(registry.resolvedChannels).toEqual(["beta"]);
    expect(registry.installedVersions).toEqual(["1.1.0"]);
    await expect(readFile(join(updated.current.packageRoot, "package.json"), "utf8")).resolves.toContain('"1.1.0"');
  });

  it.each(["install", "activateRoot"] as const)("gates %s on staged reader capability, preserving validated 027 rollback but not unmarked readers", async operation => {
    const { home, packageRoot } = await fixture();
    const registry = new FakeRegistry("0.3.4");
    registry.packageCapabilities.set("0.3.4", { personalRuleFiles: 1 });
    const updater = new ManagedUpdater({ home, packageRoot, packageVersion: "0.3.4", registry, validateInstallation: assertPackageIdentity });
    await updater.install();

    const activate = async (version: string, capable = false): Promise<unknown> => {
      if (capable) registry.packageCapabilities.set(version, { personalRuleFiles: 1 });
      if (operation === "install") return await updater.install(version);
      const target = join(dirname(packageRoot), `${version}-${capable ? "reader" : "unaware"}`);
      await mkdir(target, { recursive: true });
      await writeFile(join(target, "package.json"), JSON.stringify({
        name: "@neralabs/rerail", version, ...capable ? { rerailCapabilities: { personalRuleFiles: 1 } } : {},
      }));
      return await updater.activateRoot(target);
    };

    const personal = await personalRuleHome(home);
    const { id } = personal;
    try {
      await expect(activate("0.2.7")).resolves.toMatchObject({ current: { version: "0.2.7" } });
      await expect(activate("0.3.4", true)).resolves.toMatchObject({ current: { version: "0.3.4" } });

      for (const authored of [false, true]) {
        if (authored) await personal.author();
        const state = await readFile(updater.statePath, "utf8");
        const current = await readlink(updater.currentLink);
        const unaware = ["0.2.6", "0.2.8", "0.3.0-0", "0.3.0-canary.1", "0.3.0", "0.3.3", "0.3.4-main.before-home-files", ...authored ? ["0.2.7"] : []];
        for (const version of unaware) {
          await expect(activate(version)).rejects.toThrow(`Cannot activate Rerail ${version}: these personal rules need a Rerail with personal-rule file support: ${id}.`);
          expect(await readFile(updater.statePath, "utf8")).toBe(state);
          expect(await readlink(updater.currentLink)).toBe(current);
        }
      }
      for (const version of ["0.3.3-reader.1", "0.3.4-0", "0.3.4-canary.1", "0.3.4"]) {
        await expect(activate(version, true)).resolves.toMatchObject({ current: { version } });
        const active = (await updater.status()).current;
        const manifest = JSON.parse(await readFile(join(active.packageRoot, "package.json"), "utf8")) as { rerailCapabilities: { personalRuleFiles: number } };
        expect(manifest.rerailCapabilities.personalRuleFiles).toBe(1);
      }
    } finally {
      personal.close();
    }
  });

  it.each(["install", "activateRoot"] as const)("guards %s against an unsynchronized new personal file even before SQLite exists", async operation => {
    const { home, packageRoot } = await fixture();
    const registry = new FakeRegistry("0.3.4");
    registry.packageCapabilities.set("0.3.4", { personalRuleFiles: 1 });
    const updater = new ManagedUpdater({ home, packageRoot, packageVersion: "0.3.4", registry, validateInstallation: assertPackageIdentity });
    await updater.install();
    const folder = join(home, "rules");
    await mkdir(folder);
    const file = join(folder, "no-print.json");
    const original = JSON.stringify(codeRule("local:no-print"));
    await writeFile(file, original);
    const state = await readFile(updater.statePath, "utf8");
    const current = await readlink(updater.currentLink);
    for (const version of ["0.2.7", "0.3.3"]) {
      await writeFile(join(packageRoot, "package.json"), JSON.stringify({ name: "@neralabs/rerail", version }));
      const activation = operation === "install" ? updater.install(version) : updater.activateRoot(packageRoot);
      await expect(activation).rejects.toThrow(`Cannot activate Rerail ${version}: these personal rules need a Rerail with personal-rule file support: local:no-print.`);
      expect(await readFile(updater.statePath, "utf8")).toBe(state);
      expect(await readlink(updater.currentLink)).toBe(current);
      expect(await readFile(file, "utf8")).toBe(original);
      expect(existsSync(join(home, RERAIL_DATABASE_FILE))).toBe(false);
    }
    const version = "0.3.4-canary.1";
    registry.packageCapabilities.set(version, { personalRuleFiles: 1 });
    await writeFile(join(packageRoot, "package.json"), JSON.stringify({ name: "@neralabs/rerail", version, rerailCapabilities: { personalRuleFiles: 1 } }));
    const activation = operation === "install" ? updater.install(version) : updater.activateRoot(packageRoot);
    await expect(activation).resolves.toMatchObject({ current: { version } });
    expect(await readFile(file, "utf8")).toBe(original);
    expect(existsSync(join(home, RERAIL_DATABASE_FILE))).toBe(false);
  });

  it("installs and repairs a marked reader without the source engine, but fails closed for unknown reader markers", async () => {
    const { home, packageRoot } = await fixture();
    const registry = new FakeRegistry("0.3.4");
    registry.packageCapabilities.set("0.3.4", { personalRuleFiles: 1 });
    const updater = new ManagedUpdater({
      home, packageRoot, packageVersion: "0.3.4", registry, lockEngine: noEngine, validateInstallation: assertPackageIdentity,
    });
    await expect(updater.install()).resolves.toMatchObject({ current: { version: "0.3.4" } });
    const launcher = await readFile(updater.launcherPath, "utf8");
    await writeFile(updater.launcherPath, "broken launcher\n");
    await expect(updater.refreshLauncher()).resolves.toBe(true);
    expect(await readFile(updater.launcherPath, "utf8")).toBe(launcher);

    const state = await readFile(updater.statePath, "utf8");
    const current = await readlink(updater.currentLink);
    for (const [label, marker] of [
      ["missing", undefined],
      ["malformed-namespace", "broken"],
      ["malformed-value", { personalRuleFiles: "1" }],
      ["unsupported", { personalRuleFiles: 2 }],
    ] as const) {
      const version = `0.3.4-${label}`;
      registry.packageCapabilities.set(version, marker);
      await expect(updater.install(version)).rejects.toThrow("checking personal-rule compatibility needs a working native engine");
      expect(await readFile(updater.statePath, "utf8")).toBe(state);
      expect(await readlink(updater.currentLink)).toBe(current);
      expect(await readFile(updater.launcherPath, "utf8")).toBe(launcher);
    }
    expect(existsSync(join(home, RERAIL_DATABASE_FILE))).toBe(false);
  });

  it("does not reinstall or downgrade when the selected channel is not newer", async () => {
    const { home, packageRoot } = await fixture();
    const registry = new FakeRegistry("1.0.0");
    const updater = new ManagedUpdater({
      home,
      packageRoot,
      packageVersion: "1.0.0",
      registry,
      now: () => new Date("2026-09-01T12:00:00.000Z"),
      validateInstallation: assertPackageIdentity,
    });

    const result = await updater.update();
    expect(result.changed).toBe(false);
    expect(result.current).toEqual({ version: "1.0.0", packageRoot });
    expect(registry.installedVersions).toEqual([]);
  });

  describe("a bare update on next", () => {
    /** An updater on 1.0.0 that `rerail update --channel next` moved to `next`, with npm answering `latest` next. */
    async function onNext(latest: string, validateInstallation = assertPackageIdentity): Promise<{ updater: ManagedUpdater; registry: FakeRegistry }> {
      const { home, packageRoot } = await fixture();
      const registry = new FakeRegistry("1.0.0");
      const updater = new ManagedUpdater({ home, packageRoot, packageVersion: "1.0.0", registry, validateInstallation });
      await expect(updater.update("next")).resolves.toMatchObject({ changed: false, channel: "next" });
      registry.availableVersion = latest;
      registry.resolvedChannels.length = 0;
      return { updater, registry };
    }

    it("installs latest's newer version and moves the computer to latest", async () => {
      const { updater, registry } = await onNext("1.1.0");
      await expect(updater.check()).resolves.toMatchObject({ channel: "next", availableChannel: "latest", availableVersion: "1.1.0", updateAvailable: true });
      const result = await updater.update();
      expect(registry.resolvedChannels).toEqual(["latest", "latest"]);
      expect(result).toMatchObject({ changed: true, channel: "latest", channelBefore: "next", current: { version: "1.1.0" } });
    });

    it("moves the computer to latest once its own version is promoted, installing nothing", async () => {
      const { updater, registry } = await onNext("1.0.0");
      await expect(updater.check()).resolves.toMatchObject({ availableVersion: "1.0.0", updateAvailable: true });
      const result = await updater.update();
      expect(result).toMatchObject({ changed: false, channel: "latest", channelBefore: "next", asked: { channel: "latest", version: "1.0.0" } });
      expect(registry.installedVersions).toEqual([]);
      // Then it is up to date: nothing more to update to.
      await expect(updater.check()).resolves.toMatchObject({ channel: "latest", updateAvailable: false });
    });

    it("keeps next when latest's newer version fails to install", async () => {
      const { updater } = await onNext("1.1.0", async installation => {
        if (installation.version === "1.1.0") throw new Error("health check failed");
        await assertPackageIdentity(installation);
      });
      await expect(updater.update()).rejects.toThrow("health check failed");
      await expect(updater.status()).resolves.toMatchObject({ channel: "next", current: { version: "1.0.0" } });
    });

    it("keeps a version latest has not reached, and its channel, never moving back", async () => {
      const { updater, registry } = await onNext("0.9.0");
      await expect(updater.check()).resolves.toMatchObject({ availableVersion: "0.9.0", updateAvailable: false });
      const result = await updater.update();
      expect(result).toMatchObject({ changed: false, channel: "next", asked: { channel: "latest", version: "0.9.0" }, current: { version: "1.0.0" } });
      expect(result.channelBefore).toBeUndefined();
      expect(registry.installedVersions).toEqual([]);
    });
  });

  it("keeps the active version unchanged when staged validation fails", async () => {
    const { home, packageRoot } = await fixture();
    const registry = new FakeRegistry("1.1.0");
    const updater = new ManagedUpdater({
      home,
      packageRoot,
      packageVersion: "1.0.0",
      registry,
      now: () => new Date("2026-09-01T12:00:00.000Z"),
      validateInstallation: async () => {
        throw new Error("health check failed");
      },
    });

    await expect(updater.update()).rejects.toThrow("health check failed");
    expect(await updater.status()).toMatchObject({
      current: { version: "1.0.0", packageRoot },
      lastCheckAt: "2026-09-01T12:00:00.000Z",
    });
  });

  // The loader's message for a missing engine gives the npm command that installs it into the Rerail's folder, but
  // for a Rerail an update staged, whose folder this updater removes as the check fails. The loader knows a staging
  // folder by its name alone (src/engine may not import from here): this holds the two to one name.
  it("stages a version in a folder the engine's loader gives no install command for, and removes it when the check fails", async () => {
    const { home, packageRoot } = await fixture();
    const updater = new ManagedUpdater({
      home,
      packageRoot,
      packageVersion: "1.0.0",
      registry: new FakeRegistry("1.1.0"),
      validateInstallation: async (staged) => {
        resolveNativeBindingPath(undefined, { packageRoot: staged.packageRoot, platform: "linux", architecture: "x64", musl: false });
      },
    });

    const failure = await updater.update().catch((error: unknown) => String(error));
    expect(failure).toContain("Rerail's engine for Linux on x64 is not installed");
    expect(failure).toContain("An update or set-up staged this Rerail, and removes its folder when it fails: run the update or set-up again");
    expect(failure).not.toContain("npm install --prefix");
    expect(await readdir(updater.versionsRoot)).toEqual([]);
  });

  it("keeps the active link and launcher intact when an update fails after staging", async () => {
    const { home, packageRoot } = await fixture();
    const registry = new FakeRegistry("1.0.0");
    const updater = new ManagedUpdater({
      home,
      packageRoot,
      packageVersion: "1.0.0",
      registry,
      validateInstallation: async (installation) => {
        await assertPackageIdentity(installation);
        if (installation.version === "1.1.0") throw new Error("staged runtime failed");
      },
    });
    const installed = await updater.install();
    const originalLauncher = await readFile(updater.launcherPath, "utf8");

    registry.availableVersion = "1.1.0";
    await expect(updater.update()).rejects.toThrow("staged runtime failed");
    const status = await updater.status();
    expect(status.current).toEqual(installed.current);
    expect(status.previous).toBeUndefined();
    expect(await readlink(updater.currentLink)).toBe(installed.current.packageRoot);
    expect(await readFile(updater.launcherPath, "utf8")).toBe(originalLauncher);
    expect(await readdir(updater.versionsRoot)).toEqual(["1.0.0"]);
  });

  it("repairs the current installation when no newer version exists", async () => {
    const { home, packageRoot } = await fixture();
    const registry = new FakeRegistry("1.0.0");
    const validated: string[] = [];
    const repaired: string[] = [];
    const updater = new ManagedUpdater({
      home,
      packageRoot,
      packageVersion: "1.0.0",
      registry,
      validateInstallation: async (installation) => {
        await assertPackageIdentity(installation);
        validated.push(installation.packageRoot);
        if (repaired.length === 0 && validated.length > 1) throw new Error("NODE_MODULE_VERSION 137");
      },
      repairInstallation: async (root) => {
        repaired.push(root);
        return { prefix: dirname(dirname(dirname(root))), rebuilt: true };
      },
    });
    await updater.install();
    const current = (await updater.status()).current;
    const installsBeforeUpdate = registry.installedVersions.length;

    const result = await updater.update();
    expect(result.changed).toBe(false);
    expect(repaired).toEqual([current.packageRoot]);
    expect(validated.filter(root => root === current.packageRoot)).toHaveLength(2);
    expect(registry.installedVersions).toHaveLength(installsBeforeUpdate);
  });

  it("stops a daemon running from the installation before rebuilding its SQLite binding in place", async () => {
    const { home, packageRoot } = await fixture();
    const steps: string[] = [];
    let installed = false;
    const updater = new ManagedUpdater({
      home,
      packageRoot,
      packageVersion: "1.0.0",
      registry: new FakeRegistry("1.0.0"),
      validateInstallation: async () => {
        if (installed && !steps.includes("repair")) throw new Error("NODE_MODULE_VERSION 137");
      },
      // Windows cannot overwrite the better_sqlite3.node a running daemon has loaded.
      stopDaemonUsing: async (root) => {
        steps.push(`stop ${root}`);
      },
      repairInstallation: async (root) => {
        steps.push("repair");
        return { prefix: dirname(dirname(dirname(root))), rebuilt: true };
      },
    });
    await updater.install();
    installed = true;
    const current = (await updater.status()).current;
    await updater.update();
    expect(steps).toEqual([`stop ${current.packageRoot}`, "repair"]);
  });

  it("puts back a current link an interrupted Windows swap left only as current.*.old", async () => {
    const { home, packageRoot } = await fixture();
    const target = join(home, "versions", "1.0.0");
    await mkdir(target, { recursive: true });
    // The swapping process is gone: it was killed between its two renames.
    const left = `current.${exitedPid()}.0b9d.old`;
    await symlink(target, join(home, left), "junction");
    const updater = new ManagedUpdater({ home, packageRoot, packageVersion: "1.0.0", registry: new FakeRegistry("1.0.0") });
    await updater.status();
    expect(await realpath(updater.currentLink)).toBe(await realpath(target));
    expect(existsSync(join(home, left))).toBe(false);
  });

  // Every CLI call looks for a missing `current`, unlocked. One that put the `.old` back while its swapper still ran
  // would leave a folder where the swapper renames its new link next, and fail the update.
  it("leaves current.*.old alone while the process that moved it aside still runs, even beside a dead one's", async () => {
    const { home, packageRoot } = await fixture();
    const target = join(home, "versions", "1.0.0");
    await mkdir(target, { recursive: true });
    const swapping = `current.${process.pid}.0b9d.old`;
    const abandoned = `current.${exitedPid()}.1c2e.old`;
    await symlink(target, join(home, abandoned), "junction");
    await symlink(target, join(home, swapping), "junction");
    const updater = new ManagedUpdater({ home, packageRoot, packageVersion: "1.0.0", registry: new FakeRegistry("1.0.0") });
    await updater.readState();
    expect(existsSync(updater.currentLink)).toBe(false);
    expect((await readdir(home)).filter(name => name.endsWith(".old")).sort()).toEqual([abandoned, swapping].sort());
  });

  it("surfaces an unrepairable current installation instead of reporting no update", async () => {
    const { home, packageRoot } = await fixture();
    const registry = new FakeRegistry("1.0.0");
    let installed = false;
    const updater = new ManagedUpdater({
      home,
      packageRoot,
      packageVersion: "1.0.0",
      registry,
      validateInstallation: async () => {
        if (installed) throw new Error("NODE_MODULE_VERSION 137");
      },
      repairInstallation: async () => {
        throw new Error("better-sqlite3 in /versions/1.0.0 cannot load under Node 25.2.1 (ABI 141) and npm rebuild did not fix it.");
      },
    });
    await updater.install();
    installed = true;

    const failed = updater.update();
    await expect(failed).rejects.toThrow("npm rebuild did not fix it");
    // The repair ran on the installed version itself, so the update does not say it changed nothing.
    await expect(failed).rejects.not.toThrow("Nothing was changed");
    expect((await updater.status()).lastCheckAt).toBeDefined();
  });

  it("rebuilds the SQLite binding of an installed version that fails validation, then validates again", async () => {
    const { home, packageRoot } = await fixture();
    const registry = new FakeRegistry("1.1.0");
    const validated: string[] = [];
    const repaired: string[] = [];
    const updater = new ManagedUpdater({
      home,
      packageRoot,
      packageVersion: "1.0.0",
      registry,
      validateInstallation: async (installation) => {
        await assertPackageIdentity(installation);
        validated.push(installation.version);
        if (installation.version === "1.1.0" && repaired.length === 0) throw new Error("NODE_MODULE_VERSION 137");
      },
      repairInstallation: async (root) => {
        repaired.push(root);
        return { prefix: join(home, "versions", "1.1.0"), rebuilt: true };
      },
    });
    await updater.install();
    await registry.installVersion("1.1.0", join(home, "versions", "1.1.0"));
    const installsBeforeUpdate = registry.installedVersions.length;

    const status = await updater.update();
    expect(status.current.version).toBe("1.1.0");
    expect(repaired).toEqual([join(home, "versions", "1.1.0", "node_modules", "@neralabs", "rerail")]);
    expect(validated.filter(version => version === "1.1.0")).toEqual(["1.1.0", "1.1.0"]);
    expect(registry.installedVersions).toHaveLength(installsBeforeUpdate);
  });

  it("surfaces the repair's own message when the binding cannot be rebuilt", async () => {
    const { home, packageRoot } = await fixture();
    const registry = new FakeRegistry("1.1.0");
    const updater = new ManagedUpdater({
      home,
      packageRoot,
      packageVersion: "1.0.0",
      registry,
      validateInstallation: async (installation) => {
        if (installation.version === "1.1.0") throw new Error("NODE_MODULE_VERSION 137");
      },
      repairInstallation: async () => {
        throw new Error("better-sqlite3 in /versions/1.1.0 cannot load under Node 25.2.1 (ABI 141) and npm rebuild did not fix it.");
      },
    });
    await updater.install();
    await registry.installVersion("1.1.0", join(home, "versions", "1.1.0"));

    await expect(updater.update()).rejects.toThrow("npm rebuild did not fix it");
    expect((await updater.status()).current.version).toBe("1.0.0");
  });

  it("keeps the original validation failure when the binding was not the problem", async () => {
    const { home, packageRoot } = await fixture();
    const registry = new FakeRegistry("1.1.0");
    const updater = new ManagedUpdater({
      home,
      packageRoot,
      packageVersion: "1.0.0",
      registry,
      validateInstallation: async (installation) => {
        if (installation.version === "1.1.0") throw new Error("health check failed");
      },
      repairInstallation: async (root) => ({ prefix: dirname(dirname(dirname(root))), rebuilt: false }),
    });
    await updater.install();
    await registry.installVersion("1.1.0", join(home, "versions", "1.1.0"));

    await expect(updater.update()).rejects.toThrow("health check failed");
  });

  it.each([
    ["the OS lock", {}],
    ["the folder lock, where its engine does not load", { lockEngine: noEngine }],
  ])("says another update is running while one holds %s, and runs once it lets go", async (_lock, engine) => {
    const { home, packageRoot } = await fixture();
    const registry = new FakeRegistry("1.1.0");
    registry.packageCapabilities.set("1.1.0", { personalRuleFiles: 1 });
    const updater = new ManagedUpdater({ home, packageRoot, packageVersion: "1.0.0", registry, validateInstallation: assertPackageIdentity, ...engine });
    const holding = Promise.withResolvers<void>();
    const mayEnd = Promise.withResolvers<void>();
    const running = new ManagedUpdater({
      home,
      packageRoot,
      packageVersion: "1.0.0",
      registry: { resolveVersion: async () => { holding.resolve(); await mayEnd.promise; return "1.0.0"; }, installVersion: async () => {} },
      validateInstallation: async () => {},
      ...engine,
    }).update();
    await holding.promise;

    await expect(updater.update()).rejects.toThrow("Another Rerail update is already running");
    expect(registry.installedVersions).toEqual([]);
    mayEnd.resolve();
    await running;
    await updater.update();
    expect(registry.installedVersions).toEqual(["1.1.0"]);
  });

  it("where its engine does not load, holds the folder lock while it runs and leaves none behind", async () => {
    const { home, packageRoot } = await fixture();
    const registry = new FakeRegistry("1.1.0");
    registry.packageCapabilities.set("1.1.0", { personalRuleFiles: 1 });
    const held: string[][] = [];
    const updater = new ManagedUpdater({
      home,
      packageRoot,
      packageVersion: "1.0.0",
      registry,
      lockEngine: noEngine,
      validateInstallation: async (installation) => {
        held.push(await readdir(join(home, "locks", "update-without-engine")));
        await assertPackageIdentity(installation);
      },
    });

    await updater.update();
    expect(held).toEqual([[expect.stringMatching(/^owner-[0-9a-f-]+\.json$/u)]]);
    expect(await readdir(join(home, "locks"))).toEqual([]);
  });

  it.each([
    ["no lease, as an update killed before it wrote one left it", undefined],
    ["an empty lease, as an update killed while it wrote one left it", ""],
  ])("runs past the update.lock folder with %s", async (_left, lease) => {
    const { home, packageRoot } = await fixture();
    await mkdir(join(home, "update.lock"), { recursive: true });
    if (lease !== undefined) await writeFile(join(home, "update.lock", "lease.json"), lease);
    const registry = new FakeRegistry("1.1.0");
    const updater = new ManagedUpdater({ home, packageRoot, packageVersion: "1.0.0", registry, validateInstallation: assertPackageIdentity });

    await updater.update();
    expect(registry.installedVersions).toEqual(["1.1.0"]);
  });
});

describe("updates racing for the lock of one killed while it held it", () => {
  it.each([
    ["the OS lock", ""],
    ["the folder lock, where their engine does not load", `lockEngine: () => { throw new Error("no engine"); },`],
  ])("take %s one at a time, and every other says another update is running", async (_lock, engine) => {
    const { home, packageRoot } = await fixture();
    const size = raceSize({ processes: 8, rounds: 4 });

    const race = await raceForLock({
      take: `import { ManagedUpdater } from ${JSON.stringify(sourceModule("src/setup/updater.ts"))};
const checked = new Error("checked for a newer version");
const take = async (inside, role) => {
  const updater = new ManagedUpdater({
    home: ${JSON.stringify(home)},
    packageRoot: ${JSON.stringify(packageRoot)},
    packageVersion: "1.0.0",
    // The racers' clock is an hour past the killed update's: its lock is as one killed long ago left it, whatever it records.
    now: () => new Date(Date.now() + (role === "racer" ? 60 * 60_000 : 0)),
    registry: { resolveVersion: async () => { await inside(); throw checked; }, installVersion: async () => {} },
    validateInstallation: async () => {},
    ${engine}
  });
  await updater.update().catch(error => { if (error.cause !== checked) throw error; });
};`,
      busy: /^Another Rerail update is already running/u,
      ...size,
    });

    expect(race).toMatchObject({ overlaps: 0, errors: [] });
    expect(race.ran).toBeGreaterThan(0);
    expect(race.ran + race.busy).toBe(size.processes * size.rounds);
  }, 600_000);
});

describe("ManagedUpdater.install (setup bootstrap)", () => {
  it("materializes the running version under versions/, links current, and writes the launcher", async () => {
    const { home, packageRoot } = await fixture();
    const registry = new FakeRegistry("1.0.0");
    const updater = new ManagedUpdater({
      home,
      packageRoot,
      packageVersion: "1.0.0",
      registry,
      validateInstallation: assertPackageIdentity,
    });

    const installed = await updater.install();
    expect(installed.changed).toBe(true);
    expect(installed.current).toEqual({
      version: "1.0.0",
      packageRoot: join(home, "versions", "1.0.0", "node_modules", "@neralabs", "rerail"),
    });
    // The npx cache / checkout it ran from is not recorded as the previous version.
    expect(installed.previous).toBeUndefined();
    expect(registry.installedVersions).toEqual(["1.0.0"]);

    expect(await readlink(updater.currentLink)).toBe(installed.current.packageRoot);
    const shim = await readFile(updater.launcherPath, "utf8");
    expect(shim).toBe(launcherShim(updater.currentLink, pinnedNodePath()));
    // The sh launcher's form. On Windows the launcher is the `rerail.cmd` batch file, whose form the managed launcher
    // shim tests check.
    if (process.platform !== "win32") {
      expect(shim.startsWith("#!/bin/sh\n")).toBe(true);
      expect(shim).toContain(`'${join(updater.currentLink, "dist", "cli", "cli.js")}'`);
      expect(shim).toContain(`NODE='${pinnedNodePath()}'`);
      expect((await stat(updater.launcherPath)).mode & 0o111).toBe(0o111);
    }

    // Re-running is a no-op: same root, nothing reinstalled, launcher untouched.
    const again = await updater.install();
    expect(again.changed).toBe(false);
    expect(registry.installedVersions).toEqual(["1.0.0"]);
    expect(await readlink(updater.currentLink)).toBe(installed.current.packageRoot);
  });

  it("re-pins a launcher that names another node, and writes none where no install did", async () => {
    const { home, packageRoot } = await fixture();
    const options = { home, packageRoot, packageVersion: "1.0.0", registry: new FakeRegistry("1.0.0"), validateInstallation: assertPackageIdentity };
    const fresh = new ManagedUpdater(options);
    expect(await fresh.refreshLauncher()).toBe(false);
    expect(existsSync(fresh.launcherPath)).toBe(false);

    const updater = new ManagedUpdater(options);
    await updater.install();
    await writeFile(updater.launcherPath, launcherShim(updater.currentLink, "/gone/node-v24/bin/node"));
    expect(await updater.refreshLauncher()).toBe(true);
    expect(await readFile(updater.launcherPath, "utf8")).toBe(launcherShim(updater.currentLink, pinnedNodePath()));
    expect(await updater.refreshLauncher()).toBe(false);
  });

  it("replaces a dangling Windows current junction", async () => {
    const { home, packageRoot } = await fixture();
    const updater = new ManagedUpdater({
      home,
      packageRoot,
      packageVersion: "1.0.0",
      platform: "win32",
      registry: new FakeRegistry("1.0.0"),
      validateInstallation: assertPackageIdentity,
    });
    await mkdir(home, { recursive: true });
    await symlink(join(home, "missing-version"), updater.currentLink, "junction");

    const installed = await updater.install();

    expect(await readlink(updater.currentLink)).toBe(installed.current.packageRoot);
    expect((await lstat(updater.currentLink)).isSymbolicLink()).toBe(true);
    // Git Bash runs `rerail` through the extensionless sh launcher; it never finds `rerail.cmd` without the extension.
    expect(await readFile(join(home, "bin", "rerail"), "utf8")).toBe(gitBashShim(updater.currentLink, pinnedNodePath()));
    expect(existsSync(updater.launcherPath)).toBe(true);
  });

  it("records the managed previous version and re-points current on update", async () => {
    const { home, packageRoot } = await fixture();
    const registry = new FakeRegistry("1.0.0");
    const updater = new ManagedUpdater({
      home,
      packageRoot,
      packageVersion: "1.0.0",
      registry,
      validateInstallation: assertPackageIdentity,
    });
    const first = await updater.install();

    registry.availableVersion = "1.1.0";
    const updated = await updater.update();
    expect(updated.previous).toEqual(first.current);
    expect(await readlink(updater.currentLink)).toBe(updated.current.packageRoot);

    // A later `setup` from a newer npx copy records the managed version it replaces.
    const newer = new ManagedUpdater({
      home,
      packageRoot,
      packageVersion: "1.2.0",
      registry,
      validateInstallation: assertPackageIdentity,
    });
    const bootstrapped = await newer.install();
    expect(bootstrapped.current.version).toBe("1.2.0");
    expect(bootstrapped.previous).toEqual(updated.current);
  });

  it("leaves no Rerail home behind when a first install fails validation", async () => {
    const { home, packageRoot } = await fixture();
    const registry = new FakeRegistry("1.0.0");
    const updater = new ManagedUpdater({
      home,
      packageRoot,
      packageVersion: "1.0.0",
      registry,
      validateInstallation: async () => {
        throw new Error("native health failed");
      },
    });
    await expect(updater.install()).rejects.toThrow("native health failed");
    // Set-up then says nothing was changed: not even an empty versions/ or Rerail home remains.
    expect(existsSync(home)).toBe(false);
  });

  it("keeps the update lock of one of two first installs into a fresh home when the other finds it held", async () => {
    const { home, packageRoot } = await fixture();
    const holds = Promise.withResolvers<void>();
    const mayEnd = Promise.withResolvers<void>();
    const installer = (validateInstallation: (installation: Installation) => Promise<void>) => new ManagedUpdater({
      home, packageRoot, packageVersion: "1.0.0", registry: new FakeRegistry("1.0.0"), validateInstallation,
    });
    const holding = async (installation: Installation): Promise<void> => {
      holds.resolve();
      await mayEnd.promise;
      await assertPackageIdentity(installation);
    };
    // Started together, both find no Rerail home; one takes the update lock and the other finds it held.
    const installs = [installer(holding).install(), installer(holding).install()];
    try {
      const lost = await Promise.race(installs.map(async install => await install.then(() => "ran", (error: unknown) => error)));
      expect(lost).toMatchObject({ message: "Another Rerail update is already running" });
      await holds.promise;
      // The loser's failure left the winner's lock alone: the lock file, and the record that names its holder.
      expect((await readdir(join(home, "locks"))).sort()).toEqual(["update.json", "update.lock"]);
      await expect(installer(assertPackageIdentity).install()).rejects.toThrow("Another Rerail update is already running");
    } finally {
      mayEnd.resolve();
    }
    const outcomes = await Promise.allSettled(installs);
    expect(outcomes.filter(outcome => outcome.status === "fulfilled")).toHaveLength(1);
  });

  it("removes only the empty versions/ it made when an install into an existing home fails", async () => {
    const { home, packageRoot } = await fixture();
    await mkdir(home);
    await writeFile(join(home, "keep.json"), "{}");
    const updater = new ManagedUpdater({
      home,
      packageRoot,
      packageVersion: "1.0.0",
      registry: new FakeRegistry("1.0.0"),
      validateInstallation: async () => {
        throw new Error("native health failed");
      },
    });
    await expect(updater.install()).rejects.toThrow("native health failed");
    expect(await readdir(home)).toEqual(["keep.json"]);
  });
});

interface NpmCall { args: readonly string[]; cwd: string | undefined; timeoutMs: number | undefined; projectConfig: boolean; env: NodeJS.ProcessEnv | undefined; userconfig: string | undefined }

/** The integrity of a package's tarball on the fake registry, and so the one core pins for it. */
const releasedIntegrity = (name: string): string => `sha512-${Buffer.from(name).toString("base64")}`;

/** What the fake npm's install does with a package the command names beside core: this machine's engine package. */
interface FakeInstall {
  /** The integrity npm records for the one it installed; none where it installs none. */
  installed?: (name: string) => string | undefined;
  /** The integrity core's `npm-shrinkwrap.json` pins for it; none where it pins none. */
  pinned?: (name: string) => string | undefined;
  /** npm's output where the install fails. */
  failure?: (specs: readonly string[]) => string;
  /** What `npm pack --dry-run --json` prints of the package's tarball: its SHA-512, and its SHA-1 in hex. */
  packed?: (name: string) => { integrity?: string; shasum?: string };
}

/** The SHA-1 of a package's tarball on the fake registry, as a lockfile holds it and as `npm pack` prints it. */
const releasedSha1 = (name: string): { integrity: string; shasum: string } => {
  const sha1 = createHash("sha1").update(name).digest();
  return { integrity: `sha1-${sha1.toString("base64")}`, shasum: sha1.toString("hex") };
};

/**
 * An npm whose registry has `@neralabs/rerail@1.1.0` at https://mirror.example/npm and whose `audit signatures`
 * does what `audit` does. Its install puts every package the command names into the prefix, and the core it installs
 * pins each of the others in its `npm-shrinkwrap.json`, as a released core pins its engine packages. As npm does, its
 * lockfile keys each package by the prefix's real path, relative to the prefix it was given: `node_modules/<name>`
 * only when no link leads to the prefix. It notes, per call, whether the folder it ran in had a project `.npmrc` or
 * `package.json`.
 */
function fakeNpm(audit: () => Promise<void>, install: FakeInstall = {}): { npm: NpmRunner; calls: NpmCall[] } {
  const { installed = releasedIntegrity, pinned = releasedIntegrity, failure, packed = name => ({ integrity: releasedIntegrity(name), shasum: releasedSha1(name).shasum }) } = install;
  const calls: NpmCall[] = [];
  const npm: NpmRunner = async (args, options = {}) => {
    const cwd = options.cwd ?? process.cwd();
    const userconfigPath = options.env?.npm_config_userconfig;
    calls.push({
      args, cwd: options.cwd, timeoutMs: options.timeoutMs, projectConfig: existsSync(join(cwd, ".npmrc")) || existsSync(join(cwd, "package.json")), env: options.env,
      userconfig: userconfigPath === undefined ? undefined : await readFile(userconfigPath, "utf8"),
    });
    if (args[0] === "view") return { stdout: JSON.stringify("1.1.0"), stderr: "" };
    if (args[0] === "audit") {
      await audit();
      return { stdout: "", stderr: "" };
    }
    const specs = args.filter(argument => /^@[^@]+@/u.test(argument));
    if (args[0] === "pack") return { stdout: JSON.stringify(specs.map(spec => ({ id: spec, ...packed(spec.slice(0, spec.lastIndexOf("@"))) }))), stderr: "" };
    if (failure !== undefined) throw new Error(`npm failed (1): ${failure(specs)}`);
    const prefix = args[args.indexOf("--prefix") + 1]!;
    const packageRoot = join(prefix, "node_modules", "@neralabs", "rerail");
    await mkdir(packageRoot, { recursive: true });
    await writeFile(join(packageRoot, "package.json"), JSON.stringify({ name: "@neralabs/rerail", version: "1.1.0" }));
    const located = relative(prefix, await realpath(prefix)).split(sep).filter(Boolean);
    const location = (name: string): string => [...located, "node_modules", name].join("/");
    const lockfile: Record<string, object> = { [location("@neralabs/rerail")]: { resolved: "https://mirror.example/npm/@neralabs/rerail/-/rerail-1.1.0.tgz" } };
    const shrinkwrap: Record<string, object> = {};
    for (const name of specs.map(spec => spec.slice(0, spec.lastIndexOf("@"))).filter(name => name !== "@neralabs/rerail")) {
      const [recorded, pin] = [installed(name), pinned(name)];
      if (recorded !== undefined) lockfile[location(name)] = { version: "1.1.0", integrity: recorded };
      if (pin !== undefined) shrinkwrap[`node_modules/${name}`] = { version: "1.1.0", integrity: pin, optional: true };
    }
    await writeFile(join(prefix, "node_modules", ".package-lock.json"), JSON.stringify({ packages: lockfile }));
    await writeFile(join(packageRoot, "npm-shrinkwrap.json"), JSON.stringify({ packages: shrinkwrap }));
    return { stdout: "", stderr: "" };
  };
  return { npm, calls };
}

async function updaterWith(npm: NpmRunner, validateInstallation: (installation: Installation) => Promise<void>): Promise<ManagedUpdater> {
  const { home, packageRoot } = await fixture();
  return new ManagedUpdater({ home, packageRoot, packageVersion: "1.0.0", registry: new NpmPackageRegistry(npm), validateInstallation });
}

describe("NpmPackageRegistry", () => {
  afterEach(() => {
    vi.restoreAllMocks();
  });

  it("installs without install scripts and asks the registry from a folder no repository configures", async () => {
    vi.spyOn(process.stderr, "write").mockImplementation(() => true);
    const { npm, calls } = fakeNpm(async () => {});
    const updater = await updaterWith(npm, async () => {});
    await expect(updater.update()).resolves.toMatchObject({ changed: true, current: { version: "1.1.0" } });

    const install = calls.find(call => call.args[0] === "install");
    expect(install?.args).toContain("--ignore-scripts");
    const views = calls.filter(call => call.args[0] === "view");
    expect(views.length).toBeGreaterThan(0);
    for (const view of views) {
      expect(view.cwd).toBeDefined();
      expect(view.cwd).not.toBe(process.cwd());
      expect(view.projectConfig).toBe(false);
    }
  });

  it("reports each step of an update as it starts, and gives every npm call a timeout", async () => {
    const { npm, calls } = fakeNpm(async () => {});
    const updater = await updaterWith(npm, async () => {});
    const steps: string[] = [];
    const progress: Progress = {
      step: async (label, run, stall) => {
        steps.push(stall === undefined ? label : `${label} (warns at ${stall.afterMs / 1_000} s)`);
        return await run();
      },
    };

    await expect(updater.update(undefined, progress)).resolves.toMatchObject({ changed: true, current: { version: "1.1.0" } });
    expect(steps).toEqual([
      "Checking npm for the newest Rerail on latest (warns at 30 s)",
      "Downloading @neralabs/rerail@1.1.0 from npm (warns at 180 s)",
      "Checking the registry signatures of @neralabs/rerail@1.1.0 (warns at 30 s)",
      "Checking that Rerail 1.1.0 starts (warns at 60 s)",
      "Switching to Rerail 1.1.0",
    ]);
    expect(calls.map(call => [call.args[0], call.timeoutMs])).toEqual([
      ["view", 180_000],
      ["view", 180_000],
      ["install", 1_200_000],
      ["audit", 180_000],
    ]);

    // Nothing newer: the active version is only checked again.
    steps.length = 0;
    await updater.update(undefined, progress);
    expect(steps).toEqual(["Checking npm for the newest Rerail on latest (warns at 30 s)", "Checking that Rerail 1.1.0 starts (warns at 60 s)"]);
  });

  it("installs with the person's npm settings but not allow-scripts, which npm 11 refuses for a --prefix install", async () => {
    vi.spyOn(process.stderr, "write").mockImplementation(() => true);
    const scratch = await mkdtemp(join(tmpdir(), "rerail-npmrc-"));
    temporaryDirectories.push(scratch);
    const npmrc = join(scratch, "npmrc");
    await writeFile(npmrc, "registry=https://mirror.example/npm/\nallow-scripts=@anthropic-ai/claude-code\n//mirror.example/npm/:_authToken=secret\nallow-scripts[]=esbuild\n");
    // npm, as `npx` runs Rerail, sets the lower-case name for its child; a person sets either.
    vi.stubEnv("NPM_CONFIG_USERCONFIG", npmrc);
    vi.stubEnv("npm_config_userconfig", npmrc);
    vi.stubEnv("npm_config_allow_scripts", "esbuild");
    try {
      const { npm, calls } = fakeNpm(async () => {});
      const updater = await updaterWith(npm, async () => {});
      await expect(updater.update()).resolves.toMatchObject({ changed: true, current: { version: "1.1.0" } });

      const prefixCalls = calls.filter(call => call.args.includes("--prefix"));
      expect(prefixCalls.map(call => call.args[0])).toEqual(["install", "audit"]);
      for (const call of prefixCalls) {
        expect(call.projectConfig).toBe(false);
        expect(call.userconfig).toBe("registry=https://mirror.example/npm/\n//mirror.example/npm/:_authToken=secret\n");
        expect(Object.keys(call.env ?? {}).filter(name => /allow[-_]scripts|^npm_config_userconfig$/iu.test(name))).toEqual(["npm_config_userconfig"]);
      }
    } finally {
      vi.unstubAllEnvs();
    }
  });

  it("says nothing was changed, and which version is still active, when npm cannot reach the registry (#557)", async () => {
    const { home, packageRoot } = await fixture();
    const unreachable = new Error("could not reach the npm registry (https://registry.npmjs.org, ECONNRESET): the connection was reset.");
    const registry = new FakeRegistry("1.0.0");
    const updater = new ManagedUpdater({ home, packageRoot, packageVersion: "1.0.0", registry, validateInstallation: assertPackageIdentity });
    await updater.install();
    registry.resolveVersion = async () => { throw unreachable; };

    const failed = updater.update();
    await expect(failed).rejects.toThrow(`${unreachable.message}\nNothing was changed; Rerail 1.0.0 is still active.`);
    await expect(failed).rejects.toHaveProperty("cause", unreachable);
    expect((await updater.status()).current.version).toBe("1.0.0");

    // A channel the person named is recorded though the update stopped: the line says so, not that nothing changed.
    const onNext = updater.update("next");
    await expect(onNext).rejects.toThrow(`${unreachable.message}\nRerail 1.0.0 is still active; updates now follow next.`);
    await expect(onNext).rejects.not.toThrow("Nothing was changed");
    expect((await updater.status()).channel).toBe("next");

    // Where the channel could not be recorded (a full disk, a read-only home), the line does not claim it was.
    vi.spyOn(updater as unknown as { writeState: () => Promise<void> }, "writeState").mockRejectedValueOnce(new Error("ENOSPC"));
    const unsaved = updater.update("latest");
    await expect(unsaved).rejects.toThrow(`${unreachable.message}\nNothing was changed; Rerail 1.0.0 is still active.`);
    expect((await updater.status()).channel).toBe("next");
  });

  it("says once that nothing changed, where the error already says nothing was installed", () => {
    expect(stoppedUpdateLine(new EngineRefusedError("npm could not install the engine. Nothing was installed."), "1.0.0")).toBe("Rerail 1.0.0 is still active.");
    // Only the error's type decides it, never its wording.
    expect(stoppedUpdateLine(new Error("npm failed. Nothing was installed."), "1.0.0")).toBe("Nothing was changed; Rerail 1.0.0 is still active.");
    expect(stoppedUpdateLine(new EngineRefusedError("npm could not install the engine. Nothing was installed."), "1.0.0", "next")).toBe("Rerail 1.0.0 is still active; updates now follow next.");
  });

  it("refuses the update before running any staged code when a signature does not verify", async () => {
    vi.spyOn(process.stderr, "write").mockImplementation(() => true);
    const { npm, calls } = fakeNpm(async () => {
      throw new Error("npm failed (1): 1 package has an invalid registry signature:\n\nevil@1.0.0 (https://registry.npmjs.org/)");
    });
    const validate = vi.fn(async (_installation: Installation) => {});
    const updater = await updaterWith(npm, validate);

    const failed = updater.update();
    await expect(failed).rejects.toThrow("invalid registry signature");
    await expect(failed).rejects.toThrow("\nNothing was changed; Rerail 1.0.0 is still active.");
    expect(calls.map(call => call.args[0])).toContain("audit");
    expect(validate).not.toHaveBeenCalled();
    expect((await updater.status()).current.version).toBe("1.0.0");
    expect(existsSync(join(updater.versionsRoot, "1.1.0"))).toBe(false);
    expect((await readdir(updater.versionsRoot)).filter(entry => entry.endsWith(".staging"))).toEqual([]);
  });

  it("installs with a warning naming the registry when that registry publishes no signing keys", async () => {
    const stderr = vi.spyOn(process.stderr, "write").mockImplementation(() => true);
    const { npm } = fakeNpm(async () => {
      throw new Error("npm failed (1): npm error found no dependencies to audit that were installed from a supported registry");
    });
    const validate = vi.fn(async (_installation: Installation) => {});
    const updater = await updaterWith(npm, validate);

    await expect(updater.update()).resolves.toMatchObject({ changed: true, current: { version: "1.1.0" } });
    expect(validate).toHaveBeenCalled();
    const written = stderr.mock.calls.map(([chunk]) => String(chunk)).join("");
    expect(written).toContain("warning: https://mirror.example/npm ");
  });
});

describe("NpmPackageRegistry: one engine per machine", () => {
  const [engineSpec] = machinePackageSpecs("1.1.0") as [string];
  const engine = engineSpec.slice(0, engineSpec.lastIndexOf("@"));

  afterEach(() => {
    vi.restoreAllMocks();
  });

  /** An update through an npm whose install does `install`; `validate` is the check that runs the staged version. */
  async function updateWith(install: FakeInstall): Promise<{ update: Promise<unknown>; updater: ManagedUpdater; calls: NpmCall[]; validate: ReturnType<typeof vi.fn> }> {
    vi.spyOn(process.stderr, "write").mockImplementation(() => true);
    const { npm, calls } = fakeNpm(async () => {}, install);
    const validate = vi.fn(async (_installation: Installation) => {});
    const updater = await updaterWith(npm, validate);
    return { update: updater.update(), updater, calls, validate };
  }

  /** Nothing of a refused install was run, checked for signatures or left on disk. */
  async function expectNothingStaged({ updater, calls, validate }: Awaited<ReturnType<typeof updateWith>>): Promise<void> {
    expect(validate).not.toHaveBeenCalled();
    expect(calls.map(call => call.args[0])).not.toContain("audit");
    expect((await updater.status()).current.version).toBe("1.0.0");
    expect(await readdir(updater.versionsRoot)).toEqual([]);
  }

  it("needs one package, the engine package of its system, at core's version", () => {
    expect(machinePackageSpecs("1.1.0")).toHaveLength(1);
    expect(engineSpec.endsWith(`-${nativePlatformSuffix()}@1.1.0`)).toBe(true);
    expect(machinePackageSpecs("1.2.0-next.1", "linux", "arm64", false)).toEqual([engineSpec.replace(`${nativePlatformSuffix()}@1.1.0`, "linux-arm64-gnu@1.2.0-next.1")]);
  });

  // npm would be asked for a package that was never published (E404), or refuse the glibc engine on musl
  // (EBADPLATFORM), and its message for either names the wrong cause: the install stops before npm runs.
  it.each<[string, NodeJS.Platform, string, boolean, string]>([
    ["an operating system", "freebsd", "x64", false, "Rerail has no engine for freebsd on x64: it runs on macOS, Windows, and Linux with glibc, each on arm64 or x64."],
    ["a processor", "win32", "ia32", false, "Rerail has no engine for Windows on ia32: it runs on macOS, Windows, and Linux with glibc, each on arm64 or x64."],
    ["a Linux on musl", "linux", "x64", true, "Rerail has no engine for Linux with musl (Alpine, for example): on Linux it needs glibc."],
  ])("names no package for %s Rerail has no engine for, and says so", (_what, platform, architecture, musl, message) => {
    expect(() => machinePackageSpecs("1.1.0", platform, architecture, musl)).toThrow(new Error(message));
  });

  // npm 11.6.2 and later install every system's engine from core's optional dependencies, and `optional=false` in a
  // person's npm settings none: named in the install, this machine's one is installed either way.
  it("names this machine's engine package in the install and leaves core's optional dependencies out", async () => {
    const run = await updateWith({});
    await expect(run.update).resolves.toMatchObject({ changed: true, current: { version: "1.1.0" } });
    const install = run.calls.find(call => call.args[0] === "install")!;
    const prefix = install.args[install.args.indexOf("--prefix") + 1]!;
    expect(install.args).toEqual(["install", "--prefix", prefix, "--ignore-scripts", "--omit=dev", "--omit=optional", "--no-audit", "--no-fund", engineSpec, "@neralabs/rerail@1.1.0"]);
    expect(run.validate).toHaveBeenCalled();
  });

  it("takes an installed engine whose integrity holds the digest core pins among others", async () => {
    const run = await updateWith({ installed: name => `sha1-b2xkZXI= ${releasedIntegrity(name)}` });
    await expect(run.update).resolves.toMatchObject({ changed: true });
  });

  // npm records the digests its registry's document gives. A registry that gives only a SHA-1 (`dist.shasum`, no
  // `dist.integrity`) serves the released tarball all the same, and npm hashes it from its cache.
  it("takes an engine npm recorded only a SHA-1 for once npm hashes its tarball to the SHA-512 core pins", async () => {
    const run = await updateWith({ installed: name => releasedSha1(name).integrity });
    await expect(run.update).resolves.toMatchObject({ changed: true, current: { version: "1.1.0" } });
    const pack = run.calls.find(call => call.args[0] === "pack")!;
    expect(pack.args).toEqual(["pack", engineSpec, "--dry-run", "--json", "--ignore-scripts"]);
    expect(pack.cwd).not.toBe(process.cwd());
    expect(pack.projectConfig).toBe(false);
    expect(pack.timeoutMs).toBe(1_200_000);
    expect(run.calls.map(call => call.args[0])).toEqual(["view", "view", "install", "pack", "audit"]);
  });

  it("refuses an engine npm recorded only a SHA-1 for when its tarball hashes to another SHA-512 than core pins", async () => {
    const run = await updateWith({ installed: name => releasedSha1(name).integrity, packed: name => ({ integrity: "sha512-b3RoZXIgYnl0ZXM=", shasum: releasedSha1(name).shasum }) });
    await expect(run.update).rejects.toThrow(
      `The ${engineSpec} npm installed is not the one @neralabs/rerail@1.1.0 was released with: its integrity is sha512-b3RoZXIgYnl0ZXM=, and @neralabs/rerail@1.1.0 pins ${releasedIntegrity(engine)}.`,
    );
    await expectNothingStaged(run);
  });

  it.each<[string, (name: string) => { integrity?: string; shasum?: string }, string]>([
    ["hashes another tarball than the one it installed", name => ({ integrity: releasedIntegrity(name), shasum: releasedSha1("another tarball").shasum }), `npm pack read a tarball whose SHA-1 is ${releasedSha1("another tarball").integrity}, which is not the only digest npm recorded`],
    ["prints no SHA-512", name => ({ shasum: releasedSha1(name).shasum }), `npm pack printed no SHA-512 and SHA-1 for ${engineSpec}`],
  ])("refuses an engine npm recorded only a SHA-1 for when npm %s: unchecked is not checked", async (_what, packed, why) => {
    const run = await updateWith({ installed: name => releasedSha1(name).integrity, packed });
    await expect(run.update).rejects.toThrow(
      `npm recorded no SHA-512 for the ${engineSpec} it installed (its integrity is ${releasedSha1(engine).integrity}), and its tarball could not be hashed to check it against the one @neralabs/rerail@1.1.0 pins: ${why}. Nothing of it was run.`,
    );
    await expectNothingStaged(run);
  });

  // npm takes a download that matches any one digest of the strongest algorithm it recorded, so with a second one it
  // can install another tarball than the one core pins, or than the one npm pack hashes.
  it("refuses an engine npm recorded a second SHA-512 for, though one is the digest core pins", async () => {
    const run = await updateWith({ installed: name => `${releasedIntegrity(name)} sha512-b3RoZXIgYnl0ZXM=` });
    await expect(run.update).rejects.toThrow(
      `npm recorded more than one SHA-512 for the ${engineSpec} it installed (its integrity is ${releasedIntegrity(engine)} sha512-b3RoZXIgYnl0ZXM=) and takes a file that matches any of them, so the file it installed cannot be held to the one @neralabs/rerail@1.1.0 pins, ${releasedIntegrity(engine)}. Nothing of it was run.`,
    );
    await expectNothingStaged(run);
  });

  it("refuses an engine npm recorded a second SHA-1 for, though npm hashes one of them to the SHA-512 core pins", async () => {
    const recorded = (name: string): string => `${releasedSha1(name).integrity} ${releasedSha1("another tarball").integrity}`;
    const run = await updateWith({ installed: recorded });
    await expect(run.update).rejects.toThrow(
      `npm recorded no SHA-512 for the ${engineSpec} it installed (its integrity is ${recorded(engine)}), and its tarball could not be hashed to check it against the one @neralabs/rerail@1.1.0 pins: npm pack read a tarball whose SHA-1 is ${releasedSha1(engine).integrity}, which is not the only digest npm recorded. Nothing of it was run.`,
    );
    await expectNothingStaged(run);
  });

  it("refuses the install before running any of it when the engine npm installed is not the one core pins", async () => {
    const run = await updateWith({ installed: () => "sha512-b3RoZXIgYnl0ZXM=" });
    await expect(run.update).rejects.toThrow(
      `The ${engineSpec} npm installed is not the one @neralabs/rerail@1.1.0 was released with: its integrity is sha512-b3RoZXIgYnl0ZXM=, and @neralabs/rerail@1.1.0 pins ${releasedIntegrity(engine)}.`,
    );
    await expectNothingStaged(run);
  });

  it("refuses the install when npm installed core without the engine package", async () => {
    const run = await updateWith({ installed: () => undefined });
    await expect(run.update).rejects.toThrow(`npm installed @neralabs/rerail@1.1.0 without ${engineSpec}, its engine on this system.`);
    await expectNothingStaged(run);
  });

  it("installs into a Rerail home reached through a link, where npm's lockfile keys each package by the real path", async () => {
    vi.spyOn(process.stderr, "write").mockImplementation(() => true);
    const { home, packageRoot } = await fixture();
    const realHome = `${home}-real`;
    await mkdir(realHome);
    linkFolder(realHome, home);
    const updater = new ManagedUpdater({ home, packageRoot, packageVersion: "1.0.0", registry: new NpmPackageRegistry(fakeNpm(async () => {}).npm), validateInstallation: async () => {} });

    await expect(updater.update()).resolves.toMatchObject({ changed: true, current: { version: "1.1.0" } });
    expect(existsSync(join(realHome, "versions", "1.1.0", "node_modules", "@neralabs", "rerail", "package.json"))).toBe(true);
  });

  it("refuses the install when core pins no integrity for the engine package", async () => {
    const run = await updateWith({ pinned: () => undefined });
    await expect(run.update).rejects.toThrow(`@neralabs/rerail@1.1.0 pins no ${engine} in its npm-shrinkwrap.json`);
    await expectNothingStaged(run);
  });

  it.each([
    ["a version of the engine package", "ETARGET", (spec: string) => `npm error code ETARGET\nnpm error notarget No matching version found for ${spec}.\nnpm error notarget In most cases you or one of your dependencies are requesting a package version that doesn't exist.`, ""],
    ["the engine package", "E404", (spec: string) => `npm error code E404\nnpm error 404 Not Found - GET https://mirror.example/npm/${spec.slice(0, spec.lastIndexOf("@")).replace("/", "%2f")} - not found\nnpm error 404\nnpm error 404  The requested resource '${spec}' could not be found or you do not have permission to access it.`, " (https://mirror.example)"],
  ])("says the registry lacks the engine where npm finds no %s", async (_what, code, output, registry) => {
    const run = await updateWith({ failure: ([spec]) => output(spec!) });
    await expect(run.update).rejects.toThrow(new Error(
      `npm could not install ${engineSpec}, the engine @neralabs/rerail@1.1.0 runs on here (${code}): the registry npm installs from${registry} does not have it. ` +
      `A mirror, proxy or allowlist must carry ${engine} as well as @neralabs/rerail: check the registry in your npm configuration. Nothing was installed.\n` +
      "Rerail 1.0.0 is still active.",
    ));
    await expectNothingStaged(run);
  });

  // Rerail's Node chooses the engine package, and the npm on PATH judges its platform under the Node it runs on.
  it("says npm takes the engine package for another system's where it refuses its platform", async () => {
    const run = await updateWith({ failure: ([spec]) => `npm error code EBADPLATFORM\nnpm error notsup Unsupported platform for ${spec}: wanted {"os":"darwin","cpu":"arm64"} (current: {"os":"darwin","cpu":"x64"})` });
    await expect(run.update).rejects.toThrow(`npm could not install ${engineSpec}, the engine @neralabs/rerail@1.1.0 runs on here (EBADPLATFORM): npm takes it for another system's engine. It does where the npm on PATH runs on a Node built for another processor than the Node Rerail runs on (${process.execPath}, ${process.arch}): put that Node first on PATH and run this again. Nothing was installed.`);
  });

  it("leaves npm's own error as it is where npm fails over another package", async () => {
    const run = await updateWith({ failure: () => "npm error code E404\nnpm error 404  The requested resource 'hono@4.13.14' could not be found or you do not have permission to access it." });
    await expect(run.update).rejects.toThrow("npm failed (1): npm error code E404\nnpm error 404  The requested resource 'hono@4.13.14'");
  });
});

/**
 * A staged package that passes the identity, engine and CLI checks, with `eventStream` as its
 * `dist/harness/event-stream.js`. The CLI answers `state` with `never` and accepts `start`.
 */
async function candidate(eventStream: readonly string[]): Promise<Installation> {
  const root = await mkdtemp(join(tmpdir(), "rerail-candidate-"));
  temporaryDirectories.push(root);
  const dist = join(root, "dist");
  await mkdir(join(dist, "cli"), { recursive: true });
  await mkdir(join(dist, "harness"), { recursive: true });
  await writeFile(join(root, "package.json"), JSON.stringify({ name: "@neralabs/rerail", version: "2.0.0", type: "module" }));
  await writeFile(join(dist, "index.js"), "export function nativeHealth() { return { ok: true }; }\n");
  await writeFile(join(dist, "cli", "cli.js"), 'if (process.argv[2] === "state") process.stdout.write("never\\n");\n');
  await writeFile(join(dist, "harness", "event-stream.js"), [
    'import { mkdirSync, readFileSync } from "node:fs";',
    'import { join } from "node:path";',
    'const [preface, request] = readFileSync(0, "utf8").trimEnd().split("\\n");',
    ...eventStream,
    "",
  ].join("\n"));
  return { version: "2.0.0", packageRoot: root };
}

describe("validateManagedInstallation", () => {
  // A build that speaks another event protocol rejects this build's preface with an error frame and exits 0. It is
  // refused for that reply even when it opened a session, so the update never activates it.
  it("refuses a candidate whose event stream rejects this build's preface", async () => {
    const installation = await candidate([
      'mkdirSync(join(process.env.RERAIL_STORAGE_ROOT, "session"), { recursive: true });',
      'if (preface !== "EARLIER-EVENTS/1") {',
      '  process.stdout.write(JSON.stringify({ eventId: null, error: { code: "unsupported-version", message: "Expected EARLIER-EVENTS/1" } }) + "\\n");',
      "  process.exit(0);",
      "}",
    ]);
    await expect(validateManagedInstallation(installation)).rejects.toThrow("Installed event stream returned an invalid health response");
  });

  it("refuses a candidate whose event stream answers without opening a session", async () => {
    const installation = await candidate([
      'process.stdout.write(JSON.stringify({ eventId: JSON.parse(request).event.eventId, deliveries: [] }) + "\\n");',
    ]);
    await expect(validateManagedInstallation(installation)).rejects.toThrow("Installed event stream answered without opening a session");
  });

  it("accepts a candidate whose event stream opens a session and answers the health event", async () => {
    const installation = await candidate([
      'mkdirSync(join(process.env.RERAIL_STORAGE_ROOT, "session"), { recursive: true });',
      'process.stdout.write(JSON.stringify({ eventId: JSON.parse(request).event.eventId, deliveries: [] }) + "\\n");',
    ]);
    await expect(validateManagedInstallation(installation)).resolves.toBeUndefined();
  });
});
