import { homedir } from "node:os";
import { join, resolve } from "node:path";

/** The Rerail home: `$RERAIL_HOME`, or `~/.rerail`. Holds the database, daemon state and managed installs. */
export function defaultRerailHome(environment: NodeJS.ProcessEnv = process.env): string {
  return environment.RERAIL_HOME === undefined ? join(homedir(), ".rerail") : resolve(environment.RERAIL_HOME);
}

/** The one Rerail database: rules and every repository's history, in the Rerail home. */
export const RERAIL_DATABASE_FILE = "rerail.sqlite";

/** `$RERAIL_HOME/rerail.sqlite`, with the Rerail home defaulting to `~/.rerail`. */
export function defaultRerailDatabasePath(environment: NodeJS.ProcessEnv = process.env): string {
  return join(defaultRerailHome(environment), RERAIL_DATABASE_FILE);
}
/** Beside the database: the files of each rule created by you written in `.rerail`, one folder per content. */
export const CREATED_RULES_FOLDER = "created-rules";
/** Writers take their filenames here. Scrub reads every part, live first so a rotation cannot hide the old live file. */
export const HOME_LOGS = {
  daemon: { format: "text", name: "the daemon log", files: ["daemon.log"] },
  hookFailures: { format: "hook", name: "the hook failure log", files: ["hook-failures.jsonl", "hook-failures.jsonl.1"] },
} as const satisfies Record<string, { format: "text" | "hook"; name: string; files: readonly [string, ...string[]] }>;

/** The daemon's files in the Rerail home: its state, its log, and the capability a loopback daemon keeps across restarts. */
export const DAEMON_STATE_FILE = "daemon.json";
export const DAEMON_LOG_FILE = HOME_LOGS.daemon.files[0];
export const DAEMON_ACCESS_TOKEN_FILE = "access-token";
/** The public keys of the browsers a person connected to the daemon, which get each start's capability without a link. */
export const DAEMON_BROWSER_KEYS_FILE = "browser-keys.json";
/** In `~/.rerail` (never `RERAIL_HOME`): which Claude Code status lines Rerail registered. */
export const CLAUDE_STATUS_DATABASE_FILE = "harness.sqlite";
/**
 * In the Rerail home: one file per Claude Code session, named by its session id, holding the status line the daemon
 * last drew for it. Claude Code's status command prints it (`claude-status.sh`). A name no one else would give a
 * folder: a Rerail home may be shared with other files (`RERAIL_HOME=$HOME`).
 */
export const STATUS_LINES_FOLDER = "claude-status-lines";

/** In the Rerail home: the updater's record of the installed versions and the update channel. */
export const UPDATE_STATE_FILE = "update-state.json";
/** In the Rerail home: the daemon's daily check for a newer Rerail, its last answer and when it last asked. */
export const UPDATE_CHECK_FILE = "update-check.json";
/** In the Rerail home: the installed versions. */
export const VERSIONS_DIR = "versions";
/**
 * In the Rerail home: what `rerail config install` installs without `--prefix`, one folder per repository (Decision
 * 0807). A name no one else would give a folder: a Rerail home may be shared with other files (`RERAIL_HOME=$HOME`).
 */
export const CONFIG_INSTALLS_DIR = "rerail-config-installs";
/** Exact published pack sets retained by headless scans, separate from the home's mutable installed packs. */
export const SCAN_PACKS_DIR = "rerail-scan-packs";
/** In the Rerail home: the link to the active package root. */
export const CURRENT_LINK = "current";
/** In the Rerail home: the folder holding the launcher. */
export const LAUNCHER_DIR = "bin";

/** Internal testing: the remote sink's files in the Rerail home (runtime/remote-config.ts and remote-outbox.ts write them). */
export const REMOTE_CONFIG_FILE = "remote.json";
export const REMOTE_TOKENS_FOLDER = "remote-tokens";
export const REMOTE_OUTBOX_FILE = "remote-outbox.sqlite";
export const MACHINE_ID_FILE = "machine-id";
