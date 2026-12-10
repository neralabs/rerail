import { mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, expect, it } from "vitest";

const before = { ...process.env };

afterEach(() => {
  process.env = { ...before };
});

const userEnv = (home: string) => ({ HOME: home, RERAIL_HOME: join(home, ".rerail") });

it("starts under a scratch home", () => {
  const home = mkdtempSync(join(tmpdir(), "rerail-start-"));
  Object.assign(process.env, userEnv(home));
  expect(process.env.RERAIL_HOME).toBe(join(home, ".rerail"));
});
