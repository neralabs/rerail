/**
 * `rerail rules add <rule>.rerail` and `rerail rules show` of a rule written in `.rerail` (docs/writing-rules.md): a rule
 * created by you, stored in the library and written out for the `.rerail` runner beside the database; an edited copy of
 * a pack's `.rerail` rule, which keeps the files the rule includes from beside it; and a worktree's own `.rerail` rule.
 */
import { execFileSync } from "node:child_process";
import { chmodSync, cpSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, realpathSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { runRuleDraftCommand, type RuleDraftReport } from "../../../src/cli/rule-draft.js";
import {
  CheckoutCatalogs,
  createdRulesDirectory,
  defaultRerailDatabasePath,
  getLibraryRule,
  listLibraryRules,
  listRepositoryRules,
  loadRuleCatalog,
  openRerailDatabase,
  readCreatedRerailRule,
  recordCheckout,
  runRerailPolicies,
  storeLibraryRule,
} from "../../../src/engine/index.js";
import { installPackDirectory } from "../../support/installed-packs.js";
import { fixturesPath } from "../../support/oracles.js";
import { NO_POSIX_MODES, POSIX_MODES } from "../../support/platform/file-mode.js";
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

async function run(action: "show" | "add" | "test", args: string[]): Promise<{ exit: number; stdout: string; stderr: string }> {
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
    return catalogs.catalog(repo).snapshot().rerailRules.map(({ id, documents, placement }) => ({ id, path: documents[0]!.path, placement }));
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

/** Seed an existing machine-local `.rerail` rule in `library_rules` so `rules add` can update or attach it. */
function seedRerailLibraryRule(id: string, source: string, files: Record<string, string> = {}): void {
  const database = openRerailDatabase(defaultRerailDatabasePath());
  try {
    const read = readCreatedRerailRule(createdRulesDirectory(database.$client.name), { id, source, files });
    if (!read.ok) throw new Error(read.reason);
    storeLibraryRule(database, loadRuleCatalog(), { kind: "rerail", rule: read.rule });
  } finally {
    database.$client.close();
  }
}

const LEGACY_MOVE_NOTE = "This rule is still kept on this computer. Run `rerail rules move` in a terminal to move it into .rerail/rules/.";

describe("rerail rules add of a .rerail file", { timeout: CHILD_TIMEOUT }, () => {
  it("refuses a brand-new .rerail custom rule and directs the user to .rerail/rules/<slug>.rerail without writing to library_rules", async () => {
    const home = folder("rerail-rr-new-refusal-");
    vi.stubEnv("RERAIL_HOME", home);
    try {
      const repo = repository({ "app/a.py": "print(1)\n" });
      const localFile = join(repo, "no-print.rerail");
      writeFileSync(localFile, printRule("local:no-print"));

      const refused = await run("add", [localFile, "--repo", repo]);
      expect(refused.exit).toBe(1);
      expect(refused.stdout).toBe("");
      expect(refused.stderr).toBe(
        "● The rule was not added: New custom rules live in .rerail/rules/ inside your repository, not on this computer. Save this rule as .rerail/rules/no-print.rerail instead (rerail rules add only updates existing local rules or creates edited copies of By Rerail rules).\n",
      );

      const plainFile = join(repo, "plain-no-print.rerail");
      writeFileSync(plainFile, printRule("local-no-print"));
      const refusedPlain = await run("add", [plainFile, "--repo", repo]);
      expect(refusedPlain.exit).toBe(1);
      expect(refusedPlain.stderr).toContain("Save this rule as .rerail/rules/local-no-print.rerail instead");

      expect(library()).toEqual([]);
    } finally {
      vi.unstubAllEnvs();
    }
  });

  it("updates an existing local rule, runs it as it is set at once, shows its file, and stores an edit of it", async () => {
    const repo = repository({ "app/a.py": "print(1)\n" });
    const file = join(repo, "no-print.rerail");
    writeFileSync(file, printRule("local-no-print"));
    seedRerailLibraryRule("local-no-print", printRule("local-no-print"));

    const added = await run("add", [file, "--repo", repo]);

    expect(added).toMatchObject({ exit: 0, stderr: "" });
    expect(added.stdout).toContain("● Added local-no-print to ");
    expect(added.stdout).toContain(`  ${LEGACY_MOVE_NOTE}\n`);
    expect(added.stdout).not.toContain("Log");
    expect(library()).toContain("local-no-print");
    const database = openRerailDatabase(defaultRerailDatabasePath());
    try {
      const checkout = recordCheckout(database, repo, "person");
      expect(listRepositoryRules(database, loadRuleCatalog(), checkout.repositoryKey).rules.map(rule => ({ id: rule.source.id, kind: rule.source.kind, mode: rule.mode })))
        .toEqual([{ id: "local-no-print", kind: "library_rule", mode: "steer" }]);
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
    const edited = await run("add", [file, "--repo", repo]);
    expect(edited.exit).toBe(0);
    expect(edited.stdout).toContain(`  ${LEGACY_MOVE_NOTE}\n`);
    expect(library().filter(id => id.startsWith("local-no-print"))).toEqual(["local-no-print"]);
    expect((await run("show", ["local-no-print", "--repo", repo])).stdout).toBe(printRule("local-no-print", { description: "Log, never print." }));
  });

  it("is the daemon's once it returns: a daemon has its reading, with no read of its own to wait for", async () => {
    const repo = repository({ "app/a.py": "print(1)\n" });
    setUpTestRepository(repo);
    const file = join(repo, "no-print.rerail");
    writeFileSync(file, printRule("local-no-print"));
    seedRerailLibraryRule("local-no-print", printRule("local-no-print"));
    expect((await run("add", [file, "--repo", repo])).exit).toBe(0);

    // The daemon, as it starts: a process with no reading of its own, which reads rule files off its thread. Its modules
    // are imported afresh (`vi.resetModules`), as that state is theirs.
    vi.resetModules();
    const daemon = await import("../../../src/engine/index.js");
    daemon.readRuleFilesInBackground();
    const catalogs = new daemon.CheckoutCatalogs(defaultRerailDatabasePath());
    try {
      const catalog = catalogs.catalog(repo);
      expect(catalog.snapshot().rerailRules.map(rule => rule.id)).toEqual(["local-no-print"]);
      expect(catalog.quarantined()).toEqual([]);
    } finally {
      catalogs.close();
    }
  });

  it("places it for the .rerail runner as it is set, which runs it from its file", async () => {
    const repo = repository({ "app/a.py": "x = 1\nprint(x)\n" });
    setUpTestRepository(repo);
    const file = join(repo, "no-print.rerail");
    writeFileSync(file, printRule("local-no-print"));
    seedRerailLibraryRule("local-no-print", printRule("local-no-print"));
    expect((await run("add", [file, "--repo", repo])).exit).toBe(0);

    expect(placedRerailRules(repo)).toEqual([{ id: "local-no-print", placement: [{ folder: "", mode: "steer" }] }]);
    expect(await findingsOf(repo, "local-no-print")).toEqual([{ policy: "local-no-print", code: "P1", path: "app/a.py", line: 2 }]);
  });

  it.each([
    ["is on Block", printRule("r", { mode: "block" }), "block mode is not supported yet for a .rerail rule; use steer or log"],
    ["has no .description", printRule("r", { description: null }), "has no .description, and rules add needs one"],
    ["has a .test block that fails", printRule("r", { expectLine: 2 }), "a .test block of "],
    ["does not read", "garbage here (\n", "line 1:"],
  ])("refuses an edit of a local rule that %s, leaving the stored rule unchanged", async (_case, text, reason) => {
    const home = folder("rerail-rr-invalid-edit-");
    vi.stubEnv("RERAIL_HOME", home);
    try {
      const repo = repository();
      const initial = printRule("r", { description: "Initial valid description." });
      seedRerailLibraryRule("r", initial);
      const file = join(repo, "r.rerail");
      writeFileSync(file, text);

      const added = await run("add", [file, "--repo", repo]);

      expect(added.exit).toBe(1);
      expect(added.stderr).toContain("● The rule was not added: ");
      expect(added.stderr).toContain(reason);
      expect((await run("show", ["r", "--repo", repo])).stdout).toBe(initial);
    } finally {
      vi.unstubAllEnvs();
    }
  });

  it("refuses a path that is not there in Rerail's own words, storing nothing", async () => {
    const repo = repository();
    const file = join(repo, "missing.rerail");
    const before = library();

    const added = await run("add", [file, "--repo", repo]);

    expect(added.exit).toBe(1);
    expect(added.stderr).toBe(`● The rule was not added: ${file} does not exist; pass a draft JSON file or a .rerail rule file\n`);
    expect(added.stderr).not.toContain("ENOENT");
    expect(library()).toEqual(before);
  });

  it("runs its tests beside the file, and refuses it, saying why, where its only test reads a fixture file that is not there", async () => {
    const repo = repository();
    const initial = printRule("local-no-print", { description: "Before missing fixture." });
    seedRerailLibraryRule("local-no-print", initial);
    const file = join(repo, "r.rerail");
    writeFileSync(file, printRule("local-no-print", { fixture: "cases/a.py" }));

    const missing = await run("add", [file, "--repo", repo]);
    expect(missing.exit).toBe(1);
    expect(missing.stderr).toContain(`● The rule was not added: none of the .test blocks of ${file} ran, so nothing proves the rule: its .test block (print_is_reported) read fixture files that are not there (cases/a.py). Add a .test whose fixtures are written inline`);
    expect((await run("show", ["local-no-print", "--repo", repo])).stdout).toBe(initial);

    // Beside it, the fixture is read, and a test that fails refuses the edit.
    mkdirSync(join(repo, "cases"));
    writeFileSync(join(repo, "cases", "a.py"), "x = 1\nprint(1)\n");
    const failing = await run("add", [file, "--repo", repo]);
    expect(failing.exit).toBe(1);
    expect(failing.stderr).toContain("a .test block of ");
  });

  it("leaves a fixture file name whose escapes are not JSON's to the engine, never failing on it itself", async () => {
    const repo = repository();
    seedRerailLibraryRule("local-no-print", printRule("local-no-print"));
    const file = join(repo, "r.rerail");
    writeFileSync(file, printRule("local-no-print", { fixture: "b\\q.py" }));

    const added = await run("add", [file, "--repo", repo]);

    expect(added.stderr).not.toContain("SyntaxError");
    expect(added.stderr).not.toContain("JSON");
    expect(`${added.stdout}${added.stderr}`).toContain("b\\q.py");
  });

  it("stores a coding agent's edit of your rule in place, as a person's", async () => {
    const repo = repository();
    const file = join(repo, "no-print.rerail");
    writeFileSync(file, printRule("local-no-print"));
    seedRerailLibraryRule("local-no-print", printRule("local-no-print"));
    expect((await run("add", [file, "--repo", repo])).exit).toBe(0);

    vi.stubEnv("CLAUDECODE", "1");
    // The agent works in the repository it changes the rule of.
    const cwd = vi.spyOn(process, "cwd").mockReturnValue(repo);
    try {
      writeFileSync(file, printRule("local-no-print", { description: "Log, never print." }));
      const added = await run("add", [file, "--repo", repo]);
      expect(added.exit).toBe(0);
      expect(added.stdout).toContain("● Added local-no-print to ");
    } finally {
      vi.unstubAllEnvs();
      cwd.mockRestore();
    }
    expect(library().filter(id => id.startsWith("local-no-print"))).toEqual(["local-no-print"]);
    expect((await run("show", ["local-no-print", "--repo", repo])).stdout).toBe(printRule("local-no-print", { description: "Log, never print." }));
  });

  it("tests a coding agent's edit of your rule without writing beside the database, placing it where rules add would", async () => {
    const repo = repository();
    const file = join(repo, "no-print.rerail");
    writeFileSync(file, printRule("tested-no-print"));
    seedRerailLibraryRule("tested-no-print", printRule("tested-no-print"));
    expect((await run("add", [file, "--repo", repo])).exit).toBe(0);
    const createdRules = join(dirname(defaultRerailDatabasePath()), "created-rules");
    const before = readdirSync(createdRules).sort();

    writeFileSync(file, printRule("tested-no-print", { description: "Log, never print." }));
    vi.stubEnv("CLAUDECODE", "1");
    let tested: Awaited<ReturnType<typeof run>>;
    try {
      tested = await run("test", [file, "--repo", repo, "--json"]);
    } finally {
      vi.unstubAllEnvs();
    }

    const report = JSON.parse(tested.stdout) as RuleDraftReport;
    expect(report).toMatchObject({ ok: true, valid: true, repository: { folders: [""] } });
    expect(report.repository).not.toHaveProperty("notNarrowed");
    expect(readdirSync(createdRules).sort()).toEqual(before);
  });

  it("keeps a Rerail home a person made with mkdir private, as a daemon start keeps it, and writes the rule there 0600 in folders 0700", async ({ skip }) => {
    skip(!POSIX_MODES, NO_POSIX_MODES);
    const repo = repository();
    const file = join(repo, "no-print.rerail");
    writeFileSync(file, printRule("home-no-print", { description: "Updated." }));
    const home = join(folder("rerail-rr-made-home-"), "home");
    mkdirSync(home);
    vi.stubEnv("RERAIL_HOME", home);
    try {
      seedRerailLibraryRule("home-no-print", printRule("home-no-print"));
      chmodSync(home, 0o755);
      expect((await run("add", [file, "--repo", repo])).exit).toBe(0);
    } finally {
      vi.unstubAllEnvs();
    }

    const createdRules = join(home, "created-rules");
    const [ruleFolder] = readdirSync(createdRules).map(name => join(createdRules, name));
    const modeOf = (path: string): number => statSync(path).mode & 0o777;
    expect([home, createdRules, ruleFolder!].map(modeOf)).toEqual([0o700, 0o700, 0o700]);
    expect(modeOf(join(ruleFolder!, "rule.rerail"))).toBe(0o600);
  });
});

describe("an edited copy of a pack's .rerail rule", { timeout: CHILD_TIMEOUT }, () => {
  // A Rerail home for each test, so a copy one test makes is not the copy another edits (`<id>-copy-2` and on).
  beforeEach(() => {
    vi.stubEnv("RERAIL_HOME", folder("rerail-rr-home-"));
  });
  afterEach(() => {
    vi.unstubAllEnvs();
  });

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
      id: "rr-sample-print-call-copy", placement: [{ folder: "", mode: "steer" }],
    });
    // The copy runs from its own files, the pack's lib/ among them, and reports under its own id.
    writeFileSync(join(repo, "main.py"), 'print("starting")\n');
    expect(await findingsOf(repo, "rr-sample-print-call-copy")).toEqual([{ policy: "rr-sample-print-call-copy", code: "P001", path: "main.py", line: 1 }]);
  });

  /** `rr-sample-print-call` as rules show prints it, edited by `edit` and saved where no lib/ is; with its repo set up with the pack. */
  async function savedCopy(edit: (text: string) => string = text => text): Promise<{ repo: string; file: string }> {
    installSample();
    const repo = repository({ "main.py": 'print("starting")\n' });
    setUpTestRepository(repo, { packs: ["rr-sample"] });
    const file = join(folder("rerail-rr-edit-"), "print-call.rerail");
    writeFileSync(file, edit((await run("show", ["rr-sample-print-call", "--repo", repo])).stdout.replace("Use logging instead of print.", "Log it instead.")));
    return { repo, file };
  }

  it("is tested as rules add reads it, with the pack's lib/ though it is saved without it, in its tests and its repo pass", async () => {
    const { repo, file } = await savedCopy();

    const tested = await run("test", [file, "--repo", repo, "--json"]);
    const report = JSON.parse(tested.stdout) as RuleDraftReport;

    expect(tested.exit).toBe(0);
    expect(report).toMatchObject({ ok: true, valid: true, tests: [{ test: "print_is_reported", status: "pass" }] });
    expect(report.repository?.matches).toEqual([{ path: "main.py", line: 1, column: 1, text: 'print("starting")' }]);
  });

  // A test of the pack's own that reads its fixture from cases/, which npm does not publish, beside the rule's inline one.
  const fromCases = '.test from_cases\n    .fixture "app/main.py" from "../cases/shop/test.py"\n    .expect P001 at "app/main.py":1\n.end\n';
  const notRun = "1 of its 2 .test blocks (from_cases) read fixture files that are not there (../cases/shop/test.py)";

  it("skips only the tests whose fixture is not there, in rules test as in rules add: the inline one runs, and the repo is checked", async () => {
    const { repo, file } = await savedCopy(text => `${text}\n${fromCases}`);

    const tested = await run("test", [file, "--repo", repo, "--json"]);
    const text = await run("test", [file, "--repo", repo]);
    const added = await run("add", [file, "--repo", repo]);
    const report = JSON.parse(tested.stdout) as RuleDraftReport;

    expect(tested.exit).toBe(0);
    expect(report).toMatchObject({ ok: true, valid: true, tests: [{ test: "print_is_reported", status: "pass" }], testsNotRun: notRun });
    expect(report.tests).toHaveLength(1);
    expect(report.repository?.matches).toEqual([{ path: "main.py", line: 1, column: 1, text: 'print("starting")' }]);
    expect(text.stdout).toContain(`● Every .test block that ran passed, but not all ran: ${notRun}.`);
    expect(added.exit).toBe(0);
    expect(added.stdout).toContain(`Not run: ${notRun}.`);
  });

  it("reads the fixtures beside the edited file, though it runs from the copy rules add stores, in rules test and in rules add", async () => {
    const { repo, file } = await savedCopy(text => text.replace(/\.fixture "app\/main\.py" ```[\s\S]*?```/u, '.fixture "app/main.py" from "main_fixture.py"'));
    writeFileSync(join(dirname(file), "main_fixture.py"), 'import logging\nprint("starting")\nlogging.info("started")\n');

    const tested = await run("test", [file, "--repo", repo, "--json"]);
    const added = await run("add", [file, "--repo", repo]);
    const report = JSON.parse(tested.stdout) as RuleDraftReport;

    expect(tested.exit).toBe(0);
    expect(report).toMatchObject({ ok: true, valid: true, tests: [{ test: "print_is_reported", status: "pass" }] });
    expect(report.testsNotRun).toBeUndefined();
    expect(added.exit).toBe(0);
    expect(added.stdout).not.toContain("Not run");
  });

  it("fails on the inline test that runs beside one skipped for its fixture, in rules test and in rules add", async () => {
    // The inline test expects the print on a line it is not on.
    const { repo, file } = await savedCopy(text => `${text.replace('.expect P001 at "app/main.py":2', '.expect P001 at "app/main.py":3')}\n${fromCases}`);

    const tested = await run("test", [file, "--repo", repo, "--json"]);
    const text = await run("test", [file, "--repo", repo]);
    const added = await run("add", [file, "--repo", repo]);
    const report = JSON.parse(tested.stdout) as RuleDraftReport;

    expect(tested.exit).toBe(1);
    expect(report).toMatchObject({ ok: false, valid: true, tests: [{ test: "print_is_reported", status: "fail" }], testsNotRun: notRun });
    expect(report.refusal).toContain(`a .test block of ${file} fails: print_is_reported (line `);
    expect(text.stdout).toContain(`● 1 of the 1 .test blocks that ran failed, but not all ran: ${notRun}.`);
    expect(added.exit).toBe(1);
    expect(added.stderr).toContain(`● The rule was not added: a .test block of ${file} fails: print_is_reported (line `);
    expect(library()).toEqual([]);
  });

  it("fails a file none of whose tests ran, as a file with no tests, in rules test, and rules add refuses it, saying which and why", async () => {
    const { repo, file } = await savedCopy(text => text.replace(/\.fixture "app\/main\.py" ```[\s\S]*?```/u, '.fixture "app/main.py" from "../cases/shop/main.py"'));

    const tested = await run("test", [file, "--repo", repo, "--json"]);
    const text = await run("test", [file, "--repo", repo]);
    const added = await run("add", [file, "--repo", repo]);
    const report = JSON.parse(tested.stdout) as RuleDraftReport;

    const why = "its .test block (print_is_reported) read fixture files that are not there (../cases/shop/main.py)";
    expect(tested.exit).toBe(1);
    expect(report).toMatchObject({ ok: false, valid: true, tests: [], testsNotRun: why });
    expect(report.refusal).toContain(`none of the .test blocks of ${file} ran, so nothing proves the rule: ${why}.`);
    expect(text.exit).toBe(1);
    expect(text.stdout).toContain(`● None of its .test blocks ran, so this is no pass: ${why}. rules add refuses it until one runs.`);
    expect(added.exit).toBe(1);
    expect(added.stderr).toContain(`● The rule was not added: none of the .test blocks of ${file} ran, so nothing proves the rule: ${why}.`);
    expect(library()).toEqual([]);
  });

  it("starts from the pack's file, which rules show prints where the pack is added, with what saving an edit of it does", async () => {
    installSample();
    const repo = repository();
    setUpTestRepository(repo, { packs: ["rr-sample"] });

    const shown = await run("show", ["rr-sample-print-call", "--repo", repo]);

    expect(shown.exit).toBe(0);
    expect(shown.stdout).toBe(readFileSync(fixturesPath("packs", "rr-sample", "rules", "rr-sample-print-call.rerail"), "utf8"));
    expect(shown.stderr).toContain("rr-sample-print-call ships with Rerail. rules add stores your edit of it as your copy");
  });

  it("is edited again from a file saved without lib/, which keeps the copy's lib/ and makes no copy of the copy", async () => {
    installSample();
    const repo = repository();
    setUpTestRepository(repo, { packs: ["rr-sample"] });
    const file = join(folder("rerail-rr-edit-"), "print-call.rerail");
    writeFileSync(file, (await run("show", ["rr-sample-print-call", "--repo", repo])).stdout.replace("Use logging instead of print.", "Log it instead."));
    expect((await run("add", [file, "--repo", repo])).exit).toBe(0);

    // The copy as rules show prints it, saved where no lib/ is, and edited again.
    writeFileSync(file, (await run("show", ["rr-sample-print-call-copy", "--repo", repo])).stdout.replace("Log it instead.", "Log it, never print."));
    const again = await run("add", [file, "--repo", repo]);

    expect(again.exit).toBe(0);
    expect(again.stdout).toContain("● Added rr-sample-print-call-copy to ");
    expect(again.stdout).not.toContain("rerail rules move");
    expect(library()).toEqual(["rr-sample-print-call-copy"]);
    const copy = await run("show", ["rr-sample-print-call-copy", "--repo", repo]);
    expect(copy.stdout).toContain("Log it, never print.");
    expect(copy.stderr).toContain("(lib/sample-calls.rerail)");
    writeFileSync(join(repo, "main.py"), 'print("starting")\n');
    expect(await findingsOf(repo, "rr-sample-print-call-copy")).toEqual([{ policy: "rr-sample-print-call-copy", code: "P001", path: "main.py", line: 1 }]);
  });

  it("takes a lib/ file beside the edited file over the pack's", async () => {
    installSample();
    const repo = repository();
    setUpTestRepository(repo, { packs: ["rr-sample"] });
    const edits = folder("rerail-rr-edit-");
    const file = join(edits, "print-call.rerail");
    writeFileSync(file, (await run("show", ["rr-sample-print-call", "--repo", repo])).stdout);
    // The same relation, written otherwise: the rule's .test still passes, and the copy keeps this text, not the pack's.
    const lib = '// mine\n.decl sample_call_named(c: node, name: symbol)\nsample_call_named(c, n) :- kind(c, "call"), field(c, "function", f), text(f, n).\n';
    mkdirSync(join(edits, "lib"));
    writeFileSync(join(edits, "lib", "sample-calls.rerail"), lib);

    const added = await run("add", [file, "--repo", repo]);

    expect(added.exit).toBe(0);
    expect(added.stderr.split("\n")).toEqual([
      `Preparing pack rules for ${repo}…`, expect.stringMatching(/^Pack rule preparation took (?:\d+ min(?: \d+ s)?|\d+ s)\.$/u), "",
    ]);

    const database = openRerailDatabase(defaultRerailDatabasePath());
    try {
      const stored = getLibraryRule(database, "rr-sample-print-call-copy")!.document;
      if (stored.kind !== "rerail") throw new Error(`stored as ${stored.kind}`);
      expect(readFileSync(join(dirname(stored.rule.path), "lib", "sample-calls.rerail"), "utf8")).toBe(lib);
    } finally {
      database.$client.close();
    }
    writeFileSync(join(repo, "main.py"), 'print("starting")\n');
    expect(await findingsOf(repo, "rr-sample-print-call-copy")).toEqual([{ policy: "rr-sample-print-call-copy", code: "P001", path: "main.py", line: 1 }]);
  });

  it("is refused while its only .test reads a fixture file the pack does not publish, and added once an inline one runs", async () => {
    // As a published pack is: its .test reads cases/, which npm does not publish.
    const directory = join(folder("rerail-rr-pack-"), "rr-sample");
    cpSync(fixturesPath("packs", "rr-sample"), directory, { recursive: true });
    const rule = join(directory, "rules", "rr-sample-print-call.rerail");
    writeFileSync(rule, readFileSync(rule, "utf8").replace(/\.fixture "app\/main\.py" ```[\s\S]*?```/u, '.fixture "app/main.py" from "cases/main.py"'));
    installPackDirectory(directory, "rr-sample");
    const repo = repository();
    setUpTestRepository(repo, { packs: ["rr-sample"] });
    const file = join(folder("rerail-rr-edit-"), "print-call.rerail");
    const shown = (await run("show", ["rr-sample-print-call", "--repo", repo])).stdout;
    expect(shown).toContain('.fixture "app/main.py" from "cases/main.py"');
    writeFileSync(file, shown.replace("Use logging instead of print.", "Log it instead."));

    const refused = await run("add", [file, "--repo", repo]);
    expect(refused.exit).toBe(1);
    expect(refused.stderr).toContain("none of the .test blocks of ");
    expect(refused.stderr).toContain("its .test block (print_is_reported) read fixture files that are not there (cases/main.py)");
    expect(library()).toEqual([]);

    // An inline test of its own runs, and the pack's is still not run.
    writeFileSync(file, `${readFileSync(file, "utf8")}\n.test inline\n    .fixture "app/main.py" \`\`\`\n        print(1)\n        \`\`\`\n    .expect P001 at "app/main.py":1\n.end\n`);
    const added = await run("add", [file, "--repo", repo]);
    expect(added.exit).toBe(0);
    expect(added.stdout).toContain("● Saved your copy of rr-sample-print-call as rr-sample-print-call-copy, added to ");
    expect(added.stdout).toContain("Not run: 1 of its 2 .test blocks (print_is_reported) read fixture files that are not there (cases/main.py).");
    expect(library()).toEqual(["rr-sample-print-call-copy"]);
  });
});

describe("rerail rules show of a worktree's own .rerail rule", { timeout: CHILD_TIMEOUT }, () => {
  it("prints its file, and says to edit it there", async () => {
    const repo = repository({ ".rerail/rules/no-print.rerail": printRule("worktree-no-print") });

    const shown = await run("show", ["worktree-no-print", "--repo", repo]);

    expect(shown.exit).toBe(0);
    expect(shown.stdout).toBe(printRule("worktree-no-print"));
    expect(shown.stderr).toContain(`worktree-no-print is this repository's own rule, ${join(repo, ".rerail", "rules", "no-print.rerail")}: edit that file`);
  });
});
