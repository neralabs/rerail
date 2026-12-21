import { execFileSync } from "node:child_process";
import { cpSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { beforeEach, describe, expect, it, vi } from "vitest";
import {
  addAttachment,
  loadCheckoutRuleSet,
  ruleConfigurationSignature,
  setRuleSetting,
} from "../../../src/engine/catalog/rule-configuration.js";
import type { RuleCatalog } from "../../../src/engine/catalog/repository-model.js";
import { exportRulesDump, importRulesDump } from "../../../src/engine/catalog/rule-bootstrap.js";
import { PACK_COMPILE_CHECKS_FILE } from "../../../src/engine/catalog/pack-compile-checks.js";
import { managedCoreVersion, installedPackDirectories, installedPacksPrefix, loadRuleCatalog, readRuleCatalog } from "../../../src/engine/catalog/rule-catalog.js";
import { copyRerailRuleToLibrary, getLibraryRule } from "../../../src/engine/catalog/rule-library.js";
import type { RuleMode } from "../../../src/engine/catalog/rule-mode.js";
import type { RerailDatabase } from "../../../src/engine/storage/database.js";
import { ruleSettings } from "../../../src/engine/storage/schema.js";
import { COLD_PACK_READ_MS, installPackDirectory, removeInstalledPacks, thirdPartyPack, uninstallPack } from "../../support/installed-packs.js";
import { fixturesPath, repositoryPath } from "../../support/oracles.js";
import {
  addRepository,
  checkout,
  codeRule,
  REPOSITORY,
  RUNNING,
  temporaryDatabase,
  temporaryDirectory,
} from "../../support/rule-configuration-builders.js";
import { CheckoutCatalogs } from "../../../src/engine/code-rule/code-rule-dsl-catalog.js";
import { physicalPath } from "../../../src/engine/catalog/checkout-control.js";
import { setUpTestRepository } from "../../support/repository-rules.js";
import { removeFolderSync } from "../../support/platform/remove-folder.js";
import { experimentOffMessage } from "../../../src/engine/experimental-features.js";

// The exemplar is a language only tests plan: the registry module lists it for this file, and the engine refuses it as a
// planned language (test/engine/support/exemplar-registry.ts, exemplar-engine.ts). Every other rule compiles in the
// real engine.
vi.mock("../../../src/engine/code-rule/code-rule-language-registry.generated.js", async () =>
  (await import("../support/exemplar-registry.js")).exemplarRegistryModule());
vi.mock("../../../src/engine/native/native.js", async importOriginal =>
  (await import("../support/exemplar-engine.js")).nativeRefusingExemplar(await importOriginal()));

type Json = Record<string, unknown>;

const readJson = (path: string): Json => JSON.parse(readFileSync(path, "utf8")) as Json;
const writeJson = (path: string, value: unknown): void => writeFileSync(path, `${JSON.stringify(value, null, 2)}\n`);

/** A copy of `source` (pack.json, package.json and its rules) in a temporary directory, for a case to edit. */
async function copyPack(source: string): Promise<string> {
  const directory = join(await temporaryDirectory(), "pack");
  for (const entry of ["pack.json", "package.json", "rules"]) cpSync(join(source, entry), join(directory, entry), { recursive: true });
  return directory;
}

/** Rewrites the JSON file at `directory/file` with `edit`. */
function editJson(directory: string, file: string, edit: (value: Json) => Json): void {
  const path = join(directory, file);
  writeJson(path, edit(readJson(path)));
}

/**
 * A copy of the complexity pack at `directory` with its Python rule as a JSON code rule (the rule as it was written
 * before the pack shipped `.rerail`, fixtures/host/code-rule-dsl/): the cases below break or replace a JSON document.
 */
function withJsonPythonRule(directory: string): string {
  cpSync(fixturesPath("host", "code-rule-dsl", `${PYTHON_RULE}.json`), join(directory, "rules", `${PYTHON_RULE}.json`));
  rmSync(join(directory, "rules", `${PYTHON_RULE}.rerail`));
  editJson(directory, "pack.json", pack => ({
    ...pack,
    rules: (pack.rules as Json[]).map(rule => (rule.id === PYTHON_RULE ? { ...rule, document: `rules/${PYTHON_RULE}.json` } : rule)),
  }));
  return directory;
}

const VALID = fixturesPath("packs", "valid");
const COMPLEXITY = repositoryPath("packs", "complexity");
/** This repository's complexity pack's version, which each pack release bumps. */
const COMPLEXITY_VERSION = (JSON.parse(readFileSync(join(COMPLEXITY, "package.json"), "utf8")) as { version: string }).version;
const PYTHON_RULE = "complexity-cyclomatic-python";

/** The ids of what `catalog` loaded, and each skipped pack's directory and reason. */
function summary(catalog: RuleCatalog) {
  return {
    packs: [...catalog.packs.keys()].sort(),
    skipped: catalog.skipped.map(({ path, reason }) => ({ path, reason })),
  };
}

beforeEach(() => {
  removeInstalledPacks();
});

describe("the shipped packs", () => {
  // Each pack in this repository reads whole: a pack with one document the catalog refuses is skipped, all its rules
  // with it (the 18 rules whose token tests carry `stored` once took the JavaScript, Python and TypeScript packs out).
  it("all read, none skipped", () => {
    const packs = readdirSync(repositoryPath("packs"), { withFileTypes: true }).filter(entry => entry.isDirectory()).map(entry => repositoryPath("packs", entry.name));
    const catalog = readRuleCatalog(packs);
    expect(catalog.skipped.map(skip => [skip.packageName, skip.reason.slice(0, 300)])).toEqual([]);
    expect(catalog.documents.has("typescript-eslint-explicit-member-accessibility")).toBe(true);
  }, COLD_PACK_READ_MS);
});

describe("the installed-pack catalog", () => {
  it("is empty in a fresh home: no packs, no rules, nothing skipped", () => {
    const catalog = loadRuleCatalog();

    expect(catalog.packs.size).toBe(0);
    expect(catalog.documents.size).toBe(0);
    expect(catalog.sources.size).toBe(0);
    expect(catalog.skipped).toEqual([]);
  });

  it("holds an installed pack with its version, reading only the documents pack.json lists", async () => {
    const directory = await copyPack(VALID);
    // A document in rules/ that pack.json does not list is not part of the pack.
    writeJson(join(directory, "rules", "unlisted.json"), codeRule("unlisted"));
    installPackDirectory(directory, "valid");

    const catalog = loadRuleCatalog();

    expect(catalog.packs.get("valid")).toMatchObject({ id: "valid", version: "0.1.0" });
    expect([...catalog.documents.keys()].sort()).toEqual(["assert-used", "pass-statement"]);
    expect([...catalog.sources.keys()].sort()).toEqual(["assert-used", "pass-statement"]);
    expect(catalog.sources.get("pass-statement")).toEqual(readJson(join(directory, "rules", "pass-statement.json")));
    expect(Object.fromEntries(catalog.packOf)).toEqual({ "assert-used": "valid", "pass-statement": "valid" });
    expect(catalog.skipped).toEqual([]);
  });

  it("holds a pack whose package.json names no licence, as a team's own pack that is never published", async () => {
    const directory = await copyPack(VALID);
    editJson(directory, "package.json", ({ license: _license, ...manifest }) => manifest);
    installPackDirectory(directory, "valid");

    const catalog = loadRuleCatalog();

    expect(catalog.packs.get("valid")).toMatchObject({ id: "valid", version: "0.1.0" });
    expect(catalog.skipped).toEqual([]);
  });

  describe("skips a broken pack with its reason and loads the others", () => {
    /**
     * Installs `valid` and a copy of `complexity` broken by `breakPack` in a Rerail home of the case's own; returns the
     * home and the copy's installed path. The catalog keeps what it read while its stamp is unchanged, and the stamp
     * holds a pack's install path and its files' times and sizes, not the folder the path links to: two cases' copies
     * linked at one path within one tick of the file system's clock would read as one. The home is the stamp's first
     * part, so no case can be given the catalog of the case before it.
     */
    async function installBroken(breakPack: (directory: string) => void): Promise<{ home: string; installed: string }> {
      const home = await temporaryDirectory();
      installPackDirectory(VALID, "valid", home);
      const directory = withJsonPythonRule(await copyPack(COMPLEXITY));
      breakPack(directory);
      return { home, installed: installPackDirectory(directory, "complexity", home, COMPLEXITY_VERSION) };
    }

    const cases: Array<{ name: string; breakPack: (directory: string) => void; reason: RegExp }> = [
      {
        name: "a core range that excludes the running core",
        breakPack: directory => editJson(directory, "package.json", manifest => ({ ...manifest, peerDependencies: { "@neralabs/rerail": ">=9.0.0" } })),
        reason: new RegExp(`^it needs a newer Rerail \\(>=9\\.0\\.0\\) than this one \\(${managedCoreVersion().replace(/\./gu, "\\.")}\\); \`rerail update\` installs the newest$`, "u"),
      },
      {
        name: "a pack.json the schema refuses",
        breakPack: directory => editJson(directory, "pack.json", pack => ({ ...pack, category: "toolkit" })),
        reason: /pack\.json: category /u,
      },
      {
        name: "a rule document the schema refuses, named with its first issue and not as the schema's JSON",
        breakPack: directory => editJson(directory, `rules/${PYTHON_RULE}.json`, rule => JSON.parse(JSON.stringify(rule).replaceAll('"language":"python"', '"language":"cobol"')) as Record<string, unknown>),
        reason: new RegExp(`^Rule pack complexity: rules/${PYTHON_RULE}\\.json \\S*language Invalid option: expected one of "python"\\|`, "u"),
      },
      // A pack made for a newer Rerail holds what this one cannot read. Its core range says so, and that is the reason
      // given: this Rerail's refusal of a field or a language it does not know tells the person nothing.
      {
        name: "a pack.json this core cannot read, in a pack whose core range leaves this core out",
        breakPack: directory => {
          editJson(directory, "package.json", manifest => ({ ...manifest, peerDependencies: { "@neralabs/rerail": ">=9.0.0" } }));
          editJson(directory, "pack.json", pack => ({ ...pack, category: "toolkit" }));
        },
        reason: /^it needs a newer Rerail \(>=9\.0\.0\) than this one \(.*\); `rerail update` installs the newest$/u,
      },
      {
        name: "a rule document this core cannot read, in a pack whose core range leaves this core out",
        breakPack: directory => {
          editJson(directory, "package.json", manifest => ({ ...manifest, peerDependencies: { "@neralabs/rerail": ">=9.0.0" } }));
          editJson(directory, `rules/${PYTHON_RULE}.json`, rule => JSON.parse(JSON.stringify(rule).replaceAll('"language":"python"', '"language":"cobol"')) as Record<string, unknown>);
        },
        reason: /^it needs a newer Rerail \(>=9\.0\.0\) than this one \(.*\); `rerail update` installs the newest$/u,
      },
      {
        name: "a pack.json without match",
        breakPack: directory => editJson(directory, "pack.json", ({ match: _match, ...pack }) => pack),
        reason: /pack\.json: match /u,
      },
      {
        name: "a package.json named for another pack",
        breakPack: directory => editJson(directory, "package.json", manifest => ({ ...manifest, name: "@neralabs/rerail-pack-other" })),
        reason: /^Rule pack complexity must be the package rerail-pack-complexity or @<scope>\/rerail-pack-complexity, not @neralabs\/rerail-pack-other$/u,
      },
      {
        name: "a package.json without the core range, named as missing",
        breakPack: directory => editJson(directory, "package.json", ({ peerDependencies: _range, ...manifest }) => manifest),
        reason: /^Rule pack complexity: package\.json peerDependencies is missing$/u,
      },
      {
        name: "a listed document that does not exist",
        breakPack: directory => rmSync(join(directory, "rules", `${PYTHON_RULE}.json`)),
        reason: new RegExp(`^Rule pack complexity lists ${PYTHON_RULE}, whose document rules/${PYTHON_RULE}\\.json does not exist$`, "u"),
      },
      {
        name: "a document whose id differs from the listing",
        breakPack: directory => editJson(directory, `rules/${PYTHON_RULE}.json`, rule => ({ ...rule, id: "something-else" })),
        reason: new RegExp(`^Rule pack complexity lists ${PYTHON_RULE}, but rules/${PYTHON_RULE}\\.json has id "something-else"$`, "u"),
      },
      {
        name: "a code rule the engine rejects",
        breakPack: directory => writeJson(join(directory, "rules", `${PYTHON_RULE}.json`), {
          ...codeRule(PYTHON_RULE),
          clauses: [{
            id: "broken",
            violation: { anchor: "witness.span", code: "BROKEN", message: "never" },
            forbid: { regex: { pattern: "(", source: "file.content" } },
          }],
        }),
        reason: new RegExp(`^this Rerail \\(${managedCoreVersion().replace(/\./gu, "\\.")}\\) cannot run its rule ${PYTHON_RULE}, so the pack may need a newer Rerail \\(\`rerail update\` installs the newest\\)\\. The engine says: `, "u"),
      },
      {
        name: "a conversation rule whose pattern the engine rejects",
        breakPack: directory => {
          writeJson(join(directory, "rules", `${PYTHON_RULE}.json`), {
            id: PYTHON_RULE,
            mode: "steer",
            match: { field: "input.command", regex: "(?<=npm )run" },
            sample: { source: "tool:*", boundary: "tool-call" },
            action: { content: "Run it another way." },
          });
          // A conversation rule's examples take no path, so the listing drops the code rule's.
          editJson(directory, "pack.json", pack => ({
            ...pack,
            rules: (pack.rules as Json[]).map(({ examples, ...rule }) => (rule.id === PYTHON_RULE || examples === undefined ? rule : { ...rule, examples })),
          }));
        },
        reason: new RegExp(`^this Rerail \\(${managedCoreVersion().replace(/\./gu, "\\.")}\\) cannot run its rule ${PYTHON_RULE}, so the pack may need a newer Rerail \\(\`rerail update\` installs the newest\\)\\. The engine says: match\\.regex `, "u"),
      },
    ];

    for (const { name, breakPack, reason } of cases) {
      it(`for ${name}`, async () => {
        const { home, installed } = await installBroken(breakPack);

        const catalog = loadRuleCatalog(home);

        expect(summary(catalog)).toEqual({ packs: ["valid"], skipped: [{ path: installed, reason: expect.stringMatching(reason) }] });
        expect(catalog.skipped[0]).toMatchObject({ packageName: expect.stringMatching(/^@neralabs\/rerail-pack-/u), version: COMPLEXITY_VERSION });
        expect([...catalog.documents.keys()].sort()).toEqual(["assert-used", "pass-statement"]);
      });
    }

    it("for a rule id another installed pack already holds", async () => {
      installPackDirectory(VALID, "valid");
      const directory = await copyPack(VALID);
      editJson(directory, "pack.json", pack => ({ ...pack, id: "valid-copy" }));
      editJson(directory, "package.json", manifest => ({ ...manifest, name: "@neralabs/rerail-pack-valid-copy" }));
      const installed = installPackDirectory(directory, "valid-copy");

      const catalog = loadRuleCatalog();

      expect(summary(catalog)).toEqual({ packs: ["valid"], skipped: [{ path: installed, reason: "rule assert-used is already in @neralabs/rerail-pack-valid" }] });
      expect(catalog.skipped[0]).toMatchObject({ packageName: "@neralabs/rerail-pack-valid-copy", version: "0.1.0" });
    });

    it("for a package.json named for no pack at all", async () => {
      installPackDirectory(VALID, "valid");
      const directory = await copyPack(COMPLEXITY);
      editJson(directory, "package.json", manifest => ({ ...manifest, name: "@acme/complexity" }));
      const installed = installPackDirectory(directory, "@acme/rerail-pack-complexity", undefined, COMPLEXITY_VERSION);

      expect(summary(loadRuleCatalog()).skipped).toEqual([
        { path: installed, reason: "Rule pack complexity: package.json name must be rerail-pack-<id> or @<scope>/rerail-pack-<id>" },
      ]);
    });
  });

  it("loads a pack whose rule reads a token a tape may leave out, an older pack's form: the rule is listed as not run, and the checkout catalog keeps it inactive, never a failure", async () => {
    // Python 2's `print >>f, x` as a published pack once asked for it: the `print` token, which a print statement implies.
    const directory = withJsonPythonRule(await copyPack(COMPLEXITY));
    writeJson(join(directory, "rules", `${PYTHON_RULE}.json`), {
      ...codeRule(PYTHON_RULE),
      clauses: [{
        id: "print-token",
        violation: { anchor: "witness.start", code: "PRINT", message: "never" },
        forbid: { ast: { language: "python", rule: { regex: "^print$", inside: { kind: "print_statement" } } } },
      }],
    });
    installPackDirectory(directory, "complexity");

    const catalog = loadRuleCatalog();

    expect(summary(catalog)).toEqual({ packs: ["complexity"], skipped: [] });
    expect(catalog.documents.has(PYTHON_RULE)).toBe(true);
    const reason = `This Rerail no longer runs the rule as Function complexity ${COMPLEXITY_VERSION} writes it: it tests a token that parsed files now leave out. The pack's next version runs it again.`;
    expect([...catalog.notRun]).toEqual([[PYTHON_RULE, reason]]);
    // Another process reads the kept verdict, which keeps the rules not run with it.
    const other = await temporaryDirectory();
    cpSync(join(process.env.RERAIL_HOME!, PACK_COMPILE_CHECKS_FILE), join(other, PACK_COMPILE_CHECKS_FILE));
    installPackDirectory(directory, "complexity", other);
    expect([...loadRuleCatalog(other).notRun]).toEqual([[PYTHON_RULE, reason]]);

    // The daemon asks for a checkout's catalog by its physical path: on macOS the temporary folder is reached by a link.
    const root = physicalPath(await temporaryDirectory());
    execFileSync("git", ["init", "--quiet"], { cwd: root });
    const databasePath = join(root, ".rerail", "rerail.sqlite");
    setUpTestRepository(root, { packs: ["complexity"] }, databasePath);
    const catalogs = new CheckoutCatalogs(databasePath);
    try {
      const checkoutCatalog = catalogs.catalog(root);
      const others = [...catalog.packOf.keys()].filter(id => id !== PYTHON_RULE).sort();
      expect(checkoutCatalog.quarantined()).toEqual([{ ruleId: PYTHON_RULE, kind: "code", owner: "rerail", reason, code: "reads-left-out-token" }]);
      // The pack's other rules are its shipped .rerail rules, which the checkout catalog runs as .rerail rules.
      expect(checkoutCatalog.snapshot().rerailRules.map(({ id }) => id).sort()).toEqual(others);
    } finally {
      catalogs.close();
    }
  }, 120_000);

  it("loads a pack with a relational rule while relational rules are off: the checkout catalog skips that rule alone, saying so", async () => {
    vi.stubEnv("RERAIL_EXPERIMENTAL_RELATIONAL_RULES", "0");
    const directory = withJsonPythonRule(await copyPack(COMPLEXITY));
    writeJson(join(directory, "rules", `${PYTHON_RULE}.json`), {
      ...codeRule(PYTHON_RULE),
      clauses: [{
        id: "rows",
        relational: {
          inputs: { files: { evidence: { as: "file", query: { ast: { language: "python", rule: { kind: "module" } } }, project: { path: "file.path" } } } },
          query: "SELECT __path path,__start start_byte,__end end_byte FROM files",
          key: ["path"],
        },
        violation: { anchor: "witness.span", code: "ROWS", message: "Rows" },
      }],
    });
    // A home of the case's own: the case before links another copy of complexity at the same install path, with files
    // of the same sizes, and its catalog would be returned here if both were linked within one tick of the clock.
    const home = await temporaryDirectory();
    installPackDirectory(directory, "complexity", home);

    const catalog = loadRuleCatalog(home);

    expect(summary(catalog)).toEqual({ packs: ["complexity"], skipped: [] });
    const root = physicalPath(await temporaryDirectory());
    execFileSync("git", ["init", "--quiet"], { cwd: root });
    const databasePath = join(root, ".rerail", "rerail.sqlite");
    setUpTestRepository(root, { packs: ["complexity"] }, databasePath);
    const catalogs = new CheckoutCatalogs(databasePath, { ruleCatalog: catalog });
    try {
      const checkoutCatalog = catalogs.catalog(root);
      const others = [...catalog.packOf.keys()].filter(id => id !== PYTHON_RULE).sort();
      expect(checkoutCatalog.snapshot().rerailRules.map(({ id }) => id).sort()).toEqual(others);
      expect(checkoutCatalog.quarantined()).toEqual([
        { ruleId: PYTHON_RULE, kind: "code", owner: "rerail", reason: experimentOffMessage("RELATIONAL_RULES") },
      ]);
    } finally {
      catalogs.close();
    }
  }, 120_000);

  describe("third parties' packs", () => {
    it("loads a scoped and an unscoped one, each with its package name and its publisher", async () => {
      const copies = await temporaryDirectory();
      installPackDirectory(VALID, "valid");
      installPackDirectory(thirdPartyPack(copies, "@acme/rerail-pack-acme-valid", "acme-valid"), "@acme/rerail-pack-acme-valid");
      installPackDirectory(thirdPartyPack(copies, "rerail-pack-lint", "lint"), "rerail-pack-lint");

      const catalog = loadRuleCatalog();

      expect([...catalog.packs.values()].map(({ id, packageName, publisher }) => ({ id, packageName, publisher })).sort((a, b) => a.id.localeCompare(b.id))).toEqual([
        { id: "acme-valid", packageName: "@acme/rerail-pack-acme-valid", publisher: "@acme" },
        { id: "lint", packageName: "rerail-pack-lint", publisher: "rerail-pack-lint" },
        { id: "valid", packageName: "@neralabs/rerail-pack-valid", publisher: "rerail" },
      ]);
      expect(catalog.packOf.get("lint-assert-used")).toBe("lint");
      expect(catalog.skipped).toEqual([]);
    });

    it("leaves one out whose pack id Rerail's own pack holds, whichever is found first", async () => {
      const copies = await temporaryDirectory();
      // `@aaa` sorts before `@neralabs`, and `rerail-pack-valid` after it: the scan meets one before Rerail's and one after.
      const before = installPackDirectory(thirdPartyPack(copies, "@aaa/rerail-pack-valid", "valid"), "@aaa/rerail-pack-valid");
      const rerail = installPackDirectory(VALID, "valid");
      const after = installPackDirectory(thirdPartyPack(copies, "rerail-pack-valid", "valid"), "rerail-pack-valid");

      const catalog = loadRuleCatalog();

      expect(catalog.packs.get("valid")?.packageName).toBe("@neralabs/rerail-pack-valid");
      expect(summary(catalog).skipped).toEqual([
        { path: before, reason: "pack id valid is taken by @neralabs/rerail-pack-valid" },
        { path: after, reason: "pack id valid is taken by @neralabs/rerail-pack-valid" },
      ]);
      for (const order of [[before, rerail, after], [after, before, rerail]]) {
        expect(readRuleCatalog(order).packs.get("valid")?.packageName).toBe("@neralabs/rerail-pack-valid");
      }
    });

    it("leaves one out that ships a rule id Rerail's own pack holds, whichever is found first", async () => {
      // A third party's copy of valid under another pack id: the same rule ids.
      const directory = await copyPack(VALID);
      editJson(directory, "pack.json", pack => ({ ...pack, id: "copied" }));
      editJson(directory, "package.json", manifest => ({ ...manifest, name: "@aaa/rerail-pack-copied" }));
      const copied = installPackDirectory(directory, "@aaa/rerail-pack-copied");
      const rerail = installPackDirectory(VALID, "valid");

      expect(summary(loadRuleCatalog())).toEqual({ packs: ["valid"], skipped: [{ path: copied, reason: "rule assert-used is already in @neralabs/rerail-pack-valid" }] });
      expect(summary(readRuleCatalog([rerail, copied])).packs).toEqual(["valid"]);
    });

    it("loads the first by package name of two others that hold one pack id, whichever is found first", async () => {
      const copies = await temporaryDirectory();
      const acme = thirdPartyPack(copies, "@acme/rerail-pack-sql", "sql");
      const unscoped = thirdPartyPack(copies, "rerail-pack-sql", "sql");

      for (const order of [[acme, unscoped], [unscoped, acme]]) {
        const catalog = readRuleCatalog(order);
        expect(catalog.packs.get("sql")).toMatchObject({ packageName: "@acme/rerail-pack-sql", publisher: "@acme" });
        expect(catalog.skipped).toEqual([expect.objectContaining({ path: unscoped, packageName: "rerail-pack-sql", reason: "pack id sql is taken by @acme/rerail-pack-sql" })]);
      }
    });

    it("never reads a pack the person did not install, nor one whose package.json names another package, and says why of each", async () => {
      const copies = await temporaryDirectory();
      // Hoisted by npm as a dependency of another package: on disk, in no dependency list.
      const hoisted = join(installedPacksPrefix(), "node_modules", "@neralabs", "rerail-pack-sql");
      mkdirSync(dirname(hoisted), { recursive: true });
      cpSync(thirdPartyPack(copies, "@neralabs/rerail-pack-sql", "sql"), hoisted, { recursive: true });
      // Installed as rerail-pack-foo, but its package.json claims Rerail's scope.
      const spoofed = installPackDirectory(thirdPartyPack(copies, "@neralabs/rerail-pack-foo", "foo"), "rerail-pack-foo");

      const catalog = loadRuleCatalog();
      const record = join(installedPacksPrefix(), "package.json");

      expect(installedPackDirectories()).toEqual([spoofed]);
      expect(summary(catalog)).toEqual({
        packs: [],
        skipped: [
          { path: spoofed, reason: "it is installed as rerail-pack-foo, but its package.json names @neralabs/rerail-pack-foo" },
          { path: hoisted, reason: `it is not in ${record}, the list of packs you installed (npm also puts there a pack another package needs); \`rerail packs add @neralabs/rerail-pack-sql\` installs it as yours` },
        ],
      });
      // Reported under the name it is installed as, not the one it claims.
      expect(catalog.skipped[0]?.packageName).toBe("rerail-pack-foo");
    });

    it("reports every pack on disk as left out, with why, when the list of installed packs is lost or broken", async () => {
      const copies = await temporaryDirectory();
      const sql = installPackDirectory(thirdPartyPack(copies, "@acme/rerail-pack-sql", "sql"), "@acme/rerail-pack-sql");
      const record = join(installedPacksPrefix(), "package.json");
      const reasons = () => summary(loadRuleCatalog()).skipped.map(({ path, reason }) => ({ path, reason }));

      rmSync(record);
      expect(reasons()).toEqual([{ path: sql, reason: `${record} is missing, so Rerail cannot tell which packs you installed; \`rerail packs add @acme/rerail-pack-sql\` installs it as yours` }]);
      // The quote that opens the pack's spec damaged: the parser's message would quote the characters around it.
      writeFileSync(record, '{"dependencies":{"@acme/rerail-pack-sql":#file:../../work/acme-pack"}}');
      expect(reasons()).toEqual([{ path: sql, reason: `${record} cannot be read: it is no JSON, so Rerail cannot tell which packs you installed; \`rerail packs add @acme/rerail-pack-sql\` installs it as yours` }]);
      // A list that cannot be read keeps its error's message, which quotes none of the list.
      rmSync(record);
      mkdirSync(record);
      expect(reasons()).toEqual([{ path: sql, reason: expect.stringMatching(/^.* cannot be read: EISDIR.*, so Rerail cannot tell which packs you installed; /u) as string }]);
    });

    it("keeps a pack id for Rerail's own pack while it is installed but left out, so no other pack runs in its place", async () => {
      const copies = await temporaryDirectory();
      // Rerail's own sql, for a core newer than this one, beside a third party's sql that fits.
      const rerail = installPackDirectory(thirdPartyPack(copies, "@neralabs/rerail-pack-sql", "sql", "9.0.0", ">=9.0.0"), "@neralabs/rerail-pack-sql");
      const acme = installPackDirectory(thirdPartyPack(copies, "@acme/rerail-pack-sql", "sql", "1.0.0", ">=0.0.0-0"), "@acme/rerail-pack-sql");

      const catalog = loadRuleCatalog();

      expect(catalog.packs.has("sql")).toBe(false);
      expect(summary(catalog).skipped).toEqual([
        { path: acme, reason: "pack id sql is kept for @neralabs/rerail-pack-sql, which is installed but left out" },
        { path: rerail, reason: expect.stringMatching(/^it needs a newer Rerail \(>=9\.0\.0\)/u) as string },
      ]);
    });
  });

  it("loads a pack whose rule is refused only because its language is not supported yet", () => {
    installPackDirectory(fixturesPath("packs", "exemplar"), "exemplar");

    const catalog = loadRuleCatalog();

    expect(summary(catalog)).toEqual({ packs: ["exemplar"], skipped: [] });
    expect(catalog.documents.has("no-identifier")).toBe(true);
  });

  it("follows installs: the same catalog while nothing changes, a new one when a pack is added or removed", () => {
    installPackDirectory(VALID, "valid");
    const first = loadRuleCatalog();
    expect(loadRuleCatalog()).toBe(first);

    installPackDirectory(fixturesPath("packs", "exemplar"), "exemplar");
    const added = loadRuleCatalog();
    expect(added).not.toBe(first);
    expect([...added.packs.keys()].sort()).toEqual(["exemplar", "valid"]);
    expect(loadRuleCatalog()).toBe(added);

    uninstallPack("exemplar");
    expect([...loadRuleCatalog().packs.keys()]).toEqual(["valid"]);
  });

  // Checking a pack compiles each of its rules: 14 s of CPU and 1.7 GB for the five packs a TypeScript repository adds,
  // in every command that reads the catalog and at every daemon start.
  it("keeps the engine's verdict on each pack in the home, so another process compiles only a pack whose content changed", async () => {
    type Kept = Array<{ build: string; verdicts: Record<string, string | null>; notRun?: Record<string, string[]> }>;
    const readKept = (home: string): Kept => JSON.parse(readFileSync(join(home, PACK_COMPILE_CHECKS_FILE), "utf8")) as Kept;
    installPackDirectory(COMPLEXITY, "complexity", undefined, COMPLEXITY_VERSION);
    loadRuleCatalog();
    const [kept] = readKept(process.env.RERAIL_HOME!);
    expect([Object.values(kept!.verdicts), Object.values(kept!.notRun!)]).toEqual([[null], [[]]]);

    // Another process, as the daemon after a restart, finds the same pack and the kept verdicts. A kept verdict is taken
    // as it is, so one that says the pack fails proves its rules were not compiled again. Another engine build's
    // verdicts, a Git checkout's beside the managed installation, stay.
    const other = await temporaryDirectory();
    const copy = await copyPack(COMPLEXITY);
    installPackDirectory(copy, "complexity", other, COMPLEXITY_VERSION);
    const failing = Object.fromEntries(Object.keys(kept!.verdicts).map(key => [key, "the kept verdict"]));
    const otherBuild = { build: "another build", verdicts: { "0.0.1 sha256:0": null } };
    writeJson(join(other, PACK_COMPILE_CHECKS_FILE), [{ build: kept!.build, verdicts: failing, notRun: kept!.notRun }, otherBuild]);
    expect(summary(loadRuleCatalog(other)).skipped.map(({ reason }) => reason)).toEqual(["the kept verdict"]);

    // Once the pack's content changes the engine is asked again, and the verdict it gives replaces the kept one.
    editJson(copy, "pack.json", pack => ({ ...pack, covers: `${String(pack.covers)} Edited.` }));
    expect(summary(loadRuleCatalog(other))).toEqual({ packs: ["complexity"], skipped: [] });
    const [current, kept2] = readKept(other);
    expect([Object.values(current!.verdicts), kept2]).toEqual([[null], otherBuild]);
  }, 120_000);

  it("asks the engine again for a kept verdict that does not say which rules it does not run, as a Rerail before that kept it", async () => {
    installPackDirectory(COMPLEXITY, "complexity");
    loadRuleCatalog();
    const path = join(process.env.RERAIL_HOME!, PACK_COMPILE_CHECKS_FILE);
    const [kept] = readJson(path) as unknown as Array<{ build: string; verdicts: Record<string, string | null> }>;
    const other = await temporaryDirectory();
    installPackDirectory(await copyPack(COMPLEXITY), "complexity", other);
    const failing = Object.fromEntries(Object.keys(kept!.verdicts).map(key => [key, "the kept verdict"]));
    writeJson(join(other, PACK_COMPILE_CHECKS_FILE), [{ build: kept!.build, verdicts: failing }]);

    expect(summary(loadRuleCatalog(other))).toEqual({ packs: ["complexity"], skipped: [] });
  });

  it("reads the packs again when the active core changes, checking their range against the new one", () => {
    installPackDirectory(VALID, "valid");
    expect([...loadRuleCatalog().packs.keys()]).toEqual(["valid"]);
    // `rerail update rollback` makes a core active that is older than the pack fits; the packs themselves are unchanged.
    const current = join(process.env.RERAIL_HOME!, "current");
    mkdirSync(current, { recursive: true });
    writeFileSync(join(current, "package.json"), JSON.stringify({ name: "@neralabs/rerail", version: "0.0.9" }));
    try {
      const catalog = loadRuleCatalog();
      expect(catalog.packs.size).toBe(0);
      expect(catalog.skipped.map(skipped => skipped.packageName)).toEqual(["@neralabs/rerail-pack-valid"]);
    } finally {
      removeFolderSync(current);
    }
  });

  it("reads the packs it is given without the core range unless asked", async () => {
    const directory = await copyPack(VALID);
    editJson(directory, "package.json", manifest => ({ ...manifest, peerDependencies: { "@neralabs/rerail": ">=9.0.0" } }));

    expect(summary(readRuleCatalog([directory]))).toEqual({ packs: ["valid"], skipped: [] });
    expect(summary(readRuleCatalog([directory], { coreVersion: "0.1.0" })).skipped).toEqual([
      { path: directory, reason: "it needs a newer Rerail (>=9.0.0) than this one (0.1.0); `rerail update` installs the newest" },
    ]);
  });

  it("refuses a pre-0.3.0 .rerail pack on core 0.3.0+ and keeps JSON-only packs loading", async () => {
    const jsonOnly = await copyPack(VALID);
    const rerailPack = await copyPack(COMPLEXITY);
    editJson(rerailPack, "package.json", manifest => ({ ...manifest, peerDependencies: { "@neralabs/rerail": ">=0.2.3-0" } }));

    const at030 = readRuleCatalog([jsonOnly, rerailPack], { coreVersion: "0.3.0" });
    expect(summary(at030)).toEqual({
      packs: ["valid"],
      skipped: [{
        path: rerailPack,
        reason: "it was written for an earlier Rerail (>=0.2.3-0) before 0.3.0's rule-language changes; `rerail packs update` installs a 0.3.0+ pack",
      }],
    });

    editJson(rerailPack, "package.json", manifest => ({ ...manifest, peerDependencies: { "@neralabs/rerail": ">=0.3.0-0" } }));
    expect(summary(readRuleCatalog([jsonOnly, rerailPack], { coreVersion: "0.3.0" }))).toEqual({
      packs: ["complexity", "valid"],
      skipped: [],
    });
  });

  it("does not mislabel a describe deadline timeout on a pre-0.3.0-range pack as a rule-language mismatch", async () => {
    const rerailPack = await copyPack(COMPLEXITY);
    editJson(rerailPack, "package.json", manifest => ({ ...manifest, peerDependencies: { "@neralabs/rerail": ">=0.2.3-0" } }));
    const timeout = "the engine did not finish reading it within 60000 ms, the limit for reading rule files (RERAIL_RR_DESCRIBE_DEADLINE_MS raises it)";

    const catalog = readRuleCatalog([rerailPack], {
      coreVersion: "0.2.5",
      compileChecks: {
        verdict: () => undefined,
        record: () => {},
        save: () => {},
        describe: paths => paths.map(path => ({ path, ok: false, error: timeout })),
      },
    });
    expect(catalog.packs.size).toBe(0);
    expect(catalog.skipped).toHaveLength(1);
    expect(catalog.skipped[0]!.reason).toContain(timeout);
    expect(catalog.skipped[0]!.reason).not.toContain("earlier Rerail");
  });
});

interface TinyRule {
  readonly id: string;
  readonly message: string;
  readonly revision?: number;
  readonly on?: boolean;
  readonly mode?: RuleMode;
}

/** Pack `tiny` at `version` with `rules`, each a regex code rule, written to a new temporary directory. */
async function tinyPack(version: string, rules: readonly TinyRule[]): Promise<string> {
  const directory = join(await temporaryDirectory(), `tiny-${version}`);
  mkdirSync(join(directory, "rules"), { recursive: true });
  writeJson(join(directory, "package.json"), {
    name: "@neralabs/rerail-pack-tiny",
    version,
    license: "Apache-2.0",
    files: ["pack.json", "rules"],
    peerDependencies: { "@neralabs/rerail": ">=0.1.0-0" },
  });
  writeJson(join(directory, "pack.json"), {
    format: "rerail.rule-pack/v1",
    id: "tiny",
    name: "Tiny",
    category: "language",
    covers: "A few regex rules over TypeScript files.",
    reason: "matches TypeScript",
    match: { any: [{ files: ["**/*.ts"], label: "*.ts files" }] },
    rules: rules.map(rule => ({
      id: rule.id,
      document: `rules/${rule.id}.json`,
      title: rule.id,
      group: "Tiny",
      ...(rule.on === undefined ? {} : { on: rule.on }),
      ...(rule.mode === undefined ? {} : { mode: rule.mode }),
    })),
  });
  for (const rule of rules) writeJson(join(directory, "rules", `${rule.id}.json`), codeRule(rule.id, { revision: rule.revision ?? 1, message: rule.message }));
  return directory;
}

const TINY_V1: readonly TinyRule[] = [
  { id: "tiny-a", message: "A v1" },
  { id: "tiny-b", message: "B v1" },
  { id: "tiny-d", message: "D v1" },
];
// v2 changes A and B, adds C (off, in Log) and removes D.
const TINY_V2: readonly TinyRule[] = [
  { id: "tiny-a", message: "A v2", revision: 2 },
  { id: "tiny-b", message: "B v2", revision: 2 },
  { id: "tiny-c", message: "C v2", on: false, mode: "log" },
];

const CHECKOUT = "/work/app";

/** Each rule present at `src/a.ts`, by id: its message, whether it is on, its mode and where it comes from. */
function effectiveRules(db: RerailDatabase, catalog: RuleCatalog) {
  const rules = loadCheckoutRuleSet(db, catalog, checkout(CHECKOUT), RUNNING, []);
  return {
    rules: Object.fromEntries(rules.rulesFor("src/a.ts").map(rule => [rule.document.rule.id, {
      message: rule.document.kind === "code" ? rule.document.rule.clauses[0]?.violation?.message : undefined,
      on: rule.on,
      mode: rule.mode,
      source: rule.source.kind,
    }])),
    unavailable: rules.unavailable,
  };
}

/** A repository with pack `tiny` attached, A turned off and B copied into the library, under the installed `tiny`. */
async function configuredRepository(): Promise<{ db: RerailDatabase; copyId: string }> {
  const db = await temporaryDatabase();
  addRepository(db, REPOSITORY);
  addAttachment(db, { repositoryKey: REPOSITORY, folder: "", sourceKind: "pack", sourceId: "tiny" });
  setRuleSetting(db, { owner: { kind: "repository", repositoryKey: REPOSITORY }, folder: "", targetKind: "rule", targetId: "tiny-a", on: false, mode: null });
  const catalog = loadRuleCatalog();
  const edited = codeRule("tiny-b", { message: "B, my way" });
  const copy = copyRerailRuleToLibrary(db, catalog, REPOSITORY, "tiny-b", edited);
  return { db, copyId: copy.rule.document.rule.id };
}

describe("a repository's rule configuration across installs", () => {
  it("keeps applying across an upgrade and a downgrade of an attached pack", async () => {
    const v1 = await tinyPack("0.1.0", TINY_V1);
    const v2 = await tinyPack("0.2.0", TINY_V2);
    installPackDirectory(v1, "tiny", undefined, "0.1.0");
    const { db, copyId } = await configuredRepository();
    const copy = getLibraryRule(db, copyId);
    const atV1 = loadRuleCatalog();
    const signatureV1 = ruleConfigurationSignature(db, atV1, REPOSITORY, []);
    const rulesV1 = effectiveRules(db, atV1);
    expect(rulesV1).toEqual({
      rules: {
        "tiny-a": { message: "A v1", on: false, mode: "block", source: "pack" },
        "tiny-b": { message: "B v1", on: false, mode: "block", source: "pack" },
        "tiny-d": { message: "D v1", on: true, mode: "block", source: "pack" },
        [copyId]: { message: "B, my way", on: true, mode: "block", source: "library_rule" },
      },
      unavailable: [],
    });

    installPackDirectory(v2, "tiny", undefined, "0.2.0");
    const atV2 = loadRuleCatalog();

    expect(atV2.packs.get("tiny")?.version).toBe("0.2.0");
    expect(effectiveRules(db, atV2)).toEqual({
      rules: {
        "tiny-a": { message: "A v2", on: false, mode: "block", source: "pack" },
        "tiny-b": { message: "B v2", on: false, mode: "block", source: "pack" },
        "tiny-c": { message: "C v2", on: false, mode: "log", source: "pack" },
        [copyId]: { message: "B, my way", on: true, mode: "block", source: "library_rule" },
      },
      unavailable: [],
    });
    expect(getLibraryRule(db, copyId)).toEqual(copy);
    expect(ruleConfigurationSignature(db, atV2, REPOSITORY, [])).not.toBe(signatureV1);

    installPackDirectory(v1, "tiny", undefined, "0.1.0");
    const backAtV1 = loadRuleCatalog();

    expect(backAtV1.packs.get("tiny")?.version).toBe("0.1.0");
    expect(effectiveRules(db, backAtV1)).toEqual(rulesV1);
    expect(getLibraryRule(db, copyId)).toEqual(copy);
    expect(ruleConfigurationSignature(db, backAtV1, REPOSITORY, [])).toBe(signatureV1);
  });

  it("reports an uninstalled pack's attachment as missing, keeps its settings, and restores them on reinstall", async () => {
    const v1 = await tinyPack("0.1.0", TINY_V1);
    installPackDirectory(v1, "tiny", undefined, "0.1.0");
    const { db } = await configuredRepository();
    const installed = effectiveRules(db, loadRuleCatalog());
    const settings = db.select().from(ruleSettings).all();

    uninstallPack("tiny");
    const without = effectiveRules(db, loadRuleCatalog());

    expect(installedPackDirectories()).toEqual([]);
    expect(without.unavailable).toEqual([{ sourceKind: "pack", sourceId: "tiny", folder: "", reason: "missing" }]);
    expect(Object.values(without.rules).map(rule => rule.source)).toEqual(["library_rule"]);
    expect(db.select().from(ruleSettings).all()).toEqual(settings);

    installPackDirectory(v1, "tiny", undefined, "0.1.0");
    expect(effectiveRules(db, loadRuleCatalog())).toEqual(installed);
  });

  it("imports a rules dump on a home without the pack, keeping its attachment missing until the pack is installed", async () => {
    const v1 = await tinyPack("0.1.0", TINY_V1);
    installPackDirectory(v1, "tiny", undefined, "0.1.0");
    const { db } = await configuredRepository();
    const exported = effectiveRules(db, loadRuleCatalog());
    const dump = exportRulesDump(db);

    uninstallPack("tiny");
    const imported = await temporaryDatabase();
    importRulesDump(imported, loadRuleCatalog(), dump);

    expect(exportRulesDump(imported).repositories).toEqual(dump.repositories);
    expect(effectiveRules(imported, loadRuleCatalog()).unavailable).toEqual([{ sourceKind: "pack", sourceId: "tiny", folder: "", reason: "missing" }]);

    installPackDirectory(v1, "tiny", undefined, "0.1.0");
    expect(effectiveRules(imported, loadRuleCatalog())).toEqual(exported);
  });
});
