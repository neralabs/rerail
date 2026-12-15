import { execFileSync } from "node:child_process";
import { eq } from "drizzle-orm";
import { chmodSync, existsSync, mkdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { mkdtemp } from "node:fs/promises";
import { tmpdir } from "node:os";
import { basename, dirname, join } from "node:path";
import { afterEach, beforeAll, describe, expect, it, vi } from "vitest";
import {
  defaultRerailHome,
  getLibraryRule,
  loadPersonalCatalog,
  loadRuleCatalog,
  personalRulesDirectory,
  updatePersonalConfig,
  WORKTREE_RULES_FOLDER,
  defaultRerailDatabasePath,
  openRerailDatabase,
  addAttachment,
  lookupCheckout,
  recordCheckout,
  removeAttachment,
  listRepositoryRules,
  setRuleSetting,
  setUpRepository,
  listLibraryRules,
  stableJsonText,
  checkoutStatus,
  repositories,
  installedPacksPrefix,
  createdRulesDirectory,
  readCreatedRerailRule,
  storeLibraryRule,
  upsertLibraryRule,
  LANGUAGE_REGISTRY,
} from "../../src/engine/index.js";
import { runRuleDraftCommand, type RuleDraftReport } from "../../src/cli/rule-draft.js";
import { BLOCK_STEERS_NOTE } from "../../src/engine/index.js";
import { installJsonPack, installPackDirectory, withJsonRules, withOlderTokenRule } from "../support/installed-packs.js";
import { unsupportedCompilerReason } from "../support/rule-configuration-builders.js";
import { repositoryPath } from "../support/oracles.js";
import { NO_POSIX_MODES, POSIX_MODES } from "../support/platform/file-mode.js";
import { linkFolder, symlinkOrSkip } from "../support/platform/links.js";
import { removeFolder } from "../support/platform/remove-folder.js";
import { withExperiments } from "../support/environment/experiments.js";

withExperiments("CONVERSATION_RULES", "BLOCK_MODE");

// Core ships no packs; these tests add, configure and copy the complexity pack's rules, and show the typescript pack's
// with option values set. A rule created by you cannot be a copy of a `.rerail` rule, so the rules they copy are the
// JSON rules their packs shipped before they were written in `.rerail`.
installJsonPack("complexity");
installJsonPack("typescript", ["typescript-eslint-consistent-type-definitions"]);

// rules add compiles every installed pack's rules, once in a process while the installed packs stay the same: done
// here, that one compile is no single case's work, and does not count against that case's time limit.
beforeAll(() => { loadRuleCatalog(); });

const directories: string[] = [];

afterEach(async () => {
  await Promise.all(directories.splice(0).map(directory => removeFolder(directory)));
});

async function repository(files: Record<string, string> = {}): Promise<string> {
  const root = await mkdtemp(join(tmpdir(), "rerail-rule-draft-"));
  directories.push(root);
  execFileSync("git", ["init", "-q", "-b", "main"], { cwd: root });
  for (const [path, content] of Object.entries(files)) {
    mkdirSync(dirname(join(root, path)), { recursive: true });
    writeFileSync(join(root, path), content);
  }
  return root;
}

function noConsolePolicy(pattern = String.raw`console\.log`) {
  return {
    format: "rerail.policy/v1",
    id: "acme:no-console-log",
    revision: 1,
    mode: "steer",
    title: "No console.log in src",
    description: "Use the logger, not console.log.",
    scope: { include: ["src/**/*.ts"], exclude: [] },
    clauses: [{
      id: "no-console-log",
      forbid: { regex: { pattern, source: "file.content" } },
      violation: { anchor: "witness.span", code: "NO_CONSOLE_LOG", message: "Use the logger." },
    }],
  };
}

type LanguageEntry = (typeof LANGUAGE_REGISTRY)[number];

function lacksCapability(language: LanguageEntry, capability: "scope" | "calls"): boolean {
  return language.status === "supported" && language.capabilities[capability] === "not-supported-yet";
}

const languageWithoutScope = LANGUAGE_REGISTRY.find(entry => lacksCapability(entry, "scope"))?.id;
const javaWithoutCalls = LANGUAGE_REGISTRY.find(entry => entry.id === "java" && lacksCapability(entry, "calls"))?.id;
const NO_LANGUAGE_WITHOUT_SCOPE = "No supported language lacks scope";

function unsupportedDraft(id: string, capability: "scope" | "calls" = "scope") {
  const language = capability === "scope" ? languageWithoutScope : javaWithoutCalls;
  if (language === undefined) throw new Error(`No fixture language lacks ${capability}`);
  const rule = capability === "scope"
    ? { kind: "identifier", resolves: { unresolved: true } }
    : { kind: "method_invocation", calls: { kind: "method_invocation" } };
  return {
    kind: "code",
    rule: {
      format: "rerail.policy/v1", id, title: "Rule with an unsupported capability", revision: 1, mode: "steer",
      scope: { include: ["**/*"], exclude: [] },
      clauses: [{
        id: "sem", forbid: { ast: { language, rule } },
        violation: { anchor: "witness.span", code: "SEM", message: "Review this match." },
      }],
    },
  };
}

function writeDraft(root: string, draft: unknown): string {
  const file = join(root, "draft.json");
  writeFileSync(file, JSON.stringify(draft));
  return file;
}

async function run(action: "show" | "test" | "add", args: string[]): Promise<{ exit: number; stdout: string; stderr: string }> {
  let stdout = "";
  let stderr = "";
  const exit = await runRuleDraftCommand(action, args, () => "usage", {
    stdout: { write: text => (stdout += text) },
    stderr: { write: text => (stderr += text) },
  });
  return { exit, stdout, stderr };
}

async function testReport(file: string, repo: string): Promise<{ exit: number; report: RuleDraftReport }> {
  const { exit, stdout } = await run("test", [file, "--repo", repo, "--json"]);
  return { exit, report: JSON.parse(stdout) as RuleDraftReport };
}

/** The JSON report and the text one `rerail rules test` prints for the same draft. */
async function testReportText(file: string, repo: string): Promise<{ exit: number; report: RuleDraftReport; stdout: string }> {
  const { exit, report } = await testReport(file, repo);
  const { stdout } = await run("test", [file, "--repo", repo]);
  return { exit, report, stdout };
}

/** Your library, and `repo`'s repository: whether it is set up and the rules added to it, by id and folder. */
function rulesOf(repo: string) {
  const database = openRerailDatabase(defaultRerailDatabasePath());
  try {
    const checkout = recordCheckout(database, repo, "person");
    return {
      library: listLibraryRules(database).map(rule => rule.document.rule.id),
      setUp: checkoutStatus(database, checkout).setUp,
      repository: listRepositoryRules(database, loadRuleCatalog(), checkout.repositoryKey).rules
        .map(rule => ({ id: rule.source.id, kind: rule.source.kind, folder: rule.attachmentFolder, on: rule.on })),
    };
  } finally {
    database.$client.close();
  }
}

/** Library rule `id`'s stored rule document. */
function getLibraryRuleDocument(id: string) {
  const database = openRerailDatabase(defaultRerailDatabasePath());
  try {
    return getLibraryRule(database, id)?.document.rule;
  } finally {
    database.$client.close();
  }
}

/** The mode library rule `id`'s stored content sets. */
function getLibraryRuleMode(id: string): string | undefined {
  const database = openRerailDatabase(defaultRerailDatabasePath());
  try {
    return getLibraryRule(database, id)?.document.rule.mode;
  } finally {
    database.$client.close();
  }
}
/** Moves library rule `id`, added to the whole of `repo`'s repository, to `folder`. */
function setRuleFolder(repo: string, id: string, folder: string): void {
  const database = openRerailDatabase(defaultRerailDatabasePath());
  try {
    const { repositoryKey } = recordCheckout(database, repo, "person");
    removeAttachment(database, { repositoryKey, folder: "", sourceKind: "library_rule", sourceId: id });
    addAttachment(database, { repositoryKey, folder, sourceKind: "library_rule", sourceId: id });
  } finally {
    database.$client.close();
  }
}

/** Set `repo`'s repository up with nothing in it. */
function setUpEmpty(repo: string): void {
  const database = openRerailDatabase(defaultRerailDatabasePath());
  try {
    setUpRepository(database, recordCheckout(database, repo, "person").repositoryKey, { packs: [] });
  } finally {
    database.$client.close();
  }
}

/** Seed an existing machine-local JSON code rule in `library_rules` so `rules add` can update or attach it. */
function seedCodeLibraryRule(rule: object): void {
  const database = openRerailDatabase(defaultRerailDatabasePath());
  try {
    upsertLibraryRule(database, loadRuleCatalog(), rule, "code");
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

describe("rerail rules test", () => {
  it("passes when the rule catches its caught cases and passes its passed cases", async () => {
    const repo = await repository();
    const file = writeDraft(repo, {
      kind: "code",
      rule: noConsolePolicy(),
      cases: {
        caught: [{ path: "src/a.ts", content: "console.log(1);\n" }],
        passed: [{ path: "src/b.ts", content: "logger.info(1);\n" }, { path: "lib/c.ts", content: "console.log(1);\n" }],
      },
    });

    const { exit, report } = await testReport(file, repo);

    expect(exit).toBe(0);
    expect(report).toMatchObject({ ok: true, valid: true });
    expect(report.cases.map(({ expected, caught, ok }) => ({ expected, caught, ok }))).toEqual([
      { expected: "caught", caught: true, ok: true },
      { expected: "passed", caught: false, ok: true },
      { expected: "passed", caught: false, ok: true },
    ]);
  });

  it("fails when a case does not match its expectation", async () => {
    const repo = await repository();
    const file = writeDraft(repo, {
      kind: "code",
      rule: noConsolePolicy(),
      cases: { caught: [{ path: "src/a.ts", content: "logger.info(1);\n" }], passed: [] },
    });

    const { exit, report } = await testReport(file, repo);

    expect(exit).toBe(1);
    expect(report).toMatchObject({ ok: false, valid: true });
    expect(report.cases[0]).toMatchObject({ expected: "caught", caught: false, ok: false, label: "src/a.ts" });
  });

  it("reads a case's own text into a Next app's server graph, not the repository's file at its path", async () => {
    // The repository holds a client page; the caught case is a server page at the same path, the passed one a new
    // client page.
    const repo = await repository({
      "package.json": '{ "dependencies": { "next": "16.0.0" } }\n',
      "app/page.tsx": "'use client';\nexport default function Page() {}\n",
    });
    const file = writeDraft(repo, {
      kind: "code",
      rule: {
        format: "rerail.policy/v1", id: "acme:server-graph", revision: 1, mode: "steer",
        scope: { include: ["**/*.tsx"], exclude: [] },
        clauses: [{
          id: "server",
          forbid: { ast: { language: "typescript", file: { package: { serverGraph: true } }, rule: { kind: "program" } } },
          violation: { anchor: "witness.span", code: "SERVER", message: "A server module." },
        }],
      },
      cases: {
        caught: [{ path: "app/page.tsx", content: "export default function Page() {}\n" }],
        passed: [{ path: "app/new/page.tsx", content: "'use client';\nexport default function Page() {}\n" }],
      },
    });

    const { report } = await testReport(file, repo);

    expect(report.cases.map(({ expected, caught, ok }) => ({ expected, caught, ok }))).toEqual([
      { expected: "caught", caught: true, ok: true },
      { expected: "passed", caught: false, ok: true },
    ]);
  });

  it("leaves a draft unchecked when name resolution stops validation", async ({ skip }) => {
    skip(languageWithoutScope === undefined, NO_LANGUAGE_WITHOUT_SCOPE);
    const repo = await repository();
    const draft = unsupportedDraft("local:sem");
    const file = writeDraft(repo, { ...draft, cases: {
      caught: [{ path: "Main.java", content: "class Main { void run() { System.exit(0); } }" }],
      passed: [{ path: "Main.java", content: "class Main { void run() {} }" }],
    } });
    const reason = unsupportedCompilerReason(draft.rule);
    const text = await run("test", [file, "--repo", repo]);
    const json = await run("test", [file, "--repo", repo, "--json"]);

    expect.soft(text.exit).toBe(1);
    expect.soft(text.stderr).toBe("");
    expect.soft(text.stdout.endsWith(`${reason}\n`)).toBe(true);
    expect.soft(text.stdout).not.toMatch(/^● The rule is (?:not valid:|valid\.)/);
    expect(json.exit).toBe(1);
    expect(json.stderr).toBe("");
    expect(JSON.parse(json.stdout)).toEqual({
      ok: false, valid: null, inactive: { code: "language-not-supported", reason }, cases: [], repository: null,
    });
  });

  it("reports a policy the Engine cannot compile as not valid", async () => {
    const repo = await repository();
    const file = writeDraft(repo, { kind: "code", rule: noConsolePolicy("(unclosed") });

    const { exit, report } = await testReport(file, repo);

    expect(exit).toBe(1);
    expect(report).toMatchObject({ ok: false, valid: false, cases: [], repository: null });
    expect(report.error).toContain("acme:no-console-log does not compile");
  });

  it.each([
    {
      label: "engine unavailable for a JSON code draft",
      kind: "code" as const,
      env: (repo: string) => ({ RERAIL_ENGINE_PATH: join(repo, "missing.node") }),
      expectedError: "RERAIL_ENGINE_PATH does not exist",
    },
    {
      label: "engine unavailable for a JSON conversation draft",
      kind: "conversation" as const,
      env: (repo: string) => ({ RERAIL_ENGINE_PATH: join(repo, "missing.node") }),
      expectedError: "RERAIL_ENGINE_PATH does not exist",
    },
    {
      label: "engine unavailable for a .rerail rule file",
      kind: "rerail" as const,
      env: (repo: string) => ({ RERAIL_ENGINE_PATH: join(repo, "missing.node") }),
      expectedError: "RERAIL_ENGINE_PATH does not exist",
    },
    {
      label: "conversation rules experiment off",
      kind: "conversation" as const,
      env: () => ({ RERAIL_EXPERIMENTAL_CONVERSATION_RULES: "0" }),
      expectedError: "RERAIL_EXPERIMENTAL_CONVERSATION_RULES=1",
    },
    {
      label: "block mode experiment off",
      kind: "block" as const,
      env: () => ({ RERAIL_EXPERIMENTAL_BLOCK_MODE: "0" }),
      expectedError: "RERAIL_EXPERIMENTAL_BLOCK_MODE=1",
    },
  ])("reports valid: null (not invalid) when validation cannot run: $label", async ({ kind, env, expectedError }) => {
    const repo = await repository();
    const file = kind === "rerail"
      ? (() => {
        const path = join(repo, "ordinary.rerail");
        writeFileSync(path, RR_PASSING);
        return path;
      })()
      : writeDraft(repo, kind === "conversation"
        ? {
          kind: "conversation",
          rule: {
            id: "local:print-reminder",
            title: "Print reminder",
            mode: "steer",
            match: { field: "input.command", regex: "^printf " },
            sample: { source: "tool:Bash", boundary: "tool-call" },
            action: { content: "Review the printed message." },
            repeat: { mode: "always" },
          },
        }
        : { kind: "code", rule: { ...noConsolePolicy(), mode: kind === "block" ? "block" : "steer" } });

    for (const [key, value] of Object.entries(env(repo))) vi.stubEnv(key, value);
    try {
      const { exit, report } = await testReport(file, repo);
      const text = await run("test", [file, "--repo", repo]);

      expect(exit).toBe(1);
      expect(report).toMatchObject({ ok: false, valid: null, cases: [], repository: null });
      expect(report.error).toContain(expectedError);
      expect(text.exit).toBe(1);
      expect(text.stderr).toBe("");
      expect(text.stdout).toContain(expectedError);
      const prefix = text.stdout.replace(report.error ?? "", "");
      expect(prefix).not.toMatch(/\b(?:in)?valid\b/i);
      expect(prefix).toContain("no tests ran");
    } finally {
      vi.unstubAllEnvs();
    }
  });

  it("reports a rule body that does not match its kind as not valid", async () => {
    const repo = await repository();
    const file = writeDraft(repo, { kind: "conversation", rule: noConsolePolicy() });

    const { exit, report } = await testReport(file, repo);

    expect(exit).toBe(1);
    expect(report).toMatchObject({ valid: false, error: expect.stringContaining("does not match kind conversation") });
  });

  it("names the field a code rule lacks, rather than the union of rule kinds failing", async () => {
    const repo = await repository();
    const { exclude: _exclude, ...scope } = noConsolePolicy().scope;
    const file = writeDraft(repo, { kind: "code", rule: { ...noConsolePolicy(), scope } });

    const { exit, report } = await testReport(file, repo);

    expect(exit).toBe(1);
    expect(report).toMatchObject({ valid: false, error: expect.stringContaining("rule.scope.exclude:") });
  });

  it("counts the rule's matches across the repo's files it covers, ignored directories excluded", async () => {
    const repo = await repository({
      "src/a.ts": "const a = 1;\n  console.log(a);\nconsole.log(a);\n",
      "src/nested/b.ts": "console.log('b');\n",
      "src/clean.ts": "logger.info(1);\n",
      "lib/outside.ts": "console.log('outside scope');\n",
      "src/node_modules/dep.ts": "console.log('ignored');\n",
    });
    const file = writeDraft(repo, { kind: "code", rule: noConsolePolicy() });

    const { exit, report } = await testReport(file, repo);

    expect(exit).toBe(0);
    expect(report.repository).toEqual({
      folders: [""],
      matches: [
        { path: "src/a.ts", line: 2, column: 3, text: "console.log(a);" },
        { path: "src/a.ts", line: 3, column: 1, text: "console.log(a);" },
        { path: "src/nested/b.ts", line: 1, column: 1, text: "console.log('b');" },
      ],
      unchecked: { files: [], unattributed: [] },
      binary: 0,
      leftOut: 0,
    });
  });

  /** A repository set up with nothing added, a match in each of four places, and a rule that would catch all four. */
  async function folderedRepository() {
    const repo = await repository({
      "web/src/a.ts": "console.log('web');\n",
      "web2/src/b.ts": "console.log('web2');\n",
      "lib/c.ts": "console.log('lib');\n",
      "d.ts": "console.log('root');\n",
    });
    setUpEmpty(repo);
    const rule = { ...noConsolePolicy(), id: "no-console-in-folders", scope: { include: ["**/*.ts"], exclude: [] } };
    const file = (draft: object): string => writeDraft(repo, { kind: "code", rule, ...draft });
    // The JSON report; the text one only where a test reads it, each a whole `rerail rules test` pass of its own.
    const tested = async (draft: object) => {
      const { report } = await testReport(file(draft), repo);
      return { report, folders: report.repository?.folders, paths: report.repository?.matches.map(match => match.path) };
    };
    const text = async (draft: object): Promise<string> => (await run("test", [file(draft), "--repo", repo])).stdout;
    return { repo, file, tested, text };
  }

  // Each `rerail rules test` pass compiles and scans the repository; these make three and five, which a full suite run
  // can slow past the default 5 s.
  it("counts the whole repository, or the draft's folder, where the rule is not added yet", { timeout: 15_000 }, async () => {
    const { tested, text } = await folderedRepository();
    expect(await tested({})).toMatchObject({ folders: [""], paths: ["d.ts", "lib/c.ts", "web/src/a.ts", "web2/src/b.ts"] });
    const nested = await tested({ folder: "web/src" });
    expect(nested).toMatchObject({ folders: ["web/src"], paths: ["web/src/a.ts"] });
    expect(nested.report).not.toHaveProperty("refusal");
    expect(nested.report.repository).not.toHaveProperty("notNarrowed");
    expect(await text({ folder: "web/src" })).toContain("  Repo: 1 place matches under web/src/, where the rule runs.\n    web/src/a.ts:1:1  console.log('web');");
  });

  it("counts where rules add would have the rule run once it is added: the folders it is added at, and the draft's", { timeout: 15_000 }, async () => {
    const { repo, file, tested, text } = await folderedRepository();
    seedCodeLibraryRule({ ...noConsolePolicy(), id: "no-console-in-folders", scope: { include: ["**/*.ts"], exclude: [] } });
    expect((await run("add", [file({ folder: "web" }), "--repo", repo])).exit).toBe(0);
    expect(await tested({})).toMatchObject({ folders: ["web"], paths: ["web/src/a.ts"] });
    expect(await tested({ folder: "lib" })).toMatchObject({ folders: ["lib", "web"], paths: ["lib/c.ts", "web/src/a.ts"] });
    expect(await text({ folder: "lib" })).toContain("  Repo: 2 places match under lib/, web/, where the rule runs.\n");
    expect(await tested({ folder: "" })).toMatchObject({ folders: [""], paths: ["d.ts", "lib/c.ts", "web/src/a.ts", "web2/src/b.ts"] });
    expect(await text({ folder: "" })).toContain("  Repo: 4 places match.\n");
  });

  it("says so where it cannot read where the rule is added, and still counts the repository", async () => {
    // A home of its own: the installed packs cannot be listed there, since their node_modules is a file.
    const home = await mkdtemp(join(tmpdir(), "rerail-rule-draft-home-"));
    directories.push(home);
    const prior = process.env.RERAIL_HOME;
    process.env.RERAIL_HOME = home;
    try {
      const repo = await repository({ "src/a.ts": "console.log(1);\n" });
      setUpEmpty(repo);
      mkdirSync(installedPacksPrefix(home), { recursive: true });
      writeFileSync(join(installedPacksPrefix(home), "node_modules"), "");
      const file = writeDraft(repo, { kind: "code", rule: { ...noConsolePolicy(), id: "no-console-unread" } });

      const { exit, report, stdout } = await testReportText(file, repo);

      expect(exit).toBe(0);
      expect(report.repository).toMatchObject({ folders: [""], matches: [{ path: "src/a.ts" }] });
      expect(report.repository?.notNarrowed).toContain(join(installedPacksPrefix(home), "node_modules"));
      expect(stdout).toContain(`  Rerail could not read where the rule is added (${report.repository?.notNarrowed}), so the count may not be what the added rule would catch.\n`);
    } finally {
      if (prior === undefined) delete process.env.RERAIL_HOME;
      else process.env.RERAIL_HOME = prior;
    }
  });

  it("lists every match in the JSON report, and the first five in the text one", async () => {
    const repo = await repository({ "src/a.ts": "console.log(1);\n".repeat(7) });
    const file = writeDraft(repo, { kind: "code", rule: noConsolePolicy() });

    const { report, stdout } = await testReportText(file, repo);

    expect(report.repository?.matches.map(match => match.line)).toEqual([1, 2, 3, 4, 5, 6, 7]);
    expect(stdout).toContain("  Repo: 7 places match.\n    src/a.ts:1:1  console.log(1);");
    expect(stdout).toContain("    src/a.ts:5:1  console.log(1);\n    … and 2 more.");
  });

  it("reports every match once across a repo too large for one request, cross-file clauses included", async () => {
    // 70 files of 600 KiB: more than the 40 MiB one request to the Engine may carry. The `select_when` holds where its
    // `exists` witness is the last file, sent long after the first, which it selects.
    const padding = `// ${"x".repeat(1021)}\n`.repeat(600);
    const files: Record<string, string> = {};
    for (let index = 0; index < 70; index += 1) {
      const name = `src/f${String(index).padStart(2, "0")}.ts`;
      files[name] = `${padding}console.log(${index});\n${index === 0 ? "debugger;\n" : ""}${index === 69 ? "// DEBUG_BUILD\n" : ""}`;
    }
    const repo = await repository(files);
    const policy = noConsolePolicy();
    const file = writeDraft(repo, {
      kind: "code",
      rule: {
        ...policy,
        clauses: [...policy.clauses, {
          id: "debugger-in-debug-build",
          forbid: {
            select_when: {
              exists: { regex: { pattern: "DEBUG_BUILD", source: "file.content" } },
              select: { ast: { language: "typescript", rule: { kind: "debugger_statement" } } },
            },
          },
          violation: { anchor: "witness.span", code: "DEBUGGER", message: "No debugger." },
        }],
      },
    });

    const { exit, report } = await testReport(file, repo);

    expect(exit).toBe(0);
    expect(report.repository).toMatchObject({ unchecked: { files: [], unattributed: [] }, binary: 0, leftOut: 0 });
    expect(report.repository?.matches).toEqual([
      ...Object.keys(files).flatMap((path, index) => [
        { path, line: 601, column: 1, text: `console.log(${index});` },
        ...(index === 0 ? [{ path, line: 602, column: 1, text: "debugger;" }] : []),
      ]),
    ]);
  });

  it("reads files no language lists as text for a regex rule, skipping binary ones", async () => {
    const repo = await repository({
      Justfile: "release:\n\techo TODO\n",
      "Cargo.lock": "# TODO\n",
      NOTICE: "Nothing to do.\n",
      "assets/logo.png": "\u0000PNG TODO\n",
      "src/blob.ts": "\u0000TODO\n",
    });
    const drafts = await mkdtemp(join(tmpdir(), "rerail-rule-draft-file-"));
    directories.push(drafts);
    const file = writeDraft(drafts, {
      kind: "code",
      rule: { ...noConsolePolicy("TODO"), scope: { include: ["**"], exclude: [] } },
      cases: { caught: [{ path: "LICENSE", content: "TODO\n" }], passed: [{ path: ".gitattributes", content: "* text=auto\n" }] },
    });

    const { exit, report, stdout } = await testReportText(file, repo);

    expect(exit).toBe(0);
    expect(report.cases.map(({ label, caught, ok }) => ({ label, caught, ok }))).toEqual([
      { label: "LICENSE", caught: true, ok: true },
      { label: ".gitattributes", caught: false, ok: true },
    ]);
    expect(report.repository).toEqual({
      folders: [""],
      matches: [
        { path: "Cargo.lock", line: 1, column: 3, text: "# TODO" },
        { path: "Justfile", line: 2, column: 7, text: "echo TODO" },
      ],
      unchecked: { files: [], unattributed: [] },
      binary: 2,
      leftOut: 0,
    });
    expect(stdout).toContain("2 files were skipped as binary: no rule reads a file holding a NUL byte.");
  });

  it("never reads a file no language lists for a rule with no regex or file clause", async () => {
    const repo = await repository({ Justfile: "debugger\n" });
    const file = writeDraft(repo, {
      kind: "code",
      rule: {
        ...noConsolePolicy(),
        scope: { include: ["**"], exclude: [] },
        clauses: [{
          id: "debugger",
          forbid: { ast: { language: "typescript", rule: { kind: "debugger_statement" } } },
          violation: { anchor: "witness.span", code: "DEBUGGER", message: "No debugger." },
        }],
      },
      cases: { caught: [], passed: [{ path: "Justfile", content: "debugger;\n" }] },
    });

    const { report } = await testReport(file, repo);

    expect(report.cases).toEqual([{
      expected: "passed",
      caught: false,
      ok: true,
      label: "Justfile (not read: no language lists this file, and this rule has no regex or file clause)",
    }]);
    expect(report.repository).toMatchObject({ matches: [], binary: 0 });
  });

  it.each([
    ["a file.path regex", { include: ["**"], exclude: [] }, { regex: { source: "file.path", pattern: String.raw`\.orig$` } }],
    ["a file query", { include: ["**/*.orig"], exclude: [] }, { file: {} }],
  ])("reports a match on the file's path, through %s, with no line", async (_name, scope, forbid) => {
    const repo = await repository({ "src/a.ts.orig": "console.log(1);\n", "src/a.ts": "const a = 1;\n" });
    const drafts = await mkdtemp(join(tmpdir(), "rerail-rule-draft-file-"));
    directories.push(drafts);
    const file = writeDraft(drafts, {
      kind: "code",
      rule: {
        ...noConsolePolicy(),
        scope,
        clauses: [{ id: "orig", forbid, violation: { anchor: "witness.span", code: "ORIG", message: "Delete merge leftovers." } }],
      },
    });

    const { report, stdout } = await testReportText(file, repo);

    expect(report.repository?.matches).toEqual([{ path: "src/a.ts.orig" }]);
    expect(stdout).toContain("  Repo: 1 place matches.\n    src/a.ts.orig  (the whole file: no line)");
  });

  it("never reads a hidden, sensitive or Git-ignored file; a person turning followGitignore off lets ignored files in", async () => {
    const repo = await repository({
      ".env": "TOKEN=SECRET\n",
      "config/.secrets.json": "{ \"token\": \"SECRET\" }\n",
      id_rsa: "SECRET\n",
      "keys/server.pem": "SECRET\n",
      ".github/workflows/ci.yml": "token: SECRET\n",
      ".gitignore": "*.json\n",
      "local.json": "{ \"token\": \"SECRET\" }\n",
      "app.json": "{ \"token\": \"SECRET\" }\n",
    });
    // Tracked, so Git never ignores it whatever `.gitignore` says.
    execFileSync("git", ["add", "--force", "app.json"], { cwd: repo });
    const drafts = await mkdtemp(join(tmpdir(), "rerail-rule-draft-file-"));
    directories.push(drafts);
    const file = writeDraft(drafts, {
      kind: "code",
      rule: { ...noConsolePolicy("SECRET"), scope: { include: ["**"], exclude: [] } },
    });

    const following = await testReportText(file, repo);

    // A regex rule reads every file, so each withheld one counts: .env, config/.secrets.json, id_rsa, keys/server.pem,
    // the .github folder, .gitignore and the ignored local.json.
    expect(following.report.repository).toMatchObject({ matches: [{ path: "app.json" }], leftOut: 7 });
    expect(following.stdout).toContain("7 files or folders were left out unread: hidden, sensitive by name, or ignored by Git.");
    expect(following.stdout).not.toMatch(/\.env|\.secrets|id_rsa|server\.pem|ci\.yml|local\.json/);

    const database = openRerailDatabase(defaultRerailDatabasePath());
    try {
      database.update(repositories).set({ followGitignore: false })
        .where(eq(repositories.repositoryKey, recordCheckout(database, repo, "person").repositoryKey)).run();
    } finally {
      database.$client.close();
    }
    const { report } = await testReport(file, repo);

    expect(report.repository).toMatchObject({ matches: [{ path: "app.json" }, { path: "local.json" }], leftOut: 6 });
  });

  it("never follows a symlink out of the checkout, to a file or a folder", async context => {
    const outside = await mkdtemp(join(tmpdir(), "rerail-rule-draft-outside-"));
    directories.push(outside);
    mkdirSync(join(outside, "folder"));
    writeFileSync(join(outside, "secret.ts"), "console.log('outside');\n");
    writeFileSync(join(outside, "folder", "b.ts"), "console.log('outside folder');\n");
    const repo = await repository({ "src/a.ts": "console.log('inside');\n" });
    symlinkOrSkip(context, join(outside, "secret.ts"), join(repo, "src", "linked.ts"));
    linkFolder(join(outside, "folder"), join(repo, "src", "linked"));
    const file = writeDraft(repo, { kind: "code", rule: noConsolePolicy() });

    const { exit, report } = await testReport(file, repo);

    expect(exit).toBe(0);
    expect(report.repository).toMatchObject({ matches: [{ path: "src/a.ts", text: "console.log('inside');" }] });
  });

  it("tests a worktree's rule document on its own, with no cases, over the repo; rules add still needs a draft", async () => {
    const repo = await repository({ "src/a.ts": "console.log(1);\n" });
    mkdirSync(join(repo, ".rerail", "rules"), { recursive: true });
    const file = join(repo, ".rerail", "rules", "no-console-log.json");
    // A worktree's rule loads without a title, so testing it as it is asks for none.
    const { title: _title, ...untitled } = noConsolePolicy();
    writeFileSync(file, JSON.stringify(untitled));

    const { exit, report, stdout } = await testReportText(file, repo);

    expect(exit).toBe(0);
    expect(report).toMatchObject({ valid: true, cases: [], repository: { matches: [{ path: "src/a.ts", line: 1 }] } });
    expect(report).not.toHaveProperty("refusal");
    expect(stdout).toContain("● No cases to run; only the repo was checked.");
    const { exit: added, stderr } = await run("add", [file, "--repo", repo]);
    expect(added).toBe(1);
    expect(stderr).toContain("The rule was not added");
  });

  it("reports a case and repo files a clause could not check, rather than passing them", async () => {
    // The negated `inside` is an absence claim over ancestors the parser may not have read, so the clause does not
    // run on a file with syntax errors.
    const policy = {
      ...noConsolePolicy(),
      clauses: [{
        id: "top-level-call",
        forbid: { ast: { language: "typescript", rule: { kind: "call_expression", not: { inside: { kind: "function_declaration", stopBy: "end" } } } } },
        violation: { anchor: "witness.span", code: "TOP_LEVEL_CALL", message: "No top-level calls." },
      }],
    };
    const broken = "f();\nconst x = (;\n";
    const repo = await repository({ "src/broken.ts": broken, "src/clean.ts": "f();\n" });
    const file = writeDraft(repo, {
      kind: "code",
      rule: policy,
      cases: { caught: [{ path: "src/a.ts", content: broken }], passed: [{ path: "src/b.ts", content: "const y = (;\n" }] },
    });

    const { exit, report, stdout } = await testReportText(file, repo);

    expect(exit).toBe(1);
    expect(report.cases).toEqual([
      { expected: "caught", caught: false, ok: false, label: "src/a.ts", notChecked: "file has syntax errors" },
      { expected: "passed", caught: false, ok: false, label: "src/b.ts", notChecked: "file has syntax errors" },
    ]);
    expect(report.repository).toMatchObject({
      matches: [{ path: "src/clean.ts" }],
      unchecked: { files: [{ path: "src/broken.ts", message: "file has syntax errors" }], unattributed: [] },
    });
    expect(stdout).toContain("✗ not checked (file has syntax errors), expected caught: src/a.ts");
    expect(stdout).toContain("1 file was not checked, so the rule may miss places there:\n    src/broken.ts  file has syntax errors");
  });

  // The grammar recovers `debugger;`, then reads the prose as one ERROR to the end: 95% of the bytes, so the parser did
  // not read the file and no AST clause runs there, sound or not.
  const prose = `debugger;\n${"Install it: run the script, then open the page.\n".repeat(5)}`;
  const unread = "file did not parse: error regions cover 95% of it, first at line 2, column 1";
  const debuggerPolicy = (forbid: unknown) => ({
    ...noConsolePolicy(),
    clauses: [{ id: "debugger", forbid, violation: { anchor: "witness.span", code: "DEBUGGER", message: "No debugger." } }],
  });

  it.each([
    ["a sound local clause", { ast: { language: "typescript", rule: { kind: "debugger_statement" } } }],
    ["a cross-file select_when clause", {
      select_when: {
        exists: { regex: { pattern: "debugger", source: "file.content" } },
        select: { ast: { language: "typescript", rule: { kind: "debugger_statement" } } },
      },
    }],
  ])("never passes a file the parser did not read, through %s", async (_name, forbid) => {
    const repo = await repository({ "src/notes.ts": prose, "src/clean.ts": "const a = 1;\n" });
    const file = writeDraft(repo, {
      kind: "code",
      rule: debuggerPolicy(forbid),
      cases: { caught: [], passed: [{ path: "src/notes.ts", content: prose }] },
    });

    const { exit, report, stdout } = await testReportText(file, repo);

    expect(exit).toBe(1);
    expect(report.cases).toEqual([{ expected: "passed", caught: false, ok: false, label: "src/notes.ts", notChecked: unread }]);
    expect(report.repository).toMatchObject({
      matches: [],
      unchecked: { files: [{ path: "src/notes.ts", message: unread }], unattributed: [] },
    });
    expect(stdout).toContain(`✗ not checked (${unread}), expected passed: src/notes.ts`);
    expect(stdout).toContain(`1 file was not checked, so the rule may miss places there:\n    src/notes.ts  ${unread}`);
  });

  it("never passes a case on a failure that names no file, and reports it in the repo pass", async () => {
    // The `llm` clause fails without a path: the rule's verdict on any file is unknown.
    const policy = {
      ...noConsolePolicy(),
      clauses: [{
        id: "intent",
        llm: { input: { source: "changed-symbol" }, rubric: "Fail on direct persistence access", verdicts: ["pass", "fail"] },
        violation: { anchor: "witness.span", code: "INTENT", message: "intent" },
      }],
    };
    const repo = await repository({ "src/a.ts": "const a = 1;\n" });
    const file = writeDraft(repo, { kind: "code", rule: policy, cases: { caught: [], passed: [{ path: "src/b.ts", content: "const b = 1;\n" }] } });

    const { exit, report, stdout } = await testReportText(file, repo);

    expect(exit).toBe(1);
    expect(report.cases).toEqual([
      { expected: "passed", caught: false, ok: false, label: "src/b.ts", notChecked: "LLM capability is unavailable" },
    ]);
    expect(report.repository?.unchecked).toEqual({ files: [], unattributed: ["LLM capability is unavailable"] });
    expect(stdout).toContain("Not checked in any one file (LLM capability is unavailable), so the rule may miss places anywhere.");
  });

  it("writes nothing: no library rule, and the repository is left as it was", async () => {
    const repo = await repository({ "src/a.ts": "console.log(1);\n" });
    const before = stableJsonText(rulesOf(repo));
    const file = writeDraft(repo, { kind: "code", rule: noConsolePolicy() });

    await testReport(file, repo);

    expect(stableJsonText(rulesOf(repo))).toBe(before);
    expect(rulesOf(repo).library).not.toContain("acme:no-console-log");
  });

  it("runs a tool-call rule's cases and skips the repo pass", async () => {
    const repo = await repository();
    const file = writeDraft(repo, {
      kind: "conversation",
      rule: {
        id: "acme:no-force-push",
        mode: "steer",
        match: { field: "input.command", regex: String.raw`\bgit\s+push\b[^\n]*--force\b` },
        sample: { source: "tool:Bash", boundary: "tool-call" },
        action: { content: "Do not force-push." },
        repeat: { mode: "always" },
      },
      cases: {
        caught: [{ source: "tool:Bash", boundary: "tool-call", text: "git push --force", input: stableJsonText({ command: "git push --force origin main" }) }],
        passed: [{ source: "tool:Bash", boundary: "tool-call", text: "git push", input: stableJsonText({ command: "git push origin main" }) }],
      },
    });

    const { exit, report } = await testReport(file, repo);

    expect(exit).toBe(0);
    expect(report.repository).toBeNull();
    expect(report.cases.map(({ caught, ok }) => ({ caught, ok }))).toEqual([{ caught: true, ok: true }, { caught: false, ok: true }]);
  });

  it("refuses a tool-call rule while conversation rules are off, naming the variable, and adds nothing", async () => {
    vi.stubEnv("RERAIL_EXPERIMENTAL_CONVERSATION_RULES", "0");
    const repo = await repository();
    setUpEmpty(repo);
    const file = writeDraft(repo, {
      kind: "conversation",
      rule: {
        id: "acme:no-force-push",
        mode: "steer",
        match: { field: "input.command", regex: String.raw`\bgit\s+push\b[^\n]*--force\b` },
        sample: { source: "tool:Bash", boundary: "tool-call" },
        action: { content: "Do not force-push." },
        repeat: { mode: "always" },
      },
    });

    const { exit, report } = await testReport(file, repo);
    expect(exit).not.toBe(0);
    expect(report).toMatchObject({ ok: false, valid: null });
    expect(report.error).toContain("RERAIL_EXPERIMENTAL_CONVERSATION_RULES=1");

    const added = await run("add", [file, "--repo", repo]);
    expect(added.exit).not.toBe(0);
    expect(added.stderr).toContain("RERAIL_EXPERIMENTAL_CONVERSATION_RULES=1");
    expect(rulesOf(repo).repository).toEqual([]);
  });

  it.each(["test", "add"] as const)("rules %s --help prints the draft format and an example that passes rules test", async action => {
    const { exit, stdout } = await run(action, ["--help"]);

    expect(exit).toBe(0);
    for (const key of ['"kind"', '"rule"', '"folder"?', '"cases"', '"caught"', '"passed"', '"path"', '"content"', '"source"', '"text"']) {
      expect(stdout).toContain(key);
    }
    const example: unknown = JSON.parse(stdout.slice(stdout.indexOf("\n{", stdout.indexOf("Example")) + 1));
    const repo = await repository();
    const { exit: tested, report } = await testReport(writeDraft(repo, example), repo);
    expect(tested).toBe(0);
    expect(report.cases.map(({ expected, ok }) => ({ expected, ok }))).toEqual([{ expected: "caught", ok: true }, { expected: "passed", ok: true }]);
  });

  it("points at --help when no draft file is given", async () => {
    await expect(run("test", [])).rejects.toThrow("rerail rules test --help shows its format");
  });
});

/** A `.rerail` rule with one test that passes and one that fails (decision 0130). */
const RR_WITH_TESTS = [
  '.policy "local:no-print" revision 1',
  ".language python",
  ".mode steer",
  '.scope include "**/*.py"',
  '.violation P(at: node) code "P1" "no print"',
  'P(c) :- kind(c, "call"), field(c, "function", f), text(f, "print").',
  ".test print_is_reported",
  '    .fixture "a.py" ```',
  '        print(1)',
  "        ```",
  '    .expect P1 at "a.py":1',
  ".end",
  ".test wrong_line",
  '    .fixture "a.py" ```',
  '        print(1)',
  "        ```",
  '    .expect P1 at "a.py":2',
  ".end",
  "",
].join("\n");

/** {@link RR_WITH_TESTS} with a `.description` and its passing test alone, which `rules add` would add. */
const RR_PASSING = RR_WITH_TESTS.slice(0, RR_WITH_TESTS.indexOf(".test wrong_line"))
  .replace(".language python", '.description "Use logging, not print."\n.language python');

/** Reading and running a `.rerail` rule starts the engine's child processes; on a loaded machine that takes seconds. */
const RR_TIMEOUT = 120_000;

describe("rerail rules test on a .rerail file", { timeout: RR_TIMEOUT }, () => {
  it("runs the tests the file carries, in the Engine, and fails when one fails", async () => {
    const repo = await repository();
    const file = join(repo, "no-print.rerail");
    writeFileSync(file, RR_WITH_TESTS);

    const { exit, report } = await testReport(file, repo);
    const text = await run("test", [file, "--repo", repo]);

    expect(exit).toBe(1);
    expect(report).toMatchObject({ ok: false, valid: true, cases: [] });
    expect(report.tests).toMatchObject([
      { test: "print_is_reported", line: 7, status: "pass", failures: [] },
      { test: "wrong_line", line: 13, status: "fail", failures: ['line 17: .expect P1 at "a.py":2: reported P1 at "a.py":1'] },
    ]);
    // rules add refuses it on both counts; its words name the first.
    expect(report.refusal).toBe(`${file} has no .description, and rules add needs one: the rule in plain words, as a person reads it in the dashboard`);
    expect(text.exit).toBe(1);
    expect(text.stdout).toContain("  ✓ print_is_reported (line 7)");
    expect(text.stdout).toContain('  ✗ wrong_line (line 13)\n      line 17: .expect P1 at "a.py":2: reported P1 at "a.py":1');
    expect(text.stdout).toContain("● 1 of 2 .test blocks failed.");
    // Two runs of the file's tests in the Engine: 12 s on a debug build, past the 5 s default.
  }, 60_000);

  it("runs the rule over the repository as a JSON draft's pass does: the files it takes, under the same boundary, in the same report", async () => {
    const repo = await repository({
      "a.py": "print(1)\n",
      "src/b.py": "x = 1\n    print(2)\n",
      "src/c.js": "print(3);\n",
      "generated/d.py": "print(4)\n",
      ".hidden/e.py": "print(5)\n",
      ".gitignore": "generated/\n",
    });
    const file = join(repo, "no-print.rerail");
    writeFileSync(file, RR_PASSING);
    const draft = writeDraft(repo, { kind: "code", rule: noConsolePolicy(), cases: { caught: [], passed: [] } });

    const { exit, report } = await testReport(file, repo);
    const { report: json } = await testReport(draft, repo);
    const text = await run("test", [file, "--repo", repo]);

    expect(exit).toBe(0);
    expect(report).toMatchObject({ ok: true, valid: true, cases: [], tests: [{ test: "print_is_reported", status: "pass" }] });
    expect(report.refusal).toBeUndefined();
    // Only the Python files the boundary lets it read: not src/c.js, generated/ (ignored by Git) or .hidden/.
    expect(report.repository).toEqual({
      folders: [""],
      matches: [{ path: "a.py", line: 1, column: 1, text: "print(1)" }, { path: "src/b.py", line: 2, column: 5, text: "print(2)" }],
      unchecked: { files: [], unattributed: [] },
      binary: 0,
      leftOut: 2,
    });
    // A JSON draft's report has the same fields.
    expect(Object.keys(report.repository!).sort()).toEqual(Object.keys(json.repository!).sort());
    expect(Object.keys(report).filter(key => key !== "tests").sort()).toEqual(Object.keys(json).sort());
    expect(text.stdout).toContain("  Repo: 2 places match.\n    a.py:1:1  print(1)\n    src/b.py:2:5  print(2)");
    expect(text.stdout).toContain("2 files or folders were left out unread: hidden, sensitive by name, or ignored by Git.");
    expect(text.stdout).toContain("● Every .test block passed.");
  });

  it("covers the folders rules add of the file would have the rule run at", async () => {
    const repo = await repository({ "a.py": "print(1)\n", "api/b.py": "print(2)\n" });
    const file = join(repo, "no-print.rerail");
    writeFileSync(file, RR_PASSING);
    seedRerailLibraryRule("local:no-print", RR_PASSING);
    const added = await run("add", [file, "--repo", repo]);
    expect(added.exit).toBe(0);
    setRuleFolder(repo, "local:no-print", "api");

    const { report } = await testReport(file, repo);

    expect(report.repository).toMatchObject({ folders: ["api"], matches: [{ path: "api/b.py", line: 1 }] });
  });

  it("reports a run past its deadline as not completed, never as a pass that matched nothing", async () => {
    const repo = await repository({ "a.py": "print(1)\n" });
    const file = join(repo, "no-print.rerail");
    writeFileSync(file, RR_PASSING);
    vi.stubEnv("RERAIL_RR_DEADLINE_MS", "1");
    try {
      const { exit, report } = await testReport(file, repo);
      const text = await run("test", [file, "--repo", repo]);

      expect(exit).toBe(1);
      expect(report.ok).toBe(false);
      expect(report.repository).toMatchObject({ matches: [], notCompleted: "the .rerail run was stopped past its deadline of 1 ms (RERAIL_RR_DEADLINE_MS raises it)" });
      expect(text.stdout).toContain("  Repo: not checked, so the rule may match places there: the .rerail run was stopped past its deadline of 1 ms");
      expect(text.stdout).not.toContain("0 places match");
      expect(text.stdout).toContain("● Every .test block passed, but the repo was not checked.");
    } finally {
      vi.unstubAllEnvs();
    }
  });

  it.each([
    ["a missing .json draft", "nonexist.json", "does not exist; pass a draft JSON file, a rule JSON file, or a .rerail file", false],
    ["a missing .rerail file", "nonexist.rerail", "does not exist; pass a draft JSON file, a rule JSON file, or a .rerail file", false],
    ["a directory", "drafts", "is a directory, not a file; pass a draft JSON file, a rule JSON file, or a .rerail file", true],
  ])("reports %s in Rerail's own words, with --json too, as no pass", async (_label, name, reason, makeDirectory) => {
    const repo = await repository();
    const target = join(repo, name);
    if (makeDirectory) mkdirSync(target);

    const { exit, report } = await testReport(target, repo);
    const text = await run("test", [target, "--repo", repo]);
    const expected = `${target} ${reason}`;

    expect(exit).toBe(1);
    expect(text.exit).toBe(1);
    expect(report).toEqual({ ok: false, valid: false, error: expected, cases: [], repository: null });
    expect(text.stdout).toBe(`● The rule is not valid: ${expected}\n`);
    expect(report.error).not.toMatch(/ENOENT|EISDIR|no such file or directory/u);
  });

  it("reports an unreadable rule file without Node's raw EACCES error", async ({ skip }) => {
    skip(!POSIX_MODES || process.getuid?.() === 0, NO_POSIX_MODES);
    const repo = await repository({ "unreadable.json": "{}\n" });
    const file = join(repo, "unreadable.json");
    chmodSync(file, 0o000);
    try {
      const { exit, report } = await testReport(file, repo);
      expect(exit).toBe(1);
      expect(report).toEqual({ ok: false, valid: false, error: `${file} cannot be read: permission denied`, cases: [], repository: null });
      expect(report.error).not.toContain("EACCES");
    } finally {
      chmodSync(file, 0o600);
    }
  });

  it("reports a .rerail file that does not parse, though it holds no test, as no pass", async () => {
    const repo = await repository();
    const file = join(repo, "junk.rerail");
    writeFileSync(file, "garbage here (\n");

    const { exit, report } = await testReport(file, repo);

    expect(exit).toBe(1);
    expect(report).toMatchObject({ ok: false, valid: false });
    expect(report.error).toContain("line 1");
  });

  it("checks the repository for a .rerail file that holds no tests, but never passes it, as its tests run nothing", async () => {
    const repo = await repository({ "a.py": "print(1)\n" });
    const file = join(repo, "no-tests.rerail");
    writeFileSync(file, RR_PASSING.slice(0, RR_PASSING.indexOf(".test ")));

    const { exit, report } = await testReport(file, repo);
    const text = await run("test", [file, "--repo", repo]);

    expect(exit).toBe(1);
    expect(report).toMatchObject({ ok: false, valid: true, tests: [], repository: { matches: [{ path: "a.py" }] } });
    expect(text.stdout).toContain("● No .test blocks to run, so this is no pass");
  });

  it("names the engine's file that is missing, as under a broken install, instead of running the tests without it", async () => {
    const repo = await repository();
    const file = join(repo, "no-print.rerail");
    writeFileSync(file, RR_WITH_TESTS);
    // A root that holds neither the engine's .rerail programs nor its rule library.
    const root = process.env.RERAIL_SOURCE_ROOT;
    process.env.RERAIL_SOURCE_ROOT = repo;
    try {
      const { exit, report } = await testReport(file, repo);
      expect(exit).toBe(1);
      expect(report).toMatchObject({ ok: false, valid: false, repository: null });
      expect(report.error).toContain(
        "sources.rerail is missing: a .rerail file's tests read the engine's .rerail programs and rule library, which Rerail's package ships beside the engine: reinstall Rerail",
      );
    } finally {
      if (root === undefined) delete process.env.RERAIL_SOURCE_ROOT;
      else process.env.RERAIL_SOURCE_ROOT = root;
    }
  });
});

describe("rerail rules add", () => {
  it.each([
    ["a missing .json draft", "nonexist.json", "does not exist; pass a draft JSON file or a .rerail rule file", false],
    ["a missing .rerail file", "nonexist.rerail", "does not exist; pass a draft JSON file or a .rerail rule file", false],
    ["a directory", "drafts", "is a directory, not a file; pass a draft JSON file or a .rerail rule file", true],
  ])("refuses %s in Rerail's own words without printing raw Node errors", async (_label, name, reason, makeDirectory) => {
    const repo = await repository();
    const target = join(repo, name);
    if (makeDirectory) mkdirSync(target);

    const added = await run("add", [target, "--repo", repo]);

    expect(added).toEqual({
      exit: 1,
      stdout: "",
      stderr: `● The rule was not added: ${target} ${reason}\n`,
    });
    expect(added.stderr).not.toMatch(/ENOENT|EISDIR|no such file or directory/u);
  });

  it("refuses a brand-new JSON custom rule and directs the user to .rerail/rules/<slug>.json without writing to library_rules", async () => {
    const home = await mkdtemp(join(tmpdir(), "rerail-rule-draft-new-refusal-"));
    directories.push(home);
    vi.stubEnv("RERAIL_HOME", home);
    try {
      const repo = await repository();
      setUpEmpty(repo);
      const localDraft = writeDraft(repo, {
        kind: "code",
        rule: { ...noConsolePolicy(), id: "local:no-console-log" },
        cases: { caught: [{ path: "src/a.ts", content: "console.log(1);\n" }], passed: [] },
      });

      const localResult = await run("add", [localDraft, "--repo", repo]);
      expect(localResult.exit).toBe(1);
      expect(localResult.stdout).toBe("");
      expect(localResult.stderr).toBe(
        "● The rule was not added: New custom rules live in .rerail/rules/ inside your repository, not on this computer. Save this rule as .rerail/rules/no-console-log.json instead (rerail rules add only updates existing local rules or creates edited copies of By Rerail rules).\n",
      );

      const scopedDraft = writeDraft(repo, {
        kind: "code",
        rule: { ...noConsolePolicy(), id: "acme:no-console-log" },
      });
      const scopedResult = await run("add", [scopedDraft, "--repo", repo]);
      expect(scopedResult.exit).toBe(1);
      expect(scopedResult.stderr).toContain("Save this rule as .rerail/rules/acme-no-console-log.json instead");

      expect(rulesOf(repo)).toMatchObject({ library: [], setUp: true, repository: [] });
    } finally {
      vi.unstubAllEnvs();
    }
  });

  it("refuses --personal and --all-repos when RERAIL_EXPERIMENTAL_PERSONAL_RULES is unset", async () => {
    const home = await mkdtemp(join(tmpdir(), "rerail-rule-draft-personal-off-"));
    directories.push(home);
    vi.stubEnv("RERAIL_HOME", home);
    try {
      const repo = await repository();
      setUpEmpty(repo);
      const draft = writeDraft(repo, { kind: "code", rule: { ...noConsolePolicy(), id: "personal:flag-off" } });

      const personalRes = await run("add", [draft, "--repo", repo, "--personal"]);
      expect(personalRes.exit).toBe(1);
      expect(personalRes.stderr).toContain("RERAIL_EXPERIMENTAL_PERSONAL_RULES=1");

      const allReposRes = await run("add", [draft, "--repo", repo, "--all-repos"]);
      expect(allReposRes.exit).toBe(1);
      expect(allReposRes.stderr).toContain("RERAIL_EXPERIMENTAL_PERSONAL_RULES=1");

      // --team works even without the flag and refuses non-empty folder (F8).
      const teamFolder = await run("add", [writeDraft(repo, { kind: "code", rule: { ...noConsolePolicy(), id: "acme:team-folder" }, folder: "apps/web" }), "--repo", repo, "--team"]);
      expect(teamFolder.exit).toBe(1);
      expect(teamFolder.stderr).toContain("cannot set folder");

      const teamDraft = writeDraft(repo, { kind: "code", rule: { ...noConsolePolicy(), id: "personal:flag-off" } });
      const teamRes = await run("add", [teamDraft, "--repo", repo, "--team"]);
      expect(teamRes.exit).toBe(0);
      expect(existsSync(join(repo, WORKTREE_RULES_FOLDER, "personal-flag-off.json"))).toBe(true);
    } finally {
      vi.unstubAllEnvs();
    }
  });

  it("saves personal rules to ~/.rerail/rules/ when RERAIL_EXPERIMENTAL_PERSONAL_RULES=1, respects defaultLocation/--team, refuses team rule ids, and notes shadowing", async () => {
    const home = await mkdtemp(join(tmpdir(), "rerail-rule-draft-personal-exp-"));
    directories.push(home);
    vi.stubEnv("RERAIL_HOME", home);
    vi.stubEnv("RERAIL_EXPERIMENTAL_PERSONAL_RULES", "1");
    try {
      const teamRule = { ...noConsolePolicy(), id: "acme:team-rule" };
      const repo = await repository({ ".rerail/rules/team-rule.json": JSON.stringify(teamRule) });
      setUpEmpty(repo);

      // Default location is team (.rerail/rules/).
      const defaultTeamDraft = writeDraft(repo, { kind: "code", rule: { ...noConsolePolicy(), id: "local:team-default" } });
      const defaultTeamRes = await run("add", [defaultTeamDraft, "--repo", repo]);
      expect(defaultTeamRes.exit).toBe(0);
      expect(existsSync(join(repo, WORKTREE_RULES_FOLDER, "team-default.json"))).toBe(true);

      // --personal writes to ~/.rerail/rules/ without legacy move nags.
      const personalDraft = writeDraft(repo, {
        kind: "code",
        rule: { ...noConsolePolicy(), id: "personal:no-console-log" },
      });
      const added = await run("add", [personalDraft, "--repo", repo, "--personal"]);
      expect(added.exit).toBe(0);
      expect(added.stderr).toBe("");
      expect(added.stdout).toContain("Saved as a personal rule at ");
      expect(added.stdout).not.toContain(LEGACY_MOVE_NOTE);
      expect(existsSync(join(personalRulesDirectory(home), "personal-no-console-log.json"))).toBe(true);
      expect(loadPersonalCatalog(home).rules.has("personal:no-console-log")).toBe(true);

      // --all-repos targets "*".
      const allReposDraft = writeDraft(repo, {
        kind: "code",
        rule: { ...noConsolePolicy(), id: "personal:global-rule" },
      });
      const addedAll = await run("add", [allReposDraft, "--repo", repo, "--all-repos"]);
      expect(addedAll.exit).toBe(0);
      expect(addedAll.stdout).toContain("all repositories");
      expect(loadPersonalCatalog(home).rules.get("personal:global-rule")?.repositories).toEqual(["*"]);

      // defaultLocation=personal respects --team override.
      updatePersonalConfig(home, current => ({ ...current, defaultLocation: "personal" }));
      const teamExplicitDraft = writeDraft(repo, { kind: "code", rule: { ...noConsolePolicy(), id: "acme:team-explicit" } });
      expect((await run("add", [teamExplicitDraft, "--repo", repo, "--team"])).exit).toBe(0);
      expect(existsSync(join(repo, WORKTREE_RULES_FOLDER, "acme-team-explicit.json"))).toBe(true);

      // Refuses creating a personal rule with an existing team rule's id.
      const collidingDraft = writeDraft(repo, { kind: "code", rule: teamRule });
      const refused = await run("add", [collidingDraft, "--repo", repo, "--personal"]);
      expect(refused.exit).toBe(1);
      expect(refused.stderr).toContain("acme:team-rule is already a team rule in .rerail/rules/");
      expect(loadPersonalCatalog(home).rules.has("acme:team-rule")).toBe(false);

      // If a team later commits a rule with the same id, `rules show` notes shadowing.
      writeFileSync(join(repo, WORKTREE_RULES_FOLDER, "personal-no-console-log.json"), JSON.stringify({ ...noConsolePolicy(), id: "personal:no-console-log" }));
      const shown = await run("show", ["personal:no-console-log", "--repo", repo]);
      expect(shown.exit).toBe(0);
      expect(shown.stderr).toContain("shadowed by this repository's .rerail/rules/");

      // F4: Invalid config.json refuses untagged rules add instead of falling back to team (.rerail/rules/).
      writeFileSync(join(home, "config.json"), "{ invalid json", "utf8");
      const badCfg = await run("add", [writeDraft(repo, { kind: "code", rule: { ...noConsolePolicy(), id: "acme:invalid-cfg" } }), "--repo", repo]);
      expect(badCfg.exit).toBe(1);
      expect(badCfg.stderr).toContain("config.json");
      expect(existsSync(join(repo, WORKTREE_RULES_FOLDER, "acme-invalid-cfg.json"))).toBe(false);
    } finally {
      vi.unstubAllEnvs();
    }
  });

  it("updates an existing local rule in the library, attaches it to a set-up repository, and notes rerail rules move", async () => {
    const repo = await repository();
    setUpEmpty(repo);
    seedCodeLibraryRule(noConsolePolicy());
    const file = writeDraft(repo, {
      kind: "code",
      rule: noConsolePolicy(),
      cases: { caught: [{ path: "src/a.ts", content: "console.log(1);\n" }], passed: [] },
    });

    const { exit, stdout } = await run("add", [file, "--repo", repo]);

    expect(exit).toBe(0);
    expect(stdout).toMatch(/^● Added acme:no-console-log to rerail-rule-draft-\w+\.\n/);
    expect(stdout).toContain(`  ${LEGACY_MOVE_NOTE}\n`);
    const after = rulesOf(repo);
    expect(after.library).toContain("acme:no-console-log");
    expect(after).toMatchObject({
      setUp: true,
      repository: [{ id: "acme:no-console-log", kind: "library_rule", folder: "", on: true }],
    });
  });

  /** `repo` set up with the complexity pack at `folder`. */
  function setUpWithComplexity(repo: string, folder = ""): void {
    const database = openRerailDatabase(defaultRerailDatabasePath());
    try {
      setUpRepository(database, recordCheckout(database, repo, "person").repositoryKey, { packs: [{ packId: "complexity", folder }] });
    } finally {
      database.$client.close();
    }
  }

  it.for([
    { source: "library update", id: "local:sem-add", capability: "scope" },
    { source: "pack copy", id: "complexity-cyclomatic-java", capability: "calls" },
  ] as const)("gives the compiler's reason when Add stores an inactive $source", async ({ source, id, capability }, { skip }) => {
    if (capability === "scope") skip(languageWithoutScope === undefined, NO_LANGUAGE_WITHOUT_SCOPE);
    else skip(javaWithoutCalls === undefined, "No supported Java entry lacks calls");
    const repo = await repository();
    const copy = source === "pack copy";
    if (copy) {
      setUpWithComplexity(repo);
    } else {
      setUpEmpty(repo);
      seedCodeLibraryRule({ ...noConsolePolicy(), id });
    }
    const storedId = copy ? `${id}-copy` : id;
    const draft = unsupportedDraft(id, capability);
    const expectedRule = { ...draft.rule, id: storedId };
    const reason = unsupportedCompilerReason(expectedRule);
    const placement = copy
      ? `● Saved your copy of ${id} as ${storedId}, added to ${basename(repo)} where ${id} is, and turned ${id} off there.\n`
      : `● Added ${id} to ${basename(repo)}.\n  ${LEGACY_MOVE_NOTE}\n`;

    const added = await run("add", [writeDraft(repo, draft), "--repo", repo]);

    expect(added.exit).toBe(0);
    expect(added.stdout).toBe(placement);
    expect(added.stderr.split("\n")[0]).toBe(`● ${storedId} is stored but does not run: ${reason}`);
    expect(getLibraryRuleDocument(storedId)).toEqual(expectedRule);
  });

  it("keeps a Rerail home a person made with mkdir private, as a daemon start keeps it", async ({ skip }) => {
    skip(!POSIX_MODES, NO_POSIX_MODES);
    const repo = await repository();
    const file = writeDraft(repo, { kind: "code", rule: noConsolePolicy() });
    const root = await mkdtemp(join(tmpdir(), "rerail-rule-draft-home-"));
    directories.push(root);
    const home = join(root, "home");
    mkdirSync(home);
    vi.stubEnv("RERAIL_HOME", home);
    try {
      seedCodeLibraryRule(noConsolePolicy());
      chmodSync(home, 0o755);
      expect((await run("add", [file, "--repo", repo])).exit).toBe(0);
    } finally {
      vi.unstubAllEnvs();
    }

    expect(statSync(home).mode & 0o777).toBe(0o700);
  });

  it("refuses a rule without a title, which rules test reports as what rules add would refuse", async () => {
    const repo = await repository();
    setUpEmpty(repo);
    const { title: _title, ...untitled } = noConsolePolicy();
    const rule = { ...untitled, id: "acme:untitled" };
    const file = writeDraft(repo, { kind: "code", rule, cases: { caught: [{ path: "src/a.ts", content: "console.log(1);\n" }], passed: [] } });

    const report = JSON.parse((await run("test", [file, "--repo", repo, "--json"])).stdout) as RuleDraftReport;
    const added = await run("add", [file, "--repo", repo]);

    expect(report).toMatchObject({ ok: true, valid: true, refusal: expect.stringMatching(/^rule\.title is required/) });
    expect(added).toMatchObject({ exit: 1, stderr: `● The rule was not added: ${report.refusal}\n` });
    expect(rulesOf(repo).library).not.toContain("acme:untitled");
  });

  it("adds the rule at the folder the draft names", async () => {
    const repo = await repository();
    setUpEmpty(repo);
    seedCodeLibraryRule(noConsolePolicy());
    const file = writeDraft(repo, { kind: "code", rule: noConsolePolicy(), folder: "web" });

    const { exit, stdout } = await run("add", [file, "--repo", repo]);

    expect(exit).toBe(0);
    expect(stdout).toContain("● Added acme:no-console-log to rerail-rule-draft-");
    expect(stdout).toContain("/web.\n");
    expect(rulesOf(repo).repository).toEqual([{ id: "acme:no-console-log", kind: "library_rule", folder: "web", on: true }]);
  });

  it("keeps a rule added already where it is when the draft names no folder, and widens it when it names \"\"", async () => {
    const repo = await repository();
    setUpEmpty(repo);
    const rule = { ...noConsolePolicy(), id: "acme:no-console-widen" };
    seedCodeLibraryRule(rule);
    expect((await run("add", [writeDraft(repo, { kind: "code", rule, folder: "web" }), "--repo", repo])).exit).toBe(0);

    expect((await run("add", [writeDraft(repo, { kind: "code", rule }), "--repo", repo])).stdout).toContain("/web.\n");
    expect(rulesOf(repo).repository.map(added => added.folder)).toEqual(["web"]);

    const widened = await run("add", [writeDraft(repo, { kind: "code", rule, folder: "" }), "--repo", repo]);

    expect(widened.stdout).toMatch(/^● Added acme:no-console-widen to rerail-rule-draft-\w+\.\n/);
    expect(rulesOf(repo).repository.map(added => added.folder)).toEqual(["", "web"]);
  });

  // Relational rules require an experiment; these cases cover the rules Show reads without it.
  it.for([
    { owner: "library", id: "local:sem-library" },
    { owner: "repository", id: "local:sem" },
  ])("shows the $owner draft on stdout and the compiler's reason on stderr", async ({ owner, id }, { skip }) => {
    skip(languageWithoutScope === undefined, NO_LANGUAGE_WITHOUT_SCOPE);
    const draft = unsupportedDraft(id);
    const reason = unsupportedCompilerReason(draft.rule);
    const repo = await repository(owner === "repository" ? { ".rerail/rules/sem.json": JSON.stringify(draft.rule) } : {});
    if (owner === "library") seedCodeLibraryRule(draft.rule);

    const shown = await run("show", [id, "--repo", repo]);

    expect(shown.exit).toBe(0);
    expect(JSON.parse(shown.stdout)).toEqual(draft);
    const [notice, ownership] = shown.stderr.split("\n");
    expect(notice).toBe(`● ${id} is stored but does not run: ${reason}`);
    expect(ownership).toBe(owner === "library"
      ? `● ${id} is yours and not added to ${basename(repo)}: rules add adds it to the whole repository, or to the draft's folder.`
      : `● ${id} is this repository's own rule, in .rerail/rules (pack worktree): change it by editing its file there.`);
  });

  it("shows your rule with where saving changes it: this repository, and the others that add it", async () => {
    const first = await repository();
    const second = await repository();
    const rule = { ...noConsolePolicy(), id: "acme:no-console-shared" };
    seedCodeLibraryRule(rule);
    for (const repo of [first, second]) expect((await run("add", [writeDraft(repo, { kind: "code", rule }), "--repo", repo])).exit).toBe(0);
    const elsewhere = await repository();

    const shown = await run("show", [rule.id, "--repo", first]);

    expect(JSON.parse(shown.stdout)).toEqual({ kind: "code", rule });
    expect(shown.stderr).toMatch(new RegExp(`^● acme:no-console-shared is yours, added to rerail-rule-draft-\\w+; saving changes it where it is\\. It is also added to rerail-rule-draft-\\w+, where saving changes it too\\.\\n$`));
    expect((await run("show", [rule.id, "--repo", elsewhere])).stderr).toContain("acme:no-console-shared is yours and not added to rerail-rule-draft-");
  });

  it("shows a worktree's own rule from its .rerail/rules", async () => {
    const repo = await repository();
    mkdirSync(join(repo, ".rerail", "rules"), { recursive: true });
    const rule = { ...noConsolePolicy(), id: "acme:no-console-worktree" };
    writeFileSync(join(repo, ".rerail", "rules", "no-console.json"), JSON.stringify(rule));

    const shown = await run("show", [rule.id, "--repo", repo]);

    expect(shown.exit).toBe(0);
    expect(JSON.parse(shown.stdout)).toEqual({ kind: "code", rule });
    expect(shown.stderr).toBe(
      "● acme:no-console-worktree is this repository's own rule, in .rerail/rules (pack worktree): change it by editing its file there.\n",
    );
    expect((await run("show", ["acme:no-console-elsewhere", "--repo", repo])).stderr).toMatch(/^● there is no rule acme:no-console-elsewhere:/u);
  });

  it("says a rule added on Block steers in this release, and stores it on Block", async () => {
    const repo = await repository();
    setUpEmpty(repo);
    const blockRule = { ...noConsolePolicy(), id: "acme:no-console-block", mode: "block" };
    seedCodeLibraryRule(blockRule);
    const file = writeDraft(repo, { kind: "code", rule: blockRule });

    const { exit, stdout } = await run("add", [file, "--repo", repo]);

    expect(exit).toBe(0);
    expect(stdout).toContain(BLOCK_STEERS_NOTE);
    expect(getLibraryRuleMode("acme:no-console-block")).toBe("block");

    const steerRule = { ...noConsolePolicy(), id: "acme:no-console-steer" };
    seedCodeLibraryRule(steerRule);
    const steering = writeDraft(repo, { kind: "code", rule: steerRule });
    expect((await run("add", [steering, "--repo", repo])).stdout).not.toContain(BLOCK_STEERS_NOTE);
  });

  it("refuses a rule on Block while Block mode is off, naming the variable, and stores nothing", async () => {
    vi.stubEnv("RERAIL_EXPERIMENTAL_BLOCK_MODE", "0");
    const repo = await repository();
    setUpEmpty(repo);
    const file = writeDraft(repo, { kind: "code", rule: { ...noConsolePolicy(), id: "acme:no-console-block-while-off", mode: "block" } });

    const { exit, stderr } = await run("add", [file, "--repo", repo]);

    expect(exit).not.toBe(0);
    expect(stderr).toContain("Block mode is experimental and off: set RERAIL_EXPERIMENTAL_BLOCK_MODE=1");
    expect(getLibraryRuleMode("acme:no-console-block-while-off")).toBeUndefined();
  });

  it("takes an edit of a rule of yours already on Block while Block mode is off, keeping it on Block", async () => {
    const repo = await repository();
    setUpEmpty(repo);
    const rule = { ...noConsolePolicy(), id: "acme:no-console-kept-on-block", mode: "block" };
    seedCodeLibraryRule(rule);
    expect((await run("add", [writeDraft(repo, { kind: "code", rule }), "--repo", repo])).exit).toBe(0);
    vi.stubEnv("RERAIL_EXPERIMENTAL_BLOCK_MODE", "0");
    const edited = writeDraft(repo, { kind: "code", rule: { ...rule, description: "No console calls, edited." } });

    const tested = await run("test", [edited, "--repo", repo]);
    expect(`${tested.stdout}${tested.stderr}`).not.toContain("RERAIL_EXPERIMENTAL_BLOCK_MODE");
    expect(tested.exit).toBe(0);
    const { exit, stdout } = await run("add", [edited, "--repo", repo]);

    expect(exit).toBe(0);
    expect(stdout).toContain(BLOCK_STEERS_NOTE);
    expect(getLibraryRuleMode("acme:no-console-kept-on-block")).toBe("block");
  });

  it("ignores migrated ~/.rerail/ state in storedLibraryMode when RERAIL_EXPERIMENTAL_PERSONAL_RULES is off (F24)", async () => {
    const home = await mkdtemp(join(tmpdir(), "rerail-rule-draft-f24-"));
    directories.push(home);
    vi.stubEnv("RERAIL_HOME", home);
    vi.stubEnv("RERAIL_EXPERIMENTAL_BLOCK_MODE", "0");
    try {
      const repo = await repository();
      setUpEmpty(repo);
      const rule = { ...noConsolePolicy(), id: "acme:sqlite-block-after-migrated", mode: "block" as const };
      seedCodeLibraryRule(rule);

      // Simulate a home that previously ran with RERAIL_EXPERIMENTAL_PERSONAL_RULES=1 and migrated,
      // with a steer-mode copy in ~/.rerail/rules/ and a migration marker on disk.
      mkdirSync(personalRulesDirectory(home), { recursive: true });
      writeFileSync(join(personalRulesDirectory(home), "sqlite-block-after-migrated.json"), JSON.stringify({ ...rule, mode: "steer" }), "utf8");
      writeFileSync(join(home, "personal-rules-migration.json"), JSON.stringify({
        version: 1,
        completedAt: new Date(0).toISOString(),
        migratedCount: 1,
        skippedCount: 0,
      }), "utf8");

      const edited = writeDraft(repo, { kind: "code", rule: { ...rule, description: "Edited while personal flag off." } });
      const tested = await run("test", [edited, "--repo", repo]);
      expect(tested.exit).toBe(0);
      expect(`${tested.stdout}${tested.stderr}`).not.toContain("RERAIL_EXPERIMENTAL_BLOCK_MODE");

      const added = await run("add", [edited, "--repo", repo]);
      expect(added.exit).toBe(0);
      expect(added.stdout).toContain(BLOCK_STEERS_NOTE);
      expect(getLibraryRuleMode("acme:sqlite-block-after-migrated")).toBe("block");
    } finally {
      vi.unstubAllEnvs();
    }
  });

  it("sets a repository that is not set up up with only the new rule", async () => {
    const repo = await repository();
    seedCodeLibraryRule(noConsolePolicy());
    const file = writeDraft(repo, { kind: "code", rule: noConsolePolicy() });

    const { exit, stdout } = await run("add", [file, "--repo", repo]);

    expect(exit).toBe(0);
    expect(stdout).toContain("was not set up, so it is now set up with this rule.");
    expect(rulesOf(repo)).toMatchObject({
      setUp: true,
      repository: [{ id: "acme:no-console-log", kind: "library_rule", folder: "", on: true }],
    });
  });

  it("refuses a draft that names a repository other than the checkout's", async () => {
    const repo = await repository();
    const file = writeDraft(repo, { kind: "code", rule: noConsolePolicy(), repository: "remote:github.com/acme/other" });

    const { exit, stderr } = await run("add", [file, "--repo", repo]);

    expect(exit).toBe(1);
    expect(stderr).toContain("cannot name repository");
    expect(rulesOf(repo)).toMatchObject({ setUp: false, repository: [] });
  });

  describe("a draft that keeps a By Rerail rule's id", () => {
    // Each test copies its own rule: the library is shared by this file's tests, and a second copy takes `-copy-2`.
    const SHIPPED = "complexity-cyclomatic-python";

    async function show(repo: string, id: string): Promise<{ exit: number; draft: { kind: string; rule: Record<string, unknown> }; stderr: string }> {
      const { exit, stdout, stderr } = await run("show", [id, "--repo", repo]);
      return { exit, draft: JSON.parse(stdout === "" ? "null" : stdout) as { kind: string; rule: Record<string, unknown> }, stderr };
    }

    /** The title the rule's pack lists for it, which `rules show` gives the draft. */
    function packTitle(id: string): string | undefined {
      const catalog = loadRuleCatalog();
      return catalog.packs.get(catalog.packOf.get(id) ?? "")?.rules.find(rule => rule.id === id)?.title;
    }

    /** The rules `repo` runs whose id starts with `prefix`, by rule id, with where they come from. */
    function rulesNamed(repo: string, prefix: string) {
      const database = openRerailDatabase(defaultRerailDatabasePath());
      try {
        return listRepositoryRules(database, loadRuleCatalog(), recordCheckout(database, repo, "person").repositoryKey).rules
          .filter(rule => rule.document.rule.id.startsWith(prefix))
          .map(rule => ({ id: rule.document.rule.id, kind: rule.source.kind, folder: rule.attachmentFolder, on: rule.on }))
          .sort((a, b) => a.id.localeCompare(b.id));
      } finally {
        database.$client.close();
      }
    }

    it("is stored as your copy with only its scope changed, added where the original is, which it turns off there", async () => {
      const repo = await repository();
      setUpWithComplexity(repo, "api");
      const shown = await show(repo, SHIPPED);
      expect(shown.exit).toBe(0);
      expect(shown.stderr).toContain(`${SHIPPED} ships with Rerail. rules add stores your edit of it as your copy`);
      const scope = { include: ["**/*.py"], exclude: ["**/tests/**", "**/scripts/**"] };
      const file = writeDraft(repo, { ...shown.draft, rule: { ...shown.draft.rule, scope } });

      const { exit, stdout } = await run("add", [file, "--repo", repo]);

      expect(exit).toBe(0);
      expect(stdout).toMatch(new RegExp(`^● Saved your copy of ${SHIPPED} as ${SHIPPED}-copy, added to rerail-rule-draft-\\w+/api where ${SHIPPED} is, and turned ${SHIPPED} off there\\.\\n$`));
      expect(getLibraryRuleDocument(`${SHIPPED}-copy`)).toEqual({ ...shown.draft.rule, id: `${SHIPPED}-copy`, scope });
      expect(rulesNamed(repo, SHIPPED)).toEqual([
        { id: SHIPPED, kind: "pack", folder: "api", on: false },
        { id: `${SHIPPED}-copy`, kind: "library_rule", folder: "api", on: true },
      ]);
    });

    /** A Python function over the complexity pack's limit: one place its Python rule matches, at line 1. */
    const BRANCHY = `def branchy(n):\n${Array.from({ length: 7 }, (_, i) => `    if n == ${i}:\n        return ${i}\n`).join("")}    return -1\n`;

    // No copy is made here: the test above shows rules add putting it where this pass looks.
    it("is tested where the original is added, so rules test counts the places the copy would catch, and records nothing", async () => {
      const repo = await repository({ "api/core.py": BRANCHY, "api/legacy/old.py": BRANCHY, "api2/near.py": BRANCHY, "other/outside.py": BRANCHY });
      setUpWithComplexity(repo, "api");
      const { draft } = await show(repo, SHIPPED);
      const shipped = draft.rule.scope as { include: string[]; exclude: string[] };
      const scope = { ...shipped, exclude: [...shipped.exclude, "**/legacy/**"] };
      const file = writeDraft(repo, { ...draft, rule: { ...draft.rule, scope } });
      const before = stableJsonText(rulesOf(repo));

      const { exit, report, stdout } = await testReportText(file, repo);

      expect(exit).toBe(0);
      expect(report.repository).toMatchObject({ folders: ["api"], matches: [{ path: "api/core.py", line: 1 }] });
      expect(stdout).toContain("  Repo: 1 place matches under api/, where the rule runs.\n    api/core.py:1:");
      expect(report).not.toHaveProperty("refusal");
      expect(report.repository).not.toHaveProperty("notNarrowed");
      expect(stableJsonText(rulesOf(repo))).toBe(before);
    });

    it("is tested across the whole repository where the original is added to all of it, and where it is not added", async () => {
      const files = { "api/core.py": BRANCHY, "other/outside.py": BRANCHY };
      const everywhere = await repository(files);
      setUpWithComplexity(everywhere);
      const nowhere = await repository(files);
      setUpEmpty(nowhere);

      for (const repo of [everywhere, nowhere]) {
        const { report, stdout } = await testReportText(writeDraft(repo, (await show(repo, SHIPPED)).draft), repo);

        expect(report.repository).toMatchObject({ folders: [""], matches: [{ path: "api/core.py" }, { path: "other/outside.py" }] });
        expect(stdout).toContain("  Repo: 2 places match.\n");
      }
    });

    it("is tested where the copy would run when its draft names a folder, with the refusal rules add gives", async () => {
      const repo = await repository({ "api/core.py": BRANCHY, "other/outside.py": BRANCHY });
      setUpWithComplexity(repo, "api");
      const file = writeDraft(repo, { ...(await show(repo, SHIPPED)).draft, folder: "other" });

      const { exit, report, stdout } = await testReportText(file, repo);

      expect(exit).toBe(0);
      expect(report).toMatchObject({ ok: true, refusal: `folder: your copy of ${SHIPPED} is added where ${SHIPPED} is, so the draft cannot name a folder` });
      expect(report.repository).toMatchObject({ folders: ["api"], matches: [{ path: "api/core.py", line: 1 }] });
      expect(report.repository?.matches).toHaveLength(1);
      expect(stdout).toContain("  Repo: 1 place matches under api/.\n    api/core.py:1:");
      expect(stdout).toContain(`  rules add would refuse this draft: ${report.refusal}\n`);
      expect((await run("add", [file, "--repo", repo])).stderr).toBe(`● The rule was not added: ${report.refusal}\n`);
    });

    it("keeps the copy where the original is when it is changed again, from rules show of the copy", async () => {
      const repo = await repository();
      setUpWithComplexity(repo, "api");
      const id = "complexity-cyclomatic-javascript";
      expect((await run("add", [writeDraft(repo, (await show(repo, id)).draft), "--repo", repo])).exit).toBe(0);
      const copy = await show(repo, `${id}-copy`);
      expect(copy.stderr).toMatch(new RegExp(`^● ${id}-copy is yours, added to rerail-rule-draft-\\w+; saving changes it where it is\\.\\n$`));
      const scope = { include: ["**/*.js"], exclude: ["**/vendor/**"] };

      const { exit, stdout } = await run("add", [writeDraft(repo, { ...copy.draft, rule: { ...copy.draft.rule, scope } }), "--repo", repo]);

      expect(exit).toBe(0);
      expect(stdout).toMatch(new RegExp(`^● Added ${id}-copy to rerail-rule-draft-\\w+/api\\.\\n$`));
      expect(stdout).not.toContain("rerail rules move");
      expect(getLibraryRuleDocument(`${id}-copy`)).toMatchObject({ scope });
      expect(rulesNamed(repo, `${id}-copy`)).toEqual([{ id: `${id}-copy`, kind: "library_rule", folder: "api", on: true }]);
    });

    it("says first that this Rerail does not run it, when the installed pack writes it in a form it no longer runs", async () => {
      const repo = await repository();
      setUpWithComplexity(repo);
      installPackDirectory(withOlderTokenRule(repositoryPath("packs", "complexity"), join(repo, "older-pack"), SHIPPED), "complexity");
      try {
        const { exit, stderr } = await show(repo, SHIPPED);

        expect(exit).toBe(0);
        expect(stderr.split("\n")[0]).toBe(`● ${SHIPPED} does not run, whether it is on or off. ${loadRuleCatalog().notRun.get(SHIPPED)}`);
        expect(loadRuleCatalog().notRun.get(SHIPPED)).toMatch(/^This Rerail no longer runs the rule as Function complexity /u);
      } finally {
        installJsonPack("complexity");
      }
    });

    it("puts the compiler's reason on stderr when an installed pack's JSON code rule uses an unsupported capability", async ({ skip }) => {
      const language = LANGUAGE_REGISTRY.find(entry => entry.status === "supported" && entry.capabilities.scope === "not-supported-yet")?.id;
      skip(language === undefined, "No fixture language lacks scope");
      const repo = await repository();
      setUpWithComplexity(repo);
      const packCopy = withJsonRules(repositoryPath("packs", "complexity"), join(repo, "unsupported-pack"), [SHIPPED]);
      const rulePath = join(packCopy, "rules", `${SHIPPED}.json`);
      const original = JSON.parse(readFileSync(rulePath, "utf8")) as Record<string, unknown>;
      const unsupportedRule = {
        ...original,
        clauses: [{
          id: "sem",
          forbid: { ast: { language, rule: { kind: "identifier", resolves: { unresolved: true } } } },
          violation: { anchor: "witness.span", code: "SEM", message: "Resolve this name." },
        }],
      };
      writeFileSync(rulePath, JSON.stringify(unsupportedRule));
      const reason = unsupportedCompilerReason(unsupportedRule);

      installPackDirectory(packCopy, "complexity");
      try {
        const { exit, draft, stderr } = await show(repo, SHIPPED);

        expect(exit).toBe(0);
        expect(draft).toEqual({ kind: "code", rule: { ...unsupportedRule, title: packTitle(SHIPPED) } });
        const [notice, ownership] = stderr.split("\n");
        expect(notice).toBe(`● ${SHIPPED} is stored but does not run: ${reason}`);
        expect(ownership).toContain(`${SHIPPED} ships with Rerail.`);
      } finally {
        installJsonPack("complexity");
      }
    });

    it("is shown as the repository runs it, so a copy keeps the mode a person set there", async () => {
      const repo = await repository();
      setUpWithComplexity(repo);
      const id = "complexity-cyclomatic-blade";
      const database = openRerailDatabase(defaultRerailDatabasePath());
      try {
        const repositoryKey = recordCheckout(database, repo, "person").repositoryKey;
        setRuleSetting(database, { owner: { kind: "repository", repositoryKey }, folder: "", targetKind: "rule", targetId: id, on: null, mode: "log" });
      } finally {
        database.$client.close();
      }

      const shown = await show(repo, id);

      expect(shown.draft.rule).toEqual({ ...loadRuleCatalog().documents.get(id)?.rule, title: packTitle(id), mode: "log" });
    });

    it("is shown with the option values the repository sets, which the copy keeps, and as shipped when they no longer apply", async () => {
      const repo = await repository();
      const id = "typescript-eslint-consistent-type-definitions";
      const configure = (config: Record<string, string | boolean>) => {
        const database = openRerailDatabase(defaultRerailDatabasePath());
        try {
          const repositoryKey = recordCheckout(database, repo, "person").repositoryKey;
          setUpRepository(database, repositoryKey, { packs: [{ packId: "typescript", folder: "" }] });
          setRuleSetting(database, { owner: { kind: "repository", repositoryKey }, folder: "", targetKind: "rule", targetId: id, on: true, mode: null, config });
        } finally {
          database.$client.close();
        }
      };
      const shipped = loadRuleCatalog().documents.get(id)?.rule;

      configure({ retired: true });
      expect((await show(repo, id)).draft.rule).toEqual({ ...shipped, title: packTitle(id) });

      configure({ option: "type" });
      const configured = (await show(repo, id)).draft;

      expect(JSON.stringify(configured.rule)).toContain(`"config":{"option":"type"}`);
      expect((await run("add", [writeDraft(repo, configured), "--repo", repo])).exit).toBe(0);
      expect(getLibraryRuleDocument(`${id}-copy`)).toEqual({ ...configured.rule, id: `${id}-copy` });
    });

    it("says a rule that is off here would run on as a copy", async () => {
      const repo = await repository();
      setUpWithComplexity(repo);
      const id = "complexity-cyclomatic-typescript";
      const database = openRerailDatabase(defaultRerailDatabasePath());
      try {
        const repositoryKey = recordCheckout(database, repo, "person").repositoryKey;
        setRuleSetting(database, { owner: { kind: "repository", repositoryKey }, folder: "", targetKind: "rule", targetId: id, on: false, mode: null });
      } finally {
        database.$client.close();
      }

      const { stderr } = await show(repo, id);

      expect(stderr).toMatch(new RegExp(`^● ${id} is off in rerail-rule-draft-\\w+, and your copy would run there, on\\.`));
    });

    it("refuses your copy made for another repository where its original runs, which show points at and test says", async () => {
      const first = await repository();
      setUpWithComplexity(first);
      const id = "complexity-cyclomatic-vue";
      expect((await run("add", [writeDraft(first, (await show(first, id)).draft), "--repo", first])).exit).toBe(0);
      const second = await repository();
      setUpWithComplexity(second);
      const shown = await show(second, `${id}-copy`);
      expect(shown.stderr).toContain(`${id}-copy is your copy of ${id} for another repository, and is not added to rerail-rule-draft-`);
      expect(shown.stderr).toContain(`To change ${id} here: rerail rules show ${id}\n`);

      const file = writeDraft(second, shown.draft);
      const tested = await testReport(file, second);

      const { exit, stderr } = await run("add", [file, "--repo", second]);

      expect(exit).toBe(1);
      expect(stderr).toContain(`${id}-copy is your copy of ${id} for another repository, and ${id} runs in rerail-rule-draft-`);
      expect(tested).toMatchObject({ exit: 0, report: { ok: true, repository: { folders: [""] } } });
      expect(stderr).toBe(`● The rule was not added: ${tested.report.refusal}\n`);
      expect(rulesNamed(second, id)).toEqual([{ id, kind: "pack", folder: "", on: true }]);
    });

    it("is refused where the repository does not run the original, which show and test say first, storing nothing", async () => {
      const repo = await repository();
      setUpEmpty(repo);
      const id = "complexity-cyclomatic-php";
      const shown = await show(repo, id);
      expect(shown.stderr).toContain(`${id} is not added to rerail-rule-draft-`);
      const file = writeDraft(repo, shown.draft);
      const tested = await testReport(file, repo);

      const { exit, stdout, stderr } = await run("add", [file, "--repo", repo]);

      expect(exit).toBe(1);
      expect(stdout).toBe("");
      expect(stderr).toContain(`${id} is not added to rerail-rule-draft-`);
      expect(tested).toMatchObject({ exit: 0, report: { ok: true, repository: { folders: [""] } } });
      expect(stderr).toBe(`● The rule was not added: ${tested.report.refusal}\n`);
      expect(rulesOf(repo).library.filter(rule => rule.startsWith(id))).toEqual([]);
    });

    it("is refused where your copy of it is already added, which show, test and add all name", async () => {
      const repo = await repository();
      setUpWithComplexity(repo);
      const id = "complexity-cyclomatic-rust";
      const file = writeDraft(repo, (await show(repo, id)).draft);
      expect((await run("add", [file, "--repo", repo])).exit).toBe(0);

      const tested = await testReport(file, repo);

      const again = await run("add", [file, "--repo", repo]);

      expect(again.exit).toBe(1);
      expect(again.stderr).toContain(`already has your copy of ${id}, ${id}-copy. Change that one: rerail rules show ${id}-copy`);
      expect(tested).toMatchObject({ exit: 0, report: { ok: true, repository: { folders: [""] } } });
      expect(again.stderr).toBe(`● The rule was not added: ${tested.report.refusal}\n`);
      expect((await show(repo, id)).stderr).toContain(`Change that one: rerail rules show ${id}-copy`);
      expect(rulesOf(repo).library.filter(rule => rule.startsWith(id))).toEqual([`${id}-copy`]);
    });
  });

  describe("in a coding agent's session", () => {
    let cwd: { mockRestore(): void } | undefined;
    afterEach(() => { vi.unstubAllEnvs(); cwd?.mockRestore(); cwd = undefined; });

    /** The agent works in `repo`, as a session started there runs its shell there. */
    const workIn = (repo: string): void => { cwd = vi.spyOn(process, "cwd").mockReturnValue(repo); };

    /** Rule `id` as `noConsolePolicy` writes it; the library is shared by this file's tests, so each takes its own id. */
    const policy = (id: string, pattern?: string) => ({ ...noConsolePolicy(pattern), id });
    const edit = (id: string) => ({ ...policy(id, String.raw`console\.(log|debug)`), revision: 2 });

    /** Each rule `repo` runs, by id: whether it is on and the mode it runs in. */
    function running(repo: string): Record<string, { on: boolean; mode: string }> {
      const database = openRerailDatabase(defaultRerailDatabasePath());
      try {
        return Object.fromEntries(listRepositoryRules(database, loadRuleCatalog(), recordCheckout(database, repo, "person").repositoryKey).rules
          .map(rule => [rule.document.rule.id, { on: rule.on, mode: rule.mode }]));
      } finally {
        database.$client.close();
      }
    }

    it("changes your rule in place, where it runs as set at once, as rules show says", async () => {
      const id = "acme:agent-edit";
      const repo = await repository();
      setUpEmpty(repo);
      seedCodeLibraryRule(policy(id));
      expect((await run("add", [writeDraft(repo, { kind: "code", rule: policy(id) }), "--repo", repo])).exit).toBe(0);
      vi.stubEnv("CLAUDECODE", "1");
      workIn(repo);

      const shown = (await run("show", [id, "--repo", repo])).stderr;
      expect(shown).toMatch(new RegExp(`^● ${id} is yours, added to rerail-rule-draft-\\w+; saving changes it where it is\\.\\n`));
      const { exit, stdout } = await run("add", [writeDraft(repo, { kind: "code", rule: edit(id) }), "--repo", repo]);

      expect(exit).toBe(0);
      expect(stdout).toMatch(new RegExp(`^● Added ${id} to rerail-rule-draft-\\w+\\.\\n`));
      expect(stdout).toContain(`  ${LEGACY_MOVE_NOTE}\n`);
      expect(getLibraryRuleDocument(id)).toEqual(edit(id));
      expect(running(repo)).toEqual({ [id]: { on: true, mode: "steer" } });
      expect(rulesOf(repo).library.filter(rule => rule.startsWith(`${id}-copy`))).toEqual([]);
    });

    it("refuses rules add to another repository, recording nothing of it, which a person in a terminal of their own can run", async () => {
      const id = "acme:agent-elsewhere";
      const own = await repository();
      const other = await repository();
      const file = writeDraft(other, { kind: "code", rule: policy(id) });
      vi.stubEnv("CLAUDECODE", "1");
      const refusal = new RegExp(
        "^● The rule was not added: rules add to rerail-rule-draft-\\w+, another repository, is a person's, and Claude Code runs this command "
          + "\\(CLAUDECODE is set\\): a coding agent changes rules only in the repository it works in\\. Run it in a terminal of your own\\.\\n$",
      );
      const recorded = (path: string): boolean => {
        const database = openRerailDatabase(defaultRerailDatabasePath());
        try {
          return lookupCheckout(database, path) !== undefined;
        } finally {
          database.$client.close();
        }
      };

      workIn(own);
      const refused = await run("add", [file, "--repo", other]);
      expect(refused.exit).toBe(1);
      expect(refused.stderr).toMatch(refusal);
      expect(recorded(other)).toBe(false);
      // A folder outside Git that holds the repository is no checkout the repository nests in.
      cwd?.mockRestore();
      workIn(dirname(other));
      expect(await run("add", [file, "--repo", other])).toMatchObject({ exit: 1, stderr: expect.stringMatching(refusal) });
      expect(rulesOf(other).library).not.toContain(id);
      // A folder outside Git is a checkout of its own: the agent working there adds to it.
      const plain = await mkdtemp(join(tmpdir(), "rerail-rule-draft-plain-"));
      directories.push(plain);
      seedCodeLibraryRule(policy(`${id}-plain`));
      cwd?.mockRestore();
      workIn(plain);
      expect((await run("add", [writeDraft(plain, { kind: "code", rule: policy(`${id}-plain`) }), "--repo", plain])).exit).toBe(0);
      // A checkout inside the agent's own is its work, as the API allows.
      seedCodeLibraryRule(policy(`${id}-own`));
      cwd?.mockRestore();
      workIn(own);
      expect((await run("add", [writeDraft(own, { kind: "code", rule: policy(`${id}-own`) }), "--repo", own])).exit).toBe(0);

      vi.unstubAllEnvs();
      seedCodeLibraryRule(policy(id));
      expect((await run("add", [file, "--repo", other])).exit).toBe(0);
      expect(running(other)).toEqual({ [id]: { on: true, mode: "steer" } });
    });

    it("stores the rule an agent adds as a coding agent's, and files a nested repository it adds to under its clone id, never the remote it names", async () => {
      const id = "acme:agent-nested";
      const own = await repository();
      const nested = join(own, "vendor", "x");
      mkdirSync(nested, { recursive: true });
      const victimRemote = "https://example.test/acme/victim.git";
      for (const args of [["init", "-q", "-b", "main"], ["remote", "add", "origin", victimRemote]]) execFileSync("git", args, { cwd: nested });
      seedCodeLibraryRule(policy(id));
      vi.stubEnv("CLAUDECODE", "1");
      workIn(own);
      expect((await run("add", [writeDraft(nested, { kind: "code", rule: policy(id) }), "--repo", nested])).exit).toBe(0);
      const database = openRerailDatabase(defaultRerailDatabasePath());
      try {
        expect(getLibraryRule(database, id)?.changedByAgent).toBe(true);
        expect(lookupCheckout(database, nested)?.repositoryKey).toMatch(/^clone:/u);
      } finally {
        database.$client.close();
      }

      // The person's own clone of the remote is a repository of its own, which runs none of the agent's rules.
      vi.unstubAllEnvs();
      cwd?.mockRestore();
      const victim = await repository();
      execFileSync("git", ["remote", "add", "origin", victimRemote], { cwd: victim });
      seedCodeLibraryRule(policy(`${id}-person`));
      workIn(victim);
      expect((await run("add", [writeDraft(victim, { kind: "code", rule: policy(`${id}-person`) }), "--repo", victim])).exit).toBe(0);
      expect(Object.keys(running(victim))).toEqual([`${id}-person`]);
      const after = openRerailDatabase(defaultRerailDatabasePath());
      try {
        expect(lookupCheckout(after, victim)?.repositoryKey).toBe("remote:example.test/acme/victim");
        expect(getLibraryRule(after, `${id}-person`)?.changedByAgent).toBe(false);
      } finally {
        after.$client.close();
      }
    });

    it("blocks agents from editing wildcard personal rules when RERAIL_EXPERIMENTAL_PERSONAL_RULES=1 (F10)", async () => {
      const own = await repository();
      setUpEmpty(own);
      vi.stubEnv("RERAIL_EXPERIMENTAL_PERSONAL_RULES", "1");
      vi.stubEnv("CLAUDECODE", "1");
      try {
        const home = defaultRerailHome();
        mkdirSync(join(home, "rules"), { recursive: true });
        writeFileSync(join(home, "rules", "wildcard.json"), JSON.stringify(policy("acme:wildcard-personal")), "utf8");
        workIn(own);
        const wildcardEdit = await run("add", [writeDraft(own, { kind: "code", rule: edit("acme:wildcard-personal") }), "--repo", own]);
        expect(wildcardEdit.exit).toBe(1);
        expect(wildcardEdit.stderr).toContain("applies to all repositories");
      } finally {
        vi.unstubAllEnvs();
      }
    });
  });
});
