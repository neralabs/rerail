/**
 * A daemon of this build, with a session open through the Claude Code hook in each of two checkouts, when its control
 * timer's read of the checkouts' scan settings throws: a damaged page of the settings table, put back from a copy
 * through SQLite's backup API, or a later Rerail's step that renames a column the read names and raises the database's
 * floor, run by another process. The daemon goes on, daemon.log says why once for each checkout however many ticks meet
 * the error, and both sessions' hooks are answered and their events recorded.
 */
import { execFile, spawn, type ChildProcess } from "node:child_process";
import { once } from "node:events";
import { closeSync, existsSync, openSync, readFileSync, writeSync } from "node:fs";
import { mkdir, mkdtemp, realpath } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { text } from "node:stream/consumers";
import { promisify } from "node:util";
import Database from "better-sqlite3";
import { afterEach, describe, expect, it, vi } from "vitest";
import { ENTRY_POINTS } from "../../src/engine/index.js";
import { DAEMON_STATE_FILE } from "../../src/runtime/index.js";
import { removeFolder } from "../../test/support/platform/remove-folder.js";
import { setUpTestRepository } from "../../test/support/repository-rules.js";

const PACKAGE_ROOT = resolve(".");
const CLI = join(PACKAGE_ROOT, "dist", "cli", "cli.js");
const HOOK = [join(PACKAGE_ROOT, "dist", "harness", "hook-launcher.js"), process.execPath, join(PACKAGE_ROOT, "dist", "hosts", "claude", "claude-hook.js")];

let root: string | undefined;
let daemon: ChildProcess | undefined;

const environment = (home: string, extra: NodeJS.ProcessEnv = {}): NodeJS.ProcessEnv => ({ ...process.env, RERAIL_HOME: home, BROWSER: "none", ...extra });

async function git(args: readonly string[], cwd: string): Promise<void> {
  await promisify(execFile)("git", ["-c", "user.name=Rerail", "-c", "user.email=rerail@example.invalid", ...args], { cwd, windowsHide: true });
}

/** A checkout at `<root>/<name>` with one commit, recorded, set up and started in the home's database. */
async function checkout(name: string, home: string): Promise<string> {
  const path = join(root!, name);
  await mkdir(path);
  await git(["init", "-q", "-b", "main"], path);
  await git(["commit", "-q", "--allow-empty", "-m", "first"], path);
  setUpTestRepository(path, {}, join(home, "rerail.sqlite"));
  return path;
}

/** The daemon's process, its stderr appended to `<home>/daemon.log` as `rerail daemon start` leaves it. */
async function startDaemon(home: string): Promise<ChildProcess> {
  const log = openSync(join(home, "daemon.log"), "a");
  try {
    const child = spawn(process.execPath, [join(PACKAGE_ROOT, ENTRY_POINTS.daemon), "--port", "0", "--state-file", join(home, DAEMON_STATE_FILE)], {
      env: environment(home), stdio: ["ignore", "pipe", log], windowsHide: true,
    });
    daemon = child;
    await Promise.race([
      once(child.stdout!, "data"),
      once(child, "close").then(([code]) => { throw new Error(`daemon exited with code ${String(code)}`); }),
    ]);
    child.stdout!.resume();
    return child;
  } finally {
    closeSync(log);
  }
}

async function stopDaemon(home: string): Promise<void> {
  const child = daemon;
  daemon = undefined;
  if (child === undefined || child.exitCode !== null) return;
  const closed = once(child, "close");
  // The CLI refuses a database a later Rerail raised the floor of: the process is ended then.
  await promisify(execFile)(process.execPath, [CLI, "daemon", "stop"], { cwd: home, env: environment(home), windowsHide: true }).catch(() => child.kill());
  await closed;
}

interface HookAnswer {
  code: number | null;
  stdout: string;
  stderr: string;
}

/** One hook event, as Claude Code sends it, in its own process. */
async function hook(home: string, projectDir: string, input: Record<string, unknown>): Promise<HookAnswer> {
  const child = spawn(process.execPath, HOOK, {
    cwd: projectDir, env: environment(home, { CLAUDE_PROJECT_DIR: projectDir }), stdio: ["pipe", "pipe", "pipe"], windowsHide: true,
  });
  child.stdin.end(JSON.stringify({ cwd: projectDir, ...input }));
  const [stdout, stderr, [code]] = await Promise.all([text(child.stdout), text(child.stderr), once(child, "close") as Promise<[number | null]>]);
  return { code, stdout, stderr };
}

/** The events the database holds for `sessionId`, read over a read-only connection of this process. */
function recordedEvents(home: string, sessionId: string): number {
  const database = new Database(join(home, "rerail.sqlite"), { readonly: true });
  try {
    return database.prepare("SELECT count(*) FROM events WHERE session_id = ?").pluck().get(sessionId) as number;
  } finally {
    database.close();
  }
}

function withDatabase<T>(path: string, work: (database: Database.Database) => T): T {
  const database = new Database(path);
  try {
    database.pragma("busy_timeout = 10000");
    return work(database);
  } finally {
    database.close();
  }
}

/**
 * A copy of the live database whose settings table's first page has a page type SQLite does not know, put back over
 * it through SQLite's backup API, as a restore of a damaged copy does while the daemon runs.
 */
async function putBackDamagedSettings(home: string): Promise<void> {
  const live = join(home, "rerail.sqlite");
  const copy = join(root!, "damaged.sqlite");
  const { page, size } = withDatabase(live, database => {
    database.prepare("VACUUM INTO ?").run(copy);
    return {
      page: database.prepare("SELECT rootpage FROM sqlite_master WHERE name = 'audit_settings'").pluck().get() as number,
      size: database.pragma("page_size", { simple: true }) as number,
    };
  });
  const handle = openSync(copy, "r+");
  try {
    writeSync(handle, Buffer.from([0x07]), 0, 1, (page - 1) * size);
  } finally {
    closeSync(handle);
  }
  const source = new Database(copy, { readonly: true });
  try {
    await source.backup(live);
  } finally {
    source.close();
  }
}

/** A later Rerail's step that raises the floor, run by another process while this daemon runs. */
function raiseTheFloor(home: string): Promise<void> {
  withDatabase(join(home, "rerail.sqlite"), database => {
    database.exec("ALTER TABLE audit_settings RENAME COLUMN settings_json TO settings_json_next");
    database.pragma("user_version = 1000");
  });
  return Promise.resolve();
}

const daemonLog = (home: string): string => (existsSync(join(home, "daemon.log")) ? readFileSync(join(home, "daemon.log"), "utf8") : "");
const unreadLines = (home: string, folder: string): string[] =>
  daemonLog(home).split("\n").filter(line => line.includes(`rerail daemon: could not read the scan settings for ${folder}: `));

afterEach(async () => {
  if (root === undefined) return;
  await stopDaemon(join(root, "home"));
  await removeFolder(root);
  root = undefined;
}, 60_000);

describe("a daemon whose control timer's read of the scan settings throws", () => {
  it.each([
    ["a damaged page of the settings table put back through the backup API", putBackDamagedSettings, "database disk image is malformed"],
    ["a later Rerail's step that renames a column the read names and raises the floor", raiseTheFloor, "no such column"],
  ])("goes on after %s, says why once for each checkout, and answers and records both sessions' hooks", async (_situation, damage, cause) => {
    root = await realpath(await mkdtemp(join(tmpdir(), "rerail-control-timer-error-")));
    const home = join(root, "home");
    await mkdir(home);
    process.env.RERAIL_HOME = home;
    const checkouts = [await checkout("app", home), await checkout("other", home)];
    const child = await startDaemon(home);
    const sessions = checkouts.map((folder, index) => ({ folder, sessionId: `control-timer-${String(index)}` }));
    for (const { folder, sessionId } of sessions) {
      await hook(home, folder, { session_id: sessionId, hook_event_name: "SessionStart", source: "startup" });
      // A saved row: the read finds its key in the table's index, then reads the table's page.
      await promisify(execFile)(process.execPath, [CLI, "settings", "--session", sessionId, "--mode", "steer"], { cwd: folder, env: environment(home), windowsHide: true });
    }
    const before = sessions.map(({ sessionId }) => recordedEvents(home, sessionId));

    await damage(home);
    // The tick that meets the error says so in daemon.log, or, before, ended the daemon 0.1 to 0.3 s after the damage.
    await vi.waitFor(() => {
      expect(child.exitCode !== null || checkouts.every(folder => unreadLines(home, folder).length > 0), daemonLog(home).slice(-2_000)).toBe(true);
    }, { timeout: 15_000, interval: 50 });
    expect(child.exitCode, `daemon.log:\n${daemonLog(home).slice(-2_000)}`).toBeNull();

    const answers: HookAnswer[] = [];
    for (const [turn, { folder, sessionId }] of sessions.entries()) {
      answers.push(await hook(home, folder, { session_id: sessionId, hook_event_name: "UserPromptSubmit", prompt_id: `prompt-${String(turn)}`, prompt: "Go on." }));
    }
    const report = `answers: ${JSON.stringify(answers)}\ndaemon.log:\n${daemonLog(home).slice(-2_000)}`;
    expect(answers.map(answer => ({ code: answer.code, stderr: answer.stderr })), report).toEqual([{ code: 0, stderr: "" }, { code: 0, stderr: "" }]);
    await vi.waitFor(() => {
      expect(sessions.map(({ sessionId }) => recordedEvents(home, sessionId)), report).toEqual(before.map(count => count + 1));
    }, { timeout: 10_000, interval: 50 });
    // Four ticks a second met the error while the hooks ran: each checkout's line was written once.
    for (const folder of checkouts) expect(unreadLines(home, folder), report).toEqual([expect.stringContaining(cause)]);
    expect(child.exitCode, report).toBeNull();
  }, 120_000);
});
