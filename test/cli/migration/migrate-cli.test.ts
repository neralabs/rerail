import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
vi.mock("../../../src/engine/catalog/rule-catalog.js", { spy: true });
import { runMigrateCommand, type MigratePlace } from "../../../src/cli/migration/migrate-cli.js";
import { pendingMigrationLines, runningCoreVersion, type MigrationDocument } from "../../../src/engine/index.js";
import { restoreMigrationFiles } from "../../support/upgrade/migration-backup.js";
import { removeFolderSync } from "../../support/platform/remove-folder.js";
import { installPackDirectory } from "../../support/installed-packs.js";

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
    expect((await migrate(root, home, "--dry-run")).out).toContain("keep    pack complexity (.rerail/rerail.json)");
    expect(await migrate(root, home, "--check", "--repository-files")).toMatchObject({ status: 0 });
    restoreMigrationFiles(backup);
    expect(rerailFolder(root)).toEqual({ "packs.json": PACKS_FILE });
  });

  it("says what rerail update and rerail status say: the repository's step, waiting for the team", async () => {
    const { root, home } = upgraded();
    expect(pendingMigrationLines(home, root, "0.3.4")).toEqual([
      "This repository can move to Rerail 0.3.4's formats (.rerail/packs.json can move into .rerail/rerail.json): rerail migrate shows the plan. It runs as it is until then; apply it with --repository-files once everyone who scans it runs Rerail 0.3.4 or later.",
    ]);
    await migrate(root, home, "--apply", "--repository-files");
    expect(pendingMigrationLines(home, root, "0.3.4")).toEqual([]);
  });

  it("keeps installed-pack refresh visible in update/status notices until its success receipt exists", async () => {
    const { root, home } = upgraded();
    const source = folder("rerail-migrate-old-pack-");
    writeFileSync(join(source, "pack.json"), JSON.stringify({ id: "node" }));
    writeFileSync(join(source, "package.json"), JSON.stringify({ name: "@neralabs/rerail-pack-node", version: "0.2.7" }));
    installPackDirectory(source, "node", home, "0.2.7");
    const pending = pendingMigrationLines(home, root, "0.3.4");
    expect(pending[0]).toContain("installed rule packs need a refresh for Rerail 0.3.4");
    expect(pending[0]).toContain("run rerail migrate --apply");
    await migrate(root, home, "--apply", "--repository-files");
    expect(pendingMigrationLines(home, root, "0.3.4")).toEqual([pending[0]]);
    mkdirSync(join(home, "pack-refresh"));
    writeFileSync(join(home, "pack-refresh", "0.3.4.json"), JSON.stringify({ coreVersion: "0.3.4" }));
    expect(pendingMigrationLines(home, root, "0.3.4")).toEqual([]);
  });

  it.each(["--apply", "--check"])("fails %s only for applicable refusals and planning errors, while reporting repository problems", async mode => {
    for (const scope of ["machine", "repository"] as const) {
      for (const consent of [false, true]) {
        for (const failure of ["refuse", "plan"] as const) {
          const { root, home } = upgraded();
          const items = [{ kind: "rule" as const, id: "unreadable", outcome: "refuse" as const, reason: "the rule needs a manual port" }];
          const step: NonNullable<MigratePlace["steps"]>[number] = {
            id: scope === "machine" ? "personal-rules" : "rule-syntax", title: "A refused rule", scope,
            async plan() {
              if (failure === "plan") throw new Error("cannot read the rule");
              return { pending: false, lines: [], database: false, files: [], items, questions: [] };
            },
            async apply() { throw new Error("a refused rule must never apply"); },
          };
          const before = rerailFolder(root);
          let output = "";
          const status = await runMigrateCommand([mode, "--json", ...consent ? ["--repository-files"] : []], {
            cwd: root, env: { RERAIL_HOME: home }, steps: [step], out: { write: text => { output += text; } },
          });
          expect(status, `${scope}, ${failure}, repository consent ${consent}`).toBe(failure === "plan" || scope === "machine" || consent ? 1 : 0);
          const report = JSON.parse(output) as MigrationDocument;
          if (failure === "refuse") expect(report.refused).toEqual(items);
          else expect(report.steps[0]!.stopped).toBe("cannot read the rule");
          expect(rerailFolder(root)).toEqual(before);
        }
      }
    }
  });

  it.each([
    { answer: "personal", args: [], writes: true },
    { answer: "", args: [], writes: false },
    { answer: "unknown", args: [], writes: false },
    { answer: "personal", args: ["--dry-run"], writes: false },
    { answer: "personal", args: ["--json"], writes: false },
  ])("asks for a migration choice before confirming writes ($answer, $args)", async ({ answer, args, writes }) => {
    const { root, home } = upgraded();
    const path = join(home, "choice.txt");
    const step: NonNullable<MigratePlace["steps"]>[number] = {
      id: "personal-rules", title: "Personal rules", scope: "machine",
      async plan(context) {
        return {
          pending: !existsSync(path), lines: [], database: false,
          files: context.answers.get("owner") === "personal" && !existsSync(path) ? [{ path, action: "write", diff: "" }] : [],
          items: [{ kind: "rule", id: "kept-rule", outcome: "keep", reason: "stays personal" }],
          questions: context.answers.has("owner") ? [] : [{ id: "owner", prompt: "Keep the rule personal?", choices: ["personal"] }],
        };
      },
      async apply(context) {
        context.writer.write(path, "personal\n");
        return { lines: [], items: [] };
      },
    };
    const prompts: string[] = [];
    const output: string[] = [];
    const status = await runMigrateCommand(args, {
      cwd: root, env: { RERAIL_HOME: home }, steps: [step], out: { write: text => output.push(text) },
      ask: async question => {
        prompts.push(question);
        return question.startsWith("Keep") ? answer : "yes";
      },
    });
    expect(status).toBe(0);
    expect(existsSync(path)).toBe(writes);
    if (writes) expect(readFileSync(path, "utf8")).toBe("personal\n");
    expect(prompts).toEqual(args.length === 0 ? ["Keep the rule personal? (personal; Enter to leave pending) ", "Apply these changes? [y/N] "] : []);
    if (args[0] !== "--json") expect(output.join("")).toContain("keep    rule kept-rule: stays personal");
  });

  it.each([
    { args: ["--dry-run"], confirm: "yes", update: 0, applied: false, pending: true, status: 0 },
    { args: ["--check", "--json"], confirm: "yes", update: 0, applied: false, pending: true, status: 1 },
    { args: [], confirm: "no", update: 0, applied: false, pending: true, status: 0 },
    { args: [], confirm: "yes", update: 0, applied: true, pending: false, status: 0 },
    { args: ["--apply", "--json"], confirm: "yes", update: 0, applied: true, pending: false, status: 0 },
    { args: ["--apply", "--json"], confirm: "yes", update: 1, applied: false, pending: true, status: 1 },
    { args: ["--apply", "--only", "configuration"], confirm: "yes", update: 0, applied: false, pending: false, status: 0 },
  ])("refreshes installed packs only after apply consent ($args, $confirm, updater $update)", async ({ args, confirm, update, applied, pending, status }) => {
    const { root, home } = upgraded();
    const receipt = join(home, "pack-refresh-receipt");
    const output: string[] = [];
    const result = await runMigrateCommand(args, {
      cwd: root, env: { RERAIL_HOME: home }, steps: [], out: { write: text => output.push(text) }, ask: async () => confirm,
      installedPacks: {
        pending: true,
        apply: async () => {
          if (update === 0) writeFileSync(receipt, "refreshed\n");
          return update;
        },
      },
    });
    expect(result).toBe(status);
    expect(existsSync(receipt)).toBe(applied);
    if (args.includes("--json")) {
      expect(JSON.parse(output.join(""))).toMatchObject({ pending, installedPacks: { pending, applied, failed: update !== 0 } });
    } else if (!args.includes("--only")) {
      expect(output.join("")).toContain(applied ? "Installed rule packs: refreshed for this Rerail." : "Installed rule packs: a refresh for this Rerail is pending");
    }
  });

  it("refuses --apply with --dry-run, and a step it does not know", async () => {
    const { root, home } = upgraded();
    await expect(migrate(root, home, "--apply", "--dry-run")).rejects.toThrow("--apply and --dry-run cannot be used together.");
    await expect(migrate(root, home, "--only", "packs")).rejects.toThrow("Unknown step packs: the steps are personal-rules, custom-rules, repository-packs, rule-syntax, configuration.");
  });
});
