/**
 * Decision 0721, through the fixture packs `rr-tool-calls` and `rr-parts`: a pack's `.rerail` rule that reads the coding
 * agent's tool calls is a conversation rule, run at each call a session makes; and a rule written as several
 * `.rerail` documents of one id (`document` and `parts` in pack.json) is one rule, whose findings in every language
 * are its own. Both through the catalog, the checkout's rules, the runner and checks 1 to 5.
 */
import { execFileSync } from "node:child_process";
import { cpSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, join, resolve } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { validatePack, type PackCheckName, type PackValidation } from "../../../../conformance/pack-validation.js";
import { configureBundledCodeRule } from "../../../../src/engine/catalog/rule-config.js";
import { readRuleCatalog } from "../../../../src/engine/catalog/rule-catalog.js";
import { setRuleSetting } from "../../../../src/engine/catalog/rule-configuration.js";
import { rulePackFileSchema } from "../../../../src/engine/catalog/rule-packs.js";
import type { RepositoryKey } from "../../../../src/engine/catalog/repository-model.js";
import { CheckoutCatalogs } from "../../../../src/engine/code-rule/code-rule-dsl-catalog.js";
import { RrAuditRun } from "../../../../src/engine/rr/rr-audit-run.js";
import { runRerailPolicies, rrRunOptions, rrRunPolicies, type RrToolCall } from "../../../../src/engine/rr/rr-runner.js";
import { rerailToolCallFindings } from "../../../../src/engine/rr/rr-tool-calls.js";
import { stableJsonText } from "../../../../src/engine/stable-json.js";
import { openRerailDatabase, type RerailDatabase } from "../../../../src/engine/storage/database.js";
import { RerailRuntime } from "../../../../src/runtime/index.js";
import { withExperiments } from "../../../support/environment/experiments.js";
import { installPackDirectory } from "../../../support/installed-packs.js";
import { fixturesPath } from "../../../support/oracles.js";
import { removeFolderSync } from "../../../support/platform/remove-folder.js";
import { setUpTestRepository } from "../../../support/repository-rules.js";

withExperiments("CONVERSATION_RULES");
// Every run passes through; a test reads which were started.
vi.mock("../../../../src/engine/rr/rr-runner.js", { spy: true });

/** The calls each run at a tool call started since the last `vi.clearAllMocks()` was given. */
const toolCallRuns = (): (readonly RrToolCall[])[] => vi.mocked(runRerailPolicies).mock.calls.flatMap(([run]) => (run.toolCalls === undefined ? [] : [run.toolCalls]));

const TOOL_CALLS = fixturesPath("packs", "rr-tool-calls");
const PARTS = fixturesPath("packs", "rr-parts");
const PUBLISH = "rerail-pack-data-through-publish";
const PLACEMENT = "rerail-generator-placement";
const COLOURS = "rerail-ui-color-tokens";
const PUSH = "npm run fixtures:push -- --pack react --tool eslint-plugin-react";
const STAGE = "npm run fixtures:stage -- --pack react --tool eslint-plugin-react --all";
/** Reading a `.rerail` rule starts the runner's child, which reads core's library with no kept store: seconds on a loaded machine. */
const CHILD_TIMEOUT = 120_000;
/** The pack validation runs every document's `.test` blocks and each example through the runner. */
const VALIDATION_TIMEOUT = 600_000;

const temporary: string[] = [];
const connections: RerailDatabase[] = [];
afterEach(() => {
  for (const connection of connections.splice(0)) connection.$client.close();
  for (const directory of temporary.splice(0)) removeFolderSync(directory);
});

/** A new folder, removed after the test. */
function folder(prefix: string): string {
  const path = realpathSync(mkdtempSync(join(tmpdir(), prefix)));
  temporary.push(path);
  return path;
}

/** `files` written under `root`. */
function write(root: string, files: Readonly<Record<string, string>>): void {
  for (const [path, text] of Object.entries(files)) {
    mkdirSync(dirname(join(root, path)), { recursive: true });
    writeFileSync(join(root, path), text);
  }
}

/** A copy of fixture pack `pack`, in a directory named for it, with `change` applied. */
function changed(pack: string, change: (directory: string) => void = () => undefined): string {
  const directory = join(folder("rerail-rr-0721-"), basename(pack));
  cpSync(pack, directory, { recursive: true });
  change(directory);
  return directory;
}

/** The file at `path`, rewritten by `edit`. */
function edit(path: string, change: (text: string) => string): void {
  writeFileSync(path, change(readFileSync(path, "utf8")));
}

/** pack.json of the pack in `directory`, its rule `id`'s entry rewritten by `change`. */
function editEntry(directory: string, id: string, change: (rule: Record<string, unknown>) => Record<string, unknown>): void {
  edit(join(directory, "pack.json"), text => {
    const pack = JSON.parse(text) as { rules: Record<string, unknown>[] };
    return JSON.stringify({ ...pack, rules: pack.rules.map(rule => (rule.id === id ? change(rule) : rule)) }, null, 2);
  });
}

/** A Git checkout set up to run `packs`, its database and repository key. */
function checkout(packs: readonly string[]): { root: string; databasePath: string; database: RerailDatabase; key: RepositoryKey } {
  const root = folder("rerail-rr-0721-checkout-");
  execFileSync("git", ["init", "--quiet"], { cwd: root });
  const databasePath = join(root, ".rerail", "rerail.sqlite");
  const key = setUpTestRepository(root, { packs }, databasePath);
  const database = openRerailDatabase(databasePath);
  connections.push(database);
  return { root, databasePath, database, key };
}

/** The checks `validation` fails, each with its failures. */
const failing = (validation: PackValidation): Partial<Record<PackCheckName, string[]>> =>
  Object.fromEntries(Object.entries(validation.checks).filter(([, failures]) => failures.length > 0));

/** A Bash call whose command is `command`. */
const bash = (id: string, command: string) => ({ id, tool: "Bash", input: { command } });

/** A runtime for the checkout at `root`, whose edits no auditor checks. */
function runtimeAt(root: string, databasePath: string): RerailRuntime {
  return new RerailRuntime({
    autostart: false, workspaceRoot: root, storageRoot: join(root, "sessions"), modelPath: resolve("model"), databasePath,
    createAuditor: () => ({
      openWorkspace: async () => undefined,
      acceptsPath: () => false,
      auditGeneratedEdits: async (_sessionId, batch) => ({ revision: batch.revision, disposition: "continue", violations: [], failures: [] }),
      close: async () => undefined,
    }),
  });
}

describe("a pack's .rerail rule that reads tool calls", { timeout: CHILD_TIMEOUT }, () => {
  it("is read as a conversation rule, whose examples are commands", () => {
    const catalog = readRuleCatalog([TOOL_CALLS]);
    expect(catalog.skipped).toEqual([]);
    expect(catalog.packs.get("rr-tool-calls")?.rules.map(({ id, kind, mode, on }) => ({ id, kind, mode, on }))).toEqual([
      { id: PUBLISH, kind: "conversation", mode: "steer", on: true },
    ]);
    expect(catalog.documents.get(PUBLISH)).toMatchObject({ kind: "rerail", rule: { id: PUBLISH, toolCalls: true, codes: [PUBLISH], parts: [] } });
  });

  it("refuses an example with a path, as for every conversation rule", () => {
    const directory = changed(TOOL_CALLS, pack => editEntry(pack, PUBLISH, rule => ({ ...rule, examples: { caught: { path: "a.sh", text: PUSH }, passes: { text: STAGE } } })));
    expect(readRuleCatalog([directory]).skipped.map(entry => entry.reason)).toEqual([`Conversation rule ${PUBLISH} in rule pack rr-tool-calls takes no example path`]);
  });

  it("is one of a session's conversation rules while it is on, and finds its caught command and not its passing one", async () => {
    const { root, databasePath, database, key } = checkout(["rr-tool-calls"]);
    const catalogs = new CheckoutCatalogs(databasePath, { ruleCatalog: readRuleCatalog([TOOL_CALLS]) });
    try {
      const source = catalogs.conversationRules(root, "");
      expect(source.rules()).toEqual([]);
      const rules = source.toolCallRules();
      expect(rules.map(({ id, documents }) => ({ id, documents }))).toEqual([{ id: PUBLISH, documents: [{ path: join(TOOL_CALLS, "rules", `${PUBLISH}.rerail`) }] }]);
      const caught = await rerailToolCallFindings(rules, bash("caught", PUSH));
      expect(caught.failures).toEqual([]);
      expect(caught.findings.map(({ ruleId, code }) => [ruleId, code])).toEqual([[PUBLISH, PUBLISH]]);
      expect(await rerailToolCallFindings(rules, bash("passes", STAGE))).toEqual({ findings: [], failures: [] });
      setRuleSetting(database, { owner: { kind: "repository", repositoryKey: key }, folder: "", targetKind: "rule", targetId: PUBLISH, on: false, mode: null });
      expect(source.toolCallRules()).toEqual([]);
    } finally {
      catalogs.close();
    }
  });

  it("starts no run at a call it cannot be found at, and finds at every call what a run of it finds", async () => {
    const { root, databasePath } = checkout(["rr-tool-calls"]);
    const catalogs = new CheckoutCatalogs(databasePath, { ruleCatalog: readRuleCatalog([TOOL_CALLS]) });
    try {
      const rules = catalogs.conversationRules(root, "").toolCallRules();
      // It reads the command of any tool's call.
      expect(rules.map(rule => rule.calls)).toEqual([{ tools: null, inputs: ["command"] }]);
      const corpus = folder("rerail-rr-0721-corpus-");
      const unfound: RrToolCall[] = [
        { id: "edit", tool: "Edit", input: { file_path: "notes.md", new_string: PUSH } },
        { id: "nested", tool: "Bash", input: { options: { command: PUSH } } },
        { id: "number", tool: "Bash", input: { command: 7 } },
      ];
      const found: RrToolCall[] = [bash("caught", PUSH), bash("passes", STAGE), { id: "shell", tool: "Shell", input: { command: PUSH } }];
      const expected: Record<string, string[][]> = { caught: [[PUBLISH, PUBLISH]], shell: [[PUBLISH, PUBLISH]] };
      for (const call of [...unfound, ...found]) {
        const run = await runRerailPolicies({ root: corpus, policies: rrRunPolicies(rules), options: rrRunOptions(rules), toolCalls: [call] });
        expect(run.status === "completed" ? run.findings.map(({ policy, code }) => [policy, code]) : run, call.id).toEqual(expected[call.id] ?? []);
        vi.clearAllMocks();
        const outcome = await rerailToolCallFindings(rules, call);
        expect(outcome.failures, call.id).toEqual([]);
        expect(outcome.findings.map(({ ruleId, code }) => [ruleId, code]), call.id).toEqual(expected[call.id] ?? []);
        expect(toolCallRuns(), call.id).toEqual(unfound.includes(call) ? [] : [[call]]);
      }
    } finally {
      catalogs.close();
    }
  });

  it("never rejects: a folder it cannot make for the run is a failure that says why, and nothing is found", async () => {
    const notAFolder = join(folder("rerail-rr-0721-scratch-"), "a-file");
    writeFileSync(notAFolder, "");
    const rule = { id: PUBLISH, mode: "steer" as const, documents: [{ path: join(TOOL_CALLS, "rules", `${PUBLISH}.rerail`) }], files: [], config: null, calls: { tools: null, inputs: null } };
    const outcome = await rerailToolCallFindings([rule], bash("caught", PUSH), { scratch: notAFolder });
    expect(outcome.findings).toEqual([]);
    // The platform names why: ENOTDIR on POSIX, ENOENT on Windows; either way the failed mkdtemp.
    expect(outcome.failures).toEqual([expect.stringMatching(/^The \.rerail run at a tool call failed: E[A-Z]+: .*, mkdtemp /u)]);
  });

  it("steers at a session's call that uploads pack data, as a JSON tool-call rule does, and at no other, starting no run at a call without a command", async () => {
    installPackDirectory(changed(TOOL_CALLS), "rr-tool-calls", undefined, "0.1.0");
    const root = folder("rerail-rr-0721-session-");
    const databasePath = join(root, "rerail.sqlite");
    setUpTestRepository(root, { packs: ["rr-tool-calls"] }, databasePath);
    const runtime = runtimeAt(root, databasePath);
    try {
      await runtime.ingest({ kind: "session-start", eventId: "start", session: { host: "claude-code", sessionId: "calls", cwd: root } });
      const pushed = await runtime.ingest({ kind: "call", eventId: "push", sessionId: "calls", toolCallId: "push", toolName: "Bash", input: { command: PUSH } });
      expect(pushed).toEqual([expect.objectContaining({ requested: "steer", ruleIds: [PUBLISH], content: expect.stringContaining("Pack data reaches S3 through review") })]);
      const staged = await runtime.ingest({ kind: "call", eventId: "stage", sessionId: "calls", toolCallId: "stage", toolName: "Bash", input: { command: STAGE } });
      expect(staged).toEqual([]);
      vi.clearAllMocks();
      const written = await runtime.ingest({ kind: "call", eventId: "write", sessionId: "calls", toolCallId: "write", toolName: "Write", input: { file_path: "notes.md", content: PUSH } });
      expect(written).toEqual([]);
      expect(toolCallRuns()).toEqual([]);
    } finally {
      await runtime.dispose();
    }
  });

  it("parses no call's arguments in a session with no rule that reads tool calls", async () => {
    const root = folder("rerail-rr-0721-none-");
    const databasePath = join(root, "rerail.sqlite");
    setUpTestRepository(root, { packs: [] }, databasePath);
    const runtime = runtimeAt(root, databasePath);
    const parse = vi.spyOn(JSON, "parse");
    try {
      await runtime.ingest({ kind: "session-start", eventId: "start", session: { host: "claude-code", sessionId: "quiet", cwd: root } });
      const input = { file_path: "notes.md", content: PUSH.repeat(1_000) };
      expect(await runtime.ingest({ kind: "call", eventId: "write", sessionId: "quiet", toolCallId: "write", toolName: "Write", input })).toEqual([]);
      expect(parse.mock.calls.filter(([text]) => text === stableJsonText(input))).toEqual([]);
    } finally {
      parse.mockRestore();
      await runtime.dispose();
    }
  });
});

/** A caught file of each language each rule of `rr-parts` reads, by the rule. */
const CAUGHT: Readonly<Record<string, Readonly<Record<string, string>>>> = {
  [PLACEMENT]: {
    "packs/next/candidates/build-rules.mjs": "import { writeFileSync } from \"node:fs\";\n\nwriteFileSync(new URL(\"../rules/next-no-img-element.json\", import.meta.url), `${JSON.stringify(rule, null, 2)}\\n`);\n",
    "packs/php/candidates/build.php": "<?php\nfile_put_contents($out, $text);\n",
    "packs/python/candidates/build.py": "from pathlib import Path\nPath(out).write_text(text)\n",
    "native/src/tools/regen.sh": "#!/usr/bin/env bash\nset -e\ngenerate > \"$out\" && cp \"$out\" table.txt\n",
  },
  [COLOURS]: {
    "ui/css/base.css": ":root {\n  --steered: #D4700A;\n}\n",
    "ui/index.html": "<!doctype html>\n<meta name=\"theme-color\" content=\"#D4700A\">\n",
    "ui/render/chart.js": "const accent = \"#D4700A\";\n",
  },
};

/** Each rule and file the audit's violations are of, once each, sorted. */
const ruleAndPath = (violations: readonly { ruleId: string; path?: string | undefined }[]): string[] =>
  [...new Set(violations.map(violation => `${violation.ruleId} ${violation.path ?? ""}`))].sort();

describe("a pack's .rerail rule written as several documents", { timeout: CHILD_TIMEOUT }, () => {
  it("is read as one rule, its codes and violations every document's", () => {
    const catalog = readRuleCatalog([PARTS]);
    expect(catalog.skipped).toEqual([]);
    expect(catalog.packs.get("rr-parts")?.rules.map(({ id, kind, mode }) => ({ id, kind, mode }))).toEqual([
      { id: PLACEMENT, kind: "code", mode: "steer" },
      { id: COLOURS, kind: "code", mode: "steer" },
    ]);
    const placement = catalog.documents.get(PLACEMENT);
    if (placement?.kind !== "rerail") throw new Error(`${PLACEMENT} is no .rerail rule`);
    expect(placement.rule.language).toBe("typescript");
    expect(placement.rule.parts.map(part => [part.path, part.language])).toEqual([
      [join(PARTS, "rules", `${PLACEMENT}.php.rerail`), "php"],
      [join(PARTS, "rules", `${PLACEMENT}.python.rerail`), "python"],
      [join(PARTS, "rules", `${PLACEMENT}.shell.rerail`), null],
    ]);
    const colours = catalog.documents.get(COLOURS);
    if (colours?.kind !== "rerail") throw new Error(`${COLOURS} is no .rerail rule`);
    expect(colours.rule.parts.map(part => part.language)).toEqual(["html", "javascript"]);
    expect(colours.rule.codes).toEqual(expect.arrayContaining(["UI_RAW_HEX_COLOUR", "UI_NERA_TOKEN_SET"]));
  });

  it("finds each language's caught file under its one id, and none of a rule turned off", async () => {
    const { root, databasePath, database, key } = checkout(["rr-parts"]);
    write(root, { ...CAUGHT[PLACEMENT], ...CAUGHT[COLOURS] });
    const catalogs = new CheckoutCatalogs(databasePath, { ruleCatalog: readRuleCatalog([PARTS]) });
    try {
      const catalog = catalogs.catalog(root);
      const audit = async (): Promise<string[]> => {
        const rules = catalog.snapshot().rerailRules;
        const results = await new RrAuditRun({ root, rules, paths: undefined, nestedCheckouts: [] }).results();
        expect(results.failures).toEqual([]);
        return ruleAndPath(results.violations);
      };
      expect(catalog.snapshot().rerailRules.map(({ id, documents }) => [id, documents.length])).toEqual([[PLACEMENT, 4], [COLOURS, 3]]);
      expect(catalog.status.ruleCount).toBe(2);
      const every = Object.entries(CAUGHT).flatMap(([id, files]) => Object.keys(files).map(path => `${id} ${path}`)).sort();
      expect(await audit()).toEqual(every);
      setRuleSetting(database, { owner: { kind: "repository", repositoryKey: key }, folder: "", targetKind: "rule", targetId: PLACEMENT, on: false, mode: null });
      expect(catalog.refresh()).toBe(true);
      expect(catalog.snapshot().rerailRules.map(entry => entry.id)).toEqual([COLOURS]);
      expect(await audit()).toEqual(every.filter(line => line.startsWith(`${COLOURS} `)));
    } finally {
      catalogs.close();
    }
  });

  it("takes the options any of its documents reads, and gives their values to every document", () => {
    const directory = changed(PARTS, pack => edit(join(pack, "rules", `${PLACEMENT}.php.rerail`), text =>
      text.replace(".test ", ".decl strictness_given(v: symbol)\nstrictness_given(v) :- option(\"strictness\", v).\n\n.test ")));
    const ruleCatalog = readRuleCatalog([directory]);
    expect(ruleCatalog.skipped).toEqual([]);
    expect(configureBundledCodeRule(ruleCatalog, PLACEMENT, { strictness: "high" })).toMatchObject({ ok: true });
    const { root, databasePath, database, key } = checkout(["rr-parts"]);
    setRuleSetting(database, { owner: { kind: "repository", repositoryKey: key }, folder: "", targetKind: "rule", targetId: PLACEMENT, on: null, mode: null, config: { strictness: "high" } });
    const catalogs = new CheckoutCatalogs(databasePath, { ruleCatalog });
    try {
      const entry = catalogs.catalog(root).snapshot().rerailRules.find(rule => rule.id === PLACEMENT)!;
      expect(rrRunOptions([entry])).toEqual(Object.fromEntries(["", ".php", ".python", ".shell"].map(part => [join(directory, "rules", `${PLACEMENT}${part}.rerail`), { strictness: "high" }])));
    } finally {
      catalogs.close();
    }
  });

  it("refuses a pack whose part carries another .policy id, or is on another mode, naming the document", () => {
    const php = (change: (text: string) => string) => changed(PARTS, pack => edit(join(pack, "rules", `${PLACEMENT}.php.rerail`), change));
    const reasons = (directory: string) => readRuleCatalog([directory]).skipped.map(entry => entry.reason);
    expect(reasons(php(text => text.replace(`.policy "${PLACEMENT}"`, '.policy "rerail-generator-elsewhere"')))).toEqual([
      `Rule pack rr-parts lists ${PLACEMENT}, whose document rules/${PLACEMENT}.php.rerail has id "rerail-generator-elsewhere"; every document of a rule carries the rule's id, "${PLACEMENT}"`,
    ]);
    expect(reasons(php(text => text.replace(".mode steer", ".mode log")))).toEqual([
      `Rule pack rr-parts lists ${PLACEMENT}, whose document rules/${PLACEMENT}.php.rerail is on .mode log and the rule's first document on steer; a rule's documents carry one mode`,
    ]);
    const missing = changed(PARTS, pack => editEntry(pack, PLACEMENT, rule => ({ ...rule, parts: [...(rule.parts as string[]), `rules/${PLACEMENT}.ruby.rerail`] })));
    expect(reasons(missing)).toEqual([`Rule pack rr-parts lists ${PLACEMENT}, whose document rules/${PLACEMENT}.ruby.rerail does not exist`]);
    const misnamed = changed(PARTS, pack => editEntry(pack, PLACEMENT, rule => ({ ...rule, parts: [`rules/${COLOURS}.html.rerail`] })));
    expect(reasons(misnamed)).toEqual([`Rule pack rr-parts lists ${PLACEMENT}, whose part rules/${COLOURS}.html.rerail must be rules/${PLACEMENT}.<part>.rerail`]);
  });

  it("lists parts only beside a .rerail document, each once, named rules/<id>.<part>.rerail", () => {
    const pack = JSON.parse(readFileSync(join(PARTS, "pack.json"), "utf8")) as { rules: Record<string, unknown>[] };
    const issues = (rule: Record<string, unknown>) => {
      const parsed = rulePackFileSchema.safeParse({ ...pack, rules: [rule] });
      return parsed.success ? [] : parsed.error.issues.map(issue => issue.message);
    };
    const [placement] = pack.rules;
    expect(issues(placement!)).toEqual([]);
    expect(issues({ ...placement, document: `rules/${PLACEMENT}.json` })).toEqual(["parts are for a rule written in .rerail, whose document is rules/<id>.rerail"]);
    expect(issues({ ...placement, parts: [`rules/${PLACEMENT}.php.rerail`, `rules/${PLACEMENT}.php.rerail`] })).toEqual(["lists a document twice"]);
    expect(issues({ ...placement, parts: [`rules/${PLACEMENT}.rerail`] })).toEqual(["must be rules/<id>.<part>.rerail"]);
    expect(issues({ ...placement, parts: [] })).toEqual([expect.stringContaining(">=1")]);
  });
});

describe("the pack validation on a tool-call rule and a rule of several documents", { timeout: VALIDATION_TIMEOUT }, () => {
  it("passes both fixture packs", async () => {
    for (const [pack, ids] of [[TOOL_CALLS, [PUBLISH]], [PARTS, [PLACEMENT, COLOURS]]] as const) {
      const validation = await validatePack(pack);
      expect(failing(validation)).toEqual({});
      expect(validation.rules.map(({ id, status }) => [id, status])).toEqual(ids.map(id => [id, "ok"]));
    }
  });

  const cases: [string, string, (directory: string) => void, Partial<Record<PackCheckName, string[]>>][] = [
    [
      "a tool-call rule whose examples are swapped",
      TOOL_CALLS,
      pack => editEntry(pack, PUBLISH, rule => ({ ...rule, examples: { caught: { text: STAGE }, passes: { text: PUSH } } })),
      { examples: [`${PUBLISH}: the caught example (${STAGE}) produces no ${PUBLISH} finding`, `${PUBLISH}: the passes example (${PUSH}) produces ${PUBLISH}`] },
    ],
    [
      "a tool-call rule whose example has a path",
      TOOL_CALLS,
      pack => editEntry(pack, PUBLISH, rule => ({ ...rule, examples: { caught: { path: "a.sh", text: PUSH }, passes: { text: STAGE } } })),
      { examples: [`${PUBLISH}: the caught example has a path or other files; a tool-call rule's example is a command alone`] },
    ],
    [
      "a tool-call rule in a pack that states no core",
      TOOL_CALLS,
      pack => edit(join(pack, "package.json"), text => JSON.stringify({ ...JSON.parse(text), rerail: undefined }, null, 2)),
      { package: [`package.json: rerail.core is not set to a release version, and Rerail runs the fixes, linters' comments, tool calls and parts of ${PUBLISH} from 0.2.3; set rerail.core to 0.2.3 or later`] },
    ],
    [
      "a part whose .policy id is another rule's",
      PARTS,
      pack => edit(join(pack, "rules", `${PLACEMENT}.php.rerail`), text => text.replace(`.policy "${PLACEMENT}"`, '.policy "rerail-generator-elsewhere"')),
      { rules: [`${PLACEMENT}: rules/${PLACEMENT}.php.rerail has id "rerail-generator-elsewhere"; every document of a rule carries the rule's id, "${PLACEMENT}"`] },
    ],
    [
      "a part on another mode",
      PARTS,
      pack => edit(join(pack, "rules", `${PLACEMENT}.php.rerail`), text => text.replace(".mode steer", ".mode log")),
      { rules: [`${PLACEMENT}: rules/${PLACEMENT}.php.rerail is on .mode log and the rule's first document on steer; a rule's documents carry one mode`] },
    ],
    [
      "a part pack.json does not list",
      PARTS,
      pack => editEntry(pack, PLACEMENT, rule => ({ ...rule, parts: (rule.parts as string[]).filter(part => !part.endsWith(".php.rerail")) })),
      { rules: [`rules/${PLACEMENT}.php.rerail is not listed in pack.json`] },
    ],
    [
      "a part that does not exist",
      PARTS,
      pack => editEntry(pack, PLACEMENT, rule => ({ ...rule, parts: [...(rule.parts as string[]), `rules/${PLACEMENT}.ruby.rerail`] })),
      { rules: [`${PLACEMENT}: rules/${PLACEMENT}.ruby.rerail does not exist`] },
    ],
    [
      "a part with no .test block",
      PARTS,
      pack => edit(join(pack, "rules", `${PLACEMENT}.php.rerail`), text => text.slice(0, text.indexOf(".test "))),
      { proof: [`${PLACEMENT} (rules/${PLACEMENT}.php.rerail): has no .test block; a rule written in .rerail that ports no tool proves itself with at least one`] },
    ],
    [
      "rules of several documents in a pack that states no core",
      PARTS,
      pack => edit(join(pack, "package.json"), text => JSON.stringify({ ...JSON.parse(text), rerail: undefined }, null, 2)),
      { package: [`package.json: rerail.core is not set to a release version, and Rerail runs the fixes, linters' comments, tool calls and parts of ${PLACEMENT}, ${COLOURS} from 0.2.3; set rerail.core to 0.2.3 or later`] },
    ],
  ];

  it.each(cases)("fails %s", async (_name, pack, change, expected) => {
    const validation = await validatePack(changed(pack, change));
    expect(failing(validation)).toEqual(expected);
    expect(validation.pass).toBe(false);
  });
});
