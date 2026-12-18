import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { ruleSyntaxStep } from "../../../src/cli/migration/steps/rule-syntax-step.js";
import { applyMigration, planMigration, PORTED_ENGINE_VERSION, rerailFilesToPort, type MigrationOptions } from "../../../src/engine/index.js";
import { removeFolderSync } from "../../support/platform/remove-folder.js";

const roots: string[] = [];
afterEach(() => {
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

describe("rerail migrate's rule-syntax step", () => {
  it("ports what 0.3 refuses, stamps what it loads, and refuses each file it cannot port with why", async () => {
    const root = repository();
    const refused = ["app/web/.rerail/rules/syn-role.rerail", "app/web/.rerail/rules/syn-short-files.rerail"];
    const before = new Map(refused.map(path => [path, readFileSync(join(root, path), "utf8")]));
    expect(rerailFilesToPort(root, "0.3.3")).toBe(5);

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
    expect(step!.files.map(file => file.path.slice(root.length + 1)).sort()).toEqual([
      ".rerail/rules/syn-untested.rerail",
      "app/.rerail/rules/syn-no-legacy-import.rerail",
      "app/.rerail/rules/syn-todo-in-source.rerail",
    ]);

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

  it("leaves missing fixtures and future-engine rules unchanged", async () => {
    const root = folder("rerail-rule-refusals-");
    execFileSync("git", ["init", "--quiet", "--initial-branch=main"], { cwd: root });
    put(root, ".rerail/rules/missing.rerail", `${HEAD("missing", "**/*.ts")}.violation V(at: node) "x"\nV(n) :- kind(n, "program").\n.test absent\n.fixture "a.ts" from "../cases/missing.ts"\n.end\n`);
    put(root, ".rerail/rules/future.rerail", `${HEAD("future", "**/*.ts")}.engine "99.0.0"\n.violation V(at: node) "x"\nV(n) :- kind(n, "program").\n`);
    const plan = await planMigration(options(root));
    expect(plan.steps[0]!.files).toEqual([]);
    expect(plan.steps[0]!.items).toEqual(expect.arrayContaining([
      expect.objectContaining({ id: "missing", outcome: "refuse", reason: expect.stringContaining("missing.ts") }),
      expect.objectContaining({ id: "future", outcome: "refuse", reason: expect.stringContaining("later Rerail") }),
    ]));
  }, 120_000);

  it("reads the packs both configuration files list, when an interrupted move left both", async () => {
    const root = repository();
    put(root, ".rerail/rerail.json", `${JSON.stringify({ core: ">=0.3.2-0", packs: [{ path: "app/.rerail" }] })}\n`);
    const plan = await planMigration(options(root));
    const ids = plan.steps[0]!.items.map(item => item.id);
    expect(ids).toEqual(expect.arrayContaining(["syn-no-legacy-import", "syn-role"]));
  }, 120_000);
});
