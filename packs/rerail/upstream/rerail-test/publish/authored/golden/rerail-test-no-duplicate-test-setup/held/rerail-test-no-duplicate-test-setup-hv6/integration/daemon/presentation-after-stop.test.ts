import { spawn, type ChildProcess } from "node:child_process";
import { once } from "node:events";
import { mkdtemp, readFile, realpath } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { afterAll, beforeAll, expect, it } from "vitest";
import { ENTRY_POINTS } from "../../src/engine/index.js";
import { DAEMON_STATE_FILE, type DaemonState } from "../../src/runtime/index.js";
import { removeFolder } from "../../test/support/platform/remove-folder.js";

let dir: string;
let stateHome: string;
let proc: ChildProcess;

beforeAll(async () => {
  dir = await realpath(await mkdtemp(join(tmpdir(), "rerail-presentation-")));
  stateHome = join(dir, "home");
  proc = spawn(process.execPath, [join(resolve("."), ENTRY_POINTS.daemon), "--port", "0", "--state-file", join(stateHome, DAEMON_STATE_FILE)], {
    env: { ...process.env, RERAIL_HOME: stateHome, BROWSER: "none" },
    stdio: ["ignore", "pipe", "ignore"],
    windowsHide: true,
  });
  const ready = once(proc.stdout!, "data");
  const died = once(proc, "exit").then(([code]) => Promise.reject(new Error(`daemon died: ${String(code)}`)));
  await Promise.any([ready, died.catch((e) => sleep(10_000).then(() => { throw e; }))]);
  proc.stdout!.resume();
});

afterAll(async () => {
  if (proc.exitCode === null) {
    const closed = once(proc, "close");
    proc.kill();
    await closed;
  }
  await removeFolder(dir);
});

it("serves the presentation with no repository in scope", async () => {
  const state = JSON.parse(await readFile(join(stateHome, DAEMON_STATE_FILE), "utf8")) as Pick<DaemonState, "url" | "accessToken">;
  const response = await fetch(new URL("/api/presentation?host=claude-code", state.url), { headers: { "x-rerail-access": state.accessToken! } });
  expect(response.status).toBe(200);
  const body = (await response.json()) as { scope: unknown };
  expect(body.scope).toBeNull();
});
