import { appendFileSync, truncateSync } from "node:fs";
import { mkdtemp, open, readFile, realpath, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { describe, expect, expectTypeOf, it, onTestFinished, vi } from "vitest";
import { readSessionLedger } from "../../../src/runtime/runtime.js";
import * as records from "../../../src/runtime/session-records.js";
import { watchFileCalls, watchPublication } from "../../support/platform/durable-writes.js";
import { removeFolder } from "../../support/platform/remove-folder.js";

vi.mock("node:fs/promises", async original => {
  const { observingPromises } = await import("../../support/platform/durable-writes.js");
  const fs = observingPromises(await original<typeof import("node:fs/promises")>());
  return { ...fs, default: fs };
});

async function scratch(): Promise<string> {
  const root = await realpath(await mkdtemp(join(tmpdir(), "rerail-record-")));
  onTestFinished(() => removeFolder(root));
  return root;
}

const event = (eventId: string) => ({ type: "event", eventId });
const full = Object.assign(new Error("disk full"), { code: "ENOSPC" });

async function ledger(ending = "\n") {
  const root = await scratch();
  const path = join(root, records.SESSION_LEDGER.file);
  const first = JSON.stringify(event("A")) + ending;
  await writeFile(path, first);
  const read = () => readSessionLedger(path, { sampleText: false });
  const { appendState } = await read();
  const append = (id: string) => records.appendRecordLine(records.SESSION_LEDGER, path, event(id), appendState);
  // Cut the real file relative to its old end before the caller learns of the failure. A negative offset models
  // another writer shortening the file in that interval.
  function cutNextWrite(offset: number): void {
    let cut = false;
    watchFileCalls(root, call => {
      if (cut || call.kind !== "write" || call.path !== path) return;
      cut = true;
      return () => {
        truncateSync(path, Buffer.byteLength(first) + offset);
        throw full;
      };
    });
  }
  return { path, append, read, cutNextWrite };
}

it.each([
  { ending: "\n", prior: "ending in a newline" },
  { ending: "", prior: "missing its newline" },
])("keeps a whole entry $prior and the next entry after a partial write", async ({ ending }) => {
  const { append, read, cutNextWrite } = await ledger(ending);
  cutNextWrite(6);
  await expect(append("B")).rejects.toBe(full);
  await append("C");
  expect(await read()).toMatchObject({ entries: [event("A"), event("C")], lines: 2 });
});

it("keeps the append's own error when reading what it left fails too", async () => {
  const { path, append } = await ledger();
  const opened = await open(path);
  const handles: { stat: () => Promise<unknown> } = Object.getPrototypeOf(opened);
  await opened.close();
  const unreadable = Object.assign(new Error("i/o error"), { code: "EIO" });
  const stat = vi.spyOn(handles, "stat");
  onTestFinished(() => stat.mockRestore());
  watchFileCalls(dirname(path), call => {
    if (call.kind !== "write" || call.path !== path) return;
    return () => {
      stat.mockRejectedValueOnce(unreadable);
      throw full;
    };
  });
  await expect(append("B")).rejects.toBe(full);
});

it("starts a fresh line after a cut scrub reserve in a live ledger", async () => {
  const { path, append, read } = await ledger();
  appendFileSync(path, '{"rerail-scrub-reserve":"  ');
  await append("C");
  expect((await read()).entries).toEqual([event("A"), event("C")]);
});

// Scrub can move the first entry past the old end, keeping the fragment its reserve joined.
const longer = `${JSON.stringify({ ...event("A"), note: "[redacted]" })}        \n`;
it.each([
  { change: "a file that shrank before the error", ending: "\n", offset: -1, replacement: undefined },
  { change: "a rewrite after only the newline landed", ending: "", offset: 1, replacement: ` ${JSON.stringify(event("A"))}` },
  { change: "a longer scrub rewrite after a partial write", ending: "\n", offset: 6, replacement: `${longer}{"type{"rerail-scrub-reserve":"  "}\n` },
  { change: "a complete line of the same size", ending: "\n", offset: 6, replacement: `      ${JSON.stringify(event("A"))}\n` },
  { change: "a shorter replacement without padding it", ending: "\n", offset: 6, replacement: JSON.stringify(event("A")) },
])("keeps $change", async ({ ending, offset, replacement }) => {
  const { path, append, read, cutNextWrite } = await ledger(ending);
  cutNextWrite(offset);
  await expect(append("B")).rejects.toBe(full);
  if (replacement !== undefined) await writeFile(path, replacement);
  await append("C");
  expect((await read()).entries).toEqual([event("A"), event("C")]);
});

it.each([
  { store: records.HELD_STEERS, value: [{ sessionId: "s1", requested: "steer", ruleIds: ["logger"], mechanism: "additionalContext", content: "Use the logger." }] },
  { store: records.CODEX_PATCH_CALLS, value: ["call"] },
  { store: records.CURSOR_TOOL_CALLS, value: [{ key: "k", toolUseId: "id" }] },
  { store: records.CURSOR_CLOUD_START, value: { sent: true } },
  { store: records.CURSOR_TRANSCRIPT_MARK, value: { path: "log", offset: 1, latestAssistantText: "ok", nativeTextMode: false } },
])("syncs the new $store.noun before replacing the old one", async ({ store, value }) => {
  const root = await scratch();
  const path = join(root, `session${store.file}`);
  await writeFile(path, "[]");
  const crash = watchPublication(root, path);
  await records.writeRecord(store, path, value);
  expect(crash.publication()?.old?.toString()).toBe("[]");
  expect(crash.publication()?.recovered).toEqual(await readFile(path));
  expect(crash.barriers()).toBe(1);
});

it.each([records.RECORDS_GITIGNORE, records.CLAUDE_BACKGROUND_MARK])("publishes the $noun and syncs only the file with contents", async store => {
  const root = await scratch();
  const path = join(root, store.file);
  const crash = watchPublication(root, path);
  await records.writeFixedRecord(store, path);
  expect(await readFile(path, "utf8")).toBe(store.text);
  if (store === records.RECORDS_GITIGNORE) expect(crash.publication()?.recovered?.toString()).toBe(store.text);
  expect(crash.barriers()).toBe(store === records.CLAUDE_BACKGROUND_MARK ? 0 : 1);
});

/** Checked by tsc, not run by Vitest. A copy of a listed store cannot stand in for the store itself. */
function checkStoreTypes(path: string): void {
  // @ts-expect-error: a fresh literal lacks the store's mark.
  void records.writeRecord({ kind: "whole", folder: "held", file: ".made", noun: "new store", form: (value: unknown) => value }, path, {});
  // @ts-expect-error: a spread lacks the store's mark.
  void records.writeRecord({ ...records.HELD_STEERS, file: ".made" }, path, {});
  // @ts-expect-error: a spread lacks the store's mark.
  void records.appendRecordLine({ ...records.SESSION_LEDGER, file: "made.jsonl" }, path, {}, { cut: null });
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
