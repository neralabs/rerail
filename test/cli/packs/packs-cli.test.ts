import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { packAddSpec, runPacksCommand } from "../../../src/cli/packs-cli.js";
import { addAttachment, openRerailDatabase, recordCheckout, setUpRepository } from "../../../src/engine/index.js";
import { setRepositoryStarted } from "../../../src/runtime/index.js";
import { installedPackagesOf, type PackStore } from "../../../src/setup/index.js";
import { directoryPackStore, repositoryPackVersions } from "../../support/directory-pack-store.js";
import { installPack, installPackDirectory, linkingPackStore, thirdPartyPack, withOlderTokenRule } from "../../support/installed-packs.js";
import { fixturesPath, repositoryPath } from "../../support/oracles.js";
import { removeFolderSync } from "../../support/platform/remove-folder.js";

const homes: string[] = [];
afterEach(() => {
  vi.restoreAllMocks();
  for (const home of homes.splice(0)) removeFolderSync(home);
});

/** A fresh Rerail home, removed after the test. */
function temporaryHome(): string {
  const home = mkdtempSync(join(tmpdir(), "rerail-packs-cli-"));
  homes.push(home);
  return home;
}

/** What `rerail packs <args>` prints on `store`. */
async function packsOutput(args: readonly string[], store: PackStore): Promise<string> {
  const output: string[] = [];
  vi.spyOn(process.stdout, "write").mockImplementation(chunk => {
    output.push(String(chunk));
    return true;
  });
  await runPacksCommand(args, () => "usage", store);
  vi.restoreAllMocks();
  return output.join("");
}

describe("rerail packs add", () => {
  it("installs a pack by id, at a version, range or tag, or by its package name", () => {
    expect(packAddSpec("typescript")).toBe("@neralabs/rerail-pack-typescript");
    expect(packAddSpec("typescript@0.1.1")).toBe("@neralabs/rerail-pack-typescript@0.1.1");
    expect(packAddSpec("typescript@^0.1.0")).toBe("@neralabs/rerail-pack-typescript@^0.1.0");
    expect(packAddSpec("typescript@next")).toBe("@neralabs/rerail-pack-typescript@next");
    expect(packAddSpec("@neralabs/rerail-pack-node@0.1.2")).toBe("@neralabs/rerail-pack-node@0.1.2");
  });

  it("installs a third party's pack by its package name, scoped or not, at a version, range or tag", () => {
    expect(packAddSpec("@acme/rerail-pack-sql")).toBe("@acme/rerail-pack-sql");
    expect(packAddSpec("@acme/rerail-pack-sql@1.0.0")).toBe("@acme/rerail-pack-sql@1.0.0");
    expect(packAddSpec("@acme.dev/rerail-pack-sql@^1.0.0")).toBe("@acme.dev/rerail-pack-sql@^1.0.0");
    // A pack's package name, not the id rerail-pack-lint of a pack of Rerail's.
    expect(packAddSpec("rerail-pack-lint")).toBe("rerail-pack-lint");
    expect(packAddSpec("rerail-pack-lint@next")).toBe("rerail-pack-lint@next");
  });

  it("installs a folder or tarball that exists, by its absolute path", () => {
    const folder = mkdtempSync(join(tmpdir(), "rerail-pack-folder-"));
    try {
      expect(packAddSpec(folder)).toBe(folder);
    } finally {
      removeFolderSync(folder);
    }
  });

  it.each([
    ["an npm option, which could undo --ignore-scripts", "--ignore-scripts=false"],
    ["a short npm option", "-g"],
    ["another scope's package that is not a pack", "@someone/package"],
    ["a package whose name does not end in a pack id", "@acme/rerail-pack-"],
    ["a package with capitals in its pack id", "rerail-pack-Lint"],
    ["a path that does not exist", "./no/such/pack"],
    ["an npm alias under a pack's name", "typescript@npm:left-pad@1.3.0"],
    ["a git spec under a pack's name", "typescript@github:someone/pack"],
    ["a URL under a pack's package name", "@neralabs/rerail-pack-typescript@https://example.invalid/pack.tgz"],
    ["a file spec under a pack's package name", "@neralabs/rerail-pack-typescript@file:../pack"],
    ["a git spec under a third party's package name", "@acme/rerail-pack-sql@github:acme/sql"],
    ["a URL under an unscoped package name", "rerail-pack-lint@https://example.invalid/pack.tgz"],
    ["a file spec under an unscoped package name", "rerail-pack-lint@file:../pack"],
    ["an npm alias under a third party's package name", "@acme/rerail-pack-sql@npm:left-pad@1.3.0"],
  ])("refuses %s", (_case, argument) => {
    expect(() => packAddSpec(argument)).toThrow();
  });

  it("installs nothing when any argument is refused, the packs before it included", async () => {
    const installs: string[][] = [];
    const store: PackStore = {
      home: join(tmpdir(), "rerail-packs-cli-unused"),
      fetch: async () => ({ fetched: [], problems: [], release: async () => {} }),
      install: async specs => { installs.push([...specs]); },
      remove: async () => {},
    };
    await expect(runPacksCommand(["add", "typescript", "--ignore-scripts=false"], () => "usage", store)).rejects.toThrow("not npm options");
    expect(installs).toEqual([]);
  });
});

describe("a third party's pack", () => {
  it("is added under its package name, listed by it, and warned about once: Rerail has not reviewed it", async () => {
    const home = temporaryHome();
    installPackDirectory(fixturesPath("packs", "valid"), "valid", home);
    const store = linkingPackStore(home, {
      "@acme/rerail-pack-acme-valid": thirdPartyPack(join(home, "copies"), "@acme/rerail-pack-acme-valid", "acme-valid"),
      "rerail-pack-lint": thirdPartyPack(join(home, "copies"), "rerail-pack-lint", "lint"),
    });

    const text = await packsOutput(["add", "@acme/rerail-pack-acme-valid@1.0.0", "rerail-pack-lint@1.0.0"], store);

    expect(store.installs).toEqual([["@acme/rerail-pack-acme-valid@1.0.0", "rerail-pack-lint@1.0.0"]]);
    expect(text).toMatch(/^ {2}@acme\/rerail-pack-acme-valid@1\.0\.0 {2}@acme\/rerail-pack-acme-valid's acme-valid: /mu);
    expect(text).toMatch(/^ {2}rerail-pack-lint@1\.0\.0 {2}/mu);
    expect(text).toMatch(/^ {2}valid@0\.1\.0 {2}Valid: /mu);
    for (const name of ["@acme/rerail-pack-acme-valid@1.0.0", "rerail-pack-lint@1.0.0"]) {
      expect(text.split(`${name} is not one of Rerail's packs, and Rerail has not reviewed it.`)).toHaveLength(2);
    }
    expect(text).toContain("Its rules run in Log until a person reads them and approves this version (rerail rules approve rerail-pack-lint);");
    expect(text).not.toContain("valid@0.1.0 is not one of Rerail's packs");
  });

  it("is not warned about when the pack added is Rerail's own", async () => {
    const home = temporaryHome();
    const store = linkingPackStore(home, { "@neralabs/rerail-pack-valid": fixturesPath("packs", "valid") });

    expect(await packsOutput(["add", "valid@0.1.0"], store)).not.toContain("Rerail has not reviewed");
  });

  it("is said to come from a folder when added from one, and warned about even when its package.json names Rerail's scope", async () => {
    const home = temporaryHome();
    const folder = thirdPartyPack(join(home, "copies"), "@neralabs/rerail-pack-local", "local");

    const text = await packsOutput(["add", folder], linkingPackStore(home, {}));

    expect(text).toMatch(new RegExp(`^ {2}local@1\\.0\\.0 {2}.*rules start on {2}\\(from the folder ${folder.replace(/[.*+?^${}()|[\]\\]/gu, "\\$&")}\\)$`, "mu"));
    expect(text).toContain(`@neralabs/rerail-pack-local@1.0.0 was installed from the folder ${folder}, not from npm, and Rerail has not reviewed it.`);
  });

  it("is removed by its package name alone, or with every other package holding its pack id by that id", async () => {
    const home = temporaryHome();
    const copies = join(home, "copies");
    installPackDirectory(fixturesPath("packs", "valid"), "valid", home);
    installPackDirectory(thirdPartyPack(copies, "@acme/rerail-pack-valid", "valid"), "@acme/rerail-pack-valid", home);
    installPackDirectory(thirdPartyPack(copies, "rerail-pack-valid", "valid"), "rerail-pack-valid", home);
    installPackDirectory(thirdPartyPack(copies, "@acme/rerail-pack-other", "other"), "@acme/rerail-pack-other", home);
    const store = linkingPackStore(home, {});

    await packsOutput(["remove", "@acme/rerail-pack-other"], store);
    expect(store.removes).toEqual([["@acme/rerail-pack-other"]]);

    const text = await packsOutput(["remove", "valid"], store);
    expect(store.removes.at(-1)).toEqual(["@acme/rerail-pack-valid", "@neralabs/rerail-pack-valid", "rerail-pack-valid"]);
    expect(installedPackagesOf("valid", home)).toEqual([]);
    expect(text).toContain("No rule packs are installed.");
  });

  it("is not left to take a pack id by name: removing the package that holds it, while another holding it stays, is refused", async () => {
    const home = temporaryHome();
    const copies = join(home, "copies");
    installPackDirectory(fixturesPath("packs", "valid"), "valid", home);
    installPackDirectory(thirdPartyPack(copies, "@acme/rerail-pack-valid", "valid"), "@acme/rerail-pack-valid", home);
    const store = linkingPackStore(home, {});

    await expect(packsOutput(["remove", "@neralabs/rerail-pack-valid"], store)).rejects.toThrow(
      "Removing @neralabs/rerail-pack-valid would let @acme/rerail-pack-valid run as pack valid in every repository that adds valid. "
      + "Remove them all with `rerail packs remove valid`, or remove @acme/rerail-pack-valid first.",
    );
    expect(store.removes).toEqual([]);
    // The package left out can go on its own.
    await packsOutput(["remove", "@acme/rerail-pack-valid"], store);
    expect(store.removes).toEqual([["@acme/rerail-pack-valid"]]);
  });

  it("is refused for removal under a name that is neither a pack id nor a pack's package", async () => {
    const store = linkingPackStore(temporaryHome(), {});
    await expect(runPacksCommand(["remove", "@acme/sql"], () => "usage", store)).rejects.toThrow("Name the rule packs to remove by id or package");
    expect(store.removes).toEqual([]);
  });
});

describe("rerail packs recommend", () => {
  it("says why no rule pack fits, then lists each pack once, with what it looks for", { timeout: 30_000 }, async () => {
    const root = realpathSync(temporaryHome());
    for (const path of ["tests/test_a.py", "tests/test_b.py", "scripts/release.py", "README.md"]) {
      mkdirSync(dirname(join(root, path)), { recursive: true });
      writeFileSync(join(root, path), "x = 1\n");
    }
    execFileSync("git", ["-C", root, "init", "-q"]);

    const text = await packsOutput(["recommend", "--repo", root], directoryPackStore(repositoryPath("packs"), ["python"], temporaryHome()));

    expect(text).toMatch(new RegExp([
      `No rule pack matches what ${root.replace(/[.*+?^${}()|[\]\\]/gu, "\\$&")} is built with\\.`,
      "  Found           \\.py 3 · \\.md 1",
      "                  from Git’s list of files, which leaves out what Git ignores",
      "  Closest         Python excludes the 3 files it looks for: tests/ \\(2\\),",
      "                  scripts/ \\(1\\)",
      "Other rule packs:",
      "  @neralabs/rerail-pack-python@\\S+ \\(\\d+ rules\\): looks for \\*\\.py, \\*\\.pyi\n",
    ].join("\n"), "u"));
    expect(text).not.toContain("Packs look for");
  });
});

/** A Git repository of Python files, which the python pack fits: removed after the test. */
function pythonRepository(): string {
  const root = realpathSync(temporaryHome());
  mkdirSync(join(root, "app"), { recursive: true });
  writeFileSync(join(root, "app", "main.py"), "x = 1\n");
  execFileSync("git", ["-C", root, "init", "-q"]);
  return root;
}

describe("rerail packs recommend's last lines", () => {
  const pythonVersion = repositoryPackVersions("python")[0]!.version;

  it("installs only what is not installed, and says how to turn each pack on until it is added here", { timeout: 30_000 }, async () => {
    const root = pythonRepository();
    const home = temporaryHome();
    const store = directoryPackStore(repositoryPath("packs"), ["python"], home);
    const recommend = async (): Promise<string> => await packsOutput(["recommend", "--repo", root], store);

    // Not installed, and the repository not set up.
    expect(await recommend()).toContain(`\nInstall with: rerail packs add python@${pythonVersion}\nThen, to turn on python, run rerail start in this repository: its set-up offers them\n`);

    // Installed: `packs add` again would turn nothing on.
    installPack("python", home);
    const installed = await recommend();
    expect(installed).not.toContain("rerail packs add");
    expect(installed).toMatch(/\(installed\)\nTo turn on python, run rerail start in this repository: its set-up offers them\n$/u);

    // Set up with none of them, as set-up's "Skip, I'll pick packs" leaves it.
    const database = openRerailDatabase(join(home, "rerail.sqlite"));
    const { repositoryKey } = recordCheckout(database, root);
    setUpRepository(database, repositoryKey, { packs: [] });
    expect(await recommend()).toMatch(/\nTo turn on python, add them to this repository on the dashboard's Rule packs page: rerail manage\n$/u);

    // Added, in a folder: nothing is left to do.
    addAttachment(database, { repositoryKey, sourceKind: "pack", sourceId: "python", folder: "app" });
    database.$client.close();
    const added = await recommend();
    expect(added).toMatch(/^ {2}@neralabs\/rerail-pack-python@\S+ \(\d+ rules\): .*\(installed, added here\)$/mu);
    expect(added).not.toContain("rerail packs add");
    expect(added).not.toContain("turn on");
  });

  it("never offers to install a pack installed from a folder, and counts one rule as one", { timeout: 30_000 }, async () => {
    const root = pythonRepository();
    const home = temporaryHome();
    const folder = thirdPartyPack(join(home, "copies"), "@acme/rerail-pack-acmego", "acmego");
    const pack = JSON.parse(readFileSync(join(folder, "pack.json"), "utf8")) as { rules: { id: string }[] };
    writeFileSync(join(folder, "pack.json"), JSON.stringify({ ...pack, rules: pack.rules.slice(0, 1) }));
    installPackDirectory(folder, "@acme/rerail-pack-acmego", home);

    const text = await packsOutput(["recommend", "--repo", root], directoryPackStore(repositoryPath("packs"), ["python"], home));

    expect(text).toMatch(/^ {2}@acme\/rerail-pack-acmego@1\.0\.0 \(1 rule\): .*\(installed\)$/mu);
    expect(text).toContain(`\nInstall with: rerail packs add python@${pythonVersion}\nThen, to turn on acmego, python, run rerail start`);
    expect(text).not.toContain("rerail packs add @acme");
  });
});

describe("rerail packs list", () => {
  it("names a pack left out because Rerail's own pack holds its pack id, with the reason, wherever it was found", async () => {
    const home = temporaryHome();
    installPackDirectory(fixturesPath("packs", "valid"), "valid", home);
    // npm installed it without the check `rerail packs add` runs; its scope sorts before @neralabs.
    installPackDirectory(thirdPartyPack(join(home, "copies"), "@aaa/rerail-pack-valid", "valid"), "@aaa/rerail-pack-valid", home);

    const text = await packsOutput(["list"], linkingPackStore(home, {}));

    expect(text).toMatch(/^ {2}valid@0\.1\.0 {2}Valid: /mu);
    expect(text).toContain("  left out: @aaa/rerail-pack-valid@1.0.0: pack id valid is taken by @neralabs/rerail-pack-valid");
  });

  it("leaves a rule this Rerail no longer runs out of what starts on, and names it with what runs it again", async () => {
    const home = temporaryHome();
    installPackDirectory(withOlderTokenRule(fixturesPath("packs", "valid"), join(home, "copy"), "pass-statement"), "valid", home);

    const text = await packsOutput(["list"], linkingPackStore(home, {}));

    expect(text).toMatch(/^ {2}valid@0\.1\.0 {2}Valid: 1 of 2 rules start on/mu);
    expect(text).toContain("    1 rule does not run on this Rerail: it tests a token parsed files now leave out, and the pack's next version runs it again: pass-statement\n");
  });

  it("lists the worktree's own rules there, saying when they do not run until Rerail is on and the repo set up", async () => {
    const home = temporaryHome();
    const worktree = realpathSync(mkdtempSync(join(tmpdir(), "rerail-packs-cli-worktree-")));
    homes.push(worktree);
    execFileSync("git", ["init", "-q"], { cwd: worktree });
    mkdirSync(join(worktree, ".rerail", "rules"), { recursive: true });
    writeFileSync(join(worktree, ".rerail", "rules", "no-todo.json"), JSON.stringify({
      format: "rerail.policy/v1", id: "local:no-todo", revision: 1, mode: "steer",
      clauses: [{ id: "todo", violation: { code: "TODO", anchor: "witness.span", message: "Resolve it." }, forbid: { regex: { pattern: "TODO", source: "file.content" } } }],
    }));
    // `rerail packs list` reads the checkout it is run in; `packsOutput` restores every mock after it runs.
    const list = async (): Promise<string> => {
      vi.spyOn(process, "cwd").mockReturnValue(worktree);
      return await packsOutput(["list"], linkingPackStore(home, {}));
    };

    expect(await list()).toContain("  Not running: Rerail is not on in this checkout. `rerail start` turns it on.");

    const database = openRerailDatabase(join(home, "rerail.sqlite"));
    const { repositoryKey } = recordCheckout(database, worktree);
    setRepositoryStarted(database, repositoryKey, true);
    const started = await list();
    expect(started).toContain("  Not running: this repo is not set up yet, so no rule runs here. `rerail start` sets it up.");
    expect(started).toMatch(/^ {2}local:no-todo \(code, steer\)$/mu);

    setUpRepository(database, repositoryKey, { packs: [] });
    database.$client.close();
    expect(await list()).not.toContain("Not running");
  });
});
