import { realpathSync } from "node:fs";
import * as nodeModule from "node:module";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import type { HookInput, HookOutput, HookStreams } from "../../harness/hook-adapter.js";
import type { HookOptions } from "../../harness/hook-host.js";
import type * as ClaudeHookRunner from "./claude-hook-runner.js";
import type * as ClaudeWarmHook from "./claude-warm-hook.js";

/**
 * How long a session's end waits for the daemon's answer once its request is written. Kept here as a plain constant so
 * importing this thin entry does not pull the hook runner ahead of enabling the compile cache.
 */
export const SESSION_END_ANSWER_MS = 500;

/**
 * Turns on Node's compile cache before loading the hook body, on every platform: direct `node claude-hook.js`
 * launches on Linux and macOS benefit alongside Windows' `hook-launcher.js`. Node respects
 * `NODE_DISABLE_COMPILE_CACHE` on its own and throws on Node versions before 22.8.
 */
function turnOnCompileCache(): void {
  try {
    nodeModule.enableCompileCache();
  } catch {
    // Run without compile cache on an older Node or an unwritable cache directory.
  }
}

let warmModule: Promise<typeof ClaudeWarmHook> | undefined;
let runnerModule: Promise<typeof ClaudeHookRunner> | undefined;

function siblingSpecifier(file: string): string {
  return import.meta.url.endsWith(".ts") ? `./${file}` : new URL(`./${file}`, import.meta.url).href;
}

function loadClaudeWarmHook(): Promise<typeof ClaudeWarmHook> {
  turnOnCompileCache();
  return warmModule ??= (import(siblingSpecifier("claude-warm-hook.js")) as Promise<typeof ClaudeWarmHook>).catch((error: unknown) => {
    warmModule = undefined;
    throw error;
  });
}

function loadClaudeHookRunner(): Promise<typeof ClaudeHookRunner> {
  turnOnCompileCache();
  return runnerModule ??= (import(siblingSpecifier("claude-hook-runner.js")) as Promise<typeof ClaudeHookRunner>).catch((error: unknown) => {
    runnerModule = undefined;
    throw error;
  });
}

export async function runClaudeHook(input: HookInput, options: HookOptions = {}): Promise<HookOutput> {
  const { tryWarmClaudeHook } = await loadClaudeWarmHook();
  const warm = await tryWarmClaudeHook(input, options);
  if (warm.status === "handled") return warm.output;
  if (warm.status === "needs-routing") return await (await loadClaudeHookRunner()).routeWarmClaudeHook(input, warm);
  return await (await loadClaudeHookRunner()).runClaudeHook(input, options);
}

export async function serveHook(
  run: (input: HookInput) => Promise<HookOutput>,
  streams?: HookStreams,
  nodeVersion?: string,
): Promise<HookOutput> {
  return await (await loadClaudeHookRunner()).serveHook(run, streams, nodeVersion);
}

function launchedDirectly(moduleUrl: string): boolean {
  const launchedPath = process.argv[1];
  if (launchedPath === undefined) return false;
  try {
    return realpathSync(fileURLToPath(moduleUrl)) === realpathSync(resolve(launchedPath));
  } catch {
    return false;
  }
}

if (launchedDirectly(import.meta.url)) {
  const { serveWarmClaudeHookEntry } = await loadClaudeWarmHook();
  await serveWarmClaudeHookEntry(import.meta.url, loadClaudeHookRunner);
}
