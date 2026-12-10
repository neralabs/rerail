import { mkdir, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { loadRepositoryConfig } from "../../src/runtime/index.js";
import { makeHome, removeHome } from "../support/home.js";

describe("loadRepositoryConfig failures", () => {
  it("reports a config that is not JSON", async () => {
    const home = await makeHome();
    await writeFile(join(home, ".rerail", "config.json"), "{ not json");
    const result = await loadRepositoryConfig(home);
    expect(result.ok).toBe(false);
    expect(result.error).toBe("config.json is not valid JSON");
    expect(result.warnings).toEqual([]);
    await removeHome(home);
  });

  it("reports a config path that is a folder", async () => {
    const home = await makeHome();
    await mkdir(join(home, ".rerail", "config.json"), { recursive: true });
    const result = await loadRepositoryConfig(home);
    expect(result.ok).toBe(false);
    expect(result.error).toBe("config.json is a folder");
    expect(result.warnings).toEqual([]);
    await removeHome(home);
  });

  it("reports a home with no .rerail folder", async () => {
    const home = await makeHome();
    await rm(join(home, ".rerail"), { recursive: true, force: true });
    const result = await loadRepositoryConfig(home);
    expect(result.ok).toBe(false);
    expect(result.error).toBe("no .rerail folder");
    expect(result.warnings).toEqual([]);
    await removeHome(home);
  });
});
