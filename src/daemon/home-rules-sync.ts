/**
 * The daemon's half of personal rules (decision 0797 §4, `home-rule-sync.ts`): once a home's rules are files
 * (`rules.json`, written automatically on first run or by `rerail migrate`), every few seconds it checks whether the files or the database's
 * rows moved since it last looked, and if so syncs them under the home's `home-rules` lock, so an edit of a rule's file
 * runs at the next look and a rule an earlier Rerail changed in the database reaches its file. One backup scope per
 * daemon run preserves each file and rule's prior state before each distinct change; the first pass also migrates
 * database-only rules.
 */
import { existsSync } from "node:fs";
import { dirname } from "node:path";
import { homeRulesStamp, libraryStamp, planHomeRuleSync, syncHomeRules, withHomeRulesLock, type HomeRulesWriter, type HomeRulePlan } from "../engine/catalog/home-rules/home-rule-sync.js";
import { migrateRerailSource } from "../engine/catalog/migration/rerail-source-migration.js";
import { loadRuleCatalog } from "../engine/catalog/rule-catalog.js";
import { MigrationBackup, migrationWriter } from "../engine/migration/upgrade-migration.js";
import { openRerailDatabase, type RerailDatabase } from "../engine/storage/database.js";

/** How often the daemon looks: an edit of a personal rule's file runs within this. */
const HOME_RULES_SYNC_INTERVAL_MS = 5_000;

export interface HomeRulesSync {
  stop(): Promise<void>;
}

export interface HomeRulesSyncOptions {
  readonly intervalMs?: number;
  readonly log?: (line: string) => void;
}

/** The shared migration backup and atomic writer, also for changes an older Rerail leaves in the database. */
function backedWriter(home: string, db: RerailDatabase, plan: HomeRulePlan, backup: MigrationBackup): HomeRulesWriter {
  const ids = plan.states.filter(state => state.decision !== "none" && state.decision !== "unlisted").map(state => state.id);
  return migrationWriter(write => {
    backup.save({ files: write.kind === "database" ? [] : [{ path: write.path }], database: write.kind === "database" && !plan.started });
    if (write.kind === "database" && plan.started) backup.saveRuleRows(db, ids);
  }, home);
}

/** Syncs the home beside `databasePath` now and every `intervalMs` while what it reads moved; one pass at a time. */
export function startHomeRulesSync(databasePath: string, options: HomeRulesSyncOptions = {}): HomeRulesSync {
  const home = dirname(databasePath);
  const log = options.log ?? (line => process.stderr.write(line));
  const interval = options.intervalMs ?? HOME_RULES_SYNC_INTERVAL_MS;
  let stopped = false;
  let last: string | undefined;
  let lastReport = "";
  let lastError = "";
  let consecutiveErrors = 0;
  let retryAt: number | undefined;
  let preStampError = false;
  let running: Promise<void> | undefined;
  // One backup folder per daemon run, saving each distinct prior file or rule-row digest before overwriting it.
  const backup = new MigrationBackup(home, true, true);
  let missing = new Set<string>();
  // One connection for the sync's life: a look every few seconds would otherwise open the file each time.
  let db: RerailDatabase | undefined;
  const pass = (): void => {
    if (stopped || running !== undefined || !existsSync(databasePath)) return;
    if (preStampError && retryAt !== undefined && Date.now() < retryAt) return;
    let pendingMissing: ReadonlySet<string> = new Set();
    let reachedStamp = false;
    running = (async () => {
      const open = (db ??= openRerailDatabase(databasePath));
      await withHomeRulesLock(home, async () => {
        const stamp = `${homeRulesStamp(home)}\n#\n${libraryStamp(open)}`;
        reachedStamp = true;
        if (retryAt !== undefined ? stamp === last && Date.now() < retryAt : stamp === last && missing.size === 0) return;
        const confirmedMissing = missing;
        pendingMissing = confirmedMissing;
        missing = new Set();
        // Remember what this pass read before writing so mid-pass edits stay distinct on the next check.
        last = stamp;
        const syncOptions = { home, installed: loadRuleCatalog(home), convert: migrateRerailSource, start: true, confirmedMissing };
        const before = planHomeRuleSync(open, syncOptions);
        const { plan, items } = syncHomeRules(open, syncOptions, backedWriter(home, open, before, backup));
        missing = new Set(plan.states.filter(state => state.decision === "missing").map(state => state.id));
        pendingMissing = new Set();
        retryAt = undefined;
        preStampError = false;
        consecutiveErrors = 0;
        lastError = "";
        // Each refusal (a conflict, a file that does not load) once per change, not every look.
        const report = (plan.blocked === undefined ? "" : `rerail daemon: personal rules: ${plan.blocked}\n`) + items.filter(item => item.outcome === "refuse").map(item => `rerail daemon: personal rule ${item.id}: ${item.reason ?? "refused"}${item.fix === undefined ? "" : ` ${item.fix}`}\n`).join("");
        if (report !== lastReport) log(report);
        lastReport = report;
      });
    })()
      .catch((error: unknown) => {
        for (const id of pendingMissing) missing.add(id);
        preStampError = !reachedStamp;
        consecutiveErrors += 1;
        retryAt = Date.now() + Math.min(60_000, interval * 2 ** Math.min(consecutiveErrors, 4));
        const message = `rerail daemon: syncing personal rules: ${error instanceof Error ? error.message : String(error)}\n`;
        if (message !== lastError) log(message);
        lastError = message;
      })
      .finally(() => {
        running = undefined;
      });
  };
  const timer = setInterval(pass, interval);
  timer.unref();
  pass();
  return {
    async stop() {
      stopped = true;
      clearInterval(timer);
      await running;
      db?.$client.close();
    },
  };
}
