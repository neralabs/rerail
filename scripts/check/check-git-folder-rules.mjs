#!/usr/bin/env node
// Git's reading of a checkout's `.git` file and of a Git folder's `commondir` lives in one module of src/:
// src/engine/git-guard/git-folder.ts, which reads both as Git does (`read_gitfile_gently`, `get_common_dir_noenv`): the
// `gitdir:` line with its line ends taken off, the path joined to the folder the file sits in as text and resolved by
// the system, so on Linux and macOS a link is followed before the `..` after it. Each module that read either file
// itself kept its own copy of those rules, and the copies parted from Git: one cleaned `link/..` as text, one trimmed
// spaces Git keeps, so a lookup named another folder than `git rev-parse --git-common-dir`.
//
// The check finds every string, template or regular expression in src/ that names a `commondir` file or a `gitdir:`
// line outside the owner and the files LEFT_OUT names, each with its reason; comments are free. A file left out for an
// experiment is read again once EXPERIMENTAL_FEATURES no longer lists that experiment, as when it leaves internal
// testing.
//
//   node scripts/check/check-git-folder-rules.mjs   (npm run check:git-folder-rules; part of npm run check)
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import ts from "typescript";
import { codeFiles, eachNode, lineOf, parseSource } from "./source-files.mjs";

/** The module that holds Git's reading of a `.git` file and a `commondir`. */
export const OWNER = "src/engine/git-guard/git-folder.ts";

/** The module whose EXPERIMENTAL_FEATURES lists every experiment by the suffix of its switch (docs/internal-testing.md). */
export const EXPERIMENTS = "src/engine/experimental-features.ts";

/**
 * The files that still read one of them themselves, each with its reason; one left out for an experiment names its
 * switch's suffix in EXPERIMENTAL_FEATURES. Each path names a file in src/.
 */
export const LEFT_OUT = {
  "src/engine/merge-assist/branch-git.ts": {
    reason: "Merge Assist's branch view, an experiment a regular install does not run (docs/internal-testing.md)",
    experiment: "MERGE_ASSIST",
  },
  "src/engine/native/git-ignore-answers.ts": {
    reason: "the native engine's ignore answers, kept by the index file of the Git folder a `.git` file names; it"
      + " changes with the engine's bindings, not with this owner",
  },
};

/** The names of the experiments EXPERIMENTAL_FEATURES lists in {@link EXPERIMENTS} among `files`. */
function experimentsIn(files) {
  const file = files.find(({ path }) => path === EXPERIMENTS);
  const listed = [];
  if (file !== undefined) eachNode(parseSource(file.path, file.text), node => listed.push(...featureNames(node)));
  return new Set(listed);
}

/** The property names of `node`'s object when it declares EXPERIMENTAL_FEATURES; none for any other node. */
function featureNames(node) {
  if (!ts.isVariableDeclaration(node) || !ts.isIdentifier(node.name) || node.name.text !== "EXPERIMENTAL_FEATURES") return [];
  const features = withoutTypes(node.initializer);
  return features !== undefined && ts.isObjectLiteralExpression(features) ? features.properties.map(feature => feature.name?.getText()) : [];
}

/** `expression` without the `as` and `satisfies` around it. */
function withoutTypes(expression) {
  return expression !== undefined && (ts.isAsExpression(expression) || ts.isSatisfiesExpression(expression))
    ? withoutTypes(expression.expression)
    : expression;
}

/** A literal's text that names a `commondir` file, alone or as a path's last name, or holds a `gitdir:` line. */
const NAMES_GIT_FILE = /(?:^|[\\/])commondir$|gitdir:/u;

const MESSAGE = `reads a .git file's gitdir: line or a commondir itself: take gitfileLine, gitfileNames, commondirAt,`
  + ` commondirNames and namedPath from ${OWNER}, which read them as Git does`;

/** The text of `node` when it is a string, a part of a template or a regular expression; undefined for any other node. */
function literalText(node) {
  if (ts.isStringLiteralLike(node) || ts.isRegularExpressionLiteral(node)) return node.text;
  return ts.isTemplateHead(node) || ts.isTemplateMiddle(node) || ts.isTemplateTail(node) ? node.text : undefined;
}

/** Whether {@link LEFT_OUT} names the file at `path`, for no experiment or for one of the experiments `listed`. */
function leftOut(path, listed) {
  return Object.hasOwn(LEFT_OUT, path) && (LEFT_OUT[path].experiment === undefined || listed.has(LEFT_OUT[path].experiment));
}

/**
 * Each literal that names one of Git's files, as `{ path, line, message }`, in the files of src/ among `files` but the
 * owner and those left out ({@link leftOut}).
 */
export function gitFolderRuleProblems(files) {
  const problems = [];
  const listed = experimentsIn(files);
  const checked = path => path.startsWith("src/") && path !== OWNER && !leftOut(path, listed);
  for (const { path, text } of files.filter(file => checked(file.path))) {
    const source = parseSource(path, text);
    eachNode(source, node => {
      if (NAMES_GIT_FILE.test(literalText(node) ?? "")) problems.push({ path, line: lineOf(source, node), message: MESSAGE });
    });
  }
  return problems;
}

if (process.argv[1] !== undefined && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const files = codeFiles(resolve(dirname(fileURLToPath(import.meta.url)), "..", ".."), "src");
  const problems = gitFolderRuleProblems(files);
  for (const { path, line, message } of problems) console.error(`${path}:${line}: ${message}`);
  console.log(problems.length === 0
    ? `check-git-folder-rules: ${files.length} files read .git files and commondir only through ${OWNER}`
    : `check-git-folder-rules: ${problems.length} problem(s)`);
  process.exit(problems.length === 0 ? 0 : 1);
}
