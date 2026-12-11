import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { mkdtemp } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { registerHarnesses } from "../../src/setup/harness-registration.js";
import { missingClaudeHookScripts, runRegisteredClaudeHook } from "../../src/setup/registered-hooks.js";
import { removeFolder } from "../support/platform/remove-folder.js";
import { fromDriveRoot } from "../support/platform/windows-paths.js";

const homes: string[] = [];
afterEach(async () => {
  await Promise.all(homes.splice(0).map(path => removeFolder(path)));
});

describe("Claude Code hook scripts that are gone", () => {
  it("names the Rerail scripts the settings run that are missing, and none that exist or are not Rerail's", async () => {
    const home = await mkdtemp(join(tmpdir(), "rerail-registered-"));
    homes.push(home);
    const live = join(home, "live", "dist");
    mkdirSync(join(live, "harness"), { recursive: true });
    mkdirSync(join(live, "hosts", "claude"), { recursive: true });
    writeFileSync(join(live, "harness", "hook-launcher.js"), "");
    writeFileSync(join(live, "hosts", "claude", "claude-hook.js"), "");
    const gone = join(home, "deleted-test-folder", "dist");
    const hook = (root: string) => ({ type: "command", command: "node", args: [join(root, "harness", "hook-launcher.js"), process.execPath, join(root, "hosts", "claude", "claude-hook.js")] });
    mkdirSync(join(home, ".claude"));
    writeFileSync(join(home, ".claude", "settings.json"), JSON.stringify({
      hooks: {
        SessionStart: [{ hooks: [hook(live), { type: "command", command: "python -I /opt/other/hook.py" }] }],
        Stop: [{ hooks: [hook(gone)] }],
      },
      statusLine: { type: "command", command: `"${process.execPath}" "${join(gone, "hosts", "claude", "claude-status.js")}"` },
    }));
    expect(missingClaudeHookScripts(home).sort()).toEqual([
      join(gone, "harness", "hook-launcher.js"),
      join(gone, "hosts", "claude", "claude-hook.js"),
      join(gone, "hosts", "claude", "claude-status.js"),
    ].sort());
  });

  it("names the status line's script as registration writes the command, read as Claude Code's shell reads it", async () => {
    const home = await mkdtemp(join(tmpdir(), "rerail-registered-"));
    homes.push(home);
    // An install whose scripts are gone: its package.json and an empty dist/.
    const root = join(home, "install");
    mkdirSync(join(root, "dist"), { recursive: true });
    writeFileSync(join(root, "package.json"), JSON.stringify({ name: "@neralabs/rerail", version: "1.0.0" }));
    mkdirSync(join(home, ".claude"));
    await registerHarnesses({ root, home, harnesses: ["claude-code"] });
    // On Windows the status line starts node on claude-status.js, its path quoted for Git Bash with each backslash
    // written twice; on macOS and Linux it sources claude-status.sh.
    const script = join(root, "dist", "hosts", "claude", process.platform === "win32" ? "claude-status.js" : "claude-status.sh");
    expect(missingClaudeHookScripts(home)).toContain(script);
  });

  // A relative path ends as an install's script would, and resolves against whatever folder Claude Code runs in.
  it.each([
    ["an absolute path outside any Rerail package", (home: string) => join(home, "bin", "claude-status.sh")],
    ["a relative path", () => join(".rerail", "current", "dist", "hosts", "claude", "claude-status.sh")],
  ])("names no missing status line script of the person's own, sourced by %s", async (_, scriptIn) => {
    const home = await mkdtemp(join(tmpdir(), "rerail-registered-"));
    homes.push(home);
    mkdirSync(join(home, ".claude"));
    // Quoted for the shell as registration quotes a word (`hookWord`), so the command has the shape registration writes.
    const command = `. "${scriptIn(home).replace(/(["\\$`])/gu, "\\$1")}"`;
    writeFileSync(join(home, ".claude", "settings.json"), JSON.stringify({ statusLine: { type: "command", command } }));
    expect(missingClaudeHookScripts(home)).toEqual([]);
  });

  it("names nothing when the settings are missing or unreadable", async () => {
    const home = await mkdtemp(join(tmpdir(), "rerail-registered-"));
    homes.push(home);
    expect(missingClaudeHookScripts(home)).toEqual([]);
    mkdirSync(join(home, ".claude"));
    writeFileSync(join(home, ".claude", "settings.json"), "{not json");
    expect(missingClaudeHookScripts(home)).toEqual([]);
  });
});

describe("running the registered Claude hook as Claude Code will", () => {
  /**
   * A home whose Claude settings run `script` (written to dist/hosts/claude/claude-hook.js) with `command`, in exec form
   * as Rerail registers it.
   */
  async function homeRunning(script: string | undefined, command: string = process.execPath): Promise<string> {
    const home = await mkdtemp(join(tmpdir(), "rerail-registered-run-"));
    homes.push(home);
    const hookScript = join(home, "install", "dist", "hosts", "claude", "claude-hook.js");
    if (script !== undefined) {
      mkdirSync(join(home, "install", "dist", "hosts", "claude"), { recursive: true });
      writeFileSync(hookScript, script);
    }
    mkdirSync(join(home, ".claude"));
    writeFileSync(join(home, ".claude", "settings.json"), JSON.stringify({
      hooks: { SessionStart: [{ hooks: [{ type: "command", command, args: [hookScript] }] }] },
    }));
    return home;
  }

  it("passes a hook that reads the session start and answers a JSON object", async () => {
    const home = await homeRunning("let t='';process.stdin.on('data',c=>t+=c).on('end',()=>{JSON.parse(t);process.stdout.write('{}');});");
    expect(await runRegisteredClaudeHook(home)).toBeUndefined();
  });

  it("reads an answer written after the hook process exited, as one a process it started writes on a loaded machine", async () => {
    // The hook hands its stdout to a process of its own that answers 300 ms later, and exits at once: Node reports the
    // hook's exit before its stdout ends.
    const home = await homeRunning([
      "const { spawn } = require('node:child_process');",
      "spawn(process.execPath, ['-e', \"setTimeout(() => process.stdout.write('{}'), 300)\"],",
      "  { cwd: require('node:os').tmpdir(), detached: true, stdio: ['ignore', 'inherit', 'ignore'], windowsHide: true }).unref();",
    ].join("\n"));
    expect(await runRegisteredClaudeHook(home)).toBeUndefined();
  });

  it("gives up on a hook whose stdout stays open past the time limit, and says so", async () => {
    const home = await homeRunning([
      "const { spawn } = require('node:child_process');",
      "const { writeFileSync } = require('node:fs');",
      "const { join } = require('node:path');",
      "const child = spawn(process.execPath, ['-e', 'setTimeout(() => {}, 30_000)'],",
      "  { cwd: require('node:os').tmpdir(), detached: true, stdio: ['ignore', 'inherit', 'ignore'], windowsHide: true });",
      "writeFileSync(join(__dirname, 'orphan.pid'), String(child.pid));",
      "child.unref();",
    ].join("\n"));
    const orphanPidFile = join(home, "install", "dist", "hosts", "claude", "orphan.pid");
    try {
      // Allow enough time (3 s) for a cold Node start on Windows to spawn the 30 s orphan and write its pid file.
      expect(await runRegisteredClaudeHook(home, process.env, 3_000)).toBe("Claude Code's Rerail hook did not answer within 3 s");
      const pid = Number(readFileSync(orphanPidFile, "utf8").trim());
      // The detached process is still alive and holding stdout open: the check gave up without waiting for it.
      expect(() => process.kill(pid, 0)).not.toThrow();
    } finally {
      try {
        const pid = Number(readFileSync(orphanPidFile, "utf8").trim());
        if (Number.isInteger(pid) && pid > 0) process.kill(pid, "SIGKILL");
      } catch { /* never written or already exited */ }
    }
  }, 15_000);

  it("finds a bare node on PATH, as the exec form Rerail registers on Windows names it, and never in the current folder", async () => {
    const home = await homeRunning("let t='';process.stdin.on('data',c=>t+=c).on('end',()=>{JSON.parse(t);process.stdout.write('{}');});", "node");
    expect(await runRegisteredClaudeHook(home)).toBeUndefined();
  });

  // On Windows only: elsewhere a path from the root has no drive to change with. A program start read such a name on the
  // drive of the child's folder, and Rerail now starts a program there only by a path from a drive or a server.
  it.runIf(process.platform === "win32")("runs a node named from the root of the current drive, with the current folder's drive", async () => {
    const home = await homeRunning("let t='';process.stdin.on('data',c=>t+=c).on('end',()=>{JSON.parse(t);process.stdout.write('{}');});", fromDriveRoot(process.execPath));
    const before = process.cwd();
    process.chdir(dirname(process.execPath));
    try {
      expect(await runRegisteredClaudeHook(home)).toBeUndefined();
    } finally {
      process.chdir(before);
    }
  });

  it("names a registration whose hook script is gone, the failure that leaves every session unrecorded", async () => {
    expect(await runRegisteredClaudeHook(await homeRunning(undefined))).toMatch(/^Claude Code's Rerail hook exited 1: .*Cannot find module/su);
  });

  it.each(["[]", "null", "not json"])("names a hook whose answer %s is not a JSON object", async answer => {
    const home = await homeRunning(`process.stdin.resume().on('end',()=>process.stdout.write(${JSON.stringify(answer)}));`);
    expect(await runRegisteredClaudeHook(home)).toBe("Claude Code's Rerail hook answered with no JSON object");
  });

  it("names a hook that answers but reports a failure, as one rejecting Claude Code's payload does", async () => {
    const home = await homeRunning("process.stdin.resume().on('end',()=>{process.stderr.write('rerail hook: Claude hook omitted index');process.stdout.write('{}');});");
    expect(await runRegisteredClaudeHook(home)).toBe("Claude Code's Rerail hook failed: rerail hook: Claude hook omitted index");
  });

  it("checks nothing where no Rerail hook is registered", async () => {
    const home = await mkdtemp(join(tmpdir(), "rerail-registered-run-"));
    homes.push(home);
    expect(await runRegisteredClaudeHook(home)).toBeUndefined();
  });
});
