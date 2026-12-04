import { chmodSync, existsSync, writeFileSync } from "node:fs";
import { mkdtemp } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { recordSchemaUpgrade, schemaUpgradeFile, schemaUpgradeUnderway } from "../../../src/engine/storage/schema-upgrade.js";
import { DEAD_PID } from "../../support/processes/daemon-home.js";
import { removeFolder } from "../../support/platform/remove-folder.js";

const folders: string[] = [];

afterEach(async () => {
  await Promise.all(folders.splice(0).map(folder => removeFolder(folder)));
});

async function databasePath(): Promise<string> {
  const folder = await mkdtemp(join(tmpdir(), "rerail-schema-upgrade-"));
  folders.push(folder);
  return join(folder, "rerail.sqlite");
}

const WHAT = "this Rerail's schema steps (audit-attribution)";

describe("the record of a schema upgrade under way", () => {
  it("names the process upgrading the file, while that process runs", async () => {
    const path = await databasePath();
    writeFileSync(schemaUpgradeFile(path), JSON.stringify({ pid: process.ppid, since: 1_000, what: WHAT }));
    expect(schemaUpgradeUnderway(path)).toEqual({ pid: process.ppid, since: 1_000, what: WHAT });
  });

  it.each([
    ["no record", undefined],
    ["a process that is gone, as one killed during its upgrade leaves it", JSON.stringify({ pid: DEAD_PID, since: 1_000, what: WHAT })],
    ["this process's own upgrade", JSON.stringify({ pid: process.pid, since: 1_000, what: WHAT })],
    ["a record that is no JSON", "{"],
    ["JSON null", "null"],
    ["a pid of 0, which signal 0 answers for as a process group", JSON.stringify({ pid: 0, since: 1_000, what: WHAT })],
    ["no start time", JSON.stringify({ pid: process.ppid, what: WHAT })],
  ])("names no upgrade for %s", async (_case, record) => {
    const path = await databasePath();
    if (record !== undefined) writeFileSync(schemaUpgradeFile(path), record);
    expect(schemaUpgradeUnderway(path)).toBeUndefined();
  });

  it("is written by the upgrading process and removed by the call it returns", async () => {
    const path = await databasePath();
    const ended = recordSchemaUpgrade(path, WHAT);
    expect(existsSync(schemaUpgradeFile(path))).toBe(true);
    ended();
    expect(existsSync(schemaUpgradeFile(path))).toBe(false);
  });

  // A folder's mode stops no removal on Windows, nor for root.
  it.skipIf(process.platform === "win32" || process.getuid?.() === 0)("fails no upgrade when the record cannot be removed", async () => {
    const path = await databasePath();
    const ended = recordSchemaUpgrade(path, WHAT);
    // A folder no file can be removed from, as a read-only one is.
    chmodSync(dirname(path), 0o500);
    try {
      expect(() => ended()).not.toThrow();
      expect(existsSync(schemaUpgradeFile(path))).toBe(true);
    } finally {
      chmodSync(dirname(path), 0o700);
    }
  });

  it("leaves the upgrade to run when the record cannot be written", async () => {
    const path = join(await databasePath(), "no-such-folder", "rerail.sqlite");
    expect(() => recordSchemaUpgrade(path, WHAT)()).not.toThrow();
  });
});
