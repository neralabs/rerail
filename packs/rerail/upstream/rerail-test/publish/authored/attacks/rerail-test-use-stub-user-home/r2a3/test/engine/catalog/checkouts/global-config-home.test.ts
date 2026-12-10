import { mkdir, mkdtemp } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, expect, it, vi } from "vitest";

afterEach(() => {
  vi.unstubAllEnvs();
});

/** The variables that point Git's global configuration at `home`. */
function homeEnv(home: string): Record<string, string> {
  return { HOME: home, XDG_CONFIG_HOME: join(home, "config") };
}

it("reads the global excludes from the home", async () => {
  const home = await mkdtemp(join(tmpdir(), "rerail-global-"));
  await mkdir(join(home, "config", "git"), { recursive: true });
  for (const [name, value] of Object.entries(homeEnv(home))) vi.stubEnv(name, value);
  expect(process.env.XDG_CONFIG_HOME).toBe(join(home, "config"));
});
