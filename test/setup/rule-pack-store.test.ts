import { cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, utimesSync, writeFileSync } from "node:fs";
import { rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { basename, dirname, join } from "node:path";
import semver from "semver";
import { afterEach, describe, expect, it, vi } from "vitest";
import { installedPackRefreshPending, loadRuleCatalog, RERAIL_PACK_CORE_FLOOR } from "../../src/engine/index.js";
import { CommandTimeoutError, KILL_GRACE_MS, type NpmRunner, type Progress } from "../../src/runtime/index.js";
import {
  addPackSpecs,
  discoverPacks,
  installedPackagesOf,
  installedPackVersion,
  installPackVersions,
  newerPackVersions,
  npmPackStore,
  PACK_DISCOVERY_FETCH_TIMEOUT_MS,
  PACK_DISCOVERY_PROBE_TIMEOUT_MS,
  PACK_INSTALL_TIMEOUT_MS,
  packsLeftOutByCore,
  parsePackVersions,
  updatePacks,
  type PackStore,
  type PackVersion,
} from "../../src/setup/index.js";
import { PACKS_NPM_WAIT_MS } from "../../src/setup/packs-lock.js";
import { directoryPackStore } from "../support/directory-pack-store.js";
import { installPackDirectory, linkingPackStore, thirdPartyPack, uninstallPack } from "../support/installed-packs.js";
import { fixturesPath, repositoryPath } from "../support/oracles.js";
import { holdRemovals } from "../support/platform/held-removal.js";
import { removeFolderSync } from "../support/platform/remove-folder.js";

// Spied on so a test can make Windows hold a run's staging folder for a moment.
vi.mock("node:fs/promises", { spy: true });
const { rm: actualRm } = await vi.importActual<typeof import("node:fs/promises")>("node:fs/promises");
// Spied on so a test can hold the file clock still (holdFileClockStill); every other test writes through the real one.
vi.mock("node:fs", { spy: true });
const { writeFileSync: actualWriteFileSync } = await vi.importActual<typeof import("node:fs")>("node:fs");

const homes: string[] = [];
afterEach(() => {
  vi.mocked(rm).mockReset();
  vi.mocked(writeFileSync).mockReset();
  for (const home of homes.splice(0)) removeFolderSync(home);
});

function temporaryHome(): string {
  const home = mkdtempSync(join(tmpdir(), "rerail-pack-store-"));
  homes.push(home);
  return home;
}

/** A fake npm that records each call's arguments and timeout, and fails a call whose package spec `fail` has an error for. */
function fakeNpm(fail: (spec: string, args: readonly string[]) => string | Error | undefined = () => undefined): {
  npm: NpmRunner;
  calls: string[][];
  timeouts: (number | undefined)[];
} {
  const calls: string[][] = [];
  const timeouts: (number | undefined)[] = [];
  const npm: NpmRunner = async (args, options = {}) => {
    calls.push([...args]);
    timeouts.push(options.timeoutMs);
    const spec = args[0] === "view" ? args[1]! : args.at(-1)!;
    const reason = fail(spec, args);
    if (reason instanceof Error) throw reason;
    if (reason !== undefined) throw new Error(reason);
    return { stdout: "", stderr: "" };
  };
  return { npm, calls, timeouts };
}

/** The `install` calls recorded by `fakeNpm`, excluding the leading `view` reachability probe. */
const installCallsOf = (calls: readonly string[][]): string[][] => calls.filter(args => args[0] === "install");

/** Rerail's own typescript pack at `version`. */
const typescriptAt = (version: string): PackVersion => ({ packageName: "@neralabs/rerail-pack-typescript", id: "typescript", version });

/** The value of `--prefix` in one npm call. */
const prefixOf = (args: readonly string[]): string => args[args.indexOf("--prefix") + 1]!;
/** What follows `--`: the specs npm reads as packages, never as options. */
const specsOf = (args: readonly string[]): string[] => args.slice(args.indexOf("--") + 1);
/** Installs here are checked as the catalog checks them, compiling every rule of the TypeScript pack: slow under load. */
const COMPILING_TIMEOUT_MS = 180_000;

describe("npmPackStore", () => {
  it("fetches each pack under the tag into a staging folder of the run's own, without running install scripts, and removes it on release", async () => {
    const home = temporaryHome();
    const { npm, calls, timeouts } = fakeNpm();

    const fetch = await npmPackStore(home, npm).fetch(["typescript", "complexity"], "latest");

    expect(fetch.problems).toEqual([]);
    expect(calls[0]![0]).toBe("view");
    expect(calls[0]).toEqual(expect.arrayContaining(["--no-update-notifier", `--fetch-timeout=${PACK_DISCOVERY_FETCH_TIMEOUT_MS}`]));
    expect(timeouts[0]).toBe(PACK_DISCOVERY_PROBE_TIMEOUT_MS);
    const installs = installCallsOf(calls);
    const run = dirname(prefixOf(installs[0]!));
    expect(dirname(run)).toBe(join(home, "packs", "staging"));
    expect(fetch.fetched).toEqual([
      { id: "typescript", directory: join(run, "typescript", "node_modules", "@neralabs", "rerail-pack-typescript") },
      { id: "complexity", directory: join(run, "complexity", "node_modules", "@neralabs", "rerail-pack-complexity") },
    ]);
    // The installs run at once, and each reaches npm after its own setup, so they may call it in either order.
    expect(installs.map(prefixOf).sort()).toEqual([join(run, "complexity"), join(run, "typescript")]);
    for (const args of installs) {
      const id = basename(prefixOf(args));
      expect(args[0]).toBe("install");
      expect(args).toEqual(expect.arrayContaining(["--ignore-scripts", "--no-update-notifier", `--fetch-timeout=${PACK_DISCOVERY_FETCH_TIMEOUT_MS}`]));
      expect(specsOf(args)).toEqual([`@neralabs/rerail-pack-${id}@latest`]);
    }
    expect(timeouts.slice(1)).toEqual([PACK_INSTALL_TIMEOUT_MS, PACK_INSTALL_TIMEOUT_MS]);
    expect(existsSync(run)).toBe(true);
    await fetch.release();
    expect(existsSync(run)).toBe(false);
  });

  it("removes the run's staging folder on release while Windows holds a file in it for a moment", async () => {
    const { npm, calls } = fakeNpm();
    const fetch = await npmPackStore(temporaryHome(), npm).fetch(["typescript"], "latest");
    const run = dirname(prefixOf(installCallsOf(calls)[0]!));
    const refused = holdRemovals(vi.mocked(rm), actualRm, 2, path => path === run);

    await fetch.release();

    expect(refused).toEqual([run, run]);
    expect(existsSync(run)).toBe(false);
  });

  it("gives two fetches at once separate staging folders", async () => {
    const home = temporaryHome();
    const { npm, calls } = fakeNpm();
    const store = npmPackStore(home, npm);

    await Promise.all([store.fetch(["typescript"], "latest"), store.fetch(["typescript"], "latest")]);

    expect(new Set(installCallsOf(calls).map(prefixOf)).size).toBe(2);
  });

  it("fetches a pack again under next when the tag has no version of it", async () => {
    const home = temporaryHome();
    const { npm, calls } = fakeNpm(spec => spec === "@neralabs/rerail-pack-typescript@latest"
      ? "npm error code ETARGET\nnpm error notarget No matching version found for @neralabs/rerail-pack-typescript@latest."
      : undefined);

    const { fetched, problems } = await npmPackStore(home, npm).fetch(["typescript"], "latest");

    expect(problems).toEqual([]);
    expect(fetched.map(pack => pack.id)).toEqual(["typescript"]);
    const installs = installCallsOf(calls);
    expect(installs.map(args => args.at(-1))).toEqual(["@neralabs/rerail-pack-typescript@latest", "@neralabs/rerail-pack-typescript@next"]);
    expect(prefixOf(installs[1]!)).toBe(prefixOf(installs[0]!));
  });

  it("reports a pack npm cannot find as a problem of that pack and still fetches the others", async () => {
    const notFound = "npm error code E404\nnpm error 404 Not Found - GET https://registry.npmjs.org/@neralabs%2frerail-pack-gone";
    const { npm, calls } = fakeNpm(spec => spec.startsWith("@neralabs/rerail-pack-gone@") ? notFound : undefined);

    // Put the missing pack first to prove a 404 on the reachability probe still fetches every other pack.
    const { fetched, problems } = await npmPackStore(temporaryHome(), npm).fetch(["gone", "typescript", "complexity"], "latest");

    expect(fetched.map(pack => pack.id)).toEqual(["typescript", "complexity"]);
    expect(problems).toEqual([{ packageName: "@neralabs/rerail-pack-gone", reason: "npm cannot read @neralabs/rerail-pack-gone: it is not published, or the registry or token in ~/.npmrc refuses it" }]);
    // A 404 is not a missing version under the tag, so it is not fetched again under next.
    expect(installCallsOf(calls).filter(args => args.at(-1)!.startsWith("@neralabs/rerail-pack-gone@"))).toHaveLength(1);
  });

  it.each([
    {
      name: "connection refused",
      failure: "npm error code ECONNREFUSED\nnpm error syscall connect\nnpm error FetchError: request to https://registry.npmjs.org/ failed",
      expected: "could not reach the npm registry (https://registry.npmjs.org, ECONNREFUSED): nothing accepted the connection: a local proxy or registry may be down, or the registry address (`npm config get registry`) is wrong. `npm ping` checks that npm can reach the registry.",
    },
    {
      name: "network timeout naming the registry",
      failure: "npm error code FETCH_ERROR\nnpm error network timeout at: http://127.0.0.1:43210/@neralabs%2frerail-pack-typescript",
      expected: "could not reach the npm registry (http://127.0.0.1:43210, timed out): the registry accepted the connection and never answered. This is usually a passing network problem: try again; if it keeps failing, a VPN, proxy or firewall may be cutting the connection. `npm ping` checks that npm can reach the registry.",
    },
    {
      name: "child-process timeout",
      failure: new CommandTimeoutError("npm view", PACK_DISCOVERY_PROBE_TIMEOUT_MS),
      expected: "npm view did not finish within 35 s and was stopped",
    },
    {
      name: "unauthorized registry",
      failure: "npm error code E401\nnpm error 401 Unauthorized - GET https://registry.npmjs.org/@neralabs%2frerail-pack-typescript",
      expected: "401 Unauthorized - GET https://registry.npmjs.org/@neralabs%2frerail-pack-typescript",
    },
  ])("short-circuits without spawning per-pack installs or touching staging on $name", async ({ failure, expected }) => {
    const home = temporaryHome();
    const { npm, calls } = fakeNpm(() => failure);

    const { fetched, problems } = await npmPackStore(home, npm).fetch(["typescript", "complexity"], "latest");

    expect(fetched).toEqual([]);
    expect(problems).toEqual([
      { packageName: "@neralabs/rerail-pack-typescript", reason: expected },
      { packageName: "@neralabs/rerail-pack-complexity", reason: expected },
    ]);
    expect(calls).toHaveLength(1);
    expect(calls[0]![0]).toBe("view");
    expect(existsSync(join(home, "packs", "staging"))).toBe(false);
  });

  it("reports a per-pack timeout as that pack's problem while still returning the other fetched packs", async () => {
    const { npm } = fakeNpm((spec, args) =>
      args[0] === "install" && spec.startsWith("@neralabs/rerail-pack-slow@")
        ? new CommandTimeoutError("npm install", PACK_INSTALL_TIMEOUT_MS, "npm http fetch GET attempt 2 failed")
        : undefined);

    const { fetched, problems } = await npmPackStore(temporaryHome(), npm).fetch(["typescript", "slow"], "latest");

    expect(fetched.map(pack => pack.id)).toEqual(["typescript"]);
    expect(problems).toEqual([{
      packageName: "@neralabs/rerail-pack-slow",
      reason: "npm install did not finish within 1 min 20 s and was stopped (its last output: npm http fetch GET attempt 2 failed)",
    }]);
  });

  it("removes a staging folder a run left long ago, and keeps one another run may be using", async () => {
    const home = temporaryHome();
    const { npm, calls } = fakeNpm();
    const store = npmPackStore(home, npm);
    await store.fetch(["typescript"], "latest");
    await store.fetch(["typescript"], "latest");
    // Each run's folder holds one prefix per pack; neither was released.
    const [abandoned, current] = installCallsOf(calls).map(args => dirname(prefixOf(args)));
    const twoHoursAgo = new Date(Date.now() - 2 * 60 * 60 * 1000);
    utimesSync(abandoned!, twoHoursAgo, twoHoursAgo);

    await store.fetch(["typescript"], "latest");

    expect(existsSync(abandoned!)).toBe(false);
    expect(existsSync(current!)).toBe(true);
  });

  it("installs exact versions into the Rerail home's packs from npm's cache when asked to, after `--`", async () => {
    const home = temporaryHome();
    const { npm, calls } = fakeNpm();

    await npmPackStore(home, npm).install(["@neralabs/rerail-pack-typescript@0.1.1", "@neralabs/rerail-pack-complexity@0.1.2-next.0"], { preferOffline: true });

    const [args] = calls;
    expect(prefixOf(args!)).toBe(join(home, "packs"));
    expect(args).toEqual(expect.arrayContaining(["--save-exact", "--ignore-scripts"]));
    expect(args).toContain("--prefer-offline");
    expect(specsOf(args!)).toEqual(["@neralabs/rerail-pack-typescript@0.1.1", "@neralabs/rerail-pack-complexity@0.1.2-next.0"]);
  });

  it("asks the registry for an exact version unless told to prefer the cache, which may list an older set of versions", async () => {
    const { npm, calls } = fakeNpm();

    await npmPackStore(temporaryHome(), npm).install(["@neralabs/rerail-pack-typescript@0.1.1"]);

    expect(calls[0]).not.toContain("--prefer-offline");
  });

  it("asks the registry when npm's cached listing has no such version, once", async () => {
    const { npm, calls } = fakeNpm();
    const offlineMisses: NpmRunner = async (args, options) => {
      if (args.includes("--prefer-offline")) {
        calls.push([...args]);
        throw new Error("npm error code ETARGET\nnpm error notarget No matching version found for @neralabs/rerail-pack-typescript@0.1.9.");
      }
      return await npm(args, options);
    };

    await npmPackStore(temporaryHome(), offlineMisses).install(["@neralabs/rerail-pack-typescript@0.1.9"], { preferOffline: true });

    expect(calls.map(args => args.includes("--prefer-offline"))).toEqual([true, false]);
  });

  it("does not ask again when the cache-first install fails for another reason", async () => {
    const { npm, calls } = fakeNpm(() => "npm error code E404\nnpm error 404 Not Found");

    await expect(npmPackStore(temporaryHome(), npm).install(["@neralabs/rerail-pack-typescript@0.1.9"], { preferOffline: true })).rejects.toThrow(/E404/u);

    expect(calls).toHaveLength(1);
  });

  it("asks the registry when a spec names a tag or range rather than a version, even when told to prefer the cache", async () => {
    const { npm, calls } = fakeNpm();

    await npmPackStore(temporaryHome(), npm).install(["@neralabs/rerail-pack-typescript@latest"], { preferOffline: true });

    expect(calls[0]).not.toContain("--prefer-offline");
  });

  it("stops an install, and the install and removal that put it back, within the packs lock's wait", async () => {
    const timeouts: (number | undefined)[] = [];
    const npm: NpmRunner = async (_args, options) => {
      timeouts.push(options?.timeoutMs);
      return { stdout: "", stderr: "" };
    };
    const store = npmPackStore(temporaryHome(), npm);

    await store.install(["@neralabs/rerail-pack-typescript@0.1.1"]);
    await store.remove(["@neralabs/rerail-pack-typescript"]);

    expect(timeouts).toHaveLength(2);
    const [install, remove] = timeouts.map(timeout => {
      expect(timeout).toBeDefined();
      return timeout! + KILL_GRACE_MS;
    });
    // The lock is held through a stopped install and its put-back: an install, then a removal.
    expect(install! * 2 + remove!).toBeLessThan(PACKS_NPM_WAIT_MS);
  });
});

/**
 * A store that installs `@neralabs/rerail-pack-typescript@<version>` by linking a copy of this repository's
 * typescript pack at that version, whose core range is `ranges[version]`.
 */
function copiesStore(home: string, ranges: Record<string, string>): PackStore & { installs: string[][]; offline: boolean[]; removes: string[][] } {
  const installs: string[][] = [];
  const offline: boolean[] = [];
  const removes: string[][] = [];
  return {
    home,
    installs,
    offline,
    removes,
    fetch: async () => ({ fetched: [], problems: [], release: async () => {} }),
    async install(specs, options) {
      installs.push([...specs]);
      offline.push(options?.preferOffline === true);
      for (const spec of specs) {
        const version = spec.slice(spec.lastIndexOf("@") + 1);
        // A restore names the folder npm recorded (`…@file:<copy>`); any other spec is a version to copy the pack at.
        const copy = version.startsWith("file:") ? version.slice("file:".length) : join(home, "copies", version);
        if (!existsSync(copy)) {
          cpSync(repositoryPath("packs", "typescript"), copy, { recursive: true, filter: source => !source.includes("upstream") });
          const manifest = JSON.parse(readFileSync(join(copy, "package.json"), "utf8")) as Record<string, unknown>;
          writeFileSync(join(copy, "package.json"), JSON.stringify({ ...manifest, version, peerDependencies: { "@neralabs/rerail": ranges[version] } }));
        }
        installPackDirectory(copy, "typescript", home);
      }
    },
    async remove(packageNames) {
      removes.push([...packageNames]);
      for (const packageName of packageNames) uninstallPack(packageName, home);
    },
  };
}

/** The core range Rerail's own packs declare from 0.3.0 on: this core loads them. */
const FITS = `>=${RERAIL_PACK_CORE_FLOOR}-0`;
/** A core range Rerail's own packs declared before 0.3.0: it fits the pre-0.3.0 cores the registry checks below name. */
const FITS_BEFORE_0_3 = ">=0.1.0-0";
const VALID = fixturesPath("packs", "valid");

describe("installPackVersions", { timeout: COMPILING_TIMEOUT_MS }, () => {
  it("puts the installed version back as npm recorded it when the one named installs but its core range leaves it out, and says why", async () => {
    const home = temporaryHome();
    const store = copiesStore(home, { "0.1.1": FITS, "9.0.0": ">=9.0.0" });
    expect(await installPackVersions([typescriptAt("0.1.1")], store)).toBeUndefined();

    const problem = await installPackVersions([typescriptAt("9.0.0")], store);

    expect(problem).toMatch(/^@neralabs\/rerail-pack-typescript@9\.0\.0 cannot be used: .*>=9\.0\.0.*\. Nothing was changed\.$/u);
    expect(store.installs.at(-1)).toEqual([`@neralabs/rerail-pack-typescript@file:${join(home, "copies", "0.1.1")}`]);
    expect(loadRuleCatalog(home).packs.get("typescript")?.version).toBe("0.1.1");
    // Discovery has just fetched the versions an answer names, so they install from npm's cache; the put-back asks.
    expect(store.offline).toEqual([true, true, false]);
  });

  it("removes a pack it installed that is left out, when none was installed before", async () => {
    const home = temporaryHome();
    const store = { ...copiesStore(home, { "9.0.0": ">=9.0.0" }), coreVersion: "0.3.4" };

    expect(await installPackVersions([typescriptAt("9.0.0")], store)).toMatch(/cannot be used/u);

    expect(store.removes).toEqual([["@neralabs/rerail-pack-typescript"]]);
    expect(loadRuleCatalog(home).packs.has("typescript")).toBe(false);
    expect(existsSync(join(home, "pack-refresh", "0.3.4.json"))).toBe(false);
  });

  it("records a pack-refresh receipt when populating an empty pack store, but not when pre-existing packs were already installed", async () => {
    const freshHome = temporaryHome();
    const freshStore = { ...copiesStore(freshHome, { "0.1.1": FITS }), coreVersion: "0.3.4" };
    expect(await installPackVersions([typescriptAt("0.1.1")], freshStore)).toBeUndefined();
    expect(installedPackRefreshPending(freshHome, "0.3.4")).toBe(false);
    expect(installedPackRefreshPending(freshHome, "0.3.5")).toBe(true);

    // Adding another pack on a newer core without refreshing pre-existing packs keeps the refresh pending.
    const upgradeStore = { ...copiesStore(freshHome, { "0.1.2": FITS }), coreVersion: "0.3.5" };
    expect(await installPackVersions([typescriptAt("0.1.2")], upgradeStore)).toBeUndefined();
    expect(installedPackRefreshPending(freshHome, "0.3.5")).toBe(true);

    // A failed receipt write is best-effort and never turns a successful install into an error.
    const blockedHome = temporaryHome();
    writeFileSync(join(blockedHome, "pack-refresh"), "not-a-directory");
    const blockedStore = { ...copiesStore(blockedHome, { "0.1.1": FITS }), coreVersion: "0.3.4" };
    expect(await installPackVersions([typescriptAt("0.1.1")], blockedStore)).toBeUndefined();
    expect(loadRuleCatalog(blockedHome).packs.get("typescript")?.version).toBe("0.1.1");
    expect(installedPackRefreshPending(blockedHome, "0.3.4")).toBe(true);
  });

  it("installs nothing when every pack named is installed at that version", async () => {
    const home = temporaryHome();
    const store = copiesStore(home, { "0.1.1": FITS });
    await installPackVersions([typescriptAt("0.1.1")], store);

    expect(await installPackVersions([typescriptAt("0.1.1")], store)).toBeUndefined();
    expect(store.installs).toHaveLength(1);
  });

  it("puts everything back when the pack named loads but pushes an installed pack out", async () => {
    const home = temporaryHome();
    const copies = copiesStore(home, { "0.1.1": FITS });
    await installPackVersions([typescriptAt("0.1.1")], copies);
    // A pack listing typescript's rules under an id that sorts first: the catalog loads it, and leaves typescript out.
    const rival = join(home, "rival");
    cpSync(repositoryPath("packs", "typescript"), rival, { recursive: true, filter: source => !source.includes("upstream") });
    const pack = JSON.parse(readFileSync(join(rival, "pack.json"), "utf8")) as Record<string, unknown>;
    writeFileSync(join(rival, "pack.json"), JSON.stringify({ ...pack, id: "aaa-rival" }));
    const manifest = JSON.parse(readFileSync(join(rival, "package.json"), "utf8")) as Record<string, unknown>;
    writeFileSync(join(rival, "package.json"), JSON.stringify({ ...manifest, name: "@neralabs/rerail-pack-aaa-rival", version: "1.0.0", repository: undefined }));
    const store: PackStore = {
      ...copies,
      async install(specs) {
        for (const spec of specs) {
          if (spec.startsWith("@neralabs/rerail-pack-aaa-rival@")) installPackDirectory(rival, "aaa-rival", home);
          else await copies.install([spec]);
        }
      },
    };

    const problem = await installPackVersions([{ packageName: "@neralabs/rerail-pack-aaa-rival", id: "aaa-rival", version: "1.0.0" }], store);

    expect(problem).toMatch(/@neralabs\/rerail-pack-typescript would stop loading: .*\. Nothing was changed\.$/u);
    expect(copies.removes).toEqual([["@neralabs/rerail-pack-aaa-rival"]]);
    expect([...loadRuleCatalog(home).packs.keys()]).toEqual(["typescript"]);
  });

  it("says what failed and where to look when putting a pack back fails, rather than throwing", async () => {
    const home = temporaryHome();
    const copies = copiesStore(home, { "0.1.1": FITS, "9.0.0": ">=9.0.0" });
    await installPackVersions([typescriptAt("0.1.1")], copies);
    const store: PackStore = {
      ...copies,
      async install(specs) {
        if (specs.some(spec => spec.includes("@file:"))) throw new Error("npm error code ENOSPC\nnpm error nospc no space left on device");
        await copies.install(specs);
      },
    };

    const problem = await installPackVersions([typescriptAt("9.0.0")], store);

    expect(problem).toMatch(/cannot be used: .*\. Then putting back @neralabs\/rerail-pack-typescript@file:.* failed: nospc no space left on device\. `rerail packs list` shows what is installed now\.$/u);
  });

  it("strips npm's trailing period so install and rollback refusals end with one period", async () => {
    const home = temporaryHome();
    const copies = copiesStore(home, { "0.1.1": FITS, "9.0.0": ">=9.0.0" });
    await installPackVersions([typescriptAt("0.1.1")], copies);
    const installFail: PackStore = {
      ...copies,
      install: async () => { throw new Error("npm error code ETARGET\nnpm error notarget No matching version found for @neralabs/rerail-pack-typescript@0.1.9."); },
    };
    expect(await installPackVersions([typescriptAt("0.1.9")], installFail))
      .toBe("notarget No matching version found for @neralabs/rerail-pack-typescript@0.1.9. Nothing was changed.");

    const rollbackFail: PackStore = {
      ...copies,
      async install(specs) {
        if (specs.some(spec => spec.includes("@file:"))) throw new Error("npm error code ETARGET\nnpm error notarget No matching version found for @neralabs/rerail-pack-typescript@0.1.1.");
        await copies.install(specs);
      },
    };
    expect(await installPackVersions([typescriptAt("9.0.0")], rollbackFail))
      .toMatch(/Then putting back @neralabs\/rerail-pack-typescript@file:.* failed: notarget No matching version found for @neralabs\/rerail-pack-typescript@0\.1\.1\. `rerail packs list` shows what is installed now\.$/u);
  });

  it("says nothing was changed when npm fails and leaves the packs as they were, putting nothing back", async () => {
    const home = temporaryHome();
    const copies = copiesStore(home, { "0.1.1": FITS });
    await installPackVersions([typescriptAt("0.1.1")], copies);
    const store: PackStore = { ...copies, install: async () => { throw new Error("npm error code ENOTFOUND\nnpm error network request failed"); } };

    expect(await installPackVersions([typescriptAt("0.1.2")], store)).toBe("could not reach the npm registry (ENOTFOUND): its host name did not resolve: check the registry address (`npm config get registry`) and your DNS. `npm ping` checks that npm can reach the registry. Nothing was changed.");
    expect(copies.installs).toHaveLength(1);
    expect(loadRuleCatalog(home).packs.get("typescript")?.version).toBe("0.1.1");
  });

  it("puts the packs back when npm fails partway through, having changed one", async () => {
    const home = temporaryHome();
    const copies = copiesStore(home, { "0.1.1": FITS, "0.1.2": FITS });
    await installPackVersions([typescriptAt("0.1.1")], copies);
    // npm wrote the new version, then ran out of disk before it finished.
    const store: PackStore = {
      ...copies,
      async install(specs) {
        await copies.install(specs);
        if (specs.some(spec => spec.endsWith("@0.1.2"))) throw new Error("npm error code ENOSPC\nnpm error nospc no space left on device");
      },
    };

    expect(await installPackVersions([typescriptAt("0.1.2")], store)).toBe("nospc no space left on device. Nothing was changed.");
    expect(loadRuleCatalog(home).packs.get("typescript")?.version).toBe("0.1.1");
  });
});

describe("addPackSpecs", { timeout: COMPILING_TIMEOUT_MS }, () => {
  it("quotes a malformed glob ending in a dot before the next refusal", async () => {
    const home = temporaryHome();
    const first = thirdPartyPack(join(home, "copies"), "rerail-pack-first", "first");
    const second = thirdPartyPack(join(home, "copies"), "rerail-pack-second", "second");
    const manifest = join(first, "pack.json");
    const pack = JSON.parse(readFileSync(manifest, "utf8"));
    writeFileSync(manifest, JSON.stringify({ ...pack, match: { any: [{ files: ["**/*{foo."], label: "Bad glob" }] } }));
    writeFileSync(join(second, "pack.json"), "{}");

    const result = await addPackSpecs([first, second], linkingPackStore(home, {}));

    expect(result).toEqual({ problem: expect.stringContaining('Unclosed { in glob "**/*{foo."; rerail-pack-second@1.0.0 cannot be used: pack.json:') });
    expect(installedPackVersion("rerail-pack-first", home)).toBeNull();
    expect(installedPackVersion("rerail-pack-second", home)).toBeNull();
  });

  it("joins a punctuated schema refusal to the next pack refusal with just a semicolon", async () => {
    const home = temporaryHome();
    const first = thirdPartyPack(join(home, "copies"), "rerail-pack-first", "first");
    const second = thirdPartyPack(join(home, "copies"), "rerail-pack-second", "second");
    writeFileSync(join(first, "rules", "first-pass-statement.json"), JSON.stringify({
      format: "rerail.policy/v1", id: "first-pass-statement", revision: 1, mode: "steer", description: "Define an option.",
      scope: { include: ["**/*"], exclude: [] },
      clauses: [{ id: "d", define: { options: { a: { type: "boolean", default: false } } } }],
    }));
    writeFileSync(join(second, "pack.json"), "{}");

    const result = await addPackSpecs([first, second], linkingPackStore(home, {}));

    expect(result).toEqual({ problem: expect.stringContaining("reports nothing; rerail-pack-second@1.0.0 cannot be used: pack.json:") });
    expect(installedPackVersion("rerail-pack-first", home)).toBeNull();
    expect(installedPackVersion("rerail-pack-second", home)).toBeNull();
  });

  it.each(["pass-statement", "pass  statement."])("refuses duplicate clause ID %s with one period before the rollback advice", async id => {
    const home = temporaryHome();
    const name = "rerail-pack-demo";
    const folder = thirdPartyPack(join(home, "copies"), name, "demo");
    const clause = {
      id,
      forbid: { ast: { language: "python", rule: { kind: "pass_statement" } } },
      violation: { anchor: "witness.span", code: "PASS", message: "Remove this pass statement." },
    };
    writeFileSync(join(folder, "rules", "demo-pass-statement.json"), JSON.stringify({
      format: "rerail.policy/v1", id: "demo-pass-statement", revision: 1, mode: "steer", description: "Every pass statement.",
      scope: { include: ["**/*"], exclude: [] }, clauses: [clause, clause],
    }));

    const result = await addPackSpecs([folder], linkingPackStore(home, {}));
    const problem = "problem" in result ? result.problem : "";
    const refusedId = problem.match(/\bduplicate clause id\b\s*:?\s*(["'`])([^"'`\r\n]+)\1\.\s+Nothing was changed\.$/iu)?.[2];
    expect(refusedId, problem).toBe(id);
    expect(installedPackVersion(name, home)).toBeNull();
  });

  it.each([
    {
      name: "a define-only rule",
      clause: { id: "d", define: { options: { a: { type: "boolean", default: false } } } },
      reason: "reports nothing",
    },
    {
      name: "a clause without a violation",
      clause: { id: "p", forbid: { ast: { language: "python", rule: { kind: "pass_statement" } } } },
      reason: "violation is required",
    },
  ])("refuses $name with one period before the rollback advice", async ({ clause, reason }) => {
    const home = temporaryHome();
    const name = "rerail-pack-demo";
    const folder = thirdPartyPack(join(home, "copies"), name, "demo");
    writeFileSync(join(folder, "rules", "demo-pass-statement.json"), JSON.stringify({
      format: "rerail.policy/v1", id: "demo-pass-statement", revision: 1, mode: "steer", description: "Every pass statement.",
      scope: { include: ["**/*"], exclude: [] }, clauses: [clause],
    }));

    const result = await addPackSpecs([folder], linkingPackStore(home, {}));
    const problem = "problem" in result ? result.problem : "";
    expect(problem.replace(/\s+/gu, " ")).toContain(`${reason}. Nothing was changed.`);
    expect(installedPackVersion(name, home)).toBeNull();
  });

  it.each([
    {
      name: "a mismatched rule ID ending in a dot",
      document: {
        format: "rerail.policy/v1", id: "demo-pass-statement.", revision: 1, mode: "steer", description: "Every pass statement.",
        scope: { include: ["**/*"], exclude: [] },
        clauses: [{
          id: "p",
          forbid: { ast: { language: "python", rule: { kind: "pass_statement" } } },
          violation: { anchor: "witness.span", code: "PASS", message: "Remove this pass statement." },
        }],
      },
      expected: 'has id "demo-pass-statement.". Nothing was changed.',
    },
    {
      name: "a document that is neither a code rule nor a conversation rule",
      document: { id: "demo-pass-statement", mode: "steer", match: { operator: "gte", threshold: 0.8 }, sample: { source: "assistant-text", boundary: "sentence" }, action: { content: "Avoid this." } },
      expected: "is required by a similarity match. Nothing was changed.",
    },
  ])("distinguishes dots in names and ends once for $name", async ({ document, expected }) => {
    const home = temporaryHome();
    const name = "rerail-pack-demo";
    const folder = thirdPartyPack(join(home, "copies"), name, "demo");
    writeFileSync(join(folder, "rules", "demo-pass-statement.json"), JSON.stringify(document));

    const result = await addPackSpecs([folder], linkingPackStore(home, {}));
    const problem = "problem" in result ? result.problem : "";
    expect(problem).toContain(expected);
    expect(problem).not.toContain(".. Nothing was changed.");
    expect(installedPackVersion(name, home)).toBeNull();
  });

  it("names an invalid pack manifest relative to the pack", async () => {
    const home = temporaryHome();
    const name = "rerail-pack-demo";
    const folder = thirdPartyPack(join(home, "copies"), name, "demo");
    writeFileSync(join(folder, "pack.json"), JSON.stringify({
      format: "rerail.rule-pack/v1", id: "bad id", name: "Demo", category: "repository",
      covers: "Python pass statements.", reason: "Added by hand.",
      match: { any: [{ files: ["**/*.py"], label: "Python files" }] }, rules: [],
    }));

    const result = await addPackSpecs([folder], linkingPackStore(home, {}));
    const problem = "problem" in result ? result.problem : "";
    expect(problem).toMatch(/(?:^|\s)pack\.json\b/u);
    expect(problem).toContain("must be lowercase letters, digits and dashes");
    expect(installedPackVersion(name, home)).toBeNull();
  });

  it("refuses a registry pack whose code rule the engine rejects and restores the prefix", async () => {
    const home = temporaryHome();
    const name = "@acme/rerail-pack-demo";
    const folder = thirdPartyPack(join(home, "copies"), name, "demo");
    writeFileSync(join(folder, "rules", "demo-pass-statement.json"), JSON.stringify({
      format: "rerail.policy/v1", id: "demo-pass-statement", revision: 1, mode: "steer", description: "Broken regex.",
      scope: { include: ["**/*.py"], exclude: [] },
      clauses: [{ id: "broken", forbid: { regex: { pattern: "(", source: "file.content" } }, violation: { anchor: "witness.span", code: "BROKEN", message: "Broken" } }],
    }));

    const result = await addPackSpecs([`${name}@1.0.0`], linkingPackStore(home, { [name]: folder }));
    expect(result).toEqual({ problem: expect.stringMatching(/cannot be used:.*cannot run its rule demo-pass-statement.*Nothing was changed\.$/su) });
    expect(installedPackVersion(name, home)).toBeNull();
  });

  it("installs a local folder pack with one bad rule the same way runtime loads it, keeping its valid rule", async () => {
    const home = temporaryHome();
    const name = "rerail-pack-demo";
    const folder = thirdPartyPack(join(home, "copies"), name, "demo");
    writeFileSync(join(folder, "rules", "demo-broken.json"), JSON.stringify({
      format: "rerail.policy/v1", id: "demo-broken", revision: 1, mode: "steer", description: "Broken regex.",
      scope: { include: ["**/*.py"], exclude: [] },
      clauses: [{ id: "broken", forbid: { regex: { pattern: "(", source: "file.content" } }, violation: { anchor: "witness.span", code: "BROKEN", message: "Broken" } }],
    }));
    const manifest = JSON.parse(readFileSync(join(folder, "pack.json"), "utf8")) as { rules: Record<string, unknown>[] };
    manifest.rules.push({ ...manifest.rules[0], id: "demo-broken", title: "Broken", document: "rules/demo-broken.json" });
    writeFileSync(join(folder, "pack.json"), JSON.stringify(manifest, null, 2));

    const result = await addPackSpecs([folder], linkingPackStore(home, {}));
    expect(result).toEqual({ installed: [{ packageName: name, id: "demo", version: "1.0.0" }], merged: [] });
    const catalog = loadRuleCatalog(home);
    expect(catalog.documents.has("demo-pass-statement")).toBe(true);
    expect(catalog.documents.has("demo-broken")).toBe(false);
    expect(catalog.skipped.some(entry => entry.reason.includes(folder) && entry.reason.includes("rerail packs add"))).toBe(true);
  });

  it("refuses a local folder pack whose core range leaves out this core with its direct reason, while runtime catalog keeps local-source advice", async () => {
    const home = temporaryHome();
    const name = "rerail-pack-demo";
    const folder = thirdPartyPack(join(home, "copies"), name, "demo", "1.0.0", ">=9.0.0");

    const result = await addPackSpecs([folder], linkingPackStore(home, {}));
    expect(result).toEqual({ problem: expect.stringMatching(/cannot be used:.*>=9\.0\.0.*\. Nothing was changed\.$/u) });
    const problem = "problem" in result ? result.problem : "";
    expect(problem).not.toContain("rerail packs add");
    expect(problem).not.toContain("reinstall");
    expect(installedPackVersion(name, home)).toBeNull();

    // Once installed in the home, runtime catalog reads keep the local-source reinstall advice on `skipped.reason`.
    installPackDirectory(folder, name, home);
    const catalog = loadRuleCatalog(home);
    expect(catalog.packs.has("demo")).toBe(false);
    expect(catalog.skipped).toEqual([
      expect.objectContaining({
        packageName: name,
        reason: expect.stringMatching(/>=9\.0\.0.*rerail packs add/su),
      }),
    ]);
  });

  it("puts back a loaded pack that the install replaced with one its core range leaves out, and says why", async () => {
    const home = temporaryHome();
    // What `rerail packs add typescript` installs once `latest` moves past this core.
    const copies = copiesStore(home, { "0.1.1": FITS, "9.0.0": ">=9.0.0" });
    expect(await addPackSpecs(["@neralabs/rerail-pack-typescript@0.1.1"], copies)).toEqual({ installed: [typescriptAt("0.1.1")], merged: [] });

    const added = await addPackSpecs(["@neralabs/rerail-pack-typescript@9.0.0"], copies);

    expect(added).toEqual({ problem: expect.stringMatching(/^@neralabs\/rerail-pack-typescript@9\.0\.0 cannot be used: .*>=9\.0\.0.*\. Nothing was changed\.$/u) });
    expect(loadRuleCatalog(home).packs.get("typescript")?.version).toBe("0.1.1");
    // A version named by hand may be newer than npm's cached listing of the pack, so npm asks the registry (#992).
    expect(copies.offline).toEqual([false, false, false]);
  });

  it("checks a third party's pack as it does Rerail's own, and says what it installed under its package name", async () => {
    const home = temporaryHome();
    const store = linkingPackStore(home, { "@acme/rerail-pack-acme-valid": thirdPartyPack(join(home, "copies"), "@acme/rerail-pack-acme-valid", "acme-valid") });

    expect(await addPackSpecs(["@acme/rerail-pack-acme-valid@1.0.0"], store)).toEqual({ installed: [{ packageName: "@acme/rerail-pack-acme-valid", id: "acme-valid", version: "1.0.0" }], merged: [] });
    expect(loadRuleCatalog(home).packs.get("acme-valid")).toMatchObject({ packageName: "@acme/rerail-pack-acme-valid", publisher: "@acme" });
    expect(installedPackVersion("@acme/rerail-pack-acme-valid", home)).toBe("1.0.0");
    expect(installedPackVersion("@neralabs/rerail-pack-acme-valid", home)).toBeNull();
  });

  it("puts back a third party's pack whose pack id Rerail's own pack holds, naming that pack", async () => {
    const home = temporaryHome();
    installPackDirectory(VALID, "valid", home);
    const store = linkingPackStore(home, { "@acme/rerail-pack-valid": thirdPartyPack(join(home, "copies"), "@acme/rerail-pack-valid", "valid") });

    const added = await addPackSpecs(["@acme/rerail-pack-valid@1.0.0"], store);

    expect(added).toEqual({ problem: "@acme/rerail-pack-valid@1.0.0 cannot be used: pack id valid is taken by @neralabs/rerail-pack-valid. Nothing was changed." });
    expect(store.removes).toEqual([["@acme/rerail-pack-valid"]]);
    expect(installedPackagesOf("valid", home)).toEqual(["@neralabs/rerail-pack-valid"]);
  });

  it("puts a third party's pack back as npm recorded it when the version installed in its place is left out", async () => {
    const home = temporaryHome();
    const first = thirdPartyPack(join(home, "copies"), "rerail-pack-acme-valid", "acme-valid");
    const store = linkingPackStore(home, { "rerail-pack-acme-valid": first });
    await addPackSpecs(["rerail-pack-acme-valid@1.0.0"], store);
    // npm recorded the registry install as its version; anything else installs the newer one in its place.
    const newer: PackStore = {
      ...store,
      async install(specs) {
        if (specs.every(spec => spec.endsWith("@1.0.0"))) return await store.install(specs);
        installPackDirectory(thirdPartyPack(join(home, "copies"), "rerail-pack-acme-valid", "acme-valid", "2.0.0", ">=9.0.0"), "rerail-pack-acme-valid", home, "2.0.0");
      },
    };

    const added = await addPackSpecs(["rerail-pack-acme-valid@2.0.0"], newer);

    expect(added).toEqual({ problem: expect.stringMatching(/^rerail-pack-acme-valid@2\.0\.0 cannot be used: .*>=9\.0\.0.*\. Nothing was changed\.$/u) });
    expect(store.installs.at(-1)).toEqual(["rerail-pack-acme-valid@1.0.0"]);
    expect(loadRuleCatalog(home).packs.get("acme-valid")).toMatchObject({ packageName: "rerail-pack-acme-valid", version: "1.0.0", publisher: "rerail-pack-acme-valid" });
  });
});

describe("packsLeftOutByCore", () => {
  // A real pack install and three catalog reads: over 4 s on a loaded CI shard, near vitest's 5 s default.
  it("names an installed pack the new core leaves out that the previous one loaded, with why, and nothing else", async () => {
    const home = temporaryHome();
    mkdirSync(join(home, "current"), { recursive: true });
    writeFileSync(join(home, "current", "package.json"), JSON.stringify({ name: "@neralabs/rerail", version: "0.3.0" }));
    await installPackVersions([typescriptAt("0.1.1")], copiesStore(home, { "0.1.1": ">=0.3.0-0 <9.0.0" }));

    expect(packsLeftOutByCore(home, "9.0.5", "8.9.9")).toEqual([expect.stringMatching(/^@neralabs\/rerail-pack-typescript@0\.1\.1: .*9\.0\.5/u)]);
    // Already left out before the change, or still fitting after it: not this change's to name.
    expect(packsLeftOutByCore(home, "9.0.6", "9.0.5")).toEqual([]);
    expect(packsLeftOutByCore(home, "8.9.9", "8.9.8")).toEqual([]);
  }, 60_000);

  it("names an installed 0.2.x .rerail pack left out when core moves to 0.3.0", async () => {
    const home = temporaryHome();
    // Installed while 0.2.4 was the active core, which loads it.
    mkdirSync(join(home, "current"), { recursive: true });
    writeFileSync(join(home, "current", "package.json"), JSON.stringify({ name: "@neralabs/rerail", version: "0.2.4" }));
    await installPackVersions([typescriptAt("0.2.1")], copiesStore(home, { "0.2.1": ">=0.2.3-0" }));

    expect(packsLeftOutByCore(home, "0.3.0", "0.2.4")).toEqual([
      expect.stringMatching(/^@neralabs\/rerail-pack-typescript@0\.2\.1: .*before 0\.3\.0/u),
    ]);
    expect(packsLeftOutByCore(home, "0.3.1", "0.3.0")).toEqual([]);
  }, 60_000);
});

/** A package as a fake registry holds it: its dist-tags, and each version's core range (null for none named). */
interface RegistryPackage {
  readonly tags: Readonly<Record<string, string>>;
  readonly versions: Readonly<Record<string, string | null>>;
}

type NpmCall = { args: string[]; cwd: string | undefined; timeoutMs: number | undefined };

/**
 * An npm whose `view` answers from `registry`, as npm does: `view <package> dist-tags versions` with the listing, and
 * `view <package>@<a || b> <fields>` with the fields asked for of each version the range names, oldest first: one answer
 * alone unwrapped, a version that names no core range without `peerDependencies`, and, as npm 11's `view.js` does,
 * every answer reduced to its one field when the first has only one. A package it lacks is a 404; an Error is thrown
 * as npm's failure.
 */
function registryNpm(registry: Readonly<Record<string, RegistryPackage | Error>>): { npm: NpmRunner; calls: NpmCall[] } {
  const calls: NpmCall[] = [];
  const npm: NpmRunner = async (args, options = {}) => {
    calls.push({ args: [...args], cwd: options.cwd, timeoutMs: options.timeoutMs });
    const spec = args[1]!;
    const listing = args[2] === "dist-tags";
    const packageName = listing ? spec : spec.slice(0, spec.lastIndexOf("@"));
    const found = registry[packageName];
    if (found instanceof Error) throw found;
    if (found === undefined) throw new Error(`npm failed (1): npm error code E404\nnpm error 404 Not Found - GET https://registry.npmjs.org/${packageName} - Not found`);
    if (listing) return { stdout: JSON.stringify({ "dist-tags": found.tags, versions: Object.keys(found.versions) }), stderr: "" };
    const fields = args.slice(2, args.indexOf("--json"));
    const named = spec.slice(spec.lastIndexOf("@") + 1).split(" || ").filter(version => version in found.versions).sort(compareVersions);
    const answers: Record<string, unknown>[] = named.map(version => {
      const range = found.versions[version];
      const all: Record<string, unknown> = { name: packageName, version, ...range === null ? {} : { peerDependencies: { "@neralabs/rerail": range } } };
      return Object.fromEntries(fields.filter(field => field in all).map(field => [field, all[field]]));
    });
    const first = Object.keys(answers[0] ?? {});
    const printed = first.length === 1 ? answers.map(answer => answer[first[0]!]) : answers;
    return { stdout: printed.length === 0 ? "" : JSON.stringify(printed.length === 1 ? printed[0] : printed), stderr: "" };
  };
  return { npm, calls };
}

const compareVersions = (left: string, right: string): number => semver.compare(left, right);

/** The packages the views in `calls` asked about, each as `<package> <fields>`, in order. */
const viewsOf = (calls: readonly NpmCall[]): string[] => calls.map(call => `${call.args[1]} ${call.args[2]}`);

describe("newerPackVersions", () => {
  /** Installs a bare pack package (a `package.json` only) into `home` as npm records it: `spec`, by default its version. */
  function installBare(home: string, packageName: string, version: string, spec = version): void {
    const directory = join(home, "copies", packageName, version);
    mkdirSync(directory, { recursive: true });
    writeFileSync(join(directory, "package.json"), JSON.stringify({ name: packageName, version }));
    installPackDirectory(directory, packageName, home, spec);
  }

  it("names each installed pack with a newer version under the channel that fits the active core, asking npm from no project", async () => {
    const home = temporaryHome();
    installBare(home, "@neralabs/rerail-pack-typescript", "0.1.5");
    installBare(home, "@neralabs/rerail-pack-python", "0.1.6");
    installBare(home, "@acme/rerail-pack-sql", "1.0.0");
    const { npm, calls } = registryNpm({
      "@neralabs/rerail-pack-typescript": { tags: { latest: "0.1.6" }, versions: { "0.1.5": FITS_BEFORE_0_3, "0.1.6": ">=0.1.0-0 <0.2.0" } },
      // No peer dependencies: it fits any core.
      "@acme/rerail-pack-sql": { tags: { latest: "1.1.0" }, versions: { "1.0.0": null, "1.1.0": null } },
      "@neralabs/rerail-pack-python": { tags: { latest: "0.1.6" }, versions: { "0.1.6": FITS_BEFORE_0_3 } },
    });

    await expect(newerPackVersions(home, "latest", "0.1.5", npm)).resolves.toEqual({
      updates: [
        { packageName: "@acme/rerail-pack-sql", installed: "1.0.0", available: "1.1.0", tag: "latest" },
        { packageName: "@neralabs/rerail-pack-typescript", installed: "0.1.5", available: "0.1.6", tag: "latest" },
      ],
      problems: [],
    });
    // The listing of each pack, and the core ranges only of a pack with a newer version.
    expect(viewsOf(calls).sort()).toEqual([
      "@acme/rerail-pack-sql dist-tags",
      "@acme/rerail-pack-sql@1.1.0 name",
      "@neralabs/rerail-pack-python dist-tags",
      "@neralabs/rerail-pack-typescript dist-tags",
      "@neralabs/rerail-pack-typescript@0.1.6 name",
    ]);
    for (const call of calls) {
      expect(call.args.slice(-2)).toEqual(["--json", "--fetch-timeout=30000"]);
      expect(call.cwd).toBeDefined();
      expect(call.cwd!.startsWith(home)).toBe(false);
      expect(existsSync(join(call.cwd!, "package.json"))).toBe(false);
      expect(call.timeoutMs).toBeGreaterThan(0);
    }
  });

  it("takes the newest version the active core loads when the channel's own is for a later core, asking about every candidate at once", async () => {
    const home = temporaryHome();
    installBare(home, "@neralabs/rerail-pack-typescript", "0.1.5");
    installBare(home, "@neralabs/rerail-pack-python", "0.1.6");
    const { npm, calls } = registryNpm({
      "@neralabs/rerail-pack-typescript": {
        tags: { latest: "0.1.9" },
        versions: { "0.1.5": FITS_BEFORE_0_3, "0.1.6": FITS_BEFORE_0_3, "0.1.7": FITS_BEFORE_0_3, "0.1.8": ">=0.3.0-0", "0.1.9": ">=0.3.0-0" },
      },
      // Every newer version is for a later core: nothing to move to.
      "@neralabs/rerail-pack-python": { tags: { latest: "0.2.0" }, versions: { "0.1.6": FITS_BEFORE_0_3, "0.2.0": ">=0.3.0-0" } },
    });

    await expect(newerPackVersions(home, "latest", "0.2.1", npm)).resolves.toEqual({
      updates: [{ packageName: "@neralabs/rerail-pack-typescript", installed: "0.1.5", available: "0.1.7", tag: "latest" }],
      problems: [],
    });
    expect(viewsOf(calls)).toContain("@neralabs/rerail-pack-typescript@0.1.9 || 0.1.8 || 0.1.7 || 0.1.6 name");
  });

  it("does not offer a pre-0.3.0 Rerail pack version to core 0.3.0+ even when its range is open", async () => {
    const home = temporaryHome();
    installBare(home, "@neralabs/rerail-pack-typescript", "0.2.1");
    installBare(home, "@neralabs/rerail-pack-python", "0.2.1");
    const { npm } = registryNpm({
      "@neralabs/rerail-pack-typescript": {
        tags: { latest: "0.3.0" },
        versions: { "0.2.1": ">=0.2.3-0", "0.2.2": ">=0.2.3-0", "0.3.0": ">=0.3.0-0" },
      },
      "@neralabs/rerail-pack-python": {
        tags: { latest: "0.2.2" },
        versions: { "0.2.1": ">=0.2.3-0", "0.2.2": ">=0.2.3-0" },
      },
    });

    await expect(newerPackVersions(home, "latest", "0.3.0", npm)).resolves.toEqual({
      updates: [{ packageName: "@neralabs/rerail-pack-typescript", installed: "0.2.1", available: "0.3.0", tag: "latest" }],
      problems: [],
    });
  });

  it("keeps every candidate's core range when the oldest names none, which npm would otherwise print as bare versions", async () => {
    const home = temporaryHome();
    installBare(home, "@acme/rerail-pack-sql", "1.0.0");
    const { npm } = registryNpm({
      "@acme/rerail-pack-sql": { tags: { latest: "1.2.0" }, versions: { "1.0.0": null, "1.1.0": null, "1.2.0": ">=0.3.0-0" } },
    });

    await expect(newerPackVersions(home, "latest", "0.2.1", npm)).resolves.toEqual({
      updates: [{ packageName: "@acme/rerail-pack-sql", installed: "1.0.0", available: "1.1.0", tag: "latest" }],
      problems: [],
    });
  });

  it("offers no older version, none past the tag's, no prerelease on a channel of releases, nothing for a pack from a folder, and nothing npm has no version of under the tag or next", async () => {
    const home = temporaryHome();
    // Installed from next, newer than latest.
    installBare(home, "@neralabs/rerail-pack-typescript", "0.1.7-next.1");
    installBare(home, "@neralabs/rerail-pack-python", "0.1.6");
    installBare(home, "@neralabs/rerail-pack-go", "0.1.0");
    installBare(home, "@neralabs/rerail-pack-php", "0.1.0");
    const folder = join(home, "copies", "folder-pack");
    mkdirSync(folder, { recursive: true });
    writeFileSync(join(folder, "package.json"), JSON.stringify({ name: "rerail-pack-mine", version: "0.0.1" }));
    installPackDirectory(folder, "rerail-pack-mine", home);
    const { npm, calls } = registryNpm({
      "@neralabs/rerail-pack-typescript": { tags: { latest: "0.1.6", next: "0.1.7-next.1" }, versions: { "0.1.6": null, "0.1.7-next.1": null } },
      // Only a prerelease and the version past latest are newer.
      "@neralabs/rerail-pack-python": { tags: { latest: "0.1.6", next: "0.1.7" }, versions: { "0.1.6": FITS_BEFORE_0_3, "0.1.6-next.0": FITS_BEFORE_0_3, "0.1.7": FITS_BEFORE_0_3 } },
      "@neralabs/rerail-pack-go": { tags: { beta: "0.2.0" }, versions: { "0.1.0": FITS_BEFORE_0_3, "0.2.0": FITS_BEFORE_0_3 } },
      "@neralabs/rerail-pack-php": { tags: { latest: "0.1.1" }, versions: { "0.1.0": FITS_BEFORE_0_3, "0.1.1-next.0": FITS_BEFORE_0_3, "0.1.1": ">=0.3.0-0" } },
    });

    await expect(newerPackVersions(home, "latest", "0.1.5", npm)).resolves.toEqual({ updates: [], problems: [] });
    // Only php has a candidate newer than its install, and the prerelease before it is not one.
    expect(viewsOf(calls).filter(view => !view.endsWith(" dist-tags"))).toEqual(["@neralabs/rerail-pack-php@0.1.1 name"]);
    expect(viewsOf(calls).some(view => view.startsWith("rerail-pack-mine"))).toBe(false);
  });

  it("looks a pack up under next when the channel has no version of it, where set-up installs it from, prereleases included", async () => {
    const home = temporaryHome();
    installBare(home, "@neralabs/rerail-pack-java", "0.1.0-next.1");
    const { npm, calls } = registryNpm({
      "@neralabs/rerail-pack-java": { tags: { next: "0.1.0-next.3" }, versions: { "0.1.0-next.1": FITS_BEFORE_0_3, "0.1.0-next.2": FITS_BEFORE_0_3, "0.1.0-next.3": ">=0.3.0-0" } },
    });

    await expect(newerPackVersions(home, "latest", "0.1.5", npm)).resolves.toEqual({
      // Under next, not the channel, so the update says so; next.3 is for a later core.
      updates: [{ packageName: "@neralabs/rerail-pack-java", installed: "0.1.0-next.1", available: "0.1.0-next.2", tag: "next" }],
      problems: [],
    });
    expect(viewsOf(calls)).toEqual(["@neralabs/rerail-pack-java dist-tags", "@neralabs/rerail-pack-java@0.1.0-next.3 || 0.1.0-next.2 name"]);
  });

  it("names a pack npm could not be asked about, with why, and still checks the others", async () => {
    const home = temporaryHome();
    installBare(home, "@neralabs/rerail-pack-typescript", "0.1.5");
    installBare(home, "@neralabs/rerail-pack-python", "0.1.6");
    installBare(home, "@acme/rerail-pack-gone", "1.0.0");
    const { npm } = registryNpm({
      "@neralabs/rerail-pack-typescript": new Error("npm failed (1): npm error code ECONNRESET\nnpm error network request to https://registry.npmjs.org/x failed"),
      "@neralabs/rerail-pack-python": { tags: { latest: "0.1.7" }, versions: { "0.1.6": null, "0.1.7": null } },
    });

    const check = await newerPackVersions(home, "latest", "0.1.5", npm);
    expect(check.updates).toEqual([{ packageName: "@neralabs/rerail-pack-python", installed: "0.1.6", available: "0.1.7", tag: "latest" }]);
    expect([...check.problems].sort()).toEqual([
      expect.stringMatching(/^@acme\/rerail-pack-gone: npm cannot read @acme\/rerail-pack-gone: it is not published/u),
      expect.stringMatching(/^@neralabs\/rerail-pack-typescript: could not reach the npm registry \(https:\/\/registry\.npmjs\.org, ECONNRESET\)/u),
    ]);
  });

  it("says a pack check npm did not finish was stopped, on one line, with the last line npm printed", async () => {
    const home = temporaryHome();
    installBare(home, "@neralabs/rerail-pack-typescript", "0.1.5");
    installBare(home, "@neralabs/rerail-pack-python", "0.1.6");
    const { npm } = registryNpm({
      "@neralabs/rerail-pack-typescript": new CommandTimeoutError("npm view", 60_000, "npm http fetch GET 200 https://registry.npmjs.org/a\nnpm http fetch GET attempt 3 failed with ETIMEDOUT"),
      // Nothing printed, so there is no last line to name.
      "@neralabs/rerail-pack-python": new CommandTimeoutError("npm view", 60_000),
    });

    const check = await newerPackVersions(home, "latest", "0.1.5", npm);
    expect([...check.problems].sort()).toEqual([
      "@neralabs/rerail-pack-python: npm view did not finish within 1 min and was stopped",
      "@neralabs/rerail-pack-typescript: npm view did not finish within 1 min and was stopped (its last output: npm http fetch GET attempt 3 failed with ETIMEDOUT)",
    ]);
  });

  it("asks npm nothing when no pack is installed", async () => {
    const { npm, calls } = registryNpm({});
    await expect(newerPackVersions(temporaryHome(), "latest", "0.1.5", npm)).resolves.toEqual({ updates: [], problems: [] });
    expect(calls).toEqual([]);
  });
});

describe("updatePacks", { timeout: COMPILING_TIMEOUT_MS }, () => {
  /** Installs `packageName` (pack `id`) at `version` into `home`, as npm records a registry install. */
  function installThirdParty(home: string, packageName: string, id: string, version: string): void {
    installPackDirectory(thirdPartyPack(join(home, "copies"), packageName, id, version), packageName, home, version);
  }

  /**
   * A store on `home` that installs `<package>@<version>` by linking `folders` of that spec, or, for a version already
   * under `home/copies` (one installed before, put back), that copy; recorded as that version, as npm records it.
   */
  function versionedStore(home: string, folders: Readonly<Record<string, string>>): PackStore & { installs: string[][]; offline: boolean[] } {
    const installs: string[][] = [];
    const offline: boolean[] = [];
    return {
      home,
      installs,
      offline,
      fetch: async () => ({ fetched: [], problems: [], release: async () => {} }),
      async install(specs, options) {
        installs.push([...specs]);
        offline.push(options?.preferOffline === true);
        for (const spec of specs) {
          const at = spec.lastIndexOf("@");
          const [packageName, version] = [spec.slice(0, at), spec.slice(at + 1)];
          const folder = folders[spec] ?? join(home, "copies", packageName, version);
          if (!existsSync(folder)) throw new Error(`npm error code E404\nnpm error 404 Not Found - ${spec}`);
          installPackDirectory(folder, packageName, home, version);
        }
      },
      async remove(packageNames) {
        for (const packageName of packageNames) uninstallPack(packageName, home);
      },
    };
  }

  /**
   * Holds the file clock still until the test ends (afterEach puts the real writeFileSync back): each file written
   * through writeFileSync, by this file or a module it loads, is dated at one time, as when every write falls in one
   * tick of the clock (4 ms on some Linux kernels). A time a module sets itself with utimesSync stands. An install that
   * keeps every size, as 1.0.0 to 1.1.0 does, then moves the catalog's stamp of the installed packs only when the
   * stand-in npm dates the package.json it rewrites after the one before, so the test checks that on every machine and
   * in every run, not only in the runs whose writes share a tick.
   */
  function holdFileClockStill(): void {
    const at = new Date();
    vi.mocked(writeFileSync).mockImplementation((file, data, options) => {
      actualWriteFileSync(file, data, options);
      if (typeof file === "string") utimesSync(file, at, at);
    });
  }

  it("moves each pack to the newest version the active core loads, and puts back alone one that does not load", async () => {
    holdFileClockStill();
    const home = temporaryHome();
    installThirdParty(home, "@acme/rerail-pack-sql", "sql", "1.0.0");
    installThirdParty(home, "@acme/rerail-pack-lint", "lint", "1.0.0");
    const store = versionedStore(home, {
      "@acme/rerail-pack-sql@1.1.0": thirdPartyPack(join(home, "copies"), "@acme/rerail-pack-sql", "sql", "1.1.0"),
      // npm says it fits; what installs names a core range this core is outside of.
      "@acme/rerail-pack-lint@1.1.0": thirdPartyPack(join(home, "copies"), "@acme/rerail-pack-lint", "lint", "1.1.0", ">=99.0.0"),
    });
    const { npm } = registryNpm({
      "@acme/rerail-pack-sql": { tags: { latest: "1.2.0" }, versions: { "1.0.0": null, "1.1.0": null, "1.2.0": ">=99.0.0" } },
      "@acme/rerail-pack-lint": { tags: { latest: "1.1.0" }, versions: { "1.0.0": null, "1.1.0": null } },
    });
    const steps: string[] = [];
    const progress: Progress = { step: async (label, run) => { steps.push(label); return await run(); } };

    const run = await updatePacks(store, progress, npm);

    expect(run.updated).toEqual([{ packageName: "@acme/rerail-pack-sql", installed: "1.0.0", available: "1.1.0", tag: "latest" }]);
    expect(run.failed).toEqual([{
      update: { packageName: "@acme/rerail-pack-lint", installed: "1.0.0", available: "1.1.0", tag: "latest" },
      problem: expect.stringMatching(/^@acme\/rerail-pack-lint@1\.1\.0 cannot be used: .*>=99\.0\.0.*\. Nothing was changed\.$/u),
    }]);
    expect(run.problems).toEqual([]);
    expect(installedPackVersion("@acme/rerail-pack-sql", home)).toBe("1.1.0");
    expect(installedPackVersion("@acme/rerail-pack-lint", home)).toBe("1.0.0");
    expect(loadRuleCatalog(home).packs.get("sql")?.version).toBe("1.1.0");
    // One install each, so the one that failed put back only itself, as npm recorded it.
    expect(store.installs).toEqual([["@acme/rerail-pack-lint@1.1.0"], ["@acme/rerail-pack-lint@1.0.0"], ["@acme/rerail-pack-sql@1.1.0"]]);
    // npm's cached listing of a pack may be older than the version the check found, so each install asks the registry.
    expect(store.offline).toEqual([false, false, false]);
    expect(steps).toEqual(["Checking your rule packs for newer versions", "Installing @acme/rerail-pack-lint@1.1.0", "Installing @acme/rerail-pack-sql@1.1.0"]);
  });

  it("keeps the packs already moved when a later pack's step throws, and tries none after it", async () => {
    const home = temporaryHome();
    installThirdParty(home, "@acme/rerail-pack-lint", "lint", "1.0.0");
    installThirdParty(home, "@acme/rerail-pack-sql", "sql", "1.0.0");
    installThirdParty(home, "@acme/rerail-pack-tidy", "tidy", "1.0.0");
    const store = versionedStore(home, {
      "@acme/rerail-pack-lint@1.1.0": thirdPartyPack(join(home, "copies"), "@acme/rerail-pack-lint", "lint", "1.1.0"),
    });
    const { npm } = registryNpm(Object.fromEntries(["lint", "sql", "tidy"].map(id =>
      [`@acme/rerail-pack-${id}`, { tags: { latest: "1.1.0" }, versions: { "1.0.0": null, "1.1.0": null } }])));
    const stalls: (string | undefined)[] = [];
    // What installChecked throws, rather than returns, when another process holds the packs past the lock's wait.
    const progress: Progress = {
      step: async (label, run, stall) => {
        if (label === "Installing @acme/rerail-pack-sql@1.1.0") {
          throw new Error("Another Rerail process (pid 4242) is changing the rule packs in /home/packs; try again once it is done.");
        }
        if (label.startsWith("Installing")) stalls.push(stall?.hint);
        return await run();
      },
    };

    const run = await updatePacks(store, progress, npm);

    expect(run.updated).toEqual([{ packageName: "@acme/rerail-pack-lint", installed: "1.0.0", available: "1.1.0", tag: "latest" }]);
    expect(run.failed).toEqual([
      {
        update: { packageName: "@acme/rerail-pack-sql", installed: "1.0.0", available: "1.1.0", tag: "latest" },
        problem: "Another Rerail process (pid 4242) is changing the rule packs in /home/packs; try again once it is done. `rerail packs list` shows what is installed now.",
      },
      {
        update: { packageName: "@acme/rerail-pack-tidy", installed: "1.0.0", available: "1.1.0", tag: "latest" },
        problem: "not tried, since updating @acme/rerail-pack-sql stopped",
      },
    ]);
    expect(store.installs).toEqual([["@acme/rerail-pack-lint@1.1.0"]]);
    // A step that waits on npm or the lock says so, as the check step does.
    expect(stalls).toEqual([expect.stringMatching(/npm is stopped at 1 min 20 s/u)]);
  });

  it("installs nothing and names the problem when npm cannot be asked about a pack", async () => {
    const home = temporaryHome();
    installThirdParty(home, "@acme/rerail-pack-sql", "sql", "1.0.0");
    const store = versionedStore(home, {});
    const { npm } = registryNpm({ "@acme/rerail-pack-sql": new Error("npm failed (1): npm error code ECONNRESET\nnpm error network request to https://registry.npmjs.org/x failed") });

    const run = await updatePacks(store, undefined, npm);

    expect(run).toEqual({ updated: [], failed: [], merged: [], problems: [expect.stringMatching(/^@acme\/rerail-pack-sql: could not reach the npm registry/u)] });
    expect(store.installs).toEqual([]);
  });

  describe("a retired pack whose rules moved into another", () => {
    const PRACTICE = "@neralabs/rerail-pack-python-practice";
    const PYTHON = "@neralabs/rerail-pack-python";

    /**
     * Rerail's own python pack at `version` under `home/copies`, where the store installs it from: with the rules of
     * python-practice 0.2.0, under the same ids, when `merged`, as the pack that replaces it ships them.
     */
    function pythonPack(home: string, version: string, merged: boolean): string {
      const python = thirdPartyPack(join(home, "copies"), PYTHON, "python", version);
      if (!merged) return python;
      const practice = thirdPartyPack(join(home, "parts"), PRACTICE, "python-practice", "0.2.0");
      cpSync(join(practice, "rules"), join(python, "rules"), { recursive: true });
      const read = (folder: string) => JSON.parse(readFileSync(join(folder, "pack.json"), "utf8")) as { rules: unknown[] };
      const pack = read(python);
      writeFileSync(join(python, "pack.json"), JSON.stringify({ ...pack, rules: [...pack.rules, ...read(practice).rules] }));
      return python;
    }

    function homeWith(installed: { practice?: true; python?: { version: string; merged: boolean } }): string {
      const home = temporaryHome();
      if (installed.practice) installThirdParty(home, PRACTICE, "python-practice", "0.2.0");
      if (installed.python !== undefined) installPackDirectory(pythonPack(home, installed.python.version, installed.python.merged), PYTHON, home, installed.python.version);
      return home;
    }

    const registry = (python: Record<string, null>, latest: string) => registryNpm({
      [PRACTICE]: { tags: { latest: "0.2.0" }, versions: { "0.2.0": null } },
      [PYTHON]: { tags: { latest }, versions: python },
    });

    it("takes it out when the update of the pack its rules moved into brings them", async () => {
      holdFileClockStill();
      const home = homeWith({ practice: true, python: { version: "0.2.2", merged: false } });
      pythonPack(home, "0.3.0", true);
      const store = versionedStore(home, {});
      const { npm } = registry({ "0.2.2": null, "0.3.0": null }, "0.3.0");

      const run = await updatePacks(store, undefined, npm);

      expect(run.updated).toEqual([{ packageName: PYTHON, installed: "0.2.2", available: "0.3.0", tag: "latest" }]);
      expect(run.failed).toEqual([]);
      expect(run.merged).toEqual([{ packageName: PRACTICE, into: "python" }]);
      expect(installedPackVersion(PRACTICE, home)).toBeNull();
      const catalog = loadRuleCatalog(home);
      expect(catalog.packs.get("python")?.version).toBe("0.3.0");
      expect(catalog.skipped).toEqual([]);
    });

    it("takes it out when that pack already holds its rules, and until then names why it is left out", async () => {
      const home = homeWith({ practice: true, python: { version: "0.3.0", merged: true } });
      expect(loadRuleCatalog(home).skipped.map(skipped => skipped.reason))
        .toEqual(["its rules are in the python pack now, which replaces it; `rerail packs update` removes it"]);
      const store = versionedStore(home, {});
      const { npm } = registry({ "0.2.2": null, "0.3.0": null }, "0.3.0");

      const run = await updatePacks(store, undefined, npm);

      expect(run).toEqual({ updated: [], failed: [], merged: [{ packageName: PRACTICE, into: "python" }], problems: [] });
      expect(installedPackVersion(PRACTICE, home)).toBeNull();
      expect(store.installs).toEqual([]);
    });

    it("installs that pack in its place when none is installed", async () => {
      holdFileClockStill();
      const home = homeWith({ practice: true });
      pythonPack(home, "0.3.0", true);
      const store = versionedStore(home, {});
      const { npm } = registry({ "0.2.2": null, "0.3.0": null }, "0.3.0");

      const run = await updatePacks(store, undefined, npm);

      expect(run).toEqual({ updated: [], failed: [], merged: [{ packageName: PRACTICE, into: "python", installed: "0.3.0" }], problems: [] });
      expect(installedPackVersion(PYTHON, home)).toBe("0.3.0");
      expect(installedPackVersion(PRACTICE, home)).toBeNull();
      expect(loadRuleCatalog(home).packs.get("python")?.rules.map(rule => rule.id)).toEqual(expect.arrayContaining(["python-practice-assert-used", "python-practice-pass-statement"]));
    });

    it("keeps it, and names why, when npm cannot be asked for that pack", async () => {
      const home = homeWith({ practice: true });
      const store = versionedStore(home, {});
      const { npm } = registryNpm({
        [PRACTICE]: { tags: { latest: "0.2.0" }, versions: { "0.2.0": null } },
        [PYTHON]: new Error("npm failed (1): npm error code ECONNRESET\nnpm error network request to https://registry.npmjs.org/x failed"),
      });

      const run = await updatePacks(store, undefined, npm);

      expect(run).toEqual({ updated: [], failed: [], merged: [], problems: [expect.stringMatching(/^@neralabs\/rerail-pack-python: could not reach the npm registry/u)] });
      expect(installedPackVersion(PRACTICE, home)).toBe("0.2.0");
      expect(store.installs).toEqual([]);
    });

    it("keeps it, and installs nothing in its place, while no version of that pack holds its rules", async () => {
      holdFileClockStill();
      const home = homeWith({ practice: true });
      pythonPack(home, "0.2.2", false);
      const store = versionedStore(home, {});
      const { npm } = registry({ "0.2.2": null }, "0.2.2");

      const run = await updatePacks(store, undefined, npm);

      expect(run).toEqual({ updated: [], failed: [], merged: [], problems: [] });
      expect(installedPackVersion(PRACTICE, home)).toBe("0.2.0");
      expect(installedPackVersion(PYTHON, home)).toBeNull();
      expect(loadRuleCatalog(home).packs.has("python-practice")).toBe(true);
    });
  });
});

describe("discoverPacks", () => {
  it("offers an installed third party's pack under its package name, and names one whose pack id Rerail's own holds", async () => {
    const home = temporaryHome();
    installPackDirectory(thirdPartyPack(join(home, "copies"), "@acme/rerail-pack-acme-valid", "acme-valid"), "@acme/rerail-pack-acme-valid", home);
    // Its scope sorts before @neralabs: Rerail's own pack still takes the id.
    installPackDirectory(thirdPartyPack(join(home, "copies"), "@aaa/rerail-pack-valid", "valid"), "@aaa/rerail-pack-valid", home);
    const store: PackStore = {
      home,
      fetch: async () => ({ fetched: [{ id: "valid", directory: VALID }], problems: [], release: async () => {} }),
      install: async () => {},
      remove: async () => {},
    };

    const discovery = await discoverPacks(undefined, store);

    expect(discovery.available.map(found => [found.packageName, found.pack.publisher, found.version, found.installed]).sort()).toEqual([
      ["@acme/rerail-pack-acme-valid", "@acme", "1.0.0", "1.0.0"],
      ["@neralabs/rerail-pack-valid", "rerail", "0.1.0", null],
    ]);
    expect(discovery.problems).toEqual(["@aaa/rerail-pack-valid@1.0.0: pack id valid is taken by @neralabs/rerail-pack-valid"]);
  });

  it("reads the installed packs of its store's home, as stand-ins for packs npm cannot give", async () => {
    const home = temporaryHome();
    const installed = installPackDirectory(repositoryPath("packs", "typescript"), "typescript", home);
    const version = (JSON.parse(readFileSync(join(installed, "package.json"), "utf8")) as { version: string }).version;
    const offline: PackStore = {
      home,
      fetch: async ids => ({ fetched: [], problems: ids.map(id => ({ packageName: `@neralabs/rerail-pack-${id}`, reason: "npm could not reach the registry (ENOTFOUND)" })), release: async () => {} }),
      install: async () => {},
      remove: async () => {},
    };

    const discovery = await discoverPacks(undefined, offline);

    expect(discovery.available.map(found => [found.pack.id, found.version, found.installed])).toEqual([["typescript", version, version]]);
  });

  it("reports pack discovery progress while waiting on the store's fetch", async () => {
    const home = temporaryHome();
    const steps: string[] = [];
    const progress: Progress = { step: async (label, run) => { steps.push(label); return await run(); } };
    const store: PackStore = { home, fetch: async () => ({ fetched: [], problems: [], release: async () => {} }), install: async () => {}, remove: async () => {} };

    await discoverPacks(undefined, store, progress);

    expect(steps).toEqual(["Looking for rule packs on npm"]);
  });

  it("keeps offering the installed version when the one npm gives is for a newer Rerail, and names that one with why", { timeout: COMPILING_TIMEOUT_MS }, async () => {
    const home = temporaryHome();
    const installing = copiesStore(home, { "0.1.1": FITS });
    expect(await installPackVersions([typescriptAt("0.1.1")], installing)).toBeUndefined();
    // What npm has under the channel: a version whose core range leaves this core out.
    const newer = join(home, "copies", "9.0.0");
    cpSync(repositoryPath("packs", "typescript"), newer, { recursive: true, filter: source => !source.includes("upstream") });
    const manifest = JSON.parse(readFileSync(join(newer, "package.json"), "utf8")) as Record<string, unknown>;
    writeFileSync(join(newer, "package.json"), JSON.stringify({ ...manifest, version: "9.0.0", peerDependencies: { "@neralabs/rerail": ">=9.0.0" } }));
    const store: PackStore = { ...installing, fetch: async () => ({ fetched: [{ id: "typescript", directory: newer }], problems: [], release: async () => {} }) };

    const discovery = await discoverPacks(undefined, store);

    expect(discovery.available.map(found => [found.pack.id, found.version, found.installed])).toEqual([["typescript", "0.1.1", "0.1.1"]]);
    expect(discovery.problems).toEqual([expect.stringMatching(/^@neralabs\/rerail-pack-typescript@9\.0\.0: it needs a newer Rerail \(>=9\.0\.0\) than this one \(.*\); `rerail update` installs the newest$/u) as string]);
  });

  it("names a version once when the one installed is the one npm gives and it is for a newer Rerail", { timeout: COMPILING_TIMEOUT_MS }, async () => {
    const home = temporaryHome();
    const installing = copiesStore(home, { "9.0.0": ">=9.0.0" });
    // Installed straight through the store: set-up's own install refuses a version this core leaves out.
    await installing.install(["@neralabs/rerail-pack-typescript@9.0.0"]);
    const store: PackStore = { ...installing, fetch: async () => ({ fetched: [{ id: "typescript", directory: join(home, "copies", "9.0.0") }], problems: [], release: async () => {} }) };

    const discovery = await discoverPacks(undefined, store);

    expect(discovery.available).toEqual([]);
    expect(discovery.problems).toEqual([expect.stringMatching(/^@neralabs\/rerail-pack-typescript@9\.0\.0: it needs a newer Rerail /u) as string]);
  });

  it("names a fetched version that does not load and offers nothing in its place when none is installed", { timeout: COMPILING_TIMEOUT_MS }, async () => {
    const home = temporaryHome();
    const newer = join(home, "copies", "9.0.0");
    cpSync(repositoryPath("packs", "typescript"), newer, { recursive: true, filter: source => !source.includes("upstream") });
    const manifest = JSON.parse(readFileSync(join(newer, "package.json"), "utf8")) as Record<string, unknown>;
    writeFileSync(join(newer, "package.json"), JSON.stringify({ ...manifest, version: "9.0.0", peerDependencies: { "@neralabs/rerail": ">=9.0.0" } }));
    const store: PackStore = { home, fetch: async () => ({ fetched: [{ id: "typescript", directory: newer }], problems: [], release: async () => {} }), install: async () => {}, remove: async () => {} };

    const discovery = await discoverPacks(undefined, store);

    expect(discovery.available).toEqual([]);
    expect(discovery.problems).toEqual([expect.stringMatching(/^@neralabs\/rerail-pack-typescript@9\.0\.0: it needs a newer Rerail /u) as string]);
  });

  describe("when no pack fits", { timeout: COMPILING_TIMEOUT_MS }, () => {
    // Rerail's own Python and SQL packs: Python skips tests/ and scripts/, and SQL looks for *.sql only.
    const store = (home: string): PackStore => directoryPackStore(repositoryPath("packs"), ["python", "sql"], home);

    function project(files: Record<string, string>): string {
      const root = temporaryHome();
      for (const [path, content] of Object.entries(files)) {
        mkdirSync(dirname(join(root, path)), { recursive: true });
        writeFileSync(join(root, path), content);
      }
      return root;
    }

    it("says what the scan found, the pack whose excludes left out every file it looks for, and what each pack looks for", async () => {
      const root = project({ "tests/test_a.py": "a = 1\n", "tests/test_b.py": "b = 1\n", "scripts/release.py": "r = 1\n", "README.md": "hi\n" });

      const discovery = await discoverPacks(root, store(temporaryHome()));

      expect(discovery.recommended).toEqual([]);
      expect(discovery.nothingFits).toEqual({
        fileCount: 4,
        endings: [{ ending: ".py", fileCount: 3 }, { ending: ".md", fileCount: 1 }],
        notScanned: [],
        git: false,
        stoppedEarly: false,
        nearMisses: [{ name: "Python", fileCount: 3, excludedBy: [{ glob: "tests/", fileCount: 2 }, { glob: "scripts/", fileCount: 1 }] }],
        packs: [{ id: "python", name: "Python", files: ["*.py", "*.pyi"], dependencies: [] }, { id: "sql", name: "SQL", files: ["*.sql"], dependencies: [] }],
      });
    });

    it("names the folder it did not scan when that held the only source file", async () => {
      const root = project({ "fixtures/app.py": "app = 1\n" });

      const discovery = await discoverPacks(root, store(temporaryHome()));

      expect(discovery.nothingFits).toMatchObject({ endings: [], notScanned: [{ folder: "fixtures" }], nearMisses: [] });
    });

    it("explains nothing when a pack fits, or when there is no repository to scan", async () => {
      const root = project({ "src/app.py": "app = 1\n", "tests/test_app.py": "t = 1\n" });

      const fits = await discoverPacks(root, store(temporaryHome()));
      const unscanned = await discoverPacks(undefined, store(temporaryHome()));

      expect(fits.recommended.map(found => found.pack.id)).toEqual(["python"]);
      expect(fits.nothingFits).toBeUndefined();
      expect(unscanned.nothingFits).toBeUndefined();
    });

    it("explains nothing when the only pack that fits has no rules yet: that reason is the whole answer", async () => {
      // Rerail's Rust pack, and its SQL pack as it would be published before any of its rules is ready.
      const packsRoot = temporaryHome();
      for (const id of ["rust", "sql"]) cpSync(repositoryPath("packs", id), join(packsRoot, id), { recursive: true, filter: source => !source.includes("upstream") });
      const packJson = join(packsRoot, "sql", "pack.json");
      writeFileSync(packJson, JSON.stringify({ ...JSON.parse(readFileSync(packJson, "utf8")) as Record<string, unknown>, rules: [] }));
      const root = project({ "db/schema.sql": "select 1;\n" });

      const discovery = await discoverPacks(root, directoryPackStore(packsRoot, ["rust", "sql"], temporaryHome()));

      expect(discovery.withoutRules.map(found => [found.pack.id, found.match !== undefined])).toEqual([["sql", true]]);
      expect(discovery.recommended).toEqual([]);
      expect(discovery.nothingFits).toBeUndefined();
    });

    it("explains nothing when no pack could be fetched", async () => {
      const root = project({ "tests/test_a.py": "a = 1\n" });
      const offline: PackStore = {
        ...store(temporaryHome()),
        fetch: async ids => ({ fetched: [], problems: ids.map(id => ({ packageName: `@neralabs/rerail-pack-${id}`, reason: "npm could not reach the registry (ENOTFOUND)" })), release: async () => {} }),
      };

      const discovery = await discoverPacks(root, offline);

      expect(discovery.available).toEqual([]);
      expect(discovery.nothingFits).toBeUndefined();
    });
  });
});

describe("installedPackagesOf", () => {
  it("names every installed package holding a pack id, whoever publishes it, and only those", () => {
    const home = temporaryHome();
    installPackDirectory(VALID, "valid", home);
    installPackDirectory(thirdPartyPack(join(home, "copies"), "rerail-pack-valid", "valid"), "rerail-pack-valid", home);
    installPackDirectory(thirdPartyPack(join(home, "copies"), "@acme/rerail-pack-valid", "valid"), "@acme/rerail-pack-valid", home);
    installPackDirectory(thirdPartyPack(join(home, "copies"), "@acme/rerail-pack-other", "other"), "@acme/rerail-pack-other", home);

    expect(installedPackagesOf("valid", home)).toEqual(["@acme/rerail-pack-valid", "@neralabs/rerail-pack-valid", "rerail-pack-valid"]);
    expect(installedPackagesOf("missing", home)).toEqual([]);
  });
});

describe("parsePackVersions", () => {
  it("reads each <id>@<version> entry, prerelease versions included, and a pack named twice at one version once", () => {
    expect(parsePackVersions("typescript@0.1.1,complexity@0.1.2-next.0,typescript@0.1.1")).toEqual([
      typescriptAt("0.1.1"),
      { packageName: "@neralabs/rerail-pack-complexity", id: "complexity", version: "0.1.2-next.0" },
    ]);
  });

  it("reads a pack's package name, a third party's included, as that package", () => {
    expect(parsePackVersions("@acme/rerail-pack-sql@1.0.0,rerail-pack-lint@0.2.0,@neralabs/rerail-pack-typescript@0.1.1")).toEqual([
      { packageName: "@acme/rerail-pack-sql", id: "sql", version: "1.0.0" },
      { packageName: "rerail-pack-lint", id: "lint", version: "0.2.0" },
      typescriptAt("0.1.1"),
    ]);
  });

  it("refuses an entry without a version, naming it", () => {
    expect(() => parsePackVersions("complexity@0.1.1,typescript")).toThrow(/<id>@<version>.*not typescript$/u);
  });

  it.each(["typescript@01.2.3", "typescript@1.0.0-a..b", "@acme/sql@1.0.0"])("refuses %s, not a pack at a version semver reads", entry => {
    expect(() => parsePackVersions(entry)).toThrow(`<id>@<version> or <package>@<version>, for example typescript@0.1.1, not ${entry}`);
  });

  it("takes any well-formed pack id, a project's own included, and refuses one named at two versions", () => {
    expect(parsePackVersions("acme-conventions@1.0.0")).toEqual([{ packageName: "@neralabs/rerail-pack-acme-conventions", id: "acme-conventions", version: "1.0.0" }]);
    expect(() => parsePackVersions("typescript@0.1.1,typescript@0.1.2")).toThrow("typescript is named twice, at 0.1.1 and 0.1.2");
  });
});
