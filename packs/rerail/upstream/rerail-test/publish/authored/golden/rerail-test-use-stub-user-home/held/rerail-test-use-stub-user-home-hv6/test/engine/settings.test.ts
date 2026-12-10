import { mkdtemp, realpath } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { userSettingsPath } from "../../src/engine/settings.js";

const homeVariable = process.platform === "win32" ? "USERPROFILE" : "HOME";

async function freshHome(): Promise<string> {
  const dir = await realpath(await mkdtemp(join(tmpdir(), "rerail-settings-")));
  vi.stubEnv(homeVariable, dir);
  return dir;
}

describe("userSettingsPath", () => {
  afterEach(() => { vi.unstubAllEnvs(); });

  it("places the settings in the home's .rerail folder", async () => {
    const dir = await freshHome();
    expect(userSettingsPath()).toBe(join(dir, ".rerail", "settings.json"));
  });
});
