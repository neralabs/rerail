/**
 * The daemon's catalogs through its file-system watch (`engineWorktreeWalks`, which keeps the rule file reads): a warm
 * catalog reads no file, on the engine's watch told each platform, and after another writer's edit, once the watch
 * reports it, each catalog, and an edit's check of the `.rerail` rules, is what a read with nothing kept gives. The
 * hook reports the editor's write to a.py, never the other writer's change to the rules. Both write in this process:
 * the system's watch tells no writer from another.
 */
import { appendFileSync, cpSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, renameSync, unlinkSync, writeFileSync } from "node:fs";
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
import type { AuditResult } from "../../../../src/engine/audit/audit.js";
import type { RuleFile } from "../../../../src/engine/catalog/worktree-pack.js";
import { CodeRuleBridge } from "../../../../src/engine/code-rule/code-rule-bridge.js";
import { CheckoutCatalogs } from "../../../../src/engine/code-rule/code-rule-dsl-catalog.js";
import { NativeCodeRuleEnforcer } from "../../../../src/engine/code-rule/code-rule-enforcer.js";
import type { CodeRuleViolation } from "../../../../src/engine/code-rule/code-rule.js";
import { nativeTreeWatch } from "../../../../src/engine/code-rule/tree-watch.js";
import { effectOf } from "../../../support/engine/tool-effects.js";
import { setUpTestRepository } from "../../../support/repository-rules.js";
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

const session = (checkout: string, recorded: RuleFile[] = []): RuleCatalog => sessionRuleCatalog(loadRuleCatalog(), checkout, recorded);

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
function freshSession(checkout: string, recorded: RuleFile[] = []): RuleCatalog {
  const directories = installedPackDirectories();
  const installed = readRuleCatalog(directories, { coreVersion: activeCoreVersion(), compile: true, localSources: localSources(defaultRerailHome(), directories) });
  return sessionRuleCatalog(installed, checkout, recorded);
}

/** The only edit the hook reports. A rule in the other writer's change alone flags the call in the second write. */
async function writePython(bridge: CodeRuleBridge, checkout: string, otherWrite?: () => Promise<void>): Promise<void> {
  const input = { path: "a.py" };
  const id = otherWrite === undefined ? "warm" : "edit";
  await bridge.begin(id, effectOf("write", input), input);
  writeFileSync(join(checkout, input.path), otherWrite === undefined ? "pass\n" : "TRACE()\n");
  await otherWrite?.();
  await bridge.finish(id);
  await bridge.settleGeneratedEdits();
  await bridge.settleUnwaitedChecks();
}

/** What a catalog runs and what it leaves out: its digest does not hold the packs and manifests it skipped, or why. */
const view = (catalog: RuleCatalog): unknown => ({ digest: catalog.digest, skipped: catalog.skipped });

type Scene = ReturnType<typeof scene>;

type OtherWrite = (at: Scene, recorded: RuleFile[]) => void;

function checked(results: AuditResult[]): CodeRuleViolation[] {
  // A catalog change can supersede an audit. Only a completed check can supply findings.
  expect(results.map(result => result.status)).toContain("completed");
  for (const result of results) {
    expect(result.failures ?? []).toEqual([]);
    expect(result.unlistedFailureCount ?? 0).toBe(0);
    expect(["completed", "superseded"]).toContain(result.status);
  }
  const superseded = results.filter(result => result.status === "superseded");
  expect(superseded.flatMap(result => result.violations ?? [])).toEqual([]);
  return results.flatMap(result => result.violations ?? []);
}

async function changeRules(at: Scene, recorded: RuleFile[], write: OtherWrite): Promise<void> {
  // On Linux the hook itself must see the write on its first read. Elsewhere let the watch's thread report it first.
  if (process.platform === "linux") return write(at, recorded);
  const before = view(session(at.checkout, recorded));
  write(at, recorded);
  await vi.waitFor(() => expect(view(session(at.checkout, recorded))).not.toEqual(before));
}

/** Each run has its own evaluator. Only the hook run sees a warm catalog. */
async function findings(at: Scene, database: string, recorded: RuleFile[], write?: OtherWrite): Promise<CodeRuleViolation[]> {
  const { checkout } = at;
  const rules = write === undefined ? freshSession : session;
  const catalogs = new CheckoutCatalogs(database, { checkoutRules: root => rules(root, recorded) });
  const results: AuditResult[] = [];
  let next = 0;
  const enforcer = new NativeCodeRuleEnforcer(catalogs.catalog(checkout), {
    workspaceRoot: checkout, steerDelivery: { requestSteer: async () => undefined },
    audits: {
      start: () => `audit-${++next}`,
      finish: (_, result) => results.push(result),
      progress() {},
      interrupt() {},
    },
  });
  const bridge = new CodeRuleBridge(checkout, enforcer);
  try {
    await bridge.openWorkspace("editor");
    if (write === undefined) await bridge.audit({ scope: "repository", mode: "log" });
    else {
      await writePython(bridge, checkout);
      expect(checked(results.splice(0))).toEqual([]);
      await writePython(bridge, checkout, () => changeRules(at, recorded, write));
    }
    return checked(results);
  } finally {
    await bridge.close();
    catalogs.close();
  }
}

const writers: ReadonlyArray<readonly [string, string, string, OtherWrite]> = [
  ["renames a new .rerail file over the old one", "rr-sample-assert", "A001", ({ pack }) => {
    const path = join(pack, RULE);
    writeFileSync(`${path}.new`, readFileSync(path, "utf8").replace(".test", 'A001(a) :- kind(a, "call").\n\n.test'));
    renameSync(`${path}.new`, path);
  }],
  ["deletes an include and makes it again", "rr-sample-print-call", "P001", ({ pack }) => {
    const path = join(pack, LIBRARY, "sample-calls.rerail");
    const library = readFileSync(path, "utf8");
    unlinkSync(path);
    writeFileSync(path, `${library}\nsample_call_named(c, "print") :- kind(c, "call"), field(c, "function", f), text(f, "TRACE").\n`);
  }],
  ["makes a folder .rerail/packs.json lists", "later-rule", "TRACE", ({ checkout }) => writeRule(join(checkout, "later", ".rerail", "rules"), "later-rule", "TRACE")],
  ["records a rule from another checkout", "other-rule", "TRACE", ({ checkout }, recorded) => {
    // A stored rule reaches the session without a write to this checkout or its installed packs.
    const checkoutPath = `${checkout}-other`;
    const name = "other-rule.json";
    const path = join(checkoutPath, ".rerail", "rules", name);
    const text = JSON.stringify(needle("other-rule", "TRACE"));
    recorded.push({ name, path, text, size: Buffer.byteLength(text), regular: true, recorded: { from: path, checkoutPath } });
  }],
];

const edits: ReadonlyArray<readonly [string, (at: Scene) => void]> = [
  ["deletes the folder of the files rules include and makes it again, edited", ({ pack }) => {
    const kept = join(folder("rerail-watched-library-"), "lib");
    cpSync(join(pack, LIBRARY), kept, { recursive: true });
    removeFolderSync(join(pack, LIBRARY));
    cpSync(kept, join(pack, LIBRARY), { recursive: true });
    appendFileSync(join(pack, LIBRARY, "sample-calls.rerail"), "\n// made again\n");
  }],
  ["edits .rerail/packs.json", ({ checkout }) => writePacksFile(checkout, [...LISTED, { path: "extra/.rerail" }])],
  ["adds a rule to a folder .rerail/packs.json lists", ({ checkout }) => writeRule(join(checkout, "design", ".rerail", "rules"), "design-extra", "EXTRA")],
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

  it.each(writers)("when another writer %s, the hook's findings for a.py match a fresh repository scan", async (_edit, ruleId, code, write) => {
    const at = scene();
    const database = join(folder("rerail-watched-database-"), "rerail.sqlite");
    execFileSync("git", ["commit", "--quiet", "--allow-empty", "-m", "init"], { cwd: at.checkout });
    setUpTestRepository(at.checkout, { packs: ["rr-sample"] }, database);
    const recorded: RuleFile[] = [];
    const stopWatching = watching();
    const actual = await findings(at, database, recorded, write);
    stopWatching();
    const full = await findings(at, database, recorded);
    expect(full).toMatchObject([{ ruleId, code, path: "a.py" }]);
    expect(actual).toEqual(full);
  });

  it.each(edits)("after another writer %s, are what a read with nothing kept gives", async (_edit, edit) => {
    const at = scene();
    const stopWatching = watching();
    session(at.checkout);
    const before = session(at.checkout);
    edit(at);
    const actual = await afterTheWatchHasIt(() => {
      const current = view(session(at.checkout));
      expect(current).not.toEqual(view(before));
      return current;
    });
    stopWatching();
    expect(actual).toEqual(view(freshSession(at.checkout)));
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

  it("load a pack at the next hook once its background reading lands, without a file change", async () => {
    scene();
    // Background reads stay on for the life of the daemon. Give it its own modules, including its watch.
    vi.resetModules();
    const reads = await import("../../../../src/engine/rr/rr-rule-reads.js");
    const { loadRuleCatalog: load } = await import("../../../../src/engine/catalog/rule-catalog.js");
    const { watchRuleFiles: watch } = await import("../../../../src/engine/catalog/watch/rule-file-reads.js");
    const tree = nativeTreeWatch()!;
    cleanups.push(() => tree.close(), watch(tree));
    reads.readRuleFilesInBackground();
    const before = reads.ruleFilesGeneration();
    await reads.withRuleFilesRead(() => {
      if (reads.ruleFilesGeneration() !== before) return;
      const pending = load();
      expect(pending.skipped).toMatchObject([{ beingRead: true }]);
      expect(pending.documents.has("rr-sample-assert")).toBe(false);
      expect(load()).toBe(pending);
    });
    expect(reads.ruleFilesGeneration()).toBeGreaterThan(before);
    expect(load().documents.has("rr-sample-assert")).toBe(true);
  });

  it("leave out the first home's packs on switching to an empty home with the same core", () => {
    const other = folder("rerail-watched-home-");
    scene();
    watching();
    const installed = loadRuleCatalog();
    expect(installed.packs.has("rr-sample")).toBe(true);
    expect(loadRuleCatalog()).toBe(installed);
    expect([...loadRuleCatalog(other).packs.keys()]).toEqual([]);
  });

  it("are read again for the core made active, with no rule file changed", async () => {
    const at = scene();
    const stopWatching = watching();
    const before = session(at.checkout);
    await vi.waitFor(() => expect(session(at.checkout)).toBe(before));
    const current = join(defaultRerailHome(), CURRENT_LINK);
    mkdirSync(current);
    cleanups.push(() => removeFolderSync(current));
    writeFileSync(join(current, "package.json"), JSON.stringify({ name: RERAIL_PACKAGE_NAME, version: "0.0.1" }));
    const switched = view(session(at.checkout));
    stopWatching();
    expect(switched).not.toEqual(view(before));
    expect(switched).toEqual(view(freshSession(at.checkout)));
  });

  it("pick up the first rule in a referenced folder, and drop its pack with the last, without an edit to either configuration file", async () => {
    const checkout = folder("rerail-watched-config-");
    const rules = join(checkout, "web", ".rerail", "rules");
    mkdirSync(join(checkout, ".rerail"));
    mkdirSync(rules, { recursive: true });
    writeFileSync(join(checkout, ".rerail", "rerail.json"), JSON.stringify({ core: ">=0.3.2-0", configs: ["web"] }));
    writeFileSync(join(checkout, "web", ".rerail", "rerail.json"), JSON.stringify({ packs: [] }));
    watching();
    const installed = readRuleCatalog([]);
    const catalog = (): RuleCatalog => sessionRuleCatalog(installed, checkout, [], "0.3.2");
    const empty = catalog();
    expect(empty.documents.has("web-rule")).toBe(false);
    expect(catalog()).toBe(empty);
    writeRule(rules, "web-rule", "WEB");
    await afterTheWatchHasIt(() => expect(catalog().documents.has("web-rule")).toBe(true));
    unlinkSync(join(rules, "web-rule.json"));
    await afterTheWatchHasIt(() => expect(view(catalog())).toEqual(view(empty)));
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
async function afterTheWatchHasIt(check: () => unknown): Promise<unknown> {
  return process.platform === "linux" ? check() : vi.waitFor(check);
}
