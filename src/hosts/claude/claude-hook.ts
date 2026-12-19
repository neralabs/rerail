import * as nodeModule from "node:module";
import { serveHookEntry, type HookInput, type HookOutput } from "../../harness/hook-adapter.js";
import { compileCacheFolder } from "../../runtime/daemon/compile-cache.js";
import type { HookOptions } from "../../harness/hook-host.js";
import type * as ClaudeHookRunner from "./claude-hook-runner.js";
import type * as ClaudeWarmHook from "./claude-warm-hook.js";

/**
 * How long a session's end waits for the daemon's answer once its request is written. Kept here as a plain constant so
 * importing this thin entry does not pull the hook runner ahead of enabling the compile cache.
 */
export const SESSION_END_ANSWER_MS = 500;

/**
 * Turns on Node's compile cache before loading the hook body, on every platform, in this account's own folder
 * ({@link compileCacheFolder}): direct `node claude-hook.js` launches on Linux and macOS benefit alongside Windows'
 * `hook-launcher.js`. Node keeps the folder `NODE_COMPILE_CACHE` names, which it turned the cache on in as it started,
 * respects `NODE_DISABLE_COMPILE_CACHE` on its own and throws on Node versions before 22.8. Node owns what it keeps: it
 * checks each entry against the module's source and Node's version, so an update is compiled afresh.
 */
function turnOnCompileCache(): void {
  try {
    const folder = compileCacheFolder();
    if (folder !== undefined) nodeModule.enableCompileCache(folder);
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

export { serveHook } from "../../harness/hook-adapter.js";

await serveHookEntry(import.meta.url, runClaudeHook);
