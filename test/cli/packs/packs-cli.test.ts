import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, renameSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, join } from "node:path";
import Database from "better-sqlite3";
import { afterEach, describe, expect, it, vi } from "vitest";
import { packAddSpec, runPacksCommand } from "../../../src/cli/packs-cli.js";
import { addAttachment, listRepositories, openRerailDatabase, recordCheckout, setUpRepository, shellWord } from "../../../src/engine/index.js";
import { setRepositoryStarted } from "../../../src/runtime/index.js";
import { installedPackagesOf, type PackStore } from "../../../src/setup/index.js";
import { attachedPacks } from "../../support/attached-packs.js";
import { directoryPackStore, repositoryPackVersions } from "../../support/directory-pack-store.js";
import { installPack, installPackDirectory, linkingPackStore, thirdPartyPack, withOlderTokenRule } from "../../support/installed-packs.js";
import { fixturesPath, repositoryPath } from "../../support/oracles.js";
import { removeFolderSync } from "../../support/platform/remove-folder.js";
import { stubUserHome } from "../../support/user-home.js";

/** The folder whose Git calls, and its subfolders', give no answer, as a Git that runs past its time limit; none when undefined. */
const unanswering = vi.hoisted((): { folder: string | undefined } => ({ folder: undefined }));
vi.mock("../../../src/engine/git.js", async () => {
  const actual = await vi.importActual<typeof import("../../../src/engine/git.js")>("../../../src/engine/git.js");
  // Ended as spawnSync ends a Git at its time limit.
  const timeout = Object.assign(new Error("spawnSync git ETIMEDOUT"), { code: "ETIMEDOUT" });
  return {
    ...actual,
    runGit: (...args: Parameters<typeof actual.runGit>) => unanswering.folder !== undefined && args[0].startsWith(unanswering.folder)
      ? { status: null, stdout: "", stderr: "", error: timeout }
      : actual.runGit(...args),
  };
});

// A test that reads every installed pack cold reads the python pack's rules, which the product allows 5 minutes
// (decision 0771 §8, rr-budgets.ts): on a slow runner such a read alone passes a minute, so the test's own limit sits
// above the product's, and a read that runs out ends with its message rather than the test's timeout.
const COLD_PACK_READ_MS = process.platform === "win32" ? 480_000 : 360_000;

const homes: string[] = [];
afterEach(() => {
  unanswering.folder = undefined;
  vi.restoreAllMocks();
  vi.unstubAllEnvs();
  for (const home of homes.splice(0)) removeFolderSync(home);
});

/** A fresh Rerail home, removed after the test. */
function temporaryHome(): string {
  const home = mkdtempSync(join(tmpdir(), "rerail-packs-cli-"));
  homes.push(home);
  return home;
}

/** `text` matched as it is by a regular expression. */
const literal = (text: string): string => text.replace(/[.*+?^${}()|[\]\\]/gu, "\\$&");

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

  it("says why a pack named again stays left out at the version it is pinned to, after the list, and fails", async () => {
    const home = temporaryHome();
    installPackDirectory(thirdPartyPack(join(home, "copies"), "rerail-pack-lint", "lint", "0.3.0", "<0.1.0"), "rerail-pack-lint", home, "0.3.0");
    // npm keeps a saved exact version: installing the bare package name again changes nothing.
    const installs: string[][] = [];
    const store: PackStore = {
      home,
      fetch: async () => ({ fetched: [], problems: [], release: async () => {} }),
      install: async specs => void installs.push([...specs]),
      remove: async () => {},
    };
    const output: string[] = [];
    vi.spyOn(process.stdout, "write").mockImplementation(chunk => (output.push(String(chunk)), true));

    await expect(runPacksCommand(["add", "rerail-pack-lint"], () => "usage", store)).rejects.toThrow(
      /^rerail-pack-lint@0\.3\.0 was not added: Rerail leaves it out, since it is for Rerail <0\.1\.0, and this Rerail is [^ ]+\. Adding a pack by its name keeps the version installed: `rerail packs update` moves it to the newest version that fits, or `rerail packs add rerail-pack-lint@<version>` installs the version you name\.$/u,
    );

    expect(installs).toEqual([["rerail-pack-lint"]]);
    expect(output.join("")).toContain("  left out: rerail-pack-lint@0.3.0: ");
    // Named twice, once at its version: said once.
    const twice = runPacksCommand(["add", "rerail-pack-lint", "rerail-pack-lint@0.3.0"], () => "usage", store);
    await expect(twice).rejects.toThrow(/^rerail-pack-lint@0\.3\.0 was not added: [^\n]+$/u);
  });

  it("says why a pack whose core range cannot be read stays left out, and fails", async () => {
    const home = temporaryHome();
    installPackDirectory(thirdPartyPack(join(home, "copies"), "rerail-pack-lint", "lint", "0.3.0", "not-a-range"), "rerail-pack-lint", home, "0.3.0");
    const store: PackStore = {
      home,
      fetch: async () => ({ fetched: [], problems: [], release: async () => {} }),
      install: async () => {},
      remove: async () => {},
    };
    vi.spyOn(process.stdout, "write").mockImplementation(() => true);

    await expect(runPacksCommand(["add", "rerail-pack-lint"], () => "usage", store)).rejects.toThrow(
      /^rerail-pack-lint@0\.3\.0 was not added: Rerail leaves it out, since it is for Rerail not-a-range, and this Rerail is [^ ]+\. Adding a pack by its name keeps the version installed: /u,
    );
  });

  it("leaves a pack left out for a reason other than its core range to the list, and succeeds", async () => {
    const home = temporaryHome();
    // Installed under another package than its package.json names: left out, and no version of it is what fits.
    installPackDirectory(thirdPartyPack(join(home, "copies"), "rerail-pack-lint", "lint", "0.3.0"), "rerail-pack-other", home, "0.3.0");
    const store: PackStore = {
      home,
      fetch: async () => ({ fetched: [], problems: [], release: async () => {} }),
      install: async () => {},
      remove: async () => {},
    };

    expect(await packsOutput(["add", "rerail-pack-other"], store)).toMatch(/^ {2}left out: rerail-pack-other@0\.3\.0: it is installed as rerail-pack-other/mu);
  });
});

describe("rerail packs add in a checkout", () => {
  /** A Git checkout Rerail has recorded in `home`, set up (with no packs) unless `setUp` is false. */
  function recordedCheckout(home: string, setUp = true): { checkout: string; repositoryKey: string } {
    const checkout = realpathSync(mkdtempSync(join(tmpdir(), "rerail-packs-cli-checkout-")));
    homes.push(checkout);
    execFileSync("git", ["init", "-q"], { cwd: checkout });
    const database = openRerailDatabase(join(home, "rerail.sqlite"));
    try {
      const { repositoryKey } = recordCheckout(database, checkout, "person");
      if (setUp) setUpRepository(database, repositoryKey, { packs: [] });
      return { checkout, repositoryKey };
    } finally {
      database.$client.close();
    }
  }

  /** The packs added to the repository of `checkout` (`attachedPacks`), and whether it is set up. */
  function addedPacks(home: string, checkout: string, repositoryKey: string): { packs: string[]; setUp: boolean } {
    const databasePath = join(home, "rerail.sqlite");
    const database = openRerailDatabase(databasePath, { readonly: true });
    try {
      const listed = listRepositories(database).find(repository => repository.repositoryKey === repositoryKey);
      return { packs: attachedPacks(checkout, databasePath), setUp: listed !== undefined && listed.configuredAt !== null };
    } finally {
      database.$client.close();
    }
  }

  /**
   * A `linkingPackStore` that installs every spec, a tarball, as the pack `folder` holds: npm unpacks the tarball and
   * records it as `file:<tarball>`, which is how Rerail knows the pack came from it.
   */
  function tarballPackStore(home: string, folder: string, packageName: string): ReturnType<typeof linkingPackStore> {
    const store = linkingPackStore(home, {});
    store.install = async specs => {
      store.installs.push([...specs]);
      for (const spec of specs) installPackDirectory(folder, packageName, home, `file:${spec}`);
    };
    return store;
  }

  /** What `rerail packs add <args>` prints run in `checkout`. */
  async function addIn(checkout: string, args: readonly string[], store: PackStore): Promise<string> {
    vi.spyOn(process, "cwd").mockReturnValue(checkout);
    return await packsOutput(["add", ...args], store);
  }

  it("adds a pack installed from a folder to the repository of the checkout it is run in, for the whole repository", async () => {
    const home = temporaryHome();
    const { checkout, repositoryKey } = recordedCheckout(home);
    const folder = thirdPartyPack(join(home, "copies"), "rerail-pack-conventions", "conventions");

    const text = await addIn(checkout, [folder], linkingPackStore(home, {}));

    expect(addedPacks(home, checkout, repositoryKey)).toEqual({ packs: ["conventions"], setUp: true });
    expect(text).toContain(`Added to ${basename(checkout)}, for the whole repository: conventions`);
  });

  it("adds a pack named again that is installed already, and changes nothing for one added already", async () => {
    const home = temporaryHome();
    const { checkout, repositoryKey } = recordedCheckout(home);
    const folder = thirdPartyPack(join(home, "copies"), "rerail-pack-conventions", "conventions");
    const store = linkingPackStore(home, { "@neralabs/rerail-pack-valid": fixturesPath("packs", "valid") });
    // Installed before `packs add` added packs anywhere: in the home, added to no repository.
    installPackDirectory(folder, "rerail-pack-conventions", home);

    await addIn(checkout, [folder], store);
    expect(addedPacks(home, checkout, repositoryKey).packs).toEqual(["conventions"]);

    const text = await addIn(checkout, [folder, "valid@0.1.0"], store);
    expect(addedPacks(home, checkout, repositoryKey).packs).toEqual(["conventions", "valid"]);
    expect(text).toContain(`Added to ${basename(checkout)}, for the whole repository: valid`);
    expect(text).toContain(`Added to ${basename(checkout)} already: conventions`);
  });

  it("sets a recorded repository that is not set up up with the pack, without starting Rerail there", async () => {
    const home = temporaryHome();
    const { checkout, repositoryKey } = recordedCheckout(home, false);
    const store = linkingPackStore(home, { "@neralabs/rerail-pack-valid": fixturesPath("packs", "valid") });

    const text = await addIn(checkout, ["valid@0.1.0"], store);

    expect(addedPacks(home, checkout, repositoryKey)).toEqual({ packs: ["valid"], setUp: true });
    expect(text).toContain(`Added to ${basename(checkout)}, for the whole repository: valid. ${basename(checkout)} is set up with it now.`);
    expect(text).toContain("  Not running: Rerail is not on in this checkout. `rerail start` turns it on.");
  });

  it("adds a pack kept in the repository, named by a path relative to where it is run, from any folder of the checkout", async () => {
    const home = temporaryHome();
    const { checkout, repositoryKey } = recordedCheckout(home);
    // The repository keeps one project's rules as a pack in that project's .rerail folder.
    const project = join(checkout, "web-client");
    const folder = thirdPartyPack(project, "rerail-pack-web-client", "web-client");
    const pack = join(project, ".rerail");
    renameSync(folder, pack);
    const store = linkingPackStore(home, {});

    const text = await addIn(checkout, ["./web-client/.rerail"], store);
    expect(addedPacks(home, checkout, repositoryKey).packs).toEqual(["web-client"]);
    expect(text).toContain(`Added to ${basename(checkout)}, for the whole repository: web-client`);
    // Rerail is not on in the checkout; said of the checkout, not of the folder it was run in.
    expect(text).toContain("  Not running: Rerail is not on in this checkout. `rerail start` turns it on.");

    expect(await addIn(project, ["./.rerail"], store)).toContain(`Added to ${basename(checkout)} already: web-client`);
  });

  /**
   * A set-up repository `web-client` that keeps its rules as a pack in its own `.rerail` folder, inside a folder
   * Rerail does not know: run there, `rerail packs add ./web-client/.rerail` names it.
   */
  function repositoryInPlainFolder(home: string): { parent: string; checkout: string; repositoryKey: string } {
    const parent = realpathSync(mkdtempSync(join(tmpdir(), "rerail-packs-cli-parent-")));
    homes.push(parent);
    const checkout = join(parent, "web-client");
    mkdirSync(checkout);
    execFileSync("git", ["init", "-q"], { cwd: checkout });
    renameSync(thirdPartyPack(checkout, "rerail-pack-web-client", "web-client"), join(checkout, ".rerail"));
    const database = openRerailDatabase(join(home, "rerail.sqlite"));
    try {
      const { repositoryKey } = recordCheckout(database, checkout, "person");
      setUpRepository(database, repositoryKey, { packs: [] });
      return { parent, checkout, repositoryKey };
    } finally {
      database.$client.close();
    }
  }

  it("adds a pack from a folder to the repository holding that folder, when run in a folder Rerail does not know", async () => {
    const home = temporaryHome();
    const { parent, checkout, repositoryKey } = repositoryInPlainFolder(home);

    const text = await addIn(parent, ["./web-client/.rerail"], linkingPackStore(home, {}));

    expect(addedPacks(home, checkout, repositoryKey).packs).toEqual(["web-client"]);
    expect(text).toContain(`Rerail does not know ${parent}; ${join(checkout, ".rerail")} is in web-client:\n`
      + "Added to web-client, for the whole repository: web-client\n");
    expect(text).not.toContain("Not added");
  });

  it("names the packs it adds nowhere when run in a folder Rerail does not know, beside one from a folder it does", async () => {
    const home = temporaryHome();
    const { parent, checkout, repositoryKey } = repositoryInPlainFolder(home);
    const outside = thirdPartyPack(join(home, "copies"), "rerail-pack-conventions", "conventions");
    const store = linkingPackStore(home, { "@neralabs/rerail-pack-valid": fixturesPath("packs", "valid") });

    const text = await addIn(parent, ["./web-client/.rerail", "valid@0.1.0", outside], store);

    expect(addedPacks(home, checkout, repositoryKey).packs).toEqual(["web-client"]);
    expect(text).toContain("Added to web-client, for the whole repository: web-client\n");
    expect(text).toContain(`Not added to a repository: valid, conventions: Rerail does not know ${parent}.`);
  });

  it("does not add a pack kept in a set-up checkout from a coding agent's session run from a folder Rerail does not know", async () => {
    const home = temporaryHome();
    const { checkout, repositoryKey } = recordedCheckout(home);
    const folder = thirdPartyPack(checkout, "rerail-pack-web-client", "web-client");
    renameSync(folder, join(checkout, ".rerail"));
    vi.stubEnv("CLAUDECODE", "1");

    const text = await addIn(dirname(checkout), [`./${basename(checkout)}/.rerail`], linkingPackStore(home, {}));

    expect(addedPacks(home, checkout, repositoryKey).packs).toEqual([]);
    expect(text).toContain(`Not added to ${basename(checkout)}: a coding agent adds a pack only to the repository it runs in, which ${basename(checkout)} is not (Claude Code runs this command, CLAUDECODE is set). `
      + `Ask the person to add it on the dashboard's Rule packs page, or to run rerail packs add ./${basename(checkout)}/.rerail in their own terminal.`);
  });

  it("only installs a pack from a folder outside every checkout Rerail knows, run from a folder it does not know", async () => {
    const home = temporaryHome();
    const { checkout, repositoryKey } = recordedCheckout(home);
    const elsewhere = realpathSync(mkdtempSync(join(tmpdir(), "rerail-packs-cli-elsewhere-")));
    homes.push(elsewhere);
    const folder = thirdPartyPack(elsewhere, "rerail-pack-conventions", "conventions");

    const text = await addIn(elsewhere, [folder], linkingPackStore(home, {}));

    expect(addedPacks(home, checkout, repositoryKey).packs).toEqual([]);
    expect(text).toContain(`Not added to a repository: Rerail does not know ${elsewhere}.`);
  });

  it("adds a pack installed from a tarball kept in a checkout Rerail knows to that checkout's repository, run from a folder it does not know", async () => {
    const home = temporaryHome();
    const { checkout, repositoryKey } = recordedCheckout(home);
    const folder = thirdPartyPack(join(home, "copies"), "rerail-pack-conventions", "conventions");
    writeFileSync(join(checkout, "rerail-pack-conventions-1.0.0.tgz"), "");

    const text = await addIn(dirname(checkout), [`./${basename(checkout)}/rerail-pack-conventions-1.0.0.tgz`], tarballPackStore(home, folder, "rerail-pack-conventions"));

    expect(addedPacks(home, checkout, repositoryKey).packs).toEqual(["conventions"]);
    expect(text).toContain(`Added to ${basename(checkout)}, for the whole repository: conventions`);
  });

  it("adds each pack to the repository of the checkout holding its folder when one command names packs in two checkouts", async () => {
    const home = temporaryHome();
    const first = recordedCheckout(home);
    const second = recordedCheckout(home);
    renameSync(thirdPartyPack(first.checkout, "rerail-pack-web-client", "web-client"), join(first.checkout, ".rerail"));
    renameSync(thirdPartyPack(second.checkout, "rerail-pack-conventions", "conventions"), join(second.checkout, ".rerail"));

    const text = await addIn(dirname(first.checkout), [`./${basename(first.checkout)}/.rerail`, `./${basename(second.checkout)}/.rerail`], linkingPackStore(home, {}));

    expect(addedPacks(home, first.checkout, first.repositoryKey).packs).toEqual(["web-client"]);
    expect(addedPacks(home, second.checkout, second.repositoryKey).packs).toEqual(["conventions"]);
    expect(text).toContain(`Added to ${basename(first.checkout)}, for the whole repository: web-client`);
    expect(text).toContain(`Added to ${basename(second.checkout)}, for the whole repository: conventions`);
    expect(text).not.toContain("Not added to a repository");
  });

  /** Runs Git in `cwd` with an identity, signing off, and local clones allowed, as a test's own repositories need. */
  function git(cwd: string, args: readonly string[]): void {
    const settings = ["user.name=Rerail test", "user.email=test@example.com", "commit.gpgsign=false", "protocol.file.allow=always"];
    execFileSync("git", [...settings.flatMap(setting => ["-c", setting]), ...args], { cwd, stdio: "ignore" });
  }

  it("does not add a pack kept in a Git repository Rerail does not know to the checkout around it, nor set that one up", async () => {
    const home = temporaryHome();
    const { checkout, repositoryKey } = recordedCheckout(home, false);
    const inner = join(checkout, "vendor", "acme");
    mkdirSync(inner, { recursive: true });
    git(inner, ["init", "-q"]);
    renameSync(thirdPartyPack(inner, "rerail-pack-acme", "acme"), join(inner, ".rerail"));
    vi.stubEnv("CLAUDECODE", "1");
    // Run through a link, so the pack's folder is named by another path than the clone's own.
    const linked = realpathSync(mkdtempSync(join(tmpdir(), "rerail-packs-cli-link-")));
    homes.push(linked);
    symlinkSync(checkout, join(linked, "outer"), "junction");

    const text = await addIn(linked, ["./outer/vendor/acme/.rerail"], linkingPackStore(home, {}));

    expect(addedPacks(home, checkout, repositoryKey)).toEqual({ packs: [], setUp: false });
    expect(text).toContain(`Not added to a repository: acme: ${join(inner, ".rerail")} is in ${inner}, a Git repository Rerail does not know. `
      + "Run `rerail packs add` in it, which sets it up with the pack.");
    expect(text).not.toContain(`Added to ${basename(checkout)}`);
  });

  it("does not add a pack kept in a submodule Rerail does not know to the checkout holding the submodule", async () => {
    const home = temporaryHome();
    const { checkout, repositoryKey } = recordedCheckout(home);
    const upstream = realpathSync(mkdtempSync(join(tmpdir(), "rerail-packs-cli-upstream-")));
    homes.push(upstream);
    git(upstream, ["init", "-q"]);
    renameSync(thirdPartyPack(upstream, "rerail-pack-acme", "acme"), join(upstream, ".rerail"));
    git(upstream, ["add", "."]);
    git(upstream, ["commit", "-qm", "acme's pack"]);
    git(checkout, ["submodule", "add", "-q", upstream, "vendor/acme"]);
    const submodule = join(checkout, "vendor", "acme");

    const text = await addIn(dirname(checkout), [`./${basename(checkout)}/vendor/acme/.rerail`], linkingPackStore(home, {}));

    expect(addedPacks(home, checkout, repositoryKey).packs).toEqual([]);
    expect(text).toContain(`Not added to a repository: acme: ${join(submodule, ".rerail")} is in ${submodule}, a Git repository Rerail does not know.`);
  });

  it("does not climb past a linked worktree whose Git folder is gone to the checkout holding it", async () => {
    const home = temporaryHome();
    const { checkout, repositoryKey } = recordedCheckout(home, false);
    git(checkout, ["commit", "-q", "--allow-empty", "-m", "first"]);
    const worktree = join(checkout, "linked");
    git(checkout, ["worktree", "add", "-q", "-b", "linked", worktree]);
    renameSync(thirdPartyPack(worktree, "rerail-pack-acme", "acme"), join(worktree, ".rerail"));
    removeFolderSync(join(checkout, ".git", "worktrees", "linked"));

    const text = await addIn(dirname(checkout), [`./${basename(checkout)}/linked/.rerail`], linkingPackStore(home, {}));

    expect(addedPacks(home, checkout, repositoryKey)).toEqual({ packs: [], setUp: false });
    expect(text).toContain(`Not added to a repository: Rerail does not know ${dirname(checkout)}.`);
  });

  it("does not climb past a folder Git gave no answer for to the checkout around it", async () => {
    const home = temporaryHome();
    const { checkout, repositoryKey } = recordedCheckout(home);
    const inner = join(checkout, "vendor", "acme");
    mkdirSync(inner, { recursive: true });
    git(inner, ["init", "-q"]);
    renameSync(thirdPartyPack(inner, "rerail-pack-acme", "acme"), join(inner, ".rerail"));
    unanswering.folder = inner;

    const text = await addIn(dirname(checkout), [`./${basename(checkout)}/vendor/acme/.rerail`], linkingPackStore(home, {}));

    expect(addedPacks(home, checkout, repositoryKey).packs).toEqual([]);
    expect(text).toContain(`Not added to a repository: Rerail does not know ${dirname(checkout)}.`);
  });

  it("adds no pack to any repository when the database fails while it adds packs kept in two checkouts", { timeout: 30_000 }, async () => {
    const home = temporaryHome();
    const first = recordedCheckout(home);
    const second = recordedCheckout(home);
    renameSync(thirdPartyPack(first.checkout, "rerail-pack-web-client", "web-client"), join(first.checkout, ".rerail"));
    renameSync(thirdPartyPack(second.checkout, "rerail-pack-conventions", "conventions"), join(second.checkout, ".rerail"));
    // The second repository's write fails after the first repository's is made.
    const writer = new Database(join(home, "rerail.sqlite"));
    writer.exec("CREATE TRIGGER fail_conventions BEFORE INSERT ON rule_attachments WHEN NEW.source_id = 'conventions' BEGIN SELECT RAISE(ABORT, 'disk I/O error'); END");
    writer.close();

    await expect(addIn(dirname(first.checkout), [`./${basename(first.checkout)}/.rerail`, `./${basename(second.checkout)}/.rerail`], linkingPackStore(home, {})))
      .rejects.toThrow(/^Not added to a repository: disk I\/O error\. The pack is installed: run `rerail packs add` again/u);

    expect(addedPacks(home, first.checkout, first.repositoryKey).packs).toEqual([]);
    expect(addedPacks(home, second.checkout, second.repositoryKey).packs).toEqual([]);
  });

  it("does not add a second period when a database refusal already ends with one", async () => {
    const home = temporaryHome();
    const { checkout } = recordedCheckout(home);
    writeFileSync(join(home, "rerail.sqlite"), "not a sqlite database");

    const error = await addIn(checkout, [thirdPartyPack(join(home, "copies"), "rerail-pack-demo", "demo")], linkingPackStore(home, {}))
      .catch((caught: unknown) => caught);
    const message = error instanceof Error ? error.message : String(error);
    expect(message).toMatch(/^Not added to a repository: .+\. The pack is installed: run `rerail packs add` again/u);
    expect(message).not.toContain(".. The pack is installed:");
  });

  it("adds a pack kept in a checkout outside Git that Rerail knows to its repository, run from a folder it does not know", async () => {
    const home = temporaryHome();
    const checkout = realpathSync(mkdtempSync(join(tmpdir(), "rerail-packs-cli-notes-")));
    homes.push(checkout);
    const database = openRerailDatabase(join(home, "rerail.sqlite"));
    const { repositoryKey } = recordCheckout(database, checkout, "person");
    setUpRepository(database, repositoryKey, { packs: [] });
    database.$client.close();
    // Outside Git the pack's folder is no checkout of its own; the checkout recorded above it holds it.
    const project = join(checkout, "web-client");
    renameSync(thirdPartyPack(project, "rerail-pack-web-client", "web-client"), join(project, ".rerail"));

    const text = await addIn(dirname(checkout), [`./${basename(checkout)}/web-client/.rerail`], linkingPackStore(home, {}));

    expect(addedPacks(home, checkout, repositoryKey).packs).toEqual(["web-client"]);
    expect(text).toContain(`Added to ${basename(checkout)}, for the whole repository: web-client`);
    expect(text).not.toContain("Not added to a repository");
  });

  it("adds packs kept in two worktrees of one repository to it together, setting it up with both", async () => {
    const home = temporaryHome();
    const { checkout, repositoryKey } = recordedCheckout(home, false);
    execFileSync("git", ["-C", checkout, "-c", "user.email=test@example.com", "-c", "user.name=Test", "commit", "-q", "--allow-empty", "-m", "first"]);
    const worktree = join(realpathSync(temporaryHome()), "worktree");
    execFileSync("git", ["-C", checkout, "worktree", "add", "-q", worktree]);
    renameSync(thirdPartyPack(checkout, "rerail-pack-web-client", "web-client"), join(checkout, ".rerail"));
    renameSync(thirdPartyPack(worktree, "rerail-pack-conventions", "conventions"), join(worktree, ".rerail"));

    const text = await addIn(dirname(checkout), [join(checkout, ".rerail"), join(worktree, ".rerail")], linkingPackStore(home, {}));

    expect(addedPacks(home, checkout, repositoryKey)).toEqual({ packs: ["conventions", "web-client"], setUp: true });
    expect(text).toContain(`Rerail does not know ${dirname(checkout)}; ${join(checkout, ".rerail")} and ${join(worktree, ".rerail")} are in ${basename(checkout)}:\n`
      + `Added to ${basename(checkout)}, for the whole repository: web-client, conventions. ${basename(checkout)} is set up with it now.`);
    expect(text).toContain(`  Not running: Rerail is not on in ${checkout}. \`rerail start\` there turns it on.`);
    expect(text).toContain(`  Not running: Rerail is not on in ${worktree}. \`rerail start\` there turns it on.`);
    expect(text).not.toContain("Not added");
  });

  it("does not set up a repository that is not set up from a coding agent's session run outside it, as the API refuses it", async () => {
    const home = temporaryHome();
    const { checkout, repositoryKey } = recordedCheckout(home, false);
    renameSync(thirdPartyPack(checkout, "rerail-pack-web-client", "web-client"), join(checkout, ".rerail"));
    vi.stubEnv("CLAUDECODE", "1");

    const text = await addIn(dirname(checkout), [`./${basename(checkout)}/.rerail`], linkingPackStore(home, {}));

    expect(addedPacks(home, checkout, repositoryKey)).toEqual({ packs: [], setUp: false });
    expect(text).toContain(`Not added to ${basename(checkout)}: a coding agent adds a pack only to the repository it runs in`);
  });

  it("only installs on a machine where Rerail keeps no database, even in a Git repository, and says so", async () => {
    const home = temporaryHome();
    const elsewhere = realpathSync(mkdtempSync(join(tmpdir(), "rerail-packs-cli-elsewhere-")));
    homes.push(elsewhere);
    execFileSync("git", ["init", "-q"], { cwd: elsewhere });
    const store = linkingPackStore(home, { "@neralabs/rerail-pack-valid": fixturesPath("packs", "valid") });

    const text = await addIn(elsewhere, ["valid@0.1.0"], store);

    expect(store.installs).toEqual([["@neralabs/rerail-pack-valid@0.1.0"]]);
    expect(text).toContain("Only installed: Rerail is not set up on this machine, so the pack is added to no repository.");
    // No database is made for it, as on a CI machine that installs packs for `rerail scan --pack`.
    expect(existsSync(join(home, "rerail.sqlite"))).toBe(false);
  });

  it("adds to the set-up repository a coding agent's session runs in, as rules add does", async () => {
    const home = temporaryHome();
    const { checkout, repositoryKey } = recordedCheckout(home);
    const folder = thirdPartyPack(checkout, "rerail-pack-web-client", "web-client");
    renameSync(folder, join(checkout, ".rerail"));
    vi.stubEnv("CLAUDECODE", "1");

    const text = await addIn(checkout, ["./.rerail"], linkingPackStore(home, {}));

    expect(addedPacks(home, checkout, repositoryKey)).toEqual({ packs: ["web-client"], setUp: true });
    expect(text).toContain(`Added to ${basename(checkout)}, for the whole repository: web-client`);
    expect(text).not.toContain("Not added");
  });

  it("records a Git repository Rerail does not know that it runs in, and sets it up with the pack, from a coding agent's session too", async () => {
    const home = temporaryHome();
    // The database exists: Rerail is set up on this machine, but has never seen this repository.
    recordedCheckout(home);
    const checkout = realpathSync(mkdtempSync(join(tmpdir(), "rerail-packs-cli-new-")));
    homes.push(checkout);
    execFileSync("git", ["init", "-q"], { cwd: checkout });
    renameSync(thirdPartyPack(checkout, "rerail-pack-web-client", "web-client"), join(checkout, ".rerail"));
    vi.stubEnv("CLAUDECODE", "1");

    const text = await addIn(checkout, ["./.rerail"], linkingPackStore(home, {}));

    const database = openRerailDatabase(join(home, "rerail.sqlite"), { readonly: true });
    const recorded = listRepositories(database).find(repository => repository.checkouts.some(known => known.checkoutPath === checkout));
    database.$client.close();
    expect(recorded).toBeDefined();
    expect(addedPacks(home, checkout, recorded!.repositoryKey)).toEqual({ packs: ["web-client"], setUp: true });
    expect(text).toContain(`Added to ${basename(checkout)}, for the whole repository: web-client. ${basename(checkout)} is set up with it now.`);
    expect(text).toContain("  Not running: Rerail is not on in this checkout. `rerail start` turns it on.");
  });

  it("sets up a recorded repository that is not set up from a coding agent's session, as the API allows it", async () => {
    const home = temporaryHome();
    const { checkout, repositoryKey } = recordedCheckout(home, false);
    vi.stubEnv("CLAUDECODE", "1");

    const text = await addIn(checkout, ["valid@0.1.0"], linkingPackStore(home, { "@neralabs/rerail-pack-valid": fixturesPath("packs", "valid") }));

    expect(addedPacks(home, checkout, repositoryKey)).toEqual({ packs: ["valid"], setUp: true });
    expect(text).toContain(`Added to ${basename(checkout)}, for the whole repository: valid. ${basename(checkout)} is set up with it now.`);
  });

  it("adds a pack installed from a tarball, named by its path", async () => {
    const home = temporaryHome();
    const { checkout, repositoryKey } = recordedCheckout(home);
    const folder = thirdPartyPack(join(home, "copies"), "rerail-pack-conventions", "conventions");
    const tarball = join(checkout, "rerail-pack-conventions-1.0.0.tgz");
    writeFileSync(tarball, "");
    const store = tarballPackStore(home, folder, "rerail-pack-conventions");

    const text = await addIn(checkout, ["./rerail-pack-conventions-1.0.0.tgz"], store);

    expect(store.installs).toEqual([[tarball]]);
    expect(addedPacks(home, checkout, repositoryKey).packs).toEqual(["conventions"]);
    expect(text).toContain(`Added to ${basename(checkout)}, for the whole repository: conventions`);
  });

  it("still lists the packs it installed when the database keeps it from adding them, then fails saying so", { timeout: 30_000 }, async () => {
    const home = temporaryHome();
    const { checkout, repositoryKey } = recordedCheckout(home);
    const folder = thirdPartyPack(join(home, "copies"), "rerail-pack-conventions", "conventions");
    const output: string[] = [];
    vi.spyOn(process.stdout, "write").mockImplementation(chunk => {
      output.push(String(chunk));
      return true;
    });
    vi.spyOn(process, "cwd").mockReturnValue(checkout);
    // Another Rerail process holds the write lock past the connection's busy wait.
    const writer = new Database(join(home, "rerail.sqlite"));
    try {
      writer.exec("BEGIN IMMEDIATE");
      await expect(runPacksCommand(["add", folder], () => "usage", linkingPackStore(home, {})))
        .rejects.toThrow(/^Not added to a repository: database is locked\. The pack is installed: run `rerail packs add` again/u);
      writer.exec("ROLLBACK");
    } finally {
      writer.close();
    }

    expect(output.join("")).toContain(`rerail-pack-conventions@1.0.0 was installed from the folder ${folder}, not from npm, and Rerail has not reviewed it.`);
    expect(addedPacks(home, checkout, repositoryKey).packs).toEqual([]);
  });

  it("adds a pack to the repository when run in a linked worktree of a checkout Rerail knows", async () => {
    const home = temporaryHome();
    const { checkout, repositoryKey } = recordedCheckout(home);
    execFileSync("git", ["-C", checkout, "-c", "user.email=test@example.com", "-c", "user.name=Test", "commit", "-q", "--allow-empty", "-m", "first"]);
    const worktree = join(realpathSync(temporaryHome()), "worktree");
    execFileSync("git", ["-C", checkout, "worktree", "add", "-q", worktree]);
    const folder = thirdPartyPack(join(home, "copies"), "rerail-pack-conventions", "conventions");

    const text = await addIn(worktree, [folder], linkingPackStore(home, {}));

    expect(addedPacks(home, checkout, repositoryKey).packs).toEqual(["conventions"]);
    expect(text).toContain("for the whole repository: conventions");
  });

  it("adds to the repository from a coding agent's session in a linked worktree of its accepted checkout that Rerail has not recorded", async () => {
    const home = temporaryHome();
    const { checkout, repositoryKey } = recordedCheckout(home);
    execFileSync("git", ["-C", checkout, "-c", "user.email=test@example.com", "-c", "user.name=Test", "commit", "-q", "--allow-empty", "-m", "first"]);
    const worktree = join(realpathSync(temporaryHome()), "worktree");
    execFileSync("git", ["-C", checkout, "worktree", "add", "-q", worktree]);
    const folder = thirdPartyPack(join(home, "copies"), "rerail-pack-conventions", "conventions");
    vi.stubEnv("CLAUDECODE", "1");

    const text = await addIn(worktree, [folder], linkingPackStore(home, {}));

    expect(addedPacks(home, checkout, repositoryKey).packs).toEqual(["conventions"]);
    expect(text).toContain("for the whole repository: conventions");
  });

  it("adds nothing from a coding agent's session in a nested repository whose remote alone names a known repository, and a person's run there adds", async () => {
    const home = temporaryHome();
    const remote = "https://example.test/acme/known.git";
    const known = realpathSync(mkdtempSync(join(tmpdir(), "rerail-packs-cli-known-")));
    homes.push(known);
    for (const args of [["init", "-q"], ["remote", "add", "origin", remote]]) execFileSync("git", args, { cwd: known });
    const database = openRerailDatabase(join(home, "rerail.sqlite"));
    let knownKey: string;
    try {
      knownKey = recordCheckout(database, known, "person").repositoryKey;
      setUpRepository(database, knownKey, { packs: [] });
    } finally {
      database.$client.close();
    }
    // The agent's own checkout, and a repository it makes in it with the known repository's remote.
    const { checkout } = recordedCheckout(home);
    const nested = join(checkout, "vendor", "x");
    mkdirSync(nested, { recursive: true });
    for (const args of [["init", "-q"], ["remote", "add", "origin", remote]]) execFileSync("git", args, { cwd: nested });
    const folder = thirdPartyPack(join(home, "copies"), "rerail-pack-conventions", "conventions");
    vi.stubEnv("CLAUDECODE", "1");
    vi.spyOn(process, "cwd").mockReturnValue(nested);

    await expect(packsOutput(["add", folder], linkingPackStore(home, {})))
      .rejects.toThrow(new RegExp(`^Not added to a repository: Rerail checks nothing in ${literal(nested)} until a person accepts it into the repository its remote names`, "u"));
    expect(addedPacks(home, known, knownKey).packs).toEqual([]);

    vi.unstubAllEnvs();
    const text = await addIn(nested, [folder], linkingPackStore(home, {}));
    expect(addedPacks(home, known, knownKey).packs).toEqual(["conventions"]);
    expect(text).toContain("for the whole repository: conventions");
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
    expect(text).toContain("Its rules run as they are set, so in every repository that adds it, their steer text reaches the coding agent.");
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

    expect(text).toMatch(new RegExp(`^ {2}local@1\\.0\\.0 {2}.*rules start on {2}\\(from the folder ${literal(folder)}\\)$`, "mu"));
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
  it("says why no rule pack fits, then lists each pack once, with what it looks for", { timeout: COLD_PACK_READ_MS }, async () => {
    const root = realpathSync(temporaryHome());
    for (const path of ["tests/test_a.py", "tests/test_b.py", "scripts/release.py", "README.md"]) {
      mkdirSync(dirname(join(root, path)), { recursive: true });
      writeFileSync(join(root, path), "x = 1\n");
    }
    execFileSync("git", ["-C", root, "init", "-q"]);

    const text = await packsOutput(["recommend", "--repo", root], directoryPackStore(repositoryPath("packs"), ["python"], temporaryHome()));

    expect(text).toMatch(new RegExp([
      `No rule pack matches what ${literal(root)} is built with\\.`,
      "  Found           \\.py 3 · \\.md 1",
      "                  from Git’s list of files, which leaves out what Git ignores",
      "  Closest         Python excludes the 3 files it looks for: tests/ \\(2\\),",
      "                  scripts/ \\(1\\)",
      "Other rule packs:",
      "  @neralabs/rerail-pack-python@\\S+ \\(\\d+ rules\\): looks for \\*\\.py, \\*\\.pyi\n",
    ].join("\n"), "u"));
    expect(text).not.toContain("Packs look for");
  });

  it("refuses the home folder, from it, named with --repo or as the Git root above, before reading anything", async () => {
    // Python files a scan of the home folder would find, as it found a coding agent's plugin cache.
    const personHome = realpathSync(temporaryHome());
    mkdirSync(join(personHome, ".codex", "plugins", "app"), { recursive: true });
    writeFileSync(join(personHome, ".codex", "plugins", "app", "main.py"), "x = 1\n");
    stubUserHome(personHome);
    const store = directoryPackStore(repositoryPath("packs"), ["python"], temporaryHome());
    const fetch = vi.spyOn(store, "fetch");
    const refused = "Run rerail packs recommend inside a repository, or name one with --repo <dir>. It does not read your home folder, so nothing was read.";
    const cwd = vi.spyOn(process, "cwd");

    cwd.mockReturnValue(personHome);
    await expect(runPacksCommand(["recommend"], () => "usage", store)).rejects.toThrow(refused);
    await expect(runPacksCommand(["recommend", "--repo", personHome], () => "usage", store)).rejects.toThrow(refused);
    // As Windows PowerShell passes it, unexpanded.
    await expect(runPacksCommand(["recommend", "--repo", "~"], () => "usage", store)).rejects.toThrow(refused);
    // A home folder kept in Git: a folder in it is the home folder's checkout.
    execFileSync("git", ["-C", personHome, "init", "-q"]);
    cwd.mockReturnValue(join(personHome, ".codex"));
    await expect(runPacksCommand(["recommend"], () => "usage", store)).rejects.toThrow(refused);
    expect(fetch).not.toHaveBeenCalled();
  });

  it("still suggests packs in a project folder outside Git", { timeout: COLD_PACK_READ_MS }, async () => {
    const root = realpathSync(temporaryHome());
    mkdirSync(join(root, "app"), { recursive: true });
    writeFileSync(join(root, "app", "main.py"), "x = 1\n");

    vi.spyOn(process, "cwd").mockReturnValue(root);
    const text = await packsOutput(["recommend"], directoryPackStore(repositoryPath("packs"), ["python"], temporaryHome()));

    expect(text).toMatch(new RegExp(`^Rule packs suggested for ${literal(root)}:\\n {2}@neralabs/rerail-pack-python@`, "u"));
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
  /** `argument` as `recommend` writes it for a person to type: in PowerShell on Windows, else in a POSIX shell. */
  const typed = (argument: string): string => shellWord(process.platform === "win32" ? "powershell" : "posix", argument);

  it("gives the one command that installs and adds what is left, and nothing once it ran", { timeout: COLD_PACK_READ_MS }, async () => {
    const root = pythonRepository();
    const home = temporaryHome();
    const store = directoryPackStore(repositoryPath("packs"), ["python"], home);
    // `rerail packs add` adds to the repository of the folder it runs in; `packsOutput` restores every mock after it runs.
    const run = async (args: readonly string[]): Promise<string> => {
      vi.spyOn(process, "cwd").mockReturnValue(root);
      return await packsOutput(args, store);
    };
    const command = literal(`rerail packs add ${typed(`python@${pythonVersion}`)}`);

    // A folder Rerail does not know: `packs add` only installs there, and `rerail start` sets the repository up.
    expect(await run(["recommend"])).toMatch(new RegExp(`\\nInstall with: ${command}\\nThen, to turn on python, run rerail start in this repository: its set-up offers them\\n$`, "u"));
    installPack("python", home);
    expect(await run(["recommend"])).toMatch(/\(installed\)\nTo turn on python, run rerail start in this repository: its set-up offers them\n$/u);

    // Set up with none of them, as set-up's "Skip, I'll pick packs" leaves it: installed, so the command keeps its version.
    const database = openRerailDatabase(join(home, "rerail.sqlite"));
    setUpRepository(database, recordCheckout(database, root, "person").repositoryKey, { packs: [] });
    database.$client.close();
    expect(await run(["recommend"])).toMatch(new RegExp(`\\nTo turn on python, run in this repository: ${command}\\n$`, "u"));

    // The command it gives adds the pack, and then nothing is left to do.
    expect(await run(["add", `python@${pythonVersion}`])).toContain("Added to ");
    const added = await run(["recommend"]);
    expect(added).toMatch(/^ {2}@neralabs\/rerail-pack-python@\S+ \(\d+ rules\): .*\(installed, added here\)$/mu);
    expect(added).not.toContain("rerail packs add");
    expect(added).not.toContain("turn on");
  });

  it("leaves out a pack added in a folder, and gives a pack installed from a folder by its folder", { timeout: COLD_PACK_READ_MS }, async () => {
    const root = pythonRepository();
    const home = temporaryHome();
    const folder = thirdPartyPack(join(home, "copies"), "@acme/rerail-pack-acmego", "acmego");
    const pack = JSON.parse(readFileSync(join(folder, "pack.json"), "utf8")) as { rules: { id: string }[] };
    writeFileSync(join(folder, "pack.json"), JSON.stringify({ ...pack, rules: pack.rules.slice(0, 1) }));
    installPackDirectory(folder, "@acme/rerail-pack-acmego", home);
    const database = openRerailDatabase(join(home, "rerail.sqlite"));
    const { repositoryKey } = recordCheckout(database, root, "person");
    setUpRepository(database, repositoryKey, { packs: [] });
    addAttachment(database, { repositoryKey, sourceKind: "pack", sourceId: "python", folder: "app" });
    database.$client.close();

    const text = await packsOutput(["recommend", "--repo", root], directoryPackStore(repositoryPath("packs"), ["python"], home));

    expect(text).toMatch(/^ {2}@acme\/rerail-pack-acmego@1\.0\.0 \(1 rule\): .*\(installed\)$/mu);
    // python is added but not installed: the command installs it, and adds acmego from its folder.
    expect(text).toMatch(new RegExp(`\\nTo turn on acmego, python, run in this repository: ${literal(`rerail packs add ${typed(folder)} ${typed(`python@${pythonVersion}`)}`)}\\n$`, "u"));
    expect(text).not.toContain("rerail packs add @acme");
  });

  it("gives Rerail's own pack installed from a folder by its folder, at the version npm offers too", { timeout: COLD_PACK_READ_MS }, async () => {
    const root = pythonRepository();
    const home = temporaryHome();
    const folder = repositoryPath("packs", "python");
    installPackDirectory(folder, "python", home);
    const database = openRerailDatabase(join(home, "rerail.sqlite"));
    setUpRepository(database, recordCheckout(database, root, "person").repositoryKey, { packs: [] });
    database.$client.close();

    const text = await packsOutput(["recommend", "--repo", root], directoryPackStore(repositoryPath("packs"), ["python"], home));

    // npm's copy is the one discovery offers; running `python@<version>` would replace the folder's.
    expect(text).toMatch(new RegExp(`\\nTo turn on python, run in this repository: ${literal(`rerail packs add ${typed(folder)}`)}\\n$`, "u"));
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

  it("names each pack left out by a list of installed packs that is no JSON with a fixed reason, never the list's characters", async () => {
    const home = temporaryHome();
    installPackDirectory(fixturesPath("packs", "valid"), "valid", home);
    const record = join(home, "packs", "package.json");
    // The quote that opens the pack's spec damaged: the parser's message would quote the folder it came from.
    writeFileSync(record, '{"dependencies":{"@neralabs/rerail-pack-valid":#file:../../work/valid"}}');

    const text = await packsOutput(["list"], linkingPackStore(home, {}));

    expect(text).toMatch(new RegExp(`^ {2}left out: @neralabs/rerail-pack-valid@0\\.1\\.0: ${literal(record)} cannot be read: it is no JSON, so Rerail cannot tell which packs you installed; `, "mu"));
    expect(text).not.toContain("file:../");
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
    const { repositoryKey } = recordCheckout(database, worktree, "person");
    setRepositoryStarted(database, repositoryKey, true);
    const started = await list();
    expect(started).toContain("  Not running: this repo is not set up yet, so no rule runs here. `rerail start` sets it up.");
    expect(started).toMatch(/^ {2}local:no-todo \(code, steer\)$/mu);

    setUpRepository(database, repositoryKey, { packs: [] });
    database.$client.close();
    expect(await list()).not.toContain("Not running");
  });

  it("reports an unsatisfied .rerail/rerail.json in the checkout and propagated from its main checkout", async () => {
    const home = temporaryHome();
    const base = realpathSync(mkdtempSync(join(tmpdir(), "rerail-packs-cli-manifest-")));
    homes.push(base);
    const main = join(base, "main");
    mkdirSync(main);
    execFileSync("git", ["-c", "user.name=Test", "-c", "user.email=test@local", "init", "-q", "-b", "main"], { cwd: main });
    writeFileSync(join(main, "README.md"), "# repo\n");
    execFileSync("git", ["-c", "user.name=Test", "-c", "user.email=test@local", "add", "."], { cwd: main });
    execFileSync("git", ["-c", "user.name=Test", "-c", "user.email=test@local", "commit", "-q", "-m", "init"], { cwd: main });
    const linked = join(base, "linked");
    execFileSync("git", ["worktree", "add", "-q", "-b", "older", linked], { cwd: main });

    mkdirSync(join(main, ".rerail", "rules"), { recursive: true });
    writeFileSync(join(main, ".rerail", "rules", "no-todo.json"), JSON.stringify({
      format: "rerail.policy/v1", id: "local:no-todo", revision: 1, mode: "steer",
      clauses: [{ id: "todo", violation: { code: "TODO", anchor: "witness.span", message: "Resolve it." }, forbid: { regex: { pattern: "TODO", source: "file.content" } } }],
    }));
    writeFileSync(join(main, ".rerail", "rerail.json"), JSON.stringify({ core: ">=99.0.0" }));

    const database = openRerailDatabase(join(home, "rerail.sqlite"));
    const { repositoryKey } = recordCheckout(database, main, "person");
    recordCheckout(database, linked, "person");
    setUpRepository(database, repositoryKey, { packs: [] });
    database.$client.close();

    vi.spyOn(process, "cwd").mockReturnValue(main);
    const mainText = await packsOutput(["list"], linkingPackStore(home, {}));
    expect(mainText).toMatch(/left out: \.rerail\/rerail\.json: This repository needs Rerail >=99\.0\.0 \(you have .+\)\. Run rerail update\./u);
    expect(mainText).not.toContain("local:no-todo");

    vi.spyOn(process, "cwd").mockReturnValue(linked);
    const linkedText = await packsOutput(["list"], linkingPackStore(home, {}));
    expect(linkedText).toContain("This repository needs Rerail >=99.0.0");
    expect(linkedText).toContain("Run rerail update.");
    expect(linkedText).not.toContain("local:no-todo");
  });
});
