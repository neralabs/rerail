import { describe, expect, it } from "vitest";
import * as records from "../../../src/runtime/session-records.js";

/** Each store the module defines: every exported value that is a store of one of the three kinds. */
const defined = Object.values(records).filter((value): value is records.RecordStore => (
  typeof value === "object" && value !== null && "kind" in value && ["lines", "whole", "fixed"].includes(String(value.kind))
));

// `rerail scrub` scrubs the stores the list names, and only the module's own functions write a session's records, so a
// store the module defines and the list leaves out would be written and never scrubbed.
describe("the list of a session's record stores", () => {
  it("names every store the module defines, each file once in its folder", () => {
    expect(defined.length).toBeGreaterThan(0);
    expect(new Set(records.SESSION_RECORD_STORES)).toEqual(new Set(defined));
    const places = records.SESSION_RECORD_STORES.map(store => `${store.folder}:${store.file}`);
    expect(new Set(places).size).toBe(places.length);
  });

  // The writers take only a store of the list: `tsc`, which `npm run check` runs over this file, fails a store made
  // anywhere else, whose files `rerail scrub` would never read. Neither write runs here.
  it("takes into its writers no store made outside the module", () => {
    const writes = [
      // @ts-expect-error: a store made outside the module lacks the mark its own carry (`listedStore`).
      async (path: string) => await records.writeRecord({ kind: "whole", folder: "held", file: ".made", noun: "store made here", form: value => value }, path, {}),
      async (path: string) => await records.appendRecordLine(
        // @ts-expect-error: a store made outside the module lacks the mark its own carry (`listedStore`).
        { kind: "lines", folder: "session", file: "made.jsonl", noun: "store made here", form: value => value }, path, {}, { prefix: "", truncateTo: null },
      ),
    ];
    expect(writes).toHaveLength(2);
  });

  // A held file is found by how its name ends after its session's digest, so no store's ending may end another's.
  it("gives each store of the held-steers folder an ending no other store's name ends with", () => {
    const held = records.SESSION_RECORD_STORES.filter(store => store.folder === "held").map(store => store.file);
    for (const file of held) expect(held.filter(other => `x${other}`.endsWith(file)), file).toEqual([file]);
  });
});
