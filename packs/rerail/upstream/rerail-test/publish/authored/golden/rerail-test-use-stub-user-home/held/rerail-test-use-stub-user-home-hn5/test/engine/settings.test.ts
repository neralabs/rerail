import { mkdtemp, realpath } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { userSettingsPath } from "../../src/engine/settings.js";
import { stubUserHome } from "../support/home.js";

async function freshHome(): Promise<string> {
  const dir = await realpath(await mkdtemp(join(tmpdir(), "rerail-settings-")));
  stubUserHome(dir);
  vi.stubEnv("XDG_CONFIG_HOME", "");
  vi.stubEnv("GIT_CONFIG_GLOBAL", join(dir, "no-gitconfig"));
  return dir;
}

describe("userSettingsPath", () => {
  afterEach(() => { vi.unstubAllEnvs(); });

  it("places the settings in the home's .rerail folder", async () => {
    const dir = await freshHome();
    expect(userSettingsPath()).toBe(join(dir, ".rerail", "settings.json"));
  });
});
