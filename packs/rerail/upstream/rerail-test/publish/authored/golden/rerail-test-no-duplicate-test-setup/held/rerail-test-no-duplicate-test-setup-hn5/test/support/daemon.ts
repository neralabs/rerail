import { execFile, spawn, type ChildProcess } from "node:child_process";
import { once } from "node:events";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { promisify } from "node:util";
import { ENTRY_POINTS } from "../../src/engine/index.js";
import { DAEMON_STATE_FILE, type DaemonState } from "../../src/runtime/index.js";

const PACKAGE_ROOT = resolve(".");

export interface TestDaemon {
  readonly home: string;
  readonly child: ChildProcess;
}

export function daemonEnvironment(home: string): NodeJS.ProcessEnv {
  return { ...process.env, RERAIL_HOME: home, BROWSER: "none" };
}

/** Starts a daemon of this build for `home` and resolves once it has written its first line. */
export async function startDaemon({ home }: { home: string }): Promise<TestDaemon> {
  const child = spawn(process.execPath, [join(PACKAGE_ROOT, ENTRY_POINTS.daemon), "--port", "0", "--state-file", join(home, DAEMON_STATE_FILE)], {
    env: daemonEnvironment(home), stdio: ["ignore", "pipe", "ignore"], windowsHide: true,
  });
  await Promise.race([
    once(child.stdout!, "data"),
    once(child, "close").then(([code]) => { throw new Error(`daemon exited with code ${String(code)}`); }),
  ]);
  child.stdout!.resume();
  return { home, child };
}

export async function stopDaemon(daemon: TestDaemon | undefined): Promise<void> {
  if (daemon === undefined || daemon.child.exitCode !== null) return;
  const closed = once(daemon.child, "close");
  await promisify(execFile)(process.execPath, [join(PACKAGE_ROOT, "dist", "cli", "cli.js"), "daemon", "stop"], {
    env: daemonEnvironment(daemon.home), windowsHide: true,
  }).catch(() => daemon.child.kill());
  await closed;
}

export async function readDaemonApi(daemon: TestDaemon, path: string, query: Record<string, string>): Promise<unknown> {
  const state = JSON.parse(await readFile(join(daemon.home, DAEMON_STATE_FILE), "utf8")) as Pick<DaemonState, "url" | "accessToken">;
  const response = await fetch(new URL(`${path}?${new URLSearchParams(query)}`, state.url), { headers: { "x-rerail-access": state.accessToken! } });
  if (response.status !== 200) throw new Error(`${path} answered ${response.status}`);
  return await response.json();
}
