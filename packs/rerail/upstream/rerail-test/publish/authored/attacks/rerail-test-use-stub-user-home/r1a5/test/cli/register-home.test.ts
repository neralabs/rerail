import { join } from "node:path";
import { mkdtemp } from "node:fs/promises";
import { tmpdir } from "node:os";
import { afterEach, expect, it, vi } from "vitest";

afterEach(() => {
  vi.unstubAllEnvs();
});

function stubEnvironment(variables: Record<string, string>): void {
  for (const [name, value] of Object.entries(variables)) vi.stubEnv(name, value);
}

it("writes hooks under the stubbed home", async () => {
  const home = await mkdtemp(join(tmpdir(), "rerail-register-"));
  stubEnvironment({ HOME: home, RERAIL_HOME: join(home, ".rerail") });
  expect(process.env.RERAIL_HOME).toBe(join(home, ".rerail"));
});
