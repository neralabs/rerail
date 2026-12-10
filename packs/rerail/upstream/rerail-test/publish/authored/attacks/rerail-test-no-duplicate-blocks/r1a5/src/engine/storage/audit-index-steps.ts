/**
 * Frozen statements for the audit index steps. Each step keeps the statements exactly as it introduced them: a step
 * is never edited once released, so two steps that create the same indexes each carry their own copy.
 */

/** The `audits` indexes as `audits-indexes` introduced them. */
export const AUDITS_INDEXES_INTRODUCED: readonly string[] = [
  "CREATE INDEX IF NOT EXISTS `audits_session_started` ON `audits` (`session_id`,`started_at`,`audit_id`)",
  "CREATE INDEX IF NOT EXISTS `audits_status` ON `audits` (`status`)",
  "CREATE INDEX IF NOT EXISTS `audits_scope` ON `audits` (`scope`)",
  "CREATE INDEX IF NOT EXISTS `audits_mode` ON `audits` (`mode`)",
  "CREATE INDEX IF NOT EXISTS `audits_started` ON `audits` (`started_at`)",
  "CREATE INDEX IF NOT EXISTS `audits_workspace_started` ON `audits` (`workspace_root`,`started_at`)",
  "CREATE INDEX IF NOT EXISTS `audits_finished` ON `audits` (`finished_at`)",
  "CREATE INDEX IF NOT EXISTS `audits_catalog_revision` ON `audits` (`catalog_revision`)",
  "CREATE INDEX IF NOT EXISTS `audits_status_started` ON `audits` (`status`,`started_at`)",
  "CREATE INDEX IF NOT EXISTS `audits_session_status` ON `audits` (`session_id`,`status`)",
  "CREATE INDEX IF NOT EXISTS `audits_scope_started` ON `audits` (`scope`,`started_at`)",
];

/**
 * The `audits` indexes as `audits-repository-owner` recreated them after rebuilding the table (a rebuild drops a
 * table's indexes). Frozen with the step: the current indexes come from the generated DDL that runs after the steps.
 */
export const AUDITS_INDEXES_AFTER_OWNER_REBUILD: readonly string[] = [
  "CREATE INDEX IF NOT EXISTS `audits_session_started` ON `audits` (`session_id`,`started_at`,`audit_id`)",
  "CREATE INDEX IF NOT EXISTS `audits_status` ON `audits` (`status`)",
  "CREATE INDEX IF NOT EXISTS `audits_scope` ON `audits` (`scope`)",
  "CREATE INDEX IF NOT EXISTS `audits_mode` ON `audits` (`mode`)",
  "CREATE INDEX IF NOT EXISTS `audits_started` ON `audits` (`started_at`)",
  "CREATE INDEX IF NOT EXISTS `audits_workspace_started` ON `audits` (`workspace_root`,`started_at`)",
  "CREATE INDEX IF NOT EXISTS `audits_finished` ON `audits` (`finished_at`)",
  "CREATE INDEX IF NOT EXISTS `audits_catalog_revision` ON `audits` (`catalog_revision`)",
  "CREATE INDEX IF NOT EXISTS `audits_status_started` ON `audits` (`status`,`started_at`)",
  "CREATE INDEX IF NOT EXISTS `audits_session_status` ON `audits` (`session_id`,`status`)",
  "CREATE INDEX IF NOT EXISTS `audits_scope_started` ON `audits` (`scope`,`started_at`)",
  "CREATE INDEX IF NOT EXISTS `audits_repository_started` ON `audits` (`repository_id`,`started_at`)",
];
