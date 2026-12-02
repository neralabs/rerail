/**
 * The Cursor hooks.
 *
 * The public surface of this layer: what code outside `src/` imports from it (`scripts/check/check-boundaries.mjs`).
 */
export { runCursorHook } from "./cursor-hook.js";
export { cursorHookEvent } from "./cursor-hook-adapter.js";
export { CURSOR_CLOUD_MARKER, markCursorCloud } from "./cursor-cloud.js";
