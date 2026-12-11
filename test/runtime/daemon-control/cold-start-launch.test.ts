import { createServer, type Server } from "node:http";
import { EventEmitter } from "node:events";
import { existsSync, readFileSync } from "node:fs";
import { mkdir, mkdtemp, writeFile } from "node:fs/promises";
import type { AddressInfo } from "node:net";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import type { SpawnOptions } from "node:child_process";
import * as esbuild from "esbuild";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
  DAEMON_STATE_FILE,
  sessionLaunchEnvironment,
  startDaemon,
  type DaemonState,
  type StartedChild,
} from "../../../src/runtime/daemon-control.js";
import { openRerailDatabase, recordCheckout } from "../../../src/engine/index.js";
import { setRepositoryStarted } from "../../../src/runtime/repository-start.js";
import { fakeMachine } from "../../support/platform/daemon-machine.js";
import { removeFolder } from "../../support/platform/remove-folder.js";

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
    await removeFolder(root);
  });

  it("enables NODE_COMPILE_CACHE for launched daemons unless configured or disabled", async () => {
    const captured: NodeJS.ProcessEnv[] = [];
    const spawn = (_command: string, _args: readonly string[], options: SpawnOptions): StartedChild => {
      captured.push(options.env ?? {});
      const child = Object.assign(new EventEmitter(), { pid: 4321, unref() {} });
      setImmediate(() => child.emit("exit", 3, null));
      return child;
    };
    const ensureSqlite = async (prefix: string) => ({ prefix, rebuilt: false });

    const attempt = async (env: NodeJS.ProcessEnv): Promise<NodeJS.ProcessEnv> => {
      const machine = fakeMachine("linux", { env, spawn });
      await expect(startDaemon({ home, packageRoot: "/nowhere/rerail", ensureSqlite }, { dev: true, cwd: root }, machine))
        .rejects.toThrow(/exited with code 3/u);
      return captured.at(-1)!;
    };

    const baseEnv: NodeJS.ProcessEnv = { PATH: process.env.PATH, RERAIL_HOME: home };
    const defaultEnv = await attempt(baseEnv);
    expect(defaultEnv.NODE_COMPILE_CACHE).toBe(join(tmpdir(), "node-compile-cache"));

    const sessionEnv = await attempt(sessionLaunchEnvironment(baseEnv));
    expect(sessionEnv.NODE_COMPILE_CACHE).toBe(join(tmpdir(), "node-compile-cache"));

    const customEnv = await attempt({ ...baseEnv, NODE_COMPILE_CACHE: "/custom/compile-cache" });
    expect(customEnv.NODE_COMPILE_CACHE).toBe("/custom/compile-cache");

    const disabledEnv = await attempt({ ...baseEnv, NODE_DISABLE_COMPILE_CACHE: "1" });
    expect(disabledEnv.NODE_COMPILE_CACHE).toBeUndefined();
  });

  it("detects a newly started daemon without waiting a full 100 ms poll interval", async () => {
    const accessToken = "cold-start-token";
    const daemonPid = process.pid;
    const { server, port, url } = await startHealthServer(daemonPid, accessToken);
    const stateFile = join(home, DAEMON_STATE_FILE);
    const state: DaemonState = {
      pid: daemonPid,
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

    try {
      let holdLock = false;
      const spawn = (): StartedChild => {
        const child = Object.assign(new EventEmitter(), { pid: daemonPid, unref() {} });
        setTimeout(() => {
          holdLock = true;
          void mkdir(join(home, "locks"), { recursive: true })
            .then(() => writeFile(join(home, "locks", "daemon.json"), JSON.stringify({ pid: daemonPid, starting: true, logOffset: 0 })));
        }, 8);
        setTimeout(() => {
          void writeFile(stateFile, JSON.stringify(state));
        }, 24);
        return child;
      };
      const machine = fakeMachine("linux", {
        env: { PATH: process.env.PATH, RERAIL_HOME: home },
        kill: (pid, signal) => process.kill(pid, signal),
        homeDaemonLockHeld: () => holdLock,
        spawn,
      });
      const ensureSqlite = async (prefix: string) => ({ prefix, rebuilt: false });

      const t0 = performance.now();
      const started = await startDaemon({ home, packageRoot: "/nowhere/rerail", ensureSqlite }, { dev: true, cwd: root }, machine);
      const elapsed = performance.now() - t0;

      expect(started.started).toBe(true);
      expect(started.daemon.state.pid).toBe(daemonPid);
      // On main, readyDaemon sleeps a flat 100 ms (>= 100 ms even when the daemon answers at 24 ms).
      expect(elapsed).toBeLessThan(80);
    } finally {
      await closeServer(server);
    }
  });

  it("polls answeredOrExited promptly after a launched daemon transitions through coming-up", async () => {
    const accessToken = "cold-start-token-2";
    const daemonPid = process.pid;
    const { server, port, url } = await startHealthServer(daemonPid, accessToken);
    const stateFile = join(home, DAEMON_STATE_FILE);
    const state: DaemonState = {
      pid: daemonPid,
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

    try {
      let holdLock = false;
      const spawn = (): StartedChild => {
        const child = Object.assign(new EventEmitter(), { pid: daemonPid, unref() {} });
        setTimeout(() => {
          holdLock = true;
          void mkdir(join(home, "locks"), { recursive: true })
            .then(() => writeFile(join(home, "locks", "daemon.json"), JSON.stringify({ pid: daemonPid, starting: true, logOffset: 0 })));
        }, 5);
        // State file arrives just after 105 ms: main's answeredOrExited sleeps a second full 100 ms (>= 200 ms).
        setTimeout(() => {
          void writeFile(stateFile, JSON.stringify(state));
        }, 115);
        return child;
      };
      const machine = fakeMachine("linux", {
        env: { PATH: process.env.PATH, RERAIL_HOME: home },
        kill: (pid, signal) => process.kill(pid, signal),
        homeDaemonLockHeld: () => holdLock,
        spawn,
      });
      const ensureSqlite = async (prefix: string) => ({ prefix, rebuilt: false });

      const t0 = performance.now();
      const started = await startDaemon({ home, packageRoot: "/nowhere/rerail", ensureSqlite }, { dev: true, cwd: root }, machine);
      const elapsed = performance.now() - t0;

      expect(started.started).toBe(true);
      expect(started.daemon.state.pid).toBe(daemonPid);
      expect(elapsed).toBeLessThan(165);
    } finally {
      await closeServer(server);
    }
  });

  it("defers node:https and node:tls out of daemon top-level ESM imports", () => {
    const source = readFileSync(join(REPO_ROOT, "src/daemon/daemon.ts"), "utf8");
    expect(source).not.toMatch(/^import\s+(?!type\b)[^\n]*from\s+["']node:https["']/mu);
    expect(source).not.toMatch(/^import\s+(?!type\b)[^\n]*from\s+["']node:tls["']/mu);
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
