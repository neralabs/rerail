import { execFile, spawn } from "node:child_process";
import { once } from "node:events";
import { mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { text } from "node:stream/consumers";
import { promisify } from "node:util";
import { afterAll, beforeAll, describe, expect, it } from "vitest";

const CLI = join(resolve("."), "dist", "cli", "cli.js");
const CLAUDE_HOOK = join(resolve("."), "dist", "hosts", "claude", "claude-hook.js");
let home: string;

beforeAll(async () => {
  home = await mkdtemp(join(tmpdir(), "rerail-restart-"));
});

afterAll(async () => {
  await rm(home, { recursive: true, force: true });
});

/** The daemon command in this test's own home. */
async function daemonCommand(verb: "start" | "stop"): Promise<void> {
  const extra = verb === "start" ? ["--dev", "--port", "0"] : [];
  await promisify(execFile)(process.execPath, [CLI, "daemon", verb, ...extra], { env: { ...process.env, RERAIL_HOME: home, BROWSER: "none" } });
}

const startDaemon = (): Promise<void> => daemonCommand("start");
const stopDaemon = (): Promise<void> => daemonCommand("stop");

/** What the Claude Code hook adds to the agent's context for one event. */
async function contextFor(input: Record<string, unknown>): Promise<string> {
  const child = spawn(process.execPath, [CLAUDE_HOOK], { env: { ...process.env, RERAIL_HOME: home }, stdio: ["pipe", "pipe", "ignore"] });
  child.stdin.end(JSON.stringify(input));
  const [stdout] = await Promise.all([text(child.stdout), once(child, "close")]);
  const answer = JSON.parse(stdout) as { hookSpecificOutput?: { additionalContext?: string } };
  return answer.hookSpecificOutput?.additionalContext ?? "";
}

describe("a session across a daemon restart", () => {
  it("opens with the same note before and after the daemon restarts", async () => {
    await startDaemon();
    expect(await contextFor({
      session_id: "restart", cwd: home, hook_event_name: "SessionStart", source: "startup",
    })).toContain("Rerail");
    await stopDaemon();
    await startDaemon();
    expect(await contextFor({
      session_id: "restart", cwd: home, hook_event_name: "SessionStart", source: "startup",
    })).toContain("Rerail");
    await stopDaemon();
  }, 60_000);
});
