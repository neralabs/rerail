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
//   git-starts      startGit, runGitSync and runGitSyncBytes of src/engine/git-start.ts, anywhere in src/. Every Git process Rerail
//                   starts goes through src/engine/git.ts so safe config, lazy-fetch protection, the filter-driver
//                   guard and per-question Git start counting apply to every start.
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
//                   syncs it first, except for an empty session marker.
//   unsynced-replace  Only file-replace.ts and ledger-paths.ts may load the private async writer. One exports the
//                   replacement that always syncs; the other skips the sync only when there are no bytes to lose.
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
//   rule-file-stamps  lstatSync, statSync, readdirSync, opendirSync, existsSync, accessSync and readlinkSync of node:fs,
//                   in every module of the catalog's code that the modules deciding whether a kept catalog is served
//                   (KEPT_CATALOG_BUILDERS) reach by value imports, but those READ_ONLY_FOR_A_BUILD names with why. The
//                   daemon gives the installed and session catalogs back unstamped while its file watch reports no
//                   change to what src/engine/catalog/watch/rule-file-reads.ts read for them, so a stamp read past that
//                   module would go stale with no sign. A read that must go to the disk (a miss, a command) takes
//                   diskRuleFileReads() from the same module. The rule lets through readFileSync, openSync, fstatSync,
//                   realpathSync and node:fs/promises, and any read in a READ_ONLY_FOR_A_BUILD module, which it leaves
//                   out whole.
//   held-files      A `JSON.parse` of a file's text in the code a hook runs (src/hosts/, src/harness/), the text read
//                   by node:fs's readFile or readFileSync, a FileHandle's readFile or readLedgerFile, and followed
//                   through variables, `??`, `||`, `+`, templates, trims and slices, and the parameters of the file's
//                   own functions. Every file a host's hooks keep for a session between its events (`<host>-pending/`)
//                   is read by src/harness/pending/held-file.ts, which names a damaged one once, never by its text,
//                   and puts it right. Each reader that decoded such a file itself picked its own way: one threw and
//                   stopped every later hook of a Codex session, others read damage as nothing and named nothing. The
//                   lines of a file read one by one (split) are records of another kind, and are not followed. EXEMPT
//                   names the functions left to decode a file of their own, each with the reason.
//   session-records writeLedgerFile and openLedgerFile of src/engine/storage/ledger-paths.ts, anywhere in src/: the
//                   writes into a session's records, which follow no symbolic link below `.rerail`. Each file there
//                   (the ledger, the watermarks, the held steers and each file hooks keep beside them) is written
//                   through its store in src/runtime/session-records.ts, in the store's disk form, and `rerail scrub`
//                   scrubs each store that list names with the same form. Each writer that called these itself chose
//                   what to scrub alone: the watermarks and four files beside the held steers went to disk raw, and the
//                   scrub, which kept its own list of files, never read them. In session-records.ts itself, each
//                   store made through `listed()`, which every writer takes, must be named in SESSION_RECORD_STORES,
//                   the list the scrub reads (`unlistedStoreProblems`).
//   home-logs       Literal .log and .jsonl filenames apart from the session stores belong in HOME_LOGS. A filename
//                   beside the list, even in the owner, gives a writer a log that `rerail scrub` never reads.
//   sqlite-open     A better-sqlite3 connection, with or without `new`, anywhere in src/ but the opens SQLITE_OPENS
//                   names (src/engine/storage/damage/observed-sqlite.ts and the stores other than rerail.sqlite). A
//                   connection opened elsewhere reports no damaged page: status, hooks and the daemon then say nothing
//                   of a damaged database, and a caller that passes just `path` may still open rerail.sqlite.
//
// One walk of each file finds every way to reach a name: an `import` (named, default or namespace), `import x =
// require(...)`, the module's name as an argument of any call (`require`, `import()`, a `createRequire` result,
// `module.require`, `process.getBuiltinModule`), then member access, destructuring and aliases of those
// (`fs.promises.rename`, `const { renameSync } = fs`, `(await import("node:fs/promises")).rename`). Handing a name on
// is a finding too: `export ... from` the module (named, `*` or `* as`), or a local `export` of a binding that holds
// it. Type-only imports and `typeof import(...)` load nothing. For a relative specifier, rules match the repository
// path from the importing file: the TypeScript source path for session-records, or the path without an extension
// for file-place and unsynced-replace.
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

// A raw handle may point at rerail.sqlite even when its caller passes just `path`. Allow only the factory and the
// known other stores. Uninstall reads checkouts with Node before removing the native driver and reports its own error.
const SQLITE_OPENS = new Map([
  ["src/engine/storage/damage/observed-sqlite.ts#openObservedSqlite", "path"],
  ["src/runtime/remote-outbox.ts#openState", "REMOTE_OUTBOX_FILE"],
  ["src/runtime/remote-cursors.ts#takenByRemotes", "outboxPath"],
  ["src/setup/claude-status-store.ts#openStatusDatabase", "path"],
  ["src/setup/settings-entries-store.ts#openDatabase", "path"],
  ["src/cli/setup-cli.ts#recordedCheckouts", "path"],
]);

function allowedSqliteOpen(path, call) {
  const file = call.arguments?.[0];
  if (!file || file.text === ":memory:") return true;
  const target = ts.isCallExpression(file) ? file.arguments.at(-1) ?? file : file;
  return SQLITE_OPENS.get(`${path}#${functionName(call)}`) === target.getText();
}

function sqliteConstructor({ module, path }) {
  const name = canonical(module, path).join(".");
  if (module === "node:sqlite") return name === "DatabaseSync";
  return module === "better-sqlite3" && name === "";
}

const inHookCode = path => path.startsWith("src/hosts/") || path.startsWith("src/harness/");

/**
 * The modules that decide whether the daemon serves a kept catalog: the installed packs (`loadRuleCatalog`), a
 * checkout's session catalog (`sessionRuleCatalog`: the packs its `.rerail/packs.json` lists, its own rules, its
 * `.rerail/rerail.json`), and the `.rerail` files' digests an edit's check compares (`unchangedRules`).
 */
export const KEPT_CATALOG_BUILDERS = [
  "src/engine/catalog/rule-catalog.ts",
  "src/engine/catalog/packs-file/checkout-packs.ts",
  "src/engine/catalog/worktree-pack.ts",
  "src/engine/rr/rr-rule-files.ts",
];

/** The catalog's own code: the reach from {@link KEPT_CATALOG_BUILDERS} follows imports only into modules under these. */
const CATALOG_CODE = ["src/engine/catalog/", "src/engine/rr/rr-rule-"];

/**
 * The modules a builder reaches that read the disk only where no kept catalog is checked, each with why: rule-file-stamps
 * leaves them out. Each of them is a whole file, so a stamp read added to one passes the check; each function of theirs
 * that a freshness check calls takes the check's reads instead.
 */
export const READ_ONLY_FOR_A_BUILD = {
  "src/engine/catalog/checkout-control.ts": "resolves a path's physical folder, which the owner itself asks to place its watches",
  "src/engine/catalog/rule-documents.ts": "reads a rule document's text and lists a folder of documents for a build, which runs once a stamp"
    + " moved; unreadableEntryAt and listRulesFolderThrough, which a freshness check calls, take its reads",
  "src/engine/catalog/rule-packs.ts": "checks a pack's documents while it reads the pack for a build, which runs once a stamp moved;"
    + " unreadablePackEntry, which a freshness check calls, takes its reads",
  "src/engine/catalog/rule-pack-matcher.ts": "lists a repository's folders and manifests to suggest packs, which no catalog reads",
};

/** The value imports of the module `source`, each relative one by its TypeScript source path. */
function valueImports(source) {
  return source.statements
    .filter(node => (ts.isImportDeclaration(node) || ts.isExportDeclaration(node)) && node.moduleSpecifier !== undefined && loadsValues(node))
    .map(node => specifierModule(node.moduleSpecifier.text, source.fileName));
}

/** Each module of `files` that `roots` reach by value imports through modules whose paths start with one of `within`. */
export function reachedModules(files, roots, within) {
  const texts = new Map(files.map(file => [file.path, file.text]));
  const reached = new Set();
  const next = roots.filter(path => texts.has(path));
  while (next.length > 0) {
    const path = next.pop();
    if (reached.has(path)) continue;
    reached.add(path);
    const imported = valueImports(parseSource(path, texts.get(path)));
    next.push(...imported.filter(module => texts.has(module) && within.some(prefix => module.startsWith(prefix))));
  }
  return reached;
}

/** The module of src/ that reads and writes session record files, by its repository path. */
const LEDGER_PATHS = "src/engine/storage/ledger-paths.ts";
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
    "src/engine/storage/hook-records/hook-failures.ts": "moves the full hook failure log aside as it is",
    "src/engine/file-replace/async.ts": "the shared implementation that performs the ordinary synced replacement and"
      + " the separate session-record replacement; only their two callers may load it",
    "src/engine/rr/programs/rr-program-image.ts": "moves the closed program store as a folder after replaceFile writes its digest;"
      + " an interrupted publication is a cache miss, and no file helper places a folder",
    "src/engine/native/file-lock.ts": "moves the folder that holds a lock into place once replaceFile has written and synced"
      + " the owner file in it: a folder, which no helper of the owner places",
    "src/setup/gpu-kernels.ts": "moves the GPU kernels package's staging prefix into place once its signature is"
      + " checked: a folder npm wrote, which no helper of the owner places",
    "src/setup/configuration-install.ts": "moves core's staging prefix into an install's core folder once its signatures"
      + " are checked: a folder npm wrote, which no helper of the owner places",
    "src/setup/updater.ts": "moves an installed version's folder and the current link into place: npm wrote that"
      + " version's files and nothing syncs them, so a crash just after the move can leave one empty; no helper of the"
      + " owner places a folder",
  },
};

/** A rule's files: src/, but the owner and the files {@link LEFT_OUT} names for it. */
const outside = id => path => inSrc(path) && !Object.hasOwn(LEFT_OUT[id], path);

/**
 * One owned built-in: `names` are dotted paths inside each of `modules` (`constants.O_NOFOLLOW`); without them every
 * value use of the module is the owner's. With `options`, reaching the names is free and only a call with one of those
 * options in its second argument is the owner's. `covers` picks the files the rule reads, the owner aside.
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
    id: "git-starts",
    owner: "src/engine/git.ts",
    modules: ["src/engine/git-start"],
    names: ["startGit", "runGitSync", "runGitSyncBytes"],
    covers: inSrc,
    message: "starts Git through git-start directly; run Git through src/engine/git.ts so safe config, lazy-fetch protection, the filter-driver guard and Git start counting apply",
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
    modules: ["src/engine/file-replace/async"],
    covers: path => inSrc(path) && path !== "src/engine/file-replace.ts",
    message: "loads the private async file writer; use replaceFile from src/engine/file-replace.ts, which always syncs. The unsynced entry is only for src/engine/storage/ledger-paths.ts",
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
  {
    id: "session-records",
    owner: "src/runtime/session-records.ts",
    modules: [LEDGER_PATHS],
    names: ["writeLedgerFile", "openLedgerFile"],
    covers: inSrc,
    message: "writes a session record file itself; write it through its store in src/runtime/session-records.ts, whose disk form rerail scrub writes back from the same list of stores, adding the store there if it is new",
  },
  {
    id: "rule-file-stamps",
    owner: "src/engine/catalog/watch/rule-file-reads.ts",
    modules: FS,
    names: ["lstatSync", "statSync", "readdirSync", "opendirSync", "existsSync", "accessSync", "readlinkSync"],
    reach: { from: KEPT_CATALOG_BUILDERS, within: CATALOG_CODE },
    covers: (path, reached) => reached.has(path) && !Object.hasOwn(READ_ONLY_FOR_A_BUILD, path),
    message: "reads a file's or folder's stamp from the disk where a kept catalog is checked by its stamps, so the daemon, which skips its stamps while its watch reports nothing, would serve it stale; read it through src/engine/catalog/watch/rule-file-reads.ts: ruleFileReads() for a stamp, which the watch keeps, or diskRuleFileReads() for a read that must go to the disk",
  },
  {
    id: "held-files",
    owner: "src/harness/pending/held-file.ts",
    modules: [...FS, LEDGER_PATHS],
    names: ["readFile", "readFileSync", "readLedgerFile"],
    decodes: true,
    covers: inHookCode,
    exempt: new Map([
      ["src/harness/hook-adapter.ts#foundLock", "reads the holder a session's lock file names, in <host>-locks/: a file a hook makes empty and fills, so text that does not parse is a holder not yet written, not damage"],
    ]),
    message: "parses a file's text itself; a file a hook keeps for its session (`<host>-pending/`) is read with readHeldFile or readHeldList from src/harness/pending/held-file.ts, which names a damaged one once, never by its text, and puts it right",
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

/** A module as session-records names it: a relative import by its TypeScript source path, any other as written. */
function specifierModule(specifier, importer) {
  if (!specifier.startsWith("./") && !specifier.startsWith("../")) return specifier;
  return posix.normalize(posix.join(posix.dirname(importer), specifier)).replace(/\.js$/u, ".ts");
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

/** The nodes that hold their own names: a function's parameters and the variables and functions of its body. */
const SCOPES = new Set([
  ts.SyntaxKind.SourceFile,
  ts.SyntaxKind.FunctionDeclaration,
  ts.SyntaxKind.FunctionExpression,
  ts.SyntaxKind.ArrowFunction,
  ts.SyntaxKind.MethodDeclaration,
  ts.SyntaxKind.Constructor,
  ts.SyntaxKind.GetAccessor,
  ts.SyntaxKind.SetAccessor,
]);

/** The operators whose value holds an operand's text: `a ?? b`, `a || b`, `a + b`. */
const TEXT_JOINS = new Set([ts.SyntaxKind.QuestionQuestionToken, ts.SyntaxKind.BarBarToken, ts.SyntaxKind.PlusToken]);

/** The string methods whose value holds the text they are called on. */
const TEXT_METHODS = new Set(["trim", "trimStart", "trimEnd", "slice", "substring", "replace", "replaceAll", "toString"]);

const isJsonParse = call => ts.isPropertyAccessExpression(call.expression) && call.expression.name.text === "parse"
  && ts.isIdentifier(call.expression.expression) && call.expression.expression.text === "JSON";

/** Adds each name a binding pattern binds to `names`. */
function addBound(name, names) {
  if (ts.isIdentifier(name)) names.add(name.text);
  else for (const element of name.elements) if (!ts.isOmittedExpression(element)) addBound(element.name, names);
}

/** The names `scope` declares itself: its parameters, and the variables and functions of its body outside inner functions. */
function declaredNames(scope) {
  const names = new Set();
  for (const parameter of scope.parameters ?? []) addBound(parameter.name, names);
  const visit = (node) => {
    if (ts.isFunctionDeclaration(node) && node.name !== undefined) names.add(node.name.text);
    if (ts.isVariableDeclaration(node)) addBound(node.name, names);
    if (!SCOPES.has(node.kind)) ts.forEachChild(node, visit);
  };
  ts.forEachChild(scope, visit);
  return names;
}

/** A variable whose value is a function written there: `const f = () => ...`, `const f = function () {...}`. */
const isFunctionVariable = node => ts.isVariableDeclaration(node) && ts.isIdentifier(node.name) && node.initializer !== undefined
  && SCOPES.has(node.initializer.kind);

/** The name `node` gives the function it declares: a function's or method's own, or the variable's it is the value of. */
function ownName(node) {
  if ((ts.isFunctionDeclaration(node) || ts.isMethodDeclaration(node)) && node.name !== undefined) return node.name.getText();
  return isFunctionVariable(node) ? node.name.text : undefined;
}

/** The name of the function `node` is in, for an EXEMPT key; "" at a file's top level. */
function functionName(node) {
  for (let at = node.parent; at !== undefined; at = at.parent) {
    const name = ownName(at);
    if (name !== undefined) return name;
  }
  return "";
}

/** How {@link FileTexts#isFileText} reads a node of each kind but the wrappers, which it reads through. */
const TEXT_OF = new Map([
  [ts.SyntaxKind.Identifier, (texts, node) => texts.keys.has(texts.keyOf(node))],
  [ts.SyntaxKind.CallExpression, (texts, node) => texts.isRead(node) || texts.isTextMethod(node)],
  [ts.SyntaxKind.BinaryExpression, (texts, node) => TEXT_JOINS.has(node.operatorToken.kind) && texts.eitherIsFileText(node.left, node.right)],
  [ts.SyntaxKind.ConditionalExpression, (texts, node) => texts.eitherIsFileText(node.whenTrue, node.whenFalse)],
  [ts.SyntaxKind.TemplateExpression, (texts, node) => node.templateSpans.some(span => texts.isFileText(span.expression))],
]);

/**
 * Which values of one file hold the text a file read returned, for the rules that refuse decoding it (`decodes`): a
 * name is tracked in the function that declares it, so two functions' `text` are two names.
 */
class FileTexts {
  constructor(walk, rules) {
    this.walk = walk;
    this.rules = rules;
    /** @type {Map<ts.Node, Set<string>>} */
    this.scopes = new Map();
    /** @type {Set<string>} each tracked name as `<scope position>:<name>` */
    this.keys = new Set();
    /** @type {Map<string, ts.SignatureDeclaration>} the file's functions by name, whose parameters an argument reaches */
    this.functions = new Map();
  }

  /** Finds every name holding a file's text, repeating until it finds no more: a use can come above its binding. */
  bind() {
    eachNode(this.walk.source, node => this.noteFunction(node));
    for (let size = -1; size !== this.keys.size;) {
      size = this.keys.size;
      eachNode(this.walk.source, node => this.bindNode(node));
    }
  }

  noteFunction(node) {
    if (ts.isFunctionDeclaration(node) && node.name !== undefined) this.functions.set(node.name.text, node);
    if (isFunctionVariable(node)) this.functions.set(node.name.text, node.initializer);
  }

  /** A variable given a file's text, an assignment of one, or a call of the file's own function handing one on. */
  bindNode(node) {
    if (ts.isVariableDeclaration(node)) this.bindValue(node.name, node.initializer);
    else if (ts.isBinaryExpression(node) && node.operatorToken.kind === ts.SyntaxKind.EqualsToken) this.bindValue(node.left, node.right);
    else if (ts.isCallExpression(node)) this.bindArguments(node);
  }

  /** `name` holding `value`; an argument past a function's last parameter has no name. */
  bindValue(name, value) {
    if (name === undefined || value === undefined) return;
    if (ts.isIdentifier(name) && this.isFileText(value)) this.keys.add(this.keyOf(name));
  }

  /** Binds each argument to its parameter. A rest parameter holds a list of arguments, and no list is followed, `[text]` included. */
  bindArguments(call) {
    const target = ts.isIdentifier(call.expression) ? this.functions.get(call.expression.text) : undefined;
    if (target === undefined) return;
    call.arguments.forEach((argument, index) => {
      const parameter = target.parameters[index];
      if (parameter?.dotDotDotToken === undefined) this.bindValue(parameter?.name, argument);
    });
  }

  /** A name as tracked: the position of the function (or file) that declares it, and the name. */
  keyOf(name) {
    for (let at = name.parent; at !== undefined; at = at.parent) {
      if (SCOPES.has(at.kind) && this.namesOf(at).has(name.text)) return `${at.pos}:${name.text}`;
    }
    return `:${name.text}`;
  }

  namesOf(scope) {
    if (!this.scopes.has(scope)) this.scopes.set(scope, declaredNames(scope));
    return this.scopes.get(scope);
  }

  /** Whether `node` evaluates to text a file read returned, or text that holds it. */
  isFileText(node) {
    if (WRAPPERS.has(node.kind)) return this.isFileText(node.expression);
    return TEXT_OF.get(node.kind)?.(this, node) ?? false;
  }

  eitherIsFileText(one, other) {
    return this.isFileText(one) || this.isFileText(other);
  }

  /** A call that reads a file whole: a FileHandle's readFile, or a read name of a rule's module. */
  isRead(call) {
    if (ts.isPropertyAccessExpression(call.expression) && call.expression.name.text === "readFile") return true;
    const reach = this.walk.resolve(call.expression);
    return reach !== undefined && this.rules.some(rule => reaches(rule, reach));
  }

  isTextMethod(call) {
    const callee = call.expression;
    return ts.isPropertyAccessExpression(callee) && TEXT_METHODS.has(callee.name.text) && this.isFileText(callee.expression);
  }
}

/** The ledger and watermark belong to a session directory, never the home itself. */
function sessionLogName(node) {
  if (node.text !== "events.jsonl" && node.text !== "watermarks.jsonl") return false;
  return node.getSourceFile().fileName === RECORDS_OWNER;
}

/** Only a log's `files` array is read by scrub, not other constants in the module. */
function listedHomeLog(node) {
  if (node.getSourceFile().fileName !== "src/engine/storage/rerail-home.ts") return false;
  const files = node.parent.parent;
  if (!ts.isArrayLiteralExpression(node.parent) || !ts.isPropertyAssignment(files) || files.name.getText() !== "files") return false;
  return ts.findAncestor(files, ts.isVariableDeclaration)?.name.getText() === "HOME_LOGS";
}

/** The checks {@link Walk#check} runs at a node of each kind, by method name, in this order. */
const CHECKS = new Map([
  [ts.SyntaxKind.ImportDeclaration, ["checkBindings", "checkLoad"]],
  [ts.SyntaxKind.ImportEqualsDeclaration, ["checkBindings", "checkLoad"]],
  [ts.SyntaxKind.VariableDeclaration, ["checkBindings"]],
  [ts.SyntaxKind.ExportDeclaration, ["checkLoad"]],
  [ts.SyntaxKind.StringLiteral, ["checkLoadingArgument", "checkHomeLog"]],
  [ts.SyntaxKind.NoSubstitutionTemplateLiteral, ["checkLoadingArgument", "checkHomeLog"]],
  [ts.SyntaxKind.TemplateTail, ["checkHomeLog"]],
  [ts.SyntaxKind.PropertyAccessExpression, ["checkMember"]],
  [ts.SyntaxKind.ElementAccessExpression, ["checkMember"]],
  [ts.SyntaxKind.ExportSpecifier, ["checkLocalExport"]],
  [ts.SyntaxKind.ExportAssignment, ["checkExportAssignment"]],
  [ts.SyntaxKind.VariableStatement, ["checkExportedVariables"]],
  [ts.SyntaxKind.CallExpression, ["checkProgram", "checkOptions", "checkDecode", "checkSqlite"]],
  [ts.SyntaxKind.NewExpression, ["checkSqlite"]],
]);

/** A file's walk: what each local name reaches inside a watched module, and every finding. */
class Walk {
  constructor(source, rules) {
    this.source = source;
    /** The rules on reaching a module or a name; {@link optionRules} are on the options a call of a name passes. */
    this.rules = rules.filter(rule => rule.options === undefined && rule.decodes === undefined);
    this.optionRules = rules.filter(rule => rule.options !== undefined);
    /** The rules on decoding a file's text ({@link FileTexts}). */
    this.decodeRules = rules.filter(rule => rule.decodes === true);
    this.texts = new FileTexts(this, this.decodeRules);
    this.modules = new Set(["better-sqlite3", "node:sqlite", ...rules.flatMap(rule => rule.modules)]);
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
    if (module !== LEDGER_PATHS && this.modules.has(module)) return module;
    return this.modules.has(LEDGER_PATHS) && specifierModule(specifier, this.source.fileName) === LEDGER_PATHS
      ? LEDGER_PATHS : undefined;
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
    const value = declaration.initializer;
    if (value === undefined) return undefined;
    // Setup loads node:sqlite once with `const module = sqlite ??= require(...)`.
    return this.resolve(value.operatorToken?.kind === ts.SyntaxKind.QuestionQuestionEqualsToken ? value.right : value);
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
    if (this.decodeRules.length > 0) this.texts.bind();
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

  /** Check filenames, not prose that mentions a log. Session files have their own registry. */
  checkHomeLog(node) {
    // The cooked text of a raw regex template drops the backslash before a literal dot.
    if (!/^[\w. /-]*\.(?:log|jsonl)(?:\.\d+)?$/u.test(node.rawText ?? node.text)) return;
    if (sessionLogName(node) || listedHomeLog(node)) return;
    this.report(node, { id: "home-logs", message: "names a log outside HOME_LOGS in src/engine/storage/rerail-home.ts; use that list so rerail scrub reads the log" });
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

  /** better-sqlite3 also opens a connection when called without `new`. */
  checkSqlite(call) {
    const reach = this.resolve(call.expression);
    if (reach === undefined || !sqliteConstructor(reach)) return;
    if (!inSrc(this.source.fileName) || allowedSqliteOpen(this.source.fileName, call)) return;
    this.report(call, { id: "sqlite-open", message: "opens SQLite directly; use openObservedSqlite so Rerail reports database damage" });
  }

  /** A call of a name a rule with `options` owns, passing one of them: `rm(path, { maxRetries: 10 })`. */
  checkOptions(call) {
    const reach = this.resolve(call.expression);
    if (reach === undefined) return;
    for (const rule of this.optionRules) {
      if (reaches(rule, reach) && optionsSet(call.arguments[1], rule.options)) this.report(call, rule);
    }
  }

  /** A `JSON.parse` of a file's text, outside the functions a decoding rule exempts. */
  checkDecode(call) {
    if (!this.parsesFileText(call)) return;
    const at = `${this.source.fileName}#${functionName(call)}`;
    for (const rule of this.decodeRules) if (rule.exempt?.has(at) !== true) this.report(call, rule);
  }

  /** Whether `call` is a `JSON.parse` of a file's text, in a file a rule on decoding covers. */
  parsesFileText(call) {
    const [text] = call.arguments;
    return this.decodeRules.length > 0 && isJsonParse(call) && text !== undefined && this.texts.isFileText(text);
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
  // A rule with `reach` covers modules by what reaches them: its `covers` is given the modules its roots reach.
  const reached = new Map(rules.map(rule => [rule.id, rule.reach === undefined ? undefined : reachedModules(files, rule.reach.from, rule.reach.within)]));
  for (const { path, text } of files) {
    if (!CODE.test(path)) continue;
    const applying = rules.filter(rule => rule.owner !== path && rule.covers(path, reached.get(rule.id)));
    if (applying.length === 0) continue;
    const walk = new Walk(parseSource(path, text), applying);
    walk.bind();
    walk.check();
    const found = [...walk.found.values()].sort((a, b) => a.line - b.line);
    for (const { line, rule, message } of found) problems.push({ path, line, rule, message });
  }
  return problems;
}

/** The module that makes each store of a session's records, the list of them `rerail scrub` reads, and its maker. */
const RECORDS_OWNER = RULES.find(rule => rule.id === "session-records").owner;
const STORE_LIST = "SESSION_RECORD_STORES";
const STORE_MAKER = "listed";
const UNLISTED_MESSAGE = `makes a store through ${STORE_MAKER}() that ${STORE_LIST} does not name, so a writer takes the store while rerail scrub never reads its files; make it the whole value of a const and name that const in ${STORE_LIST}`;

/** The names the array that is `STORE_LIST`'s value holds, when `node` declares it. */
function storeListNames(node) {
  const isList = ts.isVariableDeclaration(node) && ts.isIdentifier(node.name) && node.name.text === STORE_LIST;
  const array = isList ? node.initializer : undefined;
  if (array === undefined || !ts.isArrayLiteralExpression(array)) return [];
  return array.elements.filter(element => ts.isIdentifier(element)).map(element => element.text);
}

/** The `const` whose whole value is the call of `maker`, an identifier: its name, or undefined. */
function madeStoreName(maker) {
  const call = maker.parent;
  if (!ts.isCallExpression(call) || call.expression !== maker) return undefined;
  const declaration = call.parent;
  return ts.isVariableDeclaration(declaration) && declaration.initializer === call && ts.isIdentifier(declaration.name) ? declaration.name.text : undefined;
}

/** Whether `node` names `STORE_MAKER` where it is used, not where it is declared. */
const usesMaker = node => ts.isIdentifier(node) && node.text === STORE_MAKER && !(ts.isFunctionDeclaration(node.parent) && node.parent.name === node);

/**
 * Each use of `STORE_MAKER` in the records module that makes no store `STORE_LIST` names, as `{ path, line, rule,
 * message }`: a store its call makes that the list leaves out, a call that is not the whole value of a `const`, which
 * the list cannot name, and the maker handed on rather than called. A store the maker brands is one every writer of a
 * session's records takes, and `rerail scrub` reads only the stores the list names.
 */
export function unlistedStoreProblems(files) {
  const owner = files.find(file => file.path === RECORDS_OWNER);
  if (owner === undefined) return [];
  const source = parseSource(owner.path, owner.text);
  const listed = new Set();
  eachNode(source, node => storeListNames(node).forEach(name => listed.add(name)));
  const problems = [];
  eachNode(source, node => {
    if (usesMaker(node) && !listed.has(madeStoreName(node))) {
      problems.push({ path: owner.path, line: lineOf(source, node), rule: "session-records", message: UNLISTED_MESSAGE });
    }
  });
  return problems;
}

if (process.argv[1] !== undefined && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const files = codeFiles(resolve(dirname(fileURLToPath(import.meta.url)), "..", ".."), "src");
  const problems = [...ownedBuiltinProblems(files), ...unlistedStoreProblems(files)];
  for (const { path, line, rule, message } of problems) console.error(`${path}:${line}: [${rule}] ${message}`);
  console.log(problems.length === 0
    ? `check-owned-builtins: ${files.length} files reach ${RULES.map(rule => rule.id).join(", ")} only through their owners`
    : `check-owned-builtins: ${problems.length} problem(s)`);
  process.exit(problems.length === 0 ? 0 : 1);
}
