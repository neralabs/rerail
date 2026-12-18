import { existsSync, mkdtempSync, readdirSync, realpathSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterAll, expect, it, vi } from "vitest";
import { runPacksCommand } from "../../../src/cli/packs-cli.js";
import { PACK_RULE_TIMEOUT } from "../../support/engine/pack-rerail-rule.js";
import { installPackDirectory, linkingPackStore, pythonPackOf } from "../../support/installed-packs.js";
import { removeFolder } from "../../support/platform/remove-folder.js";

const home = realpathSync(mkdtempSync(join(tmpdir(), "rr-packs-update-")));
afterAll(() => removeFolder(home));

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
