/**
 * The daemon's catalogs through its file-system watch (`engineWorktreeWalks`, which keeps the rule file reads): a warm
 * catalog reads no file, and after another writer's edit, once the watch reports it, each catalog is what a read with
 * nothing kept gives. The writes are made in this process: the engine's watch is the system's, which tells no writer
 * from another, and no hook reports them.
 */
import { appendFileSync, cpSync, mkdirSync, mkdtempSync, realpathSync, writeFileSync } from "node:fs";
import type * as Fs from "node:fs";
import { execFileSync } from "node:child_process";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { sessionRuleCatalog } from "../../../../src/engine/catalog/packs-file/checkout-packs.js";
import { activeCoreVersion, installedPackDirectories, loadRuleCatalog, localSources, readRuleCatalog } from "../../../../src/engine/catalog/rule-catalog.js";
import { defaultRerailHome } from "../../../../src/engine/storage/rerail-home.js";
import type { RuleCatalog } from "../../../../src/engine/catalog/repository-model.js";
import { rerailRuleFiles } from "../../../../src/engine/catalog/rerail-rules/rerail-rule.js";
import { nativeTreeWatch } from "../../../../src/engine/code-rule/tree-watch.js";
import { unchangedRules } from "../../../../src/engine/rr/rr-rule-files.js";
import { engineWorktreeWalks } from "../../../../src/runtime/index.js";
import { installPackDirectory } from "../../../support/installed-packs.js";
import { fixturesPath } from "../../../support/oracles.js";
import { removeFolderSync } from "../../../support/platform/remove-folder.js";

/** The calls a check makes to read the disk: what a catalog kept by the watch makes none of. */
const disk = vi.hoisted(() => ({ reads: 0 }));
vi.mock("node:fs", async importOriginal => {
  const actual = await importOriginal<typeof Fs>();
  const counted = <Call extends (...args: never[]) => unknown>(call: Call): Call => ((...args: Parameters<Call>) => {
    disk.reads += 1;
    return call(...args);
  }) as Call;
  const { statSync, lstatSync, readFileSync: read, openSync, opendirSync, readdirSync } = actual;
  return { ...actual, statSync: counted(statSync), lstatSync: counted(lstatSync), readFileSync: counted(read), openSync: counted(openSync), opendirSync: counted(opendirSync), readdirSync: counted(readdirSync) };
});

const SAMPLE = fixturesPath("packs", "rr-sample");
const RULE = join("rules", "rr-sample-assert.rerail");
const LIBRARY = join("rules", "lib");
/** Reading a `.rerail` rule starts the runner's child, which takes seconds on a loaded machine. */
const CHILD_TIMEOUT = 120_000;

const cleanups: Array<() => void> = [];
afterEach(() => {
  for (const cleanup of cleanups.splice(0).reverse()) cleanup();
});

function folder(prefix: string): string {
  const root = realpathSync(mkdtempSync(join(tmpdir(), prefix)));
  cleanups.push(() => removeFolderSync(root));
  return root;
}

/** A rule that flags `code` in Python files. */
const needle = (id: string, code: string): unknown => ({
  format: "rerail.policy/v1", id, revision: 1, mode: "steer", description: `Keep ${code} out of Python files.`,
  scope: { include: ["**/*.py"], exclude: [] },
  clauses: [{ id: "needle", violation: { code, anchor: "witness.span", message: `No ${code}` }, forbid: { regex: { pattern: code, source: "file.content" } } }],
});

function writeRule(directory: string, id: string, code: string): void {
  mkdirSync(directory, { recursive: true });
  writeFileSync(join(directory, `${id}.json`), JSON.stringify(needle(id, code)));
}

function writePacksFile(root: string, packs: unknown): void {
  writeFileSync(join(root, ".rerail", "packs.json"), JSON.stringify({ schema: "rerail.packs/1", packs }));
}

/** The installed sample pack (linked from a folder of its own, as `rerail packs add <folder>` links it) and a checkout whose `.rerail/packs.json` lists `design/.rerail`. */
function scene(): { readonly pack: string; readonly checkout: string } {
  const pack = join(folder("rerail-watched-pack-"), "rr-sample");
  cpSync(SAMPLE, pack, { recursive: true });
  installPackDirectory(pack, "rr-sample");
  const checkout = folder("rerail-watched-checkout-");
  execFileSync("git", ["init", "--quiet"], { cwd: checkout });
  writeRule(join(checkout, "design", ".rerail", "rules"), "design-rule", "DESIGN");
  writeRule(join(checkout, "extra", ".rerail", "rules"), "extra-rule", "EXTRA");
  mkdirSync(join(checkout, ".rerail"));
  writePacksFile(checkout, [{ path: "design/.rerail", folders: ["design"] }]);
  return { pack, checkout };
}

/** The daemon's watch, keeping the rule file reads until the test ends. */
function watching(): void {
  const walks = engineWorktreeWalks();
  cleanups.push(() => walks.close());
}

const session = (checkout: string): RuleCatalog => sessionRuleCatalog(loadRuleCatalog(), checkout, []);

/** The checkout's catalog read with nothing kept: the installed packs read again, and a catalog no checkout's cache holds. */
function freshSession(checkout: string): RuleCatalog {
  const directories = installedPackDirectories();
  const installed = readRuleCatalog(directories, { coreVersion: activeCoreVersion(), compile: true, localSources: localSources(defaultRerailHome(), directories) });
  return sessionRuleCatalog({ ...installed }, checkout, []);
}

const edits: ReadonlyArray<readonly [string, (scene: { readonly pack: string; readonly checkout: string }) => void]> = [
  ["edits a .rerail rule file", ({ pack }) => appendFileSync(join(pack, RULE), "\n// an edit\n")],
  ["edits a file a rule includes", ({ pack }) => appendFileSync(join(pack, LIBRARY, "sample-calls.rerail"), "\n// an edit\n")],
  ["deletes the folder of the files rules include and makes it again, edited", ({ pack }) => {
    const kept = join(folder("rerail-watched-library-"), "lib");
    cpSync(join(pack, LIBRARY), kept, { recursive: true });
    removeFolderSync(join(pack, LIBRARY));
    cpSync(kept, join(pack, LIBRARY), { recursive: true });
    appendFileSync(join(pack, LIBRARY, "sample-calls.rerail"), "\n// made again\n");
  }],
  ["edits .rerail/packs.json", ({ checkout }) => writePacksFile(checkout, [{ path: "design/.rerail", folders: ["design"] }, { path: "extra/.rerail" }])],
  ["adds a rule to a folder .rerail/packs.json lists", ({ checkout }) => writeRule(join(checkout, "design", ".rerail", "rules"), "design-extra", "EXTRA")],
  ["writes .rerail/rerail.json with a range the running core falls outside", ({ checkout }) => writeFileSync(join(checkout, ".rerail", "rerail.json"), JSON.stringify({ core: ">=999.0.0" }))],
];

describe.runIf(nativeTreeWatch() !== undefined)("the daemon's catalogs, kept while its watch reports no change", { timeout: CHILD_TIMEOUT }, () => {
  it("read no rule file, pack or include while nothing changed, nor the .rerail files a check asks of", async () => {
    const { checkout } = scene();
    watching();
    const kept = session(checkout);
    const rules = [...kept.documents.values()].flatMap(document => (document.kind === "rerail" ? [{ id: document.rule.id, files: rerailRuleFiles(document.rule) }] : []));
    await vi.waitFor(() => {
      disk.reads = 0;
      expect(session(checkout)).toBe(kept);
      expect(unchangedRules(rules).failures).toEqual([]);
      expect(disk.reads).toBe(0);
    });
  });

  it.each(edits)("after another writer %s, are what a read with nothing kept gives", async (_edit, edit) => {
    const at = scene();
    watching();
    session(at.checkout);
    const before = session(at.checkout);
    edit(at);
    // The fresh read builds the checkout's catalogs over a copy of the installed one, which replaces what the checkout
    // keeps: it comes after the check, so the check meets the session catalog kept before the edit.
    await afterTheWatchHasIt(() => expect(session(at.checkout).digest).not.toBe(before.digest));
    expect(session(at.checkout).digest).toBe(freshSession(at.checkout).digest);
  });

  it("check .rerail/rerail.json's range again for another core version, with nothing changed on disk", async () => {
    const { checkout } = scene();
    const manifest = join(checkout, ".rerail", "rerail.json");
    writeFileSync(manifest, JSON.stringify({ core: ">=1.0.0" }));
    watching();
    const installed = loadRuleCatalog();
    const fits = sessionRuleCatalog(installed, checkout, [], "1.0.0");
    await vi.waitFor(() => {
      disk.reads = 0;
      expect(sessionRuleCatalog(installed, checkout, [], "1.0.0")).toBe(fits);
      expect(disk.reads).toBe(0);
    });
    expect(sessionRuleCatalog(installed, checkout, [], "0.9.0").skipped.slice(installed.skipped.length)).toEqual([
      { path: manifest, packageName: null, version: null, reason: "This repository needs Rerail >=1.0.0 (you have 0.9.0). Run rerail update." },
    ]);
  });
});

/**
 * `check`, once the engine's watch holds the change: Linux's take holds every change the kernel reported before it, so
 * the next check must pass; Windows' thread hands it over after the write returns, so a check passes once it has.
 */
async function afterTheWatchHasIt(check: () => void): Promise<void> {
  if (process.platform === "linux") check();
  else await vi.waitFor(check);
}
