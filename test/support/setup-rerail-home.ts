import { afterAll, beforeEach, inject } from "vitest";
import { mkdtempSync, writeFileSync } from "node:fs";
import { homedir, tmpdir } from "node:os";
import { join } from "node:path";
import { removeFolder } from "./platform/remove-folder.js";
import { stopStrandedDaemons } from "./processes/stranded-daemons.js";
import { watchRealAgentSettings } from "./user-home.js";
import { CLEARED_AGENT_SESSION_VARIABLES } from "./environment/agent-session-variables.js";

const priorRerailHome = process.env.RERAIL_HOME;
const priorContentStorePath = process.env.RERAIL_CONTENT_STORE_PATH;
const priorCosts = process.env.RERAIL_COSTS;
const priorSessionEndScans = process.env.RERAIL_SESSION_END_SCANS;
const priorUserHome = { HOME: process.env.HOME, USERPROFILE: process.env.USERPROFILE };
const priorGitConfig = { GIT_CONFIG_NOSYSTEM: process.env.GIT_CONFIG_NOSYSTEM, GIT_CONFIG_GLOBAL: process.env.GIT_CONFIG_GLOBAL };
// The person's own agent settings, watched for this file's whole run: a test that writes a temp folder into them
// fails the run rather than leaving the person's coding agents pointing at a folder that is about to be deleted.
const realSettingsLeaks = watchRealAgentSettings(homedir(), tmpdir());
const rerailHome = mkdtempSync(join(tmpdir(), "rerail-vitest-home-"));
// On Windows the stores live under one root the global setup made (`temporary/windows-store-cleanup.ts`), which removes it.
const windowsStoreRoot = process.platform === "win32" ? inject("windowsStoreRoot") : undefined;
const contentStoreDirectory = mkdtempSync(join(windowsStoreRoot ?? tmpdir(), "rerail-vitest-store-"));
const userHome = mkdtempSync(join(tmpdir(), "rerail-vitest-user-"));

process.env.RERAIL_HOME = rerailHome;
// A test reads as a person's terminal whoever runs it: a coding agent running the suite sets the variables that mark
// its session, which would refuse `rules import` and `packs add` to a set-up repository. A test of that passes the
// session itself.
for (const variable of CLEARED_AGENT_SESSION_VARIABLES) delete process.env[variable];
// Before each test too: loading the OMP or Pi extension marks this process's environment as its agent's shell would.
beforeEach(() => {
  for (const variable of CLEARED_AGENT_SESSION_VARIABLES) delete process.env[variable];
});
// Every test file gets a user home of its own, so code that falls back to os.homedir() (harness registration, the
// Claude status store, git's global config) never reaches the person's profile. os.homedir() reads HOME on POSIX and
// USERPROFILE on Windows, so both are set; a test that moves the home uses stubUserHome, which moves both.
process.env.HOME = userHome;
process.env.USERPROFILE = userHome;
// Git, in a test and in the Rerail code it runs, reads no settings of the machine's or the person's: Git for Windows'
// installer sets core.autocrlf=true for the whole machine, which wrote a test repository's LF files with CRLF. Its
// global file is the test home's own, holding only an identity, so a commit needs no `-c user.name` and no machine's
// name for one; a test that writes global settings changes only that file. Rerail itself honours the person's settings.
const gitConfig = join(userHome, ".gitconfig");
writeFileSync(gitConfig, "[user]\n\tname = Rerail test\n\temail = test@rerail.invalid\n");
process.env.GIT_CONFIG_NOSYSTEM = "1";
process.env.GIT_CONFIG_GLOBAL = gitConfig;
// A test run is a dev build, whose store would otherwise be this checkout's `.rerail/content-v11.sqlite`, shared by
// every test file; each file gets its own (`contentStorePath` honours the override).
process.env.RERAIL_CONTENT_STORE_PATH = join(contentStoreDirectory, "content.sqlite");
// Tests write no cost statistics unless asked to (release engine builds lack `test-hooks` and would otherwise open
// `userHome/.cache/rerail/costs.sqlite`, holding it open across afterAll removal on Windows).
process.env.RERAIL_COSTS = "off";
// Daemons scan nothing as their sessions end (`runtime/daemon/session-end-scans.ts`): a test that checks those scans starts its own.
process.env.RERAIL_SESSION_END_SCANS = "off";
// Every experimental feature starts off, whatever the shell running the tests turned on (`RERAIL_EXPERIMENTAL=1`, or
// one feature's own variable): a test that needs one stubs its variable.
for (const name of Object.keys(process.env)) {
  if (name === "RERAIL_EXPERIMENTAL" || name.startsWith("RERAIL_EXPERIMENTAL_")) delete process.env[name];
}

afterAll(async () => {
  try {
    const leaked = realSettingsLeaks();
    if (leaked.length > 0) {
      throw new Error(`A test wrote temp folders into the real coding agent settings: ${leaked.join(", ")}. Restore them with rerail install --refresh, and move the test's home with stubUserHome.`);
    }
    await stopStrandedDaemons();
  } finally {
    if (priorRerailHome === undefined) delete process.env.RERAIL_HOME;
    else process.env.RERAIL_HOME = priorRerailHome;
    if (priorContentStorePath === undefined) delete process.env.RERAIL_CONTENT_STORE_PATH;
    else process.env.RERAIL_CONTENT_STORE_PATH = priorContentStorePath;
    if (priorCosts === undefined) delete process.env.RERAIL_COSTS;
    else process.env.RERAIL_COSTS = priorCosts;
    if (priorSessionEndScans === undefined) delete process.env.RERAIL_SESSION_END_SCANS;
    else process.env.RERAIL_SESSION_END_SCANS = priorSessionEndScans;
    for (const [name, value] of Object.entries({ ...priorUserHome, ...priorGitConfig })) {
      if (value === undefined) delete process.env[name];
      else process.env[name] = value;
    }
    await removeFolders([rerailHome, userHome, ...(windowsStoreRoot === undefined ? [contentStoreDirectory] : [])]);
  }
});

/** Removes every one of `folders`, each tried whatever happens to the others; fails naming each that stays. */
async function removeFolders(folders: readonly string[]): Promise<void> {
  const outcomes = await Promise.allSettled(folders.map(async folder => await removeFolder(folder)));
  const failures: unknown[] = outcomes.flatMap(outcome => (outcome.status === "rejected" ? [outcome.reason] : []));
  if (failures.length > 0) throw new AggregateError(failures, `This test file's own folders were not all removed: ${failures.map(String).join("; ")}`);
}
