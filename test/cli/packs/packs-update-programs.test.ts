import { existsSync, mkdirSync, mkdtempSync, readdirSync, realpathSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterAll, expect, it, vi } from "vitest";
// The calibrated repository's preparation, passed through and watched.
const prepares = vi.hoisted(() => vi.fn<(databasePath: string, folder: string, home: string) => void>());
vi.mock("../../../src/engine/rr/programs/rr-checkout-programs.js", async (importOriginal) => {
  const actual = await importOriginal<{ prepareCheckoutPrograms: (databasePath: string, folder: string, home: string) => Promise<void> }>();
  return { ...actual, prepareCheckoutPrograms: async (databasePath: string, folder: string, home: string) => {
    prepares(databasePath, folder, home);
    await actual.prepareCheckoutPrograms(databasePath, folder, home);
  } };
});
import { runPacksCommand } from "../../../src/cli/packs-cli.js";
import { PACK_RULE_TIMEOUT } from "../../support/engine/pack-rerail-rule.js";
import { installPackDirectory, linkingPackStore, pythonPackOf } from "../../support/installed-packs.js";
import { removeFolder } from "../../support/platform/remove-folder.js";
import { setUpTestRepository } from "../../support/repository-rules.js";

const home = realpathSync(mkdtempSync(join(tmpdir(), "rr-packs-update-")));
afterAll(() => removeFolder(home));

it("prepares the programs of the repository `rerail packs calibrate` changed, and none on a dry run", async () => {
  vi.stubEnv("RERAIL_HOME", home);
  const repo = join(home, "calibrated");
  mkdirSync(repo);
  setUpTestRepository(repo, { packs: ["python"] });
  const printed = vi.spyOn(process.stdout, "write").mockImplementation(() => true);
  try {
    const store = linkingPackStore(home, {});
    expect(await runPacksCommand(["calibrate", "--repo", repo, "--dry-run"], () => "", store)).toBe(0);
    expect(await runPacksCommand(["calibrate", "--repo", repo], () => "", store)).toBe(0);
    expect(prepares.mock.calls).toEqual([[join(home, "rerail.sqlite"), repo, home]]);
  } finally {
    printed.mockRestore();
  }
});

it("prepares an installed pack with no program stored for this engine, as `rerail update` ends, and removes it with the pack", { timeout: PACK_RULE_TIMEOUT }, async () => {
  vi.stubEnv("RERAIL_HOME", home);
  // Linked as `rerail packs add <folder>` leaves it, with nothing prepared: npm has no newer version of it to offer.
  // At least 128 of the pack's first rules check one file at a time.
  installPackDirectory(pythonPackOf(join(home, "python"), [], 176), "python", home);
  const images = join(home, "rr-programs");
  expect(existsSync(images)).toBe(false);
  const store = linkingPackStore(home, {});
  expect(await runPacksCommand(["update"], () => "", store)).toBe(0);
  expect(readdirSync(images)).toHaveLength(1);
  expect(await runPacksCommand(["remove", "python"], () => "", store)).toBe(0);
  expect(readdirSync(images)).toEqual([]);
});

it("prepares the programs of the repository `rerail packs add` adds a pack to", { timeout: PACK_RULE_TIMEOUT }, async () => {
  vi.stubEnv("RERAIL_HOME", home);
  const repo = join(home, "added");
  mkdirSync(repo);
  setUpTestRepository(repo);
  prepares.mockClear();
  // Run in the repository's checkout, as a person adds a pack there.
  const cwd = vi.spyOn(process, "cwd").mockReturnValue(repo);
  const printed = vi.spyOn(process.stdout, "write").mockImplementation(() => true);
  try {
    const pack = pythonPackOf(join(home, "python-added"), ["bandit-b307-eval"]);
    expect(await runPacksCommand(["add", pack], () => "", linkingPackStore(home, {}))).toBe(0);
    expect(prepares.mock.calls).toEqual([[join(home, "rerail.sqlite"), repo, home]]);
  } finally {
    printed.mockRestore();
    cwd.mockRestore();
  }
});
