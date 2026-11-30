/**
 * `rerail rules add <rule>.rerail` and `rerail rules show` of a rule written in `.rerail` (docs/writing-rules.md): a rule
 * created by you, stored in the library and written out for the `.rerail` runner beside the database; an edited copy of
 * a pack's `.rerail` rule, which keeps the files the rule includes from beside it; and a worktree's own `.rerail` rule.
 */
import { execFileSync } from "node:child_process";
import { cpSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { runRuleApproveCommand } from "../../../src/cli/index.js";
import { runRuleDraftCommand } from "../../../src/cli/rule-draft.js";
import {
  approve,
  CheckoutCatalogs,
  defaultRerailDatabasePath,
  getLibraryRule,
  listLibraryRules,
  listRepositoryRules,
  loadRuleCatalog,
  openRerailDatabase,
  recordCheckout,
  ruleSubject,
  runRerailPolicies,
} from "../../../src/engine/index.js";
import { installPackDirectory } from "../../support/installed-packs.js";
import { fixturesPath } from "../../support/oracles.js";
import { removeFolderSync } from "../../support/platform/remove-folder.js";
import { setUpTestRepository } from "../../support/repository-rules.js";

/** Reading a `.rerail` rule starts the runner's child, which reads core's library; on a loaded machine that takes seconds. */
const CHILD_TIMEOUT = 120_000;

const temporary: string[] = [];
afterEach(() => {
  for (const directory of temporary.splice(0)) removeFolderSync(directory);
});

function folder(prefix: string): string {
  const directory = realpathSync(mkdtempSync(join(tmpdir(), prefix)));
  temporary.push(directory);
  return directory;
}

function repository(files: Record<string, string> = {}): string {
  const root = folder("rerail-rr-add-");
  execFileSync("git", ["init", "-q", "-b", "main"], { cwd: root });
  for (const [path, text] of Object.entries(files)) {
    mkdirSync(dirname(join(root, path)), { recursive: true });
    writeFileSync(join(root, path), text);
  }
  return root;
}

async function run(action: "show" | "add", args: string[]): Promise<{ exit: number; stdout: string; stderr: string }> {
  let stdout = "";
  let stderr = "";
  const exit = await runRuleDraftCommand(action, args, () => "usage", {
    stdout: { write: text => (stdout += text) },
    stderr: { write: text => (stderr += text) },
  });
  return { exit, stdout, stderr };
}

/** A `.rerail` rule that reports each `print(...)` call, with one test, which passes unless `expectLine` moves it. */
function printRule(id: string, options: { description?: string | null; mode?: string; expectLine?: number; fixture?: string } = {}): string {
  const description = options.description === undefined ? "Use logging, not print." : options.description;
  return [
    `.policy "${id}" revision 1`,
    ...description === null ? [] : [`.description "${description}"`],
    ".language python",
    `.mode ${options.mode ?? "steer"}`,
    '.scope include "**/*.py"',
    '.violation P(at: node) code "P1" "no print"',
    'P(c) :- kind(c, "call"), field(c, "function", f), text(f, "print").',
    ".test print_is_reported",
    ...options.fixture === undefined ? ['    .fixture "a.py" ```', "        print(1)", "        ```"] : [`    .fixture "a.py" from "${options.fixture}"`],
    `    .expect P1 at "a.py":${options.expectLine ?? 1}`,
    ".end",
    "",
  ].join("\n");
}

/** The `.rerail` rules the checkout catalog of `repo` places for the runner, by id, with where and in which mode. */
function placedRerailRules(repo: string): Array<{ id: string; placement: unknown }> {
  return placedRerailEntries(repo).map(({ id, placement }) => ({ id, placement }));
}

function placedRerailEntries(repo: string): Array<{ id: string; path: string; placement: unknown }> {
  const catalogs = new CheckoutCatalogs(defaultRerailDatabasePath());
  try {
    return catalogs.catalog(repo).snapshot().rerailRules.map(({ id, path, placement }) => ({ id, path, placement }));
  } finally {
    catalogs.close();
  }
}

/** What the `.rerail` runner finds in `repo` running the placed rule `id` from the file the catalog placed. */
async function findingsOf(repo: string, id: string): Promise<Array<{ policy: string; code: string; path: string; line: number }>> {
  const placed = placedRerailEntries(repo).find(rule => rule.id === id);
  if (placed === undefined) throw new Error(`${id} is not placed in ${repo}`);
  const outcome = await runRerailPolicies({ root: repo, policies: [placed.path] });
  if (outcome.status !== "completed") throw new Error(`the run did not complete: ${JSON.stringify(outcome)}`);
  expect(outcome.failures).toEqual([]);
  return outcome.findings.map(({ policy, code, path, line }) => ({ policy, code, path, line }));
}

function library(): string[] {
  const database = openRerailDatabase(defaultRerailDatabasePath());
  try {
    return listLibraryRules(database).map(rule => rule.document.rule.id);
  } finally {
    database.$client.close();
  }
}

/** Approve library rule `id` as it is now, as a person does. */
function approveRule(id: string): void {
  const database = openRerailDatabase(defaultRerailDatabasePath());
  try {
    approve(database, ruleSubject(id, getLibraryRule(database, id)!.payloadHash));
  } finally {
    database.$client.close();
  }
}

describe("rerail rules add of a .rerail file", { timeout: CHILD_TIMEOUT }, () => {
  it("stores it as your rule, runs it in Log until a person approves it, shows its file, and stores an edit of it", async () => {
    const repo = repository({ "app/a.py": "print(1)\n" });
    const file = join(repo, "no-print.rerail");
    writeFileSync(file, printRule("local-no-print"));

    const added = await run("add", [file, "--repo", repo]);

    expect(added).toMatchObject({ exit: 0, stderr: "" });
    expect(added.stdout).toContain("● Added local-no-print to ");
    expect(added.stdout).toContain("It runs in Log until a person approves it: rerail rules approve local-no-print");
    expect(library()).toContain("local-no-print");
    const database = openRerailDatabase(defaultRerailDatabasePath());
    try {
      const checkout = recordCheckout(database, repo);
      expect(listRepositoryRules(database, loadRuleCatalog(), checkout.repositoryKey).rules.map(rule => ({ id: rule.source.id, kind: rule.source.kind, mode: rule.mode })))
        .toEqual([{ id: "local-no-print", kind: "library_rule", mode: "log" }]);
      // The library keeps the file's text; the runner reads it from its file beside the database.
      const stored = getLibraryRule(database, "local-no-print")!.document;
      expect(stored.kind).toBe("rerail");
      if (stored.kind !== "rerail") return;
      expect(stored.rule.path.startsWith(join(dirname(defaultRerailDatabasePath()), "created-rules"))).toBe(true);
      expect(readFileSync(stored.rule.path, "utf8")).toBe(printRule("local-no-print"));
    } finally {
      database.$client.close();
    }

    const shown = await run("show", ["local-no-print", "--repo", repo]);
    expect(shown.stdout).toBe(printRule("local-no-print"));
    expect(shown.stderr).toContain("local-no-print is written in .rerail: save the text above as a file, edit it, and store it with rerail rules add <file>.rerail.");

    writeFileSync(file, printRule("local-no-print", { description: "Log, never print." }));
    expect((await run("add", [file, "--repo", repo])).exit).toBe(0);
    expect(library().filter(id => id.startsWith("local-no-print"))).toEqual(["local-no-print"]);
    expect((await run("show", ["local-no-print", "--repo", repo])).stdout).toBe(printRule("local-no-print", { description: "Log, never print." }));
  });

  it("places it for the .rerail runner in Log, which runs it from its file, and where it steers once approved", async () => {
    const repo = repository({ "app/a.py": "x = 1\nprint(x)\n" });
    setUpTestRepository(repo);
    const file = join(repo, "no-print.rerail");
    writeFileSync(file, printRule("local-no-print"));
    expect((await run("add", [file, "--repo", repo])).exit).toBe(0);

    expect(placedRerailRules(repo)).toEqual([{ id: "local-no-print", placement: [{ folder: "", mode: "log" }] }]);
    expect(await findingsOf(repo, "local-no-print")).toEqual([{ policy: "local-no-print", code: "P1", path: "app/a.py", line: 2 }]);
    approveRule("local-no-print");
    expect(placedRerailRules(repo)).toEqual([{ id: "local-no-print", placement: [{ folder: "", mode: "steer" }] }]);
  });

  it("is approved as its file's text, which rules approve prints first", async () => {
    const repo = repository();
    const file = join(repo, "no-print.rerail");
    writeFileSync(file, printRule("approved-no-print"));
    expect((await run("add", [file, "--repo", repo])).exit).toBe(0);

    let output = "";
    runRuleApproveCommand(["approved-no-print", "--repo", repo], () => "usage", { stdout: { write: text => (output += text) } }, defaultRerailDatabasePath());

    expect(output).toBe(`● approved-no-print (code rule written in .rerail) has this content:\n${printRule("approved-no-print")}● Approved rule approved-no-print: it runs in the mode it is set to from the next edit.\n`);
  });

  it.each([
    ["is on Block", printRule("r", { mode: "block" }), "block mode is not supported yet for a .rerail rule; use steer or log"],
    ["has no .description", printRule("r", { description: null }), "has no .description, and rules add needs one"],
    ["has a .test block that fails", printRule("r", { expectLine: 2 }), "a .test block of "],
    ["does not read", "garbage here (\n", "line 1:"],
  ])("refuses a rule that %s, storing nothing", async (_case, text, reason) => {
    const repo = repository();
    const file = join(repo, "r.rerail");
    writeFileSync(file, text);

    const added = await run("add", [file, "--repo", repo]);

    expect(added.exit).toBe(1);
    expect(added.stderr).toContain("● The rule was not added: ");
    expect(added.stderr).toContain(reason);
    expect(library()).not.toContain("r");
  });

  it("runs its tests beside the file, and adds it, saying so, where a fixture file they read is not there", async () => {
    const repo = repository();
    const file = join(repo, "r.rerail");
    writeFileSync(file, printRule("local-no-print", { fixture: "cases/a.py" }));

    const missing = await run("add", [file, "--repo", repo]);
    expect(missing.exit).toBe(0);
    expect(missing.stdout).toContain("Its .test blocks were not run: they read fixture files that are not there (cases/a.py)");

    // Beside it, the fixture is read, and a test that fails refuses the edit.
    mkdirSync(join(repo, "cases"));
    writeFileSync(join(repo, "cases", "a.py"), "x = 1\nprint(1)\n");
    const failing = await run("add", [file, "--repo", repo]);
    expect(failing.exit).toBe(1);
    expect(failing.stderr).toContain("a .test block of ");
  });

  it("saves a coding agent's edit of your approved rule as a copy, which waits for a person's approval", async () => {
    const repo = repository();
    const file = join(repo, "no-print.rerail");
    writeFileSync(file, printRule("local-no-print"));
    expect((await run("add", [file, "--repo", repo])).exit).toBe(0);
    approveRule("local-no-print");

    vi.stubEnv("CLAUDECODE", "1");
    try {
      writeFileSync(file, printRule("local-no-print", { description: "Log, never print." }));
      const added = await run("add", [file, "--repo", repo]);
      expect(added.stdout).toContain("● local-no-print is approved, so this edit is saved as local-no-print-copy");
    } finally {
      vi.unstubAllEnvs();
    }
    expect(library()).toContain("local-no-print-copy");
    const copy = await run("show", ["local-no-print-copy", "--repo", repo]);
    expect(copy.stdout).toBe(printRule("local-no-print-copy", { description: "Log, never print." }));
  });
});

describe("an edited copy of a pack's .rerail rule", { timeout: CHILD_TIMEOUT }, () => {
  /** The fixture pack `rr-sample`, installed from a copy of its folder; its rules include `lib/sample-calls.rerail` beside them. */
  function installSample(): void {
    const directory = join(folder("rerail-rr-pack-"), "rr-sample");
    cpSync(fixturesPath("packs", "rr-sample"), directory, { recursive: true });
    installPackDirectory(directory, "rr-sample");
  }

  it("is shown as its file, and added as your copy where the pack is, keeping the files the rule includes", async () => {
    installSample();
    const repo = repository();
    const shown = await run("show", ["rr-sample-print-call", "--repo", repo]);
    expect(shown.exit).toBe(0);
    expect(shown.stdout).toContain('.policy "rr-sample-print-call" revision 1');
    expect(shown.stderr).toContain("The files it includes from beside it (lib/sample-calls.rerail) come with it");

    // Saved elsewhere, without the pack's lib/, and edited.
    const file = join(folder("rerail-rr-edit-"), "print-call.rerail");
    writeFileSync(file, shown.stdout.replace("Use logging instead of print.", "Log it instead."));
    const notAdded = await run("add", [file, "--repo", repo]);
    expect(notAdded.exit).toBe(1);
    expect(notAdded.stderr).toContain("rr-sample-print-call is not added to ");

    setUpTestRepository(repo, { packs: ["rr-sample"] });
    const added = await run("add", [file, "--repo", repo]);
    expect(added.exit).toBe(0);
    expect(added.stdout).toContain("● Saved your copy of rr-sample-print-call as rr-sample-print-call-copy, added to ");

    const copy = await run("show", ["rr-sample-print-call-copy", "--repo", repo]);
    expect(copy.stdout).toContain('.policy "rr-sample-print-call-copy" revision 1');
    expect(copy.stdout).toContain("Log it instead.");
    expect(copy.stderr).toContain("(lib/sample-calls.rerail)");
    expect(placedRerailRules(repo).find(rule => rule.id === "rr-sample-print-call-copy")).toEqual({
      id: "rr-sample-print-call-copy", placement: [{ folder: "", mode: "log" }],
    });
    // The copy runs from its own files, the pack's lib/ among them, and reports under its own id.
    writeFileSync(join(repo, "main.py"), 'print("starting")\n');
    expect(await findingsOf(repo, "rr-sample-print-call-copy")).toEqual([{ policy: "rr-sample-print-call-copy", code: "P001", path: "main.py", line: 1 }]);
  });
});

describe("rerail rules show of a worktree's own .rerail rule", { timeout: CHILD_TIMEOUT }, () => {
  it("prints its file, and says to edit it there", async () => {
    const repo = repository({ ".rerail/rules/no-print.rerail": printRule("worktree-no-print") });

    const shown = await run("show", ["worktree-no-print", "--repo", repo]);

    expect(shown.exit).toBe(0);
    expect(shown.stdout).toBe(printRule("worktree-no-print"));
    expect(shown.stderr).toContain(`worktree-no-print is this worktree's own rule, ${join(repo, ".rerail", "rules", "no-print.rerail")}: edit that file`);
  });
});
