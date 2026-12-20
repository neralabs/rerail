import { execFile } from "node:child_process";
import { readdirSync } from "node:fs";
import { mkdtemp, symlink, writeFile } from "node:fs/promises";
import { staticImports } from "../../runtime/support/static-imports.js";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { promisify } from "node:util";
import { build } from "esbuild";
import { afterEach, describe, expect, it } from "vitest";
import { removeFolder } from "../../support/platform/remove-folder.js";

const execFileAsync = promisify(execFile);
const tempDirs: string[] = [];

afterEach(async () => {
  await Promise.all(tempDirs.splice(0).map(dir => removeFolder(dir)));
});

async function makeTempDir(prefix: string): Promise<string> {
  const dir = await mkdtemp(join(tmpdir(), prefix));
  tempDirs.push(dir);
  return dir;
}

describe("Claude Code hook lazy handler loading and compile cache", () => {
  it("skips loading claude-hook-adapter for unsupported and stopped hooks, and enables compile cache on direct launch", async () => {
    const work = await makeTempDir("rerail-claude-lazy-");
    const distDir = join(work, "dist", "hosts", "claude");
    const home = join(work, "home");
    const tmpCacheRoot = join(work, "tmp-cache");
    const dbPath = join(work, "empty.db");

    // Link node_modules (junction on Windows, symlink on POSIX) and package.json so built bundles resolve external better-sqlite3.
    await writeFile(join(work, "package.json"), JSON.stringify({ name: "rerail-lazy-test", type: "module" }));
    await symlink(resolve("node_modules"), join(work, "node_modules"), process.platform === "win32" ? "junction" : "dir");

    const { metafile } = await build({
      metafile: true,
      entryPoints: [
        "src/hosts/claude/claude-hook.ts",
        "src/hosts/claude/claude-warm-hook.ts",
        "src/hosts/claude/claude-hook-runner.ts",
        "src/hosts/claude/claude-hook-adapter.ts",
      ],
      bundle: true,
      platform: "node",
      target: "node22",
      format: "esm",
      external: ["better-sqlite3"],
      outdir: distDir,
      logLevel: "silent",
    });
    await build({
      entryPoints: ["src/harness/hook-fallback.ts"],
      bundle: true,
      platform: "node",
      target: "node22",
      format: "esm",
      external: ["better-sqlite3"],
      outfile: join(work, "dist", "harness", "hook-fallback.js"),
      logLevel: "silent",
    });

    // The entry and runner check process liveness. Only the runner includes the Git starter thread.
    // Allow each known static import once. A second resolution through import() still counts.
    const startup = new Set(Object.entries(metafile.outputs).flatMap(([file, output]) => {
      const allowed = file.endsWith("/claude-hook-runner.js") ? ["child_process", "stream", "worker_threads"]
        : file.endsWith("/claude-hook.js") ? ["child_process"] : [];
      return output.imports.filter(edge => edge.kind === "import-statement" && allowed.includes(edge.path.replace(/^node:/u, "")))
        .map(edge => `${pathToFileURL(file).href}:${edge.path}`);
    }));
    // Leave NODE_COMPILE_CACHE unset to prove the entry itself turns it on.
    const probe = String.raw`
      import { registerHooks } from "node:module";
      import * as nodeModule from "node:module";
      const loaded = [];
      const heavy = new Set(["http", "https", "tls", "crypto", "net", "worker_threads", "child_process", "stream"]);
      const startup = new Set(${JSON.stringify([...startup])});
      const eager = [];
      registerHooks({
        resolve(specifier, context, next) {
          const resolved = next(specifier, context);
          loaded.push(resolved.url);
          const builtin = resolved.url.replace(/^node:/u, "");
          const known = startup.delete(context.parentURL + ":" + specifier);
          // The local database fallback has its own dependencies, outside hook startup.
          if (heavy.has(builtin) && !known && !context.parentURL?.endsWith("/hook-fallback.js")) {
            eager.push([builtin, context.parentURL]);
          }
          return resolved;
        },
      });
      const mod = await import(process.env.HOOK_URL);
      const output = await mod.runClaudeHook(JSON.parse(process.env.HOOK_INPUT), { databasePath: process.env.HOOK_DB });
      const cacheDir = typeof nodeModule.getCompileCacheDir === "function" ? nodeModule.getCompileCacheDir() : undefined;
      console.log(JSON.stringify({ output, loaded, eager, cacheEnabled: cacheDir !== undefined }));
    `;
    type Probe = { output: unknown; loaded: string[]; eager: string[][]; cacheEnabled: boolean };

    const hookUrl = pathToFileURL(join(distDir, "claude-hook.js")).href;
    const cleanEnv: NodeJS.ProcessEnv = { ...process.env };
    delete cleanEnv.NODE_COMPILE_CACHE;
    delete cleanEnv.NODE_DISABLE_COMPILE_CACHE;
    const baseEnv: NodeJS.ProcessEnv = {
      ...cleanEnv,
      HOME: home,
      USERPROFILE: home,
      TMPDIR: tmpCacheRoot,
      TEMP: tmpCacheRoot,
      TMP: tmpCacheRoot,
      RERAIL_HOME: join(home, ".rerail"),
      HOOK_URL: hookUrl,
      HOOK_DB: dbPath,
    };

    // 1. Unsupported event: never loads claude-hook-adapter, and compile cache turns on.
    const unsupported = await execFileAsync(process.execPath, ["--input-type=module", "-e", probe], {
      env: { ...baseEnv, HOOK_INPUT: JSON.stringify({ hook_event_name: "UnknownEvent", session_id: "s1", cwd: work }) },
    });
    const unsupportedRes = JSON.parse(unsupported.stdout) as Probe;
    expect(unsupportedRes.output).toEqual({});
    expect(unsupportedRes.loaded).toContain(new URL("claude-warm-hook.js", hookUrl).href);
    expect(unsupportedRes.eager).toEqual([]);
    expect(unsupportedRes.loaded.some(u => u.includes("claude-hook-adapter"))).toBe(false);
    expect(unsupportedRes.cacheEnabled).toBe(true);
    // The cache is in this account's own folder, never in the `node-compile-cache` another account can make first.
    expect(readdirSync(tmpCacheRoot)).toEqual([process.platform === "win32" ? "node-compile-cache" : `rerail-${process.getuid!()}`]);

    // 2. Supported event in a folder where Rerail is not started: never loads claude-hook-adapter.
    const stopped = await execFileAsync(process.execPath, ["--input-type=module", "-e", probe], {
      env: { ...baseEnv, HOOK_INPUT: JSON.stringify({ hook_event_name: "PreToolUse", session_id: "s1", cwd: work }) },
    });
    const stoppedRes = JSON.parse(stopped.stdout) as Probe;
    expect(stoppedRes.output).toEqual({});
    expect(stoppedRes.loaded).toContain(new URL("claude-hook-runner.js", hookUrl).href);
    expect(stoppedRes.eager).toEqual([]);
    expect(stoppedRes.loaded.some(u => u.includes("claude-hook-adapter"))).toBe(false);
    expect(stoppedRes.cacheEnabled).toBe(true);

    // 3. Respects NODE_DISABLE_COMPILE_CACHE=1 without error and leaves compile cache off.
    const disabled = await execFileAsync(process.execPath, ["--input-type=module", "-e", probe], {
      env: {
        ...baseEnv,
        NODE_DISABLE_COMPILE_CACHE: "1",
        HOOK_INPUT: JSON.stringify({ hook_event_name: "UnknownEvent", session_id: "s1", cwd: work }),
      },
    });
    const disabledRes = JSON.parse(disabled.stdout) as Probe;
    expect(disabledRes.output).toEqual({});
    expect(disabledRes.cacheEnabled).toBe(false);

    // 4. Direct CLI launch of claude-hook.js exits 0 and answers `{}`.
    const direct = await execFileAsync(
      process.execPath,
      [
        "--input-type=module",
        "-e",
        `import { spawnSync } from "node:child_process";
         const r = spawnSync(process.execPath, [process.env.HOOK_PATH], { input: JSON.stringify({ hook_event_name: "UnknownEvent", session_id: "s1", cwd: process.env.WORK }), encoding: "utf8" });
         console.log(JSON.stringify({ status: r.status, stdout: r.stdout.trim() }));`,
      ],
      {
        env: {
          ...baseEnv,
          HOOK_PATH: join(distDir, "claude-hook.js"),
          WORK: work,
        },
      },
    );
    expect(JSON.parse(direct.stdout)).toEqual({ status: 0, stdout: "{}" });
  }, 30_000);

  it.each([
    { builtin: "crypto", files: ["src/engine/storage/windows-acl.ts", "src/engine/secret-scrub.ts", "src/engine/code-rule/tool-result/ledger-preimage.ts"] },
    { builtin: "net", files: ["src/runtime/daemon-control.ts", "src/runtime/daemon/engine-proof.ts"] },
  ])("defers $builtin in warm hook dependencies", async ({ builtin, files }) => {
    const imports = await staticImports(...files);
    expect(imports.filter(path => path === builtin || path === `node:${builtin}`)).toEqual([]);
  });
});
