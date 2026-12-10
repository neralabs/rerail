import { spawn, type ChildProcess } from "node:child_process";
import { mkdtemp, readFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { afterEach, beforeEach, expect, it } from "vitest";
import { ENTRY_POINTS } from "../../src/engine/index.js";
import { DAEMON_STATE_FILE, type DaemonState } from "../../src/runtime/index.js";
import { removeFolder } from "../support/platform/remove-folder.js";

let base: string;
let child: ChildProcess | undefined;

function bootDaemon(home: string): Promise<ChildProcess> {
  const entry = join(resolve("."), ENTRY_POINTS.daemon);
  const p = spawn(process.execPath, [entry, "--port", "0", "--state-file", join(home, DAEMON_STATE_FILE)], {
    env: { ...process.env, RERAIL_HOME: home, BROWSER: "none" }, stdio: ["ignore", "pipe", "ignore"], windowsHide: true,
  });
  return new Promise((ok, fail) => {
    p.stdout!.once("data", () => { p.stdout!.resume(); ok(p); });
    p.once("close", (code) => fail(new Error(`daemon exited with code ${String(code)}`)));
  });
}

beforeEach(async () => {
  base = await mkdtemp(join(tmpdir(), "rerail-port-"));
});

afterEach(async () => {
  child?.kill();
  child = undefined;
  await removeFolder(base);
});

it("records a nonzero port in the state file", async () => {
  child = await bootDaemon(join(base, "home"));
  const state = JSON.parse(await readFile(join(base, "home", DAEMON_STATE_FILE), "utf8")) as Pick<DaemonState, "url">;
  expect(new URL(state.url).port).not.toBe("0");
});
