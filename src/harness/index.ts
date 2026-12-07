/**
 * Harness-neutral host plumbing the hosts share: hook adapters and launcher, the event stream, the native session
 * client, semantic tools and the `/rerail` commands.
 *
 * The public surface of this layer: what code outside `src/` imports from it (`scripts/check/check-boundaries.mjs`).
 */
export { bindSteerReceipt, type HookInput, type HookOptions, type HookOutput, hookRerailStarted, serveHook } from "./hook-host.js";
export { olderNodeStep, pendingPath, withPendingFileLock, withSessionLock } from "./hook-adapter.js";
export { launcherRecordedNode } from "./launcher-node.js";
export { HOOK_FAILURES_FILE, hookFailureLines } from "./hook-failures.js";
export { offHereLine } from "./off-here-line.js";
export { offHereNote } from "./off-here.js";
export { createNativeSession, NativeSessionClient } from "./native-session-client.js";
export { MANAGED_SKILL_MARKER } from "./rerail-command-files.js";
export { registerHostCommands, type HostCommandContext, type HostCommandHost } from "./host-commands.js";
export { RERAIL_COMMANDS } from "./rerail-commands.js";
export { SETUP_CANCELLED } from "./setup-picker.js";
export { CONFIRM_PACKS_ANSWERS, type DashboardLink, NO_REPO_ANSWERS, READ_REPO_ANSWERS, readRepoQuestion, renderQuestion, renderRecommendedPacks, type SetupCommand } from "./setup-screens.js";
export { setupStepSchema, type SetupQuestion, type SetupStep } from "./setup-step.js";
export { commandEffect, editEffect, hostShell, namedPaths } from "./tool-inputs.js";
