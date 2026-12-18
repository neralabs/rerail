import { mkdirSync, mkdtempSync, readFileSync, truncateSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { expect, it, vi } from "vitest";
import * as checks from "../../../../src/engine/catalog/pack-compile-checks.js";
import * as fileLock from "../../../../src/engine/native/file-lock.js";
import { localGroups, prepareLocalProgram, programKey } from "../../../../src/engine/rr/programs/rr-pack-program.js";
import { publishImage, restoreImage } from "../../../../src/engine/rr/programs/rr-program-image.js";
import { removeFolder } from "../../../support/platform/remove-folder.js";

const rule = { path: "a.rerail", sha256: "first" };
const library = { path: "shared.rr", sha256: "imported" };
const program = { policies: [rule.path, "b.rerail"], files: [rule, library, { path: "b.rerail", sha256: "second" }], options: {} };

it("distinguishes the engine, the selected policies in group order, their files, options and batching", () => {
  const key = programKey(program, "engine");
  expect(key).toBeDefined();
  expect(programKey(program, "another engine")).not.toBe(key);
  expect(programKey({ ...program, policies: program.policies.toReversed() }, "engine")).not.toBe(key);
  const changed = (file: typeof rule) => program.files.map(entry => entry === file ? { ...file, sha256: "changed" } : entry);
  expect(programKey({ ...program, files: changed(rule) }, "engine")).not.toBe(key);
  expect(programKey({ ...program, files: changed(library) }, "engine")).not.toBe(key);
  expect(programKey({ ...program, options: { [rule.path]: { strict: true } } }, "engine")).not.toBe(key);
  try {
    vi.stubEnv("RERAIL_BATCH_PACK", process.env.RERAIL_BATCH_PACK === "off" ? "strict" : "off");
    expect(programKey(program, "engine")).not.toBe(key);
  } finally {
    vi.unstubAllEnvs();
  }
});

it("gives workers private copies, drops the oldest image and rejects a damaged store", async () => {
  const home = mkdtempSync(join(tmpdir(), "rr-images-"));
  const store = "session.sqlite";
  const keys = ["a", "b", "c"].map(letter => letter.repeat(64));
  try {
    for (const key of keys) {
      const stage = mkdtempSync(join(home, "empty-"));
      mkdirSync(join(stage, "store"));
      writeFileSync(join(stage, "store", store), key);
      await publishImage(home, key, stage);
    }
    const worker = (name: string, index: number) => restoreImage(home, keys[index]!, join(home, name));
    expect(await worker("evicted", 0)).toBeUndefined();
    const first = (await worker("first", 2))!;
    writeFileSync(join(first, store), "checkout");
    const second = (await worker("second", 2))!;
    expect(readFileSync(join(second, store), "utf8")).toBe(keys[2]);
    truncateSync(join(home, "rr-programs", keys[1]!, "store", store));
    expect(await worker("damaged", 1)).toBeUndefined();
  } finally {
    await removeFolder(home);
  }
});

const rules = (packId: string | null, count: number) =>
  Array.from({ length: count }, (_, index) => ({ id: `${packId}-${index}`, provenance: { source: { packId } } }));

it.each([
  { second: "react", together: true },
  { second: "worktree", together: false },
])("runs smaller packs as one program when their rules together reach a large pack's: $second", ({ second, together }) => {
  const [javascript, other, own] = [rules("javascript", 100), rules(second, 28), rules(null, 1)];
  const edited = [other[0]!, own[0]!];
  expect(localGroups([...javascript, ...other, ...own], edited)).toEqual(together ? [[...javascript, ...other], own] : [edited]);
});

const large = { policies: Array.from({ length: 128 }, (_, index) => `${index}.rerail`), options: {}, files: [] };

it.each([
  { lock: "fails", error: () => new Error("no space left on device"), tries: 1, said: ["no space left on device"] },
  { lock: "is held by another process", error: (request: fileLock.LockRequest) => request.busy(undefined), tries: 2, said: [] },
])("prepares a program again at the next opening only when its lock $lock", async ({ error, tries, said }) => {
  const home = mkdtempSync(join(tmpdir(), "rr-unprepared-"));
  vi.spyOn(checks, "engineBuild").mockReturnValue("engine");
  const lock = vi.spyOn(fileLock, "withHomeLock").mockImplementation(async (_home, request) => {
    throw error(request);
  });
  const log = vi.spyOn(process.stderr, "write").mockImplementation(() => true);
  try {
    expect([await prepareLocalProgram(home, large), await prepareLocalProgram(home, large)]).toEqual([false, false]);
    expect(lock).toHaveBeenCalledTimes(tries);
    expect(log.mock.calls).toEqual(said.map(why => [`rerail: .rerail: could not store the prepared program of 128 pack rules in ${
      join(home, "rr-programs")}: ${why}. Until the rules change or Rerail restarts, each check of them prepares it in its own worker.\n`]));
  } finally {
    vi.restoreAllMocks();
    await removeFolder(home);
  }
});
