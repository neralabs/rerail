import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
vi.mock("../../../src/engine/catalog/rule-catalog.js", { spy: true });
import { runMigrateCommand } from "../../../src/cli/migration/migrate-cli.js";
import { runningCoreVersion } from "../../../src/engine/index.js";
import type { MigrationDocument } from "../../../src/engine/migration/upgrade-migration.js";
import { pendingMigrationLines } from "../../../src/engine/migration/pending-migrations.js";
import { removeFolderSync } from "../../support/platform/remove-folder.js";

const roots: string[] = [];
afterEach(() => {
  vi.mocked(runningCoreVersion).mockReset();
  for (const root of roots.splice(0)) removeFolderSync(root);
});

function folder(prefix: string): string {
  const root = realpathSync(mkdtempSync(join(tmpdir(), prefix)));
  roots.push(root);
  return root;
}

function git(cwd: string, ...args: string[]): void {
  execFileSync("git", ["-c", "user.email=test@example.com", "-c", "user.name=Test", ...args], { cwd, encoding: "utf8" });
}

const PACKS = [{ id: "complexity", version: "0.1.9", config: { ceiling: 50 } }];
const PACKS_FILE = `${JSON.stringify({ schema: "rerail.packs/1", packs: PACKS }, null, 2)}\n`;

/** A committed repository whose `.rerail/packs.json` lists a published pack, as a 0.2.7 repository does, and an empty Rerail home. */
function upgraded(): { root: string; home: string } {
  vi.mocked(runningCoreVersion).mockReturnValue("0.3.4");
  const root = folder("rerail-migrate-cli-repo-");
  git(root, "init", "--quiet", "--initial-branch=main");
  mkdirSync(join(root, ".rerail"));
  writeFileSync(join(root, ".rerail", "packs.json"), PACKS_FILE);
  writeFileSync(join(root, "a.py"), "a = 1\n");
  git(root, "add", "-A");
  git(root, "commit", "--quiet", "-m", "seed");
  return { root, home: folder("rerail-migrate-cli-home-") };
}

/** `rerail migrate <args>` in `root` with the Rerail home `home`, no terminal to ask at: its exit code and what it printed. */
async function migrate(root: string, home: string, ...args: string[]): Promise<{ status: number; out: string }> {
  const out: string[] = [];
  const status = await runMigrateCommand(args, { cwd: root, out: { write: text => out.push(String(text)) }, env: { RERAIL_HOME: home } });
  return { status, out: out.join("") };
}

/** The files `.rerail/` holds, with their text. */
function rerailFolder(root: string): Record<string, string> {
  const read = (name: string): Record<string, string> => existsSync(join(root, ".rerail", name)) ? { [name]: readFileSync(join(root, ".rerail", name), "utf8") } : {};
  return { ...read("packs.json"), ...read("rerail.json") };
}

describe("rerail migrate", () => {
  it("shows the repository's configuration step with its diff, and leaves the repository as it is", async () => {
    const { root, home } = upgraded();
    for (const args of [[], ["--dry-run"], ["--apply"]]) {
      const { status, out } = await migrate(root, home, ...args);
      expect(status).toBe(0);
      expect(out).toContain("Repository configuration: .rerail/packs.json into .rerail/rerail.json: for the team, later");
      expect(out).toContain("  removes .rerail/packs.json");
      expect(out).toContain('+  "core": ">=0.3.2-0",');
      expect(out).toContain("run rerail migrate --apply --repository-files once every teammate, CI job and scanner of this repository runs Rerail 0.3.4 or later.");
      expect(rerailFolder(root)).toEqual({ "packs.json": PACKS_FILE });
    }
    expect(await migrate(root, home, "--check")).toMatchObject({ status: 0 });
    expect(await migrate(root, home, "--check", "--repository-files")).toMatchObject({ status: 1 });
  });

  it("moves the configuration with --repository-files, and finds nothing to do when run again", async () => {
    const { root, home } = upgraded();
    const { status, out } = await migrate(root, home, "--apply", "--repository-files");
    expect(status).toBe(0);
    expect(out).toContain("Repository configuration: .rerail/packs.json into .rerail/rerail.json: done");
    expect(out).toContain("  move    pack complexity (.rerail/packs.json -> .rerail/rerail.json)");
    expect(out).toContain("Moved 1 pack from .rerail/packs.json into .rerail/rerail.json and removed .rerail/packs.json. Commit both changes.");
    expect(rerailFolder(root)).toEqual({ "rerail.json": `${JSON.stringify({ core: ">=0.3.2-0", packs: PACKS }, null, 2)}\n` });
    const backup = out.match(/^Copied what changed, as it was, into (.+)\.$/mu)![1]!;
    expect(dirname(backup)).toBe(join(home, "backups"));

    const again = await migrate(root, home, "--apply", "--repository-files", "--json");
    const document = JSON.parse(again.out) as MigrationDocument;
    expect(again.status).toBe(0);
    expect(document).toMatchObject({ schema: "rerail.migrate/1", applied: true, backup: null, pending: false, repositoryPending: false, refused: [] });
    expect(await migrate(root, home, "--check", "--repository-files")).toMatchObject({ status: 0 });
  });

  it("says what rerail update and rerail status say: the repository's step, waiting for the team", async () => {
    const { root, home } = upgraded();
    expect(pendingMigrationLines(home, root, "0.3.4")).toEqual([
      "This repository can move to Rerail 0.3.4's formats (.rerail/packs.json can move into .rerail/rerail.json): rerail migrate shows the plan. It runs as it is until then; apply it with --repository-files once everyone who scans it runs Rerail 0.3.4 or later.",
    ]);
    await migrate(root, home, "--apply", "--repository-files");
    expect(pendingMigrationLines(home, root, "0.3.4")).toEqual([]);
  });

  it("refuses --apply with --dry-run, and a step it does not know", async () => {
    const { root, home } = upgraded();
    await expect(migrate(root, home, "--apply", "--dry-run")).rejects.toThrow("--apply and --dry-run cannot be used together.");
    await expect(migrate(root, home, "--only", "packs")).rejects.toThrow("Unknown step packs: the steps are personal-rules, custom-rules, repository-packs, rule-syntax, configuration.");
  });
});
