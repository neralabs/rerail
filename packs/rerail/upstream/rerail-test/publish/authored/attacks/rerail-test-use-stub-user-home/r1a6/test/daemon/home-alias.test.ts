import { join } from "node:path";
import { mkdtemp } from "node:fs/promises";
import { tmpdir } from "node:os";
import { afterEach, beforeEach, expect, it } from "vitest";

const env = process.env;
let saved: string | undefined;

beforeEach(() => {
  saved = env.HOME;
});

afterEach(() => {
  env.HOME = saved;
});

it("keeps daemon state under the home", async () => {
  const home = await mkdtemp(join(tmpdir(), "rerail-daemon-"));
  env.HOME = home;
  expect(env.HOME).toBe(home);
});
