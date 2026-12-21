import { execFileSync } from "node:child_process";
import { chmodSync, mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
vi.mock("../../../../src/engine/catalog/rule-catalog.js", { spy: true });
import { listedPackCatalog, sessionRuleCatalog } from "../../../../src/engine/catalog/packs-file/checkout-packs.js";
import { runningCoreVersion, loadRuleCatalog } from "../../../../src/engine/catalog/rule-catalog.js";
import { loadCheckoutRuleSet } from "../../../../src/engine/catalog/rule-configuration.js";
import { CheckoutCatalogs } from "../../../../src/engine/code-rule/code-rule-dsl-catalog.js";
import { installPackDirectory } from "../../../support/installed-packs.js";
import { removeFolderSync } from "../../../support/platform/remove-folder.js";
import { setUpTestRepository } from "../../../support/repository-rules.js";

const roots: string[] = [];
afterEach(() => {
  for (const root of roots.splice(0)) removeFolderSync(root);
});

function folder(): string {
  const root = realpathSync(mkdtempSync(join(tmpdir(), "rerail-checkout-packs-")));
  roots.push(root);
  return root;
}

/** A rule that flags `code` in Python files. */
const needle = (id: string, code: string): unknown => ({
  format: "rerail.policy/v1", id, revision: 1, mode: "steer", description: `Keep ${code} out of Python files.`,
  scope: { include: ["**/*.py"], exclude: [] },
  clauses: [{ id: "needle", violation: { code, anchor: "witness.span", message: `No ${code}` }, forbid: { regex: { pattern: code, source: "file.content" } } }],
});

function writeRules(directory: string, rules: Record<string, string>): void {
  mkdirSync(directory, { recursive: true });
  for (const [rule, code] of Object.entries(rules)) writeFileSync(join(directory, `${rule}.json`), JSON.stringify(needle(rule, code)));
}

function writePacksFile(root: string, packs: unknown): void {
  mkdirSync(join(root, ".rerail"), { recursive: true });
  writeFileSync(join(root, ".rerail", "packs.json"), JSON.stringify({ schema: "rerail.packs/1", packs }));
}

/** The running Rerail in the tests of packs `.rerail/rerail.json` lists: the first release that reads them there. */
const READS_MANIFEST_PACKS = "0.3.2";

/** `.rerail/rerail.json` at `root` listing `packs`, in place of its `.rerail/packs.json`. */
function writeManifestPacks(root: string, packs: unknown): void {
  rmSync(join(root, ".rerail", "packs.json"), { force: true });
  writeFileSync(join(root, ".rerail", "rerail.json"), JSON.stringify({ core: ">=0.3.2-0", packs }));
}

/**
 * A checkout whose top level lists `design/.rerail` (rules in `rules/`) for `design` only; `ignored/.rerail` holds
 * rules no file lists, and its own `packs.json` lists `design/.rerail` too.
 */
function checkout(): string {
  const root = folder();
  execFileSync("git", ["init", "--quiet"], { cwd: root });
  writeRules(join(root, "design", ".rerail", "rules"), { "design-rule": "DESIGN" });
  writeRules(join(root, "ignored", ".rerail", "rules"), { "ignored-rule": "IGNORED" });
  writePacksFile(join(root, "ignored"), [{ path: "design/.rerail" }]);
  writePacksFile(root, [{ path: "design/.rerail", folders: ["design"] }]);
  return root;
}

describe("the packs a checkout's .rerail/packs.json keeps in the repository, in its sessions", () => {
  it("adds each listed folder as a pack attached at its folders, and nothing from a .rerail no top-level file lists", () => {
    const root = checkout();
    const catalog = sessionRuleCatalog(loadRuleCatalog(), root, []);
    const pack = catalog.packs.get("design-rerail");
    expect(pack).toMatchObject({ name: "design/.rerail", publisher: "folder", localSource: { kind: "folder", path: join(root, "design", ".rerail") }, checkoutFolders: ["design"] });
    expect(catalog.packOf.get("design-rule")).toBe("design-rerail");
    expect(catalog.documents.has("ignored-rule")).toBe(false);
  });

  it("is the same catalog until the file or a listed folder's rules change, and reads an edit at the next read", () => {
    const root = checkout();
    const installed = loadRuleCatalog();
    const first = listedPackCatalog(installed, root);
    expect(listedPackCatalog(installed, root)).toBe(first);
    writeRules(join(root, "design", ".rerail", "rules"), { "design-extra": "EXTRA" });
    const edited = listedPackCatalog(installed, root);
    expect(edited).not.toBe(first);
    expect(edited.packs.get("design-rerail")!.rules.map(rule => rule.id).sort()).toEqual(["design-extra", "design-rule"]);
    writePacksFile(root, []);
    expect(listedPackCatalog(installed, root).packs.has("design-rerail")).toBe(false);
  });

  it("leaves the packs out, saying why, for a file that does not parse or a listed folder that is not there", () => {
    const root = checkout();
    writePacksFile(root, [{ path: "design/.rerail" }, { path: "gone" }]);
    const catalog = listedPackCatalog(loadRuleCatalog(), root);
    expect(catalog.packs.has("design-rerail")).toBe(true);
    expect(catalog.skipped.map(entry => entry.reason)).toContain(".rerail/packs.json lists gone, which is not in the repository");
    writeFileSync(join(root, ".rerail", "packs.json"), "{");
    const broken = listedPackCatalog(loadRuleCatalog(), root);
    expect(broken.packs.has("design-rerail")).toBe(false);
    expect(broken.skipped.at(-1)!.reason).toMatch(/^\.rerail\/packs\.json is not valid JSON/u);
  });

  it("reads a listed folder that holds its rules itself without its packs.json, package.json or own .rerail", () => {
    const root = checkout();
    const shared = join(root, "shared");
    writeRules(shared, { "shared-rule": "SHARED" });
    writePacksFile(shared, [{ path: "design/.rerail" }]);
    writeFileSync(join(shared, "packs.json"), JSON.stringify({ schema: "rerail.packs/1", packs: [] }));
    writeFileSync(join(shared, "package.json"), JSON.stringify({ name: "shared", version: "1.0.0" }));
    writePacksFile(root, [{ path: "shared" }]);
    const catalog = listedPackCatalog(loadRuleCatalog(), root);
    expect(catalog.packs.get("shared")!.rules.map(rule => rule.id)).toEqual(["shared-rule"]);
    expect(catalog.skipped.filter(entry => entry.path.startsWith(shared))).toEqual([]);
  });

  it("runs a listed folder's rules in its folders only, as they are set", () => {
    const root = checkout();
    const databasePath = join(folder(), "rerail.sqlite");
    setUpTestRepository(root, {}, databasePath);
    const catalogs = new CheckoutCatalogs(databasePath);
    try {
      catalogs.refresh(root);
      const catalog = sessionRuleCatalog(loadRuleCatalog(), root, []);
      const rules = (path: string) => loadCheckoutRuleSet(catalogs.database, catalog, catalogs.checkout(root)!, { started: true, setUp: true, startedBy: "repository" }, [])
        .rulesFor(path).filter(rule => rule.source.packId === "design-rerail").map(rule => [rule.document.rule.id, rule.attachmentFolder, rule.mode]);
      expect(rules("design/a.py")).toEqual([["design-rule", "design", "steer"]]);
      expect(rules("web/a.py")).toEqual([]);
    } finally {
      catalogs.close();
    }
  });

  it("skips both .rerail/rules and .rerail/packs.json repository packs with a single skipped entry when .rerail/rerail.json excludes the running Rerail", () => {
    const root = checkout();
    writeRules(join(root, ".rerail", "rules"), { "own-rule": "OWN" });
    const manifestPath = join(root, ".rerail", "rerail.json");
    writeFileSync(manifestPath, JSON.stringify({ core: ">=99.0.0" }));
    const installed = loadRuleCatalog();

    const gated = sessionRuleCatalog(installed, root, [], "0.2.7");
    expect(gated.packs.has("design-rerail")).toBe(false);
    expect(gated.packs.has("worktree")).toBe(false);
    expect(gated.skipped.slice(installed.skipped.length)).toEqual([
      {
        path: manifestPath,
        packageName: null,
        version: null,
        reason: "This repository needs Rerail >=99.0.0 (you have 0.2.7). Run rerail update.",
      },
    ]);

    // Lowering the floor to a satisfied range reloads both .rerail/packs.json repository packs and .rerail/rules.
    writeFileSync(manifestPath, JSON.stringify({ core: ">=0.1.0" }));
    const loaded = sessionRuleCatalog(installed, root, [], "0.2.7");
    expect(loaded.packs.has("design-rerail")).toBe(true);
    expect(loaded.packs.has("worktree")).toBe(true);
    expect(loaded.skipped.slice(installed.skipped.length)).toEqual([]);
  });

  it("runs the packs .rerail/rerail.json lists, naming that file, and sees an edit to them at the next read", () => {
    const root = checkout();
    writeManifestPacks(root, [{ path: "design/.rerail", folders: ["design"] }]);
    const installed = loadRuleCatalog();
    const first = sessionRuleCatalog(installed, root, [], READS_MANIFEST_PACKS);
    expect(first.packs.get("design-rerail")).toMatchObject({ checkoutFolders: ["design"], reason: "listed in .rerail/rerail.json", listedPath: "design/.rerail" });
    writeManifestPacks(root, []);
    expect(listedPackCatalog(installed, root, READS_MANIFEST_PACKS).packs.has("design-rerail")).toBe(false);
    writeManifestPacks(root, [{ path: "design/.rerail" }, { path: "gone" }]);
    const edited = listedPackCatalog(installed, root, READS_MANIFEST_PACKS);
    expect(edited.packs.get("design-rerail")?.checkoutFolders).toEqual([""]);
    expect(edited.skipped.map(entry => entry.reason)).toContain(".rerail/rerail.json lists gone, which is not in the repository");
  });

  it("runs a referenced folder's own rules and packs in that folder, and sees an edit to its file at the next read", () => {
    const root = checkout();
    rmSync(join(root, ".rerail", "packs.json"));
    writeFileSync(join(root, ".rerail", "rerail.json"), JSON.stringify({ core: ">=0.3.2-0", configs: ["design"] }));
    writeFileSync(join(root, "design", ".rerail", "rerail.json"), JSON.stringify({ packs: [] }));
    writeRules(join(root, "design", "lib"), { "lib-rule": "LIB" });
    const installed = loadRuleCatalog();
    const first = listedPackCatalog(installed, root, READS_MANIFEST_PACKS);
    expect(first.packs.get("design-rerail")).toMatchObject({ checkoutFolders: ["design"], reason: "listed in design/.rerail/rerail.json", listedPath: "design/.rerail" });
    expect(first.packs.has("design-lib")).toBe(false);
    expect(listedPackCatalog(installed, root, READS_MANIFEST_PACKS)).toBe(first);
    writeFileSync(join(root, "design", ".rerail", "rerail.json"), JSON.stringify({ packs: [{ path: "lib", folders: ["lib"] }] }));
    const edited = listedPackCatalog(installed, root, READS_MANIFEST_PACKS);
    expect(edited.packs.get("design-lib")).toMatchObject({ checkoutFolders: ["design/lib"], reason: "listed in design/.rerail/rerail.json", listedPath: "design/lib" });
  });

  /** A checkout whose top level references `web`, whose own file lists no pack; `web/.rerail/rules` holds `rules`. */
  function referencing(rules: Record<string, string>): string {
    const root = folder();
    execFileSync("git", ["init", "--quiet"], { cwd: root });
    mkdirSync(join(root, ".rerail"));
    writeFileSync(join(root, ".rerail", "rerail.json"), JSON.stringify({ core: ">=0.3.2-0", configs: ["web"] }));
    mkdirSync(join(root, "web", ".rerail", "rules"), { recursive: true });
    writeFileSync(join(root, "web", ".rerail", "rerail.json"), JSON.stringify({ packs: [] }));
    writeRules(join(root, "web", ".rerail", "rules"), rules);
    return root;
  }

  it("keeps the top level's rule and leaves out a folder's rules that reuse its id, naming the folder's file, until the top level's is gone", () => {
    const root = referencing({ "no-secrets": "MATCHESNOTHING", "web-rule": "WEB" });
    writeRules(join(root, ".rerail", "rules"), { "no-secrets": "SECRET" });
    const installed = loadRuleCatalog();
    const catalog = sessionRuleCatalog(installed, root, [], READS_MANIFEST_PACKS);
    expect(catalog.packOf.get("no-secrets")).toBe("worktree");
    expect(catalog.packs.has("web-rerail")).toBe(false);
    expect(catalog.skipped).toContainEqual({
      path: join(root, "web", ".rerail"), packageName: null, version: null,
      reason: expect.stringMatching(/^web\/\.rerail\/rerail\.json brings in the rule no-secrets \(in web\/\.rerail\), which the top level's \.rerail\/rules\/no-secrets\.json already holds: /u),
    });
    rmSync(join(root, ".rerail", "rules", "no-secrets.json"));
    expect(listedPackCatalog(installed, root, READS_MANIFEST_PACKS).packOf.get("no-secrets")).toBe("web-rerail");
  });

  it("reports a folder two files reference, naming both, and runs none of its rules twice", () => {
    const root = referencing({ "web-rule": "WEB" });
    writeFileSync(join(root, ".rerail", "rerail.json"), JSON.stringify({ core: ">=0.3.2-0", configs: ["web", "web/api"] }));
    writeFileSync(join(root, "web", ".rerail", "rerail.json"), JSON.stringify({ packs: [], configs: ["api"] }));
    mkdirSync(join(root, "web", "api", ".rerail"), { recursive: true });
    writeFileSync(join(root, "web", "api", ".rerail", "rerail.json"), JSON.stringify({ packs: [] }));
    writeRules(join(root, "web", "api", ".rerail", "rules"), { "api-rule": "API" });
    const installed = loadRuleCatalog();
    const catalog = listedPackCatalog(installed, root, READS_MANIFEST_PACKS);
    expect([...catalog.packs.keys()].filter(id => id.startsWith("web-"))).toEqual([]);
    expect(catalog.skipped.slice(installed.skipped.length)).toEqual([{
      path: join(root, "web", ".rerail", "rerail.json"), packageName: null, version: null,
      reason: "web/.rerail/rerail.json lists web/api in configs, and so does .rerail/rerail.json: a folder's configuration is referenced from one place, so remove one of the references",
    }]);
  });

  it("takes a published pack a referenced folder lists out of the catalog when the top level's rules hold one of its rule ids, and runs the top level's", () => {
    const home = folder();
    const pack = join(folder(), "needles");
    writeRules(join(pack, "rules"), { "no-secrets": "MATCHESNOTHING", "needles-alpha": "ALPHA" });
    writeFileSync(join(pack, "package.json"), JSON.stringify({ name: "@neralabs/rerail-pack-needles", version: "1.0.0", files: ["pack.json", "rules"], peerDependencies: { "@neralabs/rerail": ">=0.1.0-0" } }));
    writeFileSync(join(pack, "pack.json"), JSON.stringify({
      format: "rerail.rule-pack/v1", id: "needles", name: "Needles", category: "language", covers: "Test needles.", reason: "matches Python",
      match: { any: [{ files: ["**/*.py"], label: "*.py files" }] },
      rules: ["no-secrets", "needles-alpha"].map(id => ({ id, document: `rules/${id}.json`, title: id, group: "needles" })),
    }));
    installPackDirectory(pack, "@neralabs/rerail-pack-needles", home, "1.0.0");
    const installed = loadRuleCatalog(home);
    expect(installed.packOf.get("no-secrets")).toBe("needles");

    const root = referencing({});
    writeFileSync(join(root, "web", ".rerail", "rerail.json"), JSON.stringify({ packs: [{ id: "needles", version: "1.0.0" }] }));
    writeRules(join(root, ".rerail", "rules"), { "no-secrets": "SECRET" });
    const catalog = sessionRuleCatalog(installed, root, [], READS_MANIFEST_PACKS);
    expect({ secrets: catalog.packOf.get("no-secrets"), alpha: catalog.documents.has("needles-alpha"), needles: catalog.packs.has("needles") })
      .toEqual({ secrets: "worktree", alpha: false, needles: false });
    expect(catalog.skipped).toContainEqual({
      path: join(root, "web", ".rerail", "rerail.json"), packageName: "@neralabs/rerail-pack-needles", version: "1.0.0",
      reason: expect.stringMatching(/^web\/\.rerail\/rerail\.json brings in the rule no-secrets \(in @neralabs\/rerail-pack-needles@1\.0\.0\), which the top level's \.rerail\/rules\/no-secrets\.json already holds: /u),
    });
    // Listed at the top level, the pack is the top level's own: it runs.
    writeFileSync(join(root, ".rerail", "rerail.json"), JSON.stringify({ core: ">=0.3.2-0", packs: [{ id: "needles", version: "1.0.0" }], configs: ["web"] }));
    writeFileSync(join(root, "web", ".rerail", "rerail.json"), JSON.stringify({ packs: [] }));
    rmSync(join(root, ".rerail", "rules", "no-secrets.json"));
    expect(listedPackCatalog(installed, root, READS_MANIFEST_PACKS).packOf.get("no-secrets")).toBe("needles");
  });

  it("sees a referenced file added and one removed at the next read", () => {
    const root = referencing({ "web-rule": "WEB" });
    rmSync(join(root, "web", ".rerail", "rerail.json"));
    const installed = loadRuleCatalog();
    const missing = ".rerail/rerail.json lists web in configs, which holds no web/.rerail/rerail.json";
    expect(listedPackCatalog(installed, root, READS_MANIFEST_PACKS).skipped.map(entry => entry.reason)).toContain(missing);
    writeFileSync(join(root, "web", ".rerail", "rerail.json"), JSON.stringify({ packs: [] }));
    expect(listedPackCatalog(installed, root, READS_MANIFEST_PACKS).packs.has("web-rerail")).toBe(true);
    rmSync(join(root, "web", ".rerail", "rerail.json"));
    const removed = listedPackCatalog(installed, root, READS_MANIFEST_PACKS);
    expect(removed.packs.has("web-rerail")).toBe(false);
    expect(removed.skipped.map(entry => entry.reason)).toContain(missing);
  });

  it("runs no own rules for a referenced folder whose .rerail/rules holds no rule document, and leaves nothing out", () => {
    const root = referencing({});
    writeFileSync(join(root, "web", ".rerail", "rules", "README.md"), "");
    const installed = loadRuleCatalog();
    const catalog = listedPackCatalog(installed, root, READS_MANIFEST_PACKS);
    expect(catalog.packs.has("web-rerail")).toBe(false);
    expect(catalog.skipped.slice(installed.skipped.length)).toEqual([]);
  });

  it.each([
    {
      name: "a reference with a NUL in it",
      edit: (root: string) => writeFileSync(join(root, ".rerail", "rerail.json"), JSON.stringify({ core: ">=0.3.2-0", configs: ["a\u0000b"] })),
      reason: '.rerail/rerail.json configs[0] "a\\u0000b" has a control character',
    },
    ...process.platform === "win32" || process.getuid?.() === 0 ? [] : [{
      name: "a referenced file it may not read",
      edit: (root: string) => chmodSync(join(root, "web", ".rerail", "rerail.json"), 0o000),
      reason: expect.stringMatching(/^web\/\.rerail\/rerail\.json cannot be read: .*EACCES/u),
    }],
  ])("leaves the packs out with why, and does not throw, for $name", ({ edit, reason }) => {
    const root = referencing({ "web-rule": "WEB" });
    edit(root);
    try {
      const catalog = listedPackCatalog(loadRuleCatalog(), root, READS_MANIFEST_PACKS);
      expect(catalog.packs.has("web-rerail")).toBe(false);
      expect(catalog.skipped.map(entry => entry.reason)).toContainEqual(reason);
    } finally {
      chmodSync(join(root, "web", ".rerail", "rerail.json"), 0o644);
    }
  });

  it("leaves every pack out of a checkout whose manifest and .rerail/packs.json both list packs, naming both files", () => {
    const root = checkout();
    writeFileSync(join(root, ".rerail", "rerail.json"), JSON.stringify({ core: ">=0.3.2-0", packs: [{ path: "design/.rerail" }] }));
    const catalog = listedPackCatalog(loadRuleCatalog(), root, READS_MANIFEST_PACKS);
    expect(catalog.packs.has("design-rerail")).toBe(false);
    expect(catalog.skipped.at(-1)).toMatchObject({
      path: join(root, ".rerail", "packs.json"),
      reason: expect.stringMatching(/^\.rerail\/rerail\.json lists packs, and so does \.rerail\/packs\.json: /u),
    });
  });

  it("skips runningCoreVersion() on cache hits when no .rerail/rerail.json exists, and re-checks when a manifest appears or changes", () => {
    const installed = loadRuleCatalog();
    const publishedOnly = folder();
    execFileSync("git", ["init", "--quiet"], { cwd: publishedOnly });
    writePacksFile(publishedOnly, [{ id: "typescript", version: "0.2.0" }]);
    vi.mocked(runningCoreVersion).mockClear();
    expect(listedPackCatalog(installed, publishedOnly)).toBe(installed);
    expect(vi.mocked(runningCoreVersion)).not.toHaveBeenCalled();

    const root = checkout();
    const first = listedPackCatalog(installed, root);
    expect(first.packs.has("design-rerail")).toBe(true);

    // Repeated calls without .rerail/rerail.json hit the cache without reading runningCoreVersion().
    vi.mocked(runningCoreVersion).mockClear();
    expect(listedPackCatalog(installed, root)).toBe(first);
    expect(listedPackCatalog(installed, root)).toBe(first);
    expect(vi.mocked(runningCoreVersion)).not.toHaveBeenCalled();

    // Adding an unsatisfied manifest invalidates the cache, resolves runningCoreVersion(), and gates the checkout.
    const manifestPath = join(root, ".rerail", "rerail.json");
    writeFileSync(manifestPath, JSON.stringify({ core: ">=99.0.0" }));
    const gated = listedPackCatalog(installed, root);
    expect(vi.mocked(runningCoreVersion)).toHaveBeenCalled();
    expect(gated.packs.has("design-rerail")).toBe(false);
    expect(gated.skipped.slice(installed.skipped.length)).toEqual([
      expect.objectContaining({ path: manifestPath }),
    ]);
    expect(listedPackCatalog(installed, root)).toBe(gated);

    // Updating the manifest to a satisfied range re-checks and reloads the repository pack.
    writeFileSync(manifestPath, JSON.stringify({ core: ">=0.1.0" }));
    const restored = listedPackCatalog(installed, root);
    expect(restored.packs.has("design-rerail")).toBe(true);
    expect(restored.skipped.slice(installed.skipped.length)).toEqual([]);
  });
});
