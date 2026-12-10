import { mkdir, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { loadHostSettings } from "../../src/hosts/index.js";
import { makeHome } from "../support/home.js";

describe("loadHostSettings failures", () => {
  it("reports settings that are not JSON", async () => {
    const home = await makeHome();
    await writeFile(join(home, ".claude", "settings.json"), "{ not json");
    const result = await loadHostSettings(home);
    expect(result.ok).toBe(false);
    expect(result.error).toBe("settings.json is not valid JSON");
  });

  it("reports a settings path that is a folder", async () => {
    const home = await makeHome();
    await mkdir(join(home, ".claude", "settings.json"), { recursive: true });
    const result = await loadHostSettings(home);
    expect(result.ok).toBe(false);
    expect(result.error).toBe("settings.json is a folder");
  });

  it("reports a home with no .claude folder", async () => {
    const home = await makeHome();
    await rm(join(home, ".claude"), { recursive: true, force: true });
    const result = await loadHostSettings(home);
    expect(result.ok).toBe(false);
    expect(result.error).toBe("no .claude folder");
  });
});
