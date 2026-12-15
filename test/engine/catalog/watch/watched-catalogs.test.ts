/**
 * The daemon's catalogs through its file-system watch (`engineWorktreeWalks`, which keeps the rule file reads): a warm
 * catalog reads no file, on the engine's watch told each platform, and after another writer's edit, once the watch
 * reports it, each catalog, and an edit's check of the `.rerail` rules, is what a read with nothing kept gives. The
 * writes are made in this process: the engine's
 * watch is the system's, which tells no writer from another, and no hook reports them.
 */
import { appendFileSync, cpSync, mkdirSync, mkdtempSync, realpathSync, writeFileSync } from "node:fs";
import type * as Fs from "node:fs";
import type * as FsPromises from "node:fs/promises";
import { execFileSync } from "node:child_process";
import { tmpdir } from "node:os";
import { join, sep } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { sessionRuleCatalog } from "../../../../src/engine/catalog/packs-file/checkout-packs.js";
import { RecordedRuleCache } from "../../../../src/engine/catalog/repository-rules/recorded-rules.js";
import { recordCheckout } from "../../../../src/engine/catalog/repository-registry.js";
import { activeCoreVersion, installedPackDirectories, loadRuleCatalog, localSources, readRuleCatalog } from "../../../../src/engine/catalog/rule-catalog.js";
import { watchRuleFiles } from "../../../../src/engine/catalog/watch/rule-file-reads.js";
import { PACKAGE_ROOT, RERAIL_PACKAGE_NAME } from "../../../../src/engine/package-root.js";
import { openRerailDatabase } from "../../../../src/engine/storage/database.js";
import { CURRENT_LINK, defaultRerailHome } from "../../../../src/engine/storage/rerail-home.js";
import type { RuleCatalog } from "../../../../src/engine/catalog/repository-model.js";
import { rerailRuleFiles } from "../../../../src/engine/catalog/rerail-rules/rerail-rule.js";
import { nativeTreeWatch } from "../../../../src/engine/code-rule/tree-watch.js";
import { unchangedRules } from "../../../../src/engine/rr/rr-rule-files.js";
import { engineWorktreeWalks } from "../../../../src/runtime/index.js";
import { StampTreeWatch } from "../../code-rule/worktree-walks/support/stamp-tree-watch.js";
import { installPackDirectory } from "../../../support/installed-packs.js";
import { fixturesPath } from "../../../support/oracles.js";
import { removeFolderSync } from "../../../support/platform/remove-folder.js";

/** Every call a check makes to `node:fs` and `node:fs/promises`, by name and first argument. */
const disk = vi.hoisted(() => {
  const calls: Array<readonly [string, unknown]> = [];
  /** `module` with each of its functions, not its classes, noting each call in `calls`. */
  const counted = <Module extends object>(module: Module): Module => Object.fromEntries(Object.entries(module).map(([name, value]) => [
    name,
    typeof value === "function" && /^[a-z]/u.test(name)
      ? Object.assign((...args: unknown[]): unknown => {
        calls.push([name, args[0]]);
        return (value as (...args: unknown[]) => unknown)(...args);
      }, value)
      : value,
  ])) as Module;
  return { calls, counted };
});
vi.mock("node:fs", async importOriginal => disk.counted(await importOriginal<typeof Fs>()));
vi.mock("node:fs/promises", async importOriginal => disk.counted(await importOriginal<typeof FsPromises>()));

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

/** What the scene's `.rerail/packs.json` lists: `design/.rerail`, and `later/.rerail`, which the scene does not make. */
const LISTED = [{ path: "design/.rerail", folders: ["design"] }, { path: "later/.rerail" }];

/**
 * The installed sample pack (linked from a folder of its own, as `rerail packs add <folder>` links it) and a checkout
 * with a rule in its `.rerail/rules/`, whose `.rerail/packs.json` lists `design/.rerail` and `later/.rerail`.
 */
function scene(): { readonly pack: string; readonly checkout: string } {
  const pack = join(folder("rerail-watched-pack-"), "rr-sample");
  cpSync(SAMPLE, pack, { recursive: true });
  installPackDirectory(pack, "rr-sample");
  const checkout = folder("rerail-watched-checkout-");
  execFileSync("git", ["init", "--quiet"], { cwd: checkout });
  writeRule(join(checkout, "design", ".rerail", "rules"), "design-rule", "DESIGN");
  writeRule(join(checkout, "extra", ".rerail", "rules"), "extra-rule", "EXTRA");
  writeRule(join(checkout, ".rerail", "rules"), "checkout-rule", "CHECKOUT");
  writePacksFile(checkout, LISTED);
  return { pack, checkout };
}

/** The daemon's watch, keeping the rule file reads until the test ends or the returned call lets go of it. */
function watching(): () => void {
  const walks = engineWorktreeWalks();
  let open = true;
  const close = (): void => {
    if (open) walks.close();
    open = false;
  };
  cleanups.push(close);
  return close;
}

/** The engine's watch, keeping the rule file reads as the daemon does on `platform`, until the test ends. */
function watchingAs(platform: NodeJS.Platform): void {
  // The describe runs only where the engine has its watch.
  const watch = nativeTreeWatch()!;
  cleanups.push(() => watch.close(), watchRuleFiles(watch, platform));
}

/** Each path the calls name, once and sorted: a call on a descriptor names none. */
const pathsIn = (calls: ReadonlyArray<readonly [string, unknown]>): string[] =>
  [...new Set(calls.flatMap(([, at]) => (typeof at === "string" ? [at] : [])))].sort();

const session = (checkout: string): RuleCatalog => sessionRuleCatalog(loadRuleCatalog(), checkout, []);

/** The `.rerail` rules of `catalog`, each with its files, as an edit's check asks of them (`unchangedRules`). */
const rerailRules = (catalog: RuleCatalog): Array<{ id: string; files: ReturnType<typeof rerailRuleFiles> }> =>
  [...catalog.documents.values()].flatMap(document => (document.kind === "rerail" ? [{ id: document.rule.id, files: rerailRuleFiles(document.rule) }] : []));

/**
 * A hook's catalog of the recorded checkout at `checkout`, built as the daemon's checkout catalogs build it
 * (`CheckoutCatalogs`): the installed packs, the rules recorded from its repository's checkouts (`RecordedRuleCache`,
 * at one time, inside the interval it reads its repository's other checkouts again), and its own.
 */
function hookCatalog(checkout: string): () => RuleCatalog {
  execFileSync("git", ["commit", "--quiet", "--allow-empty", "-m", "init"], { cwd: checkout });
  const database = openRerailDatabase(join(folder("rerail-watched-database-"), "rerail.sqlite"));
  cleanups.push(() => database.$client.close());
  const context = recordCheckout(database, checkout, "person");
  const recorded = new RecordedRuleCache(database, () => 0);
  return () => {
    const installed = loadRuleCatalog();
    return sessionRuleCatalog(installed, checkout, recorded.files(installed, context));
  };
}

/** The checkout's catalog read with nothing kept: the installed packs read again, and a catalog no checkout's cache holds. */
function freshSession(checkout: string): RuleCatalog {
  const directories = installedPackDirectories();
  const installed = readRuleCatalog(directories, { coreVersion: activeCoreVersion(), compile: true, localSources: localSources(defaultRerailHome(), directories) });
  return sessionRuleCatalog({ ...installed }, checkout, []);
}

/** What a catalog runs and what it leaves out: its digest does not hold the packs and manifests it skipped, or why. */
const view = (catalog: RuleCatalog): unknown => ({ digest: catalog.digest, skipped: catalog.skipped });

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
  ["edits .rerail/packs.json", ({ checkout }) => writePacksFile(checkout, [...LISTED, { path: "extra/.rerail" }])],
  ["adds a rule to a folder .rerail/packs.json lists", ({ checkout }) => writeRule(join(checkout, "design", ".rerail", "rules"), "design-extra", "EXTRA")],
  ["makes a folder .rerail/packs.json lists", ({ checkout }) => writeRule(join(checkout, "later", ".rerail", "rules"), "later-rule", "LATER")],
  ["adds a rule to the checkout's .rerail/rules/", ({ checkout }) => writeRule(join(checkout, ".rerail", "rules"), "checkout-extra", "MORE")],
  ["writes .rerail/rerail.json with a range the running core falls outside", ({ checkout }) => writeFileSync(join(checkout, ".rerail", "rerail.json"), JSON.stringify({ core: ">=999.0.0" }))],
];

describe.runIf(nativeTreeWatch() !== undefined)("the daemon's catalogs, kept while its watch reports no change", { timeout: CHILD_TIMEOUT }, () => {
  it.each(["linux", "win32", "darwin"] as const)("on %s, read only the active core's manifest at a hook while nothing changed, and the .rerail files a check asks of only where a kept digest can be older than a write", async platform => {
    const { checkout } = scene();
    writeFileSync(join(checkout, ".rerail", "rerail.json"), JSON.stringify({ core: ">=0.0.0" }));
    watchingAs(platform);
    const hook = hookCatalog(checkout);
    // No `current` in the test's Rerail home: the version is this package's, whose manifest is stamped after it.
    const core = new Set([join(defaultRerailHome(), CURRENT_LINK, "package.json"), join(PACKAGE_ROOT, "package.json")]);
    const coreStamp = ([name, at]: readonly [string, unknown]): boolean => name === "statSync" && typeof at === "string" && core.has(at);
    await vi.waitFor(() => {
      const kept = hook();
      const rules = rerailRules(kept);
      expect(rules).not.toEqual([]);
      unchangedRules(rules);
      disk.calls.length = 0;
      expect(hook()).toBe(kept);
      // Each time a hook asks for the core's version, it stamps the core's manifests, and nothing else.
      expect(disk.calls.filter(call => !coreStamp(call))).toEqual([]);
      disk.calls.length = 0;
      expect(unchangedRules(rules).failures).toEqual([]);
      // The edit guard reads each rule file and include from the disk where the watch hands a change over after the
      // write (Windows, macOS), and none where its take holds every change made before it (Linux).
      const files = [...new Set(rules.flatMap(rule => rule.files.map(file => file.path)))].sort();
      expect(pathsIn(disk.calls)).toEqual(platform === "linux" ? [] : files);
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
    await afterTheWatchHasIt(() => expect(view(session(at.checkout))).not.toEqual(view(before)));
    expect(view(session(at.checkout))).toEqual(view(freshSession(at.checkout)));
  });

  it("leave out of an edit's check the .rerail rule whose include another writer edited, as a check with nothing kept does", () => {
    const { pack } = scene();
    const stopWatching = watching();
    const rules = rerailRules(loadRuleCatalog());
    expect(unchangedRules(rules).failures).toEqual([]);
    appendFileSync(join(pack, LIBRARY, "sample-calls.rerail"), "\n// an edit\n");
    // Where the watch's take holds every change made before it (Linux), the check keeps each digest it read until the
    // watch reports a change; elsewhere it reads the disk. Either way it must find what a read of the disk finds.
    const checked = unchangedRules(rules);
    stopWatching();
    expect(checked.failures).not.toEqual([]);
    expect(checked).toEqual(unchangedRules(rules));
  });

  it("are read again for the core made active, with no rule file changed", async () => {
    const at = scene();
    watching();
    const before = session(at.checkout);
    await vi.waitFor(() => expect(session(at.checkout)).toBe(before));
    const current = join(defaultRerailHome(), CURRENT_LINK);
    mkdirSync(current);
    cleanups.push(() => removeFolderSync(current));
    writeFileSync(join(current, "package.json"), JSON.stringify({ name: RERAIL_PACKAGE_NAME, version: "0.0.1" }));
    const switched = view(session(at.checkout));
    expect(switched).not.toEqual(view(before));
    expect(switched).toEqual(view(freshSession(at.checkout)));
  });

  it("check .rerail/rerail.json's range again for another core version, with nothing changed on disk", async () => {
    const { checkout } = scene();
    const manifest = join(checkout, ".rerail", "rerail.json");
    writeFileSync(manifest, JSON.stringify({ core: ">=1.0.0" }));
    watching();
    const installed = loadRuleCatalog();
    const fits = sessionRuleCatalog(installed, checkout, [], "1.0.0");
    await vi.waitFor(() => {
      disk.calls.length = 0;
      expect(sessionRuleCatalog(installed, checkout, [], "1.0.0")).toBe(fits);
      expect(disk.calls).toEqual([]);
    });
    expect(sessionRuleCatalog(installed, checkout, [], "0.9.0").skipped.slice(installed.skipped.length)).toEqual([
      expect.objectContaining({ path: manifest, reason: expect.stringContaining("0.9.0") }),
    ]);
  });
});

describe("the installed catalog's reads", () => {
  it("watch neither the Rerail home's top folder nor one above it, with no packs folder or current there", () => {
    const home = folder("rerail-watched-home-");
    const watch = new StampTreeWatch();
    cleanups.push(watchRuleFiles(watch, "linux", home));
    loadRuleCatalog(home);
    expect([...watch.asked.keys()].filter(root => root === home || home.startsWith(`${root}${sep}`))).toEqual([]);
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
