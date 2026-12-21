import { existsSync, mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { installedPackRefreshPending } from "../../src/engine/index.js";
import { needsInstalledPackRefresh, refreshInstalledPacks } from "../../src/setup/index.js";
import { installPackDirectory, thirdPartyPack } from "../support/installed-packs.js";
import { removeFolderSync } from "../support/platform/remove-folder.js";

const roots: string[] = [];
afterEach(() => { for (const root of roots.splice(0)) removeFolderSync(root); });

function homeWithPack(): string {
  const home = mkdtempSync(join(tmpdir(), "rerail-refresh-"));
  roots.push(home);
  const pack = thirdPartyPack(join(home, "source"), "@acme/rerail-pack-checks", "checks");
  installPackDirectory(pack, "@acme/rerail-pack-checks", home, "1.0.0");
  return home;
}

describe("installed packs on first use of a core", () => {
  it.each([
    [["scan"], false, true], [["start"], false, true], [["setup"], false, true], [["install"], false, true],
    [["daemon", "start"], true, true], [["install", "--refresh"], true, false], [["packs", "update"], true, false],
    [["update"], false, false], [["update", "check"], false, false], [["config", "check"], false, false],
    [["config", "resolve"], false, false], [["config", "install"], false, false],
    [["config", "migrate", "--dry-run"], false, false], [["migrate", "--check"], false, false],
    [["migrate", "--dry-run"], false, false], [["scan", "--help"], false, false], [["install", "--remove"], false, false],
  ] as const)("%j managed=%s refreshes=%s", (args, managed, expected) => {
    expect(needsInstalledPackRefresh(args, managed)).toBe(expected);
  });

  it("plans no refresh and creates no home for a machine without installed packs", () => {
    const root = mkdtempSync(join(tmpdir(), "rerail-refresh-empty-"));
    roots.push(root);
    const home = join(root, "not-created");
    expect(installedPackRefreshPending(home, "0.3.4")).toBe(false);
    expect(existsSync(home)).toBe(false);
  });

  it("retries a failed refresh on the next invocation and records success per version", async () => {
    const home = homeWithPack();
    const results = [1, 0, 9, 0];
    const update = async () => results.shift()!;
    expect(installedPackRefreshPending(home, "0.3.4")).toBe(true);
    expect(existsSync(join(home, "locks"))).toBe(false);
    expect(await refreshInstalledPacks(home, "0.3.4", update)).toBe(1);
    expect(existsSync(join(home, "pack-refresh", "0.3.4.json"))).toBe(false);
    expect(await refreshInstalledPacks(home, "0.3.4", update)).toBe(0);
    expect(installedPackRefreshPending(home, "0.3.4")).toBe(false);
    expect(installedPackRefreshPending(home, "0.3.5")).toBe(true);
    expect(await refreshInstalledPacks(home, "0.3.4", update)).toBe(0);
    expect(await refreshInstalledPacks(home, "0.3.5", update)).toBe(9);
    expect(await refreshInstalledPacks(home, "0.3.5", update)).toBe(0);
    expect(results).toEqual([]);
  });

  it("records no completion when the update throws, and the next invocation can succeed", async () => {
    const home = homeWithPack();
    await expect(refreshInstalledPacks(home, "0.3.4", async () => { throw new Error("offline"); })).rejects.toThrow("offline");
    expect(existsSync(join(home, "pack-refresh", "0.3.4.json"))).toBe(false);
    expect(await refreshInstalledPacks(home, "0.3.4", async () => 0)).toBe(0);
  });

  it("retries after a failed explicit update even when an earlier first use succeeded", async () => {
    const home = homeWithPack();
    expect(await refreshInstalledPacks(home, "0.3.4", async () => 0)).toBe(0);
    expect(await refreshInstalledPacks(home, "0.3.4", async () => 1, { force: true })).toBe(1);
    expect(existsSync(join(home, "pack-refresh", "0.3.4.json"))).toBe(false);
    expect(await refreshInstalledPacks(home, "0.3.4", async () => 0)).toBe(0);
  });

  it("coordinates concurrent first runs and lets the updater's explicit update satisfy later first use", async () => {
    const home = homeWithPack();
    const entered = Promise.withResolvers<void>();
    const release = Promise.withResolvers<void>();
    const first = refreshInstalledPacks(home, "0.3.4", async () => { entered.resolve(); await release.promise; return 0; }, { force: true });
    await entered.promise;
    const second = refreshInstalledPacks(home, "0.3.4", async () => { throw new Error("already refreshed by updater"); });
    release.resolve();
    expect(await Promise.all([first, second])).toEqual([0, 0]);
    expect(await refreshInstalledPacks(home, "0.3.4", async () => { throw new Error("already refreshed"); })).toBe(0);
  });
});
