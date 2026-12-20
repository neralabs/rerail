import { once } from "node:events";
import { existsSync } from "node:fs";
import { createRequire } from "node:module";
import { mkdir, mkdtemp, writeFile } from "node:fs/promises";
import { createServer, type Server } from "node:http";
import { tmpdir } from "node:os";
import { join } from "node:path";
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

async function warmDaemon({ repositoryState = "started", healthPid = process.pid, deliveries = [] }: {
  repositoryState?: "started" | "stopped";
  healthPid?: number;
  deliveries?: readonly unknown[];
} = {}) {
  vi.stubGlobal("fetch", vi.fn());
  const work = await makeTempDir("rerail-warm-hook-");
  const home = join(work, "home");
  const workspace = join(work, "repo");
  const storageRoot = join(work, "sessions");
  await mkdir(home);
  await mkdir(workspace);
  const seen: string[] = [];
  const http = createServer((req, res) => {
    const path = (req.url ?? "").split("?")[0]!;
    seen.push(path);
    res.setHeader("content-type", "application/json");
    if (path === "/api/presentation") res.end(JSON.stringify({ presence: "compact", repositoryState }));
    else if (path === "/healthz") res.end(JSON.stringify({ status: "ok", pid: healthPid }));
    else res.writeHead(404).end();
  });
  servers.push(http);
  await once(http.listen(0, "127.0.0.1"), "listening");
  const address = http.address();
  if (!address || typeof address === "string") throw new Error("Missing daemon address");
  const { port } = address;
  const dashboard = `http://127.0.0.1:${port}/`;
  const socketPath = testEngineEndpoint(work);
  const engine = createServer((req, res) => {
    seen.push(req.url ?? "");
    const chunks: Buffer[] = [];
    req.on("data", (chunk: Buffer) => chunks.push(chunk));
    req.on("end", () => {
      const { event } = JSON.parse(Buffer.concat(chunks).toString("utf8"));
      res.writeHead(200, { "content-type": "application/json" });
      res.end(JSON.stringify({ eventId: event.eventId, deliveries, dashboard }));
    });
  });
  servers.push(engine);
  await once(engine.listen(socketPath), "listening");

  const env = { RERAIL_HOME: home, RERAIL_STORAGE_ROOT: storageRoot, CLAUDE_PROJECT_DIR: workspace };
  const input = {
    hook_event_name: "PreToolUse", session_id: "sess-1", cwd: workspace,
    tool_name: "Read", tool_use_id: "tu-1", tool_input: { file_path: join(workspace, "a.ts") },
  };
  async function send(overrides: Record<string, unknown> = {}, platform: NodeJS.Platform = "linux") {
    await writeFile(join(home, DAEMON_STATE_FILE), JSON.stringify({
      pid: process.pid, host: "127.0.0.1", port, version: "0.2.6",
      url: overrides.tlsFingerprint256 ? dashboard.replace("http:", "https:") : dashboard,
      databasePath: join(home, RERAIL_DATABASE_FILE), kernelSocketPath: socketPath, ui: "bundled",
      startedAt: Date.now() - 1_000, packageRoot: PACKAGE_ROOT, accessToken: "tok-warm-1", ...overrides,
    }));
    return await tryWarmClaudeHook(input, { env, platform, packageRoot: PACKAGE_ROOT });
  }
  return { send, seen, input, dashboard, storageRoot };
}

describe("warm hook fast path and lazy session crypto", () => {
  it("bundles warm-hook-client and claude-warm-hook without daemon-control, zod, semver, crypto or worker_threads", async () => {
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

  it("posts one event after verifying a running checkout", async () => {
    const { send, seen } = await warmDaemon();
    expect(await send()).toEqual({ status: "handled", output: {} });
    expect([...seen].sort()).toEqual(["/api/presentation", "/events", "/healthz"]);
    expect(seen[2]).toBe("/events");
  });

  it("answers a stopped checkout without posting an event", async () => {
    const { send, seen } = await warmDaemon({ repositoryState: "stopped" });
    expect(await send()).toEqual({ status: "handled", output: {} });
    expect(seen.sort()).toEqual(["/api/presentation", "/healthz"]);
  });

  it("falls back before posting when health reports a different pid", async () => {
    const { send, seen } = await warmDaemon({ healthPid: process.pid + 1 });
    expect(await send()).toEqual({ status: "fallback" });
    expect(seen.sort()).toEqual(["/api/presentation", "/healthz"]);
  });

  it.each([
    { reason: "another package root", state: { packageRoot: join(PACKAGE_ROOT, "other-pkg") }, platform: "linux" },
    { reason: "a version before engine proof", state: { version: "0.1.4" }, platform: "linux" },
    { reason: "Windows pipe proof", state: {}, platform: "win32" },
    { reason: "pinned HTTPS", state: { tlsFingerprint256: "AA:BB" }, platform: "linux" },
  ] as const)("falls back without contacting the daemon for $reason", async ({ state, platform }) => {
    const { send, seen } = await warmDaemon();
    expect(await send(state, platform)).toEqual({ status: "fallback" });
    expect(seen).toEqual([]);
  });

  it("routes a steer with the daemon's facts without posting again", async () => {
    const deliveries = [{
      sessionId: "sess-1", requested: "steer", mechanism: "additional-context", content: "fix it",
      ruleIds: ["r-1"], rules: [{ id: "r-1", state: "steered" }],
    }];
    const { send, seen, input, dashboard } = await warmDaemon({ deliveries });
    const steered = await send();
    if (steered.status !== "needs-routing") throw new Error(`Expected routing, got ${steered.status}`);
    expect(steered.deliveries).toEqual(deliveries);
    expect(steered.facts).toEqual({ dashboard });
    expect(await routeWarmClaudeHook(input, steered)).toMatchObject({
      hookSpecificOutput: { hookEventName: "PreToolUse", additionalContext: "fix it" },
    });
    expect([...seen].sort()).toEqual(["/api/presentation", "/events", "/healthz"]);
    expect(seen[2]).toBe("/events");
  });

  it("routes pending steers even when the event delivers none", async () => {
    const { send, storageRoot } = await warmDaemon();
    await mkdir(join(storageRoot, "claude-code-pending"), { recursive: true });
    expect((await send()).status).toBe("needs-routing");
  });
});
