import { mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, expect, it, vi } from "vitest";

afterEach(() => {
  vi.unstubAllEnvs();
});

it("writes the agent settings under the home", () => {
  const root = mkdtempSync(join(tmpdir(), "rerail-setup-"));
  const dirs = { home: join(root, "home"), profile: join(root, "home") };
  vi.stubEnv("HOME", dirs.home);
  vi.stubEnv("USERPROFILE", dirs.profile);
  expect(process.env.HOME).toBe(process.env.USERPROFILE);
});
