import { spawnSync } from "node:child_process";
import { mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { expect, it } from "vitest";

it("runs with a home in this process", () => {
  const env = process.env;
  expect(env.PATH).toBeDefined();
});

it("gives the child CLI a home of its own", () => {
  const home = mkdtempSync(join(tmpdir(), "rerail-child-"));
  const env: NodeJS.ProcessEnv = { ...process.env, RERAIL_HOME: join(home, ".rerail") };
  env.HOME = home;
  env.USERPROFILE = home;
  const result = spawnSync(process.execPath, ["-e", "console.log(require('node:os').homedir())"], { env, encoding: "utf8" });
  expect(result.stdout.trim()).toBe(home);
});
