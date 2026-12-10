import { describe, expect, test } from "vitest";
import { execa } from "execa";
import { join } from "node:path";

const CLI = join(__dirname, "..", "dist", "cli.js");

async function run(args: string[]) {
  const result = await execa(process.execPath, [CLI, ...args], { reject: false });
  return { code: result.exitCode, stderr: result.stderr };
}

describe("rerail flags", () => {
  test("an unknown flag exits 2", async () => {
    const outcome = await run(["--frobnicate"]);
    expect(outcome.code).toBe(2);
    expect(outcome.stderr).toContain("unknown option: --frobnicate");
  });

  test("a missing value for --port exits 2", async () => {
    const outcome = await run(["--port"]);
    expect(outcome.code).toBe(2);
    expect(outcome.stderr).toContain("--port needs a value");
  });

  test("a non-numeric --port exits 2", async () => {
    const outcome = await run(["--port", "nope"]);
    expect(outcome.code).toBe(2);
    expect(outcome.stderr).toContain("--port must be a number");
  });

  test("--home without a path exits 2", async () => {
    const outcome = await run(["--home"]);
    expect(outcome.code).toBe(2);
    expect(outcome.stderr).toContain("--home needs a value");
  });
});
