import { existsSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

export const RERAIL_PACKAGE_NAME = "@neralabs/rerail";

function nearestPackageRoot(from: string): string {
  for (let directory = from; ; directory = dirname(directory)) {
    if (existsSync(join(directory, "package.json"))) return directory;
    if (dirname(directory) === directory) throw new Error(`no package.json above ${from}`);
  }
}

/**
 * This package's root: the nearest directory above this module holding `package.json`. Modules sit at
 * different depths below it (`src/<layer>/…`, the compiled `dist/<layer>/…`, and the esbuild bundles that
 * inline this module), so nothing counts `..` from its own file.
 */
export const PACKAGE_ROOT = nearestPackageRoot(dirname(fileURLToPath(import.meta.url)));

/** The oldest Node major the package runs on; matches `engines.node` in package.json. */
export const REQUIRED_NODE_MAJOR = 24;

/**
 * The built entry points the package starts, relative to its root: they mirror `src/<layer>/…`, and `package.json`
 * (`bin`, `exports`, the `omp`/`pi` extensions), `hooks/*.json` and every harness registration name the same files.
 */
export const ENTRY_POINTS = {
  index: "dist/index.js",
  cli: "dist/cli/cli.js",
  daemon: "dist/cli/daemon-entry.js",
  ruleProvenanceMoveWorker: "dist/engine/storage/rule-provenance-move-worker.js",
  publishedPacksWorker: "dist/setup/published-packs-worker.js",
  eventStream: "dist/harness/event-stream.js",
  hookEmbedded: "dist/harness/hook-embedded.js",
  hookFallback: "dist/harness/hook-fallback.js",
  hookLauncher: "dist/harness/hook-launcher.js",
  repositoryStart: "dist/runtime/repository-start.js",
  /** OMP's session-start note's check under Node (`src/harness/off-here.ts`), loaded at run time as `repositoryStart` is. */
  offHere: "dist/harness/off-here.js",
  startStateReader: "dist/runtime/start-state-reader.js",
  /** The uninstall's child process that reads a process's start through the engine (`src/engine/process-reader.ts`). */
  processReader: "dist/engine/process-reader.js",
  claudeHook: "dist/hosts/claude/claude-hook.js",
  claudeWarmHook: "dist/hosts/claude/claude-warm-hook.js",
  claudeHookRunner: "dist/hosts/claude/claude-hook-runner.js",
  claudeHookAdapter: "dist/hosts/claude/claude-hook-adapter.js",
  claudeStatus: "dist/hosts/claude/claude-status.js",
  /** Not started: the shell Claude Code runs the status command in reads it (`. <file>`). */
  claudeStatusShell: "dist/hosts/claude/claude-status.sh",
  codexHook: "dist/hosts/codex/codex-hook.js",
  cursorHook: "dist/hosts/cursor/cursor-hook.js",
  /** The `.rerail` runner's child process (`src/engine/rr/rr-child.ts`). */
  rrChild: "dist/engine/rr/rr-child.js",
  /** The daemon's Git starter thread on Windows (`src/engine/git-starter/git-starter-thread.ts`). */
  gitStarter: "dist/engine/git-starter/git-starter-thread.js",
} as const;

/** `<package>/model`: the bundled embedding model. */
export function bundledModelPath(): string {
  return resolve(PACKAGE_ROOT, "model");
}
