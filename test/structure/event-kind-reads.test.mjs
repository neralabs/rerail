// SQLite needs the partial index condition when selecting rows by kind. Start at the predicates,
// not at column references: projections, aggregate buckets, grouping and ordering select no rows.
import { globSync, readFileSync } from "node:fs";
import ts from "typescript";
import { expect, it } from "vitest";
import { eachNode, originalName, parseSource } from "../../scripts/check/source-files.mjs";
import { repositoryPath } from "../support/oracles.ts";

const called = node => ts.isCallExpression(node) ? (node.expression.name ?? node.expression).text : undefined;
const column = node => (node.name ?? node.argumentExpression)?.text;
const inQuery = (node, name) => ts.findAncestor(node, part => ts.isFunctionLike(part) && part.name?.text === name);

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

// Follow a predicate declared beside the query, including the arrow or function that builds it.
function local(name) {
  for (let scope = name.parent; scope; scope = scope.parent) {
    if (!scope.statements) continue;
    const fn = scope.statements.find(item => ts.isFunctionDeclaration(item) && item.name?.text === name.text);
    const variables = scope.statements.flatMap(item => item.declarationList?.declarations ?? []);
    const value = fn ?? variables.find(item => item.name.text === name.text)?.initializer;
    if (value) return value;
  }
}

function hudLookup(comparison) {
  // trackedFromStart checks one unique event id, in either order within the conjunction.
  const [field, value] = comparison.arguments;
  const group = comparison.parent;
  return value.text === "hud-tracking-start" && called(group) === "and" && group.arguments.some(other =>
    called(other) === "eq" && column(other.arguments[0]) === "eventId" && other.arguments[0].expression.text === field.expression.text
      && other.arguments[1].text === value.text);
}

function outsideIndex(comparison, argument) {
  const value = comparison.arguments[1];
  // windowEvents counts prompts and calls. contextsBefore looks back for each of them separately.
  if (called(comparison) === "inArray" && inQuery(comparison, "windowEvents")) {
    const kinds = (local(value) ?? value).elements?.map(item => item.text) ?? [];
    return kinds.includes("user-prompt") && kinds.includes("call");
  }
  if (called(comparison) !== "eq") return false;
  if (inQuery(comparison, "contextsBefore") && value.text === argument?.parameter) {
    return ["user-prompt", "call"].includes(argument?.value);
  }
  return hudLookup(comparison);
}

const isKind = (field, tables) => tables.has(field?.expression?.text) && column(field) === "kind";
const comparisons = new Set(["eq", "inArray", "gt", "gte", "lt", "lte", "between", "like", "isNull"]);

function sqlText(node, tables) {
  if (ts.isStringLiteralLike(node)) return node.text;
  function placeholder(expression) {
    if (tables.has(expression.text)) return "events";
    if (isKind(expression, tables)) return "events.kind";
    if (comparisons.has(called(expression)) && isKind(expression.arguments[0], tables)) return "events.kind = ?";
    return "?";
  }
  return node.head.text + node.templateSpans.map(span => placeholder(span.expression) + span.literal.text).join("");
}

function comparesKind(condition, alias) {
  const columns = condition.matchAll(/\b(?:(\w+)\s*\.\s*)?kind\s*(?:[=<>!]|IN\b|IS\b|LIKE\b|BETWEEN\b)/giu);
  return [...columns].some(([, table]) => !table || table === alias || /^events$/iu.test(table));
}

function rawFilter(text, node) {
  if (!/\bkind\b/iu.test(text)) return false;
  const sql = text.replace(/'(?:''|[^'])*'|--[^\n]*|\/\*[^]*?\*\//gu, " ").replace(/["`\[\]]/gu, "");
  // lastRecordedEvent deliberately walks backwards in sequence order, even for indexed kinds.
  const query = inQuery(node, "lastRecordedEvent") ? sql.replace(/\+\s*events\.kind\s+IN\b/giu, "") : sql;
  const from = /\b(?:FROM|JOIN)\s+events\b(?:\s+(?:AS\s+)?(\w+))?/iu.exec(query);
  if (!from) return false;
  const filters = query.slice(from.index).matchAll(/\b(?:WHERE|ON)\b([^;]*?)(?=\b(?:GROUP|ORDER|LIMIT|UNION|SELECT)\b|;|$)/giu);
  return [...filters].some(([, condition]) => comparesKind(condition, from[1]));
}

function bypasses(filter, tables, fromEvents) {
  const seen = new Set();
  function call(node, argument) {
    const name = called(node);
    if (["and", "or", "not"].includes(name)) return node.arguments.some(part => visit(part, argument));
    if (comparisons.has(name)) return isKind(node.arguments[0], tables) && !outsideIndex(node, argument);
    if (name === "eventsOfKind" || !ts.isIdentifier(node.expression)) return false;
    const fn = local(node.expression);
    if (!fn?.body) return false;
    const body = ts.isBlock(fn.body) ? fn.body.statements.find(ts.isReturnStatement)?.expression : fn.body;
    return visit(body, { parameter: fn.parameters[0]?.name.text, value: node.arguments[0]?.text });
  }
  function visit(node, argument) {
    if (!node || seen.has(node)) return false;
    seen.add(node);
    if (ts.isIdentifier(node)) return visit(local(node), argument);
    if (ts.isCallExpression(node)) return call(node, argument);
    if (!ts.isTaggedTemplateExpression(node)) return false;
    const sql = sqlText(node.template, tables);
    return (fromEvents || /\bevents\.kind\b/u.test(sql)) && rawFilter(`FROM events WHERE ${sql}`, node);
  }
  return visit(filter);
}

function readsEvents(call, tables) {
  for (let part = call; part && ts.isCallExpression(part); part = part.expression.expression) {
    if (/^(?:from|\w*Join)$/iu.test(called(part)) && tables.has(part.arguments[0]?.text)) return true;
  }
  return false;
}

// deliveredAudits and readPastDamage pass their row predicates on to WHERE.
function condition(node) {
  const name = called(node);
  if (["where", "on", "deliveredAudits"].includes(name)) return node.arguments[0];
  if (/Join$/u.test(name) || name === "readPastDamage") return node.arguments[1];
}

function bypassesHelper(source) {
  const tables = eventTables(source);
  let found = false;
  eachNode(source, node => {
    if (found) return;
    if (ts.isStringLiteralLike(node) || ts.isTemplateExpression(node)) found = rawFilter(sqlText(node, tables), node);
    const filter = condition(node);
    if (filter) found = bypasses(filter, tables, readsEvents(node, tables));
  });
  return found;
}

it("filters events by kind through eventsOfKind", () => {
  const bypasses = [];
  const files = globSync("**/*.ts", { cwd: repositoryPath("src") });
  expect(files).toContain("index.ts");
  for (const file of files) {
    const path = `src/${file.replaceAll("\\", "/")}`;
    const text = readFileSync(repositoryPath(path), "utf8");
    if (/\bevents\b/iu.test(text) && /\bkind\b/iu.test(text) && bypassesHelper(parseSource(path, text))) bypasses.push(path);
  }
  expect(bypasses).toEqual([]);
});
