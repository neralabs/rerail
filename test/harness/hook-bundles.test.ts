import { build } from "esbuild";
import { basename } from "node:path";
import { describe, expect, it } from "vitest";
import { scriptBundleOptions } from "../support/build/script-bundle.js";
import { linesRewrittenForOlderNode } from "../support/platform/older-node.js";

/** Heavy daemon, runtime, and database modules that one-shot hooks must not statically load on startup. */
const SERVER_ONLY_MODULES = [
  "src/runtime/runtime.ts",
  "src/runtime/engine-service.ts",
  "src/engine/code-rule/code-rule-bridge.ts",
  "src/runtime/session-store.ts",
  "src/runtime/repository-start.ts",
] as const;

/** Heavy parsing, Git, repair, and presentation modules that one-shot hooks must not statically load on startup. */
const HEAVY_STARTUP_PREFIXES = [
  "node_modules/zod/",
  "node_modules/semver/",
  "node_modules/better-sqlite3/",
  "src/engine/git.ts",
  "src/engine/git-starter/git-thread.ts",
  "src/engine/native/native.ts",
  "src/engine/native/file-lock.ts",
  "src/engine/secret-scrub.ts",
  "src/engine/storage/windows-acl.ts",
  "src/engine/file-replace.ts",
  "src/runtime/daemon-control.ts",
  "src/runtime/session-records.ts",
  "src/runtime/sqlite-repair.ts",
  "src/presentation/session-presentation.ts",
  "src/runtime/daemon/steer-receipt-fast.ts",
] as const;

/** Heavy Node networking, TLS, worker, child-process, and module builtins that one-shot hooks must not statically load on startup. */
const HEAVY_STARTUP_BUILTINS = [
  "node:http",
  "node:https",
  "node:tls",
  "node:worker_threads",
  "node:child_process",
  "node:module",
  "node:timers/promises",
] as const;

/** Heavy ORM, migration, and runtime modules that the fast steer-receipt chunk must not pull in. */
const HEAVY_RECEIPT_PREFIXES = [
  "node_modules/drizzle-orm/",
  "src/runtime/session-store.ts",
  "src/runtime/runtime.ts",
  "src/engine/storage/migrations.ts",
  "src/engine/storage/record-writes.ts",
] as const;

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
    { script: "build:claude", entry: "src/hosts/claude/claude-hook.ts", output: "claude-hook.js" },
    { script: "build:codex", entry: "src/hosts/codex/codex-hook.ts", output: "codex-hook.js" },
    { script: "build:cursor", entry: "src/hosts/cursor/cursor-hook.ts", output: "cursor-hook.js" },
  ])("do not statically bundle daemon, runtime, or SQLite store modules into startup entry: $output", async ({ script, entry, output }) => {
    const options = await scriptBundleOptions(script, entry, ".");
    const result = await build({ ...options, write: false, metafile: true, logLevel: "silent" });
    const outputs = Object.entries(result.metafile.outputs);
    const entryOut = outputs.find(([file]) => basename(file) === output);
    expect(entryOut).toBeDefined();
    // Follow only static imports from the entry chunk (lazy dynamic imports stay off the startup path).
    const visited = new Set<string>();
    const queue = [entryOut![0]];
    while (queue.length > 0) {
      const current = queue.pop()!;
      if (visited.has(current)) continue;
      visited.add(current);
      const info = result.metafile.outputs[current];
      if (info === undefined) continue;
      for (const imp of info.imports) {
        if (imp.kind === "import-statement" && result.metafile.outputs[imp.path] !== undefined) {
          queue.push(imp.path);
        }
      }
    }
    const staticInputs = new Set<string>();
    const staticBuiltins = new Set<string>();
    for (const chunk of visited) {
      const info = result.metafile.outputs[chunk];
      if (info === undefined) continue;
      for (const input of Object.keys(info.inputs)) staticInputs.add(input);
      for (const imp of info.imports) {
        if (imp.kind === "import-statement" && imp.external) staticBuiltins.add(imp.path);
      }
    }
    const leaked = SERVER_ONLY_MODULES.filter(mod => staticInputs.has(mod));
    expect(leaked).toEqual([]);
    const heavy = HEAVY_STARTUP_PREFIXES.filter(prefix =>
      [...staticInputs].some(input => input === prefix || input.startsWith(prefix)),
    );
    expect(heavy).toEqual([]);
    const heavyBuiltins = HEAVY_STARTUP_BUILTINS.filter(builtin => staticBuiltins.has(builtin));
    expect(heavyBuiltins).toEqual([]);
  }, 60_000);

  it.each([
    { script: "build:claude", entry: "src/hosts/claude/claude-hook.ts", output: "claude-hook.js" },
    { script: "build:codex", entry: "src/hosts/codex/codex-hook.ts", output: "codex-hook.js" },
    { script: "build:cursor", entry: "src/hosts/cursor/cursor-hook.ts", output: "cursor-hook.js" },
  ])("keep the fast steer-receipt chunk off Drizzle, migrations, and session-store: $output", async ({ script, entry }) => {
    const options = await scriptBundleOptions(script, entry, ".");
    const result = await build({ ...options, write: false, metafile: true, logLevel: "silent" });
    const receiptChunk = Object.entries(result.metafile.outputs).find(([, info]) =>
      Object.keys(info.inputs).includes("src/runtime/daemon/steer-receipt-fast.ts"),
    );
    expect(receiptChunk).toBeDefined();
    const visited = new Set<string>();
    const queue = [receiptChunk![0]];
    while (queue.length > 0) {
      const current = queue.pop()!;
      if (visited.has(current)) continue;
      visited.add(current);
      const info = result.metafile.outputs[current];
      if (info === undefined) continue;
      for (const imp of info.imports) {
        if (imp.kind === "import-statement" && result.metafile.outputs[imp.path] !== undefined) {
          queue.push(imp.path);
        }
      }
    }
    const receiptInputs = new Set<string>();
    const receiptExternals = new Set<string>();
    for (const chunk of visited) {
      const info = result.metafile.outputs[chunk];
      if (info === undefined) continue;
      for (const input of Object.keys(info.inputs)) receiptInputs.add(input);
      for (const imp of info.imports) {
        if (imp.kind === "import-statement" && imp.external) receiptExternals.add(imp.path);
      }
    }
    const heavy = HEAVY_RECEIPT_PREFIXES.filter(prefix =>
      [...receiptInputs].some(input => input === prefix || input.startsWith(prefix)),
    );
    expect(heavy).toEqual([]);
    expect(receiptExternals.has("better-sqlite3")).toBe(false);
  }, 60_000);
});
