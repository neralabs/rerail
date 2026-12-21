import { existsSync, mkdirSync, mkdtempSync, readdirSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { openRerailDatabase, ruleSettings, setRuleSetting } from "../../../src/engine/index.js";
import { runPacksCommand } from "../../../src/cli/packs-cli.js";
import { expectStoredProgram, prepareRequestedPrograms } from "../../engine/rr/support/stored-program.js";
import { PACK_RULE_TIMEOUT } from "../../support/engine/pack-rerail-rule.js";
import { installPackDirectory, linkingPackStore, pythonPackOf } from "../../support/installed-packs.js";
import { removeFolder } from "../../support/platform/remove-folder.js";
import { setUpTestRepository } from "../../support/repository-rules.js";

let home: string;
beforeEach(() => {
  home = realpathSync(mkdtempSync(join(tmpdir(), "rr-packs-update-")));
});
afterEach(async () => {
  vi.unstubAllEnvs();
  await removeFolder(home);
});

it("prepares the programs of the repository `rerail packs calibrate` changed, and none on a dry run", async () => {
  vi.stubEnv("RERAIL_HOME", home);
  const repo = join(home, "calibrated");
  mkdirSync(repo);
  const id = "ruff-f822-undefined-export";
  installPackDirectory(pythonPackOf(join(home, "ruff"), [id, "ruff-e722-bare-except"]), "python");
  writeFileSync(join(repo, "ruff.toml"), '[lint]\nselect = ["ALL"]\nignore = ["F822"]\n');
  setUpTestRepository(repo, { packs: ["python"] });
  const printed = vi.spyOn(process.stdout, "write").mockReturnValue(true);
  const database = openRerailDatabase(join(home, "rerail.sqlite"), { readonly: true });
  const starts: (boolean | null | undefined)[] = [];
  const progress = vi.spyOn(process.stderr, "write").mockImplementation(line => {
    if (line === `Preparing pack rules for ${repo}…\n`) starts.push(database.select().from(ruleSettings).all().find(row => row.targetId === id)?.on);
    return true;
  });
  try {
    const store = linkingPackStore(home, {});
    expect(await runPacksCommand(["calibrate", "--repo", repo, "--dry-run"], () => "", store)).toBe(0);
    await prepareRequestedPrograms();
    expect(await runPacksCommand(["calibrate", "--repo", repo], () => "", store)).toBe(0);
    expect(starts).toEqual([]);
    await prepareRequestedPrograms();
    expect(starts).toEqual([false]);
    await expectStoredProgram(repo);
  } finally {
    database.$client.close();
    progress.mockRestore();
    printed.mockRestore();
  }
});

it("prepares an installed pack with no program stored for this engine, after `rerail update` returns, and removes it with the pack", { timeout: PACK_RULE_TIMEOUT }, async () => {
  vi.stubEnv("RERAIL_HOME", home);
  // Linked as `rerail packs add <folder>` leaves it, with nothing prepared: npm has no newer version of it to offer.
  installPackDirectory(pythonPackOf(join(home, "python"), ["bandit-b307-eval"]), "python", home);
  const images = join(home, "rr-programs");
  expect(existsSync(images)).toBe(false);
  const store = linkingPackStore(home, {});
  const progress = vi.spyOn(process.stderr, "write").mockReturnValue(true);
  try {
    expect(await runPacksCommand(["update"], () => "", store)).toBe(0);
    expect(existsSync(images)).toBe(false);
    await prepareRequestedPrograms();
    expect(progress).toHaveBeenCalledWith("Preparing the python pack's rules…\n");
  } finally {
    progress.mockRestore();
  }
  expect(readdirSync(images)).toHaveLength(1);
  expect(await runPacksCommand(["remove", "python"], () => "", store)).toBe(0);
  await prepareRequestedPrograms();
  expect(readdirSync(images)).toEqual([]);
});

it("prepares the programs of the repository `rerail packs add` adds a pack to", { timeout: PACK_RULE_TIMEOUT }, async () => {
  vi.stubEnv("RERAIL_HOME", home);
  const repo = join(home, "added");
  mkdirSync(repo);
  // The pack's installation prepares both rules. Only this checkout's preparation leaves just the eval rule.
  const repositoryKey = setUpTestRepository(repo);
  const database = openRerailDatabase(join(home, "rerail.sqlite"));
  try {
    setRuleSetting(database, { owner: { kind: "repository", repositoryKey }, folder: "", targetKind: "rule", targetId: "ruff-e722-bare-except", on: false, mode: null });
  } finally {
    database.$client.close();
  }
  const progress = vi.spyOn(process.stderr, "write").mockReturnValue(true);
  // Run in the repository's checkout, as a person adds a pack there.
  const cwd = vi.spyOn(process, "cwd").mockReturnValue(repo);
  const printed = vi.spyOn(process.stdout, "write").mockImplementation(() => true);
  try {
    const pack = pythonPackOf(join(home, "python-added"), ["bandit-b307-eval", "ruff-e722-bare-except"]);
    expect(await runPacksCommand(["add", pack], () => "", linkingPackStore(home, {}))).toBe(0);
    expect(existsSync(join(home, "rr-programs"))).toBe(false);
    await prepareRequestedPrograms();
    expect(progress).toHaveBeenCalledWith(`Preparing pack rules for ${repo}…\n`);
    await expectStoredProgram(repo);
  } finally {
    progress.mockRestore();
    printed.mockRestore();
    cwd.mockRestore();
  }
});
