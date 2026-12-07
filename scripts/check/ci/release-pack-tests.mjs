import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { posix } from "node:path";
import ts from "typescript";

// Use named imports from these modules in tests of the release range. Other exports from the
// same modules, such as the version writer and suppression checks, do not check the range.
const rangeImports = new Map([
  ["conformance/pack-validation.js", /^(?:validatePack|\w+RangeFailure)$/u],
  ["conformance/pack-validation.ts", /^(?:validatePack|\w+RangeFailure)$/u],
  ["scripts/release/core.mjs", /^admitsRefusingCore$/u],
  ["test/engine/support/pack-suite.js", /^describePacks$/u],
  ["test/engine/support/pack-suite.ts", /^describePacks$/u],
]);

function namedValues(clause) {
  const bindings = clause?.namedBindings;
  if (!clause || clause.isTypeOnly || !bindings || !ts.isNamedImports(bindings)) return [];
  return bindings.elements.filter(item => !item.isTypeOnly).map(item => (item.propertyName ?? item.name).text);
}

function checksRange(file, declaration) {
  if (!ts.isImportDeclaration(declaration) || !ts.isStringLiteral(declaration.moduleSpecifier)) return false;
  const specifier = declaration.moduleSpecifier.text;
  if (!specifier.startsWith(".")) return false;
  const names = rangeImports.get(posix.join(posix.dirname(file), specifier));
  return names !== undefined && namedValues(declaration.importClause).some(name => names.test(name));
}

function isRangeTest(file) {
  if (!/\.(?:test|spec)\.[cm]?[jt]sx?$/u.test(file)) return false;
  const source = ts.createSourceFile(file, readFileSync(file, "utf8"), ts.ScriptTarget.Latest);
  return source.statements.some(declaration => checksRange(file, declaration));
}

const files = execFileSync("git", ["ls-files", "-z", "--", "test/"], { encoding: "utf8" }).split("\0");
const tests = files.filter(isRangeTest);
if (tests.length === 0) throw new Error("No release pack range tests found");
process.stdout.write(`${tests.join("\n")}\n`);
