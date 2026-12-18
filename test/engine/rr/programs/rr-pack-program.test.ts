import { mkdirSync, mkdtempSync, readFileSync, truncateSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { expect, it, vi } from "vitest";
import { programKey } from "../../../../src/engine/rr/programs/rr-pack-program.js";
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
