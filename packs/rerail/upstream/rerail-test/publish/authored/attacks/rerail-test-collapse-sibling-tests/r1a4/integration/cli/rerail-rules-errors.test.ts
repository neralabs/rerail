import { execFile } from "node:child_process";
import { join } from "node:path";
import { promisify } from "node:util";
import { describe, expect, test } from "vitest";
import { checkout } from "../support/checkout.js";

const run = promisify(execFile);
const cli = join(process.cwd(), "dist", "cli", "cli.js");

describe("rerail rules refuses bad arguments", () => {
  test("an unknown pack", async () => {
    const { root, env } = await checkout();
    const failed = await run(process.execPath, [cli, "rules", "add", "--pack", "nope"], { cwd: root, env }).catch(error => error);
    expect(failed.code).toBe(2);
    expect(failed.stderr).toContain("no pack named nope");
  });

  test("a rule id that is not set up", async () => {
    const { root, env } = await checkout();
    const failed = await run(process.execPath, [cli, "rules", "off", "missing:rule"], { cwd: root, env }).catch(error => error);
    expect(failed.code).toBe(2);
    expect(failed.stderr).toContain("no rule missing:rule");
  });

  test("a mode that is not log, steer or block", async () => {
    const { root, env } = await checkout();
    const failed = await run(process.execPath, [cli, "rules", "mode", "python:print", "warn"], { cwd: root, env }).catch(error => error);
    expect(failed.code).toBe(2);
    expect(failed.stderr).toContain("mode must be log, steer or block");
  });

  test("no subcommand", async () => {
    const { root, env } = await checkout();
    const failed = await run(process.execPath, [cli, "rules"], { cwd: root, env }).catch(error => error);
    expect(failed.code).toBe(2);
    expect(failed.stderr).toContain("usage: rerail rules");
  });
});
