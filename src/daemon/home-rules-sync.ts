/**
 * The daemon's half of personal rules (decision 0797 §4, `home-rule-sync.ts`): once a home's rules are files
 * (`rules.json` there, which `rerail migrate` writes), every few seconds it checks whether the files or the database's
 * rows moved since it last looked, and if so syncs them under the home's `home-rules` lock, so an edit of a rule's file
 * runs at the next look and a rule an earlier Rerail changed in the database reaches its file. A home not yet migrated
 * is left to `rerail migrate`: the daemon never makes the first move.
 */
import { existsSync, mkdirSync, rmSync } from "node:fs";
import { dirname } from "node:path";
import { homeRulesFilePath } from "../engine/catalog/home-rules/home-rules-file.js";
import { homeRulesStamp, libraryStamp, syncHomeRules, withHomeRulesLock, type HomeRulesWriter } from "../engine/catalog/home-rules/home-rule-sync.js";
import { migrateRerailSource } from "../engine/catalog/migration/rerail-source-migration.js";
import { loadRuleCatalog } from "../engine/catalog/rule-catalog.js";
import { replaceFileSync } from "../engine/file-replace.js";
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

/** Writes each file whole (a temporary file renamed over, private to its owner) and runs each transaction as it is. */
const DIRECT_WRITER: HomeRulesWriter = {
  write(path, text) {
    mkdirSync(dirname(path), { recursive: true, mode: 0o700 });
    replaceFileSync(path, text, { mode: 0o600 });
  },
  remove: path => rmSync(path, { force: true }),
  database: (_label, action) => action(),
};

/** Syncs the home beside `databasePath` now and every `intervalMs` while what it reads moved; one pass at a time. */
export function startHomeRulesSync(databasePath: string, options: HomeRulesSyncOptions = {}): HomeRulesSync {
  const home = dirname(databasePath);
  const log = options.log ?? (line => process.stderr.write(line));
  let stopped = false;
  let last: string | undefined;
  let lastReport = "";
  let running: Promise<void> | undefined;
  // One connection for the sync's life: a look every few seconds would otherwise open the file each time.
  let db: RerailDatabase | undefined;
  const pass = (): void => {
    if (stopped || running !== undefined || !existsSync(databasePath) || !existsSync(homeRulesFilePath(home))) return;
    running = (async () => {
      const open = (db ??= openRerailDatabase(databasePath));
      const stamp = `${homeRulesStamp(home)}\n#\n${libraryStamp(open)}`;
      if (stamp === last) return;
      await withHomeRulesLock(home, async () => {
        const { items } = syncHomeRules(open, { home, installed: loadRuleCatalog(home), convert: migrateRerailSource, start: false }, DIRECT_WRITER);
        last = `${homeRulesStamp(home)}\n#\n${libraryStamp(open)}`;
        // Each refusal (a conflict, a file that does not load) once per change, not every look.
        const report = items.filter(item => item.outcome === "refuse").map(item => `rerail daemon: personal rule ${item.id}: ${item.reason ?? "refused"}${item.fix === undefined ? "" : ` ${item.fix}`}\n`).join("");
        if (report !== lastReport) log(report);
        lastReport = report;
      });
    })()
      .catch((error: unknown) => log(`rerail daemon: syncing personal rules: ${error instanceof Error ? error.message : String(error)}\n`))
      .finally(() => {
        running = undefined;
      });
  };
  const timer = setInterval(pass, options.intervalMs ?? HOME_RULES_SYNC_INTERVAL_MS);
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
