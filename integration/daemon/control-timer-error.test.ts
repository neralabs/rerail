/**
 * A daemon of this build, with a session open through the Claude Code hook in each of two checkouts, when its control
 * timer's read of a checkout's scan settings throws: a damaged page of the settings table, put back from a copy through
 * SQLite's backup API, or a later Rerail's step that renames a column the read names and raises the database's floor,
 * run by another process. After the damaged page the daemon goes on and daemon.log says why once for the checkout it
 * cannot read, however many ticks meet the error; the session in the checkout that has no saved settings, whose read
 * never reaches that page, is answered and recorded as before. After the raised floor the daemon stops, saying why in
 * daemon.log, and the next hooks and `rerail status` say what the person can do, as they did when the daemon ended there.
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

async function rerail(args: readonly string[], cwd: string, home: string): Promise<void> {
  await promisify(execFile)(process.execPath, [CLI, ...args], { cwd, env: environment(home), windowsHide: true });
}

/** `rerail status` in `cwd`: its exit code and what it printed. */
async function rerailStatus(cwd: string, home: string): Promise<{ code: number; output: string }> {
  const child = spawn(process.execPath, [CLI, "status"], { cwd, env: environment(home), stdio: ["ignore", "pipe", "pipe"], windowsHide: true });
  const [stdout, stderr, [code]] = await Promise.all([text(child.stdout), text(child.stderr), once(child, "close") as Promise<[number | null]>]);
  return { code: code ?? -1, output: `${stdout}${stderr}` };
}

/** `value` as a regular expression matches it, character for character: a path holds `.` and, on Windows, `\`. */
const escaped = (value: string): string => value.replace(/[.*+?^${}()|[\]\\]/gu, "\\$&");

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
  await rerail(["daemon", "stop"], home, home).catch(() => child.kill());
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

/** The prompts the database holds for `sessionId`, read over a read-only connection of this process. */
function recordedPrompts(home: string, sessionId: string): number {
  const database = new Database(join(home, "rerail.sqlite"), { readonly: true });
  try {
    return database.prepare("SELECT count(*) FROM events WHERE session_id = ? AND kind = 'user-prompt'").pluck().get(sessionId) as number;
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
 * it through SQLite's backup API, as a restore of a damaged copy does while the daemon runs. A read finds a folder's
 * key in the table's index first, so only a folder with saved settings reads the damaged page.
 */
async function putBackDamagedSettings(home: string): Promise<void> {
  const live = join(home, "rerail.sqlite");
  const copy = join(root!, "damaged.sqlite");
  withDatabase(live, database => database.prepare("VACUUM INTO ?").run(copy));
  // Read from the copy: VACUUM INTO numbers the pages afresh.
  const { page, size } = withDatabase(copy, database => ({
    page: database.prepare("SELECT rootpage FROM sqlite_master WHERE name = 'audit_settings'").pluck().get() as number,
    size: database.pragma("page_size", { simple: true }) as number,
  }));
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
function raiseTheFloor(home: string): void {
  withDatabase(join(home, "rerail.sqlite"), database => {
    database.exec("ALTER TABLE audit_settings RENAME COLUMN settings_json TO settings_json_next");
    database.pragma("user_version = 1000");
  });
}

const daemonLog = (home: string): string => (existsSync(join(home, "daemon.log")) ? readFileSync(join(home, "daemon.log"), "utf8") : "");
/** daemon.log's lines, each after its time stamp, that say the scan settings for `folder` could not be read. */
const unreadLines = (home: string, folder: string): string[] =>
  daemonLog(home).split("\n").filter(line => line.includes(`rerail daemon: could not read the scan settings for ${folder}: `));

interface OpenSession {
  folder: string;
  sessionId: string;
}

/**
 * A home with a daemon of this build and a session started through the hook in each of the checkouts `app` and
 * `other`; `app`'s scan settings are saved with `rerail settings`, as the issue's steps do, and `other`'s only when
 * `bothSaved`.
 */
async function twoSessions(bothSaved: boolean): Promise<{ home: string; child: ChildProcess; app: OpenSession; other: OpenSession }> {
  root = await realpath(await mkdtemp(join(tmpdir(), "rerail-control-timer-error-")));
  const home = join(root, "home");
  await mkdir(home);
  process.env.RERAIL_HOME = home;
  const app = { folder: await checkout("app", home), sessionId: "control-timer-app" };
  const other = { folder: await checkout("other", home), sessionId: "control-timer-other" };
  const child = await startDaemon(home);
  for (const { folder, sessionId } of [app, other]) await hook(home, folder, { session_id: sessionId, hook_event_name: "SessionStart", source: "startup" });
  for (const { folder, sessionId } of bothSaved ? [app, other] : [app]) await rerail(["settings", "--session", sessionId, "--mode", "steer"], folder, home);
  return { home, child, app, other };
}

/** Waits until daemon.log says each of `folders` could not be read, or the daemon has ended, as it did before. */
async function untilSaid(home: string, child: ChildProcess, folders: readonly string[]): Promise<void> {
  await vi.waitFor(() => {
    expect(child.exitCode !== null || folders.every(folder => unreadLines(home, folder).length > 0), daemonLog(home).slice(-2_000)).toBe(true);
  }, { timeout: 15_000, interval: 50 });
  expect(child.exitCode, `daemon.log:\n${daemonLog(home).slice(-2_000)}`).toBeNull();
}

const prompt = (home: string, { folder, sessionId }: OpenSession): Promise<HookAnswer> =>
  hook(home, folder, { session_id: sessionId, hook_event_name: "UserPromptSubmit", prompt_id: `prompt-${sessionId}`, prompt: "Go on." });

afterEach(async () => {
  if (root === undefined) return;
  await stopDaemon(join(root, "home"));
  await removeFolder(root);
  root = undefined;
}, 60_000);

// The control timer runs on no request: an error thrown in a tick reached Node uncaught and ended the daemon, with every
// session of every checkout, 0.1 to 0.3 s after the damage.
describe("a daemon whose control timer cannot read a checkout's scan settings", () => {
  it("goes on after a damaged page of the settings table is put back, says why once for the checkout whose saved settings it reads, and answers and records the session in the other checkout", async () => {
    const { home, child, app, other } = await twoSessions(false);
    await putBackDamagedSettings(home);
    await untilSaid(home, child, [app.folder]);
    const answers = { app: await prompt(home, app), other: await prompt(home, other) };
    const report = `answers: ${JSON.stringify(answers)}\ndaemon.log:\n${daemonLog(home).slice(-2_000)}`;
    expect({ app: answers.app.code, other: answers.other.code, otherStderr: answers.other.stderr }, report).toEqual({ app: 0, other: 0, otherStderr: "" });
    await vi.waitFor(() => expect(recordedPrompts(home, other.sessionId), report).toBe(1), { timeout: 10_000, interval: 50 });
    // Four ticks a second met the error while the hooks ran: the line was written once.
    expect({ app: unreadLines(home, app.folder), other: unreadLines(home, other.folder) }, report)
      .toEqual({ app: [expect.stringContaining("database disk image is malformed")], other: [] });
    expect(child.exitCode, report).toBeNull();
  }, 120_000);

  // A daemon kept up after the floor rose answered each event `400 no such column`, so no hook told the person to update.
  it("stops after a later Rerail's step renames a column the read names and raises the floor, says why in daemon.log, and the next hooks and rerail status say what to do", async () => {
    const { home, child, app, other } = await twoSessions(true);
    raiseTheFloor(home);
    await vi.waitFor(() => expect(child.exitCode, daemonLog(home).slice(-2_000)).not.toBeNull(), { timeout: 15_000, interval: 50 });
    const refusal = new RegExp(`${escaped(join(home, "rerail.sqlite"))} was written by a newer Rerail \\(schema v1000\\); this Rerail supports schema v\\d+\\. `
      + "Update Rerail to open it, or move the file aside to start fresh\\.");
    const answers = [await prompt(home, app), await prompt(home, other)];
    const status = await rerailStatus(app.folder, home);
    const report = `answers: ${JSON.stringify(answers)}\nstatus: ${JSON.stringify(status)}\ndaemon.log:\n${daemonLog(home).slice(-2_000)}`;
    // A stop in order: the close ran and the process exited 0, where an error that reached Node exits 1.
    expect(child.exitCode, report).toBe(0);
    const stopping = daemonLog(home).split("\n").filter(line => line.includes("rerail daemon: stopping: "));
    expect(stopping, report).toEqual([expect.stringMatching(refusal)]);
    expect([unreadLines(home, app.folder), unreadLines(home, other.folder)], report).toEqual([[], []]);
    expect(answers.map(answer => answer.code), report).toEqual([0, 0]);
    for (const answer of answers) expect(answer.stderr, report).toMatch(new RegExp(`^rerail hook: ${refusal.source}`, "mu"));
    expect(status.code, report).toBe(1);
    expect(status.output, report).toMatch(refusal);
  }, 120_000);
});
