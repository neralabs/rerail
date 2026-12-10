import * as cp from "node:child_process";
import { once } from "node:events";
import { mkdtemp, readFile, realpath } from "node:fs/promises";
import { tmpdir } from "node:os";
import * as path from "node:path";
import { afterAll, beforeAll, describe, expect, it } from "vitest";
import { ENTRY_POINTS } from "../../src/engine/index.js";
import { DAEMON_STATE_FILE, type DaemonState } from "../../src/runtime/index.js";
import { removeFolder } from "../../test/support/platform/remove-folder.js";

const packageRoot = path.resolve(".");

let workspace: string;
let rerailHome: string;
let server: cp.ChildProcess | undefined;

const env = (): NodeJS.ProcessEnv => ({ ...process.env, RERAIL_HOME: rerailHome, BROWSER: "none" });

async function launchServer(): Promise<void> {
  const daemonArgs = [path.join(packageRoot, ENTRY_POINTS.daemon), "--port", "0", "--state-file", path.join(rerailHome, DAEMON_STATE_FILE)];
  const proc = cp.spawn(process.execPath, daemonArgs, { env: env(), stdio: ["ignore", "pipe", "ignore"], windowsHide: true });
  server = proc;
  await Promise.race([
    once(proc.stdout!, "data"),
    once(proc, "close").then(([code]) => { throw new Error(`daemon exited with ${String(code)}`); }),
  ]);
  proc.stdout!.resume();
}

async function haltServer(): Promise<void> {
  if (server === undefined || server.exitCode !== null) return;
  const closed = once(server, "close");
  server.kill();
  await closed;
  server = undefined;
}

async function token(): Promise<string | undefined> {
  const state = JSON.parse(await readFile(path.join(rerailHome, DAEMON_STATE_FILE), "utf8")) as Pick<DaemonState, "accessToken">;
  return state.accessToken;
}

beforeAll(async () => {
  workspace = await realpath(await mkdtemp(path.join(tmpdir(), "rerail-token-")));
  rerailHome = path.join(workspace, "home");
});

afterAll(async () => {
  await haltServer();
  await removeFolder(workspace);
});

describe("daemon restart", () => {
  it("keeps the access token across a restart", async () => {
    await launchServer();
    const first = await token();
    await haltServer();
    await launchServer();
    expect(await token()).toBe(first);
  });
});
