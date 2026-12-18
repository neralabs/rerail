/**
 * `rerail migrate`'s repository-packs step on a repository whose top level lists two packs it keeps in nested folders,
 * each with `pack.json` and a `package.json` naming the Rerail core it needs, as a team on 0.2 writes them.
 */
import { mkdirSync, mkdtempSync, readFileSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { repositoryPacksStep } from "../../../src/cli/migration/steps/repository-packs-step.js";
import { pendingMigrations } from "../../../src/engine/migration/pending-migrations.js";
import { applyMigration, planMigration } from "../../../src/engine/migration/upgrade-migration.js";
import { removeFolderSync } from "../../support/platform/remove-folder.js";

const roots: string[] = [];
afterEach(() => {
  for (const root of roots.splice(0)) removeFolderSync(root);
});

function folder(): string {
  const root = realpathSync(mkdtempSync(join(tmpdir(), "rerail-repository-packs-step-")));
  roots.push(root);
  return root;
}

/** The pack folder `path` in `root`, its `package.json` naming core `range` and written as `indent` indents it. */
function pack(root: string, path: string, range: string, indent: string | number = 2): void {
  const directory = join(root, ...path.split("/"));
  mkdirSync(join(directory, "rules"), { recursive: true });
  const id = path.split("/")[0]!;
  writeFileSync(join(directory, "pack.json"), `${JSON.stringify({ format: "rerail.rule-pack/v1", id, name: id, category: "repository", covers: "Its rules.", reason: "kept here", match: { any: [{ files: ["**/*"], label: "every file" }] }, rules: [] }, null, 2)}\n`);
  writeFileSync(join(directory, "package.json"), `${JSON.stringify({ name: `@acme/rerail-pack-${id}`, version: "1.0.0", private: true, files: ["pack.json", "rules"], peerDependencies: { "@neralabs/rerail": range, react: "^18.0.0" }, scripts: { test: "rerail rules test" } }, null, indent)}\n`);
}

/** A repository whose `.rerail/packs.json` lists `app/.rerail` (`>=0.2.1`), `design/.rerail` (`^0.2.1`) and `next/.rerail` (`>=9.0.0`). */
function repository(): string {
  const root = folder();
  pack(root, "app/.rerail", ">=0.2.1");
  pack(root, "design/.rerail", "^0.2.1", "\t");
  pack(root, "next/.rerail", ">=9.0.0");
  mkdirSync(join(root, ".rerail"));
  writeFileSync(join(root, ".rerail", "packs.json"), JSON.stringify({ schema: "rerail.packs/1", packs: [{ path: "app/.rerail" }, { path: "design/.rerail", folders: ["design"] }, { path: "next/.rerail" }] }));
  return root;
}

const read = (root: string, path: string): string => readFileSync(join(root, ...path.split("/")), "utf8");

/** What `rerail update` and `rerail status` say of this step for the repository at `repository`. */
const packsPending = (place: { home: string; repository: string; coreVersion: string }): string[] =>
  pendingMigrations(place).filter(pending => pending.step === "repository-packs").map(pending => pending.summary);

describe("rerail migrate's repository-packs step", () => {
  it("keeps a >=0.2.1 range, widens a range that leaves the release out from above, and reports one that needs a newer Rerail", async () => {
    const root = repository();
    const home = folder();
    const before = Object.fromEntries(["app/.rerail/package.json", "app/.rerail/pack.json", "design/.rerail/package.json", "design/.rerail/pack.json", "next/.rerail/package.json"].map(path => [path, read(root, path)]));
    const options = { home, repository: root, coreVersion: "0.3.4", steps: [repositoryPacksStep], repositoryFiles: true };

    const plan = await planMigration(options);
    expect(plan.steps[0]!.items.map(item => ({ id: item.id, outcome: item.outcome, to: item.to }))).toEqual([
      { id: "app/.rerail", outcome: "keep", to: undefined },
      { id: "design/.rerail", outcome: "rewrite", to: ">=0.2.1" },
      { id: "next/.rerail", outcome: "refuse", to: undefined },
    ]);
    expect(plan.steps[0]!.files.map(file => file.path)).toEqual([join(root, "design", ".rerail", "package.json")]);
    expect(plan.refused.map(item => item.fix)).toEqual(["Run `rerail update`: this Rerail is older than the pack needs."]);
    expect(packsPending(options)).toEqual(["1 pack in the repository names a core range that leaves this Rerail out; 1 pack in the repository needs a fix by hand or a newer Rerail"]);

    const applied = await applyMigration(options, { backup: false });
    expect(applied.steps[0]).toMatchObject({ applied: true, converged: true });
    // Only the range changed, in the file's own indentation: every other file is as it was.
    expect(read(root, "design/.rerail/package.json")).toBe(before["design/.rerail/package.json"]!.replace("\"^0.2.1\"", "\">=0.2.1\""));
    for (const path of ["app/.rerail/package.json", "app/.rerail/pack.json", "design/.rerail/pack.json", "next/.rerail/package.json"]) expect(read(root, path)).toBe(before[path]);
    expect((await planMigration(options)).steps[0]!.pending).toBe(false);
  });

  it("has nothing to do for packs whose ranges admit the running Rerail, the 0.2 releases they admitted staying admitted", async () => {
    const root = folder();
    pack(root, "app/.rerail", ">=0.2.1");
    pack(root, "design/.rerail", ">=0.2.1");
    mkdirSync(join(root, ".rerail"));
    writeFileSync(join(root, ".rerail", "packs.json"), JSON.stringify({ schema: "rerail.packs/1", packs: [{ path: "app/.rerail" }, { path: "design/.rerail" }] }));
    for (const coreVersion of ["0.2.7", "0.3.4-canary.2", "0.3.4"]) {
      const options = { home: folder(), repository: root, coreVersion, steps: [repositoryPacksStep] };
      const plan = await planMigration(options);
      expect({ coreVersion, pending: plan.pending, outcomes: plan.steps[0]!.items.map(item => item.outcome) }).toEqual({ coreVersion, pending: false, outcomes: ["keep", "keep"] });
      expect(packsPending(options)).toEqual([]);
    }
  });
});
