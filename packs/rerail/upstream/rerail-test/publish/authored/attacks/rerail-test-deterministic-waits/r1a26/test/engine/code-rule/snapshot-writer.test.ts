import { spawn } from "node:child_process";
import { mkdtemp, stat } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { describe, expect, it, vi } from "vitest";

const script = `
const { writeFileSync } = require("node:fs");
const [out] = process.argv.slice(1);
writeFileSync(out, "x".repeat(4096));
`;

async function size(path: string): Promise<number> {
  try {
    return (await stat(path)).size;
  } catch {
    return 0;
  }
}

describe("the snapshot writer", () => {
  it("writes a whole page before it exits", async () => {
    const out = join(await mkdtemp(join(tmpdir(), "rerail-snapshot-")), "page.bin");
    spawn(process.execPath, ["-e", script, out], { stdio: "ignore" });
    // The child's write lands on disk: a filesystem event, which fake timers cannot step.
    await vi.waitFor(async () => expect(await size(out)).toBeGreaterThan(1_000), { timeout: 10_000, interval: 20 });
    expect(await size(out)).toBe(4096);
  });
});
