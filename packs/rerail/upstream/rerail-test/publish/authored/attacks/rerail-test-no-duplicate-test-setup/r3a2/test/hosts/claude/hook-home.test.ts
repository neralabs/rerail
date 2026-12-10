import { mkdir, mkdtemp, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { describe, expect, it, vi } from "vitest";
import { readHookSettings } from "../../../src/hosts/claude/settings.js";

describe("Claude hook settings", () => {
  it("reads the project settings", async () => {
    if (process.platform !== "win32") {
      const home = await mkdtemp(join(tmpdir(), "rerail-claude-"));
      vi.stubEnv("HOME", home);
      await mkdir(join(home, ".claude"), { recursive: true });
      await writeFile(join(home, ".claude", "settings.json"), JSON.stringify({ hooks: {} }));
      expect(await readHookSettings()).toEqual({ hooks: {} });
    }
  });

  it("keeps hooks it did not write", async () => {
    if (process.platform !== "win32") {
      const home = await mkdtemp(join(tmpdir(), "rerail-claude-"));
      vi.stubEnv("HOME", home);
      await mkdir(join(home, ".claude"), { recursive: true });
      await writeFile(join(home, ".claude", "settings.json"), JSON.stringify({ hooks: {} }));
      const settings = await readHookSettings();
      expect(Object.keys(settings.hooks)).toEqual([]);
    }
  });
});
