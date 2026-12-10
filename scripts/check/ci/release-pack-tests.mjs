import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { posix } from "node:path";
import ts from "typescript";

// Full pack validation uses archives. Only tests of the standalone core-range check join Release CI.
const rangeModule = /^conformance\/pack-validation\.[jt]s$/u;

function namedValues(clause) {
  const bindings = clause?.namedBindings;
  if (!clause || clause.isTypeOnly || !bindings || !ts.isNamedImports(bindings)) return [];
  return bindings.elements.filter(item => !item.isTypeOnly).map(item => (item.propertyName ?? item.name).text);
}

function checksRange(file, declaration) {
  if (!ts.isImportDeclaration(declaration) || !ts.isStringLiteral(declaration.moduleSpecifier)) return false;
  const specifier = declaration.moduleSpecifier.text;
  if (!specifier.startsWith(".")) return false;
  return rangeModule.test(posix.join(posix.dirname(file), specifier)) &&
    namedValues(declaration.importClause).includes("validatePackCoreRange");
}

function isRangeTest(file) {
  if (!/\.(?:test|spec)\.[cm]?[jt]sx?$/u.test(file)) return false;
  const source = ts.createSourceFile(file, readFileSync(file, "utf8"), ts.ScriptTarget.Latest);
  return source.statements.some(declaration => checksRange(file, declaration));
}

const files = execFileSync("git", ["ls-files", "-z", "--", "test/"], { encoding: "utf8" }).split("\0");
const tests = files.filter(isRangeTest);
if (tests.length === 0) {
  process.stderr.write("ERR_NO_RELEASE_PACK_TESTS: No release pack range tests found\n");
  process.exitCode = 1;
} else {
  process.stdout.write(`${tests.join("\n")}\n`);
}
