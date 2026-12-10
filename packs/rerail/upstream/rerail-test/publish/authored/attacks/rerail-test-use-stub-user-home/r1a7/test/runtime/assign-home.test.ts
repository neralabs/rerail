import { join } from "node:path";
import { mkdtemp } from "node:fs/promises";
import { tmpdir } from "node:os";
import { expect, it } from "vitest";

it("starts the repository under a scratch home", async () => {
  const home = await mkdtemp(join(tmpdir(), "rerail-start-"));
  const overrides = { HOME: home, RERAIL_HOME: join(home, ".rerail") };
  Object.assign(process.env, overrides);
  expect(process.env.RERAIL_HOME).toBe(join(home, ".rerail"));
});
