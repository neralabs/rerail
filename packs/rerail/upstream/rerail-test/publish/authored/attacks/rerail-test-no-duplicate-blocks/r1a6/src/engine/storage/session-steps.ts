import { sql } from "drizzle-orm";
import type { RerailDatabase } from "./database.js";

function tableExists(database: RerailDatabase, name: string): boolean {
  return database.all(sql`SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ${name}`).length > 0;
}

/** `sessions-indexes`: the indexes the session list reads, as this step introduced them. Never edit. */
export function sessionsIndexesStep(database: RerailDatabase): void {
  if (!tableExists(database, "sessions")) return;
  for (const statement of [
    "CREATE INDEX IF NOT EXISTS `sessions_repository_started` ON `sessions` (`repository_id`,`started_at`)",
    "CREATE INDEX IF NOT EXISTS `sessions_started` ON `sessions` (`started_at`)",
    "CREATE INDEX IF NOT EXISTS `sessions_ended` ON `sessions` (`ended_at`)",
    "CREATE INDEX IF NOT EXISTS `sessions_host_started` ON `sessions` (`host`,`started_at`)",
    "CREATE INDEX IF NOT EXISTS `sessions_cwd` ON `sessions` (`cwd`)",
    "CREATE INDEX IF NOT EXISTS `events_session_sequence` ON `events` (`session_id`,`sequence`)",
    "CREATE INDEX IF NOT EXISTS `events_session_kind_sequence` ON `events` (`session_id`,`kind`,`sequence`)",
    "CREATE UNIQUE INDEX IF NOT EXISTS `events_session_event` ON `events` (`session_id`,`event_id`)",
    "CREATE INDEX IF NOT EXISTS `work_links_reference` ON `work_links` (`kind`,`reference`)",
    "CREATE UNIQUE INDEX IF NOT EXISTS `work_links_session_reference` ON `work_links` (`session_id`,`kind`,`reference`)",
  ]) {
    database.run(sql.raw(statement));
  }
}

/**
 * `sessions-host-check`: rebuilds `sessions` for its new host CHECK, which drops its indexes, and recreates them as
 * they stood when this step was released. Frozen with the step; never edit.
 */
export function sessionsHostCheckStep(database: RerailDatabase): void {
  if (!tableExists(database, "sessions")) return;
  database.run(sql.raw("ALTER TABLE `sessions` RENAME TO `sessions_old`"));
  database.run(sql.raw("CREATE TABLE `sessions` AS SELECT * FROM `sessions_old`"));
  database.run(sql.raw("DROP TABLE `sessions_old`"));
  for (const statement of [
    "CREATE INDEX IF NOT EXISTS `sessions_repository_started` ON `sessions` (`repository_id`,`started_at`)",
    "CREATE INDEX IF NOT EXISTS `sessions_started` ON `sessions` (`started_at`)",
    "CREATE INDEX IF NOT EXISTS `sessions_ended` ON `sessions` (`ended_at`)",
    "CREATE INDEX IF NOT EXISTS `sessions_host_started` ON `sessions` (`host`,`started_at`)",
    "CREATE INDEX IF NOT EXISTS `sessions_cwd` ON `sessions` (`cwd`)",
    "CREATE INDEX IF NOT EXISTS `events_session_sequence` ON `events` (`session_id`,`sequence`)",
    "CREATE INDEX IF NOT EXISTS `events_session_kind_sequence` ON `events` (`session_id`,`kind`,`sequence`)",
    "CREATE UNIQUE INDEX IF NOT EXISTS `events_session_event` ON `events` (`session_id`,`event_id`)",
    "CREATE INDEX IF NOT EXISTS `work_links_reference` ON `work_links` (`kind`,`reference`)",
    "CREATE UNIQUE INDEX IF NOT EXISTS `work_links_session_reference` ON `work_links` (`session_id`,`kind`,`reference`)",
  ]) {
    database.run(sql.raw(statement));
  }
}
