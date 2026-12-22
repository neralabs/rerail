// SQLite takes the partial index events_session_kind_sequence only for a query that holds the index's condition, which
// eventsOfKind adds. A row filter on events.kind may leave it out when it can match a kind the index leaves out, since no
// spelling of that read can use the index, or when its SQL writes `+kind`, which keeps SQLite on session order. The check
// reads what each comparison on the events table's kind column, under any name the file gives the table, and each raw
// SQL filter over events in a string or a sql template compares; projections, grouping and ordering select no rows. It
// misses a kind column held in a variable of its own and a filter passed to sql.raw.
import { existsSync, globSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import ts from "typescript";
import { expect, it } from "vitest";
import { eachNode, lineOf, originalName, parseSource } from "../../scripts/check/source-files.mjs";
import { schema } from "../../src/engine/index.ts";
import { repositoryPath } from "../support/oracles.ts";

const INDEXED = new Set(schema.EVENT_KINDS_READ_BY_KIND);
const COMPARISONS = new Set(["eq", "inArray", "gt", "gte", "lt", "lte", "between", "like", "isNull"]);
const SHAPING = new Set(["select", "selectDistinct", "groupBy", "orderBy"]);
const called = node => ts.isCallExpression(node) ? (node.expression.name ?? node.expression).text : undefined;
const column = node => (node.name ?? node.argumentExpression)?.text;
// A query reads the index only when every kind it asks for is in it; one the file does not say counts as such.
const indexedOnly = sets => sets === undefined || sets.some(kinds => kinds.every(kind => INDEXED.has(kind)));
const sources = new Map();
const sourceAt = path => sources.get(path) ?? sources.set(path, parseSource(path, readFileSync(repositoryPath(path), "utf8"))).get(path);
// The helper that adds the index's condition compares the kinds its callers pass.
const inHelper = node => ts.findAncestor(node, part => ts.isFunctionDeclaration(part) && part.name?.text === "eventsOfKind");
// Inside the arguments of a projection, grouping or ordering, not in the call chain before it.
const shapes = node => ts.findAncestor(node.parent, part => SHAPING.has(called(part)) && part.arguments.pos <= node.pos && node.end <= part.arguments.end);

function eventTables(source) {
  const names = new Set(["events"]);
  eachNode(source, node => {
    if (ts.isImportSpecifier(node) && originalName(node) === "events") names.add(node.name.text);
    if (!ts.isVariableDeclaration(node) || !node.initializer) return;
    const value = node.initializer;
    const table = called(value) === "alias" ? value.arguments[0] : value;
    if (names.has(table?.text)) names.add(node.name.text);
  });
  return names;
}
const isKind = (field, tables) => tables.has(field?.expression?.text) && column(field) === "kind";

const declaredIn = (statements = [], text) => statements.find(item => ts.isFunctionDeclaration(item) && item.name?.text === text)
  ?? statements.flatMap(item => item.declarationList?.declarations ?? []).find(item => item.name.text === text)?.initializer;

// What `name` refers to: a function or variable of an enclosing scope, or what a module of src/ it imports declares.
function declared(name) {
  for (let scope = name.parent; scope; scope = scope.parent) {
    const value = declaredIn(scope.statements, name.text);
    if (value) return value;
  }
  const source = name.getSourceFile();
  for (const item of source.statements.filter(ts.isImportDeclaration)) {
    const specifier = item.importClause?.namedBindings?.elements?.find(element => element.name.text === name.text);
    const path = join(dirname(source.fileName), item.moduleSpecifier.text).replaceAll("\\", "/").replace(/\.js$/u, ".ts");
    if (specifier && existsSync(repositoryPath(path))) return declaredIn(sourceAt(path).statements, originalName(specifier));
  }
}

const calls = new Map();
function callsTo(source) {
  if (!calls.has(source)) {
    const byName = new Map();
    eachNode(source, call => { if (ts.isCallExpression(call) && ts.isIdentifier(call.expression)) byName.set(call.expression.text, [...byName.get(call.expression.text) ?? [], call]); });
    calls.set(source, byName);
  }
  return calls.get(source);
}

// The kinds `node` can hold, one list for each query it makes: literals, lists of them, constants, and each argument a
// call in the file passes for a parameter. Undefined where the file does not say.
function kindSets(node, depth = 0) {
  if (!node || depth > 8) return undefined;
  if (ts.isParenthesizedExpression(node) || ts.isAsExpression(node) || ts.isSatisfiesExpression(node)) return kindSets(node.expression, depth + 1);
  if (ts.isStringLiteralLike(node)) return [[node.text]];
  if (ts.isNewExpression(node) && node.expression.text === "Set") return kindSets(node.arguments?.[0], depth + 1);
  if (ts.isArrayLiteralExpression(node)) {
    const items = node.elements.map(item => kindSets(ts.isSpreadElement(item) ? item.expression : item, depth + 1));
    return items.every(sets => sets?.length === 1) ? [items.flatMap(([kinds]) => kinds)] : undefined;
  }
  if (!ts.isIdentifier(node)) return undefined;
  const value = declared(node);
  if (value) return ts.isFunctionLike(value) ? undefined : kindSets(value, depth + 1);
  const fn = ts.findAncestor(node, part => ts.isFunctionLike(part) && part.parameters?.some(item => item.name.text === node.text));
  const callee = fn?.name?.text ?? (fn && ts.isVariableDeclaration(fn.parent) ? fn.parent.name.text : undefined);
  const at = fn?.parameters.findIndex(item => item.name.text === node.text);
  if (fn?.parameters[at]?.dotDotDotToken) return undefined;
  const sets = (callsTo(node.getSourceFile()).get(callee) ?? []).map(call => kindSets(call.arguments[at], depth + 1));
  return sets.length > 0 && !sets.includes(undefined) ? sets.flat() : undefined;
}

function textOf(node, tables) {
  if (ts.isStringLiteralLike(node)) return node.text;
  if (ts.isTaggedTemplateExpression(node)) return textOf(node.template, tables);
  if (ts.isBinaryExpression(node) && node.operatorToken.kind === ts.SyntaxKind.PlusToken) return `${textOf(node.left, tables) ?? "?"}${textOf(node.right, tables) ?? "?"}`;
  if (!ts.isTemplateExpression(node)) return undefined;
  const placeholder = expression => {
    if (tables.has(expression.text)) return "events";
    if (isKind(expression, tables)) return "events.kind";
    const [kinds, ...more] = kindSets(expression) ?? [];
    return more.length === 0 && kinds?.length === 1 ? `'${kinds[0].replaceAll("'", "''")}'` : "?";
  };
  return node.head.text + node.templateSpans.map(span => placeholder(span.expression) + span.literal.text).join("");
}

// Whether a WHERE or ON after FROM events compares its kind to kinds all in the index, or to kinds it cannot read.
function rawFilter(text) {
  if (!/\bkind\b/iu.test(text)) return false;
  const literals = [];
  const sql = text.replace(/'((?:''|[^'])*)'|--[^\n]*|\/\*[^]*?\*\//gu, (_, literal) => literal === undefined ? " "
    : ` $${literals.push(literal.replaceAll("''", "'")) - 1} `).replace(/["`\[\]]/gu, "");
  const from = /\b(?:FROM|JOIN)\s+events\b(?:\s+(?:AS\s+)?(\w+))?/iu.exec(sql);
  if (!from) return false;
  const filters = [...sql.slice(from.index).matchAll(/\b(?:WHERE|ON)\b([^;]*?)(?=\b(?:GROUP|ORDER|LIMIT|UNION|SELECT)\b|;|$)/giu)];
  const compared = filters.flatMap(([, condition]) => [...condition.matchAll(/(\+\s*)?\b(?:(\w+)\s*\.\s*)?kind\s*(=|IN\b|[<>!]=?|IS\b|LIKE\b|BETWEEN\b)\s*(\([^)]*\)|\$\d+)?/giu)]);
  return compared.some(([, plus, table, operator, operand = ""]) => {
    if (plus || (table && table !== from[1] && !/^events$/iu.test(table))) return false;
    const tokens = operand.replace(/[()]/gu, "").split(",").map(token => /^\s*\$(\d+)\s*$/u.exec(token)?.[1]);
    return indexedOnly(/^(?:=|IN)$/iu.test(operator) && operand && !tokens.includes(undefined) ? [tokens.map(token => literals[token])] : undefined);
  });
}

// A query on events can filter by an unqualified kind in a fragment it builds, or names beside it.
function fragments(node, seen = new Set()) {
  if (!node || seen.has(node)) return [];
  seen.add(node);
  if (ts.isIdentifier(node)) return fragments(declared(node), seen);
  if (ts.isTaggedTemplateExpression(node)) return [node];
  return ["and", "or", "not"].includes(called(node)) ? node.arguments.flatMap(part => fragments(part, seen)) : [];
}
function readsEvents(call, tables) {
  for (let part = call; part && ts.isCallExpression(part); part = part.expression.expression) {
    if (/^(?:from|\w*Join)$/iu.test(called(part)) && tables.has(part.arguments[0]?.text)) return true;
  }
  return false;
}
const predicate = node => ["where", "on"].includes(called(node)) ? node.arguments[0] : /Join$/u.test(called(node) ?? "") ? node.arguments[1] : undefined;
const outermost = ({ parent }) => parent !== undefined && !ts.isBinaryExpression(parent) && !ts.isTaggedTemplateExpression(parent) && !ts.isTemplateSpan(parent);

function rawBypass(node, tables) {
  const text = outermost(node) ? textOf(node, tables) : undefined;
  if (text === undefined) return false;
  if (/\b(?:FROM|JOIN)\s+events\b/iu.test(text)) return rawFilter(text);
  return ts.isTaggedTemplateExpression(node) && !shapes(node) && /\bevents\.kind\b/u.test(text) && rawFilter(`FROM events WHERE ${text}`);
}

function bypassesIn(path) {
  const source = sourceAt(path);
  const tables = eventTables(source);
  const found = new Set();
  eachNode(source, node => {
    if (inHelper(node)) return;
    if (COMPARISONS.has(called(node)) && isKind(node.arguments[0], tables) && !shapes(node)
      && indexedOnly(["eq", "inArray"].includes(called(node)) ? kindSets(node.arguments[1]) : undefined)) found.add(node);
    if (rawBypass(node, tables)) found.add(node);
    const filter = predicate(node);
    if (filter === undefined || !readsEvents(node, tables)) return;
    for (const fragment of fragments(filter)) if (rawFilter(`FROM events WHERE ${textOf(fragment, tables)}`)) found.add(fragment);
  });
  return [...found].map(node => `${path}:${lineOf(source, node)}`);
}

it("filters events by kind through eventsOfKind", () => {
  const files = globSync("**/*.ts", { cwd: repositoryPath("src") }).map(file => `src/${file.replaceAll("\\", "/")}`);
  expect(files).toContain("src/index.ts");
  const reading = files.filter(path => {
    const text = readFileSync(repositoryPath(path), "utf8");
    return /\bevents\b/iu.test(text) && /\bkind\b/iu.test(text);
  });
  expect(reading.flatMap(bypassesIn)).toEqual([]);
});
