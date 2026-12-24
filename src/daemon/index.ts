/**
 * The resident daemon: the HTTP/MCP server, the page, and the native session server.
 *
 * The public surface of this layer: what code outside `src/` imports from it (`scripts/check/check-boundaries.mjs`).
 */
export { DAEMON_PORT_FILE, DEFAULT_DAEMON_PORT, defaultEngineSocketPath, DEV_CLOSE_UNUSED_RUNTIMES_PATH, RerailDaemon, RULE_PACKS_UNREAD } from "./daemon.js";
export { HISTORY_SYNC_PERIOD_MS, startHistorySync, type HistorySync } from "./history-sync.js";
