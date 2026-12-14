// check_no_new_caches.py sends each changed source with its parents. A string key cannot say whether
// it is a checkout. Require a release or an explanation for new module bindings and class fields.
import { readFileSync } from "node:fs";
import ts from "typescript";
import { eachNode, lineOf, parseSource } from "../source-files.mjs";

function collection(node) {
  const value = node.initializer;
  if (!value || !ts.isNewExpression(value)) return false;
  return ["Map", "Set"].includes(value.expression.getText());
}

function retainedName(node) {
  if (ts.isPropertyDeclaration(node)) return `this.${node.name.getText()}`;
  if (ts.isVariableDeclaration(node) && ts.isVariableStatement(node.parent.parent) && ts.isSourceFile(node.parent.parent.parent)) return node.name.getText();
  return undefined;
}

function owner(node) {
  for (let scope = node.parent; scope; scope = scope.parent) {
    if (ts.isClassLike(scope)) return scope.name?.text ?? "<class>";
  }
  return "";
}

// A reader releases its members together. Name the method that clears the field in that subscriber.
function explained(node) {
  const declaration = ts.isPropertyDeclaration(node) ? node : node.parent.parent;
  const comment = declaration.getFullText().slice(0, declaration.getLeadingTriviaWidth());
  if (/\/\/ not checkout-keyed: \S/u.test(comment)) return true;
  const method = /\/\/ checkout removal: (#?\w+)/u.exec(comment)?.[1];
  if (!method || !ts.isPropertyDeclaration(node)) return false;
  const members = node.parent.members;
  return members.some(member => member.getText().includes("onCheckoutRemoval(")) &&
    members.some(member => ts.isMethodDeclaration(member) && member.name.getText() === method && member.body?.getText().includes(node.name.getText()));
}

function unjoined(path, text) {
  const source = parseSource(path, text);
  const kept = new Map();
  const joined = new Set();
  eachNode(source, node => {
    if (ts.isCallExpression(node) && node.expression.getText() === "checkoutRecords") {
      joined.add(`${owner(node)}:${node.arguments[0]?.getText()}`);
    }
    const name = retainedName(node);
    if (name === undefined || !collection(node)) return;
    if (explained(node)) return;
    kept.set(`${owner(node)}:${name}`, lineOf(source, node));
  });
  for (const key of joined) kept.delete(key);
  return kept;
}

for (const { path, text, parents } of JSON.parse(readFileSync(0, "utf8"))) {
  const added = unjoined(path, text);
  for (const before of parents) for (const key of unjoined(path, before).keys()) added.delete(key);
  for (const [key, line] of added) {
    console.log(`${path}:${line}: ${key.split(":").at(-1)} needs checkoutRecords at its declaration or a preceding '// not checkout-keyed: <what the keys are>' comment.`);
  }
}
