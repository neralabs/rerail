import { execFileSync } from "node:child_process";
import { mkdirSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { mkdtemp } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { z } from "zod";
import { afterEach, describe, expect, it, vi } from "vitest";
import {
  createRerailApi,
  createRerailMcpHandler,
  operations,
  publishedRulePacksSchema,
  rulePackListSchema,
  rulePackRecommendationsSchema,
  DatabaseApiStores,
} from "../../../src/api/index.js";
import { fileEndings, globPattern, nearMiss, packLooksFor, scanRepository, signalEvidence, type RepositoryScan, type RulePackMatch } from "../../../src/engine/catalog/rule-pack-matcher.js";
import {
  cachedRecommendRulePacks,
  RECOMMENDATION_CACHE_MS,
  readRulePack,
  readRulePacks,
  recommendRulePacks,
  rulesStartingOn,
  startingRisks,
  type PublishedRulePack,
  type PublishedRulePacks,
  type RulePack,
} from "../../../src/engine/catalog/rule-packs.js";
import { installedPacksPrefix } from "../../../src/engine/catalog/rule-catalog.js";
import { RULE_TAGS } from "../../../src/engine/catalog/rule-schema.js";
import { readRuleDocument } from "../../../src/engine/catalog/rule-documents.js";
import { joinReasons, sentence } from "../../../src/engine/diagnostics/sentence.js";
import { openRerailDatabase } from "../../../src/engine/storage/database.js";
import { recordCheckout } from "../../../src/engine/catalog/repository-registry.js";
import { CALLER_CWD_HEADER } from "../../../src/engine/catalog/repository-model.js";
import { MOCK_CONVERSATION_RULES } from "../../../src/cli/index.js";
import { installPack, installPackDirectory, removeInstalledPacks, thirdPartyPack } from "../../support/installed-packs.js";
import { fixturesPath, repositoryPath } from "../../support/oracles.js";
import { symlinkOrSkip } from "../../support/platform/links.js";
import { removeFolder } from "../../support/platform/remove-folder.js";

const temporaryDirectories: string[] = [];
afterEach(async () => {
  for (const directory of temporaryDirectories.splice(0)) await removeFolder(directory);
});

async function temporaryDirectory(prefix: string): Promise<string> {
  const directory = await mkdtemp(join(tmpdir(), prefix));
  temporaryDirectories.push(directory);
  return directory;
}

function writeFiles(root: string, files: Record<string, string>): void {
  for (const [path, content] of Object.entries(files)) {
    mkdirSync(dirname(join(root, path)), { recursive: true });
    writeFileSync(join(root, path), content);
  }
}

const complexityDirectory = repositoryPath("packs", "complexity");
/** A JSON code rule (the complexity pack's TypeScript rule as it was written in JSON), which the synthetic packs below reuse under their own ids. */
const typescriptRule = readRuleDocument(fixturesPath("host", "code-rule-dsl", "complexity-cyclomatic-typescript.json"));

/**
 * A pack directory (`<root>/<id>/pack.json`, documents in `<id>/rules/`) written from a definition and its documents.
 */
function writePack(root: string, definition: { readonly id: string } & Readonly<Record<string, unknown>>, documents: Record<string, object>): string {
  const directory = join(root, definition.id);
  writeFiles(directory, {
    "pack.json": JSON.stringify(definition),
    ...Object.fromEntries(Object.entries(documents).map(([path, document]) => [path, JSON.stringify(document)])),
  });
  return directory;
}

/**
 * A TypeScript language pack, `lang-ts`, matched as a TypeScript pack is, and with `repository` a neutral repository
 * pack, `acme-api`; each has one example rule.
 */
async function withTestPacks(repository = false): Promise<readonly RulePack[]> {
  const root = await temporaryDirectory("rerail-test-packs-");
  const typescript = writePack(root, {
    format: "rerail.rule-pack/v1", id: "lang-ts", name: "TypeScript", category: "language",
    covers: "TypeScript sources.", reason: "matches TypeScript",
    match: {
      any: [
        { dependencies: { ecosystem: "npm", names: ["typescript"] } },
        { files: ["**/*.ts", "**/*.mts", "**/*.cts"], exclude: ["**/*.d.ts"], label: "*.ts files" },
        { files: ["**/*.tsx"], label: "*.tsx files" },
      ],
    },
    rules: [{ id: "lang-ts-cyclomatic", document: "rules/lang-ts-cyclomatic.json", title: "Keep functions simple", group: "TypeScript" }],
  }, { "rules/lang-ts-cyclomatic.json": { ...typescriptRule.rule, id: "lang-ts-cyclomatic" } });
  const acme = writePack(root, {
    format: "rerail.rule-pack/v1", id: "acme-api", name: "acme-api", category: "repository",
    covers: "The conventions of the acme API.", reason: "matches acme-api",
    match: { any: [{ files: ["api/acme_api/**"], label: "the acme_api package" }] },
    rules: [{ id: "acme-api-cyclomatic", document: "rules/acme-api-cyclomatic.json", title: "Keep functions simple", group: "api" }],
  }, { "rules/acme-api-cyclomatic.json": { ...typescriptRule.rule, id: "acme-api-cyclomatic" } });
  return readRulePacks([typescript, ...(repository ? [acme] : [])]);
}

describe("diagnostic sentence helpers", () => {
  it.each([
    ["plain clause", "plain clause."],
    ["already ended.", "already ended."],
    ["already ended.  ", "already ended."],
    ["urgent!", "urgent!"],
    ["question?", "question?"],
    ['has id "no-pass."', 'has id "no-pass.".'],
    ["holds `_`, `-` and `.`", "holds `_`, `-` and `.`."],
  ])("ends %j once as %j", (input, expected) => {
    expect(sentence(input)).toBe(expected);
  });

  it.each([
    [["one.", "two."], "one; two."],
    [["one.", "two"], "one; two."],
    [['has id "no-pass."', "pack.json: invalid"], 'has id "no-pass."; pack.json: invalid.'],
    [['has id "no-pass."'], 'has id "no-pass.".'],
    [["holds `_`, `-` and `.`.", "other."], "holds `_`, `-` and `.`; other."],
    [["wait...", "next"], "wait...; next."],
    [["first.", "what?"], "first; what?"],
  ])("joins %j into %j", (input, expected) => {
    expect(joinReasons(input)).toBe(expected);
  });
});

describe("rule pack definitions", () => {
  const conversation = { ...MOCK_CONVERSATION_RULES[0]!, id: "talk" };
  const codeRule = { ...typescriptRule.rule, id: "cyclomatic" };
  async function packFolder(definitions: readonly { id: string; languages?: readonly string[]; rules: readonly { id: string; document: string }[] }[]): Promise<string[]> {
    const directory = await temporaryDirectory("rerail-rule-pack-def-");
    const documents: Record<string, object> = { cyclomatic: codeRule, talk: conversation };
    return definitions.map(definition =>
      writePack(directory, definition, Object.fromEntries(definition.rules.flatMap(rule => (documents[rule.id] === undefined ? [] : [[rule.document, documents[rule.id]!]])))),
    );
  }
  const definition = (id: string, ruleId: string, rule: object = {}) => ({
    format: "rerail.rule-pack/v1", id, name: id, category: "language", covers: "c", reason: "r", match: { any: [{ files: ["**/*.ts"], label: "*.ts files" }] },
    rules: [{ id: ruleId, document: `rules/${ruleId}.json`, title: "t", group: "g", ...rule }],
  });

  it("names the schema error when reading an invalid pack", async () => {
    const folder = await temporaryDirectory("rerail-rule-pack-def-");
    writeFileSync(join(folder, "pack.json"), "{}");

    expect(() => readRulePack(folder)).toThrow(expect.objectContaining({ name: "PackSchemaError" }));
  });

  it("quotes the duplicate clause ID where an option spreads into several clauses", async () => {
    const root = await temporaryDirectory("rerail-rule-pack-def-");
    const clause = {
      id: "pass  statement.",
      forbid: { ast: { language: "python", rule: { kind: "pass_statement" } } },
      violation: { anchor: "witness.span", code: "PASS", message: "Remove this pass statement." },
    };
    const folder = writePack(root, definition("one", "cyclomatic"), { "rules/cyclomatic.json": {
      ...codeRule,
      clauses: [
        { id: "options", define: { options: { on: { type: "boolean", default: true } } } },
        { $option: "on", cases: { true: [clause, clause] }, spread: true },
      ],
    } });

    expect(() => readRulePack(folder)).toThrow(expect.objectContaining({
      installReason: 'Rule pack one: rules/cyclomatic.json clauses.2.id Duplicate clause id: "pass  statement.".',
    }));
  });

  it("reject a rule listed by two packs", async () => {
    const directories = await packFolder([definition("one", "cyclomatic"), definition("two", "cyclomatic")]);
    expect(() => readRulePacks(directories)).toThrow("Rule cyclomatic is in both rule packs one and two");
  });

  it("reject a rule whose document does not exist, or carries another id", async () => {
    const missing = await packFolder([definition("one", "missing")]);
    expect(() => readRulePacks(missing)).toThrow("Rule pack one lists missing, whose document rules/missing.json does not exist");
    const otherId = await packFolder([definition("one", "cyclomatic")]);
    writeFileSync(join(otherId[0]!, "rules", "cyclomatic.json"), JSON.stringify(conversation));
    expect(() => readRulePacks(otherId)).toThrow('Rule pack one lists cyclomatic, but rules/cyclomatic.json has id "talk"');
  });

  it("reject a rule id in another style, or a document not named for its id", async () => {
    const colon = await packFolder([definition("one", "cyclomatic")]);
    const listed = definition("one", "one:cyclomatic");
    writeFileSync(join(colon[0]!, "pack.json"), JSON.stringify({ ...listed, rules: [{ ...listed.rules[0]!, document: "rules/cyclomatic.json" }] }));
    expect(() => readRulePacks(colon)).toThrow("must be lowercase letters, digits and dashes");
    const filePack = definition("one", "cyclomatic");
    const misnamed = await packFolder([{ ...filePack, rules: [{ ...filePack.rules[0]!, document: "rules/talk.json" }] }]);
    expect(() => readRulePacks(misnamed)).toThrow("Rule pack one lists cyclomatic, whose document must be rules/cyclomatic.json, not rules/talk.json");
  });

  it("reject a conversation rule example that names a file", async () => {
    const examples = { caught: { path: "a.ts", text: "a" }, passes: { path: "a.ts", text: "b" } };
    const directories = await packFolder([definition("one", "talk", { examples })]);
    expect(() => readRulePacks(directories)).toThrow("Conversation rule talk in rule pack one takes no example path");
  });

  it("reject a code rule example without a file", async () => {
    const examples = { caught: { path: "a.ts", text: "a" }, passes: { text: "b" } };
    const directories = await packFolder([definition("one", "cyclomatic", { examples })]);
    expect(() => readRulePacks(directories)).toThrow("Code rule cyclomatic in rule pack one needs a path on both examples");
  });

  it("reject a pack whose globs do not compile, naming the pack, when the packs are read", async () => {
    const nested = { ...definition("one", "cyclomatic"), match: { any: [{ files: ["**/*.{ts,{js,jsx}}"], label: "code" }] } };
    const directories = await packFolder([nested]);
    expect(() => readRulePacks(directories)).toThrow("Rule pack one: Nested { in glob **/*.{ts,{js,jsx}}: braces do not nest");
  });

  it("list a rule in the mode its pack gives it, and otherwise in its document's mode", async () => {
    const directories = await packFolder([definition("one", "talk", { mode: "log", on: false }), definition("two", "cyclomatic")]);
    const loaded = readRulePacks(directories);
    expect(loaded.find(found => found.id === "one")!.rules[0]).toMatchObject({ kind: "conversation", mode: "log", on: false });
    expect(loaded.find(found => found.id === "two")!.rules[0]).toMatchObject({ kind: "code", mode: typescriptRule.rule.mode, on: true });
  });

  it("list a held-off rule with its reason, off", async () => {
    const directories = await packFolder([definition("one", "cyclomatic", { on: false, heldOff: "its steer did harm" }), definition("two", "talk", { on: false })]);
    const loaded = readRulePacks(directories);
    expect(loaded.find(found => found.id === "one")!.rules[0]).toMatchObject({ on: false, heldOff: "its steer did harm" });
    expect(loaded.find(found => found.id === "two")!.rules[0]).not.toHaveProperty("heldOff");
  });

  it.each([
    ["on", { on: true, heldOff: "its steer did harm" }, "rules.0.heldOff needs \"on\": false"],
    ["on by default", { heldOff: "its steer did harm" }, "rules.0.heldOff needs \"on\": false"],
    ["with no reason", { on: false, heldOff: " " }, "rules.0.heldOff must be a non-empty string"],
  ])("reject a held-off rule %s", async (_, rule, message) => {
    const directories = await packFolder([definition("one", "cyclomatic", rule)]);
    expect(() => readRulePacks(directories)).toThrow(message);
  });

  it("list a rule with the dimensions its pack gives it", async () => {
    const dimensions = { risk: "data-safety", layer: "jobs", severity: "critical", hazard: "tx.side-effect-before-commit" };
    const directories = await packFolder([definition("one", "cyclomatic", { dimensions }), definition("two", "talk")]);
    const loaded = readRulePacks(directories);
    expect(loaded.find(found => found.id === "one")!.rules[0]).toMatchObject({ dimensions });
    expect(loaded.find(found => found.id === "two")!.rules[0]).not.toHaveProperty("dimensions");
  });

  it.each([
    ["a risk outside the list", { risk: "style", layer: "code", severity: "low" }, "rules.0.dimensions.risk"],
    ["no severity", { risk: "security", layer: "server" }, "rules.0.dimensions.severity"],
    ["a hazard without an area", { risk: "security", layer: "server", severity: "high", hazard: "missing-auth" }, "must be <area>.<hazard>"],
    ["an axis it does not know", { risk: "security", layer: "server", severity: "high", owner: "web" }, "owner"],
  ])("reject dimensions with %s", async (_, dimensions, message) => {
    const directories = await packFolder([definition("one", "cyclomatic", { dimensions })]);
    expect(() => readRulePacks(directories)).toThrow(message);
  });
  it("list a rule with the tags its pack gives it, and none where it gives none", async () => {
    const directories = await packFolder([definition("one", "cyclomatic", { tags: ["error-handling", "logging"] }), definition("two", "talk")]);
    const loaded = readRulePacks(directories);
    expect(loaded.find(found => found.id === "one")!.rules[0]).toMatchObject({ tags: ["error-handling", "logging"] });
    expect(loaded.find(found => found.id === "two")!.rules[0]).not.toHaveProperty("tags");
  });

  it.each([
    ["a tag outside the list", ["style"], "rules.0.tags.0"],
    ["a tag twice", ["logging", "logging"], "names a tag twice"],
    ["an empty list", [], "rules.0.tags"],
  ])("reject tags with %s", async (_, tags, message) => {
    const directories = await packFolder([definition("one", "cyclomatic", { tags })]);
    expect(() => readRulePacks(directories)).toThrow(message);
  });

  it("offer the same tags in /rerail-create and in the rule dimensions guide as Rerail accepts", () => {
    const quoted = (text: string) => new Set([...text.matchAll(/`([a-z-]+)`/gu)].map(match => match[1]));
    const skill = readFileSync(repositoryPath("skills", "rerail-create", "SKILL.md"), "utf8");
    const offered = /fixed list only: (?<list>[^.]+)\./u.exec(skill)?.groups?.list ?? "";
    expect([...quoted(offered)]).toEqual([...RULE_TAGS]);
    const guide = readFileSync(repositoryPath("docs", "rule-dimensions.md"), "utf8").split("## Tags")[1] ?? "";
    expect([...guide.matchAll(/^\| `([a-z-]+)` \|/gmu)].map(match => match[1])).toEqual([...RULE_TAGS]);
  });

  it("list the languages a pack says it is for, in its order, and none for a pack that does not say", async () => {
    const [said, unsaid] = await packFolder([{ ...definition("one", "cyclomatic"), languages: ["php", "blade"] }, definition("two", "talk")]);
    expect(readRulePacks([said!])[0]!.languages).toEqual(["php", "blade"]);
    expect(readRulePacks([unsaid!])[0]!.languages).toEqual([]);
  });

  it.each([
    ["a language the registry does not name", ["cobol"], "languages.0"],
    ["a language twice", ["python", "python"], "names a language twice"],
    ["a guest language", ["python", "python-format"], "names python-format, which is read only inside python files: name python"],
    ["an empty list", [], "languages"],
  ])("reject a pack's languages with %s", async (_, languages, message) => {
    const directories = await packFolder([{ ...definition("one", "cyclomatic"), languages }]);
    expect(() => readRulePacks(directories)).toThrow(message);
  });

  it("counts the risks of the rules a pack starts on and runs, as its rule count counts them", () => {
    const rule = (id: string, on: boolean, risk?: "security" | "performance") =>
      ({ id, on, ...(risk === undefined ? {} : { dimensions: { risk, layer: "code", severity: "low" } }) });
    const pack = { rules: [rule("a", true, "security"), rule("b", false, "security"), rule("c", true, "performance"), rule("d", true, "performance"), rule("e", true)] } as unknown as RulePack;
    const notRun = new Map([["d", "its language is not supported here"]]);
    expect(startingRisks(pack, notRun)).toEqual({ security: 1, performance: 1 });
    expect(rulesStartingOn(pack, notRun)).toBe(3);
  });
});

describe("globPattern", () => {
  it.each([
    ["**/*.ts", "index.ts", true],
    ["**/*.ts", "web/src/index.ts", true],
    ["**/*.ts", "web/src/index.tsx", false],
    ["*.ts", "web/index.ts", false],
    ["**/*.{js,jsx}", "src/App.jsx", true],
    ["**/*.{js,jsx}", "src/App.json", false],
    ["src/**", "src/a/b.py", true],
    ["src/**", "lib/a.py", false],
    ["api/acme_api/**", "api/acme_api/routes/a.py", true],
    ["api/acme_api/**", "web/api/acme_api/a.py", false],
    ["**/*.config.{js,mjs}", "eslint.config.mjs", true],
    ["**/.*rc.{js,cjs}", "web/.eslintrc.cjs", true],
    ["**/a?c.ts", "x/abc.ts", true],
    ["**.ts", "a.ts", true],
    ["**.ts", "src/a.ts", false],
    ["{src/**/,}*.py", "src/a/b.py", true],
    ["{src/**/,}*.py", "b.py", true],
  ])("%s on %s is %s", (glob, path, expected) => {
    expect(globPattern([glob]).test(path)).toBe(expected);
  });

  it("reuses a compiled pattern only for the same list of globs", () => {
    using compile = vi.spyOn(globalThis, "RegExp");
    const pair = globPattern(["a", "b"]);
    const repeated = globPattern(["a", "b"]);
    expect(compile).toHaveBeenCalledTimes(1);
    expect(repeated).toBe(pair);
    expect(pair.test("a")).toBe(true);
    for (const literal of ["a,b", "a\0b", "a|b", "ab"]) {
      const pattern = globPattern([literal]);
      expect(pattern.test(literal)).toBe(true);
      expect(pattern.test("a")).toBe(false);
    }
  });

  it("keeps compiled patterns up to the limit and gives a malformed glob no slot", () => {
    const first = globPattern(["file-0"]);
    expect(globPattern(["file-0"])).toBe(first);
    const source = readFileSync(repositoryPath("src", "engine", "catalog", "rule-pack-matcher.ts"), "utf8");
    const limit = Number(source.match(/\bMAX_GLOB_PATTERNS\s*=\s*(\d+)\b/u)?.[1]);
    if (!limit) throw new Error("Missing glob pattern limit");
    for (let i = 1; i < limit; i++) globPattern([`file-${i}`]);
    for (let i = 0; i < 2; i++) {
      expect(() => globPattern(["{bad"])).toThrow(/unclosed.*\{bad\b/iu);
    }
    expect(globPattern(["file-0"])).toBe(first);
    // Visit the other lists before overflowing so file-0 is oldest by both insertion and use.
    for (let i = 1; i <= limit; i++) globPattern([`file-${i}`]);
    const rebuilt = globPattern(["file-0"]);
    expect(rebuilt).not.toBe(first);
    expect(rebuilt.test("file-0")).toBe(true);
  });
});

/** A scan of `files` alone, as Git would list them. */
const scanOf = (files: string[]): RepositoryScan => ({ files, dependencies: new Map(), notScanned: [], git: true, stoppedEarly: false });
/** The match definition of Rerail's own pack `id`. */
const packMatch = (id: string): RulePackMatch => JSON.parse(readFileSync(fileURLToPath(new URL(`../../../packs/${id}/pack.json`, import.meta.url)), "utf8")).match;

describe("the Python pack's match", () => {
  const [signal] = packMatch("python").any;

  it.each([
    ["src/app/models.py", true],
    ["app/views.py", true],
    ["stubs/pkg/__init__.pyi", true],
    ["tests/test_models.py", false],
    ["src/app/models_test.py", false],
    ["conftest.py", false],
    ["scripts/release.py", false],
    ["script/bootstrap.py", false],
    ["tools/gen.py", false],
    ["ci/check.py", false],
    [".github/actions/lint/main.py", false],
    ["setup.py", false],
    ["noxfile.py", false],
    ["docs/conf.py", false],
    ["docs/source/conf.py", false],
    ["doc/source/conf.py", false],
    ["docs/_ext/directive.py", false],
  ])("counts %s as Python source: %s", (path, expected) => {
    expect(signalEvidence(signal!, scanOf([path]))).toEqual(expected ? [path] : []);
  });
});

describe("nearMiss", () => {
  const python = packMatch("python");

  it("counts the files a pack looks for by the exclude glob that left each out, most first", () => {
    const files = [
      ...["a", "b", "c"].map(name => `scripts/${name}.py`),
      ...["a", "b", "c", "d", "e", "f"].map(name => `tests/test_${name}.py`),
    ];
    expect(nearMiss(python, scanOf(files))).toEqual({ fileCount: 9, excludedBy: [{ glob: "tests/", fileCount: 6 }, { glob: "scripts/", fileCount: 3 }] });
  });

  it("counts a file under the first of the pack's excludes that catches it, and ties in the pack's order", () => {
    const files = ["src/app/models_test.py", "src/app/test_views.py", "src/tests/test_api.py"];
    expect(nearMiss(python, scanOf(files))).toEqual({
      fileCount: 3,
      excludedBy: [{ glob: "tests/", fileCount: 1 }, { glob: "test_*.py", fileCount: 1 }, { glob: "*_test.py", fileCount: 1 }],
    });
  });

  it("counts a file two signals look for once, under the excludes of the signal that names it most closely", () => {
    // The Complexity pack's PHP signal excludes *.blade.php, which its Blade signal looks for: tests/ is why it is
    // skipped. The first signal that matches, PHP, would say *.blade.php.
    expect(nearMiss(packMatch("complexity"), scanOf(["tests/view.blade.php"]))).toEqual({ fileCount: 1, excludedBy: [{ glob: "tests/", fileCount: 1 }] });
  });

  it("tells an exclude anchored at the root from one at any depth, as .gitignore writes them", () => {
    const match = { any: [{ files: ["**/*.py"], exclude: ["tests/**", "**/tests/**"], label: "*.py files" }] };
    expect(nearMiss(match, scanOf(["tests/a.py", "src/tests/b.py"]))).toEqual({
      fileCount: 2,
      excludedBy: [{ glob: "/tests/", fileCount: 1 }, { glob: "tests/", fileCount: 1 }],
    });
  });

  it("is undefined when none of its files are there, and for a dependency signal", () => {
    expect(nearMiss(python, scanOf(["main.go", "README.md"]))).toBeUndefined();
    expect(nearMiss({ any: [{ dependencies: { ecosystem: "pypi", names: ["django"] } }] }, scanOf(["tests/test_views.py"]))).toBeUndefined();
  });
});

describe("packLooksFor", () => {
  it("names each file glob and dependency once, as a person reads the glob", () => {
    expect(packLooksFor(packMatch("typescript"))).toEqual({ files: ["*.ts", "*.mts", "*.cts", "*.tsx"], dependencies: ["typescript"] });
  });
});

describe("fileEndings", () => {
  it("counts files by ending, lowercased, most first and then alphabetically", () => {
    const files = ["a.py", "src/B.PY", "src/c.py", "README.md", "pyproject.toml"];
    expect(fileEndings(scanOf(files))).toEqual([{ ending: ".py", fileCount: 3 }, { ending: ".md", fileCount: 1 }, { ending: ".toml", fileCount: 1 }]);
  });

  it("leaves out files with no ending", () => {
    expect(fileEndings(scanOf(["Makefile", "docker/Dockerfile", ".gitignore", "notes."]))).toEqual([]);
  });
});

describe("scanRepository's folders not scanned", () => {
  it("counts, under Git, the listed files in each folder it does not enter, and never lists Git-ignored ones", async () => {
    const root = await temporaryDirectory("rerail-unseen-");
    writeFiles(root, {
      ".gitignore": "local/\n",
      ".rerail/rules/own.json": "{}\n",
      "fixtures/app.py": "app = None\n",
      "testdata/sample.py": "sample = None\n",
      ".venv/lib/site.py": "site = None\n",
      "build/generated.py": "generated = None\n",
      "build/more.py": "more = None\n",
      "local/output.py": "output = None\n",
      "notes.md": "notes\n",
    });
    execFileSync("git", ["-C", root, "init", "-q"]);
    const found = scanRepository(root);
    expect(found.files).toEqual([".gitignore", "notes.md"]);
    expect(found.git).toBe(true);
    // .rerail is skipped too, but holds no project code, so it is not named.
    expect(found.notScanned).toEqual([
      { folder: "build", fileCount: 2 },
      { folder: ".venv", fileCount: 1 },
      { folder: "fixtures", fileCount: 1 },
      { folder: "testdata", fileCount: 1 },
    ]);
  });

  it("names, outside Git, the folders it walked past without entering them, and never version control's", async () => {
    const root = await temporaryDirectory("rerail-unseen-walk-");
    writeFiles(root, { ".hg/store/data": "\n", "fixtures/app.py": "app = None\n", "node_modules/pkg/index.js": "\n", "notes.md": "notes\n" });
    const found = scanRepository(root);
    expect(found.files).toEqual(["notes.md"]);
    expect(found.git).toBe(false);
    expect(found.stoppedEarly).toBe(false);
    expect(found.notScanned).toEqual([{ folder: "fixtures" }, { folder: "node_modules" }]);
  });
});

describe("dependency manifests", () => {
  it("reads npm, PyPI and Composer dependencies, each named as its ecosystem compares names, and a manifest it cannot read names nothing", async () => {
    const root = await temporaryDirectory("rerail-manifests-");
    writeFiles(root, {
      "web/package.json": JSON.stringify({ devDependencies: { typescript: "^5.9.0" } }),
      "web/composer.json": JSON.stringify({ require: { "Laravel/Framework": "^11.0", php: "^8.3" }, "require-dev": { "pestphp/pest": "^3" } }),
      "api/requirements-dev.txt": "# tools\n-r requirements.txt\n--index-url https://example.invalid\nDjango_REST.framework>=3.15 ; python_version > '3.9'  # api\n\n",
      "api/pyproject.toml": "[project]\nname = \"api\"\ndependencies = [\n  \"FastAPI>=0.115\",  # web\n]\n\n[project.optional-dependencies]\ntest = [\"pytest\"]\n",
      "worker/pyproject.toml": "[tool.poetry.dependencies]\npython = \"^3.12\"\ncelery = { version = \"^5.4\", extras = [\"redis\"] }\n\n[tool.poetry.group.dev.dependencies]\n\"Ruff\" = \"*\"\n",
      // Poetry before 1.2 keeps development tools here.
      "legacy/pyproject.toml": "[tool.poetry.dependencies]\npython = \"^3.9\"\n\n[tool.poetry.dev-dependencies]\nDjango-Stubs = \"^4.2\"\n",
      "broken/pyproject.toml": "[project\ndependencies = [\"numpy\"]\n",
    });

    const { dependencies } = scanRepository(root);
    expect(Object.fromEntries(dependencies.get("pypi")!)).toEqual({
      "django-rest-framework": ["api/requirements-dev.txt"],
      fastapi: ["api/pyproject.toml"],
      pytest: ["api/pyproject.toml"],
      celery: ["worker/pyproject.toml"],
      ruff: ["worker/pyproject.toml"],
      "django-stubs": ["legacy/pyproject.toml"],
    });
    expect(Object.fromEntries(dependencies.get("composer")!)).toEqual({
      "laravel/framework": ["web/composer.json"], php: ["web/composer.json"], "pestphp/pest": ["web/composer.json"],
    });
    expect(Object.fromEntries(dependencies.get("npm")!)).toEqual({ typescript: ["web/package.json"] });
  });

  it("matches a dependency signal by the name its ecosystem compares, naming the manifest, at that manifest's folder", async () => {
    const root = await temporaryDirectory("rerail-pypi-match-");
    writeFiles(root, { "api/requirements.txt": "django-rest-framework==3.15.2\n", "api/app.py": "app = None\n" });
    const directory = writePack(await temporaryDirectory("rerail-pypi-pack-"), {
      format: "rerail.rule-pack/v1", id: "drf", name: "Django REST framework", category: "framework", covers: "c", reason: "r",
      match: { any: [{ dependencies: { ecosystem: "pypi", names: ["Django_REST_Framework"] } }] },
      rules: [{ id: "drf-cyclomatic", document: "rules/drf-cyclomatic.json", title: "t", group: "g" }],
    }, { "rules/drf-cyclomatic.json": { ...typescriptRule.rule, id: "drf-cyclomatic" } });

    expect(recommendRulePacks(root, readRulePacks([directory])).map(({ reason, folder }) => [reason, folder]))
      .toEqual([["matches the Django_REST_Framework dependency in api/requirements.txt", "api"]]);
  });
});

describe("the complexity pack's match", () => {
  const [complexity] = readRulePacks([complexityDirectory]);
  it.each([
    [{ "app/grade.py": "def grade(): pass\n" }, "matches *.py files in app", "app"],
    [{ "src/index.ts": "export {};\n", "lib/util.js": "module.exports = {};\n" }, "matches *.ts files in src and *.js files in lib", ""],
    [{ "app/Grade.php": "<?php\n", "resources/views/grade.blade.php": "<p></p>\n" }, "matches *.php files in app and *.blade.php files in resources/views", ""],
    [{ "crates/core/src/lib.rs": "pub fn f() {}\n" }, "matches *.rs files in crates/core/src", "crates/core/src"],
    [{ "web/src/App.vue": "<template></template>\n" }, "matches *.vue files in web/src", "web/src"],
    [{ "service/src/main/java/com/example/Plan.java": "class Plan {}\n" }, "matches *.java files in service/src/main/java/com/example", "service/src/main/java/com/example"],
  ])("fits Python, TypeScript, JavaScript, PHP, Blade, Rust, Vue and Java source: %j", async (files, reason, folder) => {
    const root = await temporaryDirectory("rerail-complexity-match-");
    writeFiles(root, files);
    expect(recommendRulePacks(root, [complexity!]).map(found => [found.reason, found.folder])).toEqual([[reason, folder]]);
  });

  it("does not fit a repository whose only such files are tests", async () => {
    const root = await temporaryDirectory("rerail-complexity-tests-");
    writeFiles(root, {
      "tests/test_grade.py": "def test(): pass\n",
      "src/index.test.ts": "export {};\n",
      "tests/Feature/GradeTest.php": "<?php\n",
      "app/GradeTest.php": "<?php\n",
      "tests/views/grade.blade.php": "<p></p>\n",
      "tests/grade.rs": "fn f() {}\n",
      "src/__tests__/Grade.vue": "<template></template>\n",
      "src/test/java/com/example/Grades.java": "class Grades {}\n",
      "src/main/java/com/example/GradeTest.java": "class GradeTest {}\n",
      "main.go": "package main\n",
    });
    expect(recommendRulePacks(root, [complexity!])).toEqual([]);
  });
});

describe("recommendRulePacks", () => {
  const reasons = (root: string, from: readonly RulePack[]) =>
    recommendRulePacks(root, from).map(({ pack: found, ruleCount, reason, folder }) => [found.name, ruleCount, reason, folder]);

  it("picks a TypeScript pack for a TypeScript repository from its files and package.json, with the reason", async () => {
    const root = await temporaryDirectory("rerail-acme-web-");
    writeFiles(root, {
      "package.json": JSON.stringify({ name: "acme-web", dependencies: { react: "^19.0.0" }, devDependencies: { typescript: "^5.9.0" } }),
      "web/src/App.tsx": "export function App() { return null; }\n",
      "src/server.ts": "export const port = 3000;\n",
      "tests/fixtures/legacy.py": "print(1)\n",
      "node_modules/left-pad/index.ts": "export {};\n",
    });
    execFileSync("git", ["init", "-q", root]);

    expect(reasons(root, await withTestPacks())).toEqual([["TypeScript", 1, "matches the typescript dependency in package.json and *.ts files in src", ""]]);
  });

  it("picks a repository pack only for the repository it matches, after the language packs, for the whole repository", async () => {
    const root = await temporaryDirectory("rerail-acme-like-");
    writeFiles(root, {
      "api/acme_api/app.py": "app = None\n",
      "api/acme_api/routes/users.py": "router = None\n",
      "web/src/main.tsx": "export {};\n",
    });
    const withAcme = await withTestPacks(true);

    // A language pack goes where its evidence is; a repository pack covers the whole repository.
    expect(reasons(root, withAcme)).toEqual([
      ["TypeScript", 1, "matches *.tsx files in web/src", "web/src"],
      ["acme-api", 1, "matches the acme_api package in api/acme_api", ""],
    ]);
    expect(reasons(root, await withTestPacks())).toEqual([["TypeScript", 1, "matches *.tsx files in web/src", "web/src"]]);
  });

  it("counts only the rules a pack starts on, and never recommends a pack whose rules all start off", async () => {
    const root = await temporaryDirectory("rerail-rules-off-");
    writeFiles(root, { "src/server.ts": "export const port = 3000;\n" });
    const directory = await temporaryDirectory("rerail-rules-off-packs-");
    const rule = (id: string, on: boolean) => ({ id, document: `rules/${id}.json`, title: "Keep functions simple", group: "TypeScript", on });
    const definition = (id: string, rules: ReturnType<typeof rule>[]) =>
      writePack(directory, {
        format: "rerail.rule-pack/v1", id, name: id, category: "language", covers: "c", reason: "r",
        match: { any: [{ files: ["**/*.ts"], label: "*.ts files" }] }, rules,
      }, Object.fromEntries(rules.map(listed => [listed.document, { ...typescriptRule.rule, id: listed.id }])));
    const mixed = definition("mixed", [rule("mixed-on", true), rule("mixed-off", false)]);
    const off = definition("off", [rule("off-one", false), rule("off-two", false)]);

    expect(reasons(root, readRulePacks([mixed, off]))).toEqual([["mixed", 1, "matches *.ts files in src", "src"]]);
  });

  it("places a pack at the folder holding every manifest that matched, naming the shallowest in the reason", async () => {
    const root = await temporaryDirectory("rerail-two-manifests-");
    const typescriptManifest = JSON.stringify({ devDependencies: { typescript: "^5.9.0" } });
    writeFiles(root, {
      "packages/web/admin/package.json": typescriptManifest,
      "packages/web/package.json": typescriptManifest,
      "packages/web/README.md": "web\n",
      "api/app.py": "print(1)\n",
    });

    const from = await withTestPacks();
    expect(reasons(root, from)).toEqual([["TypeScript", 1, "matches the typescript dependency in packages/web/package.json", "packages/web"]]);
    writeFiles(root, { "tools/build.ts": "export {};\n" });
    expect(recommendRulePacks(root, from).map(({ folder }) => folder)).toEqual([""]);
  });

  it("recommends nothing for a stack no matching pack covers, outside Git and ignoring dependency folders", async () => {
    const root = await temporaryDirectory("rerail-python-");
    writeFiles(root, { "app/main.py": "print(1)\n", "pyproject.toml": "[project]\n", ".venv/lib/site.ts": "export {};\n", "go.mod": "module shop\n" });
    expect(recommendRulePacks(root, await withTestPacks())).toEqual([]);
  });

  it("ignores tracked files deleted from the worktree", async () => {
    const root = await temporaryDirectory("rerail-deleted-ts-");
    writeFiles(root, { "app/main.py": "print(1)\n", "legacy/index.ts": "export {};\n" });
    execFileSync("git", ["init", "-q", root]);
    execFileSync("git", ["-C", root, "add", "app/main.py", "legacy/index.ts"]);
    rmSync(join(root, "legacy/index.ts"));

    expect(recommendRulePacks(root, await withTestPacks())).toEqual([]);
  });

  it("ignores tracked files a sparse checkout leaves off disk, and counts them once the checkout includes them", async () => {
    const root = await temporaryDirectory("rerail-sparse-");
    writeFiles(root, { "README.md": "hi\n", "api/acme_api/app.py": "app = None\n", "web/src/main.ts": "export {};\n" });
    const withAcme = await withTestPacks(true);
    const git = (...args: string[]) => execFileSync("git", ["-C", root, ...args], { stdio: "pipe" });
    git("init", "-q");
    git("add", "README.md", "api/acme_api/app.py", "web/src/main.ts");
    git("-c", "user.name=Rerail", "-c", "user.email=rerail@example.invalid", "commit", "-q", "-m", "base");
    git("sparse-checkout", "set", "--no-cone", "/README.md");

    expect(recommendRulePacks(root, withAcme)).toEqual([]);
    git("sparse-checkout", "set", "--no-cone", "/README.md", "/api/");
    expect(recommendRulePacks(root, withAcme).map(({ pack: found }) => found.id)).toEqual(["acme-api"]);
  });

  it("never recommends a pack without rules, even where its match fits", async () => {
    const root = await temporaryDirectory("rerail-empty-pack-");
    writeFiles(root, { "web/src/App.jsx": "export const App = () => null;\n" });
    const empty = writePack(await temporaryDirectory("rerail-empty-pack-def-"), {
      format: "rerail.rule-pack/v1", id: "acme-jsx", name: "acme-jsx", category: "framework",
      covers: "No rules yet: every port is a candidate.", reason: "matches JSX",
      match: { any: [{ files: ["**/*.jsx"], label: "*.jsx files" }] },
      rules: [],
    }, {});
    const loaded = readRulePacks([empty]);

    expect(loaded.map(found => [found.id, found.rules.length])).toEqual([["acme-jsx", 0]]);
    expect(recommendRulePacks(root, loaded)).toEqual([]);
  });

  it("lets the daemon reuse a repository's recommendations for a minute, then scans it again", async () => {
    const root = await temporaryDirectory("rerail-recommend-cache-");
    writeFiles(root, { "app/main.py": "print(1)\n" });
    const first = cachedRecommendRulePacks(root, 0);
    expect(cachedRecommendRulePacks(root, RECOMMENDATION_CACHE_MS - 1)).toBe(first);
    const rescanned = cachedRecommendRulePacks(root, RECOMMENDATION_CACHE_MS);
    expect(rescanned).not.toBe(first);
    expect(cachedRecommendRulePacks(root, 2 * RECOMMENDATION_CACHE_MS - 1)).toBe(rescanned);
  });

  it("scans again within the minute once a pack is installed", async () => {
    const root = await temporaryDirectory("rerail-recommend-installed-");
    writeFiles(root, { "app/main.ts": "export const one = 1;\n" });
    try {
      expect(cachedRecommendRulePacks(root, 0)).toEqual([]);
      installPack("typescript");
      expect(cachedRecommendRulePacks(root, 1).map(found => found.pack.id)).toEqual(["typescript"]);
    } finally {
      removeInstalledPacks();
    }
  }, 120_000);

  it("reads no package.json that is a symlink, outside the repository or to a device, and none larger than 1 MiB", async context => {
    const parent = await temporaryDirectory("rerail-manifest-guard-");
    const typescriptManifest = JSON.stringify({ devDependencies: { typescript: "5.9.0" } });
    writeFiles(parent, { "outside/package.json": typescriptManifest });
    const root = join(parent, "repo");
    writeFiles(root, {
      "app/main.py": "print(1)\n",
      // Valid JSON that names typescript, padded past the cap.
      "big/package.json": `${typescriptManifest.slice(0, -1)}, "padding": "${"x".repeat(1024 * 1024)}"}`,
    });
    execFileSync("git", ["init", "-q", root]);
    execFileSync("git", ["-C", root, "add", "app/main.py", "big/package.json"]);
    const from = await withTestPacks();
    expect(recommendRulePacks(root, from)).toEqual([]);

    // The links last, since a Windows machine that cannot make a file link skips the rest of the test here.
    mkdirSync(join(root, "linked"));
    mkdirSync(join(root, "device"));
    symlinkOrSkip(context, join(parent, "outside/package.json"), join(root, "linked/package.json"));
    symlinkOrSkip(context, "/dev/zero", join(root, "device/package.json"));
    execFileSync("git", ["-C", root, "add", "linked/package.json", "device/package.json"]);
    expect(recommendRulePacks(root, from)).toEqual([]);
    writeFileSync(join(root, "package.json"), typescriptManifest);
    expect(recommendRulePacks(root, from).map(({ pack: found, reason }) => [found.id, reason])).toEqual([["lang-ts", "matches the typescript dependency in package.json"]]);
  });
});

describe("rule pack API", () => {
  it("lists the installed packs with their versions, recommends an installed TypeScript pack for a TypeScript checkout, and tags their rules with their pack", async () => {
    const root = realpathSync(await temporaryDirectory("rerail-rule-pack-api-"));
    const checkout = join(root, "web-app");
    writeFiles(checkout, { "src/main.ts": "export {};\n" });
    execFileSync("git", ["init", "-q", checkout]);
    const databasePath = join(root, "rerail.sqlite");
    const database = openRerailDatabase(databasePath);
    let repositoryKey: string;
    try {
      repositoryKey = recordCheckout(database, checkout, "person").repositoryKey;
    } finally {
      database.$client.close();
    }
    const stores = new DatabaseApiStores(databasePath, {
      health: () => ({ pid: process.pid, database: { path: databasePath, exists: true }, native: { ok: true } }),
      origin: () => "http://127.0.0.1:4737",
    });
    const app = createRerailApi(stores, operations, { version: "0.0.0-test" });
    const rerailRules = z.object({ rules: z.array(z.object({ rule: z.object({ id: z.string() }), packId: z.string().nullable() })) });
    const get = async <T>(url: string, schema: z.ZodType<T>): Promise<T> => schema.parse(await (await app.request(url)).json());
    const recommendations = `/api/rule-packs/recommendations?checkout=${encodeURIComponent(checkout)}`;
    try {
      // Core ships no packs: before any is installed there is nothing to list, recommend or run.
      expect(await get("/api/rule-packs", rulePackListSchema)).toEqual({ packs: [], skipped: [] });
      expect((await get(recommendations, rulePackRecommendationsSchema)).recommendations).toEqual([]);
      expect((await get("/api/rerail-rules", rerailRules)).rules).toEqual([]);

      installPack("typescript");
      installPack("complexity");
      const [typescript, complexity] = ["typescript", "complexity"].map(id => readRulePacks([repositoryPath("packs", id)])[0]!);
      const version = (id: string): string => (JSON.parse(readFileSync(repositoryPath("packs", id, "package.json"), "utf8")) as { version: string }).version;

      const listed = await get("/api/rule-packs", rulePackListSchema);
      expect(listed.skipped, JSON.stringify(listed.skipped)).toEqual([]);
      expect(listed.packs.map(found => [found.id, found.version, found.rules.length]))
        .toEqual([["complexity", version("complexity"), complexity!.rules.length], ["typescript", version("typescript"), typescript!.rules.length]]);
      const cyclomatic = complexity!.rules.find(rule => rule.id === "complexity-cyclomatic-typescript")!;
      expect(listed.packs[0]!.rules.find(rule => rule.id === "complexity-cyclomatic-typescript"))
        .toEqual({ id: "complexity-cyclomatic-typescript", kind: "code", title: cyclomatic.title, group: "Complexity", mode: "steer", on: true, examples: cyclomatic.examples, tags: ["complexity"], dimensions: { risk: "maintainability", layer: "code", severity: "low" } });

      expect(await get(recommendations, rulePackRecommendationsSchema)).toEqual({
        repositoryKey, checkoutPath: checkout,
        recommendations: [
          { packId: "complexity", ruleCount: complexity!.rules.filter(rule => rule.on).length, reason: "matches *.ts files in src", folder: "src" },
          { packId: "typescript", ruleCount: typescript!.rules.filter(rule => rule.on).length, reason: "matches *.ts files in src", folder: "src" },
        ],
      });

      const { rules } = await get("/api/rerail-rules", rerailRules);
      const packOf = Object.fromEntries(rules.map(listedRule => [listedRule.rule.id, listedRule.packId]));
      expect(packOf["complexity-cyclomatic-typescript"]).toBe("complexity");
      expect(packOf[typescript!.rules[0]!.id]).toBe("typescript");
    } finally {
      stores.close();
    }
  }, 120_000);

  it("lists the packs published on npm, installed or not, each suggested for the checkout where it fits, and reads npm only for a person", async () => {
    const root = realpathSync(await temporaryDirectory("rerail-published-packs-api-"));
    const checkout = join(root, "web-app");
    writeFiles(checkout, { "package.json": JSON.stringify({ dependencies: { react: "19.0.0" } }), "src/App.tsx": "export {};\n" });
    execFileSync("git", ["init", "-q", checkout]);
    const databasePath = join(root, "rerail.sqlite");
    const database = openRerailDatabase(databasePath);
    let repositoryKey: string;
    try {
      repositoryKey = recordCheckout(database, checkout, "person").repositoryKey;
    } finally {
      database.$client.close();
    }
    const [complexity, react, vue] = ["complexity", "react", "vue"].map(id => readRulePacks([repositoryPath("packs", id)])[0]!);
    const listed = (pack: RulePack, version: string, ruleCount: number, risks: PublishedRulePack["risks"] = {}) => ({ pack, packageName: `@neralabs/rerail-pack-${pack.id}`, version, ruleCount, risks });
    const refreshes: boolean[] = [];
    let npm: PublishedRulePacks = { packs: [listed(complexity!, "9.0.0", 7), listed(react!, "0.1.12", 32, { correctness: 3, performance: 2 }), listed(vue!, "0.1.8", 21)], readAt: 1_000 };
    const stores = new DatabaseApiStores(databasePath, {
      health: () => ({ pid: process.pid, database: { path: databasePath, exists: true }, native: { ok: true } }),
      origin: () => "http://127.0.0.1:4737",
      publishedRulePacks: { read: async refresh => { refreshes.push(refresh); return npm; } },
    });
    const app = createRerailApi(stores, operations, { version: "0.0.0-test" });
    const published = `/api/rule-packs/published?checkout=${encodeURIComponent(checkout)}`;
    const get = async (url: string) => publishedRulePacksSchema.parse(await (await app.request(url)).json());
    try {
      installPack("complexity");
      const pack = (found: RulePack) => ({
        id: found.id, name: found.name, category: found.category, languages: [...found.languages], covers: found.covers, publisher: "rerail", packageName: `@neralabs/rerail-pack-${found.id}`,
      });
      expect(await get(published)).toEqual({
        repositoryKey, checkoutPath: checkout, readAt: 1_000,
        packs: [
          // Installed at this repository's version, so not the one npm has.
          { ...pack(complexity!), version: "9.0.0", ruleCount: 7, risks: {}, installedVersion: JSON.parse(readFileSync(repositoryPath("packs", "complexity", "package.json"), "utf8")).version, reason: "matches *.ts files in src", folder: "src" },
          { ...pack(react!), version: "0.1.12", ruleCount: 32, risks: { correctness: 3, performance: 2 }, installedVersion: null, reason: "matches the react dependency in package.json", folder: "" },
          { ...pack(vue!), version: "0.1.8", ruleCount: 21, risks: {}, installedVersion: null },
        ],
      });

      npm = { unread: "could not reach the npm registry (https://registry.npmjs.org, ENOTFOUND): its host name did not resolve: check the registry address (`npm config get registry`) and your DNS. `npm ping` checks that npm can reach the registry." };
      expect(await get(published)).toEqual({ repositoryKey, checkoutPath: checkout, readAt: null, unread: npm.unread, packs: [] });
      expect(refreshes).toEqual([true, true]);

      // A coding agent's read never asks npm.
      const mcp = createRerailMcpHandler(stores, operations, { version: "0.0.0-test" });
      const response = await mcp(new Request("http://localhost:4737/mcp", {
        method: "POST",
        headers: { host: "localhost:4737", "content-type": "application/json", accept: "application/json, text/event-stream", [CALLER_CWD_HEADER]: encodeURIComponent(checkout) },
        body: JSON.stringify({ jsonrpc: "2.0", id: 1, method: "tools/call", params: { name: "rule_packs_published", arguments: {} } }),
      }));
      expect(((await response.json()) as { result: { structuredContent: unknown } }).result.structuredContent).toMatchObject({ readAt: null, packs: [] });
      expect(refreshes).toEqual([true, true, false]);
    } finally {
      removeInstalledPacks();
      stores.close();
    }
  }, 120_000);

  it("marks each pack a checkout's .rerail/packs.json lists by path with that path, with or without its own pack.json, and returns its rules' tags", async () => {
    const root = realpathSync(await temporaryDirectory("rerail-rule-pack-api-listed-"));
    const checkout = join(root, "web-app");
    const tagged = (id: string, tags: string[]) => JSON.stringify({
      format: "rerail.policy/v1", id, revision: 1, mode: "steer", description: `Keep ${id} out.`, tags, scope: { include: ["**/*.py"], exclude: [] },
      clauses: [{ id: "needle", violation: { code: "N", anchor: "witness.span", message: "No" }, forbid: { regex: { pattern: "NEEDLE", source: "file.content" } } }],
    });
    writeFiles(checkout, {
      ".rerail/packs.json": JSON.stringify({ schema: "rerail.packs/1", packs: [{ path: "api/.rerail" }, { path: "tools/house", folders: ["tools"] }] }),
      ".rerail/rules/own.json": tagged("own", ["naming"]),
      "api/.rerail/rules/api-rule.json": tagged("api-rule", ["http", "error-handling"]),
      "tools/house/pack.json": JSON.stringify({
        format: "rerail.rule-pack/v1", id: "house", name: "House", category: "repository", languages: ["python"], covers: "c", reason: "r",
        match: { any: [{ files: ["**/*.py"], label: "*.py files" }] }, rules: [{ id: "house-rule", document: "rules/house-rule.json", title: "t", group: "g", tags: ["secrets"] }],
      }),
      "tools/house/rules/house-rule.json": tagged("house-rule", ["logging"]),
      "tools/house/package.json": JSON.stringify({ name: "rerail-pack-house", version: "0.1.0", files: ["pack.json", "rules"], peerDependencies: { "@neralabs/rerail": ">=0.0.0-0" } }),
    });
    execFileSync("git", ["init", "-q", checkout]);
    const databasePath = join(root, "rerail.sqlite");
    const database = openRerailDatabase(databasePath);
    try {
      recordCheckout(database, checkout, "person");
    } finally {
      database.$client.close();
    }
    const stores = new DatabaseApiStores(databasePath, {
      health: () => ({ pid: process.pid, database: { path: databasePath, exists: true }, native: { ok: true } }),
      origin: () => "http://127.0.0.1:4737",
    });
    try {
      const app = createRerailApi(stores, operations, { version: "0.0.0-test" });
      const listed = rulePackListSchema.parse(await (await app.request(`/api/rule-packs?checkout=${encodeURIComponent(checkout)}`)).json());
      expect(listed.skipped, JSON.stringify(listed.skipped)).toEqual([]);
      const shown = listed.packs.map(({ id, publisher, repositoryPath, languages, rules }) => ({ id, publisher, repositoryPath, languages, tags: rules.map(rule => [rule.id, rule.tags]) }));
      expect(shown).toEqual(expect.arrayContaining([
        // A folder of rules: its documents' tags, and the languages its rules read, as it states none. A folder with
        // pack.json: the pack's tags and languages, which pack.json gives in place of the document's.
        { id: "api-rerail", publisher: "folder", repositoryPath: "api/.rerail", languages: ["python"], tags: [["api-rule", ["http", "error-handling"]]] },
        { id: "house", publisher: expect.any(String) as string, repositoryPath: "tools/house", languages: ["python"], tags: [["house-rule", ["secrets"]]] },
        // The checkout's own rules are no pack the file lists.
        { id: "worktree", publisher: "worktree", repositoryPath: undefined, languages: ["python"], tags: [["own", ["naming"]]] },
      ]));
      expect(listed.packs).toHaveLength(3);
    } finally {
      stores.close();
    }
  });

  it("names each pack left out by a list of installed packs that is no JSON with a fixed reason, to the dashboard's API and to an agent's rule_packs_list", async () => {
    const root = realpathSync(await temporaryDirectory("rerail-rule-pack-api-list-"));
    const databasePath = join(root, "rerail.sqlite");
    const stores = new DatabaseApiStores(databasePath, {
      health: () => ({ pid: process.pid, database: { path: databasePath, exists: true }, native: { ok: true } }),
      origin: () => "http://127.0.0.1:4737",
    });
    try {
      installPack("complexity");
      const record = join(installedPacksPrefix(), "package.json");
      // The quote that opens the pack's spec damaged: the parser's message would quote the characters around it.
      writeFileSync(record, readFileSync(record, "utf8").replace('"@neralabs/rerail-pack-complexity": "', '"@neralabs/rerail-pack-complexity": #'));
      const reason = `${record} cannot be read: it is no JSON, so Rerail cannot tell which packs you installed; \`rerail packs add @neralabs/rerail-pack-complexity\` installs it as yours`;

      const listed = rulePackListSchema.parse(await (await createRerailApi(stores, operations, { version: "0.0.0-test" }).request("/api/rule-packs")).json());
      expect(listed.skipped.map(skipped => skipped.reason)).toEqual([reason]);
      const mcp = createRerailMcpHandler(stores, operations, { version: "0.0.0-test" });
      const response = await mcp(new Request("http://localhost:4737/mcp", {
        method: "POST",
        headers: { host: "localhost:4737", "content-type": "application/json", accept: "application/json, text/event-stream", [CALLER_CWD_HEADER]: encodeURIComponent(root) },
        body: JSON.stringify({ jsonrpc: "2.0", id: 1, method: "tools/call", params: { name: "rule_packs_list", arguments: {} } }),
      }));
      expect(((await response.json()) as { result: { structuredContent: unknown } }).result.structuredContent).toMatchObject({ skipped: [{ reason }] });
    } finally {
      removeInstalledPacks();
      stores.close();
    }
  });

  it("names a pack left out for its core range in the shape the dashboard's API and an agent's rule_packs_list promise", async () => {
    const root = realpathSync(await temporaryDirectory("rerail-rule-pack-api-core-range-"));
    const databasePath = join(root, "rerail.sqlite");
    const stores = new DatabaseApiStores(databasePath, {
      health: () => ({ pid: process.pid, database: { path: databasePath, exists: true }, native: { ok: true } }),
      origin: () => "http://127.0.0.1:4737",
    });
    try {
      installPackDirectory(thirdPartyPack(join(root, "copies"), "rerail-pack-acme", "acme", "0.3.0", "<0.1.0"), "rerail-pack-acme", undefined, "0.3.0");

      // The schema is strict: what the catalog keeps for itself about a skipped pack stays out of the answer.
      const listed = rulePackListSchema.parse(await (await createRerailApi(stores, operations, { version: "0.0.0-test" }).request("/api/rule-packs")).json());
      expect(listed.skipped.map(skipped => [skipped.packageName, skipped.reason.startsWith("it is for Rerail <0.1.0")])).toEqual([["rerail-pack-acme", true]]);
      const mcp = createRerailMcpHandler(stores, operations, { version: "0.0.0-test" });
      const response = await mcp(new Request("http://localhost:4737/mcp", {
        method: "POST",
        headers: { host: "localhost:4737", "content-type": "application/json", accept: "application/json, text/event-stream", [CALLER_CWD_HEADER]: encodeURIComponent(root) },
        body: JSON.stringify({ jsonrpc: "2.0", id: 1, method: "tools/call", params: { name: "rule_packs_list", arguments: {} } }),
      }));
      const answered = rulePackListSchema.parse(((await response.json()) as { result: { structuredContent: unknown } }).result.structuredContent);
      expect(answered.skipped.map(skipped => skipped.packageName)).toEqual(["rerail-pack-acme"]);
    } finally {
      removeInstalledPacks();
      stores.close();
    }
  });

  it("answers 503 for the published packs where the daemon reads no npm", async () => {
    const root = realpathSync(await temporaryDirectory("rerail-published-packs-none-"));
    const databasePath = join(root, "rerail.sqlite");
    const stores = new DatabaseApiStores(databasePath, {
      health: () => ({ pid: process.pid, database: { path: databasePath, exists: true }, native: { ok: true } }),
      origin: () => "http://127.0.0.1:4737",
    });
    try {
      const response = await createRerailApi(stores, operations, { version: "0.0.0-test" }).request(`/api/rule-packs/published?checkout=${encodeURIComponent(root)}`);
      expect(response.status).toBe(503);
    } finally {
      stores.close();
    }
  });
});
