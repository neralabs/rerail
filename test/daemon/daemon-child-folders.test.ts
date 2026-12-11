/**
 * A daemon killed outright runs no exit handler, so the folders its `.rerail` children worked in stay behind with copies
 * of the source they read. The next daemon to start in the home removes every one whose owner is gone. Starts this
 * checkout's built daemon (`dist/`), as a launcher does.
 */
import { once } from "node:events";
import { existsSync, mkdirSync, mkdtempSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { RR_CHILDREN_FOLDER, TEMP_CHILD_FOLDER_PREFIX } from "../../src/engine/index.js";
import { DAEMON_STATE_FILE, readDaemonState } from "../../src/runtime/index.js";
import { removeFolder } from "../support/platform/remove-folder.js";
import { DEAD_PID, daemonProcess, exitMessage, until, watchedEnvironment } from "../support/processes/daemon-home.js";

const roots: string[] = [];

afterEach(async () => {
  await Promise.all(roots.splice(0).map(root => removeFolder(root)));
});

/** A child's folder named `name` in `parent`, holding a run's outputs. */
function childFolder(parent: string, name: string): string {
  const folder = join(parent, name);
  mkdirSync(join(folder, "out"), { recursive: true });
  writeFileSync(join(folder, "out", "outputs.rro"), "the source a run read");
  return folder;
}

describe("a daemon's start", () => {
  it("removes the .rerail child folders a killed Rerail process left in the home and the temporary folder, and keeps a running one's", { timeout: 90_000 }, async () => {
    // Leave room for the daemon's Unix sockets under Vitest's temporary folder.
    const root = realpathSync(mkdtempSync(join(tmpdir(), "cf-")));
    roots.push(root);
    const home = join(root, "h");
    // The daemon's own temporary folder, where a command with no writable home leaves its children's.
    const temp = join(root, "t");
    const started = Math.round(performance.timeOrigin);
    const killed = childFolder(join(home, RR_CHILDREN_FOLDER), `session-${DEAD_PID}-${started}-a1b2c3`);
    const running = childFolder(join(home, RR_CHILDREN_FOLDER), `run-${process.pid}-${started}-d4e5f6`);
    const killedInTemp = childFolder(temp, `${TEMP_CHILD_FOLDER_PREFIX}run-${DEAD_PID}-${started}-g7h8i9`);
    const daemon = daemonProcess(home, { ...watchedEnvironment(home), TMPDIR: temp, TEMP: temp, TMP: temp }, ["--port", "0"]);
    const closed = once(daemon, "close");
    let waiting = true;
    try {
      await Promise.race([
        closed.then(async ([code, signal]) => {
          throw new Error(`Daemon exited before readiness (${code}, ${signal}): ${await exitMessage(daemon)}`);
        }),
        until(async () => !waiting || (await readDaemonState(join(home, DAEMON_STATE_FILE))) !== undefined, 60_000, "the daemon's start"),
      ]);
      expect(existsSync(killed)).toBe(false);
      expect(existsSync(killedInTemp)).toBe(false);
      expect(existsSync(running)).toBe(true);
    } finally {
      waiting = false;
      daemon.kill("SIGKILL");
      await closed;
    }
  });
});
