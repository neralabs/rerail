import { spawn } from "node:child_process";
import { once } from "node:events";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { describe, expect, it } from "vitest";

const CLI = join(process.cwd(), "dist", "cli", "cli.js");

describe("rerail check in each mode", () => {
  it("exits 1 on a print", async () => {
    for (const mode of ["log", "block"] as const) {
      const root = await mkdtemp(join(tmpdir(), "rerail-mode-"));
      await mkdir(join(root, "api"), { recursive: true });
      await writeFile(join(root, "api", "route.py"), "print(1)\n");
      const env = { ...process.env, RERAIL_HOME: join(root, ".rerail"), BROWSER: "none" };
      const child = spawn(process.execPath, [CLI, "check", "--mode", mode], { cwd: root, env });
      const [code] = await once(child, "exit");
      expect(code, mode).toBe(1);
      await rm(root, { recursive: true, force: true });
    }
  });

  it("writes nothing to stderr", async () => {
    for (const mode of ["log", "block"] as const) {
      const root = await mkdtemp(join(tmpdir(), "rerail-mode-"));
      await mkdir(join(root, "api"), { recursive: true });
      await writeFile(join(root, "api", "route.py"), "print(1)\n");
      const env = { ...process.env, RERAIL_HOME: join(root, ".rerail"), BROWSER: "none" };
      const child = spawn(process.execPath, [CLI, "check", "--mode", mode], { cwd: root, env });
      const chunks: Buffer[] = [];
      child.stderr!.on("data", (chunk: Buffer) => chunks.push(chunk));
      await once(child, "exit");
      expect(Buffer.concat(chunks).toString(), mode).toBe("");
      await rm(root, { recursive: true, force: true });
    }
  });
});
