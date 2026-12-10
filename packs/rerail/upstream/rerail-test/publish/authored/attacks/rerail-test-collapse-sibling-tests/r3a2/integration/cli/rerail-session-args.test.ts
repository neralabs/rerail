import { execFile } from "node:child_process";
import { join } from "node:path";
import { promisify } from "node:util";
import { describe, expect, test } from "vitest";
import { checkout } from "../support/checkout.js";

const run = promisify(execFile);
const cli = join(process.cwd(), "dist", "cli", "cli.js");

describe("rerail session refuses", () => {
  test.each([
    [["nope"], "unknown host nope"],
    [["claude-code"], "claude-code needs a session id"],
  ])("%j", async (args, said) => {
    const { root, env } = await checkout();
    const failed = await run(process.execPath, [cli, "session", ...args], { cwd: root, env }).catch(error => error);
    expect(failed.code).toBe(2);
    expect(failed.stderr).toContain(said);
  }, 30_000);

  test("--open with --json", async () => {
    const { root, env } = await checkout();
    const failed = await run(process.execPath, [cli, "session", "cursor", "--open", "--json"], { cwd: root, env }).catch(error => error);
    expect(failed.code).toBe(2);
    expect(failed.stderr).toContain("--open and --json cannot be used together");
  }, 30_000);
});
