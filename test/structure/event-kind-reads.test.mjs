// SQLite cannot use the partial index for a bare kind comparison. Check the column, not a list of
// readers: a new query can live anywhere. Projections, aggregate buckets and grouping do not select rows.
import { globSync, readFileSync } from "node:fs";
import { expect, it } from "vitest";
import { repositoryPath } from "../support/oracles.ts";

// Calls and prompts are outside the index. Follow the list and the argument of the context lookup, not their names.
function evidenceReads(source) {
  const tally = /const\s+(\w+)\s*=\s*\[(?=[^\]]*["']user-prompt["'])(?=[^\]]*["']call["'])/u.exec(source)?.[1];
  return source.replace(/inArray\(\s*events\.kind\s*,\s*(\w+)\s*\)/gu, (filter, list) => list === tally ? "" : filter)
    .replace(/const\s+(\w+)\s*=\s*\((\w+)\s*:[^)]*\)\s*=>[^;]+/gu, (body, lookup, parameter) => {
      const calls = [...source.matchAll(new RegExp(String.raw`\b${lookup}\(\s*([^)]*?)\s*\)`, "gu"))];
      if (!calls.length || !calls.every(([, kind]) => /^["'](?:user-prompt|call)["']$/u.test(kind))) return body;
      return body.replace(/eq\(\s*events\.kind\s*,\s*(\w+)\s*\)/gu, (filter, name) => name === parameter ? "" : filter);
    });
}

function outsideKindLookups(path, source) {
  if (path === "src/engine/storage/schema.ts") return source.replace(/export function eventsOfKind\b[^]*?\n\}/u, "");
  if (path === "src/cli/rule-evidence.ts") return evidenceReads(source);
  if (path !== "src/runtime/session-store.ts") return source;
  // The HUD checks one unique event id. lastRecordedEvent deliberately walks backwards in sequence order.
  return source.split(";").map(statement => /eq\(\s*events\.eventId\s*,\s*["']hud-tracking-start["']\s*\)/u.test(statement)
    ? statement.replace(/eq\(\s*events\.kind\s*,\s*["']hud-tracking-start["']\s*\)/u, "") : statement).join(";")
    .replace(/\+\s*\$\{events\.kind\}\s+IN/gu, "").replace(/(?:CASE WHEN|FILTER \(WHERE) \$\{events\.kind\}/gu, "");
}

function bypassesHelper(source) {
  // Drizzle's table and its local names, including alias(events, "latest").
  const names = ["events"];
  for (const match of source.matchAll(/\bevents\s+as\s+(\w+)|\b(\w+)\s*=\s*(?:alias\(\s*)?events\s*[,;]/gu)) names.push(match[1] ?? match[2]);
  const column = new RegExp(String.raw`\b(?:${names.join("|")})\s*(?:\.\s*kind\b|\[\s*["']kind["'])`, "u");
  const raw = /\b(?:FROM|JOIN)\s+(?:\$\{events\}|["`]?events\b)[^;]*?\b(?:WHERE|ON)\b[^;]*?\bkind\b["`]?\s*(?:[=<>!]|IN\b|IS\b|LIKE\b)/iu;
  return column.test(source) || raw.test(source);
}

it("filters events by kind through eventsOfKind", () => {
  const bypasses = [];
  const files = globSync("**/*.ts", { cwd: repositoryPath("src") });
  expect(files).toContain("index.ts");
  for (const file of files) {
    const path = `src/${file.replaceAll("\\", "/")}`;
    const source = outsideKindLookups(path, readFileSync(repositoryPath(path), "utf8"))
      // Excluding one kind still needs rows outside the partial index.
      .replace(/\bne\(\s*events\.kind\s*,/gu, "")
      .replace(/(?:kind:\s*|groupBy\(|asc\()events\.kind\b|\$\{events\.kind\} AS kind/gu, "");
    if (bypassesHelper(source)) bypasses.push(path);
  }
  expect(bypasses).toEqual([]);
});
