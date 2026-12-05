import { describe, expect, expectTypeOf, it } from "vitest";
import * as records from "../../../src/runtime/session-records.js";

/** Checked by tsc, not run by Vitest. A copy of a listed store cannot stand in for the store itself. */
function checkStoreTypes(path: string): void {
  // @ts-expect-error: a fresh literal lacks the store's mark.
  void records.writeRecord({ kind: "whole", folder: "held", file: ".made", noun: "new store", form: (value: unknown) => value }, path, {});
  // @ts-expect-error: a spread lacks the store's mark.
  void records.writeRecord({ ...records.HELD_STEERS, file: ".made" }, path, {});
  // @ts-expect-error: a spread lacks the store's mark.
  void records.appendRecordLine({ ...records.SESSION_LEDGER, file: "made.jsonl" }, path, {}, { prefix: "", truncateTo: null });
  // @ts-expect-error: a spread lacks the store's mark.
  void records.writeFixedRecord({ ...records.RECORDS_GITIGNORE, file: ".made" }, path);
  expectTypeOf(records.HELD_STEERS.form("input")).toBeUnknown();
}
void checkStoreTypes;

// The scrub CLI cases check that an existing file at each path gets the right form.
describe("the paths of a session's record stores", () => {
  it("does not assign the same file to two stores in one folder", () => {
    const places = records.SESSION_RECORD_STORES.map(store => `${store.folder}:${store.file}`);
    expect(new Set(places).size).toBe(places.length);
  });

  // A held file is found by how its name ends after its session's digest, so no store's ending may end another's.
  it("gives each store of the held-steers folder an ending no other store's name ends with", () => {
    const held = records.SESSION_RECORD_STORES.filter(store => store.folder === "held").map(store => store.file);
    for (const file of held) expect(held.filter(other => `x${other}`.endsWith(file)), file).toEqual([file]);
  });
});
