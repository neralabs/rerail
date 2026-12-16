#!/usr/bin/env node
// Keep Git's folder rules together. Resolving `link/..` as text can name a different folder, and testing
// a .git link's kind without following it misses both the folder it names and the files Git writes there.
//
//   node scripts/check/check-git-folder-rules.mjs   (npm run check:git-folder-rules; part of npm run check)
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import ts from "typescript";
import { codeFiles, eachNode, lineOf, parseSource } from "./source-files.mjs";

export const OWNER = "src/engine/git-guard/git-folder.ts";

// Every dashboard stream reads Merge Assist's branch stamp, even with the experiment off. Only the historical
// backfill keeps its entry test: changing it would give existing checkout rows a different meaning.
const LEFT_OUT = {
  path: "src/engine/storage/migrations.ts",
  statement: 'gitIsFile = lstatSync(join(row.checkout_path, ".git")).isFile()',
};

const NAMES_GIT_FILE = /(?:^|[\\/])commondir$|gitdir:/u;
const DOT_GIT = /(?:^|[\\/])\.git$/u;
const MESSAGE = `reads Git's folder rules itself: use checkoutGitFolder or checkoutGitFolders from ${OWNER}`;

/** Strings, templates and regular expressions, never comments. */
function literalText(node) {
  if (ts.isStringLiteralLike(node) || ts.isRegularExpressionLiteral(node)) return node.text;
  return ts.isTemplateHead(node) || ts.isTemplateMiddle(node) || ts.isTemplateTail(node) ? node.text : undefined;
}

/** Follow a local name to its initializer in this block or an enclosing one. */
function initializer(name) {
  for (let scope = name.parent; scope; scope = scope.parent) {
    if (!ts.isBlock(scope) && !ts.isSourceFile(scope)) continue;
    for (const statement of scope.statements.filter(ts.isVariableStatement)) {
      const found = statement.declarationList.declarations.find(item => item.name.text === name.text);
      if (found) return found.initializer;
    }
  }
  return undefined;
}

/** Both the path and the stat may have names. Stop at a repeated node even for a circular initializer. */
function valueOf(expression) {
  const seen = new Set();
  let node = ts.skipOuterExpressions(expression);
  while (!seen.has(node)) {
    seen.add(node);
    if (ts.isAwaitExpression(node)) node = ts.skipOuterExpressions(node.expression);
    else if (ts.isIdentifier(node)) node = ts.skipOuterExpressions(initializer(node) ?? node);
    else break;
  }
  return node;
}

const called = call => (call.expression.name ?? call.expression).text;

function dotGit(expression) {
  if (!expression) return false;
  const path = valueOf(expression);
  if (ts.isTemplateExpression(path)) return DOT_GIT.test(path.templateSpans.at(-1).literal.text);
  const last = ts.isCallExpression(path) && ["join", "resolve"].includes(called(path)) ? path.arguments.at(-1) : path;
  return last !== undefined && DOT_GIT.test(literalText(valueOf(last)));
}

/** lstat for existence alone makes no claim about the kind of the target. */
function unfollowedKind(node) {
  if (!ts.isCallExpression(node) || !ts.isPropertyAccessExpression(node.expression)) return false;
  if (!["isFile", "isDirectory"].includes(called(node))) return false;
  const read = valueOf(node.expression.expression);
  if (!ts.isCallExpression(read) || !["lstat", "lstatSync"].includes(called(read))) return false;
  return dotGit(read.arguments[0]);
}

/** Report copies of the parser or decisions about a .git entry made from the link itself. */
export function gitFolderRuleProblems(files) {
  const problems = [];
  for (const { path, text } of files) {
    if (!path.startsWith("src/") || path === OWNER) continue;
    const source = parseSource(path, text);
    eachNode(source, node => {
      if (!NAMES_GIT_FILE.test(literalText(node) ?? "") && !unfollowedKind(node)) return;
      if (path === LEFT_OUT.path && node.parent.getText(source) === LEFT_OUT.statement) return;
      problems.push({ path, line: lineOf(source, node), message: MESSAGE });
    });
  }
  return problems;
}

if (process.argv[1] !== undefined && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const files = codeFiles(resolve(dirname(fileURLToPath(import.meta.url)), "..", ".."), "src");
  const problems = gitFolderRuleProblems(files);
  for (const { path, line, message } of problems) console.error(`${path}:${line}: ${message}`);
  console.log(problems.length === 0
    ? `check-git-folder-rules: ${files.length} files checked for Git folder rules outside ${OWNER}`
    : `check-git-folder-rules: ${problems.length} problem(s)`);
  process.exit(problems.length === 0 ? 0 : 1);
}
