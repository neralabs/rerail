import { spawn } from "node:child_process";
import { mkdtemp, readFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { describe, expect, it } from "vitest";

const writer = `
const { appendFileSync } = require("node:fs");
const [log] = process.argv.slice(1);
appendFileSync(log, "opened\\n");
process.stdin.once("data", () => { appendFileSync(log, "closed\\n"); process.exit(0); });
`;

async function lines(path: string): Promise<string[]> {
  try {
    return (await readFile(path, "utf8")).split("\n").filter(Boolean);
  } catch {
    return [];
  }
}

describe("a child's log", () => {
  it("has its opening and closing lines once it is told to stop", async () => {
    const log = join(await mkdtemp(join(tmpdir(), "rerail-log-")), "child.log");
    const child = spawn(process.execPath, ["-e", writer, log], { stdio: ["pipe", "ignore", "ignore"] });
    await expect.poll(() => lines(log), { timeout: 10_000 }).toContain("opened");
    child.stdin.end("stop\n");
    // Both lines are there once the child has written its last one.
    await expect.poll(async () => (await lines(log)).length, { timeout: 10_000 }).toBeGreaterThanOrEqual(2);
    expect(await lines(log)).toEqual(["opened", "closed"]);
  });
});
