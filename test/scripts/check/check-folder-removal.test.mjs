// scripts/check/check-folder-removal.mjs: every folder a test makes is removed through the helper that names a process
// left running in it and waits out any other holder on Windows.

import { describe, expect, it } from "vitest";
import { EXEMPT, folderRemovalProblems, HELPER } from "../../../scripts/check/check-folder-removal.mjs";
import { printedPlaces, runCheck } from "../support/run-check.mjs";

const rules = (problems) => problems.map(({ path, line, rule }) => `${path}:${line}:${rule}`);

/** A repository whose tests remove folders only through the helper, and whose src/ removes one itself. */
const CLEAN = {
  "test/a.test.ts": 'import { removeFolder } from "./support/platform/remove-folder.js";\nawait removeFolder(root);\n',
  "test/b.test.ts": 'import { rm } from "node:fs/promises";\nawait rm(file, { force: true });\n',
  "src/a.ts": 'import { rm } from "node:fs/promises";\nawait rm(path, { recursive: true });\n',
};

describe("check-folder-removal", () => {
  it("flags a test that removes its temp folder directly", () => {
    const problems = folderRemovalProblems([{
      path: "test/a.test.ts",
      text: 'import { mkdtemp, rm } from "node:fs/promises";\nafterEach(async () => {\n  await rm(root, { recursive: true, force: true });\n});\n',
    }]);
    expect(rules(problems)).toEqual(["test/a.test.ts:3:test-rm"]);
    expect(problems[0].message).toContain(HELPER);
  });

  it("flags every other way a test removes a folder itself", () => {
    expect(rules(folderRemovalProblems([
      { path: "test/b.test.ts", text: 'import { rmSync as remove } from "node:fs";\nremove(root, { force: true, recursive: true });\n' },
      { path: "test/c.test.ts", text: 'import * as fs from "node:fs";\nfs.rmSync(root, { recursive: true });\nfs.rmdirSync(root);\n' },
      { path: "test/d.test.mjs", text: 'import fs from "fs";\nawait fs.promises.rm(root, options);\n' },
      { path: "test/e.test.ts", text: 'import { promises as p } from "node:fs";\nawait p.rmdir(root);\nawait p.rm(root, { ...forced });\n' },
      { path: "test/support/f.ts", text: 'import { rimraf } from "rimraf";\n' },
    ]))).toEqual([
      "test/b.test.ts:2:test-rm", "test/c.test.ts:2:test-rm", "test/c.test.ts:3:test-rmdir", "test/d.test.mjs:2:test-rm",
      "test/e.test.ts:2:test-rmdir", "test/e.test.ts:3:test-rm", "test/support/f.ts:1:test-rimraf",
    ]);
  });

  it.each([
    ['const { rmSync } = await import("node:fs");', 'rmSync'],
    ['', '(await import("fs")).rmSync'],
    ['', 'require("node:fs").rmSync'],
    ['', 'createRequire(import.meta.url)("fs").rmSync'],
    ['import fs = require("fs");', 'fs.rmSync'],
    ['const { rm: remove } = await vi.importActual("node:fs/promises");', 'remove'],
    ['', 'process.getBuiltinModule("node:fs").promises.rm'],
    ['import * as fs from "fs"; const { rmSync } = fs;', 'rmSync'],
    ['import { rmSync } from "fs"; const remove = rmSync;', 'remove'],
    ['import fs from "fs";', 'fs["rmSync"]'],
  ])("flags recursive cleanup through %s %s at the call", (binding, removal) => {
    const text = `${binding}\n${removal}(root, { recursive: true });\n`;
    expect(rules(folderRemovalProblems([{ path: "test/a.ts", text }]))).toEqual(["test/a.ts:2:test-rm"]);
  });

  it("flags loading rimraf but only calling rmdir, even without an import statement", () => {
    const text = 'require("rimraf");\nawait import("rimraf");\nconst { rmdir } = require("fs/promises");\nawait rmdir(root);\n';
    expect(rules(folderRemovalProblems([{ path: "test/a.ts", text }]))).toEqual([
      "test/a.ts:1:test-rimraf", "test/a.ts:2:test-rimraf", "test/a.ts:4:test-rmdir",
    ]);
  });

  it("distinguishes a mock forwarding the caller's arguments from its own cleanup", () => {
    const text = `const { rm: actualRm } = await vi.importActual("node:fs/promises");
vi.mocked(rm).mockImplementation(async (path, options) => {
  await actualRm(path, options);
  await actualRm(other, options);
  await actualRm(path, { recursive: true });
});
const cleanup = (path, options) => actualRm(path, options);`;
    expect(rules(folderRemovalProblems([{ path: "test/a.ts", text }]))).toEqual([
      "test/a.ts:4:test-rm", "test/a.ts:5:test-rm", "test/a.ts:7:test-rm",
    ]);
  });

  it("allows removing one file, the helper itself, the exempt files and code outside test/", () => {
    expect(folderRemovalProblems([
      { path: "test/a.test.ts", text: 'import { rm, rmSync } from "node:fs/promises";\nawait rm(file);\nrmSync(file, { force: true, recursive: false });\n' },
      { path: "test/b.test.ts", text: 'import { removeFolder } from "./support/platform/remove-folder.js";\nawait removeFolder(root);\n' },
      { path: "test/c.test.ts", text: 'import type { rm } from "node:fs/promises";\nconst fake: typeof rm = async () => {};\nawait fake(root, { recursive: true });\n' },
      { path: HELPER, text: 'import { rm } from "node:fs/promises";\nawait rm(path, { recursive: true, force: true });\n' },
      ...[...EXEMPT.keys()].map(path => ({ path, text: 'import { rm } from "node:fs/promises";\nawait rm(prefix, { recursive: true, force: true });\n' })),
      { path: "src/a.ts", text: 'import { rm } from "node:fs/promises";\nawait rm(path, { recursive: true });\n' },
    ])).toEqual([]);
  });

  it("exits 0 as a process over a repository whose test/ removes folders only through the helper, reading test/ alone", () => {
    const run = runCheck("check-folder-removal.mjs", CLEAN);
    expect(run.stderr).toBe("");
    expect(run.status).toBe(0);
    expect(run.stdout).toContain(": 2 files ");
  });

  it("exits 1 as a process, naming the file and line of each folder a test removes itself", () => {
    const run = runCheck("check-folder-removal.mjs", {
      ...CLEAN,
      "test/c.test.ts": 'import { rmSync } from "node:fs";\nrmSync(root, { recursive: true, force: true });\n',
    });
    expect(printedPlaces(run.stderr)).toEqual(["test/c.test.ts:2"]);
    expect(run.status).toBe(1);
  });
});
