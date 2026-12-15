/**
 * The engine: the rule model and schemas, code-rule compile and enforce, the native bridge, the catalog,
 * rule packs and languages, and the database they persist to. It imports no other layer.
 *
 * The public surface of this layer: what code outside `src/` imports from it (`scripts/check/check-boundaries.mjs`).
 */
export * as schema from "./storage/schema.js";
export {
  ADAPTER_CAPABILITIES,
  type AdapterCapabilityProfile,
  type AdapterDelivery,
  type AdapterEvent,
  type AdapterSample,
  type AdapterSession,
  type AgentRef,
  type CallEffect,
  type EventAnswerFacts,
  type HeldSession,
  type ProvenanceCapabilities,
  type RerailEventLoop,
  type RerailHost,
  RULE_MESSAGE_TYPE,
  sendNativeDeliveries,
  STEER_LINE_MESSAGE_TYPE,
  STEER_STRATEGIES,
  type SteerRule,
  type SteerStrategy,
  UNKNOWN_EFFECT,
  writtenFiles,
} from "./adapter-contract.js";
export { findGit, trustedPathEntries, trustedProgramOnPath } from "./git.js";
export { LOCATE_ARGS } from "./catalog/checkouts/git-locate.js";
export { auditRequestSchema } from "./audit/audit-control-schema.js";
export { SqliteAuditControlStore } from "./audit/audit-control.js";
export { SqliteAuditReader, SqliteAuditStore } from "./audit/audit-store.js";
export {
  AUDIT_ATTRIBUTIONS, type AuditAttribution, type AuditFailure, type AuditInput, type AuditRecord, type AuditRecorder, type AuditResult, isCoverageGap, isUnreadFailure,
  LOG_REASONS, type LogReason, UNREAD_FAILURE_HEAD,
} from "./audit/audit.js";
export { loadPackRuleDocuments } from "./catalog/rule-documents.js";
export { admitsPreBreakingCore, INSTALLED_PACKS_DIR, installedPackDirectories, installedPacksPrefix, isOlderThanCoreRange, loadRuleCatalog, notRunReason, readRuleCatalog, RERAIL_PACK_CORE_FLOOR, satisfiesCoreRange } from "./catalog/rule-catalog.js";
export {
  checkRepositoryManifest,
  checkRepositoryManifestRange,
  checkRepositoryManifestText,
  isRepositoryManifestPath,
  manifestCoreRangeMessage,
  MAX_REPOSITORY_MANIFEST_BYTES,
  REPOSITORY_MANIFEST_FILE,
  RepositoryManifestError,
  repositoryManifestStamp,
  repositoryManifestStampAsync,
  type RepositoryManifest,
  type RepositoryManifestCheck,
} from "./catalog/repository-rules/repository-manifest.js";
export { WORKTREE_PACK_ID, WORKTREE_PUBLISHER, WORKTREE_RULES_FOLDER, worktreeRuleCatalog } from "./catalog/worktree-pack.js";
export {
  DEFAULT_PERSONAL_CONFIG,
  defaultRuleLocation,
  MAX_PERSONAL_CONFIG_BYTES,
  parsePersonalConfigText,
  PERSONAL_CONFIG_SCHEMA,
  PersonalConfigBusyError,
  personalConfigPath,
  PersonalConfigError,
  personalConfigStampAsync,
  personalConfigStampSync,
  personalTargetMatchesRepository,
  readPersonalConfig,
  resolvePersonalTargetFolders,
  RULE_LOCATIONS,
  serializePersonalConfig,
  updatePersonalConfig,
  withPersonalConfigLockSync,
  writePersonalConfig,
  type PersonalConfig,
  type PersonalConfigRead,
  type PersonalPackConfig,
  type PersonalRuleConfig,
  type RuleLocation,
} from "./catalog/personal-rules/personal-config.js";
export {
  attachPersonalRuleInConfig,
  clearPersonalCatalogCache,
  copyRerailRuleToPersonal,
  detachPersonalRuleInConfig,
  editablePersonalHelpers,
  findPersonalRuleFileName,
  isPersonalRulesMigrated,
  loadPersonalCatalog,
  PERSONAL_PACK_ID,
  PERSONAL_PUBLISHER,
  personalHomeForDatabase,
  personalMigrationStatePath,
  personalRulesDirectory,
  personalRulesStampAsync,
  personalRulesStampSync,
  removePersonalRuleFile,
  withPersonalRules,
  writePersonalRuleFile,
  type CopiedPersonalRule,
  type WritePersonalRuleOptions,
  type WrittenPersonalRule,
} from "./catalog/personal-rules/personal-pack.js";
export {
  ensurePersonalRulesMigrated,
  formatPersonalMigrationFailure,
  formatPersonalMigrationSummary,
  migratePersonalRulesIfNeeded,
  PERSONAL_MIGRATION_SCHEMA,
  PERSONAL_MIGRATION_VERSION,
  readPersonalMigrationState,
  type PersonalMigrationOptions,
  type PersonalMigrationOutcome,
  type PersonalMigrationSkipped,
  type PersonalMigrationState,
} from "./catalog/personal-rules/personal-migration.js";
export { RULE_PACK_LIST } from "./catalog/pack-list.generated.js";
export { ConversationRuleRegistry } from "./catalog/registry.js";
export { repositoryIdentityLocation, resolveCloneId } from "./catalog/repository-identity.js";
export { isHomeFolder } from "./catalog/checkout-control.js";
export { parseXml, xmlChildren, type XmlElement } from "./catalog/lint-config/formats/xml-format.js";
export {
  type PersonalCatalog,
  type PersonalPackEntry,
  type PersonalRuleEntry,
  type RuleCatalog,
  CALLER_CWD_HEADER,
  type CheckoutContext,
  type CheckoutRuleSet,
  type EffectiveRule,
  type RepositoryKey,
  type RepositoryStartState,
  type RepositoryStatus,
  type RuleSetting,
  type ShadowedPersonalRule,
} from "./catalog/repository-model.js";
export { adoptRemote, checkoutAcceptance, checkoutStatus, listRepositories, lookupCheckout, recordCheckout } from "./catalog/repository-registry.js";
export { exportRulesDump, importRulesDump, RULES_DUMP_FILE, type RulesDump } from "./catalog/rule-bootstrap.js";
export { offerSetupReview } from "./catalog/setup-review.js";
export {
  addAttachment,
  listRepositoryRules,
  removeAttachment,
  repositoryRulesVersionReader,
  ruleConfigurationSignature,
  setRuleSetting,
  setUpRepository,
} from "./catalog/rule-configuration.js";
export { getLibraryRule, listLibraryRules, storeLibraryRule, upsertLibraryRule, writeLibraryRule } from "./catalog/rule-library.js";
export { createdRulesDirectory, readCreatedRerailRule } from "./catalog/rerail-rules/created-rerail-rule.js";
export { BLOCK_STEERS_NOTE, RULE_MODES, type RuleMode } from "./catalog/rule-mode.js";
export {
  listedDocumentPaths,
  loadRulePacks,
  readRulePack,
  RULE_PACK_RULE_ID,
  type RulePack,
  type RulePackFile,
  rulePackFileSchema,
  rulePackPackageName,
  rulePackPackageOf,
  parseRulePackPackage,
  rulePackPackageSchema,
  RULE_RISKS,
} from "./catalog/rule-packs.js";
export { portsOf } from "./catalog/lint-config/linter-config.js";
export { readRepositoryLintConfig } from "./catalog/lint-config/repository-lint-config.js";
export { type ConversationRule, parseConversationRule } from "./catalog/rule-schema.js";
export { engineRegexIssues, type RegexIssue } from "./catalog/rule-regexes.js";
export { type JsonRuleDocument, type RuleDocument, ruleKindOf, type StoredLibraryDocument, SqliteRuleStore } from "./catalog/rule-store.js";
export {
  describeRerailRules,
  RERAIL_DOCUMENT_EXTENSION,
  RERAIL_SUPPRESS_KEYS,
  rerailCallsOf,
  rerailPartMismatch,
  unsupportedRerailRule,
  type RerailDescription,
  type RerailRule,
} from "./catalog/rerail-rules/rerail-rule.js";
export { describeRerailPolicies, runRerailPolicies, type RrDescription, type RrFinding, type RrRunOutcome, type RrToolCall } from "./rr/rr-runner.js";
export { describeRuleFiles, READING_IN_BACKGROUND, readRuleFilesInBackground, withRuleFilesRead } from "./rr/rr-rule-reads.js";
export { RR_CHILDREN_FOLDER, TEMP_CHILD_FOLDER_PREFIX } from "./rr/rr-child-process.js";
export { rerailToolCallFindings, type RerailToolCallRule } from "./rr/rr-tool-calls.js";
export { budgetStops, forgetBudgetStops, rememberStop, ruleFingerprint, skippedFor, type BudgetStop } from "./rr/rr-over-budget.js";
export { rerailRuleFiles } from "./catalog/rerail-rules/rerail-rule.js";
export { CodeRuleBridge } from "./code-rule/code-rule-bridge.js";
export { RepositoryWorktreeWalks } from "./code-rule/worktree-walks.js";
export {
  bundledCodeRuleDslDirectory,
  CheckoutCatalogs,
  CheckoutCodeRuleCatalog,
  loadCodeRuleCapabilities,
} from "./code-rule/code-rule-dsl-catalog.js";
export { languageFor, NativeCodeRuleEnforcer } from "./code-rule/code-rule-enforcer.js";
export { IGNORED_DIRECTORIES } from "./code-rule/ignored-directories.js";
export { languageNotSupportedOf } from "./code-rule/code-rule-language-support.js";
export {
  CODE_RULE_AST_LANGUAGES,
  CODE_RULE_DIALECTS,
  CODE_RULE_LANGUAGE_FAMILIES,
  codeRuleLanguageEmbedVias,
  codeRuleLanguageProgramEmbedVias,
  codeRuleLanguageFamily,
  LANGUAGE_REGISTRY,
} from "./code-rule/code-rule-languages.js";
export { CLAUSE_KINDS, CODE_RULE_FORMAT, type CodeRule, codeRuleSchema, type CodeRuleScope } from "./code-rule/code-rule-schema.js";
export { type CodeRuleAuditor, type CodeRuleSourceLanguage, type CodeRuleViolation, renderSteer, type RuleSteerDelivery, SECRET_FILE_FINDING_MESSAGE } from "./code-rule/code-rule.js";
export {
  asLateSteer, headlineText, messageSteer, SESSION_NOTE_MESSAGE_TYPE, sessionStartNote, steerBlock, steerHeadlines,
  steerRules, type SteerFinding, type SteerTrigger,
} from "./code-rule/rerail-steer.js";
export { steerOrigin, steerTitle, type SteerRuleSource } from "./code-rule/steer-origin.js";
export { findDuplicateJsonKeys, parseJsonWithoutDuplicateKeys } from "./json-duplicate-keys.js";
export {
  encodeCodeRuleWorkspaceRequest,
  RESULT_PAGE_BYTES,
  loadNativeBinding,
  NATIVE_ENGINE_SYSTEMS,
  type NativeBinding,
  type NativeCodeRuleDslWorkspace,
  type NativeCompiledCodeRuleDsl,
  nativeEnginePackageName,
  nativePlatformSuffix,
  nativeTrayFileName,
  resolveNativeBindingPath,
} from "./native/native.js";
export { LOCKS_DIR, withHomeLock, withHomeLockSync } from "./native/file-lock.js";
export { installedKernelsDirectories, installedKernelsPrefix } from "./native/gpu-kernels.js";
export { mainContentStoreDirectory } from "./native/rerail-build.js";
export {
  acquireDirectoryAnalysisGeneration, acquireNamedAnalysisRun, analysisScopeHome, collectAnalysisCaches,
  deleteNamedAnalysisScope, finishNamedAnalysisRegistration, queueAnalysisScopeReleases, readAnalysisScopeGeneration,
  scanContentStore, settleAnalysisScopeReleases,
} from "./native/analysis-scope.js";
export { listAnalysisStores, retireAnalysisStore } from "./native/analysis-store-retirement.js";
export { NativeSemanticEmbedder, SemanticWorkspace } from "./native/semantic-primitives.js";
export { type SemanticEmbedder, type Watermark } from "./native/semantic-types.js";
export { deniedByPathBoundary, sensitiveByName, SENSITIVE_FILE_NAMES } from "./path-boundary.js";
export { endProcessStartedByPowerShell, ENGINE_READER_ANSWER_MS, processStartedAt } from "./process-liveness.js";
export { agentTranscriptPayload, callNamesDeniedPath, WITHHELD_INPUT, WITHHELD_OUTPUT, WITHHELD_PAYLOAD } from "./transcript-boundary.js";
export { leaveUntaken, UNTAKEN_EVENTS_DIR, UNTAKEN_MOST_EVENTS, UNTAKEN_WATCH_MARK, untakenFolderId, type UntakenPass } from "./storage/hook-records/untaken-events.js";
export {
  HOOK_FAILURES_FILE,
  hookFailureLines,
  lateCheckLines,
  readHookFailures,
  recordHookFailure,
  recordLateCheck,
  sessionHookFailures,
  untakenWaitingLines,
  type HookFailure,
  type HookFailureLog,
} from "./storage/hook-records/hook-failures.js";
export { compareDeterministicStrings, ruleDocumentDigest, stableJsonText } from "./stable-json.js";
export { commandLine, shellWord, type Shell } from "./command-line.js";
export {
  databaseInstalledAt,
  defaultRerailDatabasePath,
  openRerailDatabase,
  openSqliteDatabase,
  RERAIL_DATABASE_FILE,
  type RerailDatabase,
  resetRepositoryHistory,
  resetRepositoryHistoryIn,
} from "./storage/database.js";
export {
  defaultRerailHome,
  PERSONAL_BACKUPS_FOLDER,
  PERSONAL_CONFIG_FILE,
  PERSONAL_MIGRATION_STATE_FILE,
  PERSONAL_RULES_FOLDER,
  STATUS_LINES_FOLDER,
} from "./storage/rerail-home.js";
export { launcherRecordedNode } from "./node/launcher-node.js";
export { pinnedNodePath } from "./node/node-path.js";
export { RERAIL_BASELINE_SCHEMA_VERSION, addColumn, type Migration } from "./storage/migrations.js";
export { AUDIT_HISTORY_TRIGGER_STATEMENTS } from "./storage/audit-history.js";
export {
  analysisScopeGeneration,
  analysisScopeReleaseProbes,
  analysisScopeReleases,
  auditRequests,
  auditResultPages,
  auditRuleProvenances,
  auditRuleProvenanceStep,
  auditRuleSetRules,
  auditRuleSets,
  auditRuleSetUses,
  auditUnlistedFailures,
  audits,
  auditClaimants,
  auditViolations,
  auditViolationsStaging,
  auditSettings,
  checkouts,
  events,
  libraryRules,
  mergeAssistState,
  provenanceClaims,
  policySessionOwners,
  presentationPreferences,
  repositories,
  repositoryAudits,
  checkoutManifests,
  checkoutRuleFiles,
  setupReviews,
  ruleAttachments,
  ruleViolationRollup,
  ruleCatalogIdentities,
  ruleApprovals,
  schemaMigrations,
  rules,
  ruleSettings,
  sessions,
  steerFeedback,
  workLinks,
} from "./storage/schema.js";
export { bundledModelPath, ENTRY_POINTS, PACKAGE_ROOT, REQUIRED_NODE_MAJOR } from "./package-root.js";
export { RERAIL_HOSTS, type CodingAgentState } from "./adapter-contract.js";
export { agentSession, withoutAgentMarkers } from "./agent-session.js";
export { type ApiCaller } from "./catalog/repository-model.js";
export {
  DEFAULT_MERGE_ASSIST_SETTINGS,
  mergeAssistSettingsSchema,
  mergeAssistStatusSchema,
  type Conflict,
  type ConflictSide,
  type GithubReadiness,
  type MergeAssistSettings,
  type MergeAssistStatus,
} from "./merge-assist/model.js";
export { conflictNote } from "./merge-assist/conflict-note.js";
export {
  EXPERIMENTAL_ALL,
  EXPERIMENTAL_FEATURES,
  enabledExperiments,
  experimentEnabled,
  experimentOffMessage,
  experimentVariable,
  ExperimentOffError,
  personalRulesEnabled,
  type ExperimentalFeature,
} from "./experimental-features.js";
