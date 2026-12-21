// scripts/check/check-owned-builtins.mjs: each built-in that one module owns is reached only through that module.

import { existsSync } from "node:fs";
import { join, posix } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import { LEFT_OUT, ownedBuiltinProblems, READ_ONLY_FOR_A_BUILD, RULES } from "../../../scripts/check/check-owned-builtins.mjs";
import { printedPlaces, runCheck } from "../support/run-check.mjs";

const rules = (problems) => problems.map(({ path, line, rule }) => `${path}:${line}:${rule}`);
const rule = (id) => RULES.find(row => row.id === id);
const member = (base, path) => `${base}${path.map(part => `.${part}`).join("")}`;

/**
 * Every form that reaches the name `path` (`["constants", "O_NOFOLLOW"]`) of `module`, as the file's text and the line
 * the check reports.
 */
const FORMS = {
  "named import": (module, [head, ...rest]) => (rest.length === 0
    ? { text: `import { ${head} as h } from "${module}";\n`, line: 1 }
    : { text: `import { ${head} as h } from "${module}";\n${member("h", rest)};\n`, line: 2 }),
  "namespace import": (module, path) => ({ text: `import * as m from "${module}";\n${member("m", path)}("x");\n`, line: 2 }),
  "default import": (module, path) => ({ text: `import m from "${module}";\n${member("m", path)}("x");\n`, line: 2 }),
  "import = require": (module, path) => ({ text: `import m = require("${module}");\n${member("m", path)};\n`, line: 2 }),
  "require": (module, path) => ({ text: `const m = require("${module}");\n${member("m", path)};\n`, line: 2 }),
  "destructured require": (module, [head, ...rest]) => (rest.length === 0
    ? { text: `const { ${head}: h } = require("${module}");\n`, line: 1 }
    : { text: `const { ${head}: h } = require("${module}");\n${member("h", rest)};\n`, line: 2 }),
  "import()": (module, path) => ({ text: `const m = await import("${module}");\n${member("m", path)};\n`, line: 2 }),
  "member of import()": (module, path) => ({ text: `${member(`(await import("${module}"))`, path)};\n`, line: 1 }),
  "createRequire": (module, path) => ({ text: `const m = createRequire(import.meta.url)("${module}");\n${member("m", path)};\n`, line: 2 }),
  "getBuiltinModule": (module, path) => ({ text: `${member(`process.getBuiltinModule("${module}")`, path)};\n`, line: 1 }),
  "element access": (module, path) => ({ text: `import * as m from "${module}";\nm${path.map(part => `["${part}"]`).join("")};\n`, line: 2 }),
  "destructured binding": (module, [head, ...rest]) => (rest.length === 0
    ? { text: `import * as m from "${module}";\nconst { ${head}: h } = m;\n`, line: 2 }
    : { text: `import * as m from "${module}";\nconst { ${head}: h } = m;\n${member("h", rest)};\n`, line: 3 }),
  "computed key": (module, [head, ...rest]) => (rest.length === 0
    ? { text: `import * as m from "${module}";\nconst { ["${head}"]: h } = m;\n`, line: 2 }
    : { text: `import * as m from "${module}";\nconst { ["${head}"]: h } = m;\n${member("h", rest)};\n`, line: 3 }),
  "rest element": (module, path) => ({ text: `import * as m from "${module}";\nconst { ...n } = m;\n${member("n", path)};\n`, line: 3 }),
  "alias": (module, path) => ({ text: `import * as m from "${module}";\nconst n = m;\n${member("n", path)};\n`, line: 3 }),
  "cast": (module, path) => ({ text: `import * as m from "${module}";\n${member("(<typeof m>(m satisfies object) as typeof m)!", path)};\n`, line: 2 }),
  "use above its binding": (module, path) => ({ text: `function f() {\n  return ${member("m", path)};\n}\nconst m = require("${module}");\n`, line: 2 }),
  "use above an alias of a later binding": (module, path) => ({
    text: `function f() {\n  const g = () => ${member("n", path)};\n  const n = m;\n  return g();\n}\nconst m = require("${module}");\n`, line: 2,
  }),
  "re-export": (module, [head]) => ({ text: `export { ${head} } from "${module}";\n`, line: 1 }),
  "export *": module => ({ text: `export * from "${module}";\n`, line: 1 }),
  "export * as": module => ({ text: `export * as m from "${module}";\n`, line: 1 }),
  "local export": module => ({ text: `import * as m from "${module}";\nexport { m };\n`, line: 2 }),
  "export default": module => ({ text: `import * as m from "${module}";\nexport default m;\n`, line: 2 }),
  "exported alias": module => ({ text: `import * as m from "${module}";\nexport const n = m;\n`, line: 2 }),
};

/** A file each named rule covers, the owner aside. */
const COVERED = {
  "git-starts": "src/a.ts", "file-replace": "src/a.ts", "file-link": "src/a.ts", "file-place": "src/a.ts", "checkout-paths": "src/engine/catalog/a.ts", "no-follow": "src/a.ts",
  "rule-file-stamps": "src/engine/catalog/worktree-pack.ts",
};

/** A repository whose src/ loads node:child_process only in its owner, and whose test/ loads it too. */
const OWNED = {
  [rule("child-process").owner]: 'import { spawn } from "node:child_process";\nexport { spawn };\n',
  "src/a.ts": 'import { spawn } from "./engine/child-process.js";\nexport const start = program => spawn(program, []);\n',
  "test/a.ts": 'import { spawn } from "node:child_process";\n',
};

const LINK_MEMBERS = {
  "fs": [["link"], ["linkSync"]],
  "node:fs": [["link"], ["linkSync"]],
  "fs/promises": [["link"]],
  "node:fs/promises": [["link"]],
};

function moduleMembers(id) {
  const row = rule(id);
  if (id === "file-link") return Object.entries(LINK_MEMBERS);
  const localModule = { "file-place": "./engine/file-replace.js", "git-starts": "./engine/git-start.js" }[id];
  return row.modules.map(module => [localModule ?? module, row.names]);
}

function exceptedUse(id, path) {
  if (id === "file-link") return 'import { linkSync } from "node:fs";\nlinkSync("id.tmp", "id");\n';
  const from = posix.relative(posix.dirname(path), "src/engine/file-replace.js");
  const module = from.startsWith("../") ? from : `./${from}`;
  return `import { renameWithRetrySync } from "${module}";\nrenameWithRetrySync("old", "new");\n`;
}

describe("check-owned-builtins", () => {
  describe.each(Object.keys(COVERED))("the %s rule", (id) => {
    const forms = Object.keys(FORMS).filter(form => !["file-place", "git-starts"].includes(id) || !["default import", "getBuiltinModule"].includes(form));
    it.each(forms)("finds its names reached through %s, from every module it names", (form) => {
      const missed = [];
      for (const [module, names] of moduleMembers(id)) {
        for (const path of names) {
          const { text, line } = FORMS[form](module, path);
          const found = ownedBuiltinProblems([{ path: COVERED[id], text }]).filter(problem => problem.rule === id).map(problem => problem.line);
          if (found.join() !== String(line)) missed.push(`${module} ${path.join(".")}: lines [${found.join()}], expected ${line}\n${text}`);
        }
      }
      expect(missed).toEqual([]);
    });
  });

  it("reads fs's promises namespace as fs/promises, and reports a realpath's .native once", () => {
    const problems = ownedBuiltinProblems([
      { path: "src/a.ts", text: 'import { mkdirSync, renameSync as move } from "node:fs";\n' },
      { path: "src/b.ts", text: 'import fs from "fs";\nawait fs.promises.rename("a", "b");\n' },
      { path: "src/c.mjs", text: 'import { promises as p } from "node:fs";\nawait p.rename("a", "b");\n' },
      { path: "src/d.ts", text: 'import * as fs from "node:fs";\nconst { promises: { rename } } = fs;\n' },
      { path: "src/runtime/runtime.ts", text: 'import * as fs from "node:fs";\nfs.realpathSync.native("x");\n' },
      { path: "src/api/operations.ts", text: 'import { realpathSync } from "node:fs";\nrealpathSync.native("x");\n' },
    ]);
    expect(rules(problems)).toEqual([
      "src/a.ts:1:file-replace", "src/b.ts:2:file-replace", "src/c.mjs:2:file-replace", "src/d.ts:2:file-replace",
      "src/runtime/runtime.ts:2:checkout-paths", "src/api/operations.ts:1:checkout-paths",
    ]);
    expect(problems[0].message).toContain(rule("file-replace").owner);
    expect(problems[4].message).toContain(rule("checkout-paths").owner);
  });

  it("names a module of the repository by its path from the file that loads it, with or without an extension", () => {
    const problems = ownedBuiltinProblems([
      { path: "src/a.ts", text: 'import { renameWithRetry } from "./engine/file-replace.js";\n' },
      { path: "src/engine/storage/b.ts", text: 'import * as files from "../file-replace.js";\nfiles.renameWithRetrySync("a", "b");\n' },
      { path: "src/engine/c.ts", text: 'const { renameWithRetry: move } = await import("./file-replace");\n' },
      { path: "src/cli/d.ts", text: 'export { renameWithRetrySync } from "../engine/file-replace.ts";\n' },
      { path: "src/cli/e.ts", text: 'import { renameWithRetry } from "./file-replace.js";\nimport { replaceFile } from "../engine/file-replace.js";\n' },
    ]);
    expect(rules(problems)).toEqual([
      "src/a.ts:1:file-place", "src/engine/storage/b.ts:2:file-place", "src/engine/c.ts:1:file-place", "src/cli/d.ts:1:file-place",
    ]);
    expect(problems[0].message).toContain(rule("file-place").owner);
  });

  // A check of node:fs alone leaves a way around: a writer that opens its own new file and hands it to renameWithRetry
  // puts it in place with no sync first, as session records were, and so does one that links its own file in.
  it("flags a writer that puts its own new file in place, by renameWithRetry or by a link", () => {
    const writer = [
      'import { open } from "node:fs/promises";',
      'import { renameWithRetry } from "../engine/file-replace.js";',
      "export async function save(path: string, text: string): Promise<void> {",
      '  const handle = await open(`${path}.tmp`, "wx");',
      "  await handle.writeFile(text);",
      "  await handle.close();",
      "  await renameWithRetry(`${path}.tmp`, path);",
      "}",
      "",
    ].join("\n");
    const linker = 'import { linkSync, writeFileSync } from "node:fs";\nwriteFileSync("id.tmp", "1\\n", { flag: "wx" });\nlinkSync("id.tmp", "id");\n';
    const problems = ownedBuiltinProblems([{ path: "src/runtime/save.ts", text: writer }, { path: "src/runtime/id.ts", text: linker }]);
    expect(rules(problems)).toEqual(["src/runtime/save.ts:2:file-place", "src/runtime/id.ts:1:file-link"]);
    expect(problems[1].message).toContain(rule("file-link").owner);
  });

  it.each([
    'import { replaceLedgerFile } from "../engine/file-replace/async.js";',
    'import * as files from "../engine/file-replace/async.js";',
    'const files = await import("../engine/file-replace/async.js");',
    'const files = require("../engine/file-replace/async.js");',
    'export * from "../engine/file-replace/async.js";',
  ])("refuses access to the private writer: %s", text => {
    const problems = ownedBuiltinProblems([{ path: "src/runtime/a.ts", text }]);
    expect(rules(problems)).toEqual(["src/runtime/a.ts:1:unsynced-replace"]);
    expect(problems[0].message).toContain("src/engine/storage/ledger-paths.ts");
  });

  it("allows the ledger entry in ledger-paths.ts and the synced entry through file-replace.ts", () => {
    expect(ownedBuiltinProblems([
      { path: "src/engine/storage/ledger-paths.ts", text: 'import { replaceLedgerFile } from "../file-replace/async.js";' },
      { path: "src/engine/file-replace.ts", text: 'export { replaceFile } from "./file-replace/async.js";' },
      { path: "src/runtime/a.ts", text: 'import { replaceFile } from "../engine/file-replace.js";\nawait replaceFile("x", "1", options);' },
    ])).toEqual([]);
  });

  it("refuses an asynchronous hard link that bypasses the syncing writer", () => {
    const text = 'import { link } from "node:fs/promises";\nawait link("id.tmp", "id");';
    expect(rules(ownedBuiltinProblems([{ path: "src/runtime/id.ts", text }]))).toEqual(["src/runtime/id.ts:1:file-link"]);
  });

  it("leaves out only the files its table names, each a file in src/ with its reason", () => {
    const root = fileURLToPath(new URL("../../../", import.meta.url));
    for (const [id, files] of Object.entries(LEFT_OUT)) {
      for (const [path, reason] of Object.entries(files)) {
        expect(existsSync(join(root, path)), path).toBe(true);
        expect(reason, path).not.toBe("");
        expect(ownedBuiltinProblems([{ path, text: exceptedUse(id, path) }]), path).toEqual([]);
      }
      const neighbour = "src/runtime/remote-outbox.ts";
      expect(rules(ownedBuiltinProblems([{ path: neighbour, text: exceptedUse(id, neighbour) }]))).toEqual([`${neighbour}:1:${id}`]);
    }
  });

  it("covers rule-file-stamps in each module of the catalog's code a kept catalog's builder reaches by a value import, but those read only for a build", () => {
    const stamps = 'import { lstatSync } from "node:fs";\nexport const at = path => lstatSync(path);\n';
    const problems = ownedBuiltinProblems([
      { path: "src/engine/catalog/packs-file/checkout-packs.ts", text: 'import { a } from "./packs-file.js";\nimport { b } from "../rule-packs.js";\nimport type { C } from "../c.js";\nimport { d } from "../../git.js";\n' },
      { path: "src/engine/catalog/packs-file/packs-file.ts", text: stamps },
      { path: "src/engine/catalog/rule-packs.ts", text: stamps },
      { path: "src/engine/catalog/c.ts", text: stamps },
      { path: "src/engine/git.ts", text: stamps },
      { path: "src/engine/catalog/worktree-pack.ts", text: 'import { ruleKindOf } from "./rule-store.js";\n' },
      { path: "src/engine/catalog/rule-store.ts", text: 'import { readStoredCodeRule } from "./rule-quarantine.js";\n' },
      { path: "src/engine/catalog/rule-quarantine.ts", text: stamps },
    ]);
    expect(rules(problems)).toEqual([
      "src/engine/catalog/packs-file/packs-file.ts:1:rule-file-stamps",
      "src/engine/catalog/rule-quarantine.ts:1:rule-file-stamps",
    ]);
    const root = fileURLToPath(new URL("../../../", import.meta.url));
    for (const [path, reason] of Object.entries(READ_ONLY_FOR_A_BUILD)) expect([existsSync(join(root, path)), reason !== ""], path).toEqual([true, true]);
  });

  it("covers every module of the API, where a caller's folder is resolved and looked for in its checkout", () => {
    const problems = ownedBuiltinProblems([
      { path: "src/api/mcp.ts", text: 'import { realpathSync } from "node:fs";\n' },
      { path: "src/api/mcp-bridge.ts", text: 'import { realpath } from "node:fs/promises";\n' },
    ]);
    expect(rules(problems)).toEqual(["src/api/mcp.ts:1:checkout-paths", "src/api/mcp-bridge.ts:1:checkout-paths"]);
  });

  it("flags every way a module outside the child-process helper loads node:child_process as a value", () => {
    const problems = ownedBuiltinProblems([
      { path: "src/a.ts", text: 'import { spawn } from "node:child_process";\n' },
      { path: "src/b.ts", text: 'import * as cp from "child_process";\n' },
      { path: "src/c.ts", text: 'const cp = await import("node:child_process");\n' },
      { path: "src/d.mjs", text: 'const cp = require("node:child_process");\n' },
      { path: "src/e.ts", text: 'export { execFile } from "node:child_process";\n' },
      { path: "src/f.ts", text: 'import cp = require("node:child_process");\n' },
      { path: "src/g.ts", text: '// one line\nimport { type ChildProcess, spawn } from "node:child_process";\n' },
      { path: "src/h.ts", text: 'import { createRequire } from "node:module";\nconst cp = createRequire(import.meta.url)("node:child_process");\n' },
      { path: "src/i.ts", text: 'const load = createRequire(import.meta.url);\nconst cp = load("child_process");\n' },
      { path: "src/j.ts", text: 'const cp = process.getBuiltinModule("node:child_process");\n' },
      { path: "src/k.cjs", text: 'const cp = module.require("child_process");\n' },
      { path: "src/l.ts", text: "const cp = require(`node:child_process`);\n" },
      { path: "src/m.ts", text: 'import "node:child_process";\nexport * from "child_process";\n' },
      { path: "src/n.ts", text: 'import {} from "node:child_process";\nexport {} from "child_process";\n' },
    ]);
    expect(rules(problems)).toEqual([
      "src/a.ts:1:child-process", "src/b.ts:1:child-process", "src/c.ts:1:child-process", "src/d.mjs:1:child-process",
      "src/e.ts:1:child-process", "src/f.ts:1:child-process", "src/g.ts:2:child-process", "src/h.ts:2:child-process",
      "src/i.ts:2:child-process", "src/j.ts:1:child-process", "src/k.cjs:1:child-process", "src/l.ts:1:child-process",
      "src/m.ts:1:child-process", "src/m.ts:2:child-process", "src/n.ts:1:child-process", "src/n.ts:2:child-process",
    ]);
    expect(problems[0].message).toContain(rule("child-process").owner);
  });

  it("flags an rm given retries outside file-replace.ts, however it reaches rm, and options it cannot read", () => {
    const problems = ownedBuiltinProblems([
      { path: "src/a.ts", text: 'import { rm } from "node:fs/promises";\nawait rm("x", { recursive: true, force: true, maxRetries: 10 });\n' },
      { path: "src/b.ts", text: 'import * as fs from "node:fs";\nconst retries = { maxRetries: 10 };\nfs.rm("x", { recursive: true, ...retries }, () => {});\n' },
      { path: "src/c.ts", text: 'import fs from "fs";\nawait fs.promises.rm("x", options);\n' },
      { path: "src/d.ts", text: 'import { promises } from "node:fs";\nconst remove = promises.rm;\nawait remove("x", { "maxRetries": 3 });\n' },
      { path: "src/e.ts", text: 'const { rm: remove } = await import("node:fs/promises");\nawait remove("x", { maxRetries });\nawait remove("y", { [key]: 1 });\n' },
    ]);
    expect(rules(problems)).toEqual([
      "src/a.ts:2:folder-removal", "src/b.ts:3:folder-removal", "src/c.ts:2:folder-removal", "src/d.ts:3:folder-removal",
      "src/e.ts:2:folder-removal", "src/e.ts:3:folder-removal",
    ]);
    expect(problems[0].message).toContain(rule("folder-removal").owner);
  });

  it("allows any other rm, an rmSync given retries, and the retries in file-replace.ts", () => {
    expect(ownedBuiltinProblems([
      { path: rule("folder-removal").owner, text: 'import { rm } from "node:fs/promises";\nawait rm("x", { recursive: true, maxRetries: 10 });\n' },
      { path: "src/a.ts", text: 'import { rm } from "node:fs/promises";\nawait rm("x");\nawait rm("x", { force: true });\nawait rm("x", { recursive: true, force: true, ["force"]: true });\n' },
      { path: "src/b.ts", text: 'import { rmSync } from "node:fs";\nrmSync("x", { recursive: true, force: true, maxRetries: 10, retryDelay: 100 });\n' },
      { path: "src/c.ts", text: 'import { removeWithRetry } from "./engine/file-replace.js";\nawait removeWithRetry("x");\nconst retries = { maxRetries: 10 };\n' },
      { path: "test/d.ts", text: 'import { rm } from "node:fs/promises";\nawait rm("x", { recursive: true, maxRetries: 10 });\n' },
    ])).toEqual([]);
  });

  it("flags a program named by a literal Windows would look for in the current folder", () => {
    const problems = ownedBuiltinProblems([
      { path: "src/a.ts", text: 'import { spawn } from "./engine/child-process.js";\nspawn("rundll32", ["url.dll"]);\n' },
      { path: "src/b.ts", text: 'execFileSync("powershell.exe", ["-Command", "x"]);\n' },
      { path: "src/c.ts", text: 'spawnSync("/usr/bin/xcode-select", ["-p"]);\nspawn(String.raw`C:\\Windows\\System32\\taskkill.exe`, []);\nspawn(program, []);\n' },
    ]);
    expect(rules(problems)).toEqual(["src/a.ts:2:program-path", "src/b.ts:1:program-path"]);
  });

  it("allows each owner, type-only imports, other names, names kept to the module, and files a rule does not cover", () => {
    expect(ownedBuiltinProblems([
      { path: rule("child-process").owner, text: 'import { spawn } from "node:child_process";\nspawn("git", []);\n' },
      { path: rule("file-replace").owner, text: 'import { rename, link } from "node:fs/promises";\n' },
      { path: rule("checkout-paths").owner, text: 'import { realpathSync } from "node:fs";\n' },
      { path: rule("no-follow").owner, text: 'import { constants } from "node:fs";\nconst noFollow = constants.O_NOFOLLOW ?? 0;\n' },
      { path: "src/a.ts", text: 'import type { ChildProcess } from "node:child_process";\nimport { type Stats } from "node:fs";\n' },
      { path: "src/b.ts", text: 'type Starter = typeof import("node:child_process").spawn;\nexport type { ChildProcess } from "node:child_process";\n' },
      { path: "src/c.ts", text: 'import { linkNewFileSync, replaceFile } from "./engine/file-replace.js";\nawait replaceFile("a", "b", { mode: 0o600 });\n' },
      { path: "src/engine/storage/hook-records/hook-failures.ts", text: 'import { renameWithRetrySync } from "../../file-replace.js";\nrenameWithRetrySync("a", "b");\n' },
      { path: "src/d.ts", text: 'import * as fs from "node:fs";\nconst map = { rename: () => 1 };\nmap.rename();\nfs.readFileSync("x");\nconst { readFileSync } = fs;\n' },
      { path: "src/e.ts", text: 'import { promises, constants } from "node:fs";\nconst p = promises;\nexport { readFileSync } from "node:fs";\nexport const mode = constants.O_RDONLY;\n' },
      { path: "src/f.ts", text: 'const CODE_MODULES = new Set(["vm", "child_process"]);\n' },
      { path: "src/engine/git.ts", text: 'import { realpathSync } from "node:fs";\n' },
      { path: "src/engine/catalog/g.ts", text: 'import { checkoutRealpath, physicalPath } from "./checkout-control.js";\n' },
      { path: "test/h.ts", text: 'import { rename } from "node:fs/promises";\nimport { spawn } from "node:child_process";\n' },
      { path: "src/i.md", text: 'import { spawn } from "node:child_process";\n' },
    ])).toEqual([]);
  });

  // Each reader below decoded a file of `<host>-pending/` itself before held-file.ts read them all: Codex's patch calls
  // (a bare parse that stopped every later hook), Cursor's open calls (a parse in a try that named nothing), the held
  // steers' parser a function away, and Cursor's transcript mark read with fs.
  it("flags a hook's parse of a file's text outside held-file.ts, however the text reaches the parse", () => {
    const ledger = 'import { readLedgerFile } from "../../engine/storage/ledger-paths.js";\n';
    const problems = ownedBuiltinProblems([
      { path: "src/hosts/codex/a.ts", text: `${ledger}async function open(path) {\n  const text = await readLedgerFile(path, dirname(path));\n  const parsed = text === undefined ? [] : JSON.parse(text);\n  return parsed;\n}\n` },
      { path: "src/hosts/cursor/b.ts", text: `${ledger}async function calls(pending) {\n  const text = await readLedgerFile(\`\${pending}.calls\`, dirname(pending));\n  if (text === undefined) return [];\n  try {\n    return schema.parse(JSON.parse(text));\n  } catch {\n    return [];\n  }\n}\n` },
      { path: "src/harness/c.ts", text: 'import { readLedgerFile as read } from "../engine/storage/ledger-paths.js";\nexport async function held(path) {\n  return list(await read(path, "."));\n}\nfunction list(text) {\n  return JSON.parse(text);\n}\n' },
      { path: "src/hosts/cursor/d.ts", text: 'import { readFile } from "node:fs/promises";\nlet text;\ntext = await readFile(path, "utf8");\nconst parsed = JSON.parse(text.trim() || "[]");\n' },
      { path: "src/hosts/e.ts", text: 'import * as fs from "node:fs";\nconst state = JSON.parse(fs.readFileSync(path, "utf8"));\nconst again = JSON.parse(`${await handle.readFile("utf8")}`);\n' },
    ]);
    expect(rules(problems)).toEqual([
      "src/hosts/codex/a.ts:4:held-files", "src/hosts/cursor/b.ts:6:held-files", "src/harness/c.ts:6:held-files",
      "src/hosts/cursor/d.ts:4:held-files", "src/hosts/e.ts:2:held-files", "src/hosts/e.ts:3:held-files",
    ]);
    expect(problems[0].message).toContain(rule("held-files").owner);
  });

  it("allows held-file.ts, a parse of text no file read gave, a file's lines, the exempt functions and code outside the hooks", () => {
    const parsesAFile = 'import { readFileSync } from "node:fs";\nfunction NAME(path) {\n  return JSON.parse(readFileSync(path, "utf8"));\n}\n';
    expect(ownedBuiltinProblems([
      { path: rule("held-files").owner, text: parsesAFile.replace("NAME", "read") },
      { path: "src/hosts/a.ts", text: 'import { readFileSync } from "node:fs";\nfunction size(path) {\n  const text = readFileSync(path, "utf8");\n  return text.length;\n}\nfunction hook(text) {\n  return JSON.parse(text);\n}\nconst input = JSON.parse(stdin);\n' },
      { path: "src/harness/b.ts", text: 'import { readFileSync } from "node:fs";\nconst text = readFileSync(path, "utf8");\nfor (const line of text.split("\\n")) JSON.parse(line);\n' },
      ...[...rule("held-files").exempt.keys()].map(at => ({ path: at.split("#")[0], text: parsesAFile.replace("NAME", at.split("#")[1]) })),
      { path: "src/cli/c.ts", text: parsesAFile.replace("NAME", "read") },
    ])).toEqual([]);
  });

  // An argument past a function's last parameter has no name to bind, whether the function takes the rest as a list or
  // is a same-named function of the file with fewer parameters; that list, as any list, is not followed.
  it("walks a hook's call with more arguments than parameters, and follows no file's text into a rest parameter", () => {
    expect(ownedBuiltinProblems([
      { path: "src/hosts/a.ts", text: "function f(...xs) {}\nf(a, b);\n" },
      { path: "src/hosts/b.ts", text: "function outer() {\n  function f(a, b) {}\n  f(a, b);\n}\nfunction f(a) {}\n" },
      { path: "src/hosts/c.ts", text: 'import { readFileSync } from "node:fs";\nfunction f(...texts) {\n  return JSON.parse(`${texts}`);\n}\nf(readFileSync(path, "utf8"));\n' },
    ])).toEqual([]);
  });

  it("refuses raw Rerail database opens even beside the outbox's own file", () => {
    const path = "src/runtime/remote-outbox.ts";
    const problems = ownedBuiltinProblems([{ path, text: [
      'import Sqlite from "better-sqlite3";',
      'import { DatabaseSync as Builtin } from "node:sqlite";',
      'function openState(home) { return new Sqlite(join(home, REMOTE_OUTBOX_FILE)); }',
      'const open = Sqlite;',
      'new Sqlite(path, { readonly: true });',
      'open(join(home, RERAIL_DATABASE_FILE));',
      'new Builtin("rerail.sqlite");',
    ].join("\n") }]);
    expect(rules(problems)).toEqual([5, 6, 7].map(line => `${path}:${line}:sqlite-open`));
  });

  it("refuses an unlisted home log beside the list or in another writer", () => {
    const problems = ownedBuiltinProblems([
      { path: "src/engine/storage/rerail-home.ts", text: 'const HOME_LOGS = { daemon: { format: "text", files: ["daemon.log"] } };\nconst extra = "extra.log";' },
      { path: "src/hosts/a.ts", text: 'appendFileSync(join(home, "notes.jsonl"), line);\nconst more = `${kind}.log`;\nconst pattern = String.raw`console\\.log`;' },
    ]);
    expect(rules(problems)).toEqual(["src/engine/storage/rerail-home.ts:2:home-logs", "src/hosts/a.ts:1:home-logs", "src/hosts/a.ts:2:home-logs"]);
  });

  it("refuses a home log even when the local has a session reader's name", () => {
    const problems = ownedBuiltinProblems([{ path: "src/hosts/a.ts", text: [
      'const directory = home;',
      'join(directory, "events.jsonl");',
      'join(ledger.directory, "watermarks.jsonl");',
      'join(renamed, SESSION_LEDGER.file);',
    ].join("\n") }]);
    expect(rules(problems)).toEqual(["src/hosts/a.ts:2:home-logs", "src/hosts/a.ts:3:home-logs"]);
  });

  // Before the stores were listed, the session wrote its watermarks with openLedgerFile and each host's hooks wrote
  // the files beside their held steers with writeLedgerFile, each raw: a writer of each folder of a session's records,
  // planted again, however it reaches the two. A write through replaceFile or node:fs is not one the row sees.
  it("flags a call of writeLedgerFile or openLedgerFile outside session-records.ts, however it reaches the two", () => {
    const problems = ownedBuiltinProblems([
      { path: "src/runtime/a.ts", text: 'import * as ledger from "../engine/storage/ledger-paths.js";\nconst file = join(sessionDirectory(root, id), WATERMARKS.file);\nawait ledger.openLedgerFile(file, O_APPEND);\n' },
      { path: "src/hosts/codex/b.ts", text: 'import { writeLedgerFile } from "../../engine/storage/ledger-paths.js";\nawait writeLedgerFile(`${pendingPath(root, "codex", id)}.notes`, folder, text);\n' },
      { path: "src/hosts/cursor/c.ts", text: 'const { writeLedgerFile: write } = await import("../../engine/storage/ledger-paths.js");\nawait write(path, folder, text);\n' },
      { path: "src/harness/d.ts", text: 'export { openLedgerFile } from "../engine/storage/ledger-paths.js";\n' },
    ]);
    expect(rules(problems)).toEqual([
      "src/runtime/a.ts:3:session-records", "src/hosts/codex/b.ts:1:session-records", "src/hosts/cursor/c.ts:1:session-records", "src/harness/d.ts:1:session-records",
    ]);
    expect(problems[0].message).toContain(rule("session-records").owner);
  });

  it("allows session-records.ts its writes, ledger-paths.ts its own, and every reader of a session's records", () => {
    expect(ownedBuiltinProblems([
      { path: rule("session-records").owner, text: 'import { openLedgerFile, writeLedgerFile } from "../engine/storage/ledger-paths.js";\nawait writeLedgerFile(path, folder, text);\n' },
      { path: "src/engine/storage/ledger-paths.ts", text: "export async function writeLedgerFile(path) {\n  return await openLedgerFile(path, 1);\n}\n" },
      { path: "src/hosts/codex/a.ts", text: 'import { readLedgerFile, readLedgerLines } from "../../engine/storage/ledger-paths.js";\nawait readLedgerFile(path, folder);\n' },
      { path: "src/b.ts", text: 'import { writeLedgerFile } from "./ledger-paths.js";\n' },
    ])).toEqual([]);
  });

  it("exits 0 as a process over a repository whose src/ reaches each owned built-in through its owner, reading src/ alone", () => {
    const run = runCheck("check-owned-builtins.mjs", OWNED);
    expect(run.stderr).toBe("");
    expect(run.status).toBe(0);
    expect(run.stdout).toContain(": 2 files ");
  });

  it("exits 1 as a process, naming a reader of a held file planted in a host's hooks", () => {
    const run = runCheck("check-owned-builtins.mjs", {
      ...OWNED,
      "src/hosts/cursor/planted.ts": 'import { readLedgerFile } from "../../engine/storage/ledger-paths.js";\nexport async function planted(pending) {\n  const text = await readLedgerFile(`${pending}.planted`, ".");\n  try {\n    return JSON.parse(text ?? "[]");\n  } catch {\n    return [];\n  }\n}\n',
    });
    expect(printedPlaces(run.stderr)).toEqual(["src/hosts/cursor/planted.ts:5"]);
    expect(run.status).toBe(1);
  });

  it("exits 1 as a process, naming a raw writer of a held-steers folder planted in a host's hooks", () => {
    const run = runCheck("check-owned-builtins.mjs", {
      ...OWNED,
      "src/hosts/cursor/planted.ts": 'import { writeLedgerFile } from "../../engine/storage/ledger-paths.js";\nexport const keep = (pending, note) => writeLedgerFile(`${pending}.note`, ".", note);\n',
    });
    expect(printedPlaces(run.stderr)).toEqual(["src/hosts/cursor/planted.ts:1"]);
    expect(run.status).toBe(1);
  });

  it("exits 1 as a process, naming the file and line of each built-in reached past its owner", () => {
    const run = runCheck("check-owned-builtins.mjs", { ...OWNED, "src/b.ts": 'import { execFile } from "node:child_process";\n' });
    expect(printedPlaces(run.stderr)).toEqual(["src/b.ts:1"]);
    expect(run.status).toBe(1);
  });
});

// Every writer of a session's records takes a store session-records.ts makes through listed(), and rerail scrub reads
// only the stores SESSION_RECORD_STORES names: a store made there and left out of the list goes to disk unscrubbed.
describe("check-owned-builtins over the stores of a session's records", () => {
  /** The records module with `lines` after its maker of stores, in the module's own form. */
  const recordsModule = (...lines) => [
    "function listed<Store extends object>(store: Store): Store {",
    "  return store;",
    "}",
    ...lines,
  ].map(line => `${line}\n`).join("");
  const LEDGER = 'export const SESSION_LEDGER: LineStore = listed({ kind: "lines", folder: "session", file: "events.jsonl" });';
  const NOTES = 'export const HELD_NOTES: WholeStore = listed({ kind: "whole", folder: "held", file: ".notes" });';

  it("exits 1 as a process, naming a store made through listed() that SESSION_RECORD_STORES leaves out", () => {
    const run = runCheck("check-owned-builtins.mjs", {
      ...OWNED,
      [rule("session-records").owner]: recordsModule(LEDGER, NOTES, "export const SESSION_RECORD_STORES: readonly RecordStore[] = [SESSION_LEDGER];"),
    });
    expect(printedPlaces(run.stderr)).toEqual([`${rule("session-records").owner}:5`]);
    expect(run.stderr).toContain("SESSION_RECORD_STORES does not name");
    expect(run.status).toBe(1);
  });

  // The list names stores by their const, so a store made inside another value, or by the maker under another name, is
  // one the list cannot name.
  it("exits 1 as a process, naming a store made inside another value and the maker handed on", () => {
    const run = runCheck("check-owned-builtins.mjs", {
      ...OWNED,
      [rule("session-records").owner]: recordsModule(
        LEDGER,
        'const PAIR = [listed({ kind: "fixed", folder: "held", file: ".mark", text: "" })];',
        "export const make = listed;",
        "export const SESSION_RECORD_STORES: readonly RecordStore[] = [SESSION_LEDGER, PAIR];",
      ),
    });
    expect(printedPlaces(run.stderr)).toEqual([5, 6].map(line => `${rule("session-records").owner}:${line}`));
    expect(run.status).toBe(1);
  });

  it("exits 0 as a process over a records module whose list names every store it makes", () => {
    const run = runCheck("check-owned-builtins.mjs", {
      ...OWNED,
      [rule("session-records").owner]: recordsModule(LEDGER, NOTES, "export const SESSION_RECORD_STORES: readonly RecordStore[] = [SESSION_LEDGER, HELD_NOTES];"),
    });
    expect(run.stderr).toBe("");
    expect(run.status).toBe(0);
  });
});
