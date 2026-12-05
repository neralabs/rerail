#!/usr/bin/env node
// The Node built-ins only one module in src/ may use, each owned by the module that makes it safe on Windows.
//
// Rerail fixes several classes of Windows defect by sending every use of a built-in through one module. Each row of
// RULES names that module (the owner), the built-in modules, the names in them only the owner may reach (or none, when
// no use is safe) or, for a row with `options`, the options only the owner may call them with, the files the rule
// covers, and the reason:
//
//   child-process   node:child_process, anywhere in src/. On Windows Node starts a child with a visible window unless
//                   told otherwise, and a console program (git, node, npm, PowerShell) started by a process with no
//                   console, as Rerail 0.1.3's daemon was, opens a console window that Windows Terminal brings to the
//                   front. One missed option opened a window every few seconds while that daemon ran Git.
//   program-path    With child-process: a call to one of its starters that names the program by a literal that is not
//                   an absolute path. Windows looks for such a program in the current folder first, and Rerail runs
//                   inside repositories it does not trust.
//   file-replace    rename and renameSync of node:fs, anywhere in src/. On Windows renaming onto or from a file another
//                   process holds open fails with EPERM, EACCES or EBUSY for a moment; one unretried rename failed the
//                   daemon's start and another left an agent's edit in place after a rewind.
//   file-link       link and linkSync of node:fs, anywhere in src/ but the files LEFT_OUT names. A file linked into
//                   place with no sync before the link can be left empty by a power cut or a crash just after it, as
//                   the link may reach the disk before the text: the clone's id file was, and Rerail then refused it.
//   file-place      renameWithRetry and renameWithRetrySync of src/engine/file-replace.ts, anywhere in src/ but the
//                   files LEFT_OUT names. A writer that opens its own new file and hands it to them puts it in place
//                   unsynced, as session records were: writeLedgerFile kept its own copy of replaceFile's write, and
//                   the copy missed the sync replaceFile gained. Each helper of the owner that puts a file in place
//                   syncs it first, unless a caller unsynced-replace allows says not to.
//   unsynced-replace  replaceFile given its sync option, anywhere in src/ but ledger-paths.ts, or given options the
//                   check cannot read. The option puts a file in place unsynced. Session records alone take it: a
//                   hook rewrites them while its coding agent waits, and a sync there added 5.5 ms to a hook's median
//                   on a Linux test machine, more than a hook may wait.
//   checkout-paths  realpath and realpathSync of node:fs, in the modules that key records by a checkout path or look
//                   a caller's folder up in its checkout (KEYED). On Windows the JS realpath keeps the caller's
//                   spelling (`c:\work\app`, VS Code's, or 8.3 short names, `C:\Users\RUNNER~1`) while Git prints
//                   `C:/work/app` with long names, so keys resolved both ways never met and no rule ran in the session.
//   no-follow       constants.O_NOFOLLOW of node:fs, anywhere in src/. Windows has no O_NOFOLLOW, and `flags |
//                   undefined` adds nothing, so an open meant to refuse a symbolic link followed a planted one there.
//   folder-removal  rm of node:fs or node:fs/promises called with maxRetries, or with options the check cannot read
//                   (a spread, a variable), anywhere in src/; any other rm is free. That rm repeats the retries at every
//                   level of the folder, each try at a folder removing its contents with a full set again: a file
//                   Windows held one folder down kept a removal trying for minutes rather than 5.5 s.
//
// One walk of each file finds every way to reach a name: an `import` (named, default or namespace), `import x =
// require(...)`, the module's name as an argument of any call (`require`, `import()`, a `createRequire` result,
// `module.require`, `process.getBuiltinModule`), then member access, destructuring and aliases of those
// (`fs.promises.rename`, `const { renameSync } = fs`, `(await import("node:fs/promises")).rename`). Handing a name on
// is a finding too: `export ... from` the module (named, `*` or `* as`), or a local `export` of a binding that holds
// it. Type-only imports and `typeof import(...)` load nothing. A module of the repository is named by its path from the
// root with no extension, which a relative specifier resolves to from the file that names it.
//
//   node scripts/check/check-owned-builtins.mjs   (npm run check:owned-builtins; part of npm run check)
import { dirname, posix, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import ts from "typescript";
import { CODE, codeFiles, eachNode, FS_MODULES as FS, lineOf, originalName, parseSource } from "./source-files.mjs";

/** An absolute POSIX path, a drive-letter path or a UNC path. */
const ABSOLUTE = /^(?:\/|[A-Za-z]:[\\/]|\\\\)/u;
const STARTERS = new Set(["spawn", "spawnSync", "execFile", "execFileSync", "spawnShown"]);

/**
 * The modules that key records by a checkout path, or look a caller's folder up in its checkout: whole folders end in
 * `/`. The API is listed whole because each of its modules takes paths from callers.
 */
export const KEYED = [
  "src/engine/catalog/",
  "src/engine/audit/",
  "src/runtime/runtime.ts",
  "src/runtime/presentation-preference-store.ts",
  "src/api/",
];

const inSrc = path => path.startsWith("src/");
const keyed = path => KEYED.some(entry => (entry.endsWith("/") ? path.startsWith(entry) : path === entry));

/** The module that puts files in place, as a rule names a module of the repository. */
const FILE_REPLACE = "src/engine/file-replace";

/** Why the remote sink's configuration module is left out: it is the whole of the sink's own writes. */
const REMOTE_SINK = "the remote sink's machine id, written to its own file and linked or renamed into place unsynced:"
  + " the sink is in internal testing, and nothing writes the file unless RERAIL_EXPERIMENTAL_REMOTE_SINK is set"
  + " (docs/internal-testing.md)";

/**
 * The files a rule leaves out, each with its reason: each moves a file or folder as it is, whose files it did not write
 * or wrote through the owner first, or writes one only for a feature a regular install does not run. Each path names a
 * file in src/, which the check's tests hold.
 */
export const LEFT_OUT = {
  "file-link": {
    "src/runtime/remote-config.ts": REMOTE_SINK,
  },
  "file-place": {
    "src/runtime/remote-config.ts": REMOTE_SINK,
    "src/engine/code-rule/code-rule-bridge.ts": "the rollback of a person's file (#writeSource), written to its own file"
      + " and renamed over it unsynced: only the rewind steer strategy runs it, in internal testing behind"
      + " RERAIL_EXPERIMENTAL_STEER_STRATEGIES (docs/internal-testing.md)",
    "src/cli/setup-cli.ts": "the uninstall moves Rerail's database files into its backup as they are",
    "src/harness/hook-failures.ts": "moves the full hook failure log aside as it is",
    "src/engine/native/file-lock.ts": "moves the folder that holds a lock into place once replaceFile has written and synced"
      + " the owner file in it: a folder, which no helper of the owner places",
    "src/setup/updater.ts": "moves an installed version's folder and the current link into place: npm wrote that"
      + " version's files and nothing syncs them, so a crash just after the move can leave one empty; no helper of the"
      + " owner places a folder",
  },
};

/** A rule's files: src/, but the owner and the files {@link LEFT_OUT} names for it. */
const outside = id => path => inSrc(path) && !Object.hasOwn(LEFT_OUT[id], path);

/**
 * One owned built-in: `names` are dotted paths inside each of `modules` (`constants.O_NOFOLLOW`); without them every
 * value use of the module is the owner's. With `options`, reaching the names is free and only a call of one given any of
 * those options is the owner's, in its argument `optionsAt` (1, the second, unless given). `covers` picks the files the
 * rule reads, the owner aside.
 */
export const RULES = [
  {
    id: "child-process",
    owner: "src/engine/child-process.ts",
    modules: ["node:child_process", "child_process"],
    covers: inSrc,
    message: "loads node:child_process; import spawn, spawnSync, execFile or execFileSync from src/engine/child-process.ts instead, which hides the child's window on Windows",
    programPath: true,
  },
  {
    id: "file-replace",
    owner: "src/engine/file-replace.ts",
    modules: FS,
    names: ["rename", "renameSync"],
    covers: inSrc,
    message: "renames a file directly; use replaceFile or replaceFileSync from src/engine/file-replace.ts, which sync the new file to the disk first and retry a file Windows holds for a moment, or placeFileSync for a file another writer made",
  },
  {
    id: "file-link",
    owner: "src/engine/file-replace.ts",
    modules: FS,
    names: ["link", "linkSync"],
    covers: outside("file-link"),
    message: "links a file into place directly; use linkNewFileSync from src/engine/file-replace.ts, which syncs the new file to the disk before the link and removes it whatever fails",
  },
  {
    id: "file-place",
    owner: "src/engine/file-replace.ts",
    modules: [FILE_REPLACE],
    names: ["renameWithRetry", "renameWithRetrySync"],
    covers: outside("file-place"),
    message: "puts a file in place with renameWithRetry, which syncs nothing; write it with src/engine/file-replace.ts's replaceFile, replaceFileSync or linkNewFileSync, or place a file another writer made with placeFileSync, each of which syncs it first; a move of what this file did not just write goes in LEFT_OUT with its reason",
  },
  {
    id: "unsynced-replace",
    owner: "src/engine/storage/ledger-paths.ts",
    modules: [FILE_REPLACE],
    names: ["replaceFile"],
    options: ["sync"],
    optionsAt: 2,
    covers: inSrc,
    message: "passes sync to replaceFile, which then puts the file in place unsynced; only src/engine/storage/ledger-paths.ts may, for the session records a hook rewrites while its coding agent waits",
  },
  {
    id: "checkout-paths",
    owner: "src/engine/catalog/checkout-control.ts",
    modules: FS,
    names: ["realpath", "realpathSync"],
    covers: keyed,
    message: "resolves a path with node:fs's realpath; use checkoutRealpath or physicalPath from src/engine/catalog/checkout-control.ts, which spells a Windows path as Git does",
  },
  {
    id: "no-follow",
    owner: "src/engine/no-follow.ts",
    modules: FS,
    names: ["constants.O_NOFOLLOW"],
    covers: inSrc,
    message: "reads O_NOFOLLOW, which Windows lacks, so the open follows a symbolic link there; open with openNoFollow or openNoFollowSync from src/engine/no-follow.ts, which refuse one on every platform",
  },
  {
    id: "folder-removal",
    owner: "src/engine/file-replace.ts",
    modules: FS,
    names: ["rm"],
    options: ["maxRetries"],
    covers: inSrc,
    message: "gives rm maxRetries, which rm repeats at every level of the folder, so a file Windows holds a folder down stalls the removal for minutes; use removeWithRetry from src/engine/file-replace.ts, which counts its own tries",
  },
].map(rule => ({ ...rule, names: rule.names?.map(name => name.split(".")) }));

const PROGRAM_PATH_MESSAGE = "names a program without its folder, which Windows looks for in the current folder first; pass an absolute path (windowsSystemProgram, programOnPath)";

/** `path` inside `module` as a rule names it: a built-in's `default` is the module itself, and fs's `promises` holds the same names. */
function canonical(module, path) {
  const rest = path[0] === "default" ? path.slice(1) : path;
  return (module === "node:fs" || module === "fs") && rest[0] === "promises" ? rest.slice(1) : rest;
}

const startsWith = (path, prefix) => prefix.length <= path.length && prefix.every((part, index) => path[index] === part);

/** Whether `reach` (`{ module, path }`) is exactly a name `rule` owns, or for a rule with no names, the module at all. */
function reaches(rule, reach) {
  if (!rule.modules.includes(reach.module)) return false;
  if (rule.names === undefined) return true;
  const path = canonical(reach.module, reach.path);
  return rule.names.some(name => name.length === path.length && startsWith(name, path));
}

/** Whether handing `reach` on hands on a name `rule` owns: the name itself or anything that holds it. */
function exposes(rule, reach) {
  if (!rule.modules.includes(reach.module)) return false;
  if (rule.names === undefined) return true;
  const path = canonical(reach.module, reach.path);
  return rule.names.some(name => startsWith(name, path));
}

/** The member `key` of what `reach` is. */
const within = (reach, key) => ({ module: reach.module, path: [...reach.path, key] });

const keyText = (name) => (ts.isIdentifier(name) || ts.isStringLiteralLike(name) ? name.text : undefined);

/**
 * The text of a property's name, a computed one's too when it is a string: `a` in `a`, `"a"` and `["a"]`, and none in
 * `[a]`, whose key is the variable's value.
 */
function nameText(name) {
  if (!ts.isComputedPropertyName(name)) return keyText(name);
  return ts.isStringLiteralLike(name.expression) ? name.expression.text : undefined;
}

/** The names in the `{ ... }` of an import or export that are not marked `type`. */
const valueElements = elements => elements.filter(element => !element.isTypeOnly);

/** Whether the `{ ... }` of an import or export brings in values: `{}` loads the module, and so does a value name. */
const namesLoadValues = elements => elements.length === 0 || valueElements(elements).length > 0;

/** Whether an import clause brings in values: a bare import (no clause), a default or namespace import, or `{ ... }`. */
function importLoadsValues(clause) {
  if (clause?.isTypeOnly === true) return false;
  const bindings = clause?.namedBindings;
  return bindings === undefined || ts.isNamespaceImport(bindings) || clause.name !== undefined
    || namesLoadValues(bindings.elements);
}

/** Whether an export declaration hands on values: `*`, `* as m` or `{ ... }`, unless it is `export type`. */
function exportLoadsValues(node) {
  const clause = node.exportClause;
  return !node.isTypeOnly && (clause === undefined || ts.isNamespaceExport(clause) || namesLoadValues(clause.elements));
}

/** Whether an import, export or `import = require` declaration brings in values, not only types. */
function loadsValues(node) {
  if (ts.isImportEqualsDeclaration(node)) return !node.isTypeOnly;
  return ts.isExportDeclaration(node) ? exportLoadsValues(node) : importLoadsValues(node.importClause);
}

/**
 * What `specifier` names from the file at `from`: a module of the repository by its path from the root with no
 * extension (`../file-replace.js` from `src/engine/storage/a.ts` is `src/engine/file-replace`), anything else as written.
 */
function moduleNamed(specifier, from) {
  return specifier.startsWith(".") ? posix.join(posix.dirname(from), specifier).replace(CODE, "") : specifier;
}

/** The watched module an import, export or `import = require` declaration names, as `watched` gives it. */
function declaredModule(node, watched) {
  const specifier = ts.isImportEqualsDeclaration(node)
    ? (ts.isExternalModuleReference(node.moduleReference) ? node.moduleReference.expression : undefined)
    : node.moduleSpecifier;
  return specifier !== undefined && ts.isStringLiteralLike(specifier) ? watched(specifier.text) : undefined;
}

const isImport = node => ts.isImportDeclaration(node) || ts.isImportEqualsDeclaration(node);

/** The names an import clause binds, each with its path in the module: `default`, the module itself or an export's name. */
function clauseBindings(clause) {
  const bindings = clause.namedBindings;
  const named = bindings === undefined ? []
    : ts.isNamespaceImport(bindings) ? [[bindings.name, []]]
    : valueElements(bindings.elements).map(element => [element.name, [originalName(element)]]);
  return clause.name === undefined ? named : [[clause.name, ["default"]], ...named];
}

/** The names an import or `import = require` binds, each with its path in the module; none for `import type`. */
function importBindings(node) {
  if (ts.isImportEqualsDeclaration(node)) return node.isTypeOnly ? [] : [[node.name, []]];
  return node.importClause?.isTypeOnly === false ? clauseBindings(node.importClause) : [];
}

/** The property an object pattern's element reads: `a` in `{ a }`, `{ a: b }`, `{ "a": b }` and `{ ["a"]: b }`. */
const elementKey = element => nameText(element.propertyName ?? element.name);

/** Whether an object literal's property may set one of `names`: a spread, a key the check cannot read, or one of them. */
function propertySets(property, names) {
  if (ts.isSpreadAssignment(property)) return true;
  const key = nameText(property.name);
  return key === undefined || names.includes(key);
}

/** Whether a call's options argument may set one of `names`: options that are no object literal may hold any. */
function optionsSet(options, names) {
  if (options === undefined) return false;
  return !ts.isObjectLiteralExpression(options) || options.properties.some(property => propertySets(property, names));
}

/** The paths an `export ... from` clause hands on: the module itself for `*` and `* as m`, else each value name. */
function reexportedPaths(clause) {
  if (clause === undefined || ts.isNamespaceExport(clause)) return [[]];
  return valueElements(clause.elements).map(element => [originalName(element)]);
}

/** Whether a call starts a program it names by a literal that is not an absolute path: `spawn("git", ...)`. */
function startsBareProgram(call) {
  const [command] = call.arguments;
  return ts.isIdentifier(call.expression) && STARTERS.has(call.expression.text)
    && command !== undefined && ts.isStringLiteralLike(command) && !ABSOLUTE.test(command.text);
}

const isArgument = node => ts.isCallExpression(node.parent) && node.parent.arguments.includes(node);

const exported = node => node.modifiers?.some(modifier => modifier.kind === ts.SyntaxKind.ExportKeyword) === true;

/** The expressions that evaluate to their operand: `(m)`, `await m`, `m!`, `m as T`, `m satisfies T` and `<T>m`. */
const WRAPPERS = new Set([
  ts.SyntaxKind.ParenthesizedExpression,
  ts.SyntaxKind.AwaitExpression,
  ts.SyntaxKind.NonNullExpression,
  ts.SyntaxKind.AsExpression,
  ts.SyntaxKind.SatisfiesExpression,
  ts.SyntaxKind.TypeAssertionExpression,
]);

/** The checks {@link Walk#check} runs at a node of each kind, by method name, in this order. */
const CHECKS = new Map([
  [ts.SyntaxKind.ImportDeclaration, ["checkBindings", "checkLoad"]],
  [ts.SyntaxKind.ImportEqualsDeclaration, ["checkBindings", "checkLoad"]],
  [ts.SyntaxKind.VariableDeclaration, ["checkBindings"]],
  [ts.SyntaxKind.ExportDeclaration, ["checkLoad"]],
  [ts.SyntaxKind.StringLiteral, ["checkLoadingArgument"]],
  [ts.SyntaxKind.NoSubstitutionTemplateLiteral, ["checkLoadingArgument"]],
  [ts.SyntaxKind.PropertyAccessExpression, ["checkMember"]],
  [ts.SyntaxKind.ElementAccessExpression, ["checkMember"]],
  [ts.SyntaxKind.ExportSpecifier, ["checkLocalExport"]],
  [ts.SyntaxKind.ExportAssignment, ["checkExportAssignment"]],
  [ts.SyntaxKind.VariableStatement, ["checkExportedVariables"]],
  [ts.SyntaxKind.CallExpression, ["checkProgram", "checkOptions"]],
]);

/** A file's walk: what each local name reaches inside a watched module, and every finding. */
class Walk {
  constructor(source, rules) {
    this.source = source;
    /** The rules on reaching a module or a name; {@link optionRules} are on the options a call of a name passes. */
    this.rules = rules.filter(rule => rule.options === undefined);
    this.optionRules = rules.filter(rule => rule.options !== undefined);
    this.modules = new Set(rules.flatMap(rule => rule.modules));
    /** @type {Map<string, { module: string, path: string[] }>} */
    this.bindings = new Map();
    /** @type {Map<string, { line: number, rule: string, message: string }>} */
    this.found = new Map();
  }

  report(at, rule, message = rule.message, id = rule.id) {
    const line = lineOf(this.source, at);
    this.found.set(`${line}:${id}`, { line, rule: id, message });
  }

  /** Reports at `at` each rule with names that `test` (`reaches` or `exposes`) finds `reach` breaks, if there is one. */
  reportNamed(test, reach, at) {
    if (reach === undefined) return;
    for (const rule of this.rules) if (rule.names !== undefined && test(rule, reach)) this.report(at, rule);
  }

  /** A value load of `module` breaks every rule that owns the whole module. */
  reportLoad(node, module) {
    for (const rule of this.rules) if (rule.names === undefined && reaches(rule, { module, path: [] })) this.report(node, rule);
  }

  /** The watched module `specifier` names from this file, if it names one. */
  watched(specifier) {
    const module = moduleNamed(specifier, this.source.fileName);
    return this.modules.has(module) ? module : undefined;
  }

  /** Whether `node` is a string naming a watched module. */
  namesModule(node) {
    return ts.isStringLiteralLike(node) && this.watched(node.text) !== undefined;
  }

  /** What `node` evaluates to inside a watched module, if the walk can tell. */
  resolve(node) {
    switch (node.kind) {
      case ts.SyntaxKind.Identifier: return this.bindings.get(node.text);
      case ts.SyntaxKind.PropertyAccessExpression: return this.member(node.expression, node.name.text);
      case ts.SyntaxKind.ElementAccessExpression: return this.member(node.expression, keyText(node.argumentExpression));
      case ts.SyntaxKind.CallExpression: return this.loaded(node);
      default: return WRAPPERS.has(node.kind) ? this.resolve(node.expression) : undefined;
    }
  }

  /** The member `key` of what `base` evaluates to, when that is inside a watched module and the key is known. */
  member(base, key) {
    const reach = key === undefined ? undefined : this.resolve(base);
    return reach === undefined ? undefined : within(reach, key);
  }

  /** The watched module a call loads by naming it as an argument (`require`, `import()`, `process.getBuiltinModule`). */
  loaded(call) {
    const named = call.arguments.find(argument => this.namesModule(argument));
    return named === undefined ? undefined : { module: this.watched(named.text), path: [] };
  }

  /** What a variable's value reaches inside a watched module, if it has one the walk can tell. */
  valueOf(declaration) {
    return declaration.initializer === undefined ? undefined : this.resolve(declaration.initializer);
  }

  /**
   * Records every binding to a watched module before {@link check} reads a use, so a use above its binding resolves.
   * The walk repeats until it adds none: an alias written above the binding it copies (`const n = m` in a function
   * above `const m = require(...)`) is bound only on the second pass, and a use written above the alias needs it.
   */
  bind() {
    const ignore = () => {};
    for (let size = -1; size !== this.bindings.size;) {
      size = this.bindings.size;
      eachNode(this.source, node => this.bindDeclaration(node, ignore));
    }
  }

  /** Binds what an import, `import = require` or variable declaration names, calling `seen` with each binding. */
  bindDeclaration(node, seen) {
    for (const [name, reach] of this.declared(node)) this.bindPattern(name, reach, seen);
  }

  /** Each name an import, `import = require` or variable binds to a watched module, with what it reaches there. */
  declared(node) {
    if (ts.isVariableDeclaration(node)) return this.initialized(node);
    const module = isImport(node) ? declaredModule(node, specifier => this.watched(specifier)) : undefined;
    return module === undefined ? [] : importBindings(node).map(([name, path]) => [name, { module, path }]);
  }

  /** A variable whose value reaches into a watched module (`const m = require("node:fs")`, `const { a } = m`). */
  initialized(declaration) {
    const reach = this.valueOf(declaration);
    return reach === undefined ? [] : [[declaration.name, reach]];
  }

  /** Each name a binding pattern binds, with what it reaches; `visit` also sees every property a pattern reads on the way. */
  bindPattern(name, reach, visit) {
    visit(name, reach);
    if (ts.isIdentifier(name)) this.bindName(name.text, reach);
    else if (ts.isObjectBindingPattern(name)) {
      for (const element of name.elements) this.bindElement(element, reach, visit);
    }
  }

  /** Binds `name` to `reach`, unless an earlier binding holds the name. */
  bindName(name, reach) {
    if (!this.bindings.has(name)) this.bindings.set(name, reach);
  }

  /** One element of an object pattern: a rest element (`...n`) holds the whole object, any other the member it reads. */
  bindElement(element, reach, visit) {
    if (element.dotDotDotToken !== undefined) {
      this.bindPattern(element.name, reach, visit);
      return;
    }
    const key = elementKey(element);
    if (key !== undefined) this.bindPattern(element.name, within(reach, key), visit);
  }

  /** Reports every finding in the file, after {@link bind}: each node gets the checks {@link CHECKS} lists for its kind. */
  check() {
    eachNode(this.source, (node) => {
      for (const name of CHECKS.get(node.kind) ?? []) this[name](node);
    });
  }

  /** An import or variable that binds an owned name: `import { rename } from "node:fs"`, `const { rename } = fs`. */
  checkBindings(node) {
    this.bindDeclaration(node, (_, reach) => this.reportNamed(reaches, reach, node));
  }

  /** An import, export or `import = require` that loads a watched module as a value, and what an export hands on. */
  checkLoad(node) {
    const module = declaredModule(node, specifier => this.watched(specifier));
    if (module === undefined || !loadsValues(node)) return;
    this.reportLoad(node, module);
    if (ts.isExportDeclaration(node)) this.checkReexport(node, module);
  }

  /** `export ... from` a watched module hands on each name it re-exports, and `*` hands on all of them. */
  checkReexport(node, module) {
    for (const path of reexportedPaths(node.exportClause)) this.reportNamed(exposes, { module, path }, node);
  }

  /** A watched module named as an argument of any call loads it, reported at the statement the call is in. */
  checkLoadingArgument(node) {
    if (!this.namesModule(node) || !isArgument(node)) return;
    this.reportLoad(ts.findAncestor(node, ts.isStatement) ?? node, this.watched(node.text));
  }

  /** A member read of an owned name: `fs.rename`, `fs["rename"]`, `fs.promises.rename`. */
  checkMember(node) {
    this.reportNamed(reaches, this.resolve(node), node);
  }

  /** A name handed on from this module: `export { fs }`. */
  checkLocalExport(node) {
    if (node.isTypeOnly || node.parent.parent.moduleSpecifier !== undefined) return;
    this.reportNamed(exposes, this.bindings.get(originalName(node)), node);
  }

  /** A value handed on as this module's default: `export default fs`. */
  checkExportAssignment(node) {
    this.reportNamed(exposes, this.resolve(node.expression), node);
  }

  /** An exported variable that holds a name: `export const p = fs.promises`. */
  checkExportedVariables(node) {
    if (!exported(node)) return;
    for (const declaration of node.declarationList.declarations) {
      this.reportNamed(exposes, this.valueOf(declaration), declaration);
    }
  }

  /** A call of a name a rule with `options` owns, passing one of them: `rm(path, { maxRetries: 10 })`. */
  checkOptions(call) {
    const reach = this.resolve(call.expression);
    if (reach === undefined) return;
    for (const rule of this.optionRules) {
      if (reaches(rule, reach) && optionsSet(call.arguments[rule.optionsAt ?? 1], rule.options)) this.report(call, rule);
    }
  }

  /** A call that names its program without a folder, reported as program-path under each rule with `programPath`. */
  checkProgram(call) {
    if (!startsBareProgram(call)) return;
    for (const rule of this.rules) {
      if (rule.programPath === true) this.report(call, rule, PROGRAM_PATH_MESSAGE, "program-path");
    }
  }
}

/**
 * Every problem in `files` (`{ path, text }`, repository-relative `/`-separated paths) under `rules`, as `{ path, line,
 * rule, message }`, in file order and then by line. Each file is parsed once, for all the rules that cover it.
 */
export function ownedBuiltinProblems(files, rules = RULES) {
  const problems = [];
  for (const { path, text } of files) {
    if (!CODE.test(path)) continue;
    const applying = rules.filter(rule => rule.owner !== path && rule.covers(path));
    if (applying.length === 0) continue;
    const walk = new Walk(parseSource(path, text), applying);
    walk.bind();
    walk.check();
    const found = [...walk.found.values()].sort((a, b) => a.line - b.line);
    for (const { line, rule, message } of found) problems.push({ path, line, rule, message });
  }
  return problems;
}

if (process.argv[1] !== undefined && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const files = codeFiles(resolve(dirname(fileURLToPath(import.meta.url)), "..", ".."), "src");
  const problems = ownedBuiltinProblems(files);
  for (const { path, line, rule, message } of problems) console.error(`${path}:${line}: [${rule}] ${message}`);
  console.log(problems.length === 0
    ? `check-owned-builtins: ${files.length} files reach ${RULES.map(rule => rule.id).join(", ")} only through their owners`
    : `check-owned-builtins: ${problems.length} problem(s)`);
  process.exit(problems.length === 0 ? 0 : 1);
}
