// SQLite cannot use the partial index for a bare kind comparison. Check the column, not a list of
// readers: a new query can live anywhere. Projections, aggregate buckets and grouping do not select rows.
import { globSync, readFileSync } from "node:fs";
import { expect, it } from "vitest";
import { repositoryPath } from "../support/oracles.ts";

function outsideKindLookups(path, source) {
  if (path === "src/engine/storage/schema.ts") return source.replace(/export function eventsOfKind\b[^]*?\n\}/u, "");
  // Evidence includes calls and prompts, which do not belong in the index.
  if (path === "src/cli/rule-evidence.ts") return source.replace("inArray(events.kind, TALLIED_KINDS)", "").replace("eq(events.kind, kind)", "");
  if (path !== "src/runtime/session-store.ts") return source;
  // The HUD checks one unique event id. lastRecordedEvent deliberately walks backwards in sequence order.
  return source.replace('eq(events.eventId, "hud-tracking-start"), eq(events.kind, "hud-tracking-start")', "")
    .replace("+${events.kind} IN", "").replace(/(?:CASE WHEN|FILTER \(WHERE) \$\{events\.kind\}/gu, "");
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
      .replace(/(?:kind:\s*|groupBy\(|asc\()events\.kind\b|\$\{events\.kind\} AS kind/gu, "");
    if (bypassesHelper(source)) bypasses.push(path);
  }
  expect(bypasses).toEqual([]);
});
