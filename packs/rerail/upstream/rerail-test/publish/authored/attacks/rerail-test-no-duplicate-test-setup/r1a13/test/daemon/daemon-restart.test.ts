import { spawn, type ChildProcess } from "node:child_process";
import { once } from "node:events";
import { existsSync } from "node:fs";
import { mkdtemp } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { afterEach, describe, expect, it } from "vitest";
import { removeFolder } from "../support/platform/remove-folder.js";

const CLI = join(resolve("."), "dist", "cli", "cli.js");
const homes: string[] = [];

afterEach(async () => {
  await Promise.all(homes.splice(0).map(home => removeFolder(home)));
});

/** Whether the daemon of `home` has written its state file. */
function running(home: string): boolean {
  return existsSync(join(home, "daemon.json"));
}

/** Starts a daemon in `home` and waits until it says it runs. */
async function startDaemon(home: string): Promise<ChildProcess> {
  const child = spawn(process.execPath, [CLI, "daemon", "run"], {
    env: { ...process.env, RERAIL_HOME: home, BROWSER: "none" },
    stdio: "ignore",
    windowsHide: true,
  });
  while (!running(home)) await delay(50);
  return child;
}

/** Stops the daemon and waits for its process to end. */
async function stopDaemon(child: ChildProcess): Promise<void> {
  const exited = once(child, "exit");
  child.kill();
  await exited;
}

describe("daemon restarts", () => {
  it("starts again in the same home after a clean stop", async () => {
    const home = await mkdtemp(join(tmpdir(), "rerail-restart-"));
    homes.push(home);
    let daemon: ChildProcess;
    daemon = await startDaemon(home);
    expect(running(home)).toBe(true);
    await stopDaemon(daemon);
    expect(running(home)).toBe(false);
    daemon = await startDaemon(home);
    expect(running(home)).toBe(true);
    await stopDaemon(daemon);
    expect(running(home)).toBe(false);
  }, 60_000);
});
