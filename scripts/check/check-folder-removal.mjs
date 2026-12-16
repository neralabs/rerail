#!/usr/bin/env node
// Every folder a test makes is removed through test/support/platform/remove-folder.ts.
//
// On Windows a folder cannot be removed while a process runs in it or holds a file in it (EBUSY, EPERM). A test that
// removed its temp folder with one `rm` failed whenever something still held it: a Git a session left running, a
// daemon or database not closed, or antivirus scanning a file just written. The helper fails at once, naming the
// process, when one the test started still runs there, and otherwise retries as Rerail's own removals do; this check
// keeps every test on it.
//
//   node scripts/check/check-folder-removal.mjs   (npm run check:folder-removal; part of npm run check)
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import ts from "typescript";
import { optionsSet, ownedBuiltinProblems } from "./check-owned-builtins.mjs";
import { codeFiles, FS_MODULES } from "./source-files.mjs";

export const HELPER = "test/support/platform/remove-folder.ts";
/** Files left to remove folders themselves, each with the reason. */
export const EXEMPT = new Map([
  ["test/scripts/ensure-sqlite.test.mjs", "runs under `node --test`, which cannot load the TypeScript helper"],
  ["test/scripts/journeys-record.test.mjs", "runs under `node --test`, which cannot load the TypeScript helper"],
  ["test/scripts/sql-execution-budget.test.mjs", "runs under `node --test`, which cannot load the TypeScript helper"],
  ["test/scripts/sql-profile.test.mjs", "runs under `node --test`, which cannot load the TypeScript helper"],
  ["test/scripts/sql-profile/session-parity.test.mjs", "runs under `node --test`, which cannot load the TypeScript helper"],
  ["test/support/platform/remove-folder.test.ts", "shows the one try the helper replaces failing while a process runs in the folder"],
  ["test/support/temporary/run-folder.ts", "runs in vitest's own process, not in a test: it makes writable a read-only folder a killed test left, puts back the owner file of a run folder it removed only in part, and leaves a folder it cannot remove for the next run after about 1 s of tries for its own and 100 ms for an ended run's, which the end of each run waits for, where the helper retries over 5.5 s"],
]);

function isMockImplementation(fn) {
  if (fn === undefined || !ts.isCallExpression(fn.parent)) return false;
  const mock = fn.parent.expression;
  return ts.isPropertyAccessExpression(mock) && mock.name.text === "mockImplementation";
}

/** A mock passing the caller's path and options straight to the real rm runs the code under test, not cleanup. */
function forwardsRemoval(call) {
  const fn = ts.findAncestor(call, ts.isFunctionLike);
  if (!isMockImplementation(fn) || call.arguments.length !== 2) return false;
  return call.arguments.every((arg, index) => {
    const parameter = fn.parameters[index];
    return ts.isIdentifier(arg) && arg.text === parameter?.name.text && parameter.initializer === undefined;
  });
}

/** An explicit `recursive: false` removes a file. A spread or unreadable options might remove a folder. */
function removesFolder(call) {
  return optionsSet(call.arguments[1], ["recursive"], property => property.initializer?.kind !== ts.SyntaxKind.FalseKeyword)
    && !forwardsRemoval(call);
}

const cleanup = {
  owner: HELPER,
  covers: path => path.startsWith("test/") && !EXEMPT.has(path),
  message: `removes a folder directly; use removeFolder or removeFolderSync from ${HELPER}, which names a process the test left running in it and waits out any other holder on Windows`,
};
const RULES = [
  { ...cleanup, id: "test-rm", modules: FS_MODULES, names: [["rm"], ["rmSync"]], calls: removesFolder },
  { ...cleanup, id: "test-rmdir", modules: FS_MODULES, names: [["rmdir"], ["rmdirSync"]], calls: () => true },
  { ...cleanup, id: "test-rimraf", modules: ["rimraf"] },
];

/** Every problem in `files` (`{ path, text }`, repository-relative `/`-separated paths), as `{ path, line, rule, message }`. */
export function folderRemovalProblems(files) {
  return ownedBuiltinProblems(files, RULES);
}

if (process.argv[1] !== undefined && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const files = codeFiles(resolve(dirname(fileURLToPath(import.meta.url)), "..", ".."), "test");
  const problems = folderRemovalProblems(files);
  for (const { path, line, rule, message } of problems) console.error(`${path}:${line}: [${rule}] ${message}`);
  console.log(problems.length === 0
    ? `check-folder-removal: ${files.length} files remove folders only through ${HELPER}`
    : `check-folder-removal: ${problems.length} problem(s)`);
  process.exit(problems.length === 0 ? 0 : 1);
}
