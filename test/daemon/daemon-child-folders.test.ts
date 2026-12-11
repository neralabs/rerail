/**
 * A daemon killed outright runs no exit handler, so the folders its `.rerail` children worked in stay behind with copies
 * of the source they read. The next daemon to start in the home removes every one whose owner is gone. Starts this
 * checkout's built daemon (`dist/`), as a launcher does.
 */
import { once } from "node:events";
import { existsSync, mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { setImmediate } from "node:timers/promises";
import { afterEach, describe, expect, it } from "vitest";
import { RR_CHILDREN_FOLDER, TEMP_CHILD_FOLDER_PREFIX } from "../../src/engine/index.js";
import { DAEMON_STATE_FILE, readDaemonState } from "../../src/runtime/index.js";
import { removeFolder } from "../support/platform/remove-folder.js";
import { DEAD_PID, daemonProcess, useDaemon, watchedEnvironment } from "../support/processes/daemon-home.js";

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
    const root = mkdtempSync(join(tmpdir(), "cf-"));
    roots.push(root);
    const home = join(root, "h");
    // The daemon's own temporary folder, where a command with no writable home leaves its children's.
    const temp = join(root, "t");
    const started = Math.round(performance.timeOrigin);
    const killed = childFolder(join(home, RR_CHILDREN_FOLDER), `session-${DEAD_PID}-${started}-a1b2c3`);
    const running = childFolder(join(home, RR_CHILDREN_FOLDER), `run-${process.pid}-${started}-d4e5f6`);
    const killedInTemp = childFolder(temp, `${TEMP_CHILD_FOLDER_PREFIX}run-${DEAD_PID}-${started}-g7h8i9`);
    const daemon = daemonProcess(home, { ...watchedEnvironment(home), TMPDIR: temp, TEMP: temp, TMP: temp }, ["--port", "0"]);
    await useDaemon(
      daemon,
      async () => (await readDaemonState(join(home, DAEMON_STATE_FILE))) !== undefined,
      () => {
        expect(existsSync(killed)).toBe(false);
        expect(existsSync(killedInTemp)).toBe(false);
        expect(existsSync(running)).toBe(true);
      },
      "the daemon's start",
    );
  });

  it("reports the daemon's stderr on exit without waiting for readiness", async () => {
    const home = mkdtempSync(join(tmpdir(), "cf-"));
    roots.push(home);
    const daemon = daemonProcess(home, { ...process.env, RERAIL_HOME: home }, ["--port", "invalid"]);
    const closed = once(daemon, "close");
    const ready = Promise.withResolvers<boolean>();
    let errorMessage: string | undefined;
    const started = useDaemon(daemon, () => ready.promise, () => undefined, "daemon readiness").catch((error: unknown) => {
      errorMessage = error instanceof Error ? error.message : String(error);
    });
    try {
      await closed;
      // Let the close handler settle without releasing readiness or waiting on a timer.
      await setImmediate();
      const withoutTimestamp = errorMessage?.replace(/(\): )\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d\.\d{3}Z /u, "$1");
      expect(withoutTimestamp).toBe("Daemon exited before readiness (1, null): rerail daemon: Invalid port: invalid\n");
    } finally {
      ready.resolve(true);
      await started;
    }
  });
});
