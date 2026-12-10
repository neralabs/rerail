import { mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { listRepositoryRules, loadRuleCatalog, lookupCheckout, openRerailDatabase } from "../../../src/engine/index.js";
import { installPackDirectory, removeInstalledPacks } from "../../support/installed-packs.js";
import { removeFolderSync } from "../../support/platform/remove-folder.js";
import { setUpTestRepository } from "../../support/repository-rules.js";

const PACKS = join(resolve("."), "packs");
const folders: string[] = [];

afterEach(() => {
  removeInstalledPacks();
  for (const folder of folders.splice(0)) removeFolderSync(folder);
});

function workspace(): string {
  const folder = mkdtempSync(join(tmpdir(), "rerail-packs-"));
  folders.push(folder);
  return folder;
}

/** The ids of the rules the repository at `repo` has on. */
function enabledRuleIds(repo: string, databasePath: string): string[] {
  const database = openRerailDatabase(databasePath, { readonly: true });
  try {
    const checkout = lookupCheckout(database, repo)!;
    return listRepositoryRules(database, loadRuleCatalog(), checkout.repositoryKey).rules
      .filter(rule => rule.on)
      .map(rule => rule.id);
  } finally {
    database.close();
  }
}

describe("pack rules a repository turns on", () => {
  it("turns on the complexity rules for a Python repository", () => {
    const repo = workspace();
    installPackDirectory(join(PACKS, "complexity"), "complexity");
    const databasePath = setUpTestRepository(repo, { packs: ["complexity"] });
    expect(enabledRuleIds(repo, databasePath)).toContain("complexity-cyclomatic-python");
  });

  it("turns on the node rules for a JavaScript repository", () => {
    const repo = workspace();
    installPackDirectory(join(PACKS, "node"), "node");
    const databasePath = setUpTestRepository(repo, { packs: ["node"] });
    expect(enabledRuleIds(repo, databasePath)).toContain("node-no-deprecated-api");
  });
});
