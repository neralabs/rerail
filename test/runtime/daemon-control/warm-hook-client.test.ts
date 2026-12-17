import { once } from "node:events";
import { existsSync } from "node:fs";
import { createRequire } from "node:module";
import { mkdir, mkdtemp, writeFile } from "node:fs/promises";
import { createServer, type Server } from "node:http";
import type { AddressInfo } from "node:net";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { build } from "esbuild";
import { afterEach, describe, expect, it, vi } from "vitest";
import { handleClaudeEvent, routeWarmClaudeHook, tryWarmClaudeHook } from "../../../src/hosts/claude/index.js";
import { PACKAGE_ROOT, RERAIL_DATABASE_FILE } from "../../../src/engine/index.js";
import { DAEMON_STATE_FILE } from "../../../src/runtime/daemon-control.js";
import { testEngineEndpoint } from "../../support/platform/engine-endpoint.js";
import { removeFolder } from "../../support/platform/remove-folder.js";

const servers: Server[] = [];
const tempDirs: string[] = [];

afterEach(async () => {
  vi.unstubAllGlobals();
  await Promise.all(servers.splice(0).map(s => new Promise<void>(r => s.close(() => r()))));
  await Promise.all(tempDirs.splice(0).map(d => removeFolder(d)));
});

async function makeTempDir(prefix: string): Promise<string> {
  const dir = await mkdtemp(join(tmpdir(), prefix));
  tempDirs.push(dir);
  return dir;
}

describe("warm hook fast path and lazy session crypto", () => {
  it("bundles warm-hook-client and claude-warm-hook under 80 KB without daemon-control, zod, semver, crypto or worker_threads", async () => {
    const entries = [
      "src/runtime/daemon/warm-hook-client.ts",
      "src/hosts/claude/claude-warm-hook.ts",
    ];
    for (const entry of entries) {
      expect(existsSync(entry), `missing ${entry}`).toBe(true);
      const result = await build({
        entryPoints: [entry],
        bundle: true,
        platform: "node",
        target: "node22",
        format: "esm",
        external: ["better-sqlite3"],
        write: false,
        metafile: true,
        logLevel: "silent",
      });
      const out = Object.values(result.metafile.outputs)[0]!;
      expect(out.bytes, `${entry} bundle size`).toBeLessThan(80_000);
      const inputs = Object.keys(result.metafile.inputs);
      const forbidden = inputs.filter(
        f =>
          f.includes("node_modules/zod")
          || f.includes("node_modules/semver")
          || f === "src/runtime/daemon-control.ts"
          || f === "src/runtime/session-records.ts"
          || f === "src/engine/git.ts"
          || f === "src/engine/git-starter/git-thread.ts"
          || f === "src/engine/storage/windows-acl.ts",
      );
      expect(forbidden, entry).toEqual([]);
      const heavy = new Set(["http", "https", "tls", "crypto", "net", "worker_threads", "child_process", "stream"]);
      expect(out.imports.filter(edge => edge.kind === "import-statement" && heavy.has(edge.path.replace(/^node:/u, ""))), entry).toEqual([]);
    }
  }, 30_000);

  it("forwards a foreground call without hashing a session path for a background mark", async () => {
    const root = await makeTempDir("rerail-foreground-");
    const crypto: typeof import("node:crypto") = createRequire(import.meta.url)("node:crypto");
    const hash = vi.spyOn(crypto, "createHash");
    const ingest = vi.fn(async () => []);
    try {
      await handleClaudeEvent({
        hook_event_name: "PreToolUse", session_id: "foreground", cwd: root,
        tool_name: "Read", tool_use_id: "tu-1", tool_input: { file_path: join(root, "a.ts") },
      }, { ingest, untaken: true }, root);
      expect(ingest).toHaveBeenCalledOnce();
      expect(hash).not.toHaveBeenCalled();
    } finally {
      hash.mockRestore();
    }
  });

  it("posts warm POSIX events only for a running checkout and hands steers to routing", async () => {
    vi.stubGlobal("fetch", vi.fn());

    const work = await makeTempDir("rerail-warm-hook-");
    const home = join(work, "home");
    const workspace = join(work, "repo");
    const storageRoot = join(work, "sessions");
    await mkdir(home, { recursive: true });
    await mkdir(workspace, { recursive: true });

    const seen: string[] = [];
    let repoState = "started";
    let healthPid = process.pid;
    let eventDeliveries: unknown[] = [];

    const httpSrv = createServer((req, res) => {
      const path = (req.url ?? "").split("?")[0]!;
      seen.push(path);
      if (path === "/api/presentation") {
        res.writeHead(200, { "content-type": "application/json" });
        res.end(JSON.stringify({ presence: "compact", repositoryState: repoState }));
        return;
      }
      if (path === "/healthz") {
        res.writeHead(200, { "content-type": "application/json" });
        res.end(JSON.stringify({ status: "ok", pid: healthPid }));
        return;
      }
      res.writeHead(404);
      res.end();
    });
    servers.push(httpSrv);
    await once(httpSrv.listen(0, "127.0.0.1"), "listening");
    const port = (httpSrv.address() as AddressInfo).port;

    const socketPath = testEngineEndpoint(work);
    const engineSrv = createServer((req, res) => {
      const chunks: Buffer[] = [];
      req.on("data", (c: Buffer) => chunks.push(c));
      req.on("end", () => {
        seen.push(req.url ?? "");
        const parsed = JSON.parse(Buffer.concat(chunks).toString("utf8")) as { event: { eventId: string } };
        res.writeHead(200, { "content-type": "application/json" });
        res.end(JSON.stringify({
          eventId: parsed.event.eventId,
          deliveries: eventDeliveries,
          dashboard: `http://127.0.0.1:${port}/`,
        }));
      });
    });
    servers.push(engineSrv);
    await once(engineSrv.listen(socketPath), "listening");

    const writeState = async (overrides: Record<string, unknown> = {}) => {
      await writeFile(join(home, DAEMON_STATE_FILE), JSON.stringify({
        pid: process.pid,
        host: "127.0.0.1",
        port,
        url: `http://127.0.0.1:${port}/`,
        version: "0.2.6",
        databasePath: join(home, RERAIL_DATABASE_FILE),
        kernelSocketPath: socketPath,
        ui: "bundled",
        startedAt: Date.now() - 1_000,
        packageRoot: PACKAGE_ROOT,
        accessToken: "tok-warm-1",
        ...overrides,
      }));
    };

    const env: NodeJS.ProcessEnv = {
      RERAIL_HOME: home,
      RERAIL_STORAGE_ROOT: storageRoot,
      CLAUDE_PROJECT_DIR: workspace,
    };
    const readInput = {
      hook_event_name: "PreToolUse",
      session_id: "sess-1",
      cwd: workspace,
      tool_name: "Read",
      tool_use_id: "tu-1",
      tool_input: { file_path: join(workspace, "a.ts") },
    };

    // 1. Happy warm path: /api/presentation + /healthz in parallel -> /events -> {}
    await writeState();
    seen.length = 0;
    const ok = await tryWarmClaudeHook(readInput, { env, platform: "linux", packageRoot: PACKAGE_ROOT });
    expect(ok).toEqual({ status: "handled", output: {} });
    expect([...seen].sort()).toEqual(["/api/presentation", "/events", "/healthz"]);
    expect(seen[2]).toBe("/events");

    // 2. Stopped checkout: stops before /events (zero /events sent).
    repoState = "stopped";
    seen.length = 0;
    const stopped = await tryWarmClaudeHook(readInput, { env, platform: "linux", packageRoot: PACKAGE_ROOT });
    expect(stopped).toEqual({ status: "handled", output: {} });
    expect(seen).not.toContain("/events");
    repoState = "started";

    // 3. Wrong pid from /healthz: falls back BEFORE sending /events.
    healthPid = process.pid + 99999;
    seen.length = 0;
    const wrongPid = await tryWarmClaudeHook(readInput, { env, platform: "linux", packageRoot: PACKAGE_ROOT });
    expect(wrongPid).toEqual({ status: "fallback" });
    expect(seen).not.toContain("/events");
    healthPid = process.pid;

    // 4. Wrong packageRoot: falls back BEFORE /events.
    await writeState({ packageRoot: resolve(work, "other-pkg") });
    seen.length = 0;
    expect(await tryWarmClaudeHook(readInput, { env, platform: "linux", packageRoot: PACKAGE_ROOT })).toEqual({ status: "fallback" });
    expect(seen).toEqual([]);

    // 5. Pre-proof daemon version (< 0.1.5): falls back.
    await writeState({ version: "0.1.4" });
    expect(await tryWarmClaudeHook(readInput, { env, platform: "linux", packageRoot: PACKAGE_ROOT })).toEqual({ status: "fallback" });

    // 6. Windows platform: ALWAYS falls back so Windows pipe proofs stay per-connection.
    await writeState();
    expect(await tryWarmClaudeHook(readInput, { env, platform: "win32", packageRoot: PACKAGE_ROOT })).toEqual({ status: "fallback" });

    // 7. HTTPS daemon: falls back to PinnedDaemonAgent.
    await writeState({ url: `https://127.0.0.1:${port}/`, tlsFingerprint256: "AA:BB" });
    expect(await tryWarmClaudeHook(readInput, { env, platform: "linux", packageRoot: PACKAGE_ROOT })).toEqual({ status: "fallback" });

    // 8. Steer delivery returned: hands deliveries + facts to routing without dropping or resending.
    await writeState();
    eventDeliveries = [{
      sessionId: "sess-1",
      requested: "steer",
      mechanism: "additional-context",
      content: "fix it",
      ruleIds: ["r-1"],
      rules: [{ id: "r-1", state: "steered" }],
    }];
    seen.length = 0;
    const steered = await tryWarmClaudeHook(readInput, { env, platform: "linux", packageRoot: PACKAGE_ROOT });
    if (steered.status !== "needs-routing") throw new Error(`Expected routing, got ${steered.status}`);
    expect(steered.deliveries).toEqual(eventDeliveries);
    expect(steered.facts).toEqual({ dashboard: `http://127.0.0.1:${port}/` });
    expect(await routeWarmClaudeHook(readInput, steered)).toMatchObject({
      hookSpecificOutput: { hookEventName: "PreToolUse", additionalContext: "fix it" },
    });
    expect([...seen].sort()).toEqual(["/api/presentation", "/events", "/healthz"]);
    expect(seen[2]).toBe("/events");
    eventDeliveries = [];

    // 9. Pending directory present: hands to routing so held steers are drained.
    await mkdir(join(storageRoot, "claude-code-pending"), { recursive: true });
    const withPending = await tryWarmClaudeHook(readInput, { env, platform: "linux", packageRoot: PACKAGE_ROOT });
    expect(withPending.status).toBe("needs-routing");
  }, 30_000);
});
