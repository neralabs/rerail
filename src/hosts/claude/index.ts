/**
 * The Claude Code hooks and status line.
 *
 * The public surface of this layer: what code outside `src/` imports from it (`scripts/check/check-boundaries.mjs`).
 */
export { claudeHookEvents, createClaudeEventHandler } from "./claude-event-adapter.js";
export { claudeHookOutput, handleClaudeEvent } from "./claude-hook-adapter.js";
export { runClaudeHook } from "./claude-hook.js";
export { routeWarmClaudeHook } from "./claude-hook-runner.js";
export { tryWarmClaudeHook } from "./claude-warm-hook.js";
export { claudeCodeReportedPreimage } from "./claude-reported-preimage.js";
