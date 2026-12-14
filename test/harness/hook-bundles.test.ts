import { spawn } from "node:child_process";
import { createHmac } from "node:crypto";
import { createServer } from "node:http";
import { mkdtemp, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { basename, join } from "node:path";
import { build, type Metafile } from "esbuild";
import { describe, expect, it } from "vitest";
import { scriptBundleOptions } from "../support/build/script-bundle.js";
import { linesRewrittenForOlderNode } from "../support/platform/older-node.js";
import { removeFolder } from "../support/platform/remove-folder.js";

/**
 * Maximum total bytes of each hook entry's static import graph (entry plus all statically imported chunks).
 * Server runtime, rule engine, Drizzle/SQLite, and unused Zod locales must stay out of the startup graph
 * so spawning a hook process does not parse megabytes of unused code.
 */
const MAX_HOOK_STATIC_BYTES = 150_000;

/** Walks static `import-statement` edges from `entryKey` in an esbuild metafile. */
function staticOutputKeys(metafile: Metafile, entryKey: string): string[] {
  const seen = new Set<string>();
  const queue = [entryKey];
  while (queue.length > 0) {
    const key = queue.shift()!;
    if (seen.has(key)) continue;
    seen.add(key);
    const output = metafile.outputs[key];
    if (output === undefined) continue;
    for (const imp of output.imports) {
      if (imp.kind === "import-statement" && !imp.external) queue.push(imp.path);
    }
  }
  return [...seen];
}

/**
 * Once the Node set-up recorded is gone, the hooks fall back to `node` on PATH: Codex's and Cursor's through their shell
 * command, Claude Code's through `sh` or, on Windows, the hook launcher. On a Node older than Rerail needs, each hook
 * then says so on stderr and answers `{}` (`serveHook`), but only once its bundle has parsed: a bundle holding syntax
 * that Node lacks stops on a SyntaxError first, which an agent shows as a failed hook.
 */
describe("the hook bundles", () => {
  it.each([
    { script: "build:claude", entry: "src/hosts/claude/claude-hook.ts" },
    { script: "build:codex", entry: "src/hosts/codex/codex-hook.ts" },
    { script: "build:cursor", entry: "src/hosts/cursor/cursor-hook.ts" },
  ])("hold nothing an older Node cannot parse: $entry", async ({ script, entry }) => {
    expect(await linesRewrittenForOlderNode(await scriptBundleOptions(script, entry, "."))).toEqual([]);
  }, 60_000);

  it.each([
    { script: "build:claude", entry: "src/hosts/claude/claude-hook.ts", file: "claude-hook.js" },
    { script: "build:codex", entry: "src/hosts/codex/codex-hook.ts", file: "codex-hook.js" },
    { script: "build:cursor", entry: "src/hosts/cursor/cursor-hook.ts", file: "cursor-hook.js" },
  ])("keep server runtime, SQLite, and Zod locales out of the hook startup graph: $entry", async ({ script, entry, file }) => {
    const options = await scriptBundleOptions(script, entry, ".");
    const result = await build({ ...options, write: false, metafile: true, logLevel: "silent" });
    const metaKey = Object.keys(result.metafile.outputs).find(key => basename(key) === file);
    expect(metaKey).toBeDefined();
    const staticKeys = staticOutputKeys(result.metafile, metaKey!);
    const totalBytes = staticKeys.reduce((sum, key) => sum + (result.metafile.outputs[key]?.bytes ?? 0), 0);
    expect(totalBytes).toBeLessThanOrEqual(MAX_HOOK_STATIC_BYTES);
    const staticInputs = staticKeys.flatMap(key => Object.keys(result.metafile.outputs[key]?.inputs ?? {}));
    for (const forbidden of [
      "src/runtime/runtime.ts",
      "src/runtime/engine-service.ts",
      "src/engine/code-rule/code-rule-bridge.ts",
      "src/engine/code-rule/code-rule-enforcer.ts",
      "src/engine/storage/database.ts",
      "node_modules/drizzle-orm/",
      "node_modules/zod/",
      "node_modules/semver/",
      "src/engine/git.ts",
      "src/engine/git-starter/",
      "src/runtime/sqlite-repair.ts",
      "src/engine/storage/windows-acl.ts",
      "src/engine/storage/hook-records/untaken-events.ts",
      "src/engine/secret-scrub.ts",
    ]) {
      expect(staticInputs.some(input => input.includes(forbidden)), `static graph should exclude ${forbidden}`).toBe(false);
    }
  }, 60_000);

  it("probe and read a loopback daemon over one keep-alive connection without cold-loading undici or cold builtins", async () => {
    const root = await mkdtemp(join(tmpdir(), "rerail-no-undici-"));
    let connections = 0;
    const server = createServer((req, res) => {
      if (req.url === "/healthz") {
        res.setHeader("content-type", "application/json");
        res.end(JSON.stringify({ status: "ok", pid: process.pid }));
        return;
      }
      if (req.url?.startsWith("/api/presentation")) {
        res.setHeader("content-type", "application/json");
        res.end(JSON.stringify({ repositoryState: "started", presence: "compact" }));
        return;
      }
      res.statusCode = 404;
      res.end();
    });
    server.on("connection", () => { connections += 1; });
    try {
      await new Promise<void>(resolve => server.listen(0, "127.0.0.1", resolve));
      const address = server.address();
      if (address === null || typeof address === "string") throw new Error("unexpected server address");
      const url = `http://127.0.0.1:${address.port}`;
      const home = join(root, "home");
      const probeEntry = join(root, "probe.ts");
      const probeOut = join(root, "probe.mjs");
      await writeFile(join(root, "package.json"), "{}\n");
      await writeFile(
        probeEntry,
        [
          `import { mkdirSync, writeFileSync } from "node:fs";`,
          `import { join } from "node:path";`,
          `import { probeDaemon, withDaemonHttpAgent } from ${JSON.stringify(join(process.cwd(), "src/runtime/daemon/daemon-read.ts"))};`,
          `import { readRepositoryState } from ${JSON.stringify(join(process.cwd(), "src/presentation/session-presentation.ts"))};`,
          `mkdirSync(${JSON.stringify(home)}, { recursive: true });`,
          `const state = {`,
          `  pid: process.pid, host: "127.0.0.1", port: ${address.port}, url: ${JSON.stringify(url)},`,
          `  version: "0.2.7", databasePath: join(${JSON.stringify(home)}, "rerail.sqlite"),`,
          `  kernelSocketPath: join(${JSON.stringify(home)}, "engine.sock"),`,
          `  ui: "bundled", startedAt: Date.now() - 1000, packageRoot: ${JSON.stringify(root)},`,
          `};`,
          `writeFileSync(join(${JSON.stringify(home)}, "daemon.json"), JSON.stringify(state));`,
          `const { repoState, probe } = await withDaemonHttpAgent(async () => ({`,
          `  repoState: await readRepositoryState(${JSON.stringify(root)}, "claude-code"),`,
          `  probe: await probeDaemon(state),`,
          `}));`,
          `const loaded = (process as unknown as { moduleLoadList: string[] }).moduleLoadList;`,
          `const forbiddenLoaded = loaded.filter(m => m.includes("undici") || m.endsWith(" http") || m.endsWith(" https") || m.endsWith(" tls") || m.endsWith(" worker_threads"));`,
          `process.stdout.write(JSON.stringify({ probeStatus: probe.status, repoState, forbiddenLoaded }));`,
        ].join("\n"),
      );
      await build({
        entryPoints: [probeEntry],
        outfile: probeOut,
        bundle: true,
        platform: "node",
        format: "esm",
        external: ["better-sqlite3"],
        logLevel: "silent",
      });
      const result = await new Promise<{ code: number | null; stdout: string; stderr: string }>((resolve, reject) => {
        const child = spawn(process.execPath, [probeOut], {
          env: { ...process.env, RERAIL_HOME: home },
          stdio: ["ignore", "pipe", "pipe"],
        });
        let stdout = "";
        let stderr = "";
        child.stdout.on("data", chunk => { stdout += String(chunk); });
        child.stderr.on("data", chunk => { stderr += String(chunk); });
        child.on("error", reject);
        child.on("close", code => resolve({ code, stdout, stderr }));
      });
      expect(result.code, result.stderr).toBe(0);
      const parsed = JSON.parse(result.stdout) as { probeStatus: string; repoState: string | null; forbiddenLoaded: string[] };
      expect(parsed.probeStatus).toBe("ok");
      expect(parsed.repoState).toBe("started");
      expect(parsed.forbiddenLoaded).toEqual([]);
      expect(connections).toBe(1);
    } finally {
      await new Promise<void>(resolve => server.close(() => resolve()));
      await removeFolder(root);
    }
  }, 60_000);

  it("posts engine events, steer receipts, and capability proofs over Unix sockets without loading node:http", async () => {
    const root = await mkdtemp(join(tmpdir(), "rerail-net-engine-"));
    const socketPath = process.platform === "win32"
      ? String.raw`\\.\pipe\rerail-net-engine-${process.pid}-${Date.now()}`
      : join(root, "e.sock");
    const token = "engine-net-token";
    let eventConnections = 0;
    const seenPaths: string[] = [];
    const server = createServer((req, res) => {
      seenPaths.push(req.url ?? "");
      if (req.url === "/proof") {
        const challenge = String(req.headers["x-rerail-challenge"] ?? "");
        const proof = createHmac("sha256", token).update(`rerail-engine-proof\n${challenge}`).digest("hex");
        res.setHeader("content-type", "application/json");
        res.end(JSON.stringify({ proof }));
        return;
      }
      if (req.url === "/events") {
        let body = "";
        req.on("data", chunk => { body += String(chunk); });
        req.on("end", () => {
          const parsed = JSON.parse(body) as { event: { eventId: string } };
          res.setHeader("content-type", "application/json");
          res.end(JSON.stringify({ eventId: parsed.event.eventId, deliveries: [] }));
        });
        return;
      }
      if (req.url === "/receipts") {
        req.resume();
        req.on("end", () => {
          res.setHeader("content-type", "application/json");
          res.end("{}");
        });
        return;
      }
      res.statusCode = 404;
      res.end();
    });
    server.on("connection", () => { eventConnections += 1; });
    try {
      await new Promise<void>(resolve => server.listen(socketPath, resolve));
      const probeEntry = join(root, "engine-probe.ts");
      const probeOut = join(root, "engine-probe.mjs");
      await writeFile(join(root, "package.json"), "{}\n");
      await writeFile(
        probeEntry,
        [
          `import { engineLink } from ${JSON.stringify(join(process.cwd(), "src/runtime/daemon/engine-client.ts"))};`,
          `import { engineCapabilityProof } from ${JSON.stringify(join(process.cwd(), "src/runtime/daemon/engine-proof.ts"))};`,
          `const endpoint = { socketPath: ${JSON.stringify(socketPath)}, accessToken: ${JSON.stringify(token)} };`,
          `const proof = await engineCapabilityProof(endpoint.socketPath, endpoint.accessToken, 5_000);`,
          `const link = engineLink(endpoint);`,
          `const answer = await link.ingest({ kind: "session-end", eventId: "ev-1", sessionId: "s-1" });`,
          `const receiptOk = await link.handReceipt({ session: { host: "claude-code", sessionId: "s-1", cwd: ${JSON.stringify(root)} }, receiptId: "del-1", ruleIds: ["r-1"] }, undefined);`,
          `const loaded = (process as unknown as { moduleLoadList: string[] }).moduleLoadList;`,
          `const forbiddenLoaded = loaded.filter(m => m.includes("undici") || m.endsWith(" http") || m.endsWith(" https") || m.endsWith(" tls") || m.endsWith(" worker_threads"));`,
          `process.stdout.write(JSON.stringify({ proof, eventId: answer.eventId, receiptOk, forbiddenLoaded }));`,
        ].join("\n"),
      );
      await build({
        entryPoints: [probeEntry],
        outfile: probeOut,
        bundle: true,
        platform: "node",
        format: "esm",
        external: ["better-sqlite3"],
        logLevel: "silent",
      });
      const result = await new Promise<{ code: number | null; stdout: string; stderr: string }>((resolve, reject) => {
        const child = spawn(process.execPath, [probeOut], {
          env: process.env,
          stdio: ["ignore", "pipe", "pipe"],
        });
        let stdout = "";
        let stderr = "";
        child.stdout.on("data", chunk => { stdout += String(chunk); });
        child.stderr.on("data", chunk => { stderr += String(chunk); });
        child.on("error", reject);
        child.on("close", code => resolve({ code, stdout, stderr }));
      });
      expect(result.code, result.stderr).toBe(0);
      const parsed = JSON.parse(result.stdout) as { proof: string; eventId: string; receiptOk: boolean; forbiddenLoaded: string[] };
      expect(parsed.proof).toBe("proved");
      expect(parsed.eventId).toBe("ev-1");
      expect(parsed.receiptOk).toBe(true);
      expect(parsed.forbiddenLoaded).toEqual([]);
      // One connection for proof, one keep-alive connection shared by /events and /receipts.
      expect(eventConnections).toBe(2);
      expect(seenPaths).toEqual(["/proof", "/events", "/receipts"]);
    } finally {
      await new Promise<void>(resolve => server.close(() => resolve()));
      await removeFolder(root);
    }
  }, 60_000);

  it("reads daemon.json once across start-state, untaken, and endpoint checks within one hook invocation", async () => {
    const root = await mkdtemp(join(tmpdir(), "rerail-daemon-cache-"));
    const server = createServer((req, res) => {
      res.setHeader("content-type", "application/json");
      if (req.url === "/healthz") {
        res.end(JSON.stringify({ status: "ok", pid: process.pid }));
        return;
      }
      if (req.url?.startsWith("/api/presentation")) {
        res.end(JSON.stringify({ repositoryState: "started", presence: "compact" }));
        return;
      }
      res.statusCode = 404;
      res.end();
    });
    try {
      await new Promise<void>(resolve => server.listen(0, "127.0.0.1", resolve));
      const address = server.address();
      if (address === null || typeof address === "string") throw new Error("unexpected server address");
      const url = `http://127.0.0.1:${address.port}`;
      const home = join(root, "home");
      const probeEntry = join(root, "cache-probe.ts");
      const fsWrap = join(root, "fs-wrap.mjs");
      const probeOut = join(root, "cache-probe.mjs");
      await writeFile(join(root, "package.json"), "{}\n");
      await writeFile(
        fsWrap,
        [
          `import * as actual from "node:fs/promises";`,
          `export * from "node:fs/promises";`,
          `export const counts = { daemonJsonReads: 0 };`,
          `export async function readFile(p, ...rest) {`,
          `  if (String(p).endsWith("daemon.json")) counts.daemonJsonReads += 1;`,
          `  return await actual.readFile(p, ...rest);`,
          `}`,
        ].join("\n"),
      );
      await writeFile(
        probeEntry,
        [
          `import { mkdirSync, writeFileSync } from "node:fs";`,
          `import { join } from "node:path";`,
          `import { counts } from "./fs-wrap.mjs";`,
          `import { daemonLeftEventUntaken, runningDaemonEngineEndpoint, withDaemonHttpAgent } from ${JSON.stringify(join(process.cwd(), "src/runtime/daemon/daemon-read.ts"))};`,
          `import { readRepositoryState } from ${JSON.stringify(join(process.cwd(), "src/presentation/session-presentation.ts"))};`,
          `mkdirSync(${JSON.stringify(home)}, { recursive: true });`,
          `const state = {`,
          `  pid: ${process.pid}, host: "127.0.0.1", port: ${address.port}, url: ${JSON.stringify(url)},`,
          `  version: "0.2.7", databasePath: join(${JSON.stringify(home)}, "rerail.sqlite"),`,
          `  kernelSocketPath: join(${JSON.stringify(home)}, "engine.sock"),`,
          `  ui: "bundled", startedAt: Date.now() - 1000, packageRoot: ${JSON.stringify(root)},`,
          `};`,
          `writeFileSync(join(${JSON.stringify(home)}, "daemon.json"), JSON.stringify(state));`,
          `const out = await withDaemonHttpAgent(async () => {`,
          `  const u1 = await daemonLeftEventUntaken();`,
          `  const repoState = await readRepositoryState(${JSON.stringify(root)}, "claude-code");`,
          `  const u2 = await daemonLeftEventUntaken();`,
          `  const ep = await runningDaemonEngineEndpoint();`,
          `  return { u1: u1 ?? null, repoState, u2: u2 ?? null, status: ep.status, daemonJsonReads: counts.daemonJsonReads };`,
          `});`,
          `process.stdout.write(JSON.stringify(out));`,
        ].join("\n"),
      );
      await build({
        entryPoints: [probeEntry],
        outfile: probeOut,
        bundle: true,
        platform: "node",
        format: "esm",
        external: ["better-sqlite3"],
        plugins: [{
          name: "wrap-fs-promises",
          setup(b) {
            b.onResolve({ filter: /^node:fs\/promises$/ }, args => (args.importer === fsWrap ? { path: args.path, external: true } : { path: fsWrap }));
          },
        }],
        logLevel: "silent",
      });
      const result = await new Promise<{ code: number | null; stdout: string; stderr: string }>((resolve, reject) => {
        const child = spawn(process.execPath, [probeOut], {
          env: { ...process.env, RERAIL_HOME: home },
          stdio: ["ignore", "pipe", "pipe"],
        });
        let stdout = "";
        let stderr = "";
        child.stdout.on("data", chunk => { stdout += String(chunk); });
        child.stderr.on("data", chunk => { stderr += String(chunk); });
        child.on("error", reject);
        child.on("close", code => resolve({ code, stdout, stderr }));
      });
      expect(result.code, result.stderr).toBe(0);
      const parsed = JSON.parse(result.stdout) as { status: string; repoState: string | null; daemonJsonReads: number };
      expect(parsed.status).toBe("running");
      expect(parsed.repoState).toBe("started");
      expect(parsed.daemonJsonReads).toBe(1);
    } finally {
      await new Promise<void>(resolve => server.close(() => resolve()));
      await removeFolder(root);
    }
  }, 60_000);

  it("skips redundant /healthz HTTP round-trips when /api/presentation already authenticated the recorded daemon capability", async () => {
    const root = await mkdtemp(join(tmpdir(), "rerail-skip-healthz-"));
    const token = "hook-capability-token";
    let healthzCalls = 0;
    let presentationCalls = 0;
    const server = createServer((req, res) => {
      res.setHeader("content-type", "application/json");
      if (req.headers["x-rerail-access"] !== token) {
        res.statusCode = 401;
        res.end();
        return;
      }
      if (req.url === "/healthz") {
        healthzCalls += 1;
        res.end(JSON.stringify({ status: "ok", pid: process.pid }));
        return;
      }
      if (req.url?.startsWith("/api/presentation")) {
        presentationCalls += 1;
        res.end(JSON.stringify({ repositoryState: "started", presence: "compact" }));
        return;
      }
      res.statusCode = 404;
      res.end();
    });
    try {
      await new Promise<void>(resolve => server.listen(0, "127.0.0.1", resolve));
      const address = server.address();
      if (address === null || typeof address === "string") throw new Error("unexpected server address");
      const url = `http://127.0.0.1:${address.port}`;
      const home = join(root, "home");
      const probeEntry = join(root, "skip-healthz.ts");
      const probeOut = join(root, "skip-healthz.mjs");
      await writeFile(join(root, "package.json"), "{}\n");
      await writeFile(
        probeEntry,
        [
          `import { mkdirSync, writeFileSync } from "node:fs";`,
          `import { join } from "node:path";`,
          `import { daemonEngineEndpoint, runningDaemonEngineEndpoint, withDaemonHttpAgent } from ${JSON.stringify(join(process.cwd(), "src/runtime/daemon/daemon-read.ts"))};`,
          `import { readRepositoryState } from ${JSON.stringify(join(process.cwd(), "src/presentation/session-presentation.ts"))};`,
          `mkdirSync(${JSON.stringify(home)}, { recursive: true });`,
          `const state = {`,
          `  pid: ${process.pid}, host: "127.0.0.1", port: ${address.port}, url: ${JSON.stringify(url)},`,
          `  version: "0.2.7", databasePath: join(${JSON.stringify(home)}, "rerail.sqlite"),`,
          `  kernelSocketPath: join(${JSON.stringify(home)}, "engine.sock"),`,
          `  accessToken: ${JSON.stringify(token)},`,
          `  ui: "bundled", startedAt: Date.now() - 1000, packageRoot: ${JSON.stringify(root)},`,
          `};`,
          `writeFileSync(join(${JSON.stringify(home)}, "daemon.json"), JSON.stringify(state));`,
          `const out = await withDaemonHttpAgent(async () => {`,
          `  const repoState = await readRepositoryState(${JSON.stringify(root)}, "claude-code");`,
          `  const running = await runningDaemonEngineEndpoint();`,
          `  const startEp = await daemonEngineEndpoint(true);`,
          `  return { repoState, running, startEp };`,
          `});`,
          `process.stdout.write(JSON.stringify(out));`,
        ].join("\n"),
      );
      await build({
        entryPoints: [probeEntry],
        outfile: probeOut,
        bundle: true,
        platform: "node",
        format: "esm",
        external: ["better-sqlite3"],
        logLevel: "silent",
      });
      const result = await new Promise<{ code: number | null; stdout: string; stderr: string }>((resolve, reject) => {
        const child = spawn(process.execPath, [probeOut], {
          env: { ...process.env, RERAIL_HOME: home },
          stdio: ["ignore", "pipe", "pipe"],
        });
        let stdout = "";
        let stderr = "";
        child.stdout.on("data", chunk => { stdout += String(chunk); });
        child.stderr.on("data", chunk => { stderr += String(chunk); });
        child.on("error", reject);
        child.on("close", code => resolve({ code, stdout, stderr }));
      });
      expect(result.code, result.stderr).toBe(0);
      const parsed = JSON.parse(result.stdout) as {
        repoState: string | null;
        running: { status: string; endpoint?: { socketPath: string; accessToken?: string } };
        startEp: { socketPath: string; accessToken?: string };
      };
      expect(parsed.repoState).toBe("started");
      expect(parsed.running).toEqual({
        status: "running",
        endpoint: { socketPath: join(home, "engine.sock"), accessToken: token },
      });
      expect(parsed.startEp).toEqual({ socketPath: join(home, "engine.sock"), accessToken: token });
      expect(presentationCalls).toBe(1);
      expect(healthzCalls).toBe(0);
    } finally {
      await new Promise<void>(resolve => server.close(() => resolve()));
      await removeFolder(root);
    }
  }, 60_000);
});
