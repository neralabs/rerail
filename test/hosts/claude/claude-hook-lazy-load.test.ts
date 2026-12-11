import { execFile } from "node:child_process";
import { mkdtemp, symlink, writeFile } from "node:fs/promises";
import { readFileSync } from "node:fs";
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
  it("does not statically import claude-hook-adapter in claude-hook.ts or claude-hook-runner.ts", () => {
    for (const file of ["src/hosts/claude/claude-hook.ts", "src/hosts/claude/claude-hook-runner.ts"]) {
      const source = readFileSync(file, "utf8");
      const staticImports = source.match(/^(?:import|export)\s+(?!type\b)[^;\n]*from\s+"\.\/claude-hook-adapter\.js"/gmu) ?? [];
      expect(staticImports, file).toEqual([]);
    }
  });

  it("enables Node compile cache in claude-hook.ts before loading the hook body", () => {
    const source = readFileSync("src/hosts/claude/claude-hook.ts", "utf8");
    expect(source).toMatch(/enableCompileCache\s*\(/u);
  });

  it("skips loading claude-hook-adapter for unsupported and stopped hooks, and enables compile cache on direct launch", async () => {
    const work = await makeTempDir("rerail-claude-lazy-");
    const distDir = join(work, "dist", "hosts", "claude");
    const home = join(work, "home");
    const tmpCacheRoot = join(work, "tmp-cache");
    const dbPath = join(work, "empty.db");

    // Link node_modules (junction on Windows, symlink on POSIX) and package.json so built bundles resolve external better-sqlite3.
    await writeFile(join(work, "package.json"), JSON.stringify({ name: "rerail-lazy-test", type: "module" }));
    await symlink(resolve("node_modules"), join(work, "node_modules"), process.platform === "win32" ? "junction" : "dir");

    await build({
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

    // Probe script loads hook with registerHooks to record every loaded module and check compile cache status
    // WITHOUT setting NODE_COMPILE_CACHE in the environment (proving claude-hook.ts itself turned it on).
    const probe = String.raw`
      import { registerHooks } from "node:module";
      import * as nodeModule from "node:module";
      const loaded = [];
      registerHooks({
        resolve(specifier, context, next) {
          const resolved = next(specifier, context);
          loaded.push(resolved.url);
          return resolved;
        },
      });
      const mod = await import(process.env.HOOK_URL);
      const output = await mod.runClaudeHook(JSON.parse(process.env.HOOK_INPUT), { databasePath: process.env.HOOK_DB });
      const cacheDir = typeof nodeModule.getCompileCacheDir === "function" ? nodeModule.getCompileCacheDir() : undefined;
      console.log(JSON.stringify({ output, loaded, cacheEnabled: cacheDir !== undefined }));
    `;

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
    const unsupportedRes = JSON.parse(unsupported.stdout) as { output: unknown; loaded: string[]; cacheEnabled: boolean };
    expect(unsupportedRes.output).toEqual({});
    expect(unsupportedRes.loaded.some(u => u.includes("claude-hook-adapter"))).toBe(false);
    expect(unsupportedRes.cacheEnabled).toBe(true);

    // 2. Supported event in a folder where Rerail is not started: never loads claude-hook-adapter.
    const stopped = await execFileAsync(process.execPath, ["--input-type=module", "-e", probe], {
      env: { ...baseEnv, HOOK_INPUT: JSON.stringify({ hook_event_name: "PreToolUse", session_id: "s1", cwd: work }) },
    });
    const stoppedRes = JSON.parse(stopped.stdout) as { output: unknown; loaded: string[]; cacheEnabled: boolean };
    expect(stoppedRes.output).toEqual({});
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
    const disabledRes = JSON.parse(disabled.stdout) as { output: unknown; loaded: string[]; cacheEnabled: boolean };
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

  it("defers heavy node built-in ESM facades in warm hook transitive dependencies", () => {
    const checks: Array<{ file: string; forbidden: string[] }> = [
      { file: "src/engine/storage/windows-acl.ts", forbidden: ["node:crypto"] },
      { file: "src/engine/secret-scrub.ts", forbidden: ["node:crypto"] },
      { file: "src/engine/code-rule/tool-result/ledger-preimage.ts", forbidden: ["node:crypto"] },
      { file: "src/engine/native/file-lock.ts", forbidden: ["node:crypto"] },
      { file: "src/runtime/daemon-control.ts", forbidden: ["node:net"] },
      { file: "src/runtime/daemon/engine-proof.ts", forbidden: ["node:net"] },
    ];
    for (const { file, forbidden } of checks) {
      const source = readFileSync(resolve(file), "utf8");
      const pattern = new RegExp(`^import\\s+(?!type\\b)[^;\\n]*from\\s+"(?:${forbidden.join("|")})"`, "gmu");
      expect(source.match(pattern) ?? [], file).toEqual([]);
    }
  });
});
