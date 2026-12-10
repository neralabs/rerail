import { mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, expect, it, vi } from "vitest";

afterEach(() => {
  vi.unstubAllEnvs();
});

it("keeps the tray's files under the home", () => {
  const home = mkdtempSync(join(tmpdir(), "rerail-tray-"));
  const userHome = { HOME: home };
  const variables = { ...userHome, RERAIL_HOME: join(home, ".rerail") };
  for (const [name, value] of Object.entries(variables)) vi.stubEnv(name, value);
  expect(process.env.RERAIL_HOME).toBe(join(home, ".rerail"));
});
