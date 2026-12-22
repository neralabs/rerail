// SQLite takes the partial index events_session_kind_sequence only for a query that holds its condition, which
// eventsOfKind adds. session-store.test.ts checks the plans of that module's reads; this names a read in any module, a
// new one among them, that compares events.kind in Drizzle with a kind of the index written out.
import { globSync, readFileSync } from "node:fs";
import { expect, it } from "vitest";
import { schema } from "../../src/engine/index.ts";
import { repositoryPath } from "../support/oracles.ts";

it("filters events by a kind of the kind index through eventsOfKind", () => {
  const bare = new RegExp(`\\b(?:eq|inArray)\\(\\s*events\\.kind\\s*,[^)]*["'](?:${schema.EVENT_KINDS_READ_BY_KIND.join("|")})["']`, "gu");
  const files = globSync("**/*.ts", { cwd: repositoryPath("src") });
  expect(files.length).toBeGreaterThan(0);
  expect(files.flatMap(file => [...readFileSync(repositoryPath(`src/${file}`), "utf8").matchAll(bare)].map(found => `src/${file}: ${found[0]}`))).toEqual([]);
});
