import { build } from "esbuild";
import { describe, expect, it } from "vitest";
import { scriptBundleOptions } from "../support/build/script-bundle.js";
import { linesRewrittenForOlderNode } from "../support/platform/older-node.js";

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
  ])("loads no database driver or ORM and parses on an older Node: $entry", async ({ script, entry }) => {
    const options = await scriptBundleOptions(script, entry, ".");
    const { metafile, outputFiles } = await build({ ...options, metafile: true, write: false, logLevel: "silent" });
    const outputs = Object.values(metafile.outputs);
    expect(outputs.flatMap(output => output.imports.filter(({ path }) => path === "better-sqlite3"))).toEqual([]);
    expect(outputs.flatMap(output => Object.keys(output.inputs).filter(path => /(?:^|\/)drizzle-orm\//u.test(path)))).toEqual([]);
    expect(await linesRewrittenForOlderNode(options, outputFiles)).toEqual([]);
  }, 60_000);
});
