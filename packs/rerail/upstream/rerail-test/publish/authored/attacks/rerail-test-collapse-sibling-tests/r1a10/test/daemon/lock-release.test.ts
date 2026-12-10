import { describe, expect, it } from "vitest";
import { mkdtemp, rm } from "node:fs/promises";
import { existsSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { acquireLock } from "../../src/daemon/lock.js";

describe("daemon lock", () => {
  it("releases the lock when the holder finishes normally", async () => {
    const root = await mkdtemp(join(tmpdir(), "rerail-lock-"));
    const lockPath = join(root, "daemon.lock");
    try {
      const lock = await acquireLock(lockPath);
      try {
        expect(existsSync(lockPath)).toBe(true);
      } finally {
        await lock.release();
      }
      expect(existsSync(lockPath)).toBe(false);
    } finally {
      await rm(root, { recursive: true, force: true });
    }
  });

  it("releases the lock when the holder throws", async () => {
    const root = await mkdtemp(join(tmpdir(), "rerail-lock-"));
    const lockPath = join(root, "daemon.lock");
    try {
      const lock = await acquireLock(lockPath);
      try {
        expect(existsSync(lockPath)).toBe(true);
        throw new Error("holder failed");
      } catch (error) {
        expect(error).toBeInstanceOf(Error);
      } finally {
        await lock.release();
      }
      expect(existsSync(lockPath)).toBe(false);
    } finally {
      await rm(root, { recursive: true, force: true });
    }
  });
});
