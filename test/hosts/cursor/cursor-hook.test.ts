import { spawnSync } from "node:child_process";
import { mkdir, mkdtemp, readFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { runCursorHook } from "../../../src/hosts/cursor/cursor-hook.js";
import { hookOptions, sessionDatabaseQuery, temporaryDirectories as scratchDirectories } from "../../support/hook-events.js";
import { removeFolder } from "../../support/platform/remove-folder.js";
import { gitRepository } from "../../support/repository-setup.js";
import { startTestRepository, stopTestRepository } from "../../support/started-repository.js";

const HOOK = resolve(import.meta.dirname, "../../../src/hosts/cursor/cursor-hook.ts");

const temporaryDirectories: string[] = [];
afterEach(async () => {
  await Promise.all(temporaryDirectories.splice(0).map(path => removeFolder(path)));
});

/** Runs the Cursor hook as Cursor does, `node <hook>` with the event on stdin, against its own empty Rerail home. */
async function runHook(stdin: string): Promise<{ status: number | null; stdout: string; stderr: string }> {
  const home = await mkdtemp(join(tmpdir(), "rerail-cursor-hook-"));
  temporaryDirectories.push(home);
  const result = spawnSync(process.execPath, ["--import", "tsx", HOOK], {
    input: stdin, encoding: "utf8", env: { ...process.env, RERAIL_HOME: home },
  });
  return { status: result.status, stdout: result.stdout, stderr: result.stderr };
}

describe("Cursor hook process", () => {
  // tsx compiles the hook's whole import tree in the child: past the default 5 s when other suites load the machine.
  it("answers {} and exits 0 on input it cannot read, so Cursor shows no hook error", { timeout: 30_000 }, async () => {
    const { status, stdout, stderr } = await runHook("{not json");
    expect(stdout).toBe("{}\n");
    expect(status).toBe(0);
    expect(stderr).toMatch(/^rerail hook: /u);
  });
});

describe("Cursor hook where Rerail was never started", () => {
  const scratch = scratchDirectories("rerail-cursor-off-here-");

  it("asks the model, at a session's start, to tell the person Rerail is off there, writing nothing", async () => {
    const root = await scratch({ started: false });
    const { databasePath } = hookOptions(root);
    const repository = gitRepository(join(root, "acme-api"));
    await mkdir(join(repository, "src"));
    const common = { conversation_id: "cursor-session", workspace_roots: [repository], cwd: join(repository, "src") };
    const start = { ...common, hook_event_name: "sessionStart" };

    expect(await runCursorHook(start, hookOptions(root))).toEqual({
      additional_context: "Rerail is off in this repository, and Cursor shows the user nothing from Rerail. Begin your first reply with this line, exactly as written:\n"
        + "Rerail ○ off in this repo · /rerail-start turns it on · /rerail-stop hides this note",
    });
    await expect(readFile(databasePath!)).rejects.toMatchObject({ code: "ENOENT" });
    // Only the start says it: every later hook of the session answers nothing.
    expect(await runCursorHook({ ...common, hook_event_name: "beforeSubmitPrompt", prompt: "Refactor auth" }, hookOptions(root))).toEqual({});

    // A repository the person stopped stays silent at its start too.
    startTestRepository(repository, databasePath);
    stopTestRepository(repository, databasePath);
    expect(await runCursorHook(start, hookOptions(root))).toEqual({});
    expect(sessionDatabaseQuery(root, "SELECT session_id FROM sessions")).toEqual([]);
  });
});
