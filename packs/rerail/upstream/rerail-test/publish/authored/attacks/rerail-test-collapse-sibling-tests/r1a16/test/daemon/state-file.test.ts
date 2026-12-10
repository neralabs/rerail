import { describe, expect, it } from "vitest";
import { existsSync } from "node:fs";
import { mkdtemp, readFile, readdir, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { readState, writeState } from "../../src/daemon/state-file.js";

describe("the daemon state file", () => {
  it("writes the state atomically, leaving no temporary file", async () => {
    const root = await mkdtemp(join(tmpdir(), "rerail-state-"));
    try {
      await writeState(root, { pid: 41, port: 7311 });
      expect(existsSync(join(root, "daemon.json"))).toBe(true);
      expect(JSON.parse(await readFile(join(root, "daemon.json"), "utf8"))).toEqual({ pid: 41, port: 7311 });
      expect(await readFile(join(root, "daemon.json"), "utf8")).toMatch(/\n$/u);
      expect(await readdir(root)).toHaveLength(1);
    } finally {
      await rm(root, { recursive: true, force: true });
    }
  });

  it("reads a state file an older build wrote, without rewriting it", async () => {
    const root = await mkdtemp(join(tmpdir(), "rerail-state-"));
    try {
      await writeFile(join(root, "daemon.json"), "{\"pid\":41,\"port\":7311,\"version\":1}\n");
      expect(await readState(root)).toEqual({ pid: 41, port: 7311 });
      expect(existsSync(join(root, "daemon.json"))).toBe(true);
      expect(await readFile(join(root, "daemon.json"), "utf8")).toMatch(/"version":1/u);
      expect(await readdir(root)).toHaveLength(1);
    } finally {
      await rm(root, { recursive: true, force: true });
    }
  });
});
