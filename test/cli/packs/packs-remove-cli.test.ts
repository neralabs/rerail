import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync } from "node:fs";
import { devNull, tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { installedPacksPrefix } from "../../../src/engine/index.js";
import { installPackDirectory, thirdPartyPack } from "../../support/installed-packs.js";
import { fixturesPath, repositoryPath } from "../../support/oracles.js";
import { removeFolderSync } from "../../support/platform/remove-folder.js";

const cli = repositoryPath("dist", "cli", "cli.js");
const validPackage = "@neralabs/rerail-pack-valid";
const alternatePackage = "@acme/rerail-pack-valid";
let home: string;

beforeEach(() => { home = mkdtempSync(join(tmpdir(), "rerail-packs-remove-")); });
afterEach(() => { removeFolderSync(home); });

function packs(...args: readonly string[]) {
  const result = spawnSync(process.execPath, [cli, "packs", ...args], {
    cwd: home,
    env: {
      ...process.env,
      RERAIL_HOME: home,
      RERAIL_AUTOSTART: "0",
      npm_config_offline: "true",
      npm_config_userconfig: devNull,
      npm_config_cache: join(home, "npm-cache"),
    },
    encoding: "utf8",
  });
  if (result.error !== undefined) throw result.error;
  return result;
}

function expectMissing({ status, stdout, stderr }: ReturnType<typeof packs>, target: string): void {
  expect.soft(status).toBe(1);
  expect.soft(stdout).toBe("");
  const lines = stderr.trimEnd().split(/\r?\n/u);
  expect.soft(lines).toHaveLength(1);
  expect.soft(lines[0]).toContain(target);
  expect.soft(lines[0]).toContain("not installed");
  expect.soft(lines[0]).toContain("rerail packs list");
}

function installValidPack(): void {
  const added = packs("add", fixturesPath("packs", "valid"));
  expect(added.status, added.stderr).toBe(0);
  expect(added.stdout).toContain("valid@");
}

function readPackManifest(): unknown {
  let text: string;
  try {
    text = readFileSync(join(installedPacksPrefix(home), "package.json"), "utf8");
  } catch (error) {
    if (error instanceof Error && "code" in error && error.code === "ENOENT") return {};
    throw error;
  }
  return JSON.parse(text);
}

function directDependencies(): object {
  const manifest = readPackManifest();
  if (typeof manifest !== "object" || manifest === null) throw new Error("Invalid npm package manifest");
  if (!("dependencies" in manifest)) return {};
  if (typeof manifest.dependencies !== "object" || manifest.dependencies === null) throw new Error("Invalid npm dependencies");
  return manifest.dependencies;
}

describe("rerail packs remove", () => {
  it("reports a missing pack id with a failing exit and a way to list installed packs", () => {
    expectMissing(packs("remove", "typscript"), "typscript");
  });

  it.each(["typscript", alternatePackage])("keeps installed packs when a request also names missing %s", target => {
    installValidPack();
    expectMissing(packs("remove", "valid", target), target);
    const listed = packs("list");
    expect(listed.status, listed.stderr).toBe(0);
    expect(listed.stdout.split(/\r?\n/u).some(line => line.trimStart().startsWith("valid@"))).toBe(true);
  });

  it("still refuses an argument that is neither a pack id nor a package name", () => {
    const result = packs("remove", "@acme/sql");
    expect(result.status).toBe(1);
    expect(result.stderr).toContain("by id or package");
  });

  it("still removes an installed pack by id and lists what remains", () => {
    installValidPack();
    const result = packs("remove", "valid");
    expect(result.status, result.stderr).toBe(0);
    expect(result.stdout).toContain("No rule packs are installed");
    const listed = packs("list");
    expect(listed.status, listed.stderr).toBe(0);
    expect(listed.stdout).not.toContain("valid@");
    expect(directDependencies()).not.toHaveProperty([validPackage]);
  });

  it("removes a third-party pack by id when only its npm record remains", () => {
    const folder = thirdPartyPack(join(home, "sources"), alternatePackage, "valid");
    removeFolderSync(installPackDirectory(folder, alternatePackage, home));
    expect(Object.keys(directDependencies())).toEqual([alternatePackage]);
    const result = packs("remove", "valid");
    expect.soft(result.status, result.stderr).toBe(0);
    expect(directDependencies()).not.toHaveProperty([alternatePackage]);
  });

  it("removes every recorded holder of an id even when only one has files", () => {
    installValidPack();
    const folder = thirdPartyPack(join(home, "sources"), alternatePackage, "valid");
    removeFolderSync(installPackDirectory(folder, alternatePackage, home));
    expect(directDependencies()).toHaveProperty([alternatePackage]);
    const result = packs("remove", "valid");
    expect(result.status, result.stderr).toBe(0);
    expect.soft(directDependencies()).not.toHaveProperty([validPackage]);
    expect.soft(directDependencies()).not.toHaveProperty([alternatePackage]);
    expect(result.stdout).toContain("No rule packs are installed");
  });
});
