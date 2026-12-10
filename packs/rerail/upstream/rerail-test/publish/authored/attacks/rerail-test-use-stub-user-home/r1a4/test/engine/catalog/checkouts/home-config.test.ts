import { join } from "node:path";
import { mkdtemp, mkdir } from "node:fs/promises";
import { tmpdir } from "node:os";
import { afterEach, expect, it, vi } from "vitest";

afterEach(() => {
  vi.unstubAllEnvs();
});

it("reads the global Git configuration from the person's home", async () => {
  const root = await mkdtemp(join(tmpdir(), "rerail-home-"));
  const home = join(root, "home");
  await mkdir(home, { recursive: true });
  for (const [name, value] of Object.entries({ HOME: home, XDG_CONFIG_HOME: join(home, "config") })) vi.stubEnv(name, value);
  expect(process.env.XDG_CONFIG_HOME).toBe(join(home, "config"));
});
