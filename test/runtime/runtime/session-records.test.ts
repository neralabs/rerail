import { mkdtemp, readFile, realpath } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { describe, expect, expectTypeOf, it, vi } from "vitest";
import * as records from "../../../src/runtime/session-records.js";
import { watchPublication } from "../../support/platform/durable-writes.js";
import { removeFolder } from "../../support/platform/remove-folder.js";

vi.mock("node:fs/promises", async original => {
  const { observingPromises } = await import("../../support/platform/durable-writes.js");
  const fs = observingPromises(await original<typeof import("node:fs/promises")>());
  return { ...fs, default: fs };
});

it("syncs the held steers before each rename", async ({ onTestFinished }) => {
  const root = await realpath(await mkdtemp(join(tmpdir(), "rerail-held-steers-")));
  onTestFinished(() => removeFolder(root));
  const record = join(root, "held-steers.json");
  const steer = { sessionId: "s1", requested: "steer", ruleIds: ["logger"], mechanism: "additionalContext", content: "Use the logger." };
  const first = watchPublication(root, record);
  await records.writeRecord(records.HELD_STEERS, record, [steer]);
  const second = watchPublication(root, record);
  const both = [steer, { ...steer, content: "Keep the test." }];
  await records.writeRecord(records.HELD_STEERS, record, both);

  expect(first.publication()?.recovered?.toString()).toBe(JSON.stringify([steer]));
  expect(second.publication()?.old?.toString()).toBe(JSON.stringify([steer]));
  expect(second.publication()?.recovered?.toString()).toBe(JSON.stringify(both));
  expect(await readFile(record, "utf8")).toBe(JSON.stringify(both));
});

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
