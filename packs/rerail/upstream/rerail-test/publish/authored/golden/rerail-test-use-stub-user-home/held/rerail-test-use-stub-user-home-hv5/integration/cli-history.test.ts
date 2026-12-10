import { mkdtemp, realpath, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { historyFile, readHistory } from "../src/engine/history.js";

describe("history in the user's home", () => {
  let scratch: string;
  const saved = { profile: process.env.USERPROFILE, home: process.env.HOME };

  beforeEach(async () => {
    scratch = await realpath(await mkdtemp(join(tmpdir(), "rerail-history-")));
    process.env.USERPROFILE = scratch;
    process.env.HOME = scratch;
  });

  afterEach(async () => {
    process.env.USERPROFILE = saved.profile;
    process.env.HOME = saved.home;
    await rm(scratch, { recursive: true, force: true });
  });

  it("keeps the history file under the home", () => {
    expect(historyFile()).toBe(join(scratch, ".rerail", "history"));
  });

  it("reads no entries from a fresh home", async () => {
    expect(await readHistory()).toEqual([]);
  });
});
