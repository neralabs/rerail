import { spawnSync } from "node:child_process";
import { mkdir, mkdtemp, readFile, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { build, type BuildOptions } from "esbuild";
import { describe, expect, it } from "vitest";
import { z } from "zod";
import { REQUIRED_NODE_MAJOR } from "../../src/engine/index.js";
import { scriptBundleOptions } from "../support/build/script-bundle.js";
import { linesRewrittenForOlderNode, OLDER_NODE_VERSION, olderNodeArguments } from "../support/platform/older-node.js";
import { removeFolder } from "../support/platform/remove-folder.js";

const manifestSchema = z.object({ scripts: z.record(z.string(), z.string()), bin: z.object({ rerail: z.string() }) });

/**
 * `options` with a `using` block after `entry` in its bundle. Node 22 cannot parse `using`, so the bundle differs from
 * its build for Node 22 unless the package's build rewrites what Node 22 lacks, whatever the entry imports today.
 */
function withUsingBlock(options: BuildOptions, entry: string): BuildOptions {
  const contents = `import ${JSON.stringify(`./${entry}`)};\n{ using block = { [Symbol.dispose]() {} }; }\n`;
  return { ...options, entryPoints: [], stdin: { contents, resolveDir: process.cwd() } };
}

/**
 * Built by tsc, `rerail version` resolved and read 667 modules before printing one line: 1.5 s and 262 MB on a Windows
 * laptop, and `rerail status` and `rerail session` about 1.7 s and 290 MB each. The command is one esbuild bundle.
 */
describe("the rerail command's bundle", () => {
  it("is built as one bundle at the path the package's bin names", async () => {
    const { scripts, bin } = manifestSchema.parse(JSON.parse(await readFile("package.json", "utf8")));
    expect(bin.rerail).toBe("dist/cli/cli.js");
    expect(scripts["build:ts"]).toMatch(/esbuild src\/cli\/cli\.ts --bundle [^&]*--outfile=dist\/cli\/cli\.js/u);
  });

  it("holds no module that runs itself when it is the launched script", async () => {
    // Each of these starts when its own file is argv[1]; inside the bundle the bundle is argv[1], so each would run in
    // every `rerail` command.
    const selfStarting = [
      "src/hosts/claude/claude-hook.ts", "src/hosts/claude/claude-status.ts", "src/hosts/codex/codex-hook.ts",
      "src/hosts/cursor/cursor-hook.ts", "src/harness/event-stream.ts", "src/harness/hook-launcher.ts", "src/cli/daemon-entry.ts",
    ];
    const { metafile } = await build({
      ...await scriptBundleOptions("build:ts", "src/cli/cli.ts", "."), write: false, metafile: true, logLevel: "silent",
    });
    expect(Object.keys(metafile.inputs).filter(path => selfStarting.includes(path))).toEqual([]);
  }, 60_000);

  it.each([
    { entry: "cli", args: ["version"] },
    { entry: "daemon-entry", args: [] },
  ])("$entry refuses an older Node with set-up's message", async ({ entry, args }) => {
    const root = await mkdtemp(join(tmpdir(), "rerail-cli-bundle-"));
    try {
      await writeFile(join(root, "package.json"), JSON.stringify({ name: "@neralabs/rerail", version: "0.0.0" }));
      // The bundle leaves the SQLite binding out, and refusing a Node never opens a database: an empty module stands in.
      const binding = join(root, "node_modules", "better-sqlite3");
      await mkdir(binding, { recursive: true });
      await writeFile(join(binding, "package.json"), JSON.stringify({ name: "better-sqlite3", main: "index.js" }));
      await writeFile(join(binding, "index.js"), "module.exports = class Database {};\n");
      const options = await scriptBundleOptions("build:ts", `src/cli/${entry}.ts`, root);
      expect(await linesRewrittenForOlderNode(withUsingBlock(options, `src/cli/${entry}.ts`))).toEqual([]);
      await build({ ...options, logLevel: "silent" });
      const file = join(root, "dist", "cli", `${entry}.js`);
      const result = spawnSync(process.execPath, [...olderNodeArguments(), file, ...args], { encoding: "utf8", timeout: 10_000 });
      expect(result.stderr).toContain(`Rerail needs Node ${REQUIRED_NODE_MAJOR} or newer. You have Node ${OLDER_NODE_VERSION}.`);
      expect(result.status).toBe(1);
    } finally {
      await removeFolder(root);
    }
  }, 60_000);
});
