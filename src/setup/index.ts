/**
 * Install and update: harness registration (the hooks and commands written into each coding agent's config),
 * the managed updater, and rule packs from npm.
 *
 * The public surface of this layer: what code outside `src/` imports from it (`scripts/check/check-boundaries.mjs`).
 */
export { CLAUDE_STATUS_DATABASE_FILE, type ClaudeStatusLine } from "./claude-status-store.js";
export {
  CURRENT_LINK,
  LAUNCHER_DIR,
  ManagedUpdater,
  UPDATE_LOCK_DIR,
  UPDATE_STATE_FILE,
  type UpdateResult,
  type UpdateStatus,
  VERSIONS_DIR,
} from "./updater.js";
export { UPDATE_CHECK_FILE } from "./update-check.js";
export { needsInstalledPackRefresh, refreshInstalledPacks } from "./installed-pack-refresh.js";
export { codingAgentHome, codingAgentStates, registrationRoot, SEEN_AGENTS_FILE } from "./coding-agents.js";
export { CLAUDE_HOOK_EVENTS, CURSOR_HOOK_EVENTS, registerHarnesses } from "./harness-registration.js";
export { missingClaudeHookScripts } from "./registered-hooks.js";
export { LAUNCHER_PATH_FILE, launcherPathMarker } from "./shell-path.js";
export { type Harness } from "./harness-registration.js";
export {
  addPackSpecs,
  discoverPacks,
  installedPackagesOf,
  installedPackVersion,
  installPackVersions,
  newerPackVersions,
  npmPackStore,
  npmResolutionRegistry,
  PACK_DISCOVERY_FETCH_TIMEOUT_MS,
  PACK_DISCOVERY_PROBE_TIMEOUT_MS,
  PACK_FALLBACK_TAG,
  PACK_INSTALL_TIMEOUT_MS,
  packsLeftOutByCore,
  parsePackVersions,
  updatePacks,
  type PackDiscovery,
  type PackStore,
  type PackVersion,
  type ResolutionRegistry,
  type ViewedPack,
} from "./rule-pack-store.js";
export {
  repositoryConfiguration,
  type RepositoryConfiguration,
  type RepositoryConfigurationOptions,
} from "./repository-configuration.js";
