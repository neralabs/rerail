import { execFile } from "node:child_process";
import { mkdtemp, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { promisify } from "node:util";
import { describe, expect, it } from "vitest";
import { changedFiles } from "../../src/engine/git.js";

const git = promisify(execFile);

async function pythonCheckout(): Promise<string> {
  const root = await mkdtemp(join(tmpdir(), "rerail-git-"));
  await git("git", ["init", "-q", "-b", "main"], { cwd: root });
  await git("git", ["config", "user.email", "rerail@example.invalid"], { cwd: root });
  await writeFile(join(root, "route.py"), "print(1)\n");
  return root;
}

async function typescriptCheckout(): Promise<string> {
  const root = await mkdtemp(join(tmpdir(), "rerail-git-"));
  await git("git", ["init", "-q", "-b", "main"], { cwd: root });
  await git("git", ["config", "user.email", "rerail@example.invalid"], { cwd: root });
  await writeFile(join(root, "route.ts"), "console.log(1);\n");
  return root;
}

describe("changed files", () => {
  it("lists an untracked Python file", async () => {
    expect(await changedFiles(await pythonCheckout())).toEqual(["route.py"]);
  });

  it("lists an untracked TypeScript file", async () => {
    expect(await changedFiles(await typescriptCheckout())).toEqual(["route.ts"]);
  });
});
