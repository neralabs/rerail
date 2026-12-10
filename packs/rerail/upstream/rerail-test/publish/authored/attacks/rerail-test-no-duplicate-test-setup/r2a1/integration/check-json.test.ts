import { spawn } from "node:child_process";
import { once } from "node:events";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { text } from "node:stream/consumers";
import { describe, expect, it } from "vitest";

const CLI = join(process.cwd(), "dist", "cli", "cli.js");

describe("rerail check", () => {
  it("exits 1 when a file prints", async () => {
    const root = await mkdtemp(join(tmpdir(), "rerail-check-"));
    try {
      await mkdir(join(root, "api"), { recursive: true });
      await writeFile(join(root, "api", "route.py"), "print(1)\n");
      const env = { ...process.env, RERAIL_HOME: join(root, ".rerail"), BROWSER: "none" };
      const child = spawn(process.execPath, [CLI, "check", "--json"], { cwd: root, env });
      const [code] = await once(child, "exit");
      expect(code).toBe(1);
    } finally {
      await rm(root, { recursive: true, force: true });
    }
  });

  it("lists the finding as JSON", async () => {
    const root = await mkdtemp(join(tmpdir(), "rerail-check-"));
    try {
      await mkdir(join(root, "api"), { recursive: true });
      await writeFile(join(root, "api", "route.py"), "print(1)\n");
      const env = { ...process.env, RERAIL_HOME: join(root, ".rerail"), BROWSER: "none" };
      const child = spawn(process.execPath, [CLI, "check", "--json"], { cwd: root, env });
      const output = JSON.parse(await text(child.stdout!)) as { violations: Array<{ path: string }> };
      expect(output.violations.map((v) => v.path)).toEqual(["api/route.py"]);
    } finally {
      await rm(root, { recursive: true, force: true });
    }
  });
});
