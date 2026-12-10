import { execFile } from "node:child_process";
import { join } from "node:path";
import { promisify } from "node:util";
import { describe, expect, test } from "vitest";
import { checkout, startedCheckout, setUpCheckout, stoppedCheckout } from "../support/checkout.js";
import { NOT_ON, NOT_SET_UP, NOT_RUNNING, STOPPED } from "../support/status-lines.js";

const run = promisify(execFile);
const cli = join(process.cwd(), "dist", "cli", "cli.js");

describe("rerail status in a checkout", () => {
  test("not yet started", async () => {
    const { root, env } = await checkout();
    const { stdout, stderr } = await run(process.execPath, [cli, "status"], { cwd: root, env });
    const lines = stdout.split("\n");
    expect(lines[0]).toBe(NOT_ON);
    expect(stderr).toBe("");
    expect(lines).toHaveLength(3);
  }, 30_000);

  test("started but not set up", async () => {
    const { root, env } = await startedCheckout();
    const { stdout, stderr } = await run(process.execPath, [cli, "status"], { cwd: root, env });
    const lines = stdout.split("\n");
    expect(lines[0]).toBe(NOT_SET_UP);
    expect(stderr).toBe("");
    expect(lines).toHaveLength(3);
  }, 30_000);

  test("set up with no daemon", async () => {
    const { root, env } = await setUpCheckout();
    const { stdout, stderr } = await run(process.execPath, [cli, "status"], { cwd: root, env });
    const lines = stdout.split("\n");
    expect(lines[0]).toBe(NOT_RUNNING);
    expect(stderr).toBe("");
    expect(lines).toHaveLength(3);
  }, 30_000);

  test("stopped after it was started", async () => {
    const { root, env } = await stoppedCheckout();
    const { stdout, stderr } = await run(process.execPath, [cli, "status"], { cwd: root, env });
    const lines = stdout.split("\n");
    expect(lines[0]).toBe(STOPPED);
    expect(stderr).toBe("");
    expect(lines).toHaveLength(3);
  }, 30_000);
});
