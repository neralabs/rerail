/**
 * The session runtime: one session's events through the engine, the resident engine service, the session and
 * presentation stores, repository start state, and the client control of the daemon. It imports only the engine.
 *
 * The public surface of this layer: what code outside `src/` imports from it (`scripts/check/check-boundaries.mjs`).
 */
export {
  AUTOSTART_CLAIM_FILE,
  AutostartOffError,
  DAEMON_ACCESS_HEADER,
  DAEMON_ACCESS_TOKEN_FILE,
  DAEMON_LOG_FILE,
  DAEMON_STATE_FILE,
  DaemonStillStartingError,
  daemonFetch,
  dashboardLink,
  daemonLeftEventUntaken,
  type DaemonHealth,
  type DaemonLookup,
  type DaemonMachine,
  type DaemonLaunchOptions,
  type EngineEndpoint,
  type DaemonState,
  type LinkOpening,
  openDashboardThroughDaemon,
  probeDaemon,
  readDaemonState,
  SESSION_LAUNCH_VARIABLE,
  START_LOCK_DIR,
  startDaemon,
  stopDaemon,
} from "./daemon-control.js";
export { engineRequestBody, type EngineService, ingestEngineEvent, parseEngineRequest, startEngineService } from "./engine-service.js";
export { ENGINE_CHALLENGE_HEADER, ENGINE_PROOF_PATH, engineProof } from "./daemon/engine-proof.js";
export { WAITED_START_FAILED_FILE } from "./daemon/daemon-waits.js";
export { FAST_RECEIPT_SCHEMA_VERSION, tryWriteSteerReceiptDirect } from "./daemon/steer-receipt-fast.js";
export {
  AdapterEventSchema,
  decodeRerailEventFrame,
  encodeRerailEventResult,
  InactiveSessionError,
  RERAIL_EVENT_PROTOCOL_PREFACE,
} from "./event-protocol.js";
export { type HostRuntimePort, type HostRuntimeSessionState, RerailHostRuntime } from "./host-runtime.js";
export { OmpMessageContentSource, type OmpSessionEntryLike, OmpWatermarkStore } from "./omp-semantic.js";
export { SqlitePresentationPreferenceStore } from "./presentation-preference-store.js";
export {
  createMergeAssistService,
  MERGE_ASSIST_ERROR_CODES,
  MergeAssistError,
  type MergeAssistErrorCode,
  type MergeAssistRuntime,
  type MergeAssistService,
  type MergeAssistServiceOptions,
  type MergeAssistSettingsChange,
} from "./merge-assist/service.js";
export { type StoredConflict, writeConflicts } from "./merge-assist/conflict-store.js";
export { type GithubClient, GithubError, type GithubRepository, type PullRequestSummary } from "./merge-assist/github.js";
export {
  isRerailStarted,
  setCheckoutStarted,
  setRepositoryStarted,
  startStateReader,
  stopRerail,
  workspaceStartState,
} from "./repository-start.js";
export { HOOK_EDIT_CHECK_MS, RerailRuntime, type RerailRuntimeOptions } from "./runtime.js";
export { resolveModelPath, sessionDirectory } from "./session-paths.js";
export { HELD_STEERS, SESSION_RECORD_STORES, type RecordStore } from "./session-records.js";
export { EVENTS_DROPPED_ENTRY_TYPE, MATCH_ENTRY_TYPE, MUTATION_ENTRY_TYPE, TURN_ENTRY_TYPE, type DroppedEvents } from "./session-state.js";
export {
  SESSION_EVENT_PAGE_LIMIT,
  lastObservedEventAt,
  type SessionEventRecord,
  SqliteSessionReader,
  SqliteSessionStore,
} from "./session-store.js";
export { DAEMON_KEEPS_RUNNING, type RepositorySetupIo, checkoutRulesNotRun, onRuleCount } from "./repository-start.js";
export { CommandTimeoutError, KILL_GRACE_MS, type NpmRunner, runNpm } from "./npm.js";
export { type Progress } from "./progress.js";
export {
  addRemote,
  machineId,
  readRemoteConfig,
  readRemoteToken,
  removeRemote,
  setRepositoryExcluded,
  type RemoteConfig,
  type RemoteEntry,
} from "./remote-config.js";
export {
  backoffMs,
  MAX_BACKOFF_MS,
  MAX_BATCH_BYTES,
  RemoteOutbox,
  startRemoteSink,
  type RemoteStatus,
  type SyncResult,
} from "./remote-outbox.js";
