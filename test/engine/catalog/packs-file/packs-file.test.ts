import { mkdirSync, mkdtempSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { checkPackFolders, folderPackId, parsePacksFile, readPacksFile, repositoryPackDirectory, repositoryPackLayout } from "../../../../src/engine/catalog/packs-file/packs-file.js";
import { linkFolder, symlinkOrSkip } from "../../../support/platform/links.js";
import { removeFolderSync } from "../../../support/platform/remove-folder.js";

/** The file the packs in these tests are listed in, which every message about one names. */
const LISTED_IN = ".rerail/rerail.json";
const roots: string[] = [];
afterEach(() => {
  for (const root of roots.splice(0)) removeFolderSync(root);
});

function checkout(): string {
  const root = realpathSync(mkdtempSync(join(tmpdir(), "rerail-packs-file-")));
  roots.push(root);
  return root;
}

const file = (packs: unknown, extra: Record<string, unknown> = {}): string => JSON.stringify({ schema: "rerail.packs/1", packs, ...extra });

describe(".rerail/packs.json", () => {
  it("reads a Rerail pack by id, any pack by package name, and a folder in the repository, in the file's order", () => {
    expect(parsePacksFile(file([{ id: "complexity", version: "0.1.8" }, { path: "packs/acme" }, { id: "@acme/rerail-pack-sql", version: "1.0.0-next.2" }]))).toEqual([
      { kind: "published", packageName: "@neralabs/rerail-pack-complexity", id: "complexity", version: "0.1.8" },
      { kind: "repository", path: "packs/acme" },
      { kind: "published", packageName: "@acme/rerail-pack-sql", id: "sql", version: "1.0.0-next.2" },
    ]);
  });

  it("reads the .rerail/packs.json this repository committed before it moved to .rerail/rerail.json, as packs for the whole repository", () => {
    // The file still in use in other repositories; a change that refuses it breaks them.
    expect(parsePacksFile(file([{ id: "complexity", version: "0.1.9", config: { ceiling: 50 } }, { path: "packs/rerail" }]))).toEqual([
      { kind: "published", packageName: "@neralabs/rerail-pack-complexity", id: "complexity", version: "0.1.9", config: { ceiling: 50 } },
      { kind: "repository", path: "packs/rerail" },
    ]);
  });

  it("keeps a pack to the folders it names, on a published pack or a pack in the repository", () => {
    expect(parsePacksFile(file([{ id: "typescript", version: "0.1.8", folders: ["web", "admin/app"] }, { path: "packs/acme", folders: ["api"] }]))).toEqual([
      { kind: "published", packageName: "@neralabs/rerail-pack-typescript", id: "typescript", version: "0.1.8", folders: ["web", "admin/app"] },
      { kind: "repository", path: "packs/acme", folders: ["api"] },
    ]);
  });

  it("reads the option values an entry sets for its pack's rules, beside its folders", () => {
    expect(parsePacksFile(file([{ id: "complexity", version: "0.1.9", config: { ceiling: 10 } }, { path: "packs/acme", folders: ["api"], config: { "max-depth": 3 } }]))).toEqual([
      { kind: "published", packageName: "@neralabs/rerail-pack-complexity", id: "complexity", version: "0.1.9", config: { ceiling: 10 } },
      { kind: "repository", path: "packs/acme", folders: ["api"], config: { "max-depth": 3 } },
    ]);
  });

  it.each([
    [file([{ id: "complexity", version: "0.1.8" }, { id: "@neralabs/rerail-pack-complexity", version: "0.1.9" }]), "lists @neralabs/rerail-pack-complexity twice"],
    [file([{ id: "complexity", version: "latest" }]), "packs[0].version must be one exact version"],
    [file([{ id: "complexity" }]), "packs[0] must have \"id\" and \"version\" for a published pack, or \"path\""],
    [file([{ path: "packs/acme", version: "1.0.0" }]), "packs[0] must have \"id\" and \"version\""],
    [file([{ id: "Not A Pack", version: "1.0.0" }]), "packs[0].id \"Not A Pack\" is neither a pack id"],
    [file([{ path: "/etc" }]), "packs[0].path \"/etc\" is absolute"],
    [file([{ path: "packs/./acme" }]), "must name a folder inside the repository"],
    [file([{ path: "packs\\acme" }]), "uses \\"],
    [file([{ path: "packs/acme", folders: [] }]), "packs[0].folders must be a list of at least one folder"],
    [file([{ path: "packs/acme", folders: "web" }]), "packs[0].folders must be a list of at least one folder"],
    [file([{ id: "complexity", version: "0.1.8", folders: ["web/../legacy"] }]), "packs[0].folders[0] \"web/../legacy\" must name a folder inside the repository"],
    [file([{ id: "complexity", version: "0.1.8", folders: ["/srv"] }]), "packs[0].folders[0] \"/srv\" is absolute"],
    [file([{ id: "complexity", version: "0.1.8", folders: [3] }]), "packs[0].folders[0] is not a string"],
    [file([{ id: "complexity", version: "0.1.8", folders: ["web", "web"] }]), "packs[0].folders lists web twice"],
    [file([{ id: "complexity", version: "0.1.8", config: 10 }]), "packs[0].config must be an object of option names and their values"],
    [file([{ id: "complexity", version: "0.1.8", config: [10] }]), "packs[0].config must be an object of option names and their values"],
    [file([{ id: "complexity", version: "0.1.8", config: {} }]), "packs[0].config must be an object of option names and their values"],
    [file([], { rules: [] }), "is not a rerail.packs/1 document"],
    [JSON.stringify({ format: "rerail.packs/v1", packs: [] }), "is not a rerail.packs/1 document"],
    ["{\"schema\": \"rerail.packs/1\", \"schema\": \"rerail.packs/1\", \"packs\": []}", "schema"],
  ])("refuses %s", (text, message) => {
    expect(() => parsePacksFile(text)).toThrow(message);
  });

  it("is absent without the file, and never read through a symbolic link", context => {
    const root = checkout();
    expect(readPacksFile(root)).toBeUndefined();
    const elsewhere = checkout();
    writeFileSync(join(elsewhere, "packs.json"), file([]));
    mkdirSync(join(root, ".rerail"));
    symlinkOrSkip(context, join(elsewhere, "packs.json"), join(root, ".rerail", "packs.json"), "file");
    expect(() => readPacksFile(root)).toThrow(".rerail/packs.json is not a regular file");
  });

  it("finds a pack folder inside the checkout, and refuses one reached through a symbolic link or missing", () => {
    const root = checkout();
    mkdirSync(join(root, "packs", "acme"), { recursive: true });
    expect(repositoryPackDirectory(root, { kind: "repository", path: "packs/acme" }, LISTED_IN)).toBe(join(root, "packs", "acme"));
    const outside = checkout();
    linkFolder(outside, join(root, "linked"));
    expect(() => repositoryPackDirectory(root, { kind: "repository", path: "linked" }, LISTED_IN)).toThrow("whose path goes through a symbolic link");
    expect(() => repositoryPackDirectory(root, { kind: "repository", path: "packs/gone" }, LISTED_IN)).toThrow("which is not in the repository");
  });

  it("refuses a pack folder whose rules are reached through a symbolic link, as a scan at a ref would not read them", () => {
    const root = checkout();
    mkdirSync(join(root, "packs", "acme"), { recursive: true });
    const outside = checkout();
    linkFolder(outside, join(root, "packs", "acme", "rules"));
    expect(() => repositoryPackDirectory(root, { kind: "repository", path: "packs/acme" }, LISTED_IN)).toThrow("packs/acme, which holds a symbolic link at rules");
  });

  it("checks a pack's folders as it checks a pack's path: in the checkout, a folder, reached through no symbolic link", () => {
    const root = checkout();
    mkdirSync(join(root, "web"));
    writeFileSync(join(root, "README.md"), "");
    linkFolder(checkout(), join(root, "linked"));
    const pack = (folders: string[]) => ({ kind: "published" as const, packageName: "@neralabs/rerail-pack-typescript", id: "typescript", version: "0.1.8", folders });
    expect(() => checkPackFolders(root, pack(["web"]), LISTED_IN)).not.toThrow();
    expect(() => checkPackFolders(root, pack(["web", "admin"]), LISTED_IN)).toThrow(".rerail/rerail.json lists the folder admin for @neralabs/rerail-pack-typescript@0.1.8, which is not in the repository");
    expect(() => checkPackFolders(root, pack(["README.md"]), LISTED_IN)).toThrow("which is not a folder");
    expect(() => checkPackFolders(root, pack(["linked"]), LISTED_IN)).toThrow("whose path goes through a symbolic link");
  });

  it.each([
    ["platform-clients-react/.rerail", "platform-clients-react-rerail"],
    ["design-system/.rerail", "design-system-rerail"],
    ["apps/Web UI/rules", "apps-web-ui-rules"],
    ["2024/rules", "pack-2024-rules"],
    ["_", "pack"],
    ["worktree", "folder-worktree"],
  ])("names a folder of rules without pack.json %s as the pack %s", (path, id) => {
    expect(folderPackId(path)).toBe(id);
  });

  it("reads a folder with pack.json as that pack, else its rules/, else the rule documents directly in it", () => {
    const root = checkout();
    mkdirSync(join(root, "pack", "rules"), { recursive: true });
    writeFileSync(join(root, "pack", "pack.json"), "{}");
    mkdirSync(join(root, "nested", ".rerail", "rules"), { recursive: true });
    mkdirSync(join(root, "loose"));
    expect(repositoryPackLayout(join(root, "pack"))).toEqual({ kind: "pack" });
    expect(repositoryPackLayout(join(root, "nested", ".rerail"))).toEqual({ kind: "rules", rules: join(root, "nested", ".rerail", "rules") });
    expect(repositoryPackLayout(join(root, "loose"))).toEqual({ kind: "rules", rules: join(root, "loose") });
  });

  it("refuses a folder of rule documents one of which is a symbolic link, as a scan at a ref would not read it", context => {
    const root = checkout();
    mkdirSync(join(root, "loose"));
    writeFileSync(join(root, "loose", "own.json"), "{}");
    const outside = checkout();
    writeFileSync(join(outside, "other.json"), "{}");
    symlinkOrSkip(context, join(outside, "other.json"), join(root, "loose", "linked.json"), "file");
    expect(() => repositoryPackDirectory(root, { kind: "repository", path: "loose" }, LISTED_IN)).toThrow("loose, which holds a symbolic link at linked.json");
  });
});
