import { createServer, type Server } from "node:http";
import { EventEmitter } from "node:events";
import { existsSync } from "node:fs";
import { staticImports } from "../support/static-imports.js";
import { mkdir, mkdtemp, writeFile } from "node:fs/promises";
import type { AddressInfo } from "node:net";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import type { SpawnOptions } from "node:child_process";
import * as esbuild from "esbuild";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
  DAEMON_STATE_FILE,
  sessionLaunchEnvironment,
  startDaemon,
  type DaemonState,
  type StartedChild,
} from "../../../src/runtime/daemon-control.js";
import { openRerailDatabase, recordCheckout } from "../../../src/engine/index.js";
import { setRepositoryStarted } from "../../../src/runtime/repository-start.js";
import { compileCacheFolder } from "../../../src/runtime/daemon/compile-cache.js";
import { fakeMachine } from "../../support/platform/daemon-machine.js";
import { removeFolder } from "../../support/platform/remove-folder.js";

vi.mock("node:timers/promises", { spy: true });

const REPO_ROOT = resolve(import.meta.dirname, "../../..");

function startHealthServer(pid: number, accessToken: string): Promise<{ server: Server; url: string; port: number }> {
  return new Promise((resolvePromise, reject) => {
    const server = createServer((request, response) => {
      if (request.url === "/healthz" && request.headers["x-rerail-access"] === accessToken) {
        response.writeHead(200, { "content-type": "application/json" });
        response.end(JSON.stringify({
          status: "ok",
          pid,
          version: "0.2.0-test",
          startedAt: Date.now(),
          database: { path: "/nowhere/rerail.sqlite" },
          native: { ok: true, kernelVersion: "1" },
          model: { ready: true, message: "ok" },
        }));
        return;
      }
      response.writeHead(404);
      response.end();
    });
    server.once("error", reject);
    server.listen(0, "127.0.0.1", () => {
      const { port } = server.address() as AddressInfo;
      resolvePromise({ server, port, url: `http://127.0.0.1:${port}/` });
    });
  });
}

function closeServer(server: Server): Promise<void> {
  return new Promise(resolvePromise => server.close(() => resolvePromise()));
}

describe("cold-start daemon launch latency", () => {
  let root = "";
  let home = "";

  beforeEach(async () => {
    root = await mkdtemp(join(tmpdir(), "rerail-cold-start-"));
    home = join(root, "home");
    await mkdir(home, { recursive: true });
  });

  afterEach(async () => {
    vi.restoreAllMocks();
    vi.unstubAllEnvs();
    await removeFolder(root);
  });

  /** The environment `startDaemon` launches a daemon with from `env` on `platform`; the daemon exits at once. */
  async function launchedEnv(env: NodeJS.ProcessEnv, platform: NodeJS.Platform = "linux"): Promise<NodeJS.ProcessEnv> {
    const captured: NodeJS.ProcessEnv[] = [];
    const spawn = (_command: string, _args: readonly string[], options: SpawnOptions): StartedChild => {
      captured.push(options.env ?? {});
      const child = Object.assign(new EventEmitter(), { pid: 4321, unref() {} });
      setImmediate(() => child.emit("exit", 3, null));
      return child;
    };
    const ensureSqlite = async (prefix: string) => ({ prefix, rebuilt: false });
    const machine = fakeMachine(platform, {
      env, spawn,
      spawnDetached: launch => {
        captured.push(launch.env);
        return { pid: 4321, exitCode: () => 3 };
      },
    });
    await expect(startDaemon({ home, packageRoot: "/nowhere/rerail", ensureSqlite }, { dev: true, cwd: root }, machine))
      .rejects.toThrow(/exited with code 3/u);
    return captured.at(-1)!;
  }

  it("enables NODE_COMPILE_CACHE for launched daemons unless configured or disabled", async () => {
    const baseEnv: NodeJS.ProcessEnv = { PATH: process.env.PATH, RERAIL_HOME: home };
    const defaultEnv = await launchedEnv(baseEnv);
    expect(defaultEnv.NODE_COMPILE_CACHE).toBe(compileCacheFolder());

    const sessionEnv = await launchedEnv(sessionLaunchEnvironment(baseEnv));
    expect(sessionEnv.NODE_COMPILE_CACHE).toBe(compileCacheFolder());

    const customEnv = await launchedEnv({ ...baseEnv, NODE_COMPILE_CACHE: "/custom/compile-cache" });
    expect(customEnv.NODE_COMPILE_CACHE).toBe("/custom/compile-cache");

    const disabledEnv = await launchedEnv({ ...baseEnv, NODE_DISABLE_COMPILE_CACHE: "1" });
    expect(disabledEnv.NODE_COMPILE_CACHE).toBeUndefined();

    for (const setting of [{ Node_Compile_Cache: "custom" }, { Node_Disable_Compile_Cache: "1" }]) {
      const windowsEnv = await launchedEnv({ ...baseEnv, ...setting }, "win32");
      expect(windowsEnv).toMatchObject(setting);
      expect(windowsEnv).not.toHaveProperty("NODE_COMPILE_CACHE");
    }
  });

  // Windows' temporary folder is the account's own, and Windows has no uid to pose as another account with.
  it.skipIf(process.platform === "win32")("launches a daemon with no compile cache in a temporary folder another account made first", async () => {
    // This account made both folders, so to the account `other` they are another account's.
    const other = process.getuid!() + 1;
    vi.stubEnv("TMPDIR", root);
    vi.spyOn(process, "getuid").mockReturnValue(other);
    for (const name of ["node-compile-cache", `rerail-${other}`]) await mkdir(join(root, name));
    expect((await launchedEnv({ PATH: process.env.PATH, RERAIL_HOME: home })).NODE_COMPILE_CACHE).toBeUndefined();
  });

  it.each(["new", "already holding the lock"])("polls at short intervals until a daemon answers: %s", async kind => {
    const accessToken = "cold-start-token";
    const pid = process.pid;
    const { server, port, url } = await startHealthServer(pid, accessToken);
    const state: DaemonState = {
      pid,
      host: "127.0.0.1",
      port,
      url,
      version: "0.2.0-test",
      databasePath: join(home, "rerail.sqlite"),
      kernelSocketPath: join(home, "engine.sock"),
      ui: "dev",
      startedAt: Date.now(),
      packageRoot: "/nowhere/rerail",
      accessToken,
    };
    const poll = vi.mocked(sleep);
    try {
      let held = kind !== "new";
      const publish = () => writeFile(join(home, DAEMON_STATE_FILE), JSON.stringify(state));
      poll.mockClear();
      if (held) {
        await mkdir(join(home, "locks"), { recursive: true });
        await writeFile(join(home, "locks", "daemon.json"), JSON.stringify({ pid }));
        poll.mockImplementationOnce(publish);
      }
      const machine = fakeMachine("linux", {
        env: { PATH: process.env.PATH, RERAIL_HOME: home },
        kill: (target, signal) => process.kill(target, signal),
        homeDaemonLockHeld: () => held,
        spawn: () => {
          // First the launcher sees the starting record. Only the next poll can reach the server.
          poll.mockClear().mockImplementationOnce(async () => {
            await mkdir(join(home, "locks"), { recursive: true });
            await writeFile(join(home, "locks", "daemon.json"), JSON.stringify({ pid, starting: true, logOffset: 0 }));
            held = true;
          }).mockImplementationOnce(publish);
          return Object.assign(new EventEmitter(), { pid, unref() {} });
        },
      });
      const ensureSqlite = async (prefix: string) => ({ prefix, rebuilt: false });
      const started = await startDaemon({ home, packageRoot: state.packageRoot, ensureSqlite }, { dev: true, cwd: root }, machine);
      expect(started.started).toBe(kind === "new");
      expect(started.daemon.state.pid).toBe(pid);
      // Neither the initial launch nor the wait for an answer should use the steady 100 ms interval.
      for (const [delay] of poll.mock.calls) expect(delay).toBeLessThan(100);
    } finally {
      poll.mockRestore();
      await closeServer(server);
    }
  });

  it("starts the daemon without loading HTTPS or TLS", async () => {
    const imports = await staticImports("src/daemon/daemon.ts");
    expect(imports.filter(path => ["https", "tls"].includes(path.replace(/^node:/u, "")))).toEqual([]);
  });

  it("keeps fallback start-state and steer-receipt helpers free of zod, semver, and rule-catalog", async () => {
    const startStatePath = join(REPO_ROOT, "src/runtime/daemon/start-state.ts");
    const steerReceiptPath = join(REPO_ROOT, "src/runtime/daemon/steer-receipt-write.ts");
    const offHerePath = join(REPO_ROOT, "src/harness/off-here.ts");
    expect(existsSync(startStatePath)).toBe(true);
    expect(existsSync(steerReceiptPath)).toBe(true);

    const built = await esbuild.build({
      stdin: {
        contents: `
          export { isRerailStarted, workspaceStartState, workspaceNeverStarted } from ${JSON.stringify(startStatePath)};
          export { steerReceiptWrite } from ${JSON.stringify(steerReceiptPath)};
          export { offHereNote } from ${JSON.stringify(offHerePath)};
        `,
        resolveDir: REPO_ROOT,
        loader: "ts",
      },
      bundle: true,
      write: false,
      metafile: true,
      platform: "node",
      format: "esm",
      external: ["better-sqlite3"],
    });
    const inputs = Object.keys(built.metafile.inputs);
    expect(inputs.some(file => file.includes("node_modules/zod"))).toBe(false);
    expect(inputs.some(file => file.includes("node_modules/semver"))).toBe(false);
    expect(inputs.some(file => file.includes("rule-catalog.ts"))).toBe(false);
    expect(inputs.some(file => file.includes("session-store.ts"))).toBe(false);

    // Functional check against a temporary SQLite database.
    const { isRerailStarted } = await import("../../../src/runtime/daemon/start-state.js");
    const { steerReceiptWrite } = await import("../../../src/runtime/daemon/steer-receipt-write.js");
    const dbPath = join(home, "rerail.sqlite");
    const repo = join(root, "repo");
    await mkdir(repo, { recursive: true });
    expect(isRerailStarted(repo, dbPath)).toBe(false);

    const db = openRerailDatabase(dbPath);
    try {
      const { repositoryKey } = recordCheckout(db, repo, "person");
      setRepositoryStarted(db, repositoryKey, true);
    } finally {
      db.$client.close();
    }
    expect(isRerailStarted(repo, dbPath)).toBe(true);

    const write = steerReceiptWrite(dbPath, {
      session: { host: "claude-code", sessionId: "s-receipt", cwd: repo },
      receiptId: "r-1",
      ruleIds: ["rule-a"],
    });
    const writable = openRerailDatabase(dbPath);
    try {
      write(writable);
    } finally {
      writable.$client.close();
    }
    const verify = openRerailDatabase(dbPath, { readonly: true });
    try {
      const row = verify.$client.prepare("SELECT kind, event_id FROM events WHERE session_id = ?").get("s-receipt") as { kind: string; event_id: string } | undefined;
      expect(row).toEqual({ kind: "steering-delivered", event_id: "steering-delivered:r-1" });
    } finally {
      verify.$client.close();
    }
  });
});
