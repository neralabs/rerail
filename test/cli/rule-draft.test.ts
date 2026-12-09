import { execFileSync } from "node:child_process";
import { eq } from "drizzle-orm";
import { chmodSync, mkdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { mkdtemp } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeAll, describe, expect, it, vi } from "vitest";
import {
  getLibraryRule,
  loadRuleCatalog,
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
  LANGUAGE_REGISTRY,
  loadNativeBinding,
} from "../../src/engine/index.js";
import { runRuleDraftCommand, type RuleDraftReport } from "../../src/cli/rule-draft.js";
import { BLOCK_STEERS_NOTE } from "../../src/engine/index.js";
import { installJsonPack, installPackDirectory, thirdPartyPack, uninstallPack, withOlderTokenRule } from "../support/installed-packs.js";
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

// The native binding fixes language support at build time. Pick from the registry so adding support for one
// language does not break the CLI cases, and exercise two capabilities while both are still unsupported.
function unsupportedFeature(capability: "scope" | "value") {
  const language = LANGUAGE_REGISTRY.find(entry => entry.status === "supported" && entry.capabilities[capability] === "not-supported-yet")?.id;
  if (language === undefined) return undefined;
  const matcher = capability === "scope" ? { kind: "identifier", resolves: { unresolved: true } } : { kind: "identifier", value: { eq: 1 } };
  return { language, matcher };
}

const unsupported = unsupportedFeature("value") ?? unsupportedFeature("scope");

function unsupportedRule(id: string, feature: NonNullable<typeof unsupported>) {
  return {
    format: "rerail.policy/v1", id, revision: 1, mode: "steer", title: "Check identifiers",
    scope: { include: ["**/*"], exclude: [] },
    clauses: [{
      id: "sem",
      forbid: { ast: { language: feature.language, rule: feature.matcher } },
      violation: { anchor: "witness.span", code: "SEM", message: "Check this identifier." },
    }],
  };
}

function relationalRule(id: string) {
  return {
    format: "rerail.policy/v1", id, revision: 1, mode: "steer", title: "Check Java calls",
    scope: { include: ["**/*.java"], exclude: [] },
    clauses: [{
      id: "java-calls",
      relational: {
        inputs: { ast: { evidence: { as: "file", query: {
          ast: { language: "java", rule: { kind: "method_invocation", has: {
            kind: "identifier", resolves: { global: ["System"] },
          } } },
        }, project: { path: "file.path" } } } },
        query: "SELECT __path path,__start start_byte,__end end_byte FROM ast",
        key: ["path"],
      },
      violation: { anchor: "witness.span", code: "JAVA_CALL", message: "Check this call." },
    }],
  };
}

function compilerInactiveReason(document: unknown): string {
  const capabilities = readFileSync(repositoryPath("native", "src", "code_rule_dsl", "capabilities.json"), "utf8");
  const { CodeRuleDslRuntime } = loadNativeBinding();
  try {
    CodeRuleDslRuntime.compile(JSON.stringify(document), "json", capabilities);
  } catch (error) {
    if (!(error instanceof Error)) throw error;
    return error.message.replace(/^language-not-supported: /, "");
  }
  throw new Error("Expected the fixture to use a feature the compiler does not support");
}

function expectStoredButInactive(text: string, ruleId: string, reason: string): void {
  const words = text.replace(/\s+/g, " ");
  expect(/(\S+) is stored but does not run\b/.exec(words)?.[1]).toBe(ruleId);
  expect(words).toContain(reason.replace(/\s+/g, " "));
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
function getLibraryRuleDocument(id: string): unknown {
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

  it.for(["scope", "value"] as const)("reports an unsupported %s feature as untested, not invalid", async (capability, { skip }) => {
    const feature = unsupportedFeature(capability);
    if (feature === undefined) return skip(`every language supports or refuses ${capability}`);
    const repo = await repository();
    const rule = unsupportedRule("local:sem", feature);
    const file = writeDraft(repo, { kind: "code", rule, cases: {
      caught: [{ path: "example.txt", content: "1" }],
      passed: [{ path: "example.txt", content: "2" }],
    } });
    const reason = compilerInactiveReason(rule);

    const { exit, report } = await testReport(file, repo);
    const text = await run("test", [file, "--repo", repo]);

    expect(text.exit).toBe(1);
    expect(text.stdout).not.toMatch(/the rule is (?:not )?valid\b/i);
    expect(text.stdout).toContain("no tests ran");
    expect(text.stdout).toContain(reason);
    expect(exit).toBe(1);
    expect(report).toMatchObject({
      ok: false, valid: null, cases: [], repository: null,
      inactive: { code: "language-not-supported", reason },
    });
  });

  it("does not certify a draft when an unsupported Java clause precedes a malformed regex", async ({ skip }) => {
    if (LANGUAGE_REGISTRY.find(entry => entry.id === "java")?.capabilities.scope !== "not-supported-yet") {
      return skip("Java scope is no longer unsupported");
    }
    const repo = await repository();
    const rule = noConsolePolicy("(");
    const javaClause = {
      id: "java-resolves",
      forbid: { ast: { language: "java", rule: { kind: "method_invocation", has: {
        kind: "identifier", resolves: { global: ["System"] },
      } } } },
      violation: { anchor: "witness.span", code: "JAVA_CALL", message: "Check this call." },
    };
    const file = writeDraft(repo, { kind: "code", rule: { ...rule, clauses: [javaClause, ...rule.clauses] } });
    const { exit, report, stdout } = await testReportText(file, repo);

    expect(exit).toBe(1);
    expect(report).toMatchObject({ ok: false, valid: null, cases: [], repository: null,
      inactive: { code: "language-not-supported", reason: expect.stringContaining("resolves") } });
    expect(stdout).toContain("no tests ran");
    expect(stdout).toContain("resolves");
    expect(stdout).not.toMatch(/the rule is (?:not )?valid\b/i);

    const reversed = writeDraft(repo, { kind: "code", rule: { ...rule, clauses: [...rule.clauses, javaClause] } });
    const invalid = await testReport(reversed, repo);
    expect(invalid.exit).toBe(1);
    expect(invalid.report).toMatchObject({ ok: false, valid: false, error: expect.stringContaining("no-console-log") });
  });

  it("reports a malformed regex quoting the unsupported-language code as invalid", async () => {
    const repo = await repository();
    const pattern = "(language-not-supported: unclosed";
    const rule = noConsolePolicy(pattern);
    const file = writeDraft(repo, { kind: "code", rule });
    const { exit, report } = await testReport(file, repo);

    expect(exit).toBe(1);
    expect(report).toMatchObject({ ok: false, valid: false, cases: [], repository: null });
    expect(report.error).toContain(rule.id);
    expect(report.error).toContain(pattern);
    expect(report.error).toContain("unclosed group");
    expect(report).not.toHaveProperty("inactive");
    const text = await run("test", [file, "--repo", repo]);
    expect(text.exit).toBe(1);
    expect(text.stdout).toContain("The rule is not valid");
    expect(text.stdout).toContain(rule.id);
    expect(text.stdout).toContain(pattern);
    expect(text.stdout).toContain("unclosed group");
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
    expect(report).toMatchObject({ ok: false, valid: false });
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
  });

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

  it("reports a .rerail path that is not there, with --json too, as no pass", async () => {
    const repo = await repository();
    const file = join(repo, "nonexist.rerail");

    const { exit, report } = await testReport(file, repo);
    const text = await run("test", [file, "--repo", repo]);

    expect(exit).toBe(1);
    expect(report).toMatchObject({ ok: false, valid: false, repository: null });
    // In the words rules add gives a file it cannot read.
    expect(report.error).toContain(`${file} cannot be read: `);
    expect(text.stdout).toContain(`● The rule is not valid: ${file} cannot be read: `);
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

describe("inactive rules", () => {
  describe("a relational input named ast", () => {
    withExperiments("RELATIONAL_RULES");

    it.for(["add", "show"] as const)("rules %s reports its unsupported query", async (action, { skip }) => {
      const java = LANGUAGE_REGISTRY.find(entry => entry.id === "java");
      if (java?.capabilities.scope !== "not-supported-yet") return skip("Java scope is no longer pending");
      const repo = await repository();
      const rule = relationalRule(`local:relational-${action}`);
      const draft = { kind: "code", rule };
      const reason = compilerInactiveReason(rule);
      const added = await run("add", [writeDraft(repo, draft), "--repo", repo]);
      expect(added.exit).toBe(0);
      if (action === "add") {
        expectStoredButInactive(added.stdout, rule.id, reason);
      } else {
        const shown = await run("show", [rule.id, "--repo", repo]);
        expect(shown.exit).toBe(0);
        expect(JSON.parse(shown.stdout)).toEqual(draft);
        expectStoredButInactive(shown.stderr, rule.id, reason);
      }
    });
  });

  it("reports that rules add stored a rule with an unsupported feature", async ({ skip }) => {
    if (unsupported === undefined) return skip("no unsupported scope or value feature");
    const repo = await repository();
    const rule = unsupportedRule("local:sem", unsupported);
    const file = writeDraft(repo, { kind: "code", rule });

    const { exit, stdout } = await run("add", [file, "--repo", repo]);

    expect(exit).toBe(0);
    expect(stdout).toContain("Added local:sem");
    expectStoredButInactive(stdout, rule.id, compilerInactiveReason(rule));
  });

  it("shows the stored rule's inactive reason without changing the draft on stdout", async ({ skip }) => {
    if (unsupported === undefined) return skip("no unsupported scope or value feature");
    const repo = await repository();
    const rule = unsupportedRule("local:sem-show", unsupported);
    const file = writeDraft(repo, { kind: "code", rule });
    expect((await run("add", [file, "--repo", repo])).exit).toBe(0);

    const { exit, stdout, stderr } = await run("show", [rule.id, "--repo", repo]);

    expect(exit).toBe(0);
    expect(JSON.parse(stdout)).toEqual({ kind: "code", rule });
    expectStoredButInactive(stderr, rule.id, compilerInactiveReason(rule));
  });

  it("shows why a checkout's own stored JSON rule cannot run yet", async ({ skip }) => {
    if (unsupported === undefined) return skip("no unsupported scope or value feature");
    const rule = unsupportedRule("local:sem-checkout", unsupported);
    const repo = await repository({ ".rerail/rules/sem.json": JSON.stringify(rule) });

    const { exit, stderr } = await run("show", [rule.id, "--repo", repo]);

    expect(exit).toBe(0);
    expectStoredButInactive(stderr, rule.id, compilerInactiveReason(rule));
  });

  it("shows a stored code rule but reports its status is unknown when the engine cannot load", async () => {
    const repo = await repository();
    const rule = { ...noConsolePolicy(), id: "local:engine-unavailable" };
    const draft = { kind: "code", rule };
    expect((await run("add", [writeDraft(repo, draft), "--repo", repo])).exit).toBe(0);

    const enginePath = process.env.RERAIL_ENGINE_PATH;
    vi.stubEnv("RERAIL_ENGINE_PATH", join(repo, "not-installed.node"));
    try {
      const { exit, stdout, stderr } = await run("show", [rule.id, "--repo", repo]);
      expect(exit).toBe(0);
      expect(JSON.parse(stdout)).toEqual(draft);
      expect(stderr).toMatch(/local:engine-unavailable.*could not tell whether.*runs/i);
      expect(stderr).not.toMatch(/stored.*does not run/);
    } finally {
      vi.stubEnv("RERAIL_ENGINE_PATH", enginePath);
    }
  });

  it("says daemon conversation settings are unknown when no daemon answers", async () => {
    const repo = await repository();
    const rule = {
      id: "local:ask-before-delete", title: "Ask before deleting files", mode: "steer",
      match: { field: "input.command", regex: "^rm " },
      sample: { source: "tool:Bash", boundary: "tool-call" },
      action: { content: "Check before deleting files." }, repeat: { mode: "always" },
    };
    const file = writeDraft(repo, { kind: "conversation", rule });
    expect((await run("add", [file, "--repo", repo])).exit).toBe(0);

    const { exit, stderr } = await run("show", [rule.id, "--repo", repo]);

    expect(exit).toBe(0);
    expect(stderr).toMatch(/could not tell whether the daemon runs conversation rules/i);
    expect(stderr).not.toMatch(/stored.*does not run/);
  });
});

describe("rerail rules add", () => {
  it("stores the rule in the library and adds it, on, to the whole of a set-up repository", async () => {
    const repo = await repository();
    setUpEmpty(repo);
    const file = writeDraft(repo, {
      kind: "code",
      rule: noConsolePolicy(),
      cases: { caught: [{ path: "src/a.ts", content: "console.log(1);\n" }], passed: [] },
    });

    const { exit, stdout } = await run("add", [file, "--repo", repo]);

    expect(exit).toBe(0);
    expect(stdout).toMatch(/^● Added acme:no-console-log to rerail-rule-draft-\w+\.\n$/);
    const after = rulesOf(repo);
    expect(after.library).toContain("acme:no-console-log");
    expect(after).toMatchObject({
      setUp: true,
      repository: [{ id: "acme:no-console-log", kind: "library_rule", folder: "", on: true }],
    });
  });

  it("keeps a Rerail home a person made with mkdir private, as a daemon start keeps it", async ({ skip }) => {
    skip(!POSIX_MODES, NO_POSIX_MODES);
    const repo = await repository();
    const file = writeDraft(repo, { kind: "code", rule: noConsolePolicy() });
    const root = await mkdtemp(join(tmpdir(), "rerail-rule-draft-home-"));
    directories.push(root);
    const home = join(root, "home");
    mkdirSync(home);
    chmodSync(home, 0o755);
    vi.stubEnv("RERAIL_HOME", home);
    try {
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
    expect((await run("add", [writeDraft(repo, { kind: "code", rule, folder: "web" }), "--repo", repo])).exit).toBe(0);

    expect((await run("add", [writeDraft(repo, { kind: "code", rule }), "--repo", repo])).stdout).toContain("/web.\n");
    expect(rulesOf(repo).repository.map(added => added.folder)).toEqual(["web"]);

    const widened = await run("add", [writeDraft(repo, { kind: "code", rule, folder: "" }), "--repo", repo]);

    expect(widened.stdout).toMatch(/^● Added acme:no-console-widen to rerail-rule-draft-\w+\.\n/);
    expect(rulesOf(repo).repository.map(added => added.folder)).toEqual(["", "web"]);
  });

  it("shows your rule with where saving changes it: this repository, and the others that add it", async () => {
    const first = await repository();
    const second = await repository();
    const rule = { ...noConsolePolicy(), id: "acme:no-console-shared" };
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
    const file = writeDraft(repo, { kind: "code", rule: { ...noConsolePolicy(), id: "acme:no-console-block", mode: "block" } });

    const { exit, stdout } = await run("add", [file, "--repo", repo]);

    expect(exit).toBe(0);
    expect(stdout).toContain(BLOCK_STEERS_NOTE);
    expect(getLibraryRuleMode("acme:no-console-block")).toBe("block");

    const steering = writeDraft(repo, { kind: "code", rule: { ...noConsolePolicy(), id: "acme:no-console-steer" } });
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

  it("sets a repository that is not set up up with only the new rule", async () => {
    const repo = await repository();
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

    /** `repo` set up with the complexity pack at `folder`. */
    function setUpWithComplexity(repo: string, folder = ""): void {
      const database = openRerailDatabase(defaultRerailDatabasePath());
      try {
        setUpRepository(database, recordCheckout(database, repo, "person").repositoryKey, { packs: [{ packId: "complexity", folder }] });
      } finally {
        database.$client.close();
      }
    }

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
      expect(stdout).toMatch(new RegExp(`^● Added ${id}-copy to rerail-rule-draft-\\w+/api\\.\\n`));
      expect(getLibraryRuleDocument(`${id}-copy`)).toMatchObject({ scope });
      expect(rulesNamed(repo, `${id}-copy`)).toEqual([{ id: `${id}-copy`, kind: "library_rule", folder: "api", on: true }]);
    });

    it("names the entire ID of an inactive copy when the first copy ID is taken", async ({ skip }) => {
      if (unsupported === undefined) return skip("no unsupported scope or value feature");
      const repo = await repository();
      const home = join(repo, "home");
      const previousHome = process.env.RERAIL_HOME;
      vi.stubEnv("RERAIL_HOME", home);
      try {
        installJsonPack("complexity", [SHIPPED], home);
        const firstRepo = await repository();
        setUpWithComplexity(firstRepo);
        setUpWithComplexity(repo);
        const first = await show(firstRepo, SHIPPED);
        expect((await run("add", [writeDraft(firstRepo, first.draft), "--repo", firstRepo])).exit).toBe(0);
        const before = rulesOf(repo).library;
        expect(before).toContain(`${SHIPPED}-copy`);

        const rule = unsupportedRule(SHIPPED, unsupported);
        const { exit, stdout } = await run("add", [writeDraft(repo, { kind: "code", rule }), "--repo", repo]);

        expect(exit).toBe(0);
        const newIds = rulesOf(repo).library.filter(id => !before.includes(id));
        const [assignedId] = newIds;
        if (newIds.length !== 1 || assignedId === undefined) throw new Error(`Expected one new library rule: ${newIds.join(", ")}`);
        expectStoredButInactive(stdout, assignedId, compilerInactiveReason({ ...rule, id: assignedId }));
      } finally {
        vi.stubEnv("RERAIL_HOME", previousHome);
      }
    });

    it("says first why a stored pack rule no longer runs", async () => {
      const repo = await repository();
      setUpWithComplexity(repo);
      installPackDirectory(withOlderTokenRule(repositoryPath("packs", "complexity"), join(repo, "older-pack"), SHIPPED), "complexity");
      try {
        const { exit, stderr } = await show(repo, SHIPPED);

        expect(exit).toBe(0);
        const reason = loadRuleCatalog().notRun.get(SHIPPED);
        if (reason === undefined) throw new Error("The older pack must supply its reason for not running");
        expect(stderr.split("\n")[0]).toMatch(/stored.*does not run/);
        expectStoredButInactive(stderr, SHIPPED, reason);
      } finally {
        installJsonPack("complexity");
      }
    });

    it("shows the inactive reason for the configured draft when the pack default can run", async ({ skip }) => {
      if (unsupported === undefined) return skip("no unsupported scope or value feature");
      const repo = await repository();
      const pack = "configured-matcher";
      const name = `rerail-pack-${pack}`;
      const id = `${pack}-assert-used`;
      const directory = thirdPartyPack(repo, name, pack);
      const rule = unsupportedRule(id, unsupported);
      const structural = { kind: "identifier" };
      const [clause] = rule.clauses;
      writeFileSync(join(directory, "rules", `${id}.json`), JSON.stringify({ ...rule, clauses: [
        { id: "options", define: { options: { matcher: { type: "string", default: "structural" } } } },
        { ...clause, forbid: { ast: { language: unsupported.language, rule: {
          $option: "matcher", cases: { semantic: unsupported.matcher }, default: structural,
        } } } },
      ] }));
      installPackDirectory(directory, name);
      try {
        const shipped = await show(repo, id);
        expect(shipped.exit).toBe(0);
        expect(shipped.draft.rule.clauses).toMatchObject([{}, { forbid: { ast: { rule: structural } } }]);
        expect(shipped.stderr).not.toMatch(/stored.*does not run/);

        const database = openRerailDatabase(defaultRerailDatabasePath());
        try {
          const repositoryKey = recordCheckout(database, repo, "person").repositoryKey;
          setUpRepository(database, repositoryKey, { packs: [{ packId: pack, folder: "" }] });
          setRuleSetting(database, { owner: { kind: "repository", repositoryKey }, folder: "", targetKind: "rule", targetId: id,
            on: true, mode: null, config: { matcher: "semantic" } });
        } finally {
          database.$client.close();
        }
        const configured = await show(repo, id);
        expect(configured.exit).toBe(0);
        expect(configured.draft.rule.clauses).toMatchObject([{}, { forbid: { ast: { rule: unsupported.matcher } } }]);
        expectStoredButInactive(configured.stderr, id, compilerInactiveReason(configured.draft.rule));
      } finally {
        uninstallPack(name);
      }
    });

    it("shows the pack default and names the saved option that prevents the rule from running", async () => {
      const repo = await repository();
      const pack = "retired-option";
      const name = `rerail-pack-${pack}`;
      const id = `${pack}-assert-used`;
      const older = thirdPartyPack(repo, name, pack);
      const updated = thirdPartyPack(repo, name, pack, "2.0.0");
      const rule = { ...noConsolePolicy(), id };
      writeFileSync(join(older, "rules", `${id}.json`), JSON.stringify({ ...rule, clauses: [
        { id: "options", define: { options: { retired: { type: "boolean", default: false } } } }, ...rule.clauses,
      ] }));
      writeFileSync(join(updated, "rules", `${id}.json`), JSON.stringify(rule));
      installPackDirectory(older, name);
      try {
        const database = openRerailDatabase(defaultRerailDatabasePath());
        try {
          const repositoryKey = recordCheckout(database, repo, "person").repositoryKey;
          setUpRepository(database, repositoryKey, { packs: [{ packId: pack, folder: "" }] });
          setRuleSetting(database, { owner: { kind: "repository", repositoryKey }, folder: "", targetKind: "rule", targetId: id,
            on: true, mode: null, config: { retired: true } });
        } finally {
          database.$client.close();
        }
        const before = await show(repo, id);
        expect(before.exit).toBe(0);
        expect(before.draft.rule).toMatchObject({ clauses: [{ define: { config: { retired: true } } }, ...rule.clauses] });
        expect(before.stderr).not.toMatch(/stored.*does not run/);
        installPackDirectory(updated, name);

        const shown = await show(repo, id);
        expect(shown.exit).toBe(0);
        expect(shown.draft.rule).toMatchObject(rule);
        expectStoredButInactive(shown.stderr, id, "`retired` is not an option this document declares");
      } finally {
        uninstallPack(name);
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
      expect((await run("add", [writeDraft(repo, { kind: "code", rule: policy(id) }), "--repo", repo])).exit).toBe(0);
      vi.stubEnv("CLAUDECODE", "1");
      workIn(repo);

      const shown = (await run("show", [id, "--repo", repo])).stderr;
      expect(shown).toMatch(new RegExp(`^● ${id} is yours, added to rerail-rule-draft-\\w+; saving changes it where it is\\.\\n`));
      const { exit, stdout } = await run("add", [writeDraft(repo, { kind: "code", rule: edit(id) }), "--repo", repo]);

      expect(exit).toBe(0);
      expect(stdout).toMatch(new RegExp(`^● Added ${id} to rerail-rule-draft-\\w+\\.\\n$`));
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
      cwd?.mockRestore();
      workIn(plain);
      expect((await run("add", [writeDraft(plain, { kind: "code", rule: policy(`${id}-plain`) }), "--repo", plain])).exit).toBe(0);
      // A checkout inside the agent's own is its work, as the API allows.
      cwd?.mockRestore();
      workIn(own);
      expect((await run("add", [writeDraft(own, { kind: "code", rule: policy(`${id}-own`) }), "--repo", own])).exit).toBe(0);

      vi.unstubAllEnvs();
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
  });
});
