import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, symlinkSync, writeFileSync } from "node:fs";
import type * as FileSystem from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, join, relative } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
vi.mock("node:fs", { spy: true });
vi.mock("../../../src/engine/rr/rr-runner.js", { spy: true });
import { ruleSyntaxStep } from "../../../src/cli/migration/steps/rule-syntax-step.js";
import { runMigrateCommand } from "../../../src/cli/migration/migrate-cli.js";
import { applyMigration, describeRerailPolicies, migrationWriter, planMigration, PORTED_ENGINE_VERSION, ruleSyntaxDiscovery, type MigrationOptions } from "../../../src/engine/index.js";
import { removeFolderSync } from "../../support/platform/remove-folder.js";

const roots: string[] = [];
afterEach(() => {
  vi.mocked(symlinkSync).mockReset();
  vi.mocked(writeFileSync).mockReset();
  vi.mocked(mkdtempSync).mockClear();
  vi.mocked(describeRerailPolicies).mockClear();
  for (const root of roots.splice(0)) removeFolderSync(root);
});

function folder(prefix: string): string {
  const root = realpathSync(mkdtempSync(join(tmpdir(), prefix)));
  roots.push(root);
  return root;
}

function put(root: string, path: string, text: string): void {
  mkdirSync(dirname(join(root, path)), { recursive: true });
  writeFileSync(join(root, path), text);
}

const HEAD = (id: string, scope: string): string => [
  `.policy "${id}" revision 1`,
  `.description "${id}."`,
  ".language typescript",
  ".mode steer",
  `.scope include "${scope}"`,
  "",
].join("\n");

/**
 * A repository as Rerail 0.2.7 left it: two nested repository packs listed by `.rerail/packs.json` (core range
 * `>=0.2.1`, scopes under their folders, fixtures read from `../cases/`), and rules in `.rerail/rules/` that were kept
 * in the database before. Each rule stands for one way the 0.3 language treats a 0.2 file.
 */
function repository(): string {
  const root = folder("rerail-rule-syntax-");
  execFileSync("git", ["init", "--quiet", "--initial-branch=main"], { cwd: root });
  put(root, ".rerail/packs.json", `${JSON.stringify({ schema: "rerail.packs/1", packs: [{ path: "app/.rerail" }, { path: "app/web/.rerail" }] }, null, 2)}\n`);
  for (const pack of ["app/.rerail", "app/web/.rerail"]) {
    put(root, `${pack}/package.json`, `${JSON.stringify({ name: "syn-pack", version: "0.1.0", peerDependencies: { "@neralabs/rerail": ">=0.2.1" } })}\n`);
  }
  // Loads on 0.3 and its tests pass: only `.engine` is added. A comment trails `.policy`; the file ends without a newline.
  put(root, "app/.rerail/rules/syn-no-legacy-import.rerail", `${HEAD("syn-no-legacy-import", "app/src/**/*.ts").replace(" revision 1\n", " revision 1 // keep me\n")}${[
    "// An import of the legacy module.",
    '.violation LegacyImport(at: node) "Import the client, not the legacy module."',
    'LegacyImport(n) :- kind(n, "import_statement"), field(n, "source", s), text(s, t), match(".*legacy.*", t).',
    ".test caught exactly",
    '    .fixture "app/src/a.ts" from "../cases/legacy/a.ts"',
    '    .expect LegacyImport at "app/src/a.ts":1',
    ".end",
  ].join("\n")}`);
  put(root, "app/.rerail/cases/legacy/a.ts", 'import x from "./legacy";\nimport y from "./client";\n');
  // 0.3 refuses `.guests off` and `text` of a line: the port loads and its tests pass.
  put(root, "app/.rerail/rules/syn-todo-in-source.rerail", `${HEAD("syn-todo-in-source", "app/src/**/*.ts")}${[
    ".guests off",
    '.violation TodoLeft(at: node) "Remove the TODO."',
    'TodoLeft(c) :- kind(c, "program"), docof(c, d), source(d, sp), text(sp, s), contains("TODO", s).',
    ".test caught exactly",
    '    .fixture "app/src/b.ts" from "../cases/todo/b.ts"',
    '    .expect TodoLeft at "app/src/b.ts":1',
    ".end",
    "",
  ].join("\n")}`);
  put(root, "app/.rerail/cases/todo/b.ts", "// TODO: remove\nexport const b = 1;\n");
  // The 0.2 guest model has no automatic port.
  put(root, "app/web/.rerail/rules/syn-role.rerail", `${HEAD("syn-role", "app/web/**/*.ts")}${[
    '.violation Fragment(at: node, r: symbol) "A {r} document."',
    'Fragment(c, r) :- kind(c, "program"), docof(c, d), doc_role(d, r), r != "primary".',
    "",
  ].join("\n")}`);
  // Loads on 0.3, but its test, written for 0.2's `src_line`, fails: 0.3 lists the empty line after a final newline.
  put(root, "app/web/.rerail/rules/syn-short-files.rerail", `${HEAD("syn-short-files", "app/web/**/*.ts")}${[
    '.violation ThreeLines(at: node) "A file of three lines."',
    'ThreeLines(c) :- kind(c, "program"), docof(c, d), k = count : { src_line(d, _, _) }, k = 3.',
    ".test counted exactly",
    '    .fixture "app/web/c.ts" ```',
    "        const a = 1;",
    "",
    "        const b = 2;",
    "    ```",
    '    .expect ThreeLines at "app/web/c.ts":1',
    ".end",
    "",
  ].join("\n")}`);
  // A rule moved out of the database, with no tests; CRLF line ends.
  put(root, ".rerail/rules/syn-untested.rerail", `${HEAD("syn-untested", "**/*.ts")}.violation Any(at: node) "x"\nAny(n) :- kind(n, "debugger_statement").\n`.replaceAll("\n", "\r\n"));
  return root;
}

function options(root: string): MigrationOptions {
  return { home: folder("rerail-rule-syntax-home-"), repository: root, steps: [ruleSyntaxStep], repositoryFiles: true, coreVersion: "0.3.3" };
}

/** One listed pack with an include and a valid fixture, plus an independently refused repository rule. */
function smallRepository(): { root: string; files: string[] } {
  const root = folder("rerail-rule-discovery-");
  execFileSync("git", ["init", "--quiet", "--initial-branch=main"], { cwd: root });
  put(root, ".rerail/packs.json", JSON.stringify({ schema: "rerail.packs/1", packs: [{ path: "tools/.rerail" }] }));
  put(root, "tools/.rerail/package.json", JSON.stringify({ name: "syn-pack", version: "0.1.0", peerDependencies: { "@neralabs/rerail": ">=0.2.1" } }));
  const sources = {
    "tools/.rerail/rules/lib/check.rerail": '.decl hits(n: node)\nhits(n) :- kind(n, "debugger_statement").\n',
    "tools/.rerail/rules/valid.rerail": `${HEAD("valid", "**/*.ts")}.guests off\n#include "lib/check.rerail"\n.violation V(at: node) "x"\nV(n) :- hits(n).\n.test caught exactly\n.fixture "a.ts" \`\`\`\n    debugger;\n\`\`\`\n.expect V at "a.ts":1\n.end\n`,
    ".rerail/rules/invalid.rerail": `${HEAD("invalid", "**/*.ts")}.guests off\n.violation V(at: node) "x"\nV(n) :- kind(n, "program"), missing_helper(n).\n`,
  };
  for (const [path, source] of Object.entries(sources)) put(root, path, source);
  return { root, files: Object.keys(sources).map(path => join(root, path)) };
}

describe("rerail migrate's rule-syntax step", () => {
  it.each([undefined, false])("does no native validation in repeated machine-only plans, applies or CLI modes (consent: %s)", async repositoryFiles => {
    const { root, files } = smallRepository();
    const home = folder("rerail-rule-discovery-home-");
    const before = files.map(path => readFileSync(path, "utf8"));
    const base: MigrationOptions = {
      home, repository: root, coreVersion: "0.3.3", steps: [ruleSyntaxStep],
      ...repositoryFiles === undefined ? {} : { repositoryFiles },
    };
    vi.mocked(describeRerailPolicies).mockClear();
    for (const document of [await planMigration(base), await planMigration(base), await applyMigration(base)]) {
      expect(document.steps[0]).toMatchObject({ pending: true, applied: false, files: [], items: [], deferred: expect.stringContaining("Native rule-language validation is deferred") });
      expect(document.pending).toBe(false);
    }
    for (const args of [["--dry-run"], ["--check"], ["--apply"]]) {
      const output: string[] = [];
      expect(await runMigrateCommand(args, { cwd: root, env: { RERAIL_HOME: home }, steps: [ruleSyntaxStep], out: { write: text => output.push(String(text)) } })).toBe(0);
      expect(output.join("")).toContain("Rule files in the repository: validation deferred");
      expect(output.join("")).not.toContain("Rule files in the repository: nothing to do");
    }
    expect(vi.mocked(describeRerailPolicies).mock.calls).toHaveLength(0);
    expect(files.map(path => readFileSync(path, "utf8"))).toEqual(before);
  });

  it("native-validates explicit repository work and refuses an invalid rule before any write", async () => {
    const { root } = smallRepository();
    const invalid = join(root, ".rerail/rules/invalid.rerail");
    const before = readFileSync(invalid, "utf8");
    vi.mocked(describeRerailPolicies).mockClear();
    const writes: number[] = [];
    const document = await applyMigration(options(root), { beforeWrite: () => writes.push(vi.mocked(describeRerailPolicies).mock.calls.length) });
    expect(writes.length).toBeGreaterThan(0);
    expect(writes.every(calls => calls > 0)).toBe(true);
    expect(document.steps[0]!.deferred).toBeUndefined();
    expect(document.steps[0]!.items).toEqual(expect.arrayContaining([
      expect.objectContaining({ id: "valid", outcome: "rewrite" }),
      expect.objectContaining({ id: "invalid", outcome: "refuse", reason: expect.stringContaining("missing_helper") }),
    ]));
    expect(readFileSync(join(root, "tools/.rerail/rules/valid.rerail"), "utf8")).toContain(`.engine "${PORTED_ENGINE_VERSION}"`);
    expect(readFileSync(invalid, "utf8")).toBe(before);
  }, 120_000);

  it.each([undefined, "discover"] as const)("validates direct step application, including an initially %s plan", async repositoryPlanning => {
    const { root, files } = smallRepository();
    const writes: number[] = [];
    const context = {
      home: folder("rerail-rule-direct-home-"), repository: root, coreVersion: "0.3.3", env: {},
      answers: new Map<string, string>(), allRepositories: false,
      ...repositoryPlanning === undefined ? {} : { repositoryPlanning },
      writer: migrationWriter(() => writes.push(vi.mocked(describeRerailPolicies).mock.calls.length)),
    };
    vi.mocked(describeRerailPolicies).mockClear();
    const plan = await ruleSyntaxStep.plan(context);
    if (repositoryPlanning === "discover") expect(vi.mocked(describeRerailPolicies).mock.calls).toHaveLength(0);
    else expect(vi.mocked(describeRerailPolicies).mock.calls.length).toBeGreaterThan(0);
    const invalid = readFileSync(files[2]!, "utf8");
    const result = await ruleSyntaxStep.apply(context, plan);
    expect(writes.length).toBeGreaterThan(0);
    expect(writes.every(calls => calls > 0)).toBe(true);
    expect(result.items).toEqual(expect.arrayContaining([expect.objectContaining({ id: "invalid", outcome: "refuse" })]));
    expect(readFileSync(files[2]!, "utf8")).toBe(invalid);
  }, 120_000);

  it("ports what 0.3 refuses, stamps what it loads, and refuses each file it cannot port with why", async () => {
    const root = repository();
    const refused = ["app/web/.rerail/rules/syn-role.rerail", "app/web/.rerail/rules/syn-short-files.rerail"];
    const before = new Map(refused.map(path => [path, readFileSync(join(root, path), "utf8")]));
    expect(ruleSyntaxDiscovery(root, "0.3.3").needingPort).toBe(5);

    const plan = await planMigration(options(root));
    const [step] = plan.steps;
    expect(Object.fromEntries(step!.items.map(item => [item.id, item.outcome]))).toEqual({
      "syn-no-legacy-import": "rewrite",
      "syn-todo-in-source": "rewrite",
      "syn-role": "refuse",
      "syn-short-files": "refuse",
      "syn-untested": "rewrite",
    });
    const reasons = Object.fromEntries(step!.items.map(item => [item.id, item.reason ?? ""]));
    expect(reasons["syn-role"]).toContain("`doc_role` was removed in Rerail 0.3.0");
    expect(reasons["syn-short-files"]).toContain("1 of its .test blocks fail");
    expect(reasons["syn-short-files"]).toContain("one more line, empty");
    expect(reasons["syn-untested"]).toContain("no .test blocks");
    const rewritten = [
      ".rerail/rules/syn-untested.rerail",
      "app/.rerail/rules/syn-no-legacy-import.rerail",
      "app/.rerail/rules/syn-todo-in-source.rerail",
    ];
    expect(step!.files.map(file => file.path).sort()).toEqual(rewritten.map(path => join(root, path)).sort());
    expect(step!.items.filter(item => item.outcome === "rewrite").map(item => item.from).sort()).toEqual(rewritten);
    for (const path of rewritten) {
      const file = step!.files.find(file => file.path === join(root, path))!;
      expect(file.diff).toContain(`--- a/${path}\n`);
      expect(file.diff).toContain(`+++ b/${path}\n`);
    }

    const applied = await applyMigration(options(root));
    expect(applied.steps[0]!.converged).toBe(true);
    const read = (path: string): string => readFileSync(join(root, path), "utf8");
    expect(read("app/.rerail/rules/syn-no-legacy-import.rerail")).toMatch(new RegExp(`^\\.policy "syn-no-legacy-import" revision 1 // keep me\\n\\.engine "${PORTED_ENGINE_VERSION.replaceAll(".", "\\.")}"\\n\\.description`, "u"));
    expect(read("app/.rerail/rules/syn-no-legacy-import.rerail").endsWith('.expect LegacyImport at "app/src/a.ts":1\n.end')).toBe(true);
    expect(read("app/.rerail/rules/syn-todo-in-source.rerail")).toContain("source(d, sp), line_text(sp, s)");
    expect(read("app/.rerail/rules/syn-todo-in-source.rerail")).not.toContain(".guests");
    expect(read(".rerail/rules/syn-untested.rerail")).toContain(`revision 1\r\n.engine "${PORTED_ENGINE_VERSION}"\r\n.description`);
    for (const [path, text] of before) expect(read(path)).toBe(text);

    const again = await planMigration(options(root));
    expect(again.steps[0]!.pending).toBe(false);
    expect(again.steps[0]!.items.filter(item => item.outcome !== "keep").map(item => item.id).sort()).toEqual(["syn-role", "syn-short-files"]);
  }, 120_000);

  it("ports real fixture findings when file symlinks are denied", async () => {
    const root = repository();
    vi.mocked(symlinkSync).mockImplementation(() => { throw Object.assign(new Error("non-admin symlink denied"), { code: "EPERM" }); });
    const applied = await applyMigration(options(root));
    expect(applied.steps[0]!.converged).toBe(true);
    expect(applied.steps[0]!.items).toEqual(expect.arrayContaining([
      expect.objectContaining({ id: "syn-no-legacy-import", outcome: "rewrite" }),
      expect.objectContaining({ id: "syn-todo-in-source", outcome: "rewrite" }),
      expect.objectContaining({ id: "syn-short-files", outcome: "refuse", reason: expect.stringContaining("1 of its .test blocks fail") }),
    ]));
    expect(readFileSync(join(root, "app/.rerail/rules/syn-todo-in-source.rerail"), "utf8")).toContain("source(d, sp), line_text(sp, s)");
    const scratch = vi.mocked(mkdtempSync).mock.results.flatMap(result => typeof result.value === "string" && basename(result.value).startsWith("rerail-rule-port-") ? [result.value] : []);
    expect(scratch.every(path => !existsSync(path))).toBe(true);
  }, 120_000);

  it("validates a fixture outside the checkout without changing its authored path", async () => {
    const container = folder("rerail-rule-external-");
    const root = join(container, "workspaces", "repo");
    const input = join(container, "cases", "a.ts");
    put(container, "cases/a.ts", "console.log(1);\n");
    mkdirSync(root, { recursive: true });
    execFileSync("git", ["init", "--quiet", "--initial-branch=main"], { cwd: root });
    const file = join(root, ".rerail/rules/external.rerail");
    const fixture = JSON.stringify(relative(dirname(file), input));
    const source = `${HEAD("external", "**/*.ts")}.guests off\n.violation V(at: node) "x"\nV(n) :- kind(n, "call_expression").\n.test caught exactly\n.fixture "src/a.ts" from ${fixture}\n.expect V at "src/a.ts":1\n.end\n`;
    put(root, ".rerail/rules/external.rerail", source);
    const applied = await applyMigration(options(root));
    expect(applied.steps[0]!.items).toEqual([expect.objectContaining({ id: "external", outcome: "rewrite" })]);
    expect(applied.steps[0]!.converged).toBe(true);
    expect(readFileSync(file, "utf8")).toBe(source.replace("revision 1\n", `revision 1\n.engine "${PORTED_ENGINE_VERSION}"\n`).replace(".guests off\n", ""));
    expect(readFileSync(input, "utf8")).toBe("console.log(1);\n");
  }, 120_000);

  it("removes a partially prepared scratch tree and propagates setup failure", async () => {
    const root = repository();
    const original = readFileSync(join(root, "app/.rerail/rules/syn-todo-in-source.rerail"), "utf8");
    const fs = await vi.importActual<typeof FileSystem>("node:fs");
    vi.mocked(writeFileSync).mockImplementation((path, text, options) => {
      if (String(path).includes("rerail-rule-port-") && basename(String(path)) === "syn-todo-in-source.rerail") throw new Error("scratch setup stopped");
      fs.writeFileSync(path, text, options);
    });
    expect((await planMigration(options(root))).steps[0]!.stopped).toBe("scratch setup stopped");
    const scratch = vi.mocked(mkdtempSync).mock.results.flatMap(result => typeof result.value === "string" && basename(result.value).startsWith("rerail-rule-port-") ? [result.value] : []);
    expect(scratch.every(path => !existsSync(path))).toBe(true);
    expect(readFileSync(join(root, "app/.rerail/rules/syn-todo-in-source.rerail"), "utf8")).toBe(original);
  }, 120_000);

  it.each(["k = count : { src_line(d, _, _) }, k = 3", "src_line(d, 4, _)"])("leaves untested legacy line semantics unstamped: %s", async read => {
    const root = folder("rerail-rule-semantic-");
    execFileSync("git", ["init", "--quiet", "--initial-branch=main"], { cwd: root });
    const source = `${HEAD("legacy-lines", "**/*.ts")}.violation V(at: node) "x"\nV(n) :- kind(n, "program"), docof(n, d), ${read}.\n`;
    put(root, ".rerail/rules/legacy.rerail", source);
    const applied = await applyMigration(options(root));
    expect(applied.steps[0]!.items).toEqual([expect.objectContaining({ id: "legacy-lines", outcome: "refuse", reason: expect.stringContaining("one more line, empty") })]);
    expect(readFileSync(join(root, ".rerail/rules/legacy.rerail"), "utf8")).toBe(source);
  }, 120_000);

  it.each([false, true])("ports transitive includes as one checked group (failing consumer: %s)", async failing => {
    const root = folder("rerail-rule-includes-");
    execFileSync("git", ["init", "--quiet", "--initial-branch=main"], { cwd: root });
    const leaf = ".decl source_lines(d: doc, l: line)\nsource_lines(d, l) :- tape_line(d, _, l).\n";
    put(root, ".rerail/rules/lib/nested/lines.rerail", leaf);
    put(root, ".rerail/rules/lib/wrapper.rerail", '#include "nested/lines.rerail"\n');
    for (const id of ["one", "two"]) {
      put(root, `.rerail/rules/${id}.rerail`, `${HEAD(id, "**/*.ts")}#include "lib/wrapper.rerail"\n${[
        '.violation Todo(at: node) "Remove TODO."',
        'Todo(c) :- kind(c, "program"), docof(c, d), source_lines(d, l), text(l, s), contains("TODO", s).',
        ".test caught exactly",
        '    .fixture "a.ts" ```',
        failing && id === "two" ? "        const a = 1;" : "        // TODO",
        "    ```",
        '    .expect Todo at "a.ts":1',
        ".end",
        "",
      ].join("\n")}`);
    }
    const plan = await planMigration(options(root));
    const items = Object.fromEntries(plan.steps[0]!.items.map(item => [item.id, item.outcome]));
    expect(plan.steps[0]!.items.find(item => item.id === "one")).toEqual(expect.objectContaining({ outcome: failing ? "refuse" : "rewrite" }));
    expect(plan.steps[0]!.items.find(item => item.id === "two")).toEqual(expect.objectContaining({ outcome: failing ? "refuse" : "rewrite" }));
    expect(items[".rerail/rules/lib/nested/lines.rerail"]).toBe(failing ? "refuse" : "rewrite");
    if (failing) {
      expect(plan.steps[0]!.files).toEqual([]);
    } else {
      await applyMigration(options(root));
      expect(readFileSync(join(root, ".rerail/rules/lib/nested/lines.rerail"), "utf8")).toBe(leaf.replace("tape_line", "src_line"));
      expect(readFileSync(join(root, ".rerail/rules/one.rerail"), "utf8")).toContain("line_text(l, s)");
      expect((await planMigration(options(root))).steps[0]!.pending).toBe(false);
    }
  }, 120_000);

  it.each([false, true])("propagates unchanged semantic-refused include to its consumer policy (with passing test: %s)", async withTest => {
    const root = folder("rerail-rule-g1-direct-");
    execFileSync("git", ["init", "--quiet", "--initial-branch=main"], { cwd: root });
    const helper = ".decl third(d: number)\nthird(d) :- src_line(d, 3, _).\n";
    const testBlock = withTest
      ? [
        ".test benign",
        '    .fixture "a.ts" ```',
        "        const a = 1;",
        "        const b = 2;",
        "        const c = 3;",
        "    ```",
        '    .expect V at "a.ts":1',
        ".end",
        "",
      ].join("\n")
      : "";
    const policy = `${HEAD("uses-third", "**/*.ts")}#include "lib/third.rerail"\n.violation V(at: node) "Third line"\nV(n) :- kind(n, "program"), docof(n, d), third(d).\n${testBlock}`;
    put(root, ".rerail/rules/lib/third.rerail", helper);
    put(root, ".rerail/rules/uses-third.rerail", policy);

    const applied = await applyMigration(options(root));
    expect(applied.steps[0]!.files).toEqual([]);
    expect(applied.steps[0]!.items).toEqual(expect.arrayContaining([
      expect.objectContaining({ id: ".rerail/rules/lib/third.rerail", outcome: "refuse", reason: expect.stringContaining("one more line, empty") }),
      expect.objectContaining({ id: "uses-third", outcome: "refuse", reason: expect.stringMatching(/lib\/third\.rerail.*one more line, empty/u) }),
    ]));
    expect(readFileSync(join(root, ".rerail/rules/lib/third.rerail"), "utf8")).toBe(helper);
    expect(readFileSync(join(root, ".rerail/rules/uses-third.rerail"), "utf8")).toBe(policy);

    const rerun = await planMigration(options(root));
    expect(rerun.steps[0]!.pending).toBe(false);
    expect(rerun.steps[0]!.files).toEqual([]);
    expect(rerun.steps[0]!.items.find(item => item.id === "uses-third")?.outcome).toBe("refuse");
  }, 120_000);

  it("propagates unchanged semantic-refused include transitively across multiple consumers", async () => {
    const root = folder("rerail-rule-g1-transitive-");
    execFileSync("git", ["init", "--quiet", "--initial-branch=main"], { cwd: root });
    const leaf = ".decl third(d: number)\nthird(d) :- src_line(d, 3, _).\n";
    const wrapper = '#include "nested/third.rerail"\n.decl wrapped_line(d: doc, l: line)\nwrapped_line(d, l) :- tape_line(d, _, l).\n';
    put(root, ".rerail/rules/lib/nested/third.rerail", leaf);
    put(root, ".rerail/rules/lib/wrapper.rerail", wrapper);
    const originals = new Map<string, string>([
      [".rerail/rules/lib/nested/third.rerail", leaf],
      [".rerail/rules/lib/wrapper.rerail", wrapper],
    ]);
    for (const id of ["consumer-one", "consumer-two"]) {
      const text = `${HEAD(id, "**/*.ts")}#include "lib/wrapper.rerail"\n.violation V(at: node) "Third line"\nV(n) :- kind(n, "program"), docof(n, d), third(d).\n`;
      put(root, `.rerail/rules/${id}.rerail`, text);
      originals.set(`.rerail/rules/${id}.rerail`, text);
    }

    const applied = await applyMigration(options(root));
    expect(applied.steps[0]!.files).toEqual([]);
    for (const id of ["consumer-one", "consumer-two"]) {
      expect(applied.steps[0]!.items.find(item => item.id === id)).toEqual(expect.objectContaining({
        outcome: "refuse",
        reason: expect.stringMatching(/lib\/nested\/third\.rerail.*one more line, empty/u),
      }));
    }
    expect(applied.steps[0]!.items.find(item => item.id === ".rerail/rules/lib/wrapper.rerail")?.outcome).toBe("refuse");
    expect(applied.steps[0]!.items.find(item => item.id === ".rerail/rules/lib/nested/third.rerail")?.outcome).toBe("refuse");
    for (const [path, text] of originals) expect(readFileSync(join(root, path), "utf8")).toBe(text);

    const rerun = await planMigration(options(root));
    expect(rerun.steps[0]!.pending).toBe(false);
    expect(rerun.steps[0]!.files).toEqual([]);
  }, 120_000);

  it("refuses node-bound per-document placeless reads while stamping unkeyed place-bearing controls", async () => {
    const root = folder("rerail-rule-g2-dockey-");
    execFileSync("git", ["init", "--quiet", "--initial-branch=main"], { cwd: root });
    const fixtures = [
      ".test two_files",
      '    .fixture "a.ts" ```',
      "        function foo() {}",
      "    ```",
      '    .fixture "b.ts" ```',
      "        export const b = 1;",
      "    ```",
      '    .expect V at "a.ts":1',
      ".end",
      "",
    ].join("\n");
    const keyed = `${HEAD("node-bound-placeless", "**/*.ts")}${[
      ".decl defs(x: symbol)",
      'defs(x) :- kind(n, "function_declaration"), field(n, "name", m), text(m, x).',
      ".decl seen(d: number, x: symbol)",
      'seen(d, x) :- node(d, root, "program", _, _), defs(x).',
      '.violation V(at: node) "Sees foo"',
      'V(n) :- kind(n, "program"), docof(n, d), seen(d, "foo").',
      "",
    ].join("\n")}${fixtures}`;
    const unkeyedControl = `${HEAD("unkeyed-place-finding", "**/*.ts")}${[
      ".decl defs(x: symbol)",
      'defs(x) :- kind(n, "function_declaration"), field(n, "name", m), text(m, x).',
      '.violation V(at: node, d: number) "Sees foo {d}"',
      'V(n, d) :- kind(n, "program"), docof(n, d), defs("foo").',
      "",
    ].join("\n")}${fixtures}`;
    put(root, ".rerail/rules/node-bound.rerail", keyed);
    put(root, ".rerail/rules/control.rerail", unkeyedControl);

    const applied = await applyMigration(options(root));
    expect(applied.steps[0]!.items).toEqual(expect.arrayContaining([
      expect.objectContaining({ id: "node-bound-placeless", outcome: "refuse", reason: expect.stringContaining("`seen` binds a document and reads `defs`") }),
      expect.objectContaining({ id: "unkeyed-place-finding", outcome: "rewrite" }),
    ]));
    expect(readFileSync(join(root, ".rerail/rules/node-bound.rerail"), "utf8")).toBe(keyed);
    expect(readFileSync(join(root, ".rerail/rules/control.rerail"), "utf8")).toContain(`.engine "${PORTED_ENGINE_VERSION}"`);
  }, 120_000);

  it("leaves missing fixtures, future-engine rules and invalid ports unchanged", async () => {
    const root = folder("rerail-rule-refusals-");
    execFileSync("git", ["init", "--quiet", "--initial-branch=main"], { cwd: root });
    put(root, ".rerail/rules/missing.rerail", `${HEAD("missing", "**/*.ts")}.violation V(at: node) "x"\nV(n) :- kind(n, "program").\n.test absent\n.fixture "a.ts" from "../cases/missing.ts"\n.end\n`);
    put(root, ".rerail/rules/future.rerail", `${HEAD("future", "**/*.ts")}.engine "99.0.0"\n.violation V(at: node) "x"\nV(n) :- kind(n, "program").\n`);
    const invalid = `${HEAD("invalid", "**/*.ts")}.guests off\n.violation V(at: node) "x"\nV(n) :- kind(n, "program"), missing_helper(n).\n`;
    put(root, ".rerail/rules/invalid.rerail", invalid);
    const plan = await planMigration(options(root));
    expect(plan.steps[0]!.files).toEqual([]);
    expect(plan.steps[0]!.items).toEqual(expect.arrayContaining([
      expect.objectContaining({ id: "missing", outcome: "refuse", reason: expect.stringContaining("missing.ts") }),
      expect.objectContaining({ id: "future", outcome: "refuse", reason: expect.stringContaining("later Rerail") }),
      expect.objectContaining({ id: "invalid", outcome: "refuse", reason: expect.stringContaining("nor its automatic port") }),
    ]));
    expect(plan.steps[0]!.items.find(item => item.id === "invalid")?.reason).toContain("missing_helper");
    expect(readFileSync(join(root, ".rerail/rules/invalid.rerail"), "utf8")).toBe(invalid);
    const scratch = vi.mocked(mkdtempSync).mock.results.flatMap(result => typeof result.value === "string" && basename(result.value).startsWith("rerail-rule-port-") ? [result.value] : []);
    expect(scratch.every(path => !existsSync(path))).toBe(true);
  }, 120_000);

  it("reads the packs both configuration files list, when an interrupted move left both", async () => {
    const root = repository();
    put(root, ".rerail/rerail.json", `${JSON.stringify({ core: ">=0.3.2-0", packs: [{ path: "app/.rerail" }] })}\n`);
    const plan = await planMigration(options(root));
    const ids = plan.steps[0]!.items.map(item => item.id);
    expect(ids).toEqual(expect.arrayContaining(["syn-no-legacy-import", "syn-role"]));
  }, 120_000);
});
