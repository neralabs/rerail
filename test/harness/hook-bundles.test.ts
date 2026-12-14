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
  "src/engine/git.ts",
  "src/runtime/sqlite-repair.ts",
  "src/presentation/session-presentation.ts",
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
    for (const chunk of visited) {
      const info = result.metafile.outputs[chunk];
      if (info === undefined) continue;
      for (const input of Object.keys(info.inputs)) staticInputs.add(input);
    }
    const leaked = SERVER_ONLY_MODULES.filter(mod => staticInputs.has(mod));
    expect(leaked).toEqual([]);
    const heavy = HEAVY_STARTUP_PREFIXES.filter(prefix =>
      [...staticInputs].some(input => input === prefix || input.startsWith(prefix)),
    );
    expect(heavy).toEqual([]);
  }, 60_000);
});
